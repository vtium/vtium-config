//! What follows a save and what Save's review shows as the document
//! changes under it: the batch read again after a save that activates a
//! font, the done line on a macro's scratch copy, the check a scratch copy
//! runs, the problems of the document as Update leaves it, the way to the
//! Problems list from the review, and the line on sudo, which only a user
//! other than root sees. Each test drives the App, the loop or the scratch
//! machine over the screen map's machine.
//!
//! References:
//! - ADR-1403 D8, "Save: the review, then sudo once": the review's parts,
//!   the problems the check reports, and sudo asking once.
//! - ADR-1208 D5: on a scratch copy, Save runs the check, changes nothing
//!   under /etc, and marks the document saved.
//! - ADR-1205 D4: the fonts' marks are judged against the batch the
//!   system holds.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use vtium_config_core::batch::Changes;
use vtium_config_core::document::{Change, Document, Edit, Installed};
use vtium_config_core::draft::Plan;
use vtium_config_core::drafts::{Checked, Verdict};
use vtium_config_core::fixture;
use vtium_config_core::flowmodel::Present;
use vtium_config_core::store::Store;
use vtium_config_core::ui::shared::FontReads;
use vtium_config_core::ui::{Effect, Op, Shared};
use vtium_config_tui::app::{App, Event, Size};
use vtium_config_tui::live::machine::{Machine as Loop, Ready};
use vtium_config_tui::player::scratch::{self, Scratch, would_install};
use vtium_config_tui::port::{self, Wake};
use vtium_config_tui::save::review::Review;
use vtium_config_tui::save::{Came, Saved};
use vtium_config_widgets::frame::Mode;
use vtium_config_widgets::keys::Key;

use common::{Machine, Script, app_on, keys, press, text};

/// The font the tests activate.
const TERMINUS: &str = "/usr/share/fonts/misc/ter-u16n.psf.gz";

/// The screen map's machine, with Terminus activated in the open
/// document beside its change to a size.
fn activated() -> Shared {
    let mut shared = Machine::Map.shared();
    shared
        .change(Change::new(
            "Terminus active",
            Edit::Active {
                path: PathBuf::from(TERMINUS),
                change: Some(vtium_config_core::batch::Change::Activate),
            },
        ))
        .expect("activated");
    shared
}

/// Ctrl+S, the loop's read of what is installed, then Ctrl+S on the
/// review: the effects of the second Ctrl+S.
fn review_and_save(app: &mut App) -> Vec<Effect> {
    assert_eq!(press(app, Key::ctrl('s')), vec![Effect::Desk(Op::Prepare)]);
    let installed = app.shared().document().installed().clone();
    app.event(Event::Save(Came::Read(Ok(installed))));
    assert_eq!(app.node(), "any.save");
    press(app, Key::ctrl('s'))
}

/// What the privileged step hands back for the open document: what the
/// save installs.
fn saved(app: &App) -> Saved {
    let document = app.shared().document();
    Saved::done(
        would_install(document.installed(), document.content()),
        "vtium-config apply: installed.".to_owned(),
    )
}

#[test]
fn a_save_that_activates_a_font_reads_the_batch_again() {
    let (mut app, ..) = app_on(activated(), (100, 30), true);
    let effects = review_and_save(&mut app);
    assert!(
        matches!(effects.as_slice(), [Effect::Install(_)]),
        "{effects:?}"
    );
    let done = saved(&app);
    let after = app.event(Event::Save(Came::Saved(Ok(done))));
    assert_eq!(after, vec![Effect::Desk(Op::Fonts)]);
    // a save that activates nothing leaves the batch as the loop read it
    let (mut app, ..) = common::app(Machine::Map, (100, 30));
    review_and_save(&mut app);
    let done = saved(&app);
    assert_eq!(app.event(Event::Save(Came::Saved(Ok(done)))), vec![]);
}

/// A machine whose save installs the document as it stands, and which
/// counts each read of the batch.
struct Counting {
    shared: Shared,
    reads: Rc<RefCell<usize>>,
}

