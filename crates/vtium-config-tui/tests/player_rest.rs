//! The rest the player waits for before each step: every question the TUI
//! has put to the font helper has its answer. The TUI asks the font
//! helper about the fonts found once the terminal is known, and the
//! answer changes what the screen shows. Here the stand-in font helper
//! holds that answer until the loop waits for it, so a step that played
//! before the answer would read the screen without it: once on a port
//! that the answer wakes, and once on headless play's port, which nothing
//! wakes, so the loop waits on the answer itself while the font helper
//! answers from a thread of its own.
//!
//! References:
//! - ADR-1208 D3: the player waits until the TUI rests before each step.
//! - ADR-1516 D6: the runner reads a step's facts once the player has
//!   written its step file, at the rest after the step, so the step's
//!   effects have their answers.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use vtium_config_core::discover::{Scan, Update};

use ratatui_core::layout::Rect;
use ratatui_core::terminal::Frame;
use vtium_config_core::fixture;
use vtium_config_core::flowmodel::Present;
use vtium_config_core::ui::{Action, Command, Shared};
use vtium_config_macro::parse;
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{App, Size};
use vtium_config_tui::live::machine::{Back, Helped, Machine as Desk, Ready};
use vtium_config_tui::player::headless::Headless;
use vtium_config_tui::player::{Options, Outcome, Pace, Player};
use vtium_config_tui::port::{self, Port, Wake};
use vtium_config_widgets::roles::Role;
use vtium_config_widgets::tab::Tab;

use common::Machine;

/// The most times the loop may wait before the run ends, so a rest that
/// never comes fails the test instead of hanging it.
const WAITS: usize = 50;

/// How long the font helper's thread waits for the loop to wait on its
/// answer, so a loop that never waits fails the test instead of hanging
/// it.
const LIMIT: Duration = Duration::from_secs(10);

/// A Fonts tab that writes the family of the first font found, so a step
/// sees what the font helper said of it.
struct First;

impl Tab<Shared, Action, Command> for First {
    fn name(&self) -> &'static str {
        "Fonts"
    }
    fn letter(&self) -> char {
        'n'
    }
    fn node(&self) -> &'static str {
        "fonts"
    }
    fn draw(&self, shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
        let family = shared
            .found
            .fonts
            .files()
            .first()
            .and_then(|f| f.family())
            .unwrap_or("not described");
        frame.buffer_mut().set_stringn(
            area.x,
            area.y,
            format!("first font: {family}"),
            usize::from(area.width),
            Role::Row.style(false).cell(),
        );
    }
    fn update(&mut self, _shared: &Shared, _action: Action) -> Vec<Command> {
        Vec::new()
    }
}

/// Checks that the screen the run ended on names `family` as the first
/// font's.
fn first_font(player: &Player, family: &str) {
    let screen = player.last_screen().join("\n");
    assert!(
        screen.contains(&format!("first font: {family}")),
        "{screen}"
    );
}

/// The question about the fonts found, held: the way back its answer
/// goes, and the files asked about.
type Held = Rc<RefCell<Option<(Back, Scan)>>>;

/// A machine whose font helper holds its answer about the fonts found
/// until the terminal releases it.
struct Holding {
    held: Held,
}

impl Desk for Holding {
    fn devices(&mut self) -> Option<Present> {
        None
    }
    fn ready_font(&mut self, _source: &std::path::Path) -> Result<Ready, String> {
        Err("no".to_owned())
    }
    fn describe(&mut self, paths: Scan, back: &Back) {
        *self.held.borrow_mut() = Some((back.clone(), paths));
    }
}

/// A terminal that answers no query, ends each wait that was armed, and
/// releases the held answer at the first wait that finds it held. It can
/// be woken, as a real terminal can.
struct Releasing {
    held: Held,
    armed: bool,
    waits: usize,
    /// Whether the held answer was released.
    released: bool,
}

impl Port for Releasing {
    fn size(&mut self) -> Size {
        Size::grid(100, 30)
    }
    fn write(&mut self, _bytes: &[u8]) -> std::io::Result<()> {
        Ok(())
    }
    fn arm(&mut self, _after: Duration) {
        self.armed = true;
    }
    fn wait(&mut self) -> std::io::Result<Vec<Wake>> {
        self.waits += 1;
        if self.waits > WAITS {
            return Ok(vec![Wake::Signal(1)]);
        }
        if std::mem::take(&mut self.armed) {
            return Ok(vec![Wake::Timeout]);
        }
        let Some((back, paths)) = self.held.borrow_mut().take() else {
            return Ok(vec![Wake::Signal(1)]);
        };
        let described = Machine::Map.shared().found.fonts;
        let answers = paths
            .paths
            .iter()
            .filter_map(|p| Some((p.clone(), described.file(p)?.described.clone()?)))
            .collect();
        back.send(Helped::Described(Update::Rows(paths.attempt, answers)));
        drop(back);
        self.released = true;
        Ok(vec![Wake::Helped])
    }
    fn step_aside(
        &mut self,
        aside: &mut dyn FnMut() -> std::io::Result<()>,
    ) -> std::io::Result<()> {
        aside()
    }
    fn waker(&mut self) -> Option<vtium_config_tui::live::helper::Waker> {
        Some(Arc::new(|| {}))
    }
}

