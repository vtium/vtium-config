//! The real binary on a pty: `vtium-config tui` runs its TUI with the pty
//! as its controlling terminal, and on the other side the console's own
//! terminal, vtium-term, answers as a vtium console does: XTVERSION, DA1,
//! and OSC 50 under `allow-font-ops`, switching to a font it takes and
//! naming the font it draws in each reply. It takes the request for the
//! trial of a look whether font operations are on or off, draws the
//! look's font where it takes it, and reports the trial running until
//! the test presses a key in its banner ([`Console::banner`]). The test types keys into the
//! pty, records every byte the TUI writes, and reads the terminal's screen
//! as text. The TUI is the one the binary builds from vtium-config-tui's
//! shell and the six tab crates; it opens on the Flow tab.
//!
//! Each wait is for a state the console reaches, bounded only so that a
//! test fails instead of hanging.
//!
//! References:
//! - ADR-1201 D8: the binary's own tests on a pty.
//! - ADR-1201 D4: the requests at start.
//! - The UI spec's rules on every screen, rules 4, 5 and 10 (docs/design-notes/vtium-config/ui-spec/every-screen.md): Use asks vtium for the trial of a look, vtium's banner confirms it, and leaving gives the console nothing back.
//! - ADR-1403 D11: the tabs, the Alt letters, Save through its review, and quitting.

#[path = "common/home.rs"]
mod home;

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::fd::AsFd;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{LocalModes, Winsize, tcgetattr, tcsetwinsize};
use vtium_config::words as w;
use vtium_config_core::ui::Live;
use vtium_term::{Glyph, Terminal, TrialOutcome};

#[path = "common/console.rs"]
mod console_bin;

use vtium_testscript as script;

/// A pty's master and its slave, neither the test's controlling terminal.
fn pair(cols: u16, rows: u16) -> (File, File) {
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
            ws_row: rows,
            ws_col: cols,
            ws_xpixel: 0,
            ws_ypixel: 0,
        },
    )
    .expect("the grid");
    (File::from(master), slave)
}

/// What the console has seen.
#[derive(Default)]
struct Seen {
    /// Every byte the TUI wrote.
    written: Vec<u8>,
    screen: String,
    /// The font set the console draws in: the last switch it took.
    font: String,
    /// The pty closed.
    closed: bool,
    /// For each read that held an OSC 50 switch, how many it held.
    switches_per_read: Vec<usize>,
    /// The NULs the test wrote to the terminal that the console has read.
    marks: usize,
    /// The grid the console takes after its next read ([`Console::resize`]).
    resize: Option<(u16, u16)>,
    /// How many resizes the console has taken.
    resized: usize,
    /// The look whose trial runs, and the font the console drew before
    /// it, until a key in the banner answers the trial.
    trial: Option<(String, String)>,
    /// The key the test pressed in the banner, which the console answers
    /// the trial with at its next read ([`Console::banner`]).
    banner: Option<String>,
}

/// The console on a pty's master.
struct Console {
    seen: Arc<(Mutex<Seen>, Condvar)>,
    master: File,
    /// Ends when every end of the pty closes.
    _thread: JoinHandle<()>,
}

/// How the stand-in on the master answers.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// vtium, with font operations on or off.
    Vtium { ops: bool },
    /// vtium with font operations on and kitty graphics on, as a console
    /// built with images draws pictures.
    #[cfg(feature = "kitty-check")]
    Pictures,
    /// A terminal that answers DA1 alone.
    Da1Only,
}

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

impl Console {
    fn start(
        master: File,
        cols: usize,
        rows: usize,
        kind: Kind,
        takes: &'static [&'static str],
    ) -> Console {
        let seen: Arc<(Mutex<Seen>, Condvar)> = Arc::default();
        let mut reader = master.try_clone().expect("dup");
        let shared = Arc::clone(&seen);
        let thread = std::thread::spawn(move || {
            let mut t = Terminal::new(cols, rows, 0);
            t.set_version("vtium(test)").expect("printable");
            #[cfg(feature = "kitty-check")]
            if kind == Kind::Pictures {
                use vtium_term::ImageString;
                use vtium_term::images::{Kitty, Switches};
                t.screen_mut().set_image_limit(1 << 26);
                t.screen_mut().set_image_cell(8, 16).expect("a cell");
                t.set_image_switches(Switches {
                    sixel: false,
                    kitty: true,
                    iterm2: false,
                });
                t.set_image_handler(ImageString::Kitty, Some(Box::new(Kitty::default())));
            }
            #[cfg(feature = "kitty-check")]
            let ops = matches!(kind, Kind::Vtium { ops: true } | Kind::Pictures);
            #[cfg(not(feature = "kitty-check"))]
            let ops = matches!(kind, Kind::Vtium { ops: true });
            t.set_font_ops(ops);
            assert!(t.set_font_name("unifont"));
            // The console keeps the name of the font set it draws in as it
            // takes each switch, rather than asking its terminal with an OSC
            // 50 query after each read. A read can end partway through a
            // sequence the TUI wrote, and a query fed to the terminal then
            // would cut that sequence short, so the rest of it would show as
            // text on the screen.
            let mut font = "unifont".to_owned();
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                // a NUL is the test's mark (`drained`), which the TUI never
                // writes, so the console counts it and drops it
                let marks = buf[..n].iter().filter(|&&b| b == 0).count();
                let kept: Vec<u8> = buf[..n].iter().copied().filter(|&b| b != 0).collect();
                let bytes = &kept[..];
                let mut replies = Vec::new();
                match kind {
                    Kind::Da1Only => {
                        t.input(bytes);
                        let _ = t.take_replies();
                        if bytes.windows(3).any(|w| w == b"\x1b[c") {
                            replies = b"\x1b[?62c".to_vec();
                        }
                    }
                    // vtium, with or without pictures
                    _ => {
                        // a key pressed in the banner answers the trial
                        // that runs: k keeps the look, any other key puts
                        // back the font from before it
                        let pressed = {
                            let mut s = shared.0.lock().expect("the lock");
                            match (s.banner.is_some(), s.trial.is_some()) {
                                (true, true) => s.banner.take().zip(s.trial.take()),
                                _ => None,
                            }
                        };
                        if let Some((key, (look, before))) = pressed {
                            if key == "k" {
                                assert!(t.set_trial_outcome(TrialOutcome::Kept, &look));
                            } else {
                                assert!(t.set_trial_outcome(TrialOutcome::Reverted, &look));
                                assert!(t.set_font_name(&before));
                                font = before;
                            }
                        }
                        let mut rest = bytes;
                        while !rest.is_empty() {
                            let taken = t.input(rest);
                            // as the console does: a plain switch to a
                            // font it takes
                            if let Some(name) = t.take_font_request()
                                && takes.contains(&name.as_str())
                            {
                                assert!(t.set_font_name(&name));
                                font.clone_from(&name);
                            }
                            // the trial of a look: the console draws the
                            // look's font where it takes it, and the trial
                            // runs until a key in the banner answers it
                            if let Some(text) = t.take_look_trial() {
                                let (look, wants) = look_of(&text);
                                let drawn = wants.unwrap_or_else(|| font.clone());
                                if takes.contains(&drawn.as_str()) {
                                    assert!(t.set_trial_outcome(TrialOutcome::Running, &look));
                                    assert!(t.set_font_name(&drawn));
                                    let before = std::mem::replace(&mut font, drawn);
                                    shared.0.lock().expect("the lock").trial = Some((look, before));
                                } else {
                                    assert!(t.set_trial_outcome(TrialOutcome::Inactive, &look));
                                }
                            }
                            rest = &rest[taken..];
                        }
                        replies = t.take_replies();
                    }
                }
                {
                    let (lock, cv) = &*shared;
                    let mut s = lock.lock().expect("the lock");
                    s.written.extend_from_slice(bytes);
                    s.marks += marks;
                    let sets = String::from_utf8_lossy(bytes)
                        .split("\x1b]50;")
                        .skip(1)
                        .filter(|r| !r.starts_with('?') && !r.starts_with("trial:"))
                        .count();
                    if sets > 0 {
                        s.switches_per_read.push(sets);
                    }
                    s.screen = screen_text(&t);
                    s.font.clone_from(&font);
                    // as vtium sizes a console whose grid changed: the
                    // terminal first, then the pty, which sends the TUI
                    // SIGWINCH
                    if let Some((cols, rows)) = s.resize.take() {
                        t.resize(cols.into(), rows.into());
                        tcsetwinsize(
                            &reader,
                            Winsize {
                                ws_row: rows,
                                ws_col: cols,
                                ws_xpixel: 0,
                                ws_ypixel: 0,
                            },
                        )
                        .expect("the grid");
                        s.screen = screen_text(&t);
                        s.resized += 1;
                    }
                    cv.notify_all();
                }
                if !replies.is_empty() && reader.write_all(&replies).is_err() {
                    break;
                }
            }
            let (lock, cv) = &*shared;
            lock.lock().expect("the lock").closed = true;
            cv.notify_all();
        });
        Console {
            seen,
            master,
            _thread: thread,
        }
    }

    /// Waits until `done` holds of what the console has seen, and returns
    /// the screen on which it held.
    ///
    /// The TUI paints its screen row by row in one write, and the console
    /// may read that write in pieces, so a screen can hold the top of a new
    /// frame and the bottom of the old one, with one row cut partway. A
    /// test therefore waits until every text it checks is on the screen,
    /// and checks the screen this returns rather than reading it again.
    ///
    /// The wait is bounded only so that a broken test fails instead of
    /// hanging. The bound is generous because the gates run many test
    /// binaries at once on every core, and a loaded machine can take
    /// several seconds to show a frame.
    fn until(&self, what: &str, done: impl Fn(&Seen) -> bool) -> String {
        let (lock, cv) = &*self.seen;
        let guard = lock.lock().expect("the lock");
        let (guard, timeout) = cv
            .wait_timeout_while(guard, Duration::from_secs(60), |s| !done(s))
            .expect("the lock");
        assert!(
            !timeout.timed_out(),
            "never {what}; the screen:\n{}\nwritten: {:?}",
            guard.screen,
            String::from_utf8_lossy(&guard.written)
        );
        guard.screen.clone()
    }

    /// Waits until the console has read every byte written to the
    /// terminal before now. A NUL written to the terminal arrives after
    /// every byte written before it, so the test writes one and waits for
    /// the console to read it, or for the console to have closed, after
    /// which it reads nothing more.
    fn drained(&self, slave: &File) {
        let before = self.seen.0.lock().expect("the lock").marks;
        let mut out = slave;
        out.write_all(&[0]).expect("a mark");
        self.until("read everything written to the terminal", |s| {
            s.marks > before || s.closed
        });
    }

    /// Resizes the console to `cols` by `rows`, as vtium does when a new
    /// font changes its grid, once it has read every byte written to the
    /// terminal before now, and waits until it has: the console's thread
    /// takes the resize after the test's mark ([`Console::drained`]).
    fn resize(&self, slave: &File, cols: u16, rows: u16) {
        let before = {
            let mut s = self.seen.0.lock().expect("the lock");
            s.resize = Some((cols, rows));
            s.resized
        };
        let mut out = slave;
        out.write_all(&[0]).expect("a mark");
        self.until("resized", |s| s.resized > before);
    }

    fn key(&mut self, bytes: &[u8]) {
        self.master.write_all(bytes).expect("a key");
    }

    fn written(&self) -> Vec<u8> {
        self.seen.0.lock().expect("the lock").written.clone()
    }

    fn font(&self) -> String {
        self.seen.0.lock().expect("the lock").font.clone()
    }

    /// The OSC 50 switches the TUI wrote, the queries of the font and of
    /// the trial and the request for the trial of a look apart.
    fn switches(&self) -> Vec<String> {
        String::from_utf8_lossy(&self.written())
            .split("\x1b]50;")
            .skip(1)
            .map(|s| s.split('\x1b').next().unwrap_or("").to_owned())
            .filter(|s| s != "?" && !s.starts_with("trial:"))
            .collect()
    }

    /// Presses `key` in the banner of the trial of a look that runs, once
    /// the console runs it; the console answers the trial at its next
    /// read, which vtium-config's next question of the trial brings.
    fn banner(&self, key: &str) {
        self.until("ran the trial of a look", |s| s.trial.is_some());
        self.seen.0.lock().expect("the lock").banner = Some(key.to_owned());
        self.until("answered the trial", |s| s.trial.is_none());
    }
}