impl Loop for Counting {
    fn devices(&mut self) -> Option<Present> {
        None
    }
    fn ready_font(&mut self, _source: &Path) -> Result<Ready, String> {
        Err(String::new())
    }
    fn installed(&mut self) -> Result<Installed, String> {
        Ok(self.shared.document().installed().clone())
    }
    fn save(&mut self, _name: &str, _plan: &Plan) -> Result<Saved, String> {
        let document = self.shared.document();
        Ok(Saved::done(
            would_install(document.installed(), document.content()),
            String::new(),
        ))
    }
    fn font_reads(&mut self) -> Option<FontReads> {
        *self.reads.borrow_mut() += 1;
        self.shared.fonts.reads().cloned()
    }
}

#[test]
fn the_loop_reads_the_batch_again_after_a_save_that_activates_a_font() {
    let (app, ..) = app_on(activated(), (100, 30), true);
    let reads = Rc::new(RefCell::new(0));
    let mut machine = Counting {
        shared: activated(),
        reads: Rc::clone(&reads),
    };
    // Ctrl+S opens the review, Ctrl+S saves, and q quits with nothing
    // left to save
    let mut port = Script::new(
        Size::grid(100, 30),
        vec![
            vec![Wake::Bytes(vec![0x13])],
            vec![Wake::Bytes(vec![0x13])],
            vec![Wake::Bytes(b"q".to_vec())],
        ],
    );
    let left = port::drive_on(&mut port, &mut machine, app).expect("the loop runs");
    assert_eq!(left.status, 0);
    assert_eq!(*reads.borrow(), 2, "at start, then after the save");
}

#[test]
fn a_save_on_a_scratch_copy_says_that_the_file_is_unchanged() {
    let (mut app, ..) = common::app(Machine::Map, (100, 30));
    app.set_macro_mode(Some(Mode::ScratchCopy));
    review_and_save(&mut app);
    let done = saved(&app);
    app.event(Event::Save(Came::Saved(Ok(done))));
    let line = app.shared().message.clone().expect("a done line").line;
    assert_eq!(
        line,
        "Saved the scratch copy: 1 change. /etc/vtium/vtium.conf is unchanged. [F1] More"
    );
    assert!(common::unicode_width(&line) <= 80, "{line}");
    // a save for real names the file it wrote
    let (mut app, ..) = common::app(Machine::Map, (100, 30));
    review_and_save(&mut app);
    let done = saved(&app);
    app.event(Event::Save(Came::Saved(Ok(done))));
    let line = app.shared().message.clone().expect("a done line").line;
    assert!(
        line.starts_with("Saved /etc/vtium/vtium.conf: 1 change."),
        "{line}"
    );
}

/// A machine whose check answers `verdict` with one problem, and which
/// keeps the store of each check and the changes each read of the batch
/// counts as saved.
struct Checks {
    verdict: Verdict,
    stores: Vec<PathBuf>,
    after: Vec<Changes>,
}

impl Loop for Checks {
    fn devices(&mut self) -> Option<Present> {
        None
    }
    fn ready_font(&mut self, _source: &Path) -> Result<Ready, String> {
        Err(String::new())
    }
    fn check_in(
        &mut self,
        document: &Document,
        store: &Store,
    ) -> Result<(Checked, PathBuf), String> {
        self.stores.push(store.config.clone());
        let shown = store.config.join(format!("{}.conf", document.name()));
        let checked = Checked {
            verdict: self.verdict,
            problems: vec![format!("{}:1: the check's finding", shown.display())],
            notes: Vec::new(),
        };
        Ok((checked, shown))
    }
    fn font_reads_after(&mut self, saved: &Changes) -> Option<FontReads> {
        self.after.push(saved.clone());
        None
    }
}

/// A scratch folder of this test's own.
fn parent(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "vtium-config-save-follows-{test}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the folder");
    dir
}

