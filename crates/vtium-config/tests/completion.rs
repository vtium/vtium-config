//! Shell completion through the binary: the scripts committed under
//! `completions/` are the ones `vtium-config completion SHELL` prints,
//! `vtium-config complete` prints nothing and exits 0 when it cannot read
//! a file, and in zsh, bash and fish, each in a pty and under both of
//! vtium-config's names, a Tab offers the root's commands, the words of a
//! path three words deep and a look's name from the current draft.
//!
//! A shell this machine lacks is left out with a note on standard error,
//! but on CI, where the `CI` variable is set, every shell must be there:
//! CI's check jobs install zsh and fish, and `make ci-local` runs this
//! test in the same Ubuntu userland with both installed.
//!
//! Each wait is bounded only so that a test fails instead of hanging.
//!
//! References:
//! - ADR-1407 D8: the scripts, the staleness test, and `complete` never
//!   showing an error.
//! - ADR-1407 D9: each script completes the second name, `vtcfg`.

#[path = "common/home.rs"]
mod home;

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::fd::AsFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Output, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{Winsize, tcsetwinsize};
use vtium_config_core::complete::{NAMES, Shell};
use vtium_term::{Glyph, Terminal};

const BIN: &str = env!("CARGO_BIN_EXE_vtium-config");

/// How long a test waits for a screen or a process before it fails.
const BOUND: Duration = Duration::from_secs(60);

/// Leave room for one row per root command and its summary. Fish 3.7
/// uses only half the rows for the first page of completions.
const COLS: u16 = 160;
const ROWS: u16 = 96;

/// The prompt each shell is given, which the test waits for.
const PROMPT: &str = "ready>";

/// The folder the committed scripts are in.
fn completions() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("completions")
}

