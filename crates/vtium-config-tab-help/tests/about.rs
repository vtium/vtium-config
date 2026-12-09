//! The About topic inside the TUI asks the terminal nothing. The TUI owns
//! the terminal while it runs: it reads the person's keys and the replies
//! to its own queries, so a probe from the Help tab would take those bytes
//! and write queries into the middle of a frame.
//!
//! The test starts a child process, this test binary's ignored test
//! `child`, in a session whose controlling terminal is a pty, with
//! standard input and output on it, as the TUI runs. There the banner draws
//! its picture, so the child lays out the About topic as the TUI would. A
//! thread on the pty's other end keeps every byte the child wrote, and the
//! test checks that no query is among them.
//!
//! References:
//! - ADR-1407 D6: the TUI's callers do not change what they do.
//! - ADR-1206 D2: the TUI pairs each reply with whoever asked.

use std::fs::{File, OpenOptions};
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use vtium_config_core::ui::Action;
use vtium_config_tab_help::HelpTab;
use vtium_config_tab_help::topics::{ABOUT, Entry};
use vtium_config_widgets::tab::Tab;

/// XTVERSION and DA1, the queries the probe of the terminal writes.
const QUERIES: [&[u8]; 2] = [b"\x1b[>q", b"\x1b[c"];

/// The child: in a TUI whose live console named vtium at start, it lays
/// out the Help tab's topics, About among them, and says on standard error
/// how many rows of the logo About holds, and how many of them draw in
/// direct color, which the banner uses on a vtium console.
#[test]
#[ignore = "the child process of the test below, which gives it a controlling terminal"]
fn child() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    shared.console.version = Some("vtium(0.1.0)".to_owned());
    let mut tab = HelpTab::new(true);
    let _ = tab.update(&shared, Action::of("down.view.help"));
    let rows: Vec<&str> = tab.entries().get(ABOUT).map_or(Vec::new(), |e| {
        e.iter()
            .filter_map(|e| match e {
                Entry::Art(row) => Some(row.as_str()),
                _ => None,
            })
            .collect()
    });
    let direct = rows.iter().filter(|r| r.contains("8;2;")).count();
    eprintln!("art rows: {} direct: {direct}", rows.len());
}

// The About topic draws the banner's picture in the TUI's terminal, and
// writes no query to that terminal: the Help tab takes the level the TUI
// already knows, here a vtium console's, so the picture draws in direct
// color though TERM names a terminal of 256 colors.
#[test]
fn the_about_topic_writes_no_query_to_the_terminal() {
    let master =
        openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC).expect("a pty");
    grantpt(&master).expect("grantpt");
    unlockpt(&master).expect("unlockpt");
    let path = ptsname(&master, Vec::new()).expect("ptsname");
    let slave = OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(rustix::fs::OFlags::NOCTTY.bits() as i32)
        .open(path.to_str().expect("a path"))
        .expect("the slave");
    let mut master = File::from(master);
    // a terminal that keeps what it is sent and answers nothing
    let terminal = thread::spawn(move || {
        let mut written = Vec::new();
        let mut buf = [0u8; 1024];
        while let Ok(n @ 1..) = master.read(&mut buf) {
            written.extend_from_slice(&buf[..n]);
        }
        written
    });
    let mut command = Command::new("setsid");
    command
        .arg("--ctty")
        .arg(std::env::current_exe().expect("the test binary"))
        .args([
            "child",
            "--exact",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
            "--color=never",
        ])
        .env("TERM", "xterm-256color")
        .env("LANG", "C.UTF-8")
        .env("COLUMNS", "100")
        .env_remove("LC_ALL")
        .env_remove("LC_CTYPE")
        .env_remove("NO_COLOR")
        .env_remove("COLORTERM")
        .env_remove("DPKG_MAINTSCRIPT_NAME")
        .stdin(Stdio::from(slave.try_clone().expect("dup")))
        .stdout(Stdio::from(slave))
        .stderr(Stdio::piped());
    let child = command.spawn().expect("setsid runs");
    // the command holds the slave given to the child: dropped, the child
    // holds the last one, and the terminal's thread ends when it exits
    drop(command);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || tx.send(child.wait_with_output()));
    // the child ends on its own; the bound only keeps a hung child from
    // hanging the test
    let out = rx
        .recv_timeout(Duration::from_secs(30))
        .expect("the child ends")
        .expect("the child's output");
    let written = terminal.join().expect("the terminal's thread");
    let said = String::from_utf8_lossy(&out.stderr);
    let (art, direct): (usize, usize) = said
        .lines()
        .find_map(|l| l.strip_prefix("art rows: ")?.split_once(" direct: "))
        .and_then(|(art, direct)| Some((art.parse().ok()?, direct.parse().ok()?)))
        .unwrap_or_else(|| panic!("the child said no count: {said}"));
    assert!(art > 0, "the About topic draws the logo here: {said}");
    assert_eq!(
        direct, art,
        "a vtium console draws the logo in direct color"
    );
    for query in QUERIES {
        assert!(
            !written.windows(query.len()).any(|w| w == query),
            "the Help tab wrote {query:?} to the terminal: {:?}",
            String::from_utf8_lossy(&written)
        );
    }
}
