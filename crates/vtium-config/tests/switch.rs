//! `set` (ADR-1200 D5) on a real pty in raw mode, answered by the
//! console's own terminal: the request and the query written, the reply
//! read within the wait, and the terminal's mode put back.

#[path = "common/home.rs"]
mod home;

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::fd::AsFd;
use std::os::unix::fs::OpenOptionsExt;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{LocalModes, tcgetattr};
use vtium_config::switch::{Answer, Raw, WAIT, switch};
use vtium_config_terminal::raw::Timed;
use vtium_term::Terminal;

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
    (File::from(master), slave)
}

/// The console on `master`, as vtium answers: its terminal parses what
/// `set` writes, and a font asked for switches when it is in `built`.
/// Ends when the slave closes.
fn console(mut master: File, built: &'static [&'static str], ops: bool) -> JoinHandle<()> {
    thread::spawn(move || {
        let mut t = Terminal::new(80, 24, 0);
        t.set_font_ops(ops);
        assert!(t.set_font_name("vtium-builtin"));
        let mut buf = [0u8; 256];
        while let Ok(n @ 1..) = master.read(&mut buf) {
            let mut rest = &buf[..n];
            while !rest.is_empty() {
                let taken = t.input(rest);
                if let Some(name) = t.take_font_request()
                    && built.contains(&name.as_str())
                {
                    assert!(t.set_font_name(&name));
                }
                rest = &rest[taken..];
            }
            let replies = t.take_replies();
            if !replies.is_empty() && master.write_all(&replies).is_err() {
                break;
            }
        }
    })
}

#[expect(clippy::disallowed_methods, reason = "the test times the wait")]
fn now() -> Instant {
    Instant::now()
}

/// `set NAME` on a pty whose console takes `built`, under `ops`, waiting
/// `wait`.
fn run(name: &str, built: &'static [&'static str], ops: bool, wait: Duration) -> Answer {
    let (master, slave) = pair();
    let echo = |f: &File| {
        tcgetattr(f)
            .expect("tcgetattr")
            .local_modes
            .contains(LocalModes::ICANON | LocalModes::ECHO)
    };
    assert!(echo(&slave), "a pty starts cooked");
    let answering = console(master, built, ops);
    let answer = {
        let _raw = Raw::new(&slave).expect("raw mode");
        assert!(!echo(&slave), "raw while set reads");
        let deadline = now() + wait;
        switch(&mut Timed::new(slave.as_fd(), deadline), name, deadline).expect("the switch")
    };
    assert!(echo(&slave), "the mode before is put back");
    drop(slave);
    answering.join().expect("the console");
    answer
}

#[test]
fn a_frit_the_console_takes_switches_and_the_reply_names_it() {
    assert_eq!(
        run("tiny", &["tiny"], true, WAIT),
        Answer::Named("tiny".into())
    );
}

#[test]
fn a_frit_the_console_refuses_leaves_the_name_before() {
    assert_eq!(
        run("tiny", &[], true, WAIT),
        Answer::Named("vtium-builtin".into())
    );
}

#[test]
fn with_font_operations_off_no_reply_comes_within_the_wait() {
    let start = now();
    assert_eq!(
        run("tiny", &["tiny"], false, Duration::from_millis(300)),
        Answer::Silent
    );
    assert!(
        now() - start < Duration::from_secs(2),
        "the wait is bounded"
    );
}