/// A folder of the test's own under the test target's temporary folder,
/// empty.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("completion-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A home under `dir` whose store holds the current draft `desk`, with the
/// looks alpha-look and beta-look, and a library with the look kept-look;
/// the variables that point vtium-config at it.
fn home_with_a_draft(dir: &Path) -> Vec<(&'static str, PathBuf)> {
    let home = dir.join("home");
    let store = home.join(".config/vtium");
    std::fs::create_dir_all(store.join("drafts")).unwrap();
    std::fs::write(
        store.join("drafts/desk.conf"),
        "version = 1\n\n[look alpha-look]\nfont-size = 11\n\n[look beta-look]\nfont-size = 14\n",
    )
    .unwrap();
    std::fs::write(store.join("vtium-config.conf"), "draft = desk\n").unwrap();
    std::fs::write(
        store.join("library.conf"),
        "version = 1\n\n[look kept-look]\nfont-size = 20\n",
    )
    .unwrap();
    let mut vars: Vec<(&'static str, PathBuf)> = home::vars().into_iter().collect();
    for (name, value) in &mut vars {
        match *name {
            "HOME" => *value = home.clone(),
            "XDG_CONFIG_HOME" => *value = home.join(".config"),
            "XDG_STATE_HOME" => *value = home.join(".local/state"),
            "XDG_CACHE_HOME" => *value = home.join(".cache"),
            "XDG_DATA_HOME" => *value = home.join(".local/share"),
            _ => {}
        }
    }
    vars
}

fn run(args: &[&str], vars: &[(&'static str, PathBuf)]) -> Output {
    home::command(BIN)
        .envs(vars.iter().cloned())
        .args(args)
        .output()
        .unwrap()
}

/// Each script committed under `completions/` is what `vtium-config
/// completion SHELL` prints, and the folder holds nothing else. Run with
/// `VTIUM_CONFIG_BLESS=1` to write the scripts again.
#[test]
fn each_committed_script_is_what_completion_prints() {
    let dir = completions();
    let mut stale = Vec::new();
    for shell in Shell::ALL {
        let o = home::command(BIN)
            .args(["completion", shell.name()])
            .output()
            .unwrap();
        assert_eq!(
            o.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&o.stderr)
        );
        let path = dir.join(shell.file());
        if std::fs::read(&path).ok().as_deref() == Some(&o.stdout[..]) {
            continue;
        }
        if std::env::var_os("VTIUM_CONFIG_BLESS").is_some() {
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(&path, &o.stdout).unwrap();
        } else {
            stale.push(path.display().to_string());
        }
    }
    assert!(
        stale.is_empty(),
        "{} differ from what vtium-config completion prints; rerun with VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config --test completion to write them again",
        stale.join(", ")
    );
    let mut files: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    files.sort();
    let mut want: Vec<String> = Shell::ALL.iter().map(|s| s.file().to_owned()).collect();
    want.sort();
    assert_eq!(files, want);
}

/// `completion` with no shell, or one it writes no script for, is a usage
/// error that names the card of `completion`.
#[test]
fn completion_names_the_shells_it_writes_for() {
    for args in [
        &["completion"][..],
        &["completion", "tcsh"],
        &["completion", "zsh", "bash"],
    ] {
        let o = home::command(BIN).args(args).output().unwrap();
        let err = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {err}");
        assert!(o.stdout.is_empty(), "{args:?}");
        assert!(err.contains("zsh"), "{args:?}: {err}");
        assert!(
            err.ends_with("Try vtium-config completion help.\n"),
            "{args:?}: {err}"
        );
    }
}

/// `complete` offers the current draft's looks, and when a file it reads
/// is a folder where a file belongs, it prints nothing and exits 0: the
/// settings that name the draft, the draft itself, and the library.
#[test]
fn complete_prints_nothing_and_exits_0_on_a_file_it_cannot_read() {
    let dir = scratch("unreadable");
    let vars = home_with_a_draft(&dir);
    let store = dir.join("home/.config/vtium");
    let o = run(&["complete", "--", "look", "set", ""], &vars);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&o.stdout),
        "alpha-look\nbeta-look\n"
    );
    for (file, words) in [
        ("vtium-config.conf", &["look", "set", ""][..]),
        ("drafts/desk.conf", &["look", "set", ""]),
        ("library.conf", &["library", "take", "look", ""]),
    ] {
        let path = store.join(file);
        let kept = std::fs::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        let args: Vec<&str> = ["complete", "--"]
            .into_iter()
            .chain(words.iter().copied())
            .collect();
        let o = run(&args, &vars);
        assert_eq!(o.status.code(), Some(0), "{file}");
        assert!(
            o.stdout.is_empty(),
            "{file}: {}",
            String::from_utf8_lossy(&o.stdout)
        );
        assert!(
            o.stderr.is_empty(),
            "{file}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        std::fs::remove_dir(&path).unwrap();
        std::fs::write(&path, kept).unwrap();
    }
}

/// bash offers a rule whose line holds `*` by its number, under
/// `nullglob` and under `failglob`: the script splits what `complete`
/// prints at line breaks alone, and never expands a line as a pattern of
/// file names, which `nullglob` would drop and `failglob` would stop on.
#[test]
fn bash_offers_a_rule_that_holds_a_star_under_nullglob_and_failglob() {
    let Some(bash) = shell("bash") else {
        return;
    };
    let dir = scratch("bash-glob");
    let vars = home_with_a_draft(&dir);
    std::fs::write(
        dir.join("home/.config/vtium/drafts/desk.conf"),
        "version = 1\n[rules]\ndisplay * -> main\n\n[display-group main]\n",
    )
    .unwrap();
    let script = completions().join(Shell::Bash.file());
    for option in ["nullglob", "failglob"] {
        let o = std::process::Command::new(&bash)
            .args(["--noprofile", "--norc", "-c"])
            .arg(format!(
                "shopt -s {option}\nsource {}\nCOMP_WORDS=({BIN} rule rm '')\nCOMP_CWORD=3\n_vtium_config\nprintf '<%s>\\n' \"${{COMPREPLY[@]}}\"\n",
                script.display()
            ))
            .current_dir(&dir)
            .env_clear()
            .envs(vars.iter().cloned())
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&o.stdout),
            "<1>\n",
            "{option}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
    }
}

/// A pty's master and its slave, neither the test's controlling terminal.
fn pair() -> (File, File) {
    let master =
        openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC).expect("a pty");
    grantpt(&master).expect("grantpt");
    unlockpt(&master).expect("unlockpt");
    let name = ptsname(&master, Vec::new()).expect("ptsname");
    let slave = OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(rustix::fs::OFlags::NOCTTY.bits() as i32)
        .open(name.to_str().expect("a path"))
        .expect("the slave");
    tcsetwinsize(
        &master,
        Winsize {
            ws_row: ROWS,
            ws_col: COLS,
            ws_xpixel: 0,
            ws_ypixel: 0,
        },
    )
    .expect("the grid");
    (File::from(master), slave)
}

/// The screen of `t` as text, one line a row.
fn screen_text(t: &Terminal) -> String {
    let s = t.screen();
    (0..s.rows())
        .map(|r| {
            let line = s.line(r).expect("a row");
            let text: String = line
                .cells()
                .iter()
                .map(|&c| match line.glyph(c) {
                    Glyph::Char(ch) => ch.to_string(),
                    Glyph::Cluster(s) => s.to_owned(),
                    Glyph::Empty => " ".to_owned(),
                })
                .collect();
            format!("{}\n", text.trim_end())
        })
        .collect()
}

