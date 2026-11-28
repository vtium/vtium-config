//! `vtium config tui --macro FILE`: the TUI plays a macro, a short text
//! file of keys and checks, on the screen or with no terminal at all.
//!
//! [`parse`] reads `tui`'s options: `--macro FILE`, `--macro -` for the
//! steps that arrive on standard input, `--live` and `--macro-debug DIR`.
//! [`run`] reads the macro, refuses a live run that the machine locks
//! out ([`lock`]), readies the TUI as `vtium config tui` does, and hands
//! both to vtium-config-tui's player. With a controlling terminal, the
//! TUI draws on it, `/dev/tty`, and reads the key that stops the macro
//! from it, so standard input stays free for `--macro -`. With none, as
//! under ssh with no terminal on the far side, the macro plays headless,
//! and each step's line and its result go to standard output.
//!
//! The exit status is 0 when every step passed, 1 when a step failed or
//! the run was refused, and 2 when the macro does not parse or the
//! options are wrong. In visible play, the status is the one the macro
//! left when the person quits the TUI.
//!
//! References:
//! - ADR-1208 D4: the options, `--macro -` on the controlling terminal,
//!   headless play with no terminal, and the exit statuses.
//! - ADR-1208 D5: a scratch copy unless the run is live, both `--live`
//!   and `Set Live` for a live run, and the lock `allow-macro-live` read
//!   from the installed vtium.conf under its owner and mode check, even
//!   with `--configdir`.
//! - ADR-1208 D6: `--macro-debug DIR`, which must not exist yet.
//! - ADR-1401 D10: the owner and mode check that vtium.conf passes.

use std::io::{BufReader, Write};
use std::path::{Path, PathBuf};

use vtium_config_core::places::Paths;
use vtium_config_tui::player::debug::Debug;
use vtium_config_tui::player::headless::{self, Played};
use vtium_config_tui::player::{Options, Outcome, Pace, Player};
use vtium_settings::Trust;

use crate::start::{Ready, Start};

/// The key of vtium.conf that locks live runs out.
pub const LOCK_KEY: &str = "allow-macro-live";

/// The controlling terminal, which visible play draws on.
const TTY: &str = "/dev/tty";

/// Where the macro's steps come from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum From {
    /// A macro file, read and checked whole before the first step.
    File(PathBuf),
    /// Standard input, `--macro -`, each line played as it arrives.
    Stdin,
}

/// What `tui`'s options ask for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    pub from: From,
    /// `--live`: play on the real configuration.
    pub live: bool,
    /// `--macro-debug DIR`.
    pub debug: Option<PathBuf>,
}

impl Asked {
    /// The macro's name as messages give it: the file's name, or `-`.
    fn name(&self) -> String {
        match &self.from {
            From::Stdin => "-".to_owned(),
            From::File(path) => path.file_name().map_or_else(
                || path.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            ),
        }
    }
}

/// Reads `tui`'s options `rest`: `None` when there are none, the plain
/// TUI's case, and the line of a usage error otherwise.
pub fn parse(rest: &[String]) -> Result<Option<Asked>, String> {
    let mut from = None;
    let mut live = false;
    let mut debug = None;
    let mut it = rest.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--macro" | "--macro-debug" => {
                let value = it.next().ok_or_else(|| format!("{arg} needs a value"))?;
                let taken = if arg == "--macro" {
                    let f = if value == "-" {
                        From::Stdin
                    } else {
                        From::File(value.into())
                    };
                    from.replace(f).is_some()
                } else {
                    debug.replace(PathBuf::from(value)).is_some()
                };
                if taken {
                    return Err(format!("{arg} is given twice"));
                }
            }
            "--live" => live = true,
            other => {
                return Err(format!(
                    "tui takes --macro FILE, --macro -, --live and --macro-debug DIR, not {other}"
                ));
            }
        }
    }
    match from {
        Some(from) => Ok(Some(Asked { from, live, debug })),
        None if live => Err("--live plays a macro, so it needs --macro".to_owned()),
        None if debug.is_some() => Err("--macro-debug needs --macro".to_owned()),
        None => Ok(None),
    }
}

