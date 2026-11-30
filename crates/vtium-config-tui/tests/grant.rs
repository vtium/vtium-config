//! Use of a look whose font only the draft activates, through the loop the
//! binary runs: Use asks root, through the step Save uses, to let the
//! console try the font, and the console draws it once root has written
//! the grant. Root's step runs as `apply DIR` runs, in this process, into
//! a folder of the test's own, through a runner that stands in for sudo,
//! so no test reaches the host's sudo. A refusal leaves the console as it
//! was, and Esc during the countdown puts the console back and writes
//! nothing to the configuration.
//!
//! Each test runs on the screen map's machine at 100×30 and 80×25, with a
//! stand-in vtium console that answers the TUI's questions and records
//! each font switch it takes.
//!
//! References:
//! - ADR-1205 D4, its note of 2026-11-30: Use asks root for the grant of a trial of a font that only the draft activates, through `sudo vtium-config apply`, and nothing under /etc changes for a trial.
//! - ADR-1201 D4, its note of 2026-11-29: Esc or the countdown's end puts the console back and writes nothing.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use ratatui_core::layout::Rect;
use ratatui_core::terminal::Frame;
use vtium_config_core::apply::TrialGrant;
use vtium_config_core::document::{Change as DocChange, Edit};
use vtium_config_core::drafts::Session;
use vtium_config_core::flowmodel::Present;
use vtium_config_core::places::Paths;
use vtium_config_core::store::Store;
use vtium_config_core::ui::{Action, Change, Command, Shared};
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{App, Size};
use vtium_config_tui::live::grant::{Granted, ask_root};
use vtium_config_tui::live::machine::{Machine as Loop, Ready};
use vtium_config_tui::port::{self, Port, Wake};
use vtium_config_tui::save::privileged::{Before, Sudo};
use vtium_config_widgets::tab::Tab;

use common::{Machine, SIZES};

/// What the stand-in console and the stand-in sudo did, in order.
type Did = Rc<RefCell<Vec<String>>>;

/// The font the stand-in console draws when the TUI starts.
const START: &str = "unifont";

/// The look Use applies.
const LOOK: &str = "granted";

/// The Looks tab's stand-in: `u` uses [`LOOK`].
struct Looks;

impl Tab<Shared, Action, Command> for Looks {
    fn name(&self) -> &'static str {
        "Looks"
    }

    fn letter(&self) -> char {
        'l'
    }

    fn node(&self) -> &'static str {
        "looks"
    }

    fn draw(&self, _shared: &Shared, _frame: &mut Frame<'_>, _area: Rect) {}

    fn update(&mut self, _shared: &Shared, action: Action) -> Vec<Command> {
        match action.row {
            "u.view.looks" => vec![Command::Change(Change::Use(LOOK.to_owned()))],
            _ => Vec::new(),
        }
    }
}

/// A folder of the test's own in the build's target directory, whose
/// folders above pass the trust rule: `etc` with a vtium.conf, a font file
/// that passes the trust rule, and the store's folders. Returns the folder
/// and the font file.
fn folder(test: &str) -> (PathBuf, PathBuf) {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("grant-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for dir in ["etc", "fonts"] {
        std::fs::create_dir_all(root.join(dir)).expect("the folder");
        std::fs::set_permissions(root.join(dir), std::fs::Permissions::from_mode(0o755))
            .expect("its mode");
    }
    std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o755)).expect("its mode");
    std::fs::write(root.join("etc/vtium.conf"), "version = 1\n").expect("vtium.conf");
    let font = root.join("fonts/granted-1.ttf");
    std::fs::write(&font, "a font").expect("the font");
    std::fs::set_permissions(&font, std::fs::Permissions::from_mode(0o644)).expect("its mode");
    (root, font)
}

/// The screen map's shared state with the look [`LOOK`], drawn in `font`
/// at 12 pt and activated in the draft alone, the fonts judged as the
/// account the test runs as judges them.
fn shared_with(font: &Path) -> Shared {
    let mut shared = common::console_shared(Machine::Map);
    let text = format!(
        "{}[look {LOOK}]\nfont-name = {}\nfont-size = 12\n",
        shared.document().text(),
        font.display()
    );
    shared
        .change(DocChange::new("a look".to_owned(), Edit::Text(text)))
        .expect("the look");
    shared
        .change(DocChange::new(
            "activate".to_owned(),
            Edit::Active {
                path: font.to_path_buf(),
                change: Some(vtium_config_core::batch::Change::Activate),
            },
        ))
        .expect("the activation");
    let mut reads = shared.fonts.reads().cloned().expect("the fixture's reads");
    reads.euid = rustix::process::geteuid().as_raw();
    shared.read_fonts(reads);
    shared
}

/// A machine whose root step is `apply DIR` run in this process on the
/// folder `root`, through a runner that stands in for sudo and records
/// each command; where `refuse` holds, the stand-in sudo refuses.
struct Rooted {
    root: PathBuf,
    refuse: bool,
    did: Did,
}