/// The look whose trial the vtium.conf `text` of a request asks for, and
/// the font set its section names, `None` where it names none.
fn look_of(text: &str) -> (String, Option<String>) {
    let look = vtium_settings::sections(text.as_bytes())
        .and_then(|r| r.parsed.config.looks.into_iter().next())
        .expect("the request holds a look");
    let font = look
        .settings
        .iter()
        .find(|s| s.key.name == "font-name")
        .map(|s| s.value.clone());
    (look.name, font)
}

/// What the message row says while vtium's banner asks whether to keep
/// the look that Use tries.
const TRYING: &str = "in vtium's banner keeps it.";

/// The kitty graphics query and XTWINOPS 14 of the requests at start.
const GRAPHICS_QUERY: &str = "\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[14t";

/// Checks that DA1 ends each batch of queries in `written`, and that
/// `written` holds `batches` OSC 50 queries: each query is followed by
/// DA1, or at start by kitty's graphics query, XTWINOPS 14 and then DA1.
fn each_batch_ends_with_da1(written: &[u8], batches: usize) {
    let text = String::from_utf8_lossy(written);
    let after: Vec<&str> = text.split("\x1b]50;?\x1b\\").skip(1).collect();
    assert_eq!(after.len(), batches, "{text:?}");
    for rest in after {
        let rest = rest.strip_prefix(GRAPHICS_QUERY).unwrap_or(rest);
        assert!(rest.starts_with("\x1b[c"), "no DA1 after a query: {rest:?}");
    }
}

/// The catalog's sets that the fixture installs: the vtium package's
/// default sets other than terminus, whose names sort around the built-in
/// fonts so that the arrow keys reach them in a known order.
const FIXTURE_SETS: &[&str] = &["jetbrains-mono", "tiny5", "unifont-icons", "unscii-icons"];

/// A configuration directory and a frits directory with [`FIXTURE_SETS`]
/// from the shipped catalog, each at the top of the frits directory, and
/// the catalog's layers in its `layers/` folder.
fn fixture(name: &str) -> (PathBuf, PathBuf) {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("tui-pty")
        .join(name);
    let _ = std::fs::remove_dir_all(&root);
    let fonts = root.join("fonts");
    let layers = fonts.join("layers");
    std::fs::create_dir_all(&layers).expect("the fixture");
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("frits");
    let sets: Vec<_> = vtium_config::switch::frit_files(&shipped)
        .into_iter()
        .filter(|(name, _)| FIXTURE_SETS.contains(&name.as_str()))
        .collect();
    assert_eq!(
        sets.len(),
        FIXTURE_SETS.len(),
        "the catalog holds {FIXTURE_SETS:?}"
    );
    for (name, path) in sets {
        std::fs::copy(&path, fonts.join(format!("{name}.vtfrit"))).expect("a copy");
    }
    for entry in std::fs::read_dir(shipped.join("layers")).expect("the shipped layers") {
        let path = entry.expect("an entry").path();
        std::fs::copy(&path, layers.join(path.file_name().expect("a name"))).expect("a copy");
    }
    std::fs::write(root.join("vtium.conf"), "font-name=unifont\n").expect("vtium.conf");
    (root, fonts)
}

/// The fixture's vtium.conf with one look, eight, in the built-in font
/// unscii-8, which the built-in terminal does not use yet. A built-in font
/// is always active, so the configuration lets Use draw the look.
const LOOKS: &str = "font-name=unifont\nversion = 1\n[look eight]\nfont-name = unscii-8\n";

/// [`fixture`], with [`LOOKS`] as its vtium.conf.
fn looks_fixture(name: &str) -> (PathBuf, PathBuf) {
    let (root, fonts) = fixture(name);
    std::fs::write(root.join("vtium.conf"), LOOKS).expect("vtium.conf");
    (root, fonts)
}

/// The variable a test build of vtium-config reads as the system's
/// configuration directory, in place of this machine's `/etc/vtium`, and
/// its value for the fixture at `root`: the fixture's `etc`. Every
/// vtium-config these tests start gets it, so none reads the vtium.conf,
/// the font sets or the batch file installed on the machine that runs the
/// tests, which a clean machine such as CI's runner does not have.
fn system(root: &Path) -> (&'static str, PathBuf) {
    (
        vtium_config_core::places::SYSTEM_CONFIGDIR,
        root.join("etc"),
    )
}

/// What Save's last screen says once it saved the system's vtium.conf,
/// the one in the fixture's `etc` at `root` ([`system`]), up to the
/// count of changes.
fn saved_system(root: &Path) -> String {
    let target = system(root).1.join("vtium.conf");
    format!("Saved {}: ", vtium_config_tui::save::shown(&target))
}

/// [`fixture`], laid out as the system's own: its vtium.conf and its
/// font sets in the fixture's `etc` ([`system`]), where the test build
/// reads the system's `vtium.conf` and its `fonts`, as the console reads
/// `/etc/vtium`. Returns the fixture's root.
fn system_fixture(name: &str) -> PathBuf {
    let (root, fonts) = fixture(name);
    let etc = system(&root).1;
    std::fs::create_dir_all(&etc).expect("the system's directory");
    std::fs::rename(&fonts, etc.join("fonts")).expect("the system's font sets");
    std::fs::rename(root.join("vtium.conf"), etc.join("vtium.conf"))
        .expect("the system's vtium.conf");
    root
}

/// The TUI on `slave`, with the slave as its controlling terminal.
fn tui(slave: &File, root: &Path, fonts: &Path) -> Child {
    let io = || Stdio::from(slave.as_fd().try_clone_to_owned().expect("dup"));
    home::command("setsid")
        .arg("--ctty")
        .arg(env!("CARGO_BIN_EXE_vtium-config"))
        .arg("--no-banner")
        .arg("--configdir")
        .arg(root)
        .arg("--frits")
        .arg(fonts)
        // the devices of the fixture's own, none, and no udev daemon
        .arg("--sys")
        .arg(root.join("sys"))
        .arg("--udev-data")
        .arg(root.join("udev/data"))
        .arg("tui")
        .envs([system(root)])
        .env("XDG_STATE_HOME", root.join("state"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .stdin(io())
        .stdout(io())
        .stderr(io())
        .spawn()
        .expect("setsid runs")
}

const TAKES: &[&str] = &[
    "jetbrains-mono",
    "tiny5",
    "unifont",
    "unifont-icons",
    "unscii-8",
    "unscii-icons",
];

/// Alt-L, which goes to the Looks tab from any tab.
const LOOKS_TAB: &[u8] = b"\x1bl";

/// Ctrl-S, which opens Save's review, and saves from it.
const SAVE: &[u8] = b"\x13";

/// The action bar's last button, which every tab's screen shows.
const QUIT: &str = "[q] Quit";

/// Waits for the TUI's first screen, the Fonts tab, then goes to the
/// Looks tab and waits for its font sets.
///
/// The console writes its answers to the requests at start before it
/// reads the screen the Looks tab draws, so by the time that screen shows,
/// the answers are ahead of every key the test types next.
fn to_looks(c: &mut Console) {
    c.until("opened on the flow", |s| s.screen.contains(QUIT));
    c.key(LOOKS_TAB);
    c.until("showed the looks", |s| s.screen.contains(" Font sets"));
}

/// The Down arrow, which moves the list's highlight to the next item.
const DOWN: &[u8] = b"\x1b[B";

/// Moves the Looks tab's highlight from the look this console draws,
/// `default`, which the list shows first and highlights at start, down to
/// the fixture's look eight, and waits until the card names it.
fn to_eight(c: &mut Console) {
    highlighted(c, "default");
    c.key(DOWN);
    highlighted(c, "eight");
}

/// Waits until the card beside the Looks tab's list names the look `look`
/// at its top, which says the highlight is on it.
fn highlighted(c: &Console, look: &str) {
    let card = format!("│ {look}");
    c.until(&format!("highlighted {look}"), |s| {
        s.screen
            .lines()
            .any(|l| l.trim_end().ends_with(&card) || l.contains(&format!("{card} ")))
    });
}

/// `k` in vtium's banner keeps the look, and the message row names the
/// change; then `q` asks, since the look's change waits in the draft, and
/// `q` again, Quit and discard, drops it and quits.
fn keep_then_discard(c: &mut Console) {
    c.until("said vtium's banner asks", |s| s.screen.contains(TRYING));
    c.banner("k");
    c.until("named the change", |s| {
        s.screen.contains("changed to eight.")
    });
    c.key(b"q");
    let save_now = format!(
        "[s] {}",
        vtium_config_widgets::contract::row("s.question.quit")
            .expect("the row")
            .label
    );
    c.until("asked before quitting", |s| s.screen.contains(&save_now));
    c.key(b"q");
}

/// Starts the TUI against a console of `kind`, goes to the Looks tab, by
/// when the console's answers to the requests at start are ahead of any
/// key the test types (see [`to_looks`]), and highlights eight there.
fn started(name: &str, kind: Kind, cols: u16, rows: u16) -> (Console, Child, File) {
    let (master, slave) = pair(cols, rows);
    let (root, fonts) = looks_fixture(name);
    let mut console = Console::start(master, cols.into(), rows.into(), kind, TAKES);
    let child = tui(&slave, &root, &fonts);
    to_looks(&mut console);
    to_eight(&mut console);
    (console, child, slave)
}

fn status(mut child: Child) -> i32 {
    let status = child.wait().expect("wait");
    status
        .code()
        .unwrap_or_else(|| 128 + status.signal().unwrap_or(0))
}

fn cooked(slave: &File) -> bool {
    tcgetattr(slave)
        .expect("tcgetattr")
        .local_modes
        .contains(LocalModes::ICANON | LocalModes::ECHO)
}

/// The stand-in console reads a sequence that arrives in two reads as one
/// sequence. A loaded machine can split a frame of the TUI anywhere, and
/// a cursor position cut in two once showed its second half as text, so
/// a confirmation lost two of its letters.
#[test]
fn the_console_reads_a_sequence_cut_between_two_reads_as_one() {
    let (master, slave) = pair(80, 25);
    let c = Console::start(master, 80, 25, Kind::Vtium { ops: true }, TAKES);
    let mut out = &slave;
    out.write_all(b"\x1b[5;1").expect("the first half");
    c.drained(&slave);
    out.write_all(b"0HX").expect("the second half");
    let screen = c.until("drew X", |s| s.screen.contains('X'));
    assert_eq!(
        screen.lines().nth(4),
        Some("         X"),
        "X stands in row 5, column 10; the screen:\n{screen}"
    );
    assert_eq!(c.font(), "unifont");
}

#[test]
fn the_tui_starts_on_the_alternate_screen_with_the_requests_at_start() {
    let (mut c, child, slave) = started("start", Kind::Vtium { ops: true }, 80, 25);
    let written = c.written();
    // the alternate screen, the cursor hidden, mouse reporting for every
    // screen, then the requests at start with DA1 last
    let start = b"\x1b[?1049h\x1b[?25l\x1b[?1000h\x1b[?1006h\x1b[>q\x1b]50;?\x1b\\\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[14t\x1b[c";
    assert!(
        written.starts_with(start),
        "{:?}",
        String::from_utf8_lossy(&written[..written.len().min(100)])
    );
    c.key(b"q");
    assert_eq!(status(child), 0);
    c.drained(&slave);
    each_batch_ends_with_da1(&c.written(), 1);
    assert!(
        c.written()
            .ends_with(b"\x1b[?1006l\x1b[?1000l\x1b[?25h\x1b[?1049l"),
        "mouse reporting off, and the screen and cursor come back"
    );
    assert!(cooked(&slave), "the terminal's mode is back");
}

/// The text in `bytes` with every control sequence and every space taken
/// out. The loop writes only the cells that change, and moves the cursor
/// over a blank cell rather than write it, so the words of a line are
/// apart in the bytes; this puts them back together, without the spaces.
fn squeezed(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.next() == Some('[') {
                for c in chars.by_ref() {
                    if ('@'..='~').contains(&c) {
                        break;
                    }
                }
            }
        } else if c != ' ' {
            out.push(c);
        }
    }
    out
}

