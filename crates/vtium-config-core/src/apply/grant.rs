//! Root's grant of a live trial: the draft that asks for it, and the step
//! of `apply` that checks it and writes it.
//!
//! The console tries only the fonts the batch makes active. When Use needs
//! a font file or a font set that the batch does not make active,
//! vtium-config asks root for a grant through the step Save uses, `sudo
//! vtium-config apply DIR`. The draft holds only its `MANIFEST`, whose
//! lines are `grant`, `trial`, the console's VT, as `tty3`, and the font
//! as OSC 50 names it, then a line `grant`, `path` and a font file's path
//! for each font file the trial may draw beyond the batch.
//!
//! `apply` refuses such a draft, writing nothing, when it holds anything
//! else, when a font file is turned off by a `-` line of the installed
//! batch file, in itself or by a folder above it, or when a font file
//! fails the trust rule, as the user `apply` runs as. A font named by its
//! path must be one of the font files. Otherwise it writes the grant
//! ([`vtium_settings::grant`]) into the VT's run directory under
//! `/run/vtium`, which it makes, owned by root with mode 0755, where it is
//! missing, and refuses where another user owns it or the group or others
//! can write it. The grant goes in through a file of its own made in that
//! directory, mode 0644, renamed over the grant in one step. Nothing under
//! `/etc` changes. The console drops the grant when the trial ends without
//! `keep:`, and after `keep:` when it switches to another font or the
//! session ends.
//!
//! References:
//! - ADR-1205 D4, its note of 2026-11-30: root grants a trial of a font that is not active, through the root step Save uses, for one console and one font, and refuses a font turned off or untrusted.
//! - ADR-1201 D5: `vtium-config apply DIR` as the privileged step.

use std::io::{self, Write};
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};

use rustix::fs::{Mode, OFlags};
use vtium_settings::grant::{FILE, Grant, PATHS_MAX, valid_font, valid_tty};

use super::manifest::{Entry, MANIFEST, new_dir};
use super::{Targets, words};

/// A grant to ask root for: the console's VT, the font the trial tries,
/// and the font files it may draw beyond the batch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrialGrant {
    /// The console's VT, as `tty3`.
    pub tty: String,
    /// The font file or font set, as OSC 50 names it.
    pub font: String,
    /// The font files the trial may draw that the batch does not list.
    pub paths: Vec<PathBuf>,
}

/// The manifest line's words that name the trial a grant is for.
pub(super) const TRIAL: &str = "grant\ttrial";

/// The manifest line's words that name a font file the grant lets the
/// trial draw.
pub(super) const PATH: &str = "grant\tpath";

/// Writes the draft that asks root for `grant` under `root`, and returns
/// the draft's directory.
pub fn write_grant_draft(root: &Path, grant: &TrialGrant) -> io::Result<PathBuf> {
    std::fs::create_dir_all(root)?;
    let dir = new_dir(root)?;
    let mut manifest = format!("{TRIAL}\t{}\t{}\n", grant.tty, grant.font);
    for path in &grant.paths {
        manifest.push_str(&format!("{PATH}\t{}\n", path.display()));
    }
    std::fs::write(dir.join(MANIFEST), manifest)?;
    Ok(dir)
}

/// The run directory that holds each VT's for `targets`: for the system's
/// directories, [`crate::places::run_dir`], which is `/run/vtium` and
/// which a test build never takes from the host; for any other, such as a
/// test's, `run` in the configuration directory. A test build takes the
/// run directory that `places::with_run_dir` names on this thread first,
/// for any targets, so that a test's control sockets have paths short
/// enough for a Unix socket wherever its build sits. `None` where there is
/// none, as for the system's directories in a test that names none.
///
/// References:
/// - ADR-1401 D12, "A candidate is tried before it is kept": the trial is
///   staged in `/run/vtium/<tty>/trial/`.
/// - ADR-1205 D4, its note of 2026-11-30: the grant goes into the VT's run
///   directory.
pub fn run_dir(targets: &Targets) -> Option<PathBuf> {
    #[cfg(any(test, feature = "test-hooks"))]
    if let Some(dir) = crate::places::run_dir() {
        return Some(dir);
    }
    if targets.is_system() {
        crate::places::run_dir()
    } else {
        Some(targets.configdir.join("run"))
    }
}