impl Rooted {
    fn paths(&self) -> Paths {
        Paths {
            configdir: self.root.join("etc"),
            frits: Err("no font sets on this machine".to_owned()),
            drafts: self.root.join("bundles"),
            sudo: "sudo".into(),
            vtium: "/bin/false".into(),
            helper: vtium_config_core::specimen::Helper::at(self.root.join("no-helper")),
            sys: self.root.join("sys"),
        }
    }
}

impl Loop for Rooted {
    fn devices(&mut self) -> Option<Present> {
        None
    }

    fn ready_font(&mut self, _source: &Path) -> Result<Ready, String> {
        Err("no fonts here".to_owned())
    }

    fn grant(
        &mut self,
        font: &str,
        paths: &[PathBuf],
        before: Before<'_>,
    ) -> Result<Granted, String> {
        let p = self.paths();
        let targets = p.targets();
        let helper = p.helper.clone();
        let session = Session {
            store: Store {
                config: self.root.join("config"),
                state: self.root.join("state"),
            },
            paths: &p,
        };
        let grant = TrialGrant {
            tty: "tty3".to_owned(),
            font: font.to_owned(),
            paths: paths.to_vec(),
        };
        let refuse = self.refuse;
        let did = Rc::clone(&self.did);
        let mut run = |argv: &[OsString]| -> std::io::Result<(bool, String)> {
            let words: Vec<String> = argv
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            did.borrow_mut().push(format!(
                "root {}",
                words
                    .get(words.len().saturating_sub(2))
                    .cloned()
                    .unwrap_or_default()
            ));
            if refuse {
                return Ok((false, "sudo: 3 incorrect password attempts".to_owned()));
            }
            let dir = words.last().cloned().into_iter().collect::<Vec<_>>();
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let status =
                vtium_config_core::apply::command(&dir, &targets, &helper, &mut out, &mut err);
            out.extend(err);
            Ok((status == 0, String::from_utf8_lossy(&out).into_owned()))
        };
        ask_root(&session, &grant, Sudo::Asks, &mut run, before)
    }
}

/// A vtium console: it answers XTVERSION, each OSC 50 query with the font
/// it draws, the trial query with the trial that runs, and DA1, takes
/// each OSC 50 switch and records it. Between the replies it hands the
/// loop the keys `keys`, one at a time, then ends each wait the update
/// asks for at once, and hangs up when nothing is left.
struct Console {
    size: Size,
    font: String,
    trial: Option<String>,
    replies: VecDeque<u8>,
    keys: VecDeque<&'static [u8]>,
    armed: bool,
    did: Did,
}

impl Console {
    fn osc_50(&mut self, text: &str) {
        if text == "?" {
            self.replies
                .extend(format!("\x1b]50;{}\x1b\\", self.font).into_bytes());
            return;
        }
        if text == "trial:?" {
            let ran = self.trial.clone().unwrap_or_default();
            self.replies
                .extend(format!("\x1b]50;trial:{ran}\x1b\\").into_bytes());
            return;
        }
        self.did.borrow_mut().push(format!("console {text}"));
        if let Some((size, name)) = text.strip_prefix("trial:").and_then(|r| r.split_once(':')) {
            self.font = name.to_owned();
            self.trial = Some(format!("{size}:{name}"));
        } else if text.starts_with("keep:") {
            self.trial = None;
        } else {
            self.font = text.strip_prefix("back:").unwrap_or(text).to_owned();
            self.trial = None;
        }
    }
}

impl Port for Console {
    fn size(&mut self) -> Size {
        self.size
    }

    fn write(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        let text = String::from_utf8_lossy(bytes).into_owned();
        let mut rest = text.as_str();
        while let Some(at) = rest.find('\x1b') {
            rest = rest.get(at..).expect("an escape");
            if let Some(after) = rest.strip_prefix("\x1b[>q") {
                self.replies.extend(b"\x1bP>|vtium(0.1.0)\x1b\\");
                rest = after;
            } else if let Some(after) = rest.strip_prefix("\x1b[c") {
                self.replies.extend(b"\x1b[?62;22c");
                rest = after;
            } else if let Some(after) = rest.strip_prefix("\x1b]50;") {
                let end = after.find("\x1b\\").expect("OSC 50 ends with ST");
                let name = after.get(..end).expect("the name").to_owned();
                self.osc_50(&name);
                rest = after.get(end + 2..).expect("the rest");
            } else {
                rest = rest.get(1..).expect("the rest");
            }
        }
        Ok(())
    }

    fn arm(&mut self, _after: Duration) {
        self.armed = true;
    }

    fn wait(&mut self) -> std::io::Result<Vec<Wake>> {
        if !self.replies.is_empty() {
            let bytes: Vec<u8> = self.replies.drain(..).collect();
            return Ok(vec![Wake::Bytes(bytes)]);
        }
        if let Some(key) = self.keys.pop_front() {
            return Ok(vec![Wake::Bytes(key.to_vec())]);
        }
        if std::mem::take(&mut self.armed) {
            return Ok(vec![Wake::Timeout]);
        }
        Ok(vec![Wake::Signal(1)])
    }

