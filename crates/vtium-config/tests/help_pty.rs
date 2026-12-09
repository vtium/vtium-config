//! The help cards through the binary, on a pty that is the binary's
//! controlling terminal: vtium-config probes the terminal once, before the
//! card, and styles the card by the level it finds. On a vtium console,
//! which vtium-term plays on the pty's master, the card is the native one;
//! under `NO_COLOR` it keeps its attributes and sends no color; on a
//! terminal that answers nothing, the card follows the one-second wait,
//! reads as the bare card, and no byte but the probe's queries and the
//! card reaches the terminal; and with standard output a pipe, as in
//! `vtium-config library help | cat`, nothing is asked and the card holds
//! no escape byte.
//!
//! Each wait is bounded only so that a test fails instead of hanging.
//!
//! References:
//! - ADR-1407 D5: when vtium-config probes, once per run and before the
//!   card, and the one-second wait.
//! - ADR-1407 D7: the same text at every level.

#[path = "common/home.rs"]
mod home;

use std::fs::{File, OpenOptions};
use std::io::Read;
use std::os::fd::AsFd;
use std::os::unix::fs::OpenOptionsExt;
use std::process::Stdio;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{LocalModes, Winsize, tcgetattr, tcsetwinsize};
use vtium_config_core::help::card::{self, Ask};
use vtium_config_terminal::probe::{Level, Support};
use vtium_config_terminal::query::{DA1, XTVERSION};
use vtium_config_terminal::raw::WAIT;
use vtium_term::{Glyph, Terminal};

/// How long a test waits for the binary to end before it fails.
const BOUND: Duration = Duration::from_secs(60);

/// Who plays the terminal on the pty's master.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Other {
    /// vtium-term's terminal, answering as a vtium console.
    Vtium,
    /// A terminal that reads and never answers.
    Silent,
}

/// What one run of the binary left.
struct Run {
    /// Every byte the binary wrote to the terminal, with the pty's `\r\n`
    /// read as `\n`.
    written: Vec<u8>,
    /// What the binary wrote to standard output when that was a pipe.
    piped: Vec<u8>,
    /// The terminal's screen as text, when vtium-term played it.
    screen: String,
    /// How long after the terminal read the probe's first byte the card's
    /// first byte came; none when the terminal was not asked.
    answered_in: Option<Duration>,
    /// Whether the pty is back in canonical mode with echo once the
    /// binary ended.
    cooked: bool,
}

#[expect(
    clippy::disallowed_methods,
    reason = "the test of the probe's wait measures how long the card took"
)]
fn now() -> Instant {
    Instant::now()
}

/// A pty's master and its slave, neither the test's controlling terminal,
/// 80 columns by 40 rows.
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
            ws_row: 40,
            ws_col: 80,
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

/// Runs `vtium-config ARGS` with the pty as its controlling terminal and
/// its standard input and error, and its standard output the pty or a
/// pipe; `other` plays the terminal, and `no_color` sets `NO_COLOR`.
fn run(args: &[&str], other: Other, stdout_is_pty: bool, no_color: bool) -> Run {
    let (master, slave) = pair();
    let io = || Stdio::from(slave.as_fd().try_clone_to_owned().expect("dup"));
    let mut command = home::command("setsid");
    command
        .args(["--ctty", "--wait", env!("CARGO_BIN_EXE_vtium-config")])
        .args(args)
        .env_remove("NO_COLOR")
        .env_remove("COLORTERM")
        .env("TERM", "xterm-256color")
        .env("LC_ALL", "C.UTF-8")
        .stdin(io())
        .stdout(if stdout_is_pty { io() } else { Stdio::piped() })
        .stderr(io());
    if no_color {
        command.env("NO_COLOR", "1");
    }
    let mut child = command.spawn().expect("setsid runs");
    // the command holds its copies of the slave until it is dropped
    drop(command);
    let mut pipe = child.stdout.take();
    let (done, ended) = mpsc::channel();
    let mut reader = master.try_clone().expect("dup");
    let player = std::thread::spawn(move || {
        let mut t = Terminal::new(80, 40, 0);
        t.set_version("vtium(test)").expect("printable");
        let mut written = Vec::new();
        let mut first: Option<Instant> = None;
        let mut card: Option<Instant> = None;
        let mut buf = [0u8; 4096];
        // the slave's last holder closing ends the reads with EIO
        while let Ok(n @ 1..) = reader.read(&mut buf) {
            let bytes = &buf[..n];
            first.get_or_insert_with(now);
            written.extend_from_slice(bytes);
            if card.is_none() && written.len() > XTVERSION.len() + DA1.len() {
                card = Some(now());
            }
            if other == Other::Vtium {
                t.input(bytes);
                let replies = t.take_replies();
                if !replies.is_empty() {
                    use std::io::Write;
                    reader.write_all(&replies).expect("answer");
                }
            } else {
                t.input(bytes);
                let _ = t.take_replies();
            }
        }
        let answered_in = first.zip(card).map(|(f, c)| c.duration_since(f));
        let _ = done.send(());
        (written, screen_text(&t), answered_in)
    });
    let piped = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(p) = pipe.as_mut() {
            p.read_to_end(&mut bytes).expect("the pipe");
        }
        bytes
    });
    let pid = child.id();
    let (exited, exit) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = exited.send(child.wait().expect("wait"));
    });
    let Ok(status) = exit.recv_timeout(BOUND) else {
        if let Some(pid) = rustix::process::Pid::from_raw(pid as i32) {
            let _ = rustix::process::kill_process(pid, rustix::process::Signal::KILL);
        }
        panic!("vtium-config {args:?} did not end within {BOUND:?}");
    };
    assert!(status.success(), "vtium-config {args:?}: {status}");
    let cooked = tcgetattr(&slave).is_ok_and(|m| {
        m.local_modes
            .contains(LocalModes::ICANON | LocalModes::ECHO)
    });
    drop(slave);
    ended.recv_timeout(BOUND).expect("the pty closes");
    let (written, screen, answered_in) = player.join().expect("the terminal");
    let text = String::from_utf8(written).expect("UTF-8");
    Run {
        written: text.replace("\r\n", "\n").into_bytes(),
        piped: piped.join().expect("the pipe"),
        screen,
        answered_in,
        cooked,
    }
}

