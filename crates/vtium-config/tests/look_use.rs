//! `vtium-config look use NAME` on a real pty in raw mode: its words, the
//! terminal's mode put back after each batch of questions, and input left
//! unread dropped before the shell sees it. The case
//! `looks/use-a-look-from-the-command-line` and the pty tests of
//! `tui_pty.rs` follow the trial itself through vtium's banner.

#[path = "common/home.rs"]
mod home;

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{LocalModes, tcgetattr};
use vtium_config_terminal::raw::Raw;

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

#[expect(clippy::disallowed_methods, reason = "the test times the wait")]
fn now() -> Instant {
    Instant::now()
}

/// A configuration folder of the test `name`'s own, whose vtium.conf has
/// the look big, and a home beside it for the drafts.
fn machine(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("look-use")
        .join(name);
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("etc")).expect("the configuration folder");
    std::fs::write(
        root.join("etc/vtium.conf"),
        "version = 1\n[look big]\nfont-size = 20\n[display-group console]\nvt = 5\n",
    )
    .expect("vtium.conf");
    root
}

/// `vtium-config look use WORDS...` on the machine at `root`, with no
/// terminal of its own.
fn look_use(root: &std::path::Path, words: &[&str]) -> std::process::Command {
    let mut c = home::command(env!("CARGO_BIN_EXE_vtium-config"));
    c.arg("--configdir")
        .arg(root.join("etc"))
        .arg("--sys")
        .arg(root.join("sys"))
        .arg("--udev-data")
        .arg(root.join("udev"))
        .args(["look", "use"])
        .args(words)
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("XDG_STATE_HOME", root.join("state"));
    c
}

/// `look use` takes one look's name, and a name the configuration lacks
/// is a usage error too.
#[test]
fn look_use_takes_one_look_the_configuration_has() {
    let root = machine("words");
    for words in [&[][..], &["big", "small"], &["huge"]] {
        let out = look_use(&root, words)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("the binary runs");
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{words:?}: {err}");
    }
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

// A SIGTERM while `look use` waits for the terminal's answer acts once
// the terminal's mode is back: the command ends by it, and the terminal
// is cooked again.
#[test]
fn a_sigterm_during_the_wait_ends_look_use_with_the_mode_back() {
    use std::os::fd::AsFd;
    use std::os::unix::process::ExitStatusExt;
    use std::process::Stdio;
    let root = machine("sigterm");
    let (mut master, slave) = pair();
    // setsid --ctty makes the pty the command's controlling terminal, the
    // /dev/tty look use opens
    let c = look_use(&root, &["big"]);
    let mut child = home::command("setsid")
        .arg("--ctty")
        .arg(c.get_program())
        .args(c.get_args())
        .envs(c.get_envs().filter_map(|(k, v)| v.map(|v| (k, v))))
        .stdin(Stdio::from(
            slave.as_fd().try_clone_to_owned().expect("dup"),
        ))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("setsid runs");
    // the question of what the terminal is, then the signal while look
    // use waits for its answer
    let mut got = Vec::new();
    let mut buf = [0u8; 64];
    while !got.windows(3).any(|w| w == b"\x1b[c") {
        let n = master.read(&mut buf).expect("the question");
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