    fn step_aside(
        &mut self,
        aside: &mut dyn FnMut() -> std::io::Result<()>,
    ) -> std::io::Result<()> {
        aside()
    }
}

/// Runs the loop at `size` with `keys` from the console, on the folder of
/// `test`, the stand-in sudo refusing where `refuse` holds. Returns the
/// folder, the font file, what was done in order, and the message line.
fn run(
    test: &str,
    size: (u16, u16),
    keys: &[&'static [u8]],
    refuse: bool,
) -> (PathBuf, PathBuf, Vec<String>) {
    let (root, font) = folder(&format!("{test}-{}x{}", size.0, size.1));
    let did = Did::default();
    let grid = Size::grid(size.0, size.1);
    let tabs: Vec<BoxTab> = vec![Box::new(Looks)];
    let app = App::new(tabs, shared_with(&font), grid, false);
    let mut console = Console {
        size: grid,
        font: START.to_owned(),
        trial: None,
        replies: VecDeque::new(),
        keys: keys.iter().copied().collect(),
        armed: false,
        did: Rc::clone(&did),
    };
    let mut machine = Rooted {
        root: root.clone(),
        refuse,
        did: Rc::clone(&did),
    };
    port::drive_with(&mut console, &mut machine, app, None).expect("the loop");
    let done = did.borrow().clone();
    (root, font, done)
}

/// The grant's file the root step writes for the console of tty3 under
/// the folder `root`.
fn grant_file(root: &Path) -> PathBuf {
    root.join("etc/run/tty3").join(vtium_settings::grant::FILE)
}

// `u` on a look whose font only the draft activates asks root first, and
// the console tries the font only once root wrote the grant, which names
// that font. Esc during the countdown puts the console back, and nothing
// in the configuration's folder changes: vtium.conf stays, and no batch
// file is written.
#[test]
fn use_asks_root_for_the_grant_then_tries_the_font_and_esc_writes_nothing() {
    for size in SIZES {
        let (root, font, did) = run("esc", size, &[b"u", b"\x1b"], false);
        let font = font.display().to_string();
        let draft = did.first().cloned().unwrap_or_default();
        assert_eq!(
            draft.split_once(' ').map(|(w, _)| w),
            Some("root"),
            "{did:?}"
        );
        assert_eq!(
            did.get(1..),
            Some(
                &[
                    format!("console trial:12:{font}"),
                    format!("console back:{START}"),
                ][..]
            ),
            "{size:?}: {did:?}"
        );
        let grant = vtium_settings::grant::Grant::parse(
            &std::fs::read(grant_file(&root)).expect("root wrote the grant"),
        )
        .expect("a grant");
        assert_eq!(grant.font, font);
        assert_eq!(grant.paths, [PathBuf::from(&font)]);
        assert_eq!(
            std::fs::read_to_string(root.join("etc/vtium.conf")).expect("vtium.conf"),
            "version = 1\n",
            "Esc writes nothing"
        );
        assert!(
            !root.join("etc/batch.conf").exists(),
            "Esc activates nothing"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}

// Where root refuses the grant, or the person cancels sudo, the console
// is never switched and no grant is written.
#[test]
fn a_grant_root_refuses_leaves_the_console_as_it_was() {
    for size in SIZES {
        let (root, _font, did) = run("refused", size, &[b"u"], true);
        assert_eq!(did.len(), 1, "{size:?}: the root step alone: {did:?}");
        assert!(did.iter().all(|d| d.starts_with("root ")), "{did:?}");
        assert!(!grant_file(&root).exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}

// A font that a `-` line of batch.conf turns off gets no grant from the
// root step, so the console is never switched.
#[test]
fn a_font_the_batch_turns_off_is_never_tried() {
    for size in SIZES {
        let (root, font) = folder(&format!("off-{}x{}", size.0, size.1));
        let batch = root.join("etc/batch.conf");
        std::fs::write(&batch, format!("-{}\n", font.display())).expect("batch.conf");
        std::fs::set_permissions(&batch, std::fs::Permissions::from_mode(0o644)).expect("mode");
        let did = Did::default();
        let grid = Size::grid(size.0, size.1);
        let app = App::new(vec![Box::new(Looks)], shared_with(&font), grid, false);
        let mut console = Console {
            size: grid,
            font: START.to_owned(),
            trial: None,
            replies: VecDeque::new(),
            keys: [&b"u"[..]].into_iter().collect(),
            armed: false,
            did: Rc::clone(&did),
        };
        let mut machine = Rooted {
            root: root.clone(),
            refuse: false,
            did: Rc::clone(&did),
        };
        port::drive_with(&mut console, &mut machine, app, None).expect("the loop");
        let did = did.borrow().clone();
        assert_eq!(did.len(), 1, "{size:?}: the root step alone: {did:?}");
        assert!(!grant_file(&root).exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
