//! The person's editor and the questions a command asks, on a pty of the
//! tests' own: `vtium-config edit` and the TUI's Edit as text leave no
//! edit copy behind whatever signal comes while the editor runs, the
//! TUI's Edit as text lets a Ctrl+C typed in the editor reach the editor
//! alone, and `fonts --install-system` asks its question only where its
//! standard input and its standard output are both a terminal.
//!
//! Each wait is for a state the TUI reaches, bounded only so that a test
//! fails instead of hanging.
//!
//! References:
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 19: a command asks only at a terminal, and vtium-config checks the file again once the editor exits.

#[path = "common/checker.rs"]
mod checker;
#[path = "common/home.rs"]
mod home;
#[path = "common/pty.rs"]
mod pty;

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::AsFd;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use vtium_testscript as script;

const BIN: &str = env!("CARGO_BIN_EXE_vtium-config");

const INSTALLED: &str = "font-size=12\nversion = 1\n";

/// A configuration directory, its font sets' folder, a home for the
/// drafts, and the stand-in checker as `vtium`, all the test's own.
struct Fixture {
    root: PathBuf,
}

fn fixture(name: &str) -> Fixture {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("editor-signals")
        .join(name);
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("a fresh fixture");
    }
    for dir in ["etc/fonts", "home/state", "home/config", "sys", "udev/data"] {
        std::fs::create_dir_all(root.join(dir)).expect("the fixture");
    }
    std::fs::write(root.join("etc/vtium.conf"), INSTALLED).expect("vtium.conf");
    script::executable(&root.join("vtium"), checker::CHECKER);
    Fixture { root }
}

impl Fixture {
    fn path(&self, p: &str) -> PathBuf {
        self.root.join(p)
    }

    /// vtium-config with the fixture's options before `args`, and
    /// `editor` as the person's editor.
    fn command(&self, args: &[&str], editor: &Path) -> Command {
        let mut c = home::command(BIN);
        c.arg("--no-banner")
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
            .env(
                vtium_config_core::places::SYSTEM_CONFIGDIR,
                self.path("system"),
            )
            .env_remove("VISUAL")
            .env("EDITOR", editor);
        c
    }

    /// The editor at `editor`, a script that runs `body` with the copy as
    /// `$1`.
    fn editor(&self, body: &str) -> PathBuf {
        let editor = self.path("editor");
        script::executable(&editor, &format!("#!/bin/sh\n{body}"));
        editor
    }

    /// The edit copies under the fixture's state folder, which the editor
    /// gets and which vtium-config removes once the editor exits.
    fn edit_copies(&self) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut dirs = vec![self.path("home/state")];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("edit-"))
                {
                    found.push(path);
                }
            }
        }
        found
    }
}

/// A SIGTERM or a SIGHUP that comes while `vtium-config edit` runs the
/// person's editor ends the command once the editor has exited and the
/// command has removed the edit copy, so no copy stays in the state
/// folder. Both signals go to the whole process group, as a hangup of the
/// terminal sends them, and the editor holds them itself.
#[test]
fn a_sigterm_or_a_sighup_during_edit_leaves_no_edit_copy() {
    for signal in ["TERM", "HUP"] {
        let f = fixture(&format!("edit-{signal}"));
        let editor = f.editor(&format!("trap '' {signal}\nkill -{signal} 0\nexit 0\n"));
        let mut c = f.command(&["edit"], &editor);
        c.process_group(0);
        let ran = pty::run(c, "", pty::Stdout::Terminal);
        assert_eq!(
            ran.status, -1,
            "{signal}: ended by the signal: {}",
            ran.terminal
        );
        assert_eq!(f.edit_copies(), Vec::<PathBuf>::new(), "{signal}");
    }
}

/// `fonts --install-system` with its standard input a terminal and its
/// output sent to a file asks nothing, and prints the command it would
/// run, as it does with no terminal at all.
#[test]
fn install_system_with_its_output_in_a_file_asks_nothing() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    let f = fixture("install-system-piped");
    let mine = f.path("home/.local/share/fonts/MyMono.ttf");
    std::fs::create_dir_all(mine.parent().expect("a folder")).expect("the font's folder");
    std::fs::write(
        &mine,
        vtium_testfont::ttf::test_mono().build_with_version("1.0"),
    )
    .expect("the font");
    let editor = f.editor("exit 0\n");
    let c = f.command(
        &["fonts", "--install-system", mine.to_str().expect("a path")],
        &editor,
    );
    let ran = pty::run(c, "n\n", pty::Stdout::Pipe);
    let said = format!("{}{}", ran.stdout, ran.terminal);
    assert_eq!(ran.status, 0, "{said}");
    assert!(
        !said.contains(vtium_config_core::commands::words::RUN_IT),
        "{said}"
    );
    assert!(ran.stdout.contains("run\t"), "{said}");
}

/// The TUI on a pty of its own, with the pty as its controlling terminal,
/// and what it wrote there.
struct Tui {
    child: Child,
    master: File,
    written: Arc<Mutex<Vec<u8>>>,
}