/// An interactive shell on a pty, with vtium-term playing the terminal on
/// the master and answering the shell's queries.
struct Session {
    what: String,
    input: File,
    screens: mpsc::Receiver<String>,
    screen: String,
    child: Child,
}

impl Session {
    fn start(what: String, program: &Path, args: &[String], env: &[(String, PathBuf)]) -> Session {
        let (master, slave) = pair();
        let io = || Stdio::from(slave.as_fd().try_clone_to_owned().expect("dup"));
        let mut command = std::process::Command::new("setsid");
        command
            .args(["--ctty", "--wait"])
            .arg(program)
            .args(args)
            .env_clear()
            .envs(env.iter().map(|(k, v)| (k.as_str(), v.as_os_str())))
            .env("TERM", "xterm-256color")
            .env("LC_ALL", "C.UTF-8")
            .stdin(io())
            .stdout(io())
            .stderr(io());
        let child = command.spawn().expect("setsid runs");
        drop(command);
        drop(slave);
        let (tx, screens) = mpsc::channel();
        let mut reader = master.try_clone().expect("dup");
        std::thread::spawn(move || {
            let mut t = Terminal::new(usize::from(COLS), usize::from(ROWS), 0);
            let mut buf = [0u8; 4096];
            // the slave's last holder closing ends the reads with EIO
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                t.input(&buf[..n]);
                let replies = t.take_replies();
                if !replies.is_empty() && reader.write_all(&replies).is_err() {
                    break;
                }
                if tx.send(screen_text(&t)).is_err() {
                    break;
                }
            }
        });
        Session {
            what,
            input: master,
            screens,
            screen: String::new(),
            child,
        }
    }

    fn send(&mut self, bytes: &str) {
        self.input.write_all(bytes.as_bytes()).expect("the pty");
    }

    /// Waits until the screen shows what `done` looks for, and returns it.
    /// Each new screen restarts the bound, and the shell stops drawing
    /// once it has answered.
    fn wait(&mut self, what: &str, done: impl Fn(&str) -> bool) -> String {
        while !done(&self.screen) {
            match self.screens.recv_timeout(BOUND) {
                Ok(s) => self.screen = s,
                Err(_) => panic!("{}: no screen showed {what}:\n{}", self.what, self.screen),
            }
        }
        self.screen.clone()
    }

    /// Types `line` and a Tab, and waits for a screen with every one of
    /// `words` on it as a word.
    fn offers(&mut self, line: &str, words: &[&str]) {
        self.send(&format!("{line}\t"));
        let what = format!("{words:?} after {line:?} and a Tab");
        self.wait(&what, |s| {
            words.iter().all(|w| {
                s.split(|c: char| c.is_whitespace())
                    .any(|token| token == *w)
            })
        });
    }

    /// Types `line` and a Tab, and waits for the command line to read
    /// `completed`: the Tab completed the one word that fits.
    fn completes(&mut self, line: &str, completed: &str) {
        self.send(&format!("{line}\t"));
        let what = format!("{completed:?} after {line:?} and a Tab");
        self.wait(&what, |s| {
            s.lines()
                .any(|l| l.trim_end() == format!("{PROMPT} {}", completed.trim_end()))
        });
    }

    /// Ends the shell: it has a line of its own on it, and nothing else
    /// waits on it.
    fn end(mut self) {
        let _ = self.child.kill();
        let pid = self.child.id();
        let (exited, exit) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = exited.send(self.child.wait());
        });
        assert!(
            exit.recv_timeout(BOUND).is_ok(),
            "{}: the shell {pid} did not end",
            self.what
        );
    }
}

/// The shell `name` on PATH, or none, which fails the test on CI.
fn shell(name: &str) -> Option<PathBuf> {
    let found = std::env::var_os("PATH").and_then(|path| {
        std::env::split_paths(&path)
            .map(|d| d.join(name))
            .find(|p| p.is_file())
    });
    if found.is_none() {
        assert!(
            std::env::var_os("CI").is_none(),
            "{name} is not installed; CI's check jobs install zsh and fish for this test"
        );
        eprintln!(
            "{name} is not installed here, so its completion is not tried; make ci-local tries it"
        );
    }
    found
}