#[test]
fn a_scratch_copy_checks_its_own_drafts_and_its_save_runs_the_check() {
    for (verdict, saves) in [(Verdict::Failed, false), (Verdict::Passed, true)] {
        let dir = parent(&format!("{verdict:?}"));
        let mut shared = activated();
        let folder = scratch::copy(&mut shared, &dir).expect("the copy");
        let installed = shared.document().installed().clone();
        let mut real = Checks {
            verdict,
            stores: Vec::new(),
            after: Vec::new(),
        };
        let mut machine = Scratch::new(&mut real, &folder, installed);
        // the check the loop runs once the person pauses
        let (checked, _) = machine.check(shared.document()).expect("a check");
        assert_eq!(checked.verdict, verdict);
        // Save checks again, and refuses what the check refuses
        let name = shared.document().name().to_owned();
        let done = machine.save(&name, &Plan::default());
        assert_eq!(done.is_ok(), saves, "{verdict:?}: {done:?}");
        if let Err(why) = &done {
            assert!(
                why.starts_with("the check found problems in draft workstation."),
                "{why}"
            );
            assert!(why.contains("the check's finding"), "{why}");
        }
        // the batch the walk reads follows what the save would install
        machine.font_reads();
        drop(machine);
        let config = folder.store().config.clone();
        assert_eq!(real.stores, [config.clone(), config], "the scratch drafts");
        let activated = real.after.last().expect("a read").get(Path::new(TERMINUS));
        assert_eq!(
            activated.is_some(),
            saves,
            "{verdict:?}: the activation counts once saved"
        );
        drop(folder);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// What the check of the screen map's draft finds: `n` problems, each a
/// line that names it.
fn findings(n: usize) -> (Checked, PathBuf) {
    let shown = fixture::shown(fixture::padnoir::NAME);
    let checked = Checked {
        verdict: Verdict::Failed,
        problems: (1..=n)
            .map(|i| format!("{}:1: finding number {i}", shown.display()))
            .collect(),
        notes: Vec::new(),
    };
    (checked, shown)
}

#[test]
fn the_review_after_update_shows_the_problems_of_the_merged_text() {
    let (mut app, ..) = common::app(Machine::Map, (100, 30));
    let document = app.shared().document().clone();
    app.event(Event::Checked {
        document,
        found: Ok(findings(1)),
    });
    let installed = app.shared().document().installed().clone();
    let disk =
        installed
            .text
            .clone()
            .expect("installed")
            .replacen("font-size=12", "font-size=13", 1);
    assert_eq!(
        press(&mut app, Key::ctrl('s')),
        vec![Effect::Desk(Op::Prepare)]
    );
    app.event(Event::Save(Came::Read(Ok(Installed {
        text: Some(disk),
        ..installed
    }))));
    keys(&mut app, &["u"]);
    assert_eq!(app.node(), "any.save");
    // the check of the merged document comes back while the review shows
    let merged = app.shared().document().clone();
    app.event(Event::Checked {
        document: merged,
        found: Ok(findings(2)),
    });
    let screen = text(&app);
    assert!(screen.contains("finding number 1"), "{screen}");
    assert!(screen.contains("finding number 2"), "{screen}");
}

#[test]
fn the_review_names_a_way_to_the_problems_list_that_works() {
    let (mut app, ..) = common::app(Machine::Map, (100, 30));
    let document = app.shared().document().clone();
    app.event(Event::Checked {
        document,
        found: Ok(findings(1)),
    });
    review_and_save_open(&mut app);
    let screen = text(&app);
    assert!(
        screen.contains("To fix it: [Esc] goes back, and [Alt+P] there lists the problems."),
        "{screen}"
    );
    keys(&mut app, &["Esc", "Alt-P"]);
    assert_eq!(app.node(), "any.problems");
}

/// Ctrl+S and the loop's read: the review.
fn review_and_save_open(app: &mut App) {
    press(app, Key::ctrl('s'));
    let installed = app.shared().document().installed().clone();
    app.event(Event::Save(Came::Read(Ok(installed))));
    assert_eq!(app.node(), "any.save");
}

#[test]
fn the_review_says_sudo_asks_only_where_sudo_runs() {
    use vtium_config_core::effect::{Parts, words::takes_effect};
    // the last line: with sudo, the command Save runs under sudo, and
    // without, the last line on when a change to the system's vtium.conf
    // applies
    let last_of = |sudo: bool| {
        if sudo {
            return format!(" {}", vtium_config_tui::save::words::RUNS_SUDO);
        }
        let lines = takes_effect(Parts {
            conf: true,
            system: true,
            ..Parts::default()
        });
        format!(" {}", lines.last().expect("a line"))
    };
    let sudo = last_of(true);
    let last = |shared: &Shared| {
        Review::of(shared)
            .lines()
            .last()
            .map(|(line, _)| line.clone())
    };
    let mut shared = Machine::Map.shared();
    assert_eq!(shared.installs.euid, fixture::USER, "the fixture's user");
    assert_eq!(last(&shared), Some(sudo.clone()));
    // root writes the files itself
    shared.installs.euid = 0;
    let lines = last(&shared).expect("a last line");
    assert_ne!(lines, sudo);
    assert_eq!(lines, last_of(false));
}
