//! The copies that vtium-config hands the console's check carry the mode
//! Save installs the files with, so the check of a draft judges vtium.conf
//! as it will be installed.
//!
//! A console built with the feature `split` runs its drawing process as
//! the account `vtium`, and `vtium check-config` refuses a vtium.conf that
//! account could not read. vtium-config checks a draft by copying its
//! vtium.conf into a private folder of its own, and Save installs
//! vtium.conf with mode 0644. A copy of mode 0600 made the check of every
//! draft report a false error on a machine with that account. The check
//! judges no font set or color scheme by that account. The stand-in console here applies the
//! drawing process's rule for an account that neither owns the file nor
//! belongs to its group, which is the case on such a machine: the file's
//! others' read bit must be set.
//!
//! References:
//! - ADR-1400 D4, "vtium.conf under the split": check-config warns when the drawing process's account cannot read vtium.conf.
//! - ADR-1403 D8, "What `install` does": both checks of an install read copies of the draft's files.

#[path = "common/home.rs"]
mod home;
use vtium_testscript as script;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_vtium-config");

const INSTALLED: &str = "font-size=12\nversion = 1\n[display-group desk]\n[rules]\ndisplay * -> desk\ninput class:keyboard -> roaming\n";

/// The stand-in console. It logs the mode of the vtium.conf it checks and
/// of each `--with-frit` and `--with-palette` file, and refuses a
/// vtium.conf whose others' read bit is off with the words of the real
/// check, as the drawing process's account then could not read it.
const CHECKER: &str = r#"#!/bin/sh
[ "$1" = check-config ] || exit 9
shift
log="${0%/*}/log"
prev=
file=
for a in "$@"; do
  case "$prev" in
    --with-frit) echo "frit $(stat -c %a "$a")" >> "$log" ;;
    --with-palette) echo "palette $(stat -c %a "$a")" >> "$log" ;;
    --configdir|--without-frit|--without-palette) ;;
    *) case "$a" in -*) ;; *) file=$a ;; esac ;;
  esac
  prev=$a
done
[ -n "$file" ] || exit 0
mode=$(stat -c %a "$file")
echo "conf $mode" >> "$log"
case "$mode" in
  *[4567]) exit 0 ;;
esac
echo "$file: after the install, vtium's rendering process could not read this file. The rendering process runs as the account vtium, and the file's mode 0$mode does not let that account read the file. Install the file with mode 644, so that every account can read the file." >&2
exit 1
"#;

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Fixture {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("drawer-reads")
            .join(name);
        if root.exists() {
            std::fs::remove_dir_all(&root).expect("a fresh fixture");
        }
        for dir in ["etc/fonts", "home", "sys", "udev/data", "run"] {
            std::fs::create_dir_all(root.join(dir)).expect("the fixture");
        }
        std::fs::set_permissions(root.join("run"), std::fs::Permissions::from_mode(0o700))
            .expect("the runtime folder's mode");
        std::fs::write(root.join("etc/vtium.conf"), INSTALLED).expect("vtium.conf");
        script::executable(&root.join("vtium"), CHECKER);
        Fixture { root }
    }

    fn path(&self, p: &str) -> PathBuf {
        self.root.join(p)
    }

    /// Runs the binary with `args` in the fixture's own directories, under
    /// the umask 077 that `sudo` may keep from a person's shell, and
    /// returns its status and what it said.
    fn run(&self, args: &[&str]) -> (i32, String) {
        let mut c: Command = home::command("/bin/sh");
        c.arg("-c")
            .arg("umask 077; exec \"$0\" \"$@\"")
            .arg(BIN)
            .arg("--configdir")
            .arg(self.path("etc"))
            .arg("--frits")
            .arg(self.path("etc/fonts"))
            .arg("--vtium")
            .arg(self.path("vtium"))
            .arg("--sys")
            .arg(self.path("sys"))
            .arg("--udev-data")
            .arg(self.path("udev/data"))
            .args(args)
            .env("HOME", self.path("home"))
            .env("XDG_CONFIG_HOME", self.path("home/config"))
            .env("XDG_STATE_HOME", self.path("home/state"))
            .env("XDG_RUNTIME_DIR", self.path("run"))
            .stdin(Stdio::null());
        let o = c.output().expect("the binary runs");
        let said = format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        );
        (o.status.code().unwrap_or(-1), said)
    }

    /// Puts `file` with `text` in the draft desk's folder `folder`, as the
    /// TUI's document keeps a change there.
    fn keep(&self, folder: &str, file: &str, text: &str) {
        let dir = self.path(&format!("home/config/vtium/drafts/desk.{folder}"));
        std::fs::create_dir_all(&dir).expect("the folder");
        std::fs::write(dir.join(file), text).expect("a change");
    }
}