/// What each shell needs set up before the test types: its program, its
/// arguments, and files it reads.
fn setup(name: &str, program: &Path, dir: &Path) -> (PathBuf, Vec<String>) {
    let scripts = completions();
    let script = |s: Shell| scripts.join(s.file()).display().to_string();
    let args = match name {
        "zsh" => {
            let zdot = dir.join("zdot");
            std::fs::create_dir_all(&zdot).unwrap();
            std::fs::write(
                zdot.join(".zshrc"),
                format!(
                    "PS1='{PROMPT} '\nunsetopt PROMPT_SP\nfpath=({} $fpath)\nautoload -Uz compinit\ncompinit -u -D\n",
                    scripts.display()
                ),
            )
            .unwrap();
            // -d reads none of the system's startup files but zshenv, as
            // fish's --no-config reads none: Ubuntu's /etc/zsh/zshrc runs
            // compinit before this .zshrc does, without -u, and stops at a
            // question when a folder of the system's fpath is writable by
            // others, as on CI's runners. The .zshrc's own compinit -u
            // takes the folders as they are.
            vec!["-d".to_owned(), "-i".to_owned()]
        }
        "bash" => {
            let rc = dir.join("bashrc");
            std::fs::write(
                &rc,
                format!(
                    "PS1='{PROMPT} '\nbind 'set show-all-if-ambiguous on'\nbind 'set completion-query-items -1'\nbind 'set page-completions off'\nbind 'set bell-style none'\nsource {}\n",
                    script(Shell::Bash)
                ),
            )
            .unwrap();
            vec![
                "--noprofile".to_owned(),
                "--rcfile".to_owned(),
                rc.display().to_string(),
                "-i".to_owned(),
            ]
        }
        _ => {
            // as the packages install it: the one script under each name,
            // in a folder fish loads completions from by the command's name
            let vendor = dir.join("fish-completions");
            std::fs::create_dir_all(&vendor).unwrap();
            for n in NAMES {
                std::os::unix::fs::symlink(script(Shell::Fish), vendor.join(format!("{n}.fish")))
                    .unwrap();
            }
            vec![
                "--no-config".to_owned(),
                "--interactive".to_owned(),
                "--init-command".to_owned(),
                format!(
                    "set -g fish_greeting ''; set -g fish_complete_path {} $fish_complete_path; function fish_prompt; echo -n '{PROMPT} '; end",
                    vendor.display()
                ),
            ]
        }
    };
    (program.to_owned(), args)
}

/// In the shell `name`, under each of vtium-config's names: a Tab after
/// the name offers the root's commands and completes `comp` to
/// `completion` alone, since `complete` is hidden; `library take` offers
/// the kinds, a path three words deep; and `look set` offers the current
/// draft's looks, as `library take look` offers the library's.
fn completes_under_both_names(name: &str) {
    let Some(program) = shell(name) else {
        return;
    };
    let dir = scratch(name);
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::os::unix::fs::symlink(BIN, bin.join(NAMES[0])).unwrap();
    for n in &NAMES[1..] {
        std::os::unix::fs::symlink(NAMES[0], bin.join(n)).unwrap();
    }
    let mut env: Vec<(String, PathBuf)> = home_with_a_draft(&dir)
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v))
        .collect();
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut dirs = vec![bin];
    dirs.extend(std::env::split_paths(&path));
    env.push((
        "PATH".to_owned(),
        std::env::join_paths(dirs).unwrap().into(),
    ));
    if name == "zsh" {
        env.push(("ZDOTDIR".to_owned(), dir.join("zdot")));
    }
    let (program, args) = setup(name, &program, &dir);
    // each check in a shell of its own, so that no listing or line of
    // the check before it is still on the screen
    let check = |what: String, run: &dyn Fn(&mut Session)| {
        let mut s = Session::start(what, &program, &args, &env);
        s.wait("the prompt", |s| s.contains(PROMPT));
        run(&mut s);
        s.end();
    };
    for n in NAMES {
        let what = |check: &str| format!("{name}, {n}, {check}");
        check(what("the root"), &|s| {
            s.offers(&format!("{n} "), &["flow", "library", "tui"]);
        });
        check(what("the hidden command"), &|s| {
            s.completes(&format!("{n} comp"), &format!("{n} completion"));
        });
        check(what("a path three words deep"), &|s| {
            s.offers(
                &format!("{n} library take "),
                &["look", "display-group", "rule"],
            );
        });
        check(what("a look's name"), &|s| {
            s.offers(&format!("{n} look set "), &["alpha-look", "beta-look"]);
        });
        check(what("a library look's name"), &|s| {
            s.completes(
                &format!("{n} library take look k"),
                &format!("{n} library take look kept-look"),
            );
        });
    }
}

#[test]
fn zsh_completes_under_both_names() {
    completes_under_both_names("zsh");
}

#[test]
fn bash_completes_under_both_names() {
    completes_under_both_names("bash");
}

#[test]
fn fish_completes_under_both_names() {
    completes_under_both_names("fish");
}