/// The first screen shows before vtium-config reads the fonts, effects,
/// color schemes and pointer themes on this machine, which the Flow tab's
/// screen does not show: it says that it reads them, and once they are
/// read, the screen no longer says so.
#[test]
fn the_first_screen_shows_before_the_fonts_are_read() {
    let (master, slave) = pair(100, 30);
    let (root, fonts) = looks_fixture("first-screen");
    let mut c = Console::start(master, 100, 30, Kind::Vtium { ops: true }, TAKES);
    let child = tui(&slave, &root, &fonts);
    let reading = vtium_config_tui::app::words::READING;
    c.until("opened on the flow", |s| s.screen.contains(QUIT));
    assert!(
        squeezed(&c.written()).contains(&reading.replace(' ', "")),
        "the first screen says the fonts are being read"
    );
    let screen = c.until("read the fonts", |s| !s.screen.contains(reading));
    assert!(screen.contains(QUIT), "{screen}");
    c.key(b"q");
    assert_eq!(status(child), 0);
}

/// The TUI playing the steps that arrive on its standard input, `tui
/// --macro -`, as tier 3's use cases run it: the pty is its controlling
/// terminal, which it draws on as `/dev/tty`, and its standard input is
/// the named pipe `steps`.
fn tui_playing(slave: &File, root: &Path, fonts: &Path, steps: &Path) -> Child {
    let io = || Stdio::from(slave.as_fd().try_clone_to_owned().expect("dup"));
    // `setsid --ctty` makes the pty the controlling terminal through its
    // standard input, so the shell takes the pipe as standard input only
    // after that
    home::command("setsid")
        .arg("--ctty")
        .args(["sh", "-c", "exec \"$@\" < \"$STEPS\"", "sh"])
        .arg(env!("CARGO_BIN_EXE_vtium-config"))
        .arg("--no-banner")
        .arg("--configdir")
        .arg(root)
        .arg("--frits")
        .arg(fonts)
        .arg("--sys")
        .arg(root.join("sys"))
        .arg("--udev-data")
        .arg(root.join("udev/data"))
        .args(["tui", "--macro", "-"])
        .env("STEPS", steps)
        .envs([system(root)])
        .env("XDG_STATE_HOME", root.join("state"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .stdin(io())
        .stdout(io())
        .stderr(io())
        .spawn()
        .expect("setsid runs")
}

/// A console whose grid shrinks from 100×30 to 50×15 while the TUI plays
/// a macro from its standard input, as a trial of a look in a bigger font
/// shrinks it in tier 3's use cases, shows the TUI's whole screen for
/// 50×15: below 80×25, the line that says how large the screen must be,
/// broken between words so that its `[q] Quit` shows, and nothing of the
/// screen drawn at 100×30.
///
/// The thread that reads the steps starts before the loop holds its
/// signals. While that thread left SIGWINCH open, the kernel handed the
/// signal to it rather than to the loop's signalfd, and the signal was
/// lost there, so the TUI went on drawing at 100×30 into the 50×15 grid
/// (#524).
#[test]
fn a_grid_that_shrinks_while_a_macro_plays_from_standard_input_gets_the_whole_screen_for_its_size()
{
    let (master, slave) = pair(100, 30);
    let (root, fonts) = looks_fixture("shrinks-while-playing");
    let steps = root.join("steps");
    rustix::fs::mknodat(
        rustix::fs::CWD,
        &steps,
        rustix::fs::FileType::Fifo,
        rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR,
        0,
    )
    .expect("the pipe of steps");
    // the test holds the pipe open and writes no step, so the TUI's read
    // of its steps waits, as it waits between the steps of a use case
    let _steps = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&steps)
        .expect("the pipe's writing end");
    let c = Console::start(master, 100, 30, Kind::Vtium { ops: true }, TAKES);
    let mut child = tui_playing(&slave, &root, &fonts, &steps);
    c.until("opened on the flow", |s| s.screen.contains(QUIT));
    c.resize(&slave, 50, 15);
    let line = vtium_config_tui::words::too_small(
        vtium_config_tui::app::MIN_SIZE.0,
        vtium_config_tui::app::MIN_SIZE.1,
        50,
        15,
    );
    c.until("drew the whole screen for 50×15", |s| {
        s.screen.lines().count() == 15 && reads_whole(&s.screen, &line)
    });
    child.kill().expect("the TUI ends");
    child.wait().expect("the TUI's status");
}

/// On a terminal smaller than 80×25 the TUI does not start: it writes
/// nothing to the console but the advice on standard error, which names
/// the restore that puts back the file the last install replaced, with
/// when the history took it, and the history that lists the others; it
/// makes no draft, leaves the terminal's mode as it was, and exits 1.
///
/// References:
/// - ADR-1403 D8: `history` and `restore N --apply`.
#[test]
fn a_start_below_80x25_changes_nothing_and_says_how_to_restore() {
    let (master, slave) = pair(72, 22);
    let (root, fonts) = looks_fixture("too-small");
    let installed = root.join("config/vtium/installed");
    std::fs::create_dir_all(&installed).expect("the history");
    let file = installed.join("desk-1.conf");
    std::fs::write(&file, "font-name=unifont\n").expect("an earlier file");
    // 2026-11-29 18:04:05 UTC
    let when = std::time::UNIX_EPOCH + Duration::from_secs(1_795_975_445);
    File::options()
        .write(true)
        .open(&file)
        .and_then(|f| f.set_modified(when))
        .expect("the file's time");
    let c = Console::start(master, 72, 22, Kind::Vtium { ops: true }, TAKES);
    let child = tui(&slave, &root, &fonts);
    // a TUI that started would wait for a key, so the wait is bounded and
    // ends it, and the test fails rather than waiting with it
    let pid = rustix::process::Pid::from_raw(child.id() as i32).expect("a pid");
    let (done, ended) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = done.send(status(child));
    });
    let code = ended
        .recv_timeout(Duration::from_secs(60))
        .unwrap_or_else(|_| {
            let _ = rustix::process::kill_process(pid, rustix::process::Signal::KILL);
            panic!(
                "the TUI started below 80×25: {:?}",
                String::from_utf8_lossy(&c.written())
            )
        });
    assert_eq!(code, 1);
    c.drained(&slave);
    let written = String::from_utf8_lossy(&c.written()).replace('\r', "");
    let words = |line: &str| format!("{line}\n");
    let commands = |line: &str| format!("  {line}\n");
    assert_eq!(
        written,
        [
            words(&w::says(&w::start_too_small(72, 22, 80, 25))),
            words(&w::start_restore_last(Some("2026-11-29 18:04"))),
            commands(w::START_RESTORE_COMMAND),
            words(w::START_RESTORE_OTHERS),
            words(w::START_RESTORE_DEFAULT),
            commands(w::START_DEFAULT_COMMAND),
        ]
        .concat()
    );
    assert!(
        !root.join("config/vtium/drafts").exists(),
        "the start makes no draft"
    );
    assert!(cooked(&slave), "the terminal's mode is as it was");
}

// u asks vtium for the trial of the highlighted look through the
// terminal, and k in vtium's banner keeps it. Quit and discard drops the
// look's change, and leaving gives the console nothing back: it still
// draws the kept look, and vtium-config sent no font switch.
//
// References:
// - The UI spec's rules on every screen, rules 4 and 10: vtium's banner confirms Use, and leaving gives nothing back.
#[test]
fn u_asks_vtium_for_the_trial_and_k_in_its_banner_keeps_the_look() {
    let (mut c, child, slave) = started("browse", Kind::Vtium { ops: true }, 80, 25);
    assert_eq!(c.font(), "unifont");
    // the highlight alone sends the console nothing (ADR-1201 D4)
    highlighted(&c, "eight");
    assert_eq!(c.switches(), Vec::<String>::new());
    c.key(b"u");
    c.until("asked for the trial of eight", |s| {
        String::from_utf8_lossy(&s.written).contains("\x1b]50;trial:look:")
    });
    c.until("drew unscii-8", |s| s.font == "unscii-8");
    keep_then_discard(&mut c);
    assert_eq!(status(child), 0);
    c.drained(&slave);
    assert_eq!(c.switches(), Vec::<String>::new());
    each_batch_ends_with_da1(&c.written(), 2);
    assert_eq!(c.font(), "unscii-8", "the kept look stays");
    assert!(cooked(&slave));
}

// Ctrl-C and SIGTERM while vtium's banner asks stop vtium-config at once.
// The trial goes on in the banner, and vtium-config sends no switch.
//
// References:
// - The UI spec's rules on every screen, rule 10: Ctrl+C stops at once, and a trial that runs goes on in vtium's banner.
#[test]
fn ctrl_c_while_the_banner_asks_stops_and_gives_nothing_back() {
    let (mut c, child, slave) = started("ctrl-c", Kind::Vtium { ops: true }, 80, 25);
    c.key(b"u");
    c.until("drew unscii-8", |s| s.font == "unscii-8");
    // Ctrl-C quits without asking
    c.key(b"\x03");
    assert_eq!(status(child), 130);
    c.drained(&slave);
    assert_eq!(c.switches(), Vec::<String>::new());
    assert_eq!(c.font(), "unscii-8");
    assert!(cooked(&slave));
}

#[test]
fn sigterm_from_another_terminal_gives_nothing_back() {
    let (mut c, child, slave) = started("sigterm", Kind::Vtium { ops: true }, 80, 25);
    c.key(b"u");
    c.until("drew unscii-8", |s| s.font == "unscii-8");
    let pid = rustix::process::Pid::from_raw(child.id() as i32).expect("a pid");
    rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("kill");
    assert_eq!(status(child), 143);
    c.drained(&slave);
    assert_eq!(c.switches(), Vec::<String>::new());
    assert_eq!(c.font(), "unscii-8");
    assert!(cooked(&slave));
}