/// The node `words` name.
fn node(words: &[&str]) -> &'static vtium_config_widgets::contract::CommandNode {
    match card::find(words) {
        Some(Ask::Card(n)) => n,
        _ => panic!("{words:?} names no card"),
    }
}

/// The first batch of the probe: XTVERSION, then DA1.
fn first_batch() -> Vec<u8> {
    [XTVERSION, DA1].concat()
}

/// `text` with every SGR and line size removed.
fn without_escapes(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('[') => for _ in chars.by_ref().take_while(|c| !c.is_ascii_alphabetic()) {},
            Some('#') => {
                chars.next();
            }
            other => panic!("ESC {other:?} in a card"),
        }
    }
    out
}

/// On a vtium console the card is the native one, after the probe's one
/// batch, and the console shows its text: the escape sequences styled it
/// and none showed as text.
#[test]
fn a_vtium_console_gets_the_native_card() {
    let leaf = node(&["library", "take", "look"]);
    let r = run(
        &["library", "take", "look", "help"],
        Other::Vtium,
        true,
        false,
    );
    let native = Support {
        level: Level::Native,
        color: true,
        curly: true,
        underline_color: true,
    };
    let card = card::styled(leaf, 80, native);
    let mut want = first_batch();
    want.extend_from_slice(card.trim_end().as_bytes());
    want.push(b'\n');
    assert_eq!(
        String::from_utf8_lossy(&r.written),
        String::from_utf8_lossy(&want)
    );
    assert!(card.starts_with("\x1b#3"));
    assert!(
        r.screen
            .contains("Usage: vtium-config library take look NAME\n")
    );
    assert!(
        r.screen
            .contains("Example: vtium-config library take look big\n")
    );
    assert!(
        !r.screen.contains('['),
        "an escape shows as text:\n{}",
        r.screen
    );
    assert!(r.cooked);
}

/// Under `NO_COLOR` a vtium console's card keeps its bold, its curly
/// underlines and its double-size title, and sends no color.
#[test]
fn no_color_keeps_the_attributes_and_sends_no_color() {
    let r = run(
        &["library", "take", "look", "help"],
        Other::Vtium,
        true,
        true,
    );
    let text = String::from_utf8(r.written).expect("UTF-8");
    let card = text
        .strip_prefix(std::str::from_utf8(&first_batch()).expect("ASCII"))
        .expect("the probe's batch first");
    assert!(card.starts_with("\x1b#3\x1b[1mvtium-config library take look\x1b[0m\n\x1b#4"));
    let params: Vec<&str> = card
        .split("\x1b[")
        .skip(1)
        .filter_map(|s| s.split_once('m'))
        .flat_map(|(p, _)| p.split(';'))
        .collect();
    for kept in ["1", "4:3", "3", "2"] {
        assert!(params.contains(&kept), "SGR {kept} is gone: {params:?}");
    }
    for p in &params {
        let head: u16 = p
            .split(':')
            .next()
            .unwrap_or_default()
            .parse()
            .expect("a number");
        assert!(
            !matches!(head, 30..=49 | 58 | 59 | 90..=107),
            "a color under NO_COLOR: {p}"
        );
    }
}

/// On a terminal that answers nothing, the card comes once the probe's
/// one-second wait ends, reads as the bare card, and nothing but the
/// probe's one batch and the card reaches the terminal; the terminal's
/// mode comes back.
#[test]
fn a_silent_terminal_gets_the_card_after_the_wait_and_no_stray_bytes() {
    let library = node(&["library"]);
    let r = run(&["library", "help"], Other::Silent, true, false);
    let text = String::from_utf8(r.written).expect("UTF-8");
    let card = text
        .strip_prefix(std::str::from_utf8(&first_batch()).expect("ASCII"))
        .expect("the probe's one batch, then the card");
    assert_eq!(
        without_escapes(card),
        format!("{}\n", card::card(library, 80).trim_end())
    );
    assert!(
        card.contains("\x1b[1m"),
        "partial styles the card from TERM"
    );
    let took = r.answered_in.expect("the terminal was asked");
    assert!(
        took <= WAIT + Duration::from_millis(500),
        "the card came {took:?} after the queries"
    );
    assert!(r.cooked, "the terminal's mode did not come back");
}

/// With standard output a pipe, as in `vtium-config library help | cat`,
/// vtium-config asks the terminal nothing, and the card holds no escape
/// byte: it is the bare card at a pipe's width.
#[test]
fn a_pipe_gets_the_bare_card_and_the_terminal_is_not_asked() {
    let r = run(&["library", "help"], Other::Vtium, false, false);
    assert!(
        r.written.is_empty(),
        "{:?}",
        String::from_utf8_lossy(&r.written)
    );
    assert!(!r.piped.contains(&0x1b));
    assert_eq!(
        String::from_utf8(r.piped).expect("UTF-8"),
        format!("{}\n", card::card(node(&["library"]), 78).trim_end())
    );
}