/// `vtium-config ARGS`: the exit status and stderr.
fn cli(args: &[&str]) -> (i32, String) {
    let out = home::command(env!("CARGO_BIN_EXE_vtium-config"))
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("the binary runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn use_frit_takes_one_name() {
    let (status, err) = cli(&["use-frit"]);
    assert_eq!(status, 2, "{err}");
    let (status, err) = cli(&["use-frit", "a", "b"]);
    assert_eq!(status, 2, "{err}");
}

// Input left unread when raw mode ends, such as a reply that came late, is
// dropped, so it never reaches the shell's prompt.
#[test]
fn input_left_unread_is_dropped_before_the_mode_is_back() {
    let (mut master, slave) = pair();
    {
        let _raw = Raw::new(&slave).expect("raw mode");
        master.write_all(b"late\x1b]50;tiny\x07\n").expect("write");
        // the line discipline has taken the bytes once the slave can see them
        let start = now();
        while rustix::io::ioctl_fionread(&slave).expect("FIONREAD") == 0 {
            assert!(now() - start < Duration::from_secs(2), "no input came");
            std::thread::yield_now();
        }
    }
    assert_eq!(rustix::io::ioctl_fionread(&slave).expect("FIONREAD"), 0);
}

// A SIGTERM while `set` waits for an answer acts once the terminal's mode
// is back: the command ends by it, and the terminal is cooked again.
#[test]
fn a_sigterm_during_the_wait_ends_set_with_the_mode_back() {
    use std::os::fd::AsFd;
    use std::os::unix::process::ExitStatusExt;
    use std::process::Stdio;
    let (mut master, slave) = pair();
    // setsid --ctty makes the pty the command's controlling terminal, the
    // /dev/tty set opens
    let mut child = home::command("setsid")
        .args(["--ctty", env!("CARGO_BIN_EXE_vtium-config")])
        .args(["use-frit", "vtium-builtin"])
        .stdin(Stdio::from(
            slave.as_fd().try_clone_to_owned().expect("dup"),
        ))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("setsid runs");
    // the question of what the terminal is, then the signal while set
    // waits for its answer
    let mut got = Vec::new();
    let mut buf = [0u8; 64];
    while !got.windows(3).any(|w| w == b"\x1b[c") {
        let n = master.read(&mut buf).expect("the request");
        got.extend_from_slice(&buf[..n]);
    }
    let pid = rustix::process::Pid::from_raw(child.id() as i32).expect("a pid");
    rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("kill");
    let status = child.wait().expect("wait");
    assert_eq!(status.signal(), Some(15), "{status:?}");
    assert!(
        tcgetattr(&slave)
            .expect("tcgetattr")
            .local_modes
            .contains(LocalModes::ICANON | LocalModes::ECHO),
        "the mode before is back"
    );
}

// ADR-1200 D5: `use-frit` checks NAME against the frits, `NAME.vtfrit` in the
// frits' directory, and the built-in fonts; no store is read. A frit there
// passes the check, and the console's reply naming it ends the command 0.
#[test]
fn use_frit_names_a_frit_with_no_store() {
    use std::os::fd::AsFd;
    use std::process::Stdio;
    let frits = concat!(env!("CARGO_TARGET_TMPDIR"), "/vtium-config-set-frits");
    let _ = std::fs::remove_dir_all(frits);
    std::fs::create_dir_all(frits).expect("mkdir");
    std::fs::write(format!("{frits}/tiny.vtfrit"), "source=kbd:tiny\n").expect("frit");
    let (master, slave) = pair();
    let answering = console(master.try_clone().expect("dup"), &["tiny"], true);
    let out = home::command("setsid")
        .args([
            "--ctty",
            env!("CARGO_BIN_EXE_vtium-config"),
            "--frits",
            frits,
        ])
        .args(["use-frit", "tiny"])
        .stdin(Stdio::from(
            slave.as_fd().try_clone_to_owned().expect("dup"),
        ))
        .output()
        .expect("setsid runs");
    drop(slave);
    drop(master);
    let _ = answering.join();
    assert_eq!(
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned()
        ),
        (Some(0), "set\ttiny\n".to_owned()),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    // a name with no frit there and no built-in fails before the terminal
    // is touched, naming where frits are
    let (status, err) = cli(&["--frits", frits, "use-frit", "nosuch"]);
    assert_eq!(status, 1, "{err}");
    assert!(
        err.contains(&vtium_config_core::words::no_font_set_here(
            "nosuch",
            frits,
            &[]
        )),
        "{err}"
    );
}