/// The first step plays once the font helper's answer about the fonts
/// found has come: the loop waits for the held answer before the step,
/// and the run ends at the rest after it, on a screen that names the
/// family the answer gives. A step that played before the answer would
/// end the run on "first font: not described".
#[test]
fn a_step_waits_for_the_font_helper_s_answer() {
    let mut shared = Machine::Map.shared();
    shared.found.fonts = fixture::found::padnoir_fonts();
    let family = Machine::Map.shared().found.fonts.files()[0]
        .family()
        .expect("a family")
        .to_owned();
    let tabs: Vec<BoxTab> = vec![Box::new(First)];
    let app = App::new(tabs, shared, Size::grid(100, 30), true);
    let held = Held::default();
    let mut machine = Holding {
        held: Rc::clone(&held),
    };
    let mut port = Releasing {
        held,
        armed: false,
        waits: 0,
        released: false,
    };
    let m = parse("Expect At fonts\n").expect("the macro parses");
    let mut player =
        Player::new(&m, Options::new("t.vtmacro", Pace::Off)).expect("the macro is played");
    port::drive_with(&mut port, &mut machine, app, Some(&mut player)).expect("the loop runs");
    assert_eq!(player.outcome(), &Outcome::Passed, "{:?}", player.outcome());
    first_font(&player, &family);
    assert!(port.released, "the font helper was asked about the fonts");
}

/// A machine whose font helper answers about the fonts found from a
/// thread of its own, once the loop waits for that answer, as a long
/// Describe answers after the loop has nothing left to do but wait.
#[derive(Default)]
struct Threaded {
    /// The thread, which ends with whether the loop waited for its
    /// answer.
    thread: Option<std::thread::JoinHandle<bool>>,
}

impl Desk for Threaded {
    fn devices(&mut self) -> Option<Present> {
        None
    }
    fn ready_font(&mut self, _source: &std::path::Path) -> Result<Ready, String> {
        Err("no".to_owned())
    }
    fn describe(&mut self, paths: Scan, back: &Back) {
        let described = Machine::Map.shared().found.fonts;
        let answers: Vec<_> = paths
            .paths
            .iter()
            .filter_map(|p| Some((p.clone(), described.file(p)?.described.clone()?)))
            .collect();
        let back = back.clone();
        self.thread = Some(std::thread::spawn(move || {
            let waited = back.waited_on_within(LIMIT);
            back.send(Helped::Described(Update::Rows(paths.attempt, answers)));
            waited
        }));
    }
}

/// On headless play's port, which nothing wakes, the loop waits on the
/// way back itself until the font helper's thread answers, and the run
/// then ends on a screen that names the family the answer gives. A loop that went on
/// turning while the question was open never waits, and the thread says
/// so; a loop that went on to the port's wait would end the run before
/// the step.
#[test]
fn a_loop_that_nothing_wakes_waits_for_an_answer_from_another_thread() {
    let mut shared = Machine::Map.shared();
    shared.found.fonts = fixture::found::padnoir_fonts();
    let family = Machine::Map.shared().found.fonts.files()[0]
        .family()
        .expect("a family")
        .to_owned();
    let tabs: Vec<BoxTab> = vec![Box::new(First)];
    let app = App::new(tabs, shared, Size::grid(100, 30), true);
    let mut machine = Threaded::default();
    let mut port = Headless::at(Size::grid(100, 30));
    let m = parse("Expect At fonts\n").expect("the macro parses");
    let mut player =
        Player::new(&m, Options::new("t.vtmacro", Pace::Off)).expect("the macro is played");
    port::drive_with(&mut port, &mut machine, app, Some(&mut player)).expect("the loop runs");
    let thread = machine
        .thread
        .take()
        .expect("the font helper was asked about the fonts");
    let waited = thread.join().expect("the font helper's thread ends");
    assert!(waited, "the loop did not wait for the answer");
    assert_eq!(player.outcome(), &Outcome::Passed, "{:?}", player.outcome());
    first_font(&player, &family);
}