/// The grant the manifest's `entries` ask for, `None` where they ask for
/// none; `Err` where they hold a grant beside anything else, or more than
/// one trial.
pub(super) fn asked(entries: &[Entry]) -> Result<Option<TrialGrant>, String> {
    if !entries
        .iter()
        .any(|e| matches!(e, Entry::GrantTrial { .. } | Entry::GrantPath(_)))
    {
        return Ok(None);
    }
    let mut trial = None;
    let mut paths = Vec::new();
    for entry in entries {
        match entry {
            Entry::GrantTrial { tty, font } if trial.is_none() => {
                trial = Some((tty.clone(), font.clone()));
            }
            Entry::GrantPath(path) if paths.len() < PATHS_MAX => paths.push(path.clone()),
            _ => return Err(words::GRANT_ALONE.to_owned()),
        }
    }
    let Some((tty, font)) = trial else {
        return Err(words::GRANT_ALONE.to_owned());
    };
    Ok(Some(TrialGrant { tty, font, paths }))
}

/// Checks `grant` and writes it for `targets` at once, as root, printing
/// `wrote PATH` to `out`: vtium-config run as root, which needs no sudo.
/// `Err` says why nothing was written.
pub fn grant_now(grant: &TrialGrant, targets: &Targets, out: &mut dyn Write) -> Result<(), String> {
    apply(grant, targets, out)
}

/// Checks `grant` and writes it for `targets`, printing `wrote PATH` to
/// `out`. `Err` says why nothing was written.
pub(super) fn apply(
    grant: &TrialGrant,
    targets: &Targets,
    out: &mut dyn Write,
) -> Result<(), String> {
    if !valid_tty(&grant.tty) {
        return Err(words::grant_no_vt(&grant.tty));
    }
    if !valid_font(&grant.font)
        || (!grant.font.contains('/') && !crate::frit::valid_name(&grant.font))
    {
        return Err(words::grant_bad_font(&grant.font));
    }
    if grant.font.contains('/')
        && !grant
            .paths
            .iter()
            .any(|p| p.as_os_str() == grant.font.as_str())
    {
        return Err(words::grant_bad_font(&grant.font));
    }
    let euid = rustix::process::geteuid().as_raw();
    let installed = crate::batch::Installed::read(&crate::batch::batch_file(targets), euid);
    let batch = installed.base(&crate::batch::fresh());
    for path in &grant.paths {
        if let Some(off) = path.ancestors().find(|p| batch.turns_off(p)) {
            return Err(words::grant_turned_off(
                &path.display().to_string(),
                &off.display().to_string(),
            ));
        }
        crate::batch::trusted(path, euid)?;
    }
    let dir = run_dir(targets)
        .ok_or_else(|| words::NO_RUN_DIR.to_owned())?
        .join(&grant.tty);
    let written = write_grant(
        &dir,
        euid,
        &Grant {
            font: grant.font.clone(),
            paths: grant.paths.clone(),
        },
    )
    .map_err(|e| words::grant_not_written(&dir.join(FILE).display().to_string(), &e))?;
    let _ = writeln!(out, "wrote\t{}", written.display());
    Ok(())
}

