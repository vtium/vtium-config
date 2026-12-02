//! `activate-shipped`: after an upgrade of the package, root's command
//! that adds to batch.conf what the package newly ships.
//!
//! The package's scripts run `vtium-config activate-shipped` as root after
//! an upgrade, pacman's `post_upgrade` and dpkg's `postinst`. Every console
//! package installs vtium-config, so the command needs nothing the
//! console's own binary would have to carry. It changes batch.conf through
//! [`vtium_settings::batch::activate_shipped`], which says what is new and
//! what it adds. It prints nothing when it changes nothing, so an upgrade
//! that ships nothing new stays quiet.
//!
//! References:
//! - ADR-1205 D4, "An upgrade activates what the package newly ships": the command, what it adds, the backup and the record.

use std::io::Write;
use std::path::Path;

use vtium_settings::Trust;
use vtium_settings::batch::{Places, Upgraded, activate_shipped};

use super::{kind, words};

/// `activate-shipped`, with the arguments `args`, writing to `out` and
/// `err`: the exit status. It runs as root alone, since it writes the
/// batch file and the record of the files the package shipped.
pub fn command(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    if let Some(arg) = args.first() {
        let _ = writeln!(err, "{}", words::failed(&words::shipped_takes_none(arg)));
        let _ = writeln!(err, "{}", words::TRY_HELP);
        return 2;
    }
    if rustix::process::geteuid().as_raw() != 0 {
        let _ = writeln!(err, "{}", words::failed(words::SHIPPED_AS_ROOT));
        return 1;
    }
    run(
        &crate::places::system_batch_places(),
        &crate::places::system_shipped_record(),
        &Trust::ROOT,
        out,
        err,
    )
}

/// [`command`]'s work on the batch at `places` and the record at
/// `record`, read under `trust`: what it prints, and the exit status. A
/// batch file it could not change for its length, or a write that failed,
/// exits 1. Everything else exits 0, a batch file vtium refuses included,
/// since vtium then uses the list of a fresh install, which already holds
/// what the package ships.
pub fn run(
    places: &Places,
    record: &Path,
    trust: &Trust,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let file = places.file.display().to_string();
    match activate_shipped(places, record, trust, env!("CARGO_PKG_VERSION")) {
        Ok(Upgraded::NoBatchFile | Upgraded::Unchanged { .. }) => 0,
        Ok(Upgraded::Refused(finding)) => {
            let _ = writeln!(out, "{}", words::shipped_refused(&finding.to_string()));
            0
        }
        Ok(Upgraded::Added { added, backup }) => {
            let backup = backup.display().to_string();
            let _ = writeln!(out, "{}", words::shipped_added(added.len(), &file, &backup));
            for path in &added {
                let line = words::shipped_line(kind(path), &path.display().to_string());
                let _ = writeln!(out, "{line}");
            }
            0
        }
        Ok(Upgraded::TooLong { len, new }) => {
            let max = vtium_settings::batch::BATCH_MAX;
            let _ = writeln!(
                err,
                "{}",
                words::failed(&words::shipped_too_long(&file, new.len(), len, max))
            );
            1
        }
        Err(e) => {
            let _ = writeln!(
                err,
                "{}",
                words::failed(&words::shipped_not_written(&file, &e.to_string()))
            );
            1
        }
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
    use std::path::{Path, PathBuf};

    use vtium_settings::Trust;
    use vtium_settings::batch::Places;

    use super::{run, words};
    use crate::scratch::Scratch;

    fn put(path: &Path, text: &str) {
        let folder = path.parent().unwrap();
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o755)
            .create(folder)
            .unwrap();
        std::fs::write(path, text).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o644)).unwrap();
    }

    /// What [`run`] printed on standard output and standard error, and
    /// its exit status.
    fn said(places: &Places, record: &Path, trust: &Trust) -> (String, String, u8) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = run(places, record, trust, &mut out, &mut err);
        (
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
            status,
        )
    }

    // After an upgrade that ships a new shader, activate-shipped says how
    // many resources it activated, where the earlier file is kept, and
    // one line for each; a second run prints nothing; a batch file vtium
    // refuses is named and left alone.
    #[test]
    fn activate_shipped_says_what_it_activated_and_nothing_when_nothing_is_new() {
        let dir = Scratch::new("config-shipped");
        std::fs::set_permissions(&*dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        let places = Places {
            file: dir.join("etc/batch.conf"),
            vconsole_conf: PathBuf::from("/dev/null"),
            cmdline: PathBuf::from("/dev/null"),
            fonts: dir.join("share/fonts"),
            palettes: dir.join("share/palettes"),
            shaders: dir.join("share/shaders"),
            pointers: dir.join("share/pointers.svg"),
            console_font_folders: Vec::new(),
        };
        let record = dir.join("var/shipped.conf");
        let glow = places.shaders.join("glow.vtshader");
        put(&glow, "shader");
        put(&places.file, "# root's own\n");
        let trust = Trust::owner(std::fs::metadata(&*dir).unwrap().uid()).below(&dir);
        let file = places.file.display().to_string();
        let backup = format!("{file}.bak");
        let (out, err, status) = said(&places, &record, &trust);
        assert_eq!((err.as_str(), status), ("", 0));
        assert_eq!(
            out,
            format!(
                "{}\n{}\n",
                words::shipped_added(1, &file, &backup),
                words::shipped_line("shader", &glow.display().to_string())
            )
        );
        assert_eq!(
            said(&places, &record, &trust),
            (String::new(), String::new(), 0)
        );
        std::fs::set_permissions(&places.file, std::fs::Permissions::from_mode(0o666)).unwrap();
        let (out, _, status) = said(&places, &record, &trust);
        assert_eq!(status, 0);
        assert!(out.starts_with(&file), "{out}");
        assert!(
            out.ends_with("So activate-shipped leaves the file as it is.\n"),
            "{out}"
        );
    }
}