/// Whether the machine lets a macro play live, by the switch
/// [`LOCK_KEY`] at the top level of the vtium.conf at `conf`, read under
/// `trust`'s owner and mode check. A missing file leaves the switch on,
/// its default. A file that fails the check, or that cannot be read,
/// refuses live runs, since the lock's state is then unknown. `Err` holds
/// the line that refuses.
pub fn lock(conf: &Path, trust: &Trust) -> Result<(), String> {
    match vtium_settings::read(conf, trust) {
        Ok(None) => Ok(()),
        Ok(Some(text)) => match vtium_settings::switch(&text, LOCK_KEY) {
            Some(false) => Err(format!(
                "vtium-config: live macro runs are off on this machine: {LOCK_KEY} is off in {}.",
                conf.display()
            )),
            Some(true) | None => Ok(()),
        },
        Err(rejected) => {
            let why = rejected
                .errors
                .first()
                .map_or_else(|| "it cannot be read".to_owned(), ToString::to_string);
            Err(format!(
                "vtium-config: live macro runs are off: {} does not pass its check ({why}), so whether {LOCK_KEY} allows them is unknown.",
                conf.display()
            ))
        }
    }
}

/// Plays the macro `asked` names, with the TUI readied from `paths` and
/// `devices` as `vtium config tui` readies it. Writes the farewell and
/// headless play's lines on `out`, and each refusal on `err`; returns the
/// exit status.
pub fn run(
    asked: &Asked,
    paths: &Paths,
    devices: &crate::flowcli::Devices,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let name = asked.name();
    // a macro file is read and checked whole before anything else, so a
    // typo on its last line stops the run before it starts
    let parsed = match &asked.from {
        From::File(path) => match read(path, &name) {
            Ok(m) => Some(m),
            Err(why) => return refuse(err, &why, 2),
        },
        From::Stdin => None,
    };
    // the lock comes from the installed vtium.conf whatever --configdir
    // names, so a folder of the person's choice cannot lift it
    if asked.live
        && let Err(why) = lock(Path::new(vtium_settings::CONF_FILE), &Trust::ROOT)
    {
        return refuse(err, &why, 1);
    }
    let tty = std::fs::OpenOptions::new().read(true).write(true).open(TTY);
    let visible = tty.is_ok();
    let mut options = Options::new(name, if visible { Pace::Visible } else { Pace::Off });
    options.live = asked.live;
    if asked.live {
        options.log = Some(Box::new(crate::journal::Journal::system()));
    }
    if let Some(dir) = &asked.debug {
        match Debug::create(dir) {
            Ok(d) => options.debug = Some(d),
            Err(why) => return refuse(err, &format!("vtium-config: {why}"), 1),
        }
    }
    if !visible {
        options.out = Some(Box::new(std::io::stdout()));
    }
    let mut player = match (&parsed, visible) {
        (Some(m), _) => match Player::new(m, options) {
            Ok(p) => p,
            Err(r) => return refuse(err, &r.why, r.status),
        },
        (None, true) => Player::stream(BufReader::new(std::io::stdin()), options),
        (None, false) => Player::blocking(BufReader::new(std::io::stdin()), options),
    };
    let ready = match crate::start::ready(paths, devices, Start::Tabs, err) {
        Ok(ready) => ready,
        Err(code) => return code,
    };
    let scratch = std::env::temp_dir();
    let played = match tty {
        Ok(tty) => on_terminal(tty, ready, &mut player, &scratch),
        Err(_) => {
            let Ready {
                tabs,
                shared,
                mut helper,
                ..
            } = ready;
            headless::headless(tabs, shared, &mut helper, &mut player, &scratch)
        }
    };
    match played {
        Ok(Played { status, line }) => {
            if let Some(line) = line {
                let _ = writeln!(out, "{line}");
            }
            // headless play wrote its refusal with its steps; visible play
            // says it on the shell once the terminal is back
            if visible && let Outcome::Refused { why, .. } = player.outcome() {
                let _ = writeln!(err, "{why}");
            }
            status
        }
        Err(e) => refuse(
            err,
            &format!("vtium-config: cannot use this terminal: {e}"),
            1,
        ),
    }
}

/// Plays on the controlling terminal `tty`, which the TUI takes for its
/// keys and its screen, and gives back as it was once the TUI leaves.
fn on_terminal(
    tty: std::fs::File,
    ready: Ready,
    player: &mut Player,
    scratch: &Path,
) -> std::io::Result<Played> {
    let Ready {
        tabs,
        shared,
        color,
        mut helper,
        ..
    } = ready;
    let input = tty.try_clone()?;
    let mut port = vtium_config_tui::port::tty::Tty::on(input.into(), tty.into())?;
    headless::visible(&mut port, tabs, shared, color, &mut helper, player, scratch)
}