/// A draft with a new font set and a new color scheme passes the check of
/// the draft and the install's own check, and installs, on a machine whose
/// drawing process runs as an account that does not own the copies: each
/// copy of vtium.conf the checks read has mode 0644, as Save installs it,
/// whatever the umask.
#[test]
fn both_checks_of_a_draft_judge_the_copies_by_the_mode_save_installs() {
    let f = Fixture::new("install");
    let (status, said) = f.run(&["draft", "new", "desk"]);
    assert_eq!(status, 0, "{said}");
    f.keep("frits", "mine.vtfrit", "source=builtin:unscii-8\n");
    f.keep("palettes", "mine.palette", "background = #202020\n");
    // a change checks the draft and says what the check found
    let (status, said) = f.run(&["set", "font-size", "14"]);
    assert_eq!(status, 0, "the check of the draft: {said}");
    assert!(
        !said.contains("rendering process"),
        "the check of the draft: {said}"
    );
    let (status, said) = f.run(&["install"]);
    assert_eq!(status, 0, "the install: {said}");
    assert!(!said.contains("rendering process"), "the install: {said}");
    let log = std::fs::read_to_string(f.path("log")).expect("the stand-in's log");
    let lines: Vec<&str> = log.lines().collect();
    // the check after the change, the install's check of the draft and
    // the install's own check of its bundle each read a copy of vtium.conf
    let conf: Vec<&str> = lines
        .iter()
        .filter_map(|l| l.strip_prefix("conf "))
        .collect();
    assert_eq!(conf, ["644", "644", "644"], "{log}");
    // the font set and the color scheme: the draft's own file in the first
    // two checks, then the install's copies of mode 0600 in its private
    // folder. The console judges only vtium.conf by the drawing process's
    // account, so these copies raise no problem
    for kind in ["frit ", "palette "] {
        let modes: Vec<&str> = lines.iter().filter_map(|l| l.strip_prefix(kind)).collect();
        assert_eq!(modes.len(), 3, "{kind}: {log}");
        assert_eq!(modes.last(), Some(&"600"), "{kind}: {log}");
    }
    assert_eq!(
        std::fs::read_to_string(f.path("etc/fonts/mine.vtfrit")).ok(),
        Some("source=builtin:unscii-8\n".to_owned())
    );
}

/// A vtium.conf installed by hand with mode 0600 keeps its warning. An
/// install that changes only a font set leaves that file as it is, so its
/// own check reads a copy with the installed file's mode, and the check
/// refuses the installed file, as `vtium check-config` does when a person
/// runs the command the refusal names.
#[test]
fn an_installed_vtium_conf_of_mode_0600_is_still_warned_of() {
    let f = Fixture::new("installed-0600");
    std::fs::set_permissions(
        f.path("etc/vtium.conf"),
        std::fs::Permissions::from_mode(0o600),
    )
    .expect("the installed file's mode");
    let (status, said) = f.run(&["draft", "new", "desk"]);
    assert_eq!(status, 0, "{said}");
    f.keep("frits", "mine.vtfrit", "source=builtin:unscii-8\n");
    let (status, said) = f.run(&["install"]);
    assert_ne!(status, 0, "the install: {said}");
    assert!(
        said.contains("the installed vtium.conf: vtium check-config refused the file"),
        "the install: {said}"
    );
    let log = std::fs::read_to_string(f.path("log")).expect("the stand-in's log");
    let conf: Vec<&str> = log
        .lines()
        .filter_map(|l| l.strip_prefix("conf "))
        .collect();
    // the check of the draft judges its vtium.conf as Save would install
    // it, and the install's own check judges the installed file it keeps
    assert_eq!(conf, ["644", "600"], "{log}");
}