#[test]
fn a_terminal_that_answers_only_da1_gets_no_osc_50_switch() {
    let (mut c, child, slave) = started("da1", Kind::Da1Only, 80, 25);
    highlighted(&c, "eight");
    c.key(b"u");
    // the live console's module says why Use applies nothing, in the
    // words every screen uses
    let off = vtium_config_tui::live::words::off(Live::NotVtium)
        .expect("off")
        .line;
    c.until("said Use is off", |s| s.screen.contains(&off));
    c.key(b"q");
    assert_eq!(status(child), 0);
    c.drained(&slave);
    assert_eq!(c.switches(), Vec::<String>::new());
    assert_eq!(
        String::from_utf8_lossy(&c.written())
            .matches("\x1b]50;")
            .count(),
        1
    );
    each_batch_ends_with_da1(&c.written(), 1);
}

// allow-font-ops off stops no trial: vtium takes the request for the
// trial of a look with font operations off. A key other than k in the
// banner puts the console back, and vtium-config takes its change back,
// so q quits at once.
//
// References:
// - The UI spec's rules on every screen, rule 4: allow-font-ops does not stop Use.
#[test]
fn with_font_operations_off_use_still_asks_vtium_for_the_trial() {
    let (mut c, child, slave) = started("ops-off", Kind::Vtium { ops: false }, 80, 25);
    highlighted(&c, "eight");
    c.key(b"u");
    c.until("said vtium's banner asks", |s| s.screen.contains(TRYING));
    c.banner("x");
    c.until("said the console went back", |s| {
        s.screen.contains("The console went back.")
    });
    c.key(b"q");
    assert_eq!(status(child), 0);
    c.drained(&slave);
    assert_eq!(c.switches(), Vec::<String>::new());
    assert_eq!(c.font(), "unifont");
}

#[test]
fn the_screen_fits_80x25_and_100x30() {
    for (cols, rows) in [(80u16, 25u16), (100, 30)] {
        let (mut c, child, slave) = started(
            &format!("grid-{cols}"),
            Kind::Vtium { ops: true },
            cols,
            rows,
        );
        // Down from eight past vt-console and builtin reaches the line of
        // the font sets and pointer themes, which opens their section
        c.key(DOWN);
        c.key(DOWN);
        c.key(DOWN);
        // the menus and the tabs on the top row, the fixture's font sets
        // in the list, and the action bar on the last row of the grid
        c.until("drew the looks tab in the grid", |s| {
            let lines: Vec<&str> = s.screen.lines().collect();
            lines.len() == usize::from(rows)
                && lines[0].starts_with(" File ")
                && lines[0].contains(" Looks ")
                && FIXTURE_SETS
                    .iter()
                    .all(|name| lines.iter().any(|l| l.starts_with(&format!("   {name} "))))
                && lines[usize::from(rows) - 1].ends_with(QUIT)
        });
        c.key(b"q");
        assert_eq!(status(child), 0);
        c.drained(&slave);
    }
}

/// The Looks tab's picture of a look, read from the kitty graphics the
/// TUI writes. The console's terminal answers kitty graphics' query only
/// when built with images, under the `kitty-check` feature.
#[cfg(feature = "kitty-check")]
mod look_picture {
    use vtium_config_tab_looks::words::{LOOK_PICTURE_TITLE, SAMPLE_TITLE};

    use super::*;

    /// A look in the built-in font set, which the font helper draws
    /// wherever the test runs, at a size and in a color scheme of its own,
    /// so the Looks tab draws its picture.
    const LOOK_PICTURED: &str = "font-name=unifont\nversion = 1\n[look eight]\nfont-name = vtium-builtin\nfont-size = 12\npalette = solarized\n";

    /// The kitty graphics image id of the preview's picture.
    const PREVIEW_IMAGE: &str = "i=1201,";