/// Reads and parses the macro file at `path`, named `name` in messages,
/// reading at most the format's limit and one byte, so a file past it
/// fails on its size.
fn read(path: &Path, name: &str) -> Result<vtium_config_macro::Macro, String> {
    use std::io::Read;
    let limit = u64::try_from(vtium_config_macro::bounds::FILE_MAX)
        .unwrap_or(u64::MAX)
        .saturating_add(1);
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(limit).read_to_end(&mut bytes))
        .map_err(|e| {
            format!(
                "vtium-config: cannot read the macro {}: {e}",
                path.display()
            )
        })?;
    vtium_config_macro::parse_bytes(&bytes).map_err(|e| e.in_file(name).to_string())
}

/// Writes `why` on `err` and returns `status`.
fn refuse(err: &mut dyn Write, why: &str, status: u8) -> u8 {
    let _ = writeln!(err, "{why}");
    status
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    fn words(w: &[&str]) -> Vec<String> {
        w.iter().map(|s| (*s).to_owned()).collect()
    }

    /// Each option is read, and the wrong ones are usage errors.
    #[test]
    fn the_options_are_read_and_wrong_ones_are_refused() {
        assert_eq!(parse(&[]).unwrap(), None);
        assert_eq!(
            parse(&words(&[
                "--macro",
                "a.vtmacro",
                "--live",
                "--macro-debug",
                "d"
            ]))
            .unwrap(),
            Some(Asked {
                from: From::File("a.vtmacro".into()),
                live: true,
                debug: Some("d".into()),
            })
        );
        assert_eq!(
            parse(&words(&["--macro", "-"])).unwrap().map(|a| a.from),
            Some(From::Stdin)
        );
        for wrong in [
            &["--live"][..],
            &["--macro-debug", "d"],
            &["--macro"],
            &["--macro", "a", "--macro", "b"],
            &["--macro", "a", "--fast"],
            &["extra"],
        ] {
            assert!(parse(&words(wrong)).is_err(), "{wrong:?}");
        }
    }

    fn conf_dir(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("vtium-config-lock-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        // the folder belongs to the test's user, and nobody else writes it
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o700)).unwrap();
        d
    }

    fn trust(d: &Path) -> Trust {
        Trust::owner(rustix::process::geteuid().as_raw()).below(d)
    }

    fn write(d: &Path, text: &str, mode: u32) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let f = d.join("vtium.conf");
        std::fs::write(&f, text).unwrap();
        std::fs::set_permissions(&f, std::fs::Permissions::from_mode(mode)).unwrap();
        f
    }

    /// The switch off refuses live runs and names the key and the file;
    /// on, set or not, it lets them play; a missing file leaves the
    /// default, on.
    #[test]
    fn the_lock_off_in_vtium_conf_refuses_live_runs() {
        let d = conf_dir("off");
        let off = write(&d, "font-name=unifont\nno-allow-macro-live\n", 0o644);
        let why = lock(&off, &trust(&d)).unwrap_err();
        assert!(why.contains("allow-macro-live is off in"), "{why}");
        assert!(why.contains("vtium.conf"), "{why}");
        write(&d, "allow-macro-live\n", 0o644);
        assert_eq!(lock(&off, &trust(&d)), Ok(()));
        write(&d, "font-name=unifont\n", 0o644);
        assert_eq!(lock(&off, &trust(&d)), Ok(()));
        std::fs::remove_file(&off).unwrap();
        assert_eq!(lock(&off, &trust(&d)), Ok(()));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A vtium.conf that fails the owner and mode check refuses live
    /// runs, whatever it says, since its lock cannot be trusted.
    #[test]
    fn a_vtium_conf_that_fails_its_check_refuses_live_runs() {
        let d = conf_dir("writable");
        let f = write(&d, "allow-macro-live\n", 0o666);
        let why = lock(&f, &trust(&d)).unwrap_err();
        assert!(why.contains("does not pass its check"), "{why}");
        // owned by the test's user, so root's trust refuses it too
        write(&d, "allow-macro-live\n", 0o644);
        if !rustix::process::geteuid().is_root() {
            assert!(lock(&f, &Trust::ROOT.below(&d)).is_err());
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