/// Writes `grant` into the VT's run directory `dir`, which it makes with
/// mode 0755 where it is missing, and which must be owned by `euid` and
/// writable by neither group nor others: through a new file, mode 0644,
/// renamed over the grant.
fn write_grant(dir: &Path, euid: u32, grant: &Grant) -> io::Result<PathBuf> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o755)
        .create(dir)?;
    let held: OwnedFd = rustix::fs::open(
        dir,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )?;
    let stat = rustix::fs::fstat(&held)?;
    if stat.st_uid != euid || stat.st_mode & 0o022 != 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            words::GRANT_FOLDER_UNSAFE,
        ));
    }
    let new = format!("{FILE}.new");
    match rustix::fs::unlinkat(&held, new.as_str(), rustix::fs::AtFlags::empty()) {
        Ok(()) | Err(rustix::io::Errno::NOENT) => {}
        Err(e) => return Err(e.into()),
    }
    let file = rustix::fs::openat(
        &held,
        new.as_str(),
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::from_raw_mode(0o644),
    )?;
    rustix::fs::fchmod(&file, Mode::from_raw_mode(0o644))?;
    let mut file = std::fs::File::from(file);
    file.write_all(grant.encode().as_bytes())?;
    file.sync_all()?;
    rustix::fs::renameat(&held, new.as_str(), &held, FILE)?;
    Ok(dir.join(FILE))
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    /// A folder of the test's own beside its binary, in the build's target
    /// directory, whose folders above pass the trust rule, as the system's
    /// temporary folder does not. It goes when the guard drops.
    struct Base(PathBuf);

    impl Drop for Base {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn base(test: &str) -> Base {
        let exe = std::env::current_exe().unwrap();
        let base = exe
            .parent()
            .unwrap()
            .join(format!("vtium-config-grant-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir(&base).unwrap();
        std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o755)).unwrap();
        Base(base)
    }

    /// The targets of a configuration directory `conf` under `base`, with
    /// a font file `fonts/a.ttf` beside it that passes the trust rule.
    fn setup(base: &Base) -> (Targets, PathBuf) {
        let conf = base.0.join("conf");
        let fonts = base.0.join("fonts");
        for dir in [&conf, &fonts] {
            std::fs::create_dir(dir).unwrap();
            std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let font = fonts.join("a.ttf");
        std::fs::write(&font, "a font").unwrap();
        std::fs::set_permissions(&font, std::fs::Permissions::from_mode(0o644)).unwrap();
        let targets = Targets {
            configdir: conf,
            frits: Err("no frits".to_owned()),
            vtium: "/bin/false".into(),
        };
        (targets, font)
    }

    fn ask(font: &Path) -> TrialGrant {
        TrialGrant {
            tty: "tty3".to_owned(),
            font: "evening".to_owned(),
            paths: vec![font.to_path_buf()],
        }
    }

    /// Applies the draft for `grant`, as `apply DIR` does: whether it
    /// wrote, what it printed, or why it refused.
    fn applied(base: &Base, targets: &Targets, grant: &TrialGrant) -> Result<String, String> {
        let draft = write_grant_draft(&base.0.join("drafts"), grant).unwrap();
        let helper = crate::specimen::Helper {
            program: PathBuf::from("/bin/false"),
            options: Vec::new(),
        };
        let mut out = Vec::new();
        let runtime = Err("no runtime".to_owned());
        super::super::install::apply(&draft, targets, &helper, &runtime, &mut out)?;
        Ok(String::from_utf8(out).unwrap())
    }

    // The grant goes into the VT's run directory, mode 0644, in the form
    // the console reads, and nothing in the configuration directory
    // changes.
    #[test]
    fn a_grant_is_written_into_the_vt_s_run_directory_alone() {
        let base = base("written");
        let (targets, font) = setup(&base);
        let said = applied(&base, &targets, &ask(&font)).unwrap();
        let file = targets.configdir.join("run/tty3").join(FILE);
        assert_eq!(said, format!("wrote\t{}\n", file.display()));
        let mode = std::fs::metadata(&file).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o644);
        let grant = Grant::parse(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!(grant.font, "evening");
        assert_eq!(grant.paths, [font]);
        let left: Vec<_> = std::fs::read_dir(&targets.configdir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name())
            .collect();
        assert_eq!(left, ["run"], "nothing else is written");
    }

    // A font file that a `-` line of the batch file turns off, in itself
    // or by a folder above it, gets no grant, and nothing is written.
    #[test]
    fn a_font_the_batch_turns_off_gets_no_grant() {
        let base = base("turned-off");
        let (targets, font) = setup(&base);
        let folder = font.parent().unwrap().to_path_buf();
        for off in [font.clone(), folder] {
            let batch = targets.configdir.join("batch.conf");
            std::fs::write(&batch, format!("-{}\n", off.display())).unwrap();
            std::fs::set_permissions(&batch, std::fs::Permissions::from_mode(0o644)).unwrap();
            let refused = applied(&base, &targets, &ask(&font)).unwrap_err();
            assert_eq!(
                refused,
                words::grant_turned_off(&font.display().to_string(), &off.display().to_string())
            );
            assert!(
                !targets.configdir.join("run").exists(),
                "nothing is written"
            );
        }
    }

    // A font file that fails the trust rule gets no grant.
    #[test]
    fn a_font_the_trust_rule_refuses_gets_no_grant() {
        let base = base("untrusted");
        let (targets, font) = setup(&base);
        std::fs::set_permissions(&font, std::fs::Permissions::from_mode(0o666)).unwrap();
        assert!(applied(&base, &targets, &ask(&font)).is_err());
        assert!(!targets.configdir.join("run").exists());
    }

    // A draft that asks for a grant beside anything else, or for a grant
    // of a font file it does not name, is refused whole.
    #[test]
    fn a_grant_beside_anything_else_is_refused() {
        let base = base("alone");
        let (targets, font) = setup(&base);
        let draft = write_grant_draft(&base.0.join("drafts"), &ask(&font)).unwrap();
        let manifest = draft.join(MANIFEST);
        let text = std::fs::read_to_string(&manifest).unwrap();
        std::fs::write(&manifest, format!("{text}after\trestart\n")).unwrap();
        let helper = crate::specimen::Helper {
            program: PathBuf::from("/bin/false"),
            options: Vec::new(),
        };
        let runtime = Err("no runtime".to_owned());
        let refused =
            super::super::install::apply(&draft, &targets, &helper, &runtime, &mut Vec::new())
                .unwrap_err();
        assert_eq!(refused, words::GRANT_ALONE);
        let other = TrialGrant {
            font: "/usr/share/fonts/other.ttf".to_owned(),
            ..ask(&font)
        };
        assert_eq!(
            applied(&base, &targets, &other).unwrap_err(),
            words::grant_bad_font(&other.font)
        );
        assert!(!targets.configdir.join("run").exists());
    }

    // A test build's system targets never reach the host's run directory:
    // with no run directory named on the thread they have none, and with
    // one named they have that one, so no test connects to or writes under
    // a running vtium's `/run/vtium`.
    #[test]
    fn a_test_build_s_system_targets_reach_no_host_run_directory() {
        let system = Targets::system();
        assert!(system.is_system());
        assert_eq!(run_dir(&system), None);
        let base = base("system-run");
        let named = crate::places::with_run_dir(&base.0, || run_dir(&system));
        assert_eq!(named.as_deref(), Some(base.0.as_path()));
        for dir in [run_dir(&system), named].into_iter().flatten() {
            assert!(!dir.starts_with("/run"), "{}", dir.display());
        }
        // a grant for the system's targets with none named writes nothing
        let (_, font) = setup(&base);
        assert_eq!(
            apply(&ask(&font), &system, &mut Vec::new()),
            Err(words::NO_RUN_DIR.to_owned())
        );
    }

    // A run directory that the group or others can write gets no grant.
    #[test]
    fn a_run_directory_others_can_write_gets_no_grant() {
        let base = base("run-dir");
        let (targets, font) = setup(&base);
        let dir = targets.configdir.join("run/tty3");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o777)).unwrap();
        assert!(applied(&base, &targets, &ask(&font)).is_err());
        assert!(!dir.join(FILE).exists());
    }
}