    /// The bytes of standard base64 `text`, padding and all.
    fn base64(text: &[u8]) -> Vec<u8> {
        let value = |c: u8| match c {
            b'A'..=b'Z' => Some(c - b'A'),
            b'a'..=b'z' => Some(c - b'a' + 26),
            b'0'..=b'9' => Some(c - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        };
        let sextets: Vec<u8> = text.iter().filter_map(|&c| value(c)).collect();
        let mut out = Vec::new();
        for chunk in sextets.chunks(4) {
            let n = chunk
                .iter()
                .enumerate()
                .fold(0u32, |n, (i, &v)| n | u32::from(v) << (18 - 6 * i));
            let bytes = n.to_be_bytes();
            out.extend_from_slice(&bytes[1..chunk.len()]);
        }
        out
    }

    /// The last picture the TUI showed as the preview's image in `written`:
    /// its width, its height and its RGBA pixels, from the kitty graphics
    /// commands that carry it, chunk by chunk.
    fn last_picture(written: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
        let text = String::from_utf8_lossy(written);
        let start = text.rfind(&format!("\x1b_Ga=T,f=32,t=d,{PREVIEW_IMAGE}"))?;
        let mut size = (0u32, 0u32);
        let mut rgba = Vec::new();
        for command in text[start..].split("\x1b_G").skip(1) {
            let (keys, rest) = command.split_once(';')?;
            let payload = rest.split("\x1b\\").next()?;
            for key in keys.split(',') {
                match key.split_once('=') {
                    Some(("s", n)) => size.0 = n.parse().ok()?,
                    Some(("v", n)) => size.1 = n.parse().ok()?,
                    _ => {}
                }
            }
            rgba.extend(base64(payload.as_bytes()));
            if keys.contains("m=0") {
                let whole = usize::try_from(size.0 * size.1 * 4).ok()?;
                return (rgba.len() == whole).then_some((size.0, size.1, rgba));
            }
        }
        None
    }

    /// In a vtium console that shows pictures, the Looks tab's preview of a
    /// look is a picture of the sample drawn with the look, not the
    /// console's own text: the font helper draws it in the look's font set at
    /// its size, the line under the box names them, and the picture fills
    /// the box on the look's color scheme's background, with the text in its
    /// foreground and none of the grey paper of the Fonts tab's specimen.
    ///
    /// References:
    /// - ADR-1403 D11, "The tabs' layouts", the Looks bullet's note of 2026-12-02: the preview is a picture drawn with the look, on the look's own background.
    #[test]
    fn in_a_vtium_console_the_looks_preview_is_a_picture_drawn_with_the_look() {
        if let Some(why) = script::qemu_without_seccomp() {
            eprintln!("skipped: {why}");
            return;
        }
        let (master, slave) = pair(100, 30);
        let (root, fonts) = fixture("look-picture");
        std::fs::write(root.join("vtium.conf"), LOOK_PICTURED).expect("vtium.conf");
        let mut c = Console::start(master, 100, 30, Kind::Pictures, TAKES);
        let child = tui(&slave, &root, &fonts);
        to_looks(&mut c);
        to_eight(&mut c);
        let screen = c.until("showed the look's picture", |s| {
            last_picture(&s.written).is_some() && s.screen.contains("vtium-builtin at 12 pt")
        });
        assert!(screen.contains(LOOK_PICTURE_TITLE), "{screen}");
        assert!(!screen.contains(SAMPLE_TITLE), "{screen}");
        let (width, height, rgba) = last_picture(&c.written()).expect("a picture");
        // the box's inside is 61 columns of the terminal's assumed 8×16
        // cells, and the picture fills it in whole rows of them
        assert_eq!(width, 61 * 8, "{width}×{height}");
        assert!(height >= 3 * 16 && height % 16 == 0, "{width}×{height}");
        let solarized = vtium_term::Palette::named("solarized").expect("solarized");
        let rgb = |c: vtium_term::Rgb| [c.r, c.g, c.b];
        let pixels: Vec<[u8; 3]> = rgba.chunks(4).map(|p| [p[0], p[1], p[2]]).collect();
        let (bg, fg) = (rgb(solarized.bg()), rgb(solarized.fg()));
        // the picture's last pixel is past the sample, on the background
        assert_eq!(pixels.last(), Some(&bg));
        let on_bg = pixels.iter().filter(|&&p| p == bg).count();
        let in_fg = pixels.iter().filter(|&&p| p == fg).count();
        assert!(on_bg * 2 > pixels.len(), "{on_bg} of {}", pixels.len());
        assert!(in_fg > 100, "the sample's text in the foreground: {in_fg}");
        assert!(
            !pixels.contains(&[0x10, 0x10, 0x10]),
            "none of the specimen's grey paper"
        );
        c.key(b"q");
        assert_eq!(status(child), 0);
        c.drained(&slave);
    }
}

/// `vtium-config look use eight` on the pty, as its controlling
/// terminal, with [`LOOKS`] as the installed vtium.conf. Where the trial
/// of the look runs, `banner` is the key pressed in vtium's banner. Gives
/// the exit status, what the command printed on both outputs, and the
/// bytes it wrote to the console.
fn look_use(name: &str, kind: Kind, banner: &str) -> (i32, String, Vec<u8>) {
    let (master, slave) = pair(80, 25);
    let root = system_fixture(&format!("look-use-{name}"));
    std::fs::write(system(&root).1.join("vtium.conf"), LOOKS).expect("vtium.conf");
    let c = Console::start(master, 80, 25, kind, TAKES);
    let child = home::command("setsid")
        .arg("--ctty")
        .arg(env!("CARGO_BIN_EXE_vtium-config"))
        .arg("--sys")
        .arg(root.join("sys"))
        .arg("--udev-data")
        .arg(root.join("udev/data"))
        .args(["look", "use", "eight"])
        .envs([system(&root)])
        .env("XDG_STATE_HOME", root.join("state"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .stdin(Stdio::from(
            slave.as_fd().try_clone_to_owned().expect("dup"),
        ))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("setsid runs");
    if kind != Kind::Da1Only {
        c.banner(banner);
    }
    let out = child.wait_with_output().expect("look use ends");
    c.drained(&slave);
    let said = [out.stdout, out.stderr].concat();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&said).into_owned(),
        c.written(),
    )
}

// look use asks vtium for the trial of the look as u does, and k in
// vtium's banner keeps it: the command names the change, in the TUI's
// words, and says that it is not saved.
//
// References:
// - The UI spec's rules on every screen, rule 9: Use's command runs the code that u runs.
#[test]
fn look_use_keeps_the_look_once_k_answers_vtium_s_banner() {
    let (status, said, written) = look_use("kept", Kind::Vtium { ops: true }, "k");
    assert_eq!(status, 0, "{said}");
    assert!(said.contains("changed to eight."), "{said}");
    assert!(
        said.contains(vtium_config_core::using::words::KEPT_NOT_SAVED),
        "{said}"
    );
    assert!(
        String::from_utf8_lossy(&written).contains("\x1b]50;trial:look:"),
        "the request went to the console"
    );
}

// Any other key in vtium's banner puts the console back: the command
// says so in the TUI's words, and exits 1.
#[test]
fn look_use_says_the_console_went_back_after_another_key() {
    let (status, said, _) = look_use("back", Kind::Vtium { ops: false }, "x");
    assert_eq!(status, 1, "{said}");
    assert!(said.contains("The console went back."), "{said}");
}

// A terminal that does not name vtium gets the question of what it is,
// and nothing more: no request for the trial of a look.
#[test]
fn look_use_sends_nothing_to_a_terminal_that_is_not_vtium() {
    let (status, said, written) = look_use("da1", Kind::Da1Only, "k");
    assert_eq!(status, 1, "{said}");
    let off = vtium_config_core::using::words::off(Live::NotVtium).expect("Use is off");
    assert!(said.contains(&off.line), "{said}");
    assert!(
        !String::from_utf8_lossy(&written).contains("\x1b]50;"),
        "no OSC 50 went to the terminal"
    );
}

/// Spawns the TUI on `slave` with `options` before its own.
fn tui_with(slave: &File, root: &Path, options: &[&std::ffi::OsStr]) -> Child {
    tui_from(
        slave,
        root,
        Path::new(env!("CARGO_BIN_EXE_vtium-config")),
        options,
    )
}

/// The folder of the stand-ins a test build of vtium-config runs in place
/// of the host's sudo, systemctl and vtium, as the variable and its value
/// to give the binary: the fixture's `bin`. Where a test names no stand-in
/// there, a command that would run one of those host programs fails.
fn stand_ins(root: &Path) -> (&'static str, PathBuf) {
    (vtium_config_core::host::STAND_INS, root.join("bin"))
}

/// [`tui_with`], with the TUI run from `binary`.
fn tui_from(slave: &File, root: &Path, binary: &Path, options: &[&std::ffi::OsStr]) -> Child {
    let io = || Stdio::from(slave.as_fd().try_clone_to_owned().expect("dup"));
    let (var, bin) = stand_ins(root);
    home::command("setsid")
        .env(var, bin)
        .envs([system(root)])
        // the TUI runs on a console of vtium, as for a person at the
        // machine, whatever terminal runs the tests
        .env("VTIUM_CONSOLE", "1")
        .env_remove("TMUX")
        .arg("--ctty")
        .arg(binary)
        .arg("--no-banner")
        .args(options)
        .arg("tui")
        .env("XDG_STATE_HOME", root.join("state"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .stdin(io())
        .stdout(io())
        .stderr(io())
        .spawn()
        .expect("setsid runs")
}

/// Makes a new look on the Looks tab, keeping the name it is given, and
/// goes back to the list, so the draft differs from any installed
/// vtium.conf: `n` makes the look and opens its name for typing, Enter
/// keeps the name, and Esc closes its card.
fn new_look(c: &mut Console) {
    c.key(b"n");
    c.until("typed the name", |s| {
        s.screen
            .lines()
            .any(|l| l.split_whitespace().last() == Some("new-look"))
    });
    c.key(b"\r");
    c.until("the card", |s| s.screen.contains("[Esc] Back"));
    c.key(b"\x1b");
    c.until("the list", |s| s.screen.contains("[n] New"));
}

/// Ctrl-S on the tab, then on Save's review, and waits until the TUI has
/// stepped aside for the save.
fn save(c: &mut Console) {
    c.key(SAVE);
    c.until("the review", |s| {
        s.screen.contains("[Ctrl+S] Save  [w] Whole file")
    });
    c.key(SAVE);
}

/// A stand-in for sudo that records that it ran and runs nothing.
fn no_sudo(root: &Path) -> PathBuf {
    let sudo = root.join("sudo");
    script::executable(&sudo, "#!/bin/sh\ntouch \"$0.ran\"\nexit 1\n");
    sudo
}

#[test]
fn saving_into_directories_not_the_system_s_installs_as_the_user() {
    let (master, slave) = pair(100, 30);
    let (root, fonts) = fixture("save");
    let conf = format!("font-frits={}\nfont-name=vtium-builtin\n", fonts.display());
    std::fs::write(root.join("vtium.conf"), &conf).expect("vtium.conf");
    let vtium = console_bin::vtium();
    let sudo = no_sudo(&root);
    let mut c = Console::start(master, 100, 30, Kind::Vtium { ops: true }, TAKES);
    let child = tui_with(
        &slave,
        &root,
        &[
            "--configdir".as_ref(),
            root.as_os_str(),
            "--frits".as_ref(),
            fonts.as_os_str(),
            "--vtium".as_ref(),
            vtium.as_os_str(),
            "--sudo".as_ref(),
            sudo.as_os_str(),
        ],
    );
    to_looks(&mut c);
    new_look(&mut c);
    // the review and the done line name the file under --configdir
    let target = root.join("vtium.conf");
    let title = vtium_config_tui::save::words::title(&target);
    c.key(SAVE);
    c.until("the review", |s| {
        s.screen.contains("[Ctrl+S] Save  [w] Whole file") && s.screen.contains(&title)
    });
    c.key(SAVE);
    // with nothing more to say, Save closes, the message row says what it
    // saved, and F1 there shows what the step printed, which never
    // reached the terminal by itself
    let done = format!("Saved {}:", vtium_config_tui::save::shown(&target));
    let shown = c.until("saved", |s| {
        s.screen.contains(&done) && !s.screen.contains(vtium_config_tui::save::words::DONE_MORE)
    });
    assert!(!shown.contains("installed draft"), "{shown}");
    c.key(b"\x1bOP");
    c.until("the step's output", |s| {
        s.screen.contains(vtium_config_tui::sheets::words::MESSAGE)
    });
    // Ctrl-C quits without asking, whatever the stand-in left unsaved
    c.key(b"\x03");
    assert_eq!(status(child), 130);
    c.drained(&slave);
    // the look written, the old file kept, and sudo never asked
    let saved = std::fs::read_to_string(root.join("vtium.conf")).expect("vtium.conf");
    assert!(saved.starts_with(&conf), "{saved}");
    assert!(saved.contains("\n[look new-look]\n"), "{saved}");
    assert_eq!(
        std::fs::read_to_string(root.join("vtium.conf.bak")).expect("the old"),
        conf
    );
    assert!(!root.join("sudo.ran").exists(), "the save ran sudo");
    // the TUI kept its screen through the save and left only at the end
    let written = String::from_utf8_lossy(&c.written()).into_owned();
    assert_eq!(
        written.matches("\x1b[?1049l").count(),
        1,
        "left only at the end"
    );
}

/// vtium-config decides that the console is a vtium console from the
/// console's answers, however long the check of the draft takes. The
/// console answers the start queries at once, while the TUI checks its
/// draft with `vtium check-config`, which this stand-in for vtium starts
/// only after 1.5 s, longer than the TUI waits for answers. On a loaded
/// machine the real check took that long, and the old TUI then said the
/// console was not a vtium console, so the person lost Use.
///
/// The stand-in sleeps rather than computing, so the test leaves the
/// machine's cores free.
#[test]
fn a_slow_check_of_the_draft_at_start_still_hears_the_console_s_answers() {
    let (master, slave) = pair(80, 25);
    let (root, fonts) = looks_fixture("slow-check");
    let vtium = console_bin::vtium();
    let slow = root.join("slow-vtium");
    script::executable(
        &slow,
        &format!("#!/bin/sh\nsleep 1.5\nexec '{}' \"$@\"\n", vtium.display()),
    );
    let mut c = Console::start(master, 80, 25, Kind::Vtium { ops: true }, TAKES);
    let child = tui_with(
        &slave,
        &root,
        &[
            "--configdir".as_ref(),
            root.as_os_str(),
            "--frits".as_ref(),
            fonts.as_os_str(),
            "--sys".as_ref(),
            root.join("sys").as_os_str(),
            "--udev-data".as_ref(),
            root.join("udev/data").as_os_str(),
            "--vtium".as_ref(),
            slow.as_os_str(),
        ],
    );
    to_looks(&mut c);
    to_eight(&mut c);
    c.key(b"u");
    c.until("drew unscii-8", |s| s.font == "unscii-8");
    keep_then_discard(&mut c);
    assert_eq!(status(child), 0);
}

#[test]
fn saving_the_system_s_files_runs_exactly_sudo_vtium_config_apply_dir() {
    let (master, slave) = pair(80, 25);
    let root = system_fixture("save-system");
    // the stand-in for sudo records its argv and its blocked signals and
    // installs nothing
    let sudo = root.join("sudo");
    script::executable(
        &sudo,
        "#!/bin/sh\n[ \"$*\" = '-n -N -v' ] && exit 1\ngrep '^SigBlk' /proc/self/status > \"$0.sigblk\"\nprintf '%s\\n' \"$@\" > \"$0.argv\"\necho 'the stand-in installs nothing'\nexit 1\n",
    );
    // the draft starts as the shipped example, which the check passes on
    // any machine, since the stand-in for vtium checks without the
    // machine's devices ([`no_status`]), whatever the system's own
    // vtium.conf holds
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../vtium/install/vtium.conf.example");
    let drafts = root.join("config/vtium/drafts");
    std::fs::create_dir_all(&drafts).expect("the store");
    std::fs::copy(&example, drafts.join("pty.conf")).expect("the draft");
    std::fs::write(root.join("config/vtium/vtium-config.conf"), "draft = pty\n")
        .expect("the settings");
    let mut c = Console::start(master, 80, 25, Kind::Vtium { ops: true }, TAKES);
    // the check runs the console this build made, never the host's, and
    // where vtium runs cannot be read, so Save asks nothing whatever runs
    // on this machine
    let vtium = no_status(&root);
    let child = tui_with(
        &slave,
        &root,
        &[
            "--sudo".as_ref(),
            sudo.as_os_str(),
            "--vtium".as_ref(),
            vtium.as_os_str(),
        ],
    );
    to_looks(&mut c);
    // a new look on the Looks tab, so the draft differs from the system's
    // vtium.conf whatever it holds
    new_look(&mut c);
    let program = env!("CARGO_BIN_EXE_vtium-config");
    save(&mut c);
    // the failure on Save's last screen, and what the stand-in printed
    // behind [o]
    let failed = c.until("failed", |s| s.screen.contains(" Nothing saved: "));
    assert!(
        !failed.contains("the stand-in installs nothing"),
        "{failed}"
    );
    c.key(b"o");
    c.until("the output", |s| {
        s.screen.contains("the stand-in installs nothing")
    });
    c.key(b"\r");
    // Ctrl-C quits without asking, whatever the stand-in left unsaved
    c.key(b"\x03");
    assert_eq!(status(child), 130);
    c.drained(&slave);
    // sudo's own -n, since the TUI holds the terminal, then the command a
    // sudo rule names whole
    let argv = std::fs::read_to_string(root.join("sudo.argv")).expect("the stand-in ran");
    let argv: Vec<&str> = argv.lines().collect();
    assert_eq!(argv.len(), 4, "{argv:?}");
    assert_eq!(argv[0], "-n");
    assert_eq!(argv[1], program);
    assert_eq!(argv[2], "apply");
    assert!(
        argv[3].starts_with(root.join("state/vtium").to_str().expect("a path")),
        "{argv:?}"
    );
    let written = String::from_utf8_lossy(&c.written()).into_owned();
    assert_eq!(
        written.matches("\x1b[?1049l").count(),
        1,
        "left only at the end"
    );
    // the command runs with no signal held, so Ctrl-C at sudo's password
    // prompt, and SIGTERM to what it runs, reach it: the TUI starts it
    // through `--run-with-signals`
    let blocked = std::fs::read_to_string(root.join("sudo.sigblk")).expect("the stand-in ran");
    assert_eq!(blocked.trim(), "SigBlk:\t0000000000000000", "{blocked}");
}

/// A package upgrade while the TUI runs replaces its binary, and the
/// kernel then names the running program `PATH (deleted)`. Save still runs
/// `sudo PATH apply DIR`, the binary at its own path, which a sudo rule
/// names, and starts it through the launcher, which releases the signals.
#[test]
fn saving_after_an_upgrade_replaced_the_binary_runs_the_binary_at_its_path() {
    let (master, slave) = pair(80, 25);
    let root = system_fixture("save-upgraded");
    let sudo = root.join("sudo");
    script::executable(
        &sudo,
        "#!/bin/sh\n[ \"$*\" = '-n -N -v' ] && exit 1\ngrep '^SigBlk' /proc/self/status > \"$0.sigblk\"\nprintf '%s\\n' \"$@\" > \"$0.argv\"\necho 'the stand-in installs nothing'\nexit 1\n",
    );
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../vtium/install/vtium.conf.example");
    let drafts = root.join("config/vtium/drafts");
    std::fs::create_dir_all(&drafts).expect("the store");
    std::fs::copy(&example, drafts.join("pty.conf")).expect("the draft");
    std::fs::write(root.join("config/vtium/vtium-config.conf"), "draft = pty\n")
        .expect("the settings");
    // the installed binary, a second name of the one cargo built, which
    // the upgrade replaces as a package manager does: the old file goes
    // and a new one takes its name
    let built = Path::new(env!("CARGO_BIN_EXE_vtium-config"));
    let installed = root.join("usr-bin/vtium-config");
    std::fs::create_dir_all(installed.parent().expect("a folder")).expect("the folder");
    let link = |to: &Path| {
        if std::fs::hard_link(built, to).is_err() {
            script::executable_copy(built, to);
        }
    };
    link(&installed);
    let mut c = Console::start(master, 80, 25, Kind::Vtium { ops: true }, TAKES);
    let vtium = no_status(&root);
    let child = tui_from(
        &slave,
        &root,
        &installed,
        &[
            "--sudo".as_ref(),
            sudo.as_os_str(),
            "--vtium".as_ref(),
            vtium.as_os_str(),
        ],
    );
    to_looks(&mut c);
    new_look(&mut c);
    std::fs::remove_file(&installed).expect("the old binary goes");
    link(&installed);
    save(&mut c);
    c.until("failed", |s| s.screen.contains(" Nothing saved: "));
    c.key(b"\x03");
    assert_eq!(status(child), 130);
    c.drained(&slave);
    let argv = std::fs::read_to_string(root.join("sudo.argv")).expect("the stand-in ran");
    let argv: Vec<&str> = argv.lines().collect();
    assert_eq!(argv.len(), 4, "{argv:?}");
    assert_eq!(argv[1], installed.to_str().expect("a path"), "{argv:?}");
    assert_eq!(argv[2], "apply");
    let blocked = std::fs::read_to_string(root.join("sudo.sigblk")).expect("the stand-in ran");
    assert_eq!(blocked.trim(), "SigBlk:\t0000000000000000", "{blocked}");
}

/// A fixture for an install of the system's vtium.conf: stand-ins for
/// sudo, `vtium` and `systemctl` that refuse what the real ones refuse,
/// `vtium console enable` and `systemctl` a user who is not root, and that
/// write each command root ran to `ran`; sudo's stand-in installs nothing.
/// `systemctl` is in the fixture's `bin`, which the tests name as the
/// stand-ins' folder ([`stand_ins`]), so the test build runs it in place
/// of the `/usr/bin/systemctl` the build names.
/// vtium runs on VT 2, and the current draft, `pty`, gives a head VT 12.
/// The system's vtium.conf and font sets are the fixture's own
/// ([`system_fixture`]). Returns the fixture's root and the options that
/// name the stand-ins.
fn system_install(name: &str) -> (PathBuf, Vec<std::ffi::OsString>) {
    let root = system_fixture(name);
    let bin = root.join("bin");
    std::fs::create_dir_all(&bin).expect("the stand-ins");
    script::executable(
        &root.join("sudo"),
        "#!/bin/sh\n[ \"$*\" = '-n -N -v' ] && exit 1\nd=$(dirname \"$0\")\n[ \"$1\" = -n ] && shift\nif [ \"$2\" = apply ]; then cat \"$3/MANIFEST\" > \"$d/manifest\"; echo \"wrote /etc/vtium/vtium.conf\"; exit 0; fi\nVTIUM_ROOT=1 PATH=\"$d/bin:$PATH\" exec \"$@\"\n",
    );
    script::executable(
        &root.join("vtium"),
        "#!/bin/sh\nd=$(dirname \"$0\")\ncase \"$1 $2\" in\n\"check-config \"*) echo \"$4: checked\"; exit 0 ;;\n\"console status\") cat \"$d/status\"; exit 0 ;;\n\"console enable\")\n  [ -n \"$VTIUM_ROOT\" ] || { echo \"vtium console enable $3 $4: this command needs root because the command changes systemd units. For example: sudo vtium console enable $3 $4\" >&2; exit 1; }\n  echo \"enable $3 $4\" >> \"$d/ran\"\n  echo \"vtium is enabled in direct mode on VT $4. systemd starts vtium there at the next boot.\"; exit 0 ;;\nesac\nexit 9\n",
    );
    script::executable(
        &bin.join("systemctl"),
        "#!/bin/sh\n[ -n \"$VTIUM_ROOT\" ] || { echo \"Failed to $1: Access denied\" >&2; exit 1; }\necho \"systemctl $*\" >> \"$(dirname \"$0\")/../ran\"\n",
    );
    std::fs::write(
        root.join("status"),
        "VT  at boot                        when switched to  running\n1   getty@tty1                     -                 -\n2   vtium@tty2, getty to restore   vtium@tty2        vtium@tty2\n",
    )
    .expect("the status");
    let drafts = root.join("config/vtium/drafts");
    std::fs::create_dir_all(&drafts).expect("the store");
    std::fs::write(
        drafts.join("pty.conf"),
        format!("# the {name} test's draft\nversion = 1\n[look default]\n[display-group desk]\n[display-group terminal-1]\nvt = 12\n[rules]\ndisplay * -> desk\ninput class:keyboard -> roaming\n"),
    )
    .expect("the draft");
    std::fs::write(root.join("config/vtium/vtium-config.conf"), "draft = pty\n")
        .expect("the settings");
    let options = vec![
        "--sudo".into(),
        root.join("sudo").into(),
        "--vtium".into(),
        root.join("vtium").into(),
        "--sys".into(),
        root.join("sys").into(),
        "--udev-data".into(),
        root.join("udev").into(),
    ];
    (root, options)
}

/// What root ran in a [`system_install`] fixture.
fn ran(root: &Path) -> String {
    std::fs::read_to_string(root.join("ran")).expect("the stand-ins ran")
}

/// Saving the system's vtium.conf from the TUI asks on a screen of its
/// own, before sudo, whether to restart vtium, reading where it runs as
/// the user and changing nothing; the answer goes into the install
/// bundle, and the TUI keeps its screen throughout.
///
/// References:
/// - ADR-1201 D5: the step after the install, and its question.
/// - ADR-1403 D8, its note of 2026-11-28 on Save's last screen.
#[test]
fn installing_the_system_s_file_asks_on_a_screen_before_sudo_and_the_bundle_keeps_the_answer() {
    use vtium_config_tui::save::words;
    let (master, slave) = pair(100, 30);
    let (root, options) = system_install("save-vts");
    let mut c = Console::start(master, 100, 30, Kind::Vtium { ops: true }, TAKES);
    let options: Vec<&std::ffi::OsStr> = options.iter().map(AsRef::as_ref).collect();
    let child = tui_with(&slave, &root, &options);
    c.until("opened", |s| {
        s.screen.contains(QUIT) && s.screen.contains(" pty")
    });
    save(&mut c);
    let yes = words::restart_yes(&[12], &[2]);
    c.until("asked to restart", |s| {
        s.screen.contains(words::RESTART_TITLE) && s.screen.contains(&yes)
    });
    assert!(
        !root.join("ran").exists(),
        "nothing changes before the answer"
    );
    assert!(
        !root.join("manifest").exists(),
        "sudo runs after the answer"
    );
    c.key(b"y");
    let saved = saved_system(&root);
    c.until("saved", |s| s.screen.contains(&saved));
    let manifest = std::fs::read_to_string(root.join("manifest")).expect("the bundle");
    assert!(
        manifest.lines().any(|l| l == "after\trestart"),
        "{manifest}"
    );
    c.key(b"\r");
    // Ctrl-C quits without asking, whatever the stand-in left unsaved
    c.key(b"\x03");
    assert_eq!(status(child), 130);
    c.drained(&slave);
    let written = String::from_utf8_lossy(&c.written()).into_owned();
    assert_eq!(
        written.matches("\x1b[?1049l").count(),
        1,
        "left only at the end"
    );
    assert!(
        !written.contains("[y/N]"),
        "no question on the plain terminal"
    );
}

/// Where sudo needs the password, the TUI steps aside only for sudo's
/// prompt, which sudo reads from the terminal itself, and takes its
/// screen back for Save's last screen; what the step printed never shows
/// on the terminal.
#[test]
fn the_tui_steps_aside_only_for_sudo_s_password() {
    let (master, slave) = pair(100, 30);
    let root = system_fixture("save-password");
    // The first status check waits for a key to take the TUI to Looks.
    // A synchronous check would block that key until the stand-in gives up.
    let sudo = root.join("sudo");
    script::executable(
        &sudo,
        r#"#!/bin/sh
case "$*" in
  '-n -N -v')
    i=0
    while [ ! -e "$0.opened" ]; do
      if [ "$i" -ge 100 ]; then touch "$0.blocked"; exit 1; fi
      sleep 0.05
      i=$((i + 1))
    done
    test -e "$0.pw" && ! test -e "$0.forgot"
    exit $? ;;
  '-k') touch "$0.forgot"; exit 0 ;;
esac
if [ "$1" = -n ]; then
  echo "$LC_ALL" > "$0.locale"
  echo 'sudo: a password is required' >&2
  exit 1
fi
printf '[sudo] password for test: ' > /dev/tty
read -r pw < /dev/tty
echo "$pw" > "$0.pw"
echo 'wrote /etc/vtium/vtium.conf'
"#,
    );
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../vtium/install/vtium.conf.example");
    let drafts = root.join("config/vtium/drafts");
    std::fs::create_dir_all(&drafts).expect("the store");
    std::fs::copy(&example, drafts.join("pty.conf")).expect("the draft");
    std::fs::write(root.join("config/vtium/vtium-config.conf"), "draft = pty\n")
        .expect("the settings");
    let mut c = Console::start(master, 100, 30, Kind::Vtium { ops: true }, TAKES);
    let vtium = no_status(&root);
    let child = tui_with(
        &slave,
        &root,
        &[
            "--sudo".as_ref(),
            sudo.as_os_str(),
            "--vtium".as_ref(),
            vtium.as_os_str(),
        ],
    );
    to_looks(&mut c);
    std::fs::write(root.join("sudo.opened"), []).expect("release the status check");
    new_look(&mut c);
    save(&mut c);
    c.until("sudo's prompt", |s| {
        s.screen.contains("[sudo] password for test:")
    });
    c.key(b"secret\r");
    let saved = saved_system(&root);
    c.until("saved", |s| {
        s.screen.contains(&saved) && s.screen.contains("sudo active")
    });
    c.key(b"\r");
    c.key(b"\x1b[<0;93;29M");
    c.until("authorization forgotten", |s| {
        !s.screen.contains("sudo active")
    });
    assert!(root.join("sudo.forgot").exists());
    // Ctrl-C quits without asking, whatever the stand-in left unsaved
    c.key(b"\x03");
    assert_eq!(status(child), 130);
    c.drained(&slave);
    assert!(
        !root.join("sudo.blocked").exists(),
        "the status check blocked the TUI"
    );
    assert_eq!(
        std::fs::read_to_string(root.join("sudo.locale")).expect("quiet sudo ran"),
        "C\n"
    );
    assert_eq!(
        std::fs::read_to_string(root.join("sudo.pw")).expect("sudo read it"),
        "secret\n"
    );
    let written = String::from_utf8_lossy(&c.written()).into_owned();
    assert_eq!(
        written.matches("\x1b[?1049l").count(),
        2,
        "aside once for the password, and at the end"
    );
    assert!(!written.contains("wrote /etc/vtium"), "{written}");
    assert!(!written.contains("password is required"), "{written}");
}

/// Where the TUI has stepped aside for sudo's password, the words `apply`
/// prints while its trial runs show on the terminal, since the person
/// must learn which VT to switch to and how long is left to press k, and
/// nothing else it prints does.
///
/// References:
/// - ADR-1401 D12, its note of 2026-12-03: `apply` says "Switch to VT N" until vtium shows the trial, then counts down.
#[test]
fn aside_for_the_password_only_the_trial_s_words_show() {
    let (master, slave) = pair(100, 30);
    let root = system_fixture("save-trial-aside");
    // the stand-in for sudo needs a password, then prints what apply
    // prints for a trial on VT 3 that k keeps, and "installs"
    let sudo = root.join("sudo");
    script::executable(
        &sudo,
        "#!/bin/sh\n[ \"$*\" = '-n -N -v' ] && exit 1\nif [ \"$1\" = -n ]; then echo 'sudo: a password is required' >&2; exit 1; fi\nprintf '[sudo] password for test: ' > /dev/tty\nread -r pw < /dev/tty\necho 'trial wait 3'\necho 'Switch to VT 3 to try the new configuration there.'\necho 'trial shown 3'\necho '9 s left to press k.'\necho 'trial kept 3'\necho 'wrote /etc/vtium/vtium.conf'\nexit 0\n",
    );
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../vtium/install/vtium.conf.example");
    let drafts = root.join("config/vtium/drafts");
    std::fs::create_dir_all(&drafts).expect("the store");
    std::fs::copy(&example, drafts.join("pty.conf")).expect("the draft");
    std::fs::write(root.join("config/vtium/vtium-config.conf"), "draft = pty\n")
        .expect("the settings");
    let mut c = Console::start(master, 100, 30, Kind::Vtium { ops: true }, TAKES);
    let vtium = no_status(&root);
    let child = tui_with(
        &slave,
        &root,
        &[
            "--sudo".as_ref(),
            sudo.as_os_str(),
            "--vtium".as_ref(),
            vtium.as_os_str(),
        ],
    );
    to_looks(&mut c);
    new_look(&mut c);
    save(&mut c);
    c.until("sudo's prompt", |s| {
        s.screen.contains("[sudo] password for test:")
    });
    c.key(b"secret\r");
    let saved = saved_system(&root);
    c.until("saved", |s| s.screen.contains(&saved));
    c.key(b"\r");
    c.key(b"\x03");
    assert_eq!(status(child), 130);
    c.drained(&slave);
    let written = String::from_utf8_lossy(&c.written()).into_owned();
    assert!(written.contains("Switch to VT 3 to try"), "{written}");
    assert!(written.contains("9 s left to press k."), "{written}");
    for unseen in ["trial wait 3", "trial kept 3", "wrote /etc/vtium"] {
        assert!(!written.contains(unseen), "{unseen}: {written}");
    }
}

/// A stand-in for vtium under `root` that runs this build's console for
/// everything but `vtium console status`, which it fails, so a save of
/// the system's file asks nothing whatever runs on this machine.
///
/// `vtium check-config` runs with `--no-devices`, so the check reads the
/// rules alone and never this machine's displays and input devices. A
/// machine whose displays all read as disconnected, as a desktop's do
/// while its monitors sleep, otherwise gets a note for each built-in rule
/// that matches nothing and two more for the missing display, and the
/// longer output pushes the line of sudo's stand-in off Save's last
/// screen.
fn no_status(root: &Path) -> PathBuf {
    let stand_in = root.join("vtium-no-status");
    script::executable(
        &stand_in,
        &format!(
            "#!/bin/sh\n[ \"$1 $2\" = 'console status' ] && {{ echo 'vtium console status: not here' >&2; exit 1; }}\n[ \"$1\" = check-config ] && {{ shift; exec '{0}' check-config --no-devices \"$@\"; }}\nexec '{0}' \"$@\"\n",
            console_bin::vtium().display()
        ),
    );
    stand_in
}

/// `vtium config install` at a terminal does what the TUI's Save does:
/// it enables vtium on the VT a head names and asks before it starts and
/// restarts vtium, and a no starts and restarts nothing (ADR-1201 D5).
#[test]
fn the_command_line_install_at_a_terminal_asks_as_the_tui_does() {
    for (answer, restarted) in [
        (
            "y",
            "systemctl start vtium@tty12\nsystemctl restart vtium@tty2\n",
        ),
        ("n", ""),
    ] {
        let (master, slave) = pair(100, 30);
        let (root, options) = system_install(&format!("install-vts-{answer}"));
        let c = Console::start(master, 100, 30, Kind::Vtium { ops: true }, TAKES);
        let io = || Stdio::from(slave.as_fd().try_clone_to_owned().expect("dup"));
        let child = home::command("setsid")
            .arg("--ctty")
            .arg(env!("CARGO_BIN_EXE_vtium-config"))
            .arg("--no-banner")
            .args(&options)
            .envs([stand_ins(&root), system(&root)])
            .arg("install")
            .env("XDG_STATE_HOME", root.join("state"))
            .env("XDG_CONFIG_HOME", root.join("config"))
            .stdin(io())
            .stdout(io())
            .stderr(io())
            .spawn()
            .expect("setsid runs");
        let asked = c
            .until("asked to restart", |s| s.screen.contains("[y/N]"))
            .replace('\n', "");
        assert!(
            asked.contains("Start vtium on VT 12, and restart it on VT 2? [y/N]"),
            "{asked}"
        );
        let mut c = c;
        c.key(format!("{answer}\r").as_bytes());
        assert_eq!(status(child), 0, "{answer}");
        c.drained(&slave);
        assert_eq!(
            ran(&root),
            format!("enable --direct 12\n{restarted}"),
            "{answer}"
        );
    }
}

/// A test that names no stand-in for systemctl gets an error where the
/// install would start and restart vtium, and the host's own
/// `/usr/bin/systemctl`, which the build names, never runs. Once this
/// test's install did run it, which opened a polkit prompt on the desktop
/// of the person who ran the tests.
#[test]
fn an_install_whose_test_names_no_stand_in_never_runs_the_host_s_systemctl() {
    let (master, slave) = pair(100, 30);
    let (root, options) = system_install("install-no-stand-ins");
    let c = Console::start(master, 100, 30, Kind::Vtium { ops: true }, TAKES);
    let io = || Stdio::from(slave.as_fd().try_clone_to_owned().expect("dup"));
    let child = home::command("setsid")
        .arg("--ctty")
        .arg(env!("CARGO_BIN_EXE_vtium-config"))
        .arg("--no-banner")
        .args(&options)
        .arg("install")
        .envs([system(&root)])
        .env("XDG_STATE_HOME", root.join("state"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .stdin(io())
        .stdout(io())
        .stderr(io())
        .spawn()
        .expect("setsid runs");
    c.until("asked to restart", |s| s.screen.contains("[y/N]"));
    let mut c = c;
    c.key(b"y\r");
    let shown = c.until("refused systemctl", |s| {
        s.screen
            .contains(vtium_config_core::words::SYSTEMCTL_FAILED)
    });
    status(child);
    c.drained(&slave);
    // the refusal, which the screen may wrap at any blank
    let joined: String = shown.split_whitespace().collect();
    assert!(
        joined.contains("neverrunsthehost's/usr/bin/systemctl"),
        "{shown}"
    );
    // the stand-in vtium enabled VT 12, and no systemctl ran
    assert_eq!(ran(&root), "enable --direct 12\n");
}

/// `restore 1 --apply` installs the system's vtium.conf through the
/// root step `install` takes, `sudo vtium-config apply DIR`, with the
/// earlier file in the bundle; before it, it says when each part takes
/// effect, and with no terminal it prints the commands that would start
/// and restart vtium, as `install` does.
///
/// References:
/// - ADR-1403 D8: `restore N --apply`, and install's root step.
/// - ADR-1201 D5: the step after the install.
#[test]
fn restore_apply_installs_the_system_s_file_through_sudo_vtium_config_apply() {
    let (root, options) = system_install("restore-apply");
    // the stand-in for sudo also records its argv and the bundle's
    // vtium.conf, and installs nothing
    script::executable(
        &root.join("sudo"),
        "#!/bin/sh\n[ \"$*\" = '-n -N -v' ] && exit 1\nd=$(dirname \"$0\")\nprintf '%s\\n' \"$@\" >> \"$d/sudo.argv\"\n[ \"$1\" = -n ] && shift\nif [ \"$2\" = apply ]; then cp \"$3/vtium.conf\" \"$d/bundled.conf\"; echo \"wrote /etc/vtium/vtium.conf\"; exit 0; fi\nVTIUM_ROOT=1 PATH=\"$d/bin:$PATH\" exec \"$@\"\n",
    );
    let draft =
        std::fs::read_to_string(root.join("config/vtium/drafts/pty.conf")).expect("the draft");
    let earlier = format!("# the earlier file\n{draft}");
    let installed = root.join("config/vtium/installed");
    std::fs::create_dir_all(&installed).expect("the history");
    std::fs::write(installed.join("pty-1.conf"), &earlier).expect("an earlier file");
    let ran = home::command(env!("CARGO_BIN_EXE_vtium-config"))
        .arg("--no-banner")
        .args(&options)
        .envs([stand_ins(&root), system(&root)])
        .args(["restore", "1", "--apply"])
        .env("XDG_STATE_HOME", root.join("state"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .stdin(Stdio::null())
        .output()
        .expect("vtium-config runs");
    let out = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(
        ran.status.code(),
        Some(0),
        "{out}{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let argv = std::fs::read_to_string(root.join("sudo.argv")).expect("sudo ran");
    // sudo's first command is the install, `vtium-config apply DIR`; the
    // enable of VT 12 follows it
    let argv: Vec<&str> = argv.lines().filter(|a| *a != "-n").collect();
    assert_eq!(
        argv.get(..2),
        Some(&[env!("CARGO_BIN_EXE_vtium-config"), "apply"][..]),
        "{argv:?}"
    );
    assert!(
        argv.get(2)
            .is_some_and(|dir| dir.starts_with(root.join("state/vtium").to_str().expect("a path"))),
        "{argv:?}"
    );
    assert_eq!(
        std::fs::read_to_string(root.join("bundled.conf")).expect("the bundle's vtium.conf"),
        earlier
    );
    assert!(
        out.contains(
            &vtium_config_core::effect::words::takes_effect(vtium_config_core::effect::Parts {
                conf: true,
                system: true,
                sudo: true,
                offer: vtium_config_core::effect::Offer::PrintsCommands,
                ..Default::default()
            })
            .into_iter()
            .map(|line| format!("{line}\n"))
            .collect::<String>()
        ),
        "{out}"
    );
}

/// `restore --default` at a terminal is gated: it says what it replaces
/// and asks, and a no installs nothing and makes no draft, exit 1. A yes
/// makes the draft `default` from vtium's default configuration and
/// installs it through the root step `install` takes, `sudo vtium-config
/// apply DIR`.
///
/// References:
/// - ADR-1403 D8: `restore --default` and its gate, and install's root
///   step.
#[test]
fn restore_default_at_a_terminal_asks_and_installs_only_after_a_yes() {
    use vtium_config_core::flowcli::words;
    for (answer, code) in [("n", 1), ("yes", 0)] {
        let (master, slave) = pair(100, 30);
        let (root, options) = system_install(&format!("restore-default-{answer}"));
        // the stand-in for sudo also records its argv and the bundle's
        // vtium.conf, and installs nothing
        script::executable(
            &root.join("sudo"),
            "#!/bin/sh\n[ \"$*\" = '-n -N -v' ] && exit 1\nd=$(dirname \"$0\")\nprintf '%s\\n' \"$@\" >> \"$d/sudo.argv\"\n[ \"$1\" = -n ] && shift\nif [ \"$2\" = apply ]; then cp \"$3/vtium.conf\" \"$d/bundled.conf\"; echo \"wrote /etc/vtium/vtium.conf\"; exit 0; fi\nVTIUM_ROOT=1 PATH=\"$d/bin:$PATH\" exec \"$@\"\n",
        );
        let c = Console::start(master, 100, 30, Kind::Vtium { ops: true }, TAKES);
        let io = || Stdio::from(slave.as_fd().try_clone_to_owned().expect("dup"));
        let child = home::command("setsid")
            .arg("--ctty")
            .arg(env!("CARGO_BIN_EXE_vtium-config"))
            .arg("--no-banner")
            .args(&options)
            .envs([stand_ins(&root), system(&root)])
            .args(["restore", "--default"])
            .env("XDG_STATE_HOME", root.join("state"))
            .env("XDG_CONFIG_HOME", root.join("config"))
            .stdin(io())
            .stdout(io())
            .stderr(io())
            .spawn()
            .expect("setsid runs");
        let asked = c
            .until("asked", |s| s.screen.contains("[y/N]"))
            .replace('\n', "");
        assert!(
            asked.contains(&format!("{} [y/N]", words::DEFAULT_QUESTION)),
            "{asked}"
        );
        assert!(
            asked.contains("with vtium's default configuration"),
            "says what it replaces: {asked}"
        );
        assert!(
            !root.join("sudo.argv").exists(),
            "nothing runs as root before the answer"
        );
        let mut c = c;
        // a no to the restart question that follows the install
        c.key(format!("{answer}\rn\r").as_bytes());
        assert_eq!(status(child), code, "{answer}");
        c.drained(&slave);
        let draft = root.join("config/vtium/drafts/default.conf");
        if answer == "n" {
            assert!(
                !root.join("sudo.argv").exists(),
                "a no runs nothing as root"
            );
            assert!(!draft.exists(), "a no makes no draft");
            assert!(
                String::from_utf8_lossy(&c.written()).contains(words::DEFAULT_NOT_INSTALLED),
                "{:?}",
                String::from_utf8_lossy(&c.written())
            );
        } else {
            let argv = std::fs::read_to_string(root.join("sudo.argv")).expect("sudo ran");
            let argv: Vec<&str> = argv.lines().filter(|a| *a != "-n").collect();
            assert_eq!(
                argv.get(..2),
                Some(&[env!("CARGO_BIN_EXE_vtium-config"), "apply"][..]),
                "{argv:?}"
            );
            let default = vtium_config_core::drafts::default_text();
            assert_eq!(
                std::fs::read_to_string(root.join("bundled.conf"))
                    .expect("the bundle's vtium.conf"),
                default
            );
            assert_eq!(
                std::fs::read_to_string(&draft).expect("the draft default"),
                default
            );
        }
    }
}

// A key typed in the same write as u reaches vtium-config while vtium's
// banner asks, and does nothing: vtium reads the console's keys itself.
#[test]
fn a_key_typed_with_u_does_nothing_while_the_banner_asks() {
    let (mut c, child, slave) = started("in-flight", Kind::Vtium { ops: true }, 80, 25);
    c.key(b"ux");
    c.until("said vtium's banner asks", |s| s.screen.contains(TRYING));
    c.banner("x");
    c.until("said the console went back", |s| {
        s.screen.contains("The console went back.")
    });
    c.key(b"q");
    assert_eq!(status(child), 0);
    c.drained(&slave);
    assert_eq!(c.switches(), Vec::<String>::new());
    assert_eq!(c.font(), "unifont");
}

#[test]
fn sighup_sigint_and_sigquit_give_nothing_back() {
    use rustix::process::Signal;
    for (signal, n) in [(Signal::HUP, 1), (Signal::INT, 2), (Signal::QUIT, 3)] {
        let (mut c, child, slave) =
            started(&format!("signal-{n}"), Kind::Vtium { ops: true }, 80, 25);
        c.key(b"u");
        c.until("drew unscii-8", |s| s.font == "unscii-8");
        let pid = rustix::process::Pid::from_raw(child.id() as i32).expect("a pid");
        rustix::process::kill_process(pid, signal).expect("kill");
        assert_eq!(status(child), 128 + n, "signal {n}");
        c.drained(&slave);
        assert_eq!(c.switches(), Vec::<String>::new(), "signal {n}");
        assert_eq!(c.font(), "unscii-8", "signal {n}");
        assert!(cooked(&slave), "signal {n}");
    }
}

#[test]
fn a_terminal_that_closes_ends_the_tui() {
    // the test answers on the master itself, then closes it
    let (mut master, slave) = pair(80, 25);
    let (root, fonts) = looks_fixture("closed");
    let mut child = tui(&slave, &root, &fonts);
    drop(slave);
    let mut got = Vec::new();
    let mut buf = [0u8; 4096];
    while !got.windows(3).any(|w| w == b"\x1b[c") {
        let n = master.read(&mut buf).expect("the requests");
        got.extend_from_slice(&buf[..n]);
    }
    master
        .write_all(b"\x1bP>|vtium(test)\x1b\\\x1b]50;unifont\x1b\\\x1b[?62c")
        .expect("the answers");
    // the TUI opens on the Flow tab: the Looks tab, then a look
    master.write_all(LOOKS_TAB).expect("Alt-L");
    master.write_all(b"u").expect("Use's key");
    let asked = b"\x1b]50;trial:look:";
    while !got.windows(asked.len()).any(|w| w == asked) {
        let n = master.read(&mut buf).expect("the request");
        got.extend_from_slice(&buf[..n]);
    }
    drop(master);
    // bounded only so a hang fails instead of stopping the test run
    let (done, ended) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = done.send(child.wait());
    });
    let status = ended
        .recv_timeout(Duration::from_secs(60))
        .expect("the TUI ends when its terminal closes")
        .expect("wait");
    let code = status
        .code()
        .unwrap_or_else(|| 128 + status.signal().unwrap_or(0));
    assert!(
        matches!(code, 1 | 129),
        "the hangup's status, or a failed write's: {code}"
    );
}

/// The font helper the TUI starts holds only its three pipes, never a copy
/// of the user's terminal, which a font could write to, nor a descriptor
/// the TUI inherited; and while that font helper does not answer, the TUI
/// goes on taking keys.
#[test]
fn the_helper_holds_none_of_the_terminal_and_a_silent_one_holds_up_no_key() {
    let (master, slave) = pair(80, 25);
    let (root, fonts) = looks_fixture("silent-helper");
    // A stand-in for the helper, which never answers. The shell lists the
    // descriptors it inherited before it becomes sleep, because sleep holds
    // descriptors of its own while it starts (the dynamic loader holds each
    // library open while it maps it). `ls` takes the list inside a subshell,
    // a child of the shell, and the redirect to the list belongs to that
    // subshell, so the shell's own descriptors do not change while the list
    // is taken. A plain `ls ... > file` would let a shell such as dash, which
    // Ubuntu runs as /bin/sh, apply the redirect in the shell itself and keep
    // its real stdout on a spare descriptor, which the list then shows. The
    // stand-in runs under bash all the same, so every machine runs the same
    // shell. The shell renames the list into place, so the test reads either
    // no list or the whole of it, and the partial list's name carries the
    // shell's pid, so no other stand-in can rename it.
    let helper = root.join("helper");
    script::executable(
        &helper,
        "#!/bin/bash\n( ls -l /proc/$$/fd ) > \"$0.fds.$$\"\nmv \"$0.fds.$$\" \"$0.fds\"\nexec sleep 30\n",
    );
    let mut c = Console::start(master, 80, 25, Kind::Vtium { ops: true }, TAKES);
    // The TUI inherits a descriptor without close-on-exec, as a CI runner
    // leaves some open, and must not pass it on to the helper. dup's copy
    // lacks the flag. Other tests' children that start meanwhile inherit it
    // too, which does them no harm, since it is only /dev/null.
    let leaked =
        rustix::io::dup(File::open("/dev/null").expect("/dev/null")).expect("a leaked descriptor");
    let child = tui_with(
        &slave,
        &root,
        &[
            "--configdir".as_ref(),
            root.as_os_str(),
            "--frits".as_ref(),
            fonts.as_os_str(),
            "--helper".as_ref(),
            helper.as_os_str(),
        ],
    );
    drop(leaked);
    to_looks(&mut c);
    // the stand-in lists what the TUI gave it
    let fds_file = root.join("helper.fds");
    let deadline = now() + Duration::from_secs(60);
    let listed = loop {
        if let Ok(listed) = std::fs::read_to_string(&fds_file) {
            break listed;
        }
        assert!(now() < deadline, "the helper never started");
        std::thread::yield_now();
    };
    // After its "total" line, each line of `ls -l` reads "... <number> ->
    // <target>". A line without a target, which `ls` writes when it cannot
    // read the link, fails the test rather than hiding a descriptor.
    let all: Vec<(u32, String)> = listed
        .lines()
        .filter(|line| !line.starts_with("total "))
        .map(|line| {
            let parsed = line.split_once(" -> ").and_then(|(left, to)| {
                let n = left.split_whitespace().last()?.parse().ok()?;
                Some((n, to.to_owned()))
            });
            parsed.unwrap_or_else(|| panic!("a descriptor and its target: {line:?}"))
        })
        .collect();
    // The shell also holds the script it reads, on one descriptor of its own
    // (bash keeps it on 255) that it closes when it becomes sleep. That entry
    // is the shell's, not the TUI's, so the test leaves it out.
    let script = std::fs::canonicalize(&helper).expect("the stand-in's path");
    let script = script.to_string_lossy();
    let (on_script, mut fds): (Vec<_>, Vec<_>) = all.into_iter().partition(|(_, to)| *to == script);
    assert!(
        on_script.len() <= 1,
        "the shell holds its script once: {on_script:?}"
    );
    fds.sort();
    let numbers: Vec<u32> = fds.iter().map(|(n, _)| *n).collect();
    assert_eq!(
        numbers,
        [0, 1, 2],
        "only its stdin and stdout pipes and stderr: {fds:?}"
    );
    assert!(
        fds.iter().all(|(_, to)| !to.starts_with("/dev/pts")),
        "no terminal: {fds:?}"
    );
    // keys reach the TUI while the helper is silent
    to_eight(&mut c);
    c.key(b"u");
    c.until("switched", |s| s.font == "unscii-8");
    keep_then_discard(&mut c);
    assert_eq!(status(child), 0);
}

/// Now, for a wait bounded only so the test fails instead of hanging.
#[expect(
    clippy::disallowed_methods,
    reason = "the wait for the stand-in helper is bounded so the test fails instead of hanging"
)]
fn now() -> std::time::Instant {
    std::time::Instant::now()
}

/// Whether `screen` reads as the whole screen below the minimum size with
/// nothing else on it: `line`, broken between words over its first rows,
/// and every row after them empty.
fn reads_whole(screen: &str, line: &str) -> bool {
    let rows: Vec<&str> = screen.lines().collect();
    let shown = rows.iter().take_while(|r| !r.is_empty()).count();
    rows[..shown].join(" ") == line && rows[shown..].iter().all(|r| r.is_empty())
}