impl Tui {
    /// Starts the TUI of `f` with `editor`, answers its requests at start
    /// as a terminal that answers only DA1 does, and waits for its first
    /// screen.
    fn start(f: &Fixture, editor: &Path) -> Tui {
        use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
        use std::os::unix::fs::OpenOptionsExt;
        let master =
            openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC).expect("a pty");
        grantpt(&master).expect("grantpt");
        unlockpt(&master).expect("unlockpt");
        rustix::termios::tcsetwinsize(
            &master,
            rustix::termios::Winsize {
                ws_row: 30,
                ws_col: 100,
                ws_xpixel: 0,
                ws_ypixel: 0,
            },
        )
        .expect("the grid");
        let name = ptsname(&master, Vec::new()).expect("ptsname");
        let slave = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(rustix::fs::OFlags::NOCTTY.bits() as i32)
            .open(name.to_str().expect("a path"))
            .expect("the slave");
        let tui = f.command(&["tui"], editor);
        let io = || Stdio::from(slave.as_fd().try_clone_to_owned().expect("dup"));
        let child = home::command("setsid")
            .arg("--ctty")
            .arg(tui.get_program())
            .args(tui.get_args())
            .envs(tui.get_envs().filter_map(|(k, v)| v.map(|v| (k, v))))
            .env_remove("VISUAL")
            .stdin(io())
            .stdout(io())
            .stderr(io())
            .spawn()
            .expect("setsid runs");
        drop(slave);
        let mut master = File::from(master);
        let written = Arc::new(Mutex::new(Vec::new()));
        let mut reader = master.try_clone().expect("dup");
        let into = Arc::clone(&written);
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 {
                    break;
                }
                into.lock().expect("the bytes").extend_from_slice(&buf[..n]);
            }
        });
        let tui = Tui {
            child,
            master: master.try_clone().expect("dup"),
            written,
        };
        tui.until("asked DA1", b"\x1b[c");
        master.write_all(b"\x1b[?62c").expect("DA1's answer");
        tui.until("drew its first screen", b"Quit");
        tui
    }

    /// Waits until the TUI has written `bytes` since it started.
    fn until(&self, what: &str, bytes: &[u8]) {
        self.until_shown(what, |written| {
            written.windows(bytes.len()).any(|w| w == bytes)
        });
    }

    /// Waits until the TUI has drawn `text`, which it may draw a word at
    /// a time, each word moved to its place.
    fn until_text(&self, what: &str, text: &str) {
        let words: String = text.split_whitespace().collect();
        self.until_shown(what, |written| {
            let shown: String = drawn(written).split_whitespace().collect();
            shown.contains(&words)
        });
    }

    fn until_shown(&self, what: &str, done: impl Fn(&[u8]) -> bool) {
        let start = now();
        while !done(&self.written.lock().expect("the bytes")) {
            assert!(
                now() - start < Duration::from_secs(60),
                "the TUI never {what}"
            );
            std::thread::yield_now();
        }
    }

    fn key(&mut self, bytes: &[u8]) {
        self.master.write_all(bytes).expect("a key");
    }

    /// The TUI's exit status, 128 and the signal's number where a signal
    /// ended it.
    fn status(mut self) -> i32 {
        let status = self.child.wait().expect("wait");
        status
            .code()
            .unwrap_or_else(|| 128 + status.signal().unwrap_or(0))
    }
}

/// The text in `written` with each control sequence taken out.
fn drawn(written: &[u8]) -> String {
    let text = String::from_utf8_lossy(written);
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            out.push(c);
            continue;
        }
        if chars.next() == Some('[') {
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        }
    }
    out
}

#[expect(clippy::disallowed_methods, reason = "the test bounds its waits")]
fn now() -> std::time::Instant {
    std::time::Instant::now()
}

/// File › Edit as text: Alt+F, then e.
const EDIT_AS_TEXT: &[u8] = b"\x1bfe";

/// The UI spec's every screen rule 19: a Ctrl+C or Ctrl+\\ typed while
/// the TUI's Edit as text runs the person's editor reaches the editor, not
/// the TUI, as a shell holds them while a program it ran has the terminal.
/// Once the editor exits, the TUI goes on, and q quits it as usual.
#[test]
fn a_ctrl_c_in_the_tui_s_editor_does_not_end_the_tui() {
    let f = fixture("tui-ctrl-c");
    let marker = f.path("edited");
    let editor = f.editor(&format!(
        "trap '' INT QUIT\nkill -INT 0\nkill -QUIT 0\ntouch {}\nexit 0\n",
        marker.display()
    ));
    let mut tui = Tui::start(&f, &editor);
    tui.key(EDIT_AS_TEXT);
    let start = now();
    while !marker.exists() {
        assert!(
            now() - start < Duration::from_secs(60),
            "the editor never ran"
        );
        std::thread::yield_now();
    }
    tui.until_text(
        "said the editor left the text",
        vtium_config_tui::editor::words::UNCHANGED,
    );
    tui.key(b"q");
    assert_eq!(tui.status(), 0);
    assert_eq!(f.edit_copies(), Vec::<PathBuf>::new());
}

/// A SIGTERM or a SIGHUP that comes while the TUI's Edit as text runs the
/// person's editor ends the TUI once the editor exits, and no edit copy
/// stays in the state folder.
#[test]
fn a_sigterm_or_a_sighup_during_the_tui_s_editor_leaves_no_edit_copy() {
    for (signal, n) in [("TERM", 15), ("HUP", 1)] {
        let f = fixture(&format!("tui-{signal}"));
        let editor = f.editor(&format!("trap '' {signal}\nkill -{signal} 0\nexit 0\n"));
        let mut tui = Tui::start(&f, &editor);
        tui.key(EDIT_AS_TEXT);
        assert_eq!(tui.status(), 128 + n, "{signal}");
        assert_eq!(f.edit_copies(), Vec::<PathBuf>::new(), "{signal}");
    }
}
