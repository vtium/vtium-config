//! `[f] Fix` where a problem shows, and a fix in the loop: a tab that
//! answers the fix of the problem its screen shows gets `[f] Fix` on the
//! action bar, and `f` readies that fix from the list it closes back to;
//! the loop plays a fix ahead of the macro the command line plays, a key
//! from the terminal stops the fix, and the macro then plays on; a fix
//! whose step fails says why in one line, with the report behind F1; and
//! a fix that waits for the font helper says so on the message row until
//! it starts.
//!
//! The tests run on two tabs of this file's own: Fonts, and Looks, whose
//! card answers the fix it is given while it is open.
//!
//! References:
//! - ADR-1403 D11, "Problems and their fixes": `[f] Fix` where a problem
//!   shows, a fix that cannot run says why in one line.
//! - ADR-1208 D11: a fix plays as a macro in the open session, ahead of
//!   the command line's macro, and a key from the terminal stops it.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use ratatui_core::layout::Rect;
use ratatui_core::terminal::Frame;
use vtium_config_core::fixes::{Fix, Kind, words};
use vtium_config_core::flowmodel::Present;
use vtium_config_core::ui::{Action, Command, Effect, Shared};
use vtium_config_macro::parse;
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{App, Event, Size};
use vtium_config_tui::live::machine::{Back, Helped, Machine as Desk, Nowhere, Ready};
use vtium_config_tui::player::fix::Playing;
use vtium_config_tui::player::{Options, Outcome, Pace, Player};
use vtium_config_tui::port::{self, Next, Port, Source, Wake};
use vtium_config_widgets::keys::{Code, Key};
use vtium_config_widgets::tab::Tab;

use common::Machine;

/// The Fonts tab, which lists nothing.
struct Fonts;

impl Tab<Shared, Action, Command> for Fonts {
    fn name(&self) -> &'static str {
        "Fonts"
    }
    fn letter(&self) -> char {
        'n'
    }
    fn node(&self) -> &'static str {
        "fonts"
    }
    fn draw(&self, _shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
        frame.buffer_mut().set_string(
            area.x,
            area.y,
            "the fonts",
            ratatui_core::style::Style::new(),
        );
    }
    fn update(&mut self, _shared: &Shared, _action: Action) -> Vec<Command> {
        Vec::new()
    }
}

/// The Looks tab: a list, and a card that Enter opens and Esc closes,
/// which shows a problem whose fix is `fix`, where it has one. Where it
/// `asks`, Esc on the card asks the font helper a question, as a tab's
/// list can ask what its fonts are.
struct Looks {
    card: bool,
    fix: Option<Fix>,
    asks: bool,
}

impl Tab<Shared, Action, Command> for Looks {
    fn name(&self) -> &'static str {
        "Looks"
    }
    fn letter(&self) -> char {
        'l'
    }
    fn node(&self) -> &'static str {
        if self.card { "looks.look" } else { "looks" }
    }
    fn draw(&self, _shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
        let text = if self.card { "the card" } else { "the looks" };
        frame
            .buffer_mut()
            .set_string(area.x, area.y, text, ratatui_core::style::Style::new());
    }
    fn update(&mut self, _shared: &Shared, action: Action) -> Vec<Command> {
        match action.row {
            "enter.view.looks" => self.card = true,
            "esc.layer.look" => {
                self.card = false;
                if self.asks {
                    return vec![Command::Effect(Effect::Describe(Vec::new()))];
                }
            }
            _ => {}
        }
        Vec::new()
    }
    fn fix(&self, _shared: &Shared) -> Option<Fix> {
        self.fix.clone().filter(|_| self.card)
    }
}

/// The TUI on the screen map's machine, at 100×30, on the Looks tab,
/// whose card's problem has the fix `fix`, where the card shows one; with
/// the Fonts tab where `fonts`.
fn app(fix: Option<Fix>, fonts: bool) -> App {
    app_asking(fix, fonts, false)
}

/// [`app`], whose Looks tab asks the font helper a question as its card
/// closes, where it `asks`.
fn app_asking(fix: Option<Fix>, fonts: bool, asks: bool) -> App {
    let mut tabs: Vec<BoxTab> = Vec::new();
    if fonts {
        tabs.push(Box::new(Fonts));
    }
    tabs.push(Box::new(Looks {
        card: false,
        fix,
        asks,
    }));
    let mut app = App::new(tabs, Machine::Map.shared(), Size::grid(100, 30), false);
    app.go_to_tab(usize::from(fonts));
    app
}

fn press(app: &mut App, key: Key) {
    app.event(Event::Key(key));
}

/// Whether the action bar offers `[f] Fix`.
fn offers_fix(app: &App) -> bool {
    vtium_config_tui::view::layout(app)
        .bar
        .buttons
        .iter()
        .any(|b| b.action == Some("f.layer.look"))
}

#[test]
fn f_where_a_screen_shows_a_problem_readies_its_fix_from_the_list_and_the_bar_offers_it_only_there()
{
    let fix = Fix::new(Kind::FontFailsTrust);
    let mut app = app(Some(fix.clone()), true);
    assert!(!offers_fix(&app), "the list shows no problem");
    press(&mut app, Key::char('f'));
    assert_eq!(app.take_fix(), None, "f on the list does nothing");
    press(&mut app, Key::plain(Code::Enter));
    assert_eq!(app.node(), "looks.look");
    assert!(offers_fix(&app), "the card shows a problem");
    assert_eq!(app.fix_here(), Some(fix.clone()));
    press(&mut app, Key::char('f'));
    // the card closes, as Esc closes it, so the macro starts from the
    // list, as every macro of the fixes table does
    assert_eq!(app.node(), "looks");
    assert_eq!(app.take_fix(), Some(fix));
    assert_eq!(app.take_fix(), None, "taking the fix leaves none");
}

#[test]
fn a_card_that_shows_no_problem_offers_no_fix_and_f_does_nothing_there() {
    let mut app = app(None, true);
    press(&mut app, Key::plain(Code::Enter));
    assert_eq!(app.node(), "looks.look");
    assert!(!offers_fix(&app));
    press(&mut app, Key::char('f'));
    assert_eq!(app.node(), "looks.look", "the card stays open");
    assert_eq!(app.take_fix(), None);
}

#[test]
fn a_fix_whose_macro_cannot_be_made_says_why_in_one_line_and_closes_nothing() {
    // the look's font set missing needs the look's name, which this fix
    // does not carry
    let mut app = app(Some(Fix::new(Kind::LookFontSetMissing)), true);
    press(&mut app, Key::plain(Code::Enter));
    press(&mut app, Key::char('f'));
    assert_eq!(app.node(), "looks.look", "the card stays open");
    assert_eq!(app.take_fix(), None);
    let said = app.shared().message.clone().expect("a line");
    assert_eq!(said.line, words::NO_ITEM);
}

/// Checks that the screen the source's run ended on shows `text`.
fn ended_saying(player: &Player, text: &str) {
    let screen = player.last_screen().join("\n");
    assert!(screen.contains(text), "{screen}");
}

/// A macro of the command line, played without pauses.
fn source(text: &str) -> Player {
    let m = parse(text).expect("it parses");
    Player::new(&m, Options::new("source.vtmacro", Pace::Off)).expect("a player")
}

#[test]
fn the_loop_plays_a_fix_ahead_of_the_source_and_then_hands_the_source_its_turn() {
    let mut app = app(Some(Fix::new(Kind::FontFailsTrust)), true);
    // the source opens the card and asks for its fix; it then expects
    // where the fix went, and the run ends on the line the fix said
    // there, so the fix must have played to its end before the source's
    // next step
    let mut player = source("Alt+L\nEnter\nf\nExpect At fonts\n");
    player.start(&mut app).expect("it starts");
    let mut port = Paced::new(None);
    port::drive_with(&mut port, &mut Nowhere, app, Some(&mut player)).expect("the loop");
    assert_eq!(player.outcome(), &Outcome::Passed);
    ended_saying(&player, "No automatic fix: the font's owner");
}

/// A port that ends each wait the update starts, such as the one for
/// this terminal's answers at start; hands over `wakes` at the first
/// wait after that; answers each pause a source asks for; and then hangs
/// up.
struct Paced {
    armed: bool,
    wakes: Option<Vec<Wake>>,
    step: bool,
}

impl Paced {
    fn new(wakes: Option<Vec<Wake>>) -> Paced {
        Paced {
            armed: false,
            wakes,
            step: false,
        }
    }
}

impl Port for Paced {
    fn size(&mut self) -> Size {
        Size::grid(100, 30)
    }
    fn write(&mut self, _bytes: &[u8]) -> std::io::Result<()> {
        Ok(())
    }
    fn arm(&mut self, _after: std::time::Duration) {
        self.armed = true;
    }
    fn wait(&mut self) -> std::io::Result<Vec<Wake>> {
        if std::mem::take(&mut self.armed) {
            return Ok(vec![Wake::Timeout]);
        }
        if let Some(w) = self.wakes.take() {
            return Ok(w);
        }
        if std::mem::take(&mut self.step) {
            return Ok(vec![Wake::Step]);
        }
        Ok(vec![Wake::Signal(1)])
    }
    fn step_aside(
        &mut self,
        aside: &mut dyn FnMut() -> std::io::Result<()>,
    ) -> std::io::Result<()> {
        aside()
    }
    fn arm_step(&mut self, _after: std::time::Duration) -> bool {
        self.step = true;
        true
    }
}

#[test]
fn a_key_from_the_terminal_stops_the_fix_and_the_source_plays_on() {
    let mut app = app(Some(Fix::new(Kind::FontFailsTrust)), true);
    // the fix plays at the visible pace, and during the pause after its
    // first key, Alt+N, q comes from the terminal: q stops the fix before
    // its Expect, the TUI does not quit on it, and the source then plays
    // its own steps and ends on the line that says the fix stopped
    let mut player = source("Alt+L\nEnter\nf\nExpect At fonts\n");
    player.start(&mut app).expect("it starts");
    let mut port = Paced::new(Some(vec![Wake::Bytes(b"q".to_vec())]));
    port::drive_with(&mut port, &mut Nowhere, app, Some(&mut player)).expect("the loop");
    assert_eq!(player.outcome(), &Outcome::Passed);
    ended_saying(&player, "A key from the terminal stopped the macro");
}

#[test]
fn a_fix_whose_step_fails_in_the_session_says_why_in_one_line_with_the_report_behind_f1() {
    // no Fonts tab: the fix's Alt+N goes nowhere, and its Expect At fonts
    // fails on the Looks tab
    let mut app = app(Some(Fix::new(Kind::FontFailsTrust)), false);
    let mut playing =
        Playing::new(Fix::new(Kind::FontFailsTrust), Pace::Off).expect("the fix's macro");
    // the steps of the macro, and the line said at its end, bound the run
    for _ in 0..16 {
        match playing.rested(&app) {
            Next::Event(event) => {
                app.event(event);
            }
            Next::Idle => break,
            other => panic!("a fix plays its steps and says its end: {other:?}"),
        }
    }
    assert!(playing.over(), "the fix ended");
    assert!(
        matches!(playing.outcome(), Outcome::Failed { .. }),
        "{:?}",
        playing.outcome()
    );
    let said = app.shared().message.clone().expect("a line");
    let player = vtium_config_tui::player::words::place;
    let at = player("looks");
    assert_eq!(
        said.line,
        words::failed(&vtium_config_tui::player::words::is_on(&at))
    );
    let more = said.more.expect("the report behind F1");
    let first = vtium_config_tui::player::words::expected_at(
        "font-fails-trust.vtmacro",
        4,
        &player("fonts"),
        &at,
    );
    assert!(more.starts_with(&format!("{first}\n")), "{more}");
    assert_eq!(
        playing.rested(&app),
        Next::Idle,
        "a fix that ended says nothing more"
    );
}

/// The way back of the question the font helper holds its answer to.
type Held = Rc<RefCell<Option<Back>>>;

/// A machine whose font helper holds its answer to a question until the
/// terminal releases it.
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
    fn describe(&mut self, _paths: Vec<std::path::PathBuf>, back: &Back) {
        *self.held.borrow_mut() = Some(back.clone());
    }
}

/// The most times the loop may wait before the run ends, so a fix that
/// never starts fails the test instead of hanging it.
const WAITS: usize = 1000;

/// A terminal that shows what the loop writes, as a console would, and
/// releases the held answer at the first wait that finds it held. It ends
/// each wait the update or the source armed, can be woken, and records
/// what the screen showed about the fix's wait.
struct Watching {
    held: Held,
    screen: vtium_term::Terminal,
    armed: bool,
    step: bool,
    waits: usize,
    released: bool,
    /// Whether the screen said the fix waits, when the answer was
    /// released.
    said_while_held: Option<bool>,
    /// Whether the screen showed the Looks list after the answer came
    /// without saying the fix waits, before the fix's first key moved to
    /// the Fonts tab.
    gone_before_fix: bool,
}

impl Watching {
    fn new(held: Held) -> Watching {
        Watching {
            held,
            screen: vtium_term::Terminal::new(100, 30, 0),
            armed: false,
            step: false,
            waits: 0,
            released: false,
            said_while_held: None,
            gone_before_fix: false,
        }
    }

    /// The screen's words, one space between each.
    fn words(&self) -> String {
        let screen = self.screen.screen();
        let mut out = Vec::new();
        for row in 0..screen.rows() {
            let Some(line) = screen.line(row) else {
                continue;
            };
            let text: String = line
                .cells()
                .iter()
                .map(|&c| match line.glyph(c) {
                    vtium_term::Glyph::Char(ch) => ch,
                    _ => ' ',
                })
                .collect();
            out.extend(text.split_whitespace().map(str::to_owned));
        }
        out.join(" ")
    }

    fn says_fix_waits(&self) -> bool {
        self.words()
            .contains(vtium_config_tui::app::words::FIX_WAITS)
    }
}

impl Port for Watching {
    fn size(&mut self) -> Size {
        Size::grid(100, 30)
    }
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.screen.input(bytes);
        if self.released && self.words().contains("the looks") && !self.says_fix_waits() {
            self.gone_before_fix = true;
        }
        Ok(())
    }
    fn arm(&mut self, _after: std::time::Duration) {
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
        if let Some(back) = self.held.borrow_mut().take() {
            self.said_while_held = Some(self.says_fix_waits());
            back.send(Helped::Nothing);
            drop(back);
            self.released = true;
            return Ok(vec![Wake::Helped]);
        }
        if std::mem::take(&mut self.step) {
            return Ok(vec![Wake::Step]);
        }
        Ok(vec![Wake::Signal(1)])
    }
    fn step_aside(
        &mut self,
        aside: &mut dyn FnMut() -> std::io::Result<()>,
    ) -> std::io::Result<()> {
        aside()
    }
    fn arm_step(&mut self, _after: std::time::Duration) -> bool {
        self.step = true;
        true
    }
    fn waker(&mut self) -> Option<vtium_config_tui::live::helper::Waker> {
        Some(Arc::new(|| {}))
    }
}

#[test]
fn a_fix_that_waits_for_the_font_helper_says_so_until_it_starts() {
    // f closes the card, whose Esc asks the font helper a question, and
    // the fix waits for its answer, which the terminal holds back
    let mut app = app_asking(Some(Fix::new(Kind::FontFailsTrust)), true, true);
    let mut player = source("Alt+L\nEnter\nf\nExpect At fonts\n");
    player.start(&mut app).expect("it starts");
    let held = Held::default();
    let mut machine = Holding {
        held: Rc::clone(&held),
    };
    let mut port = Watching::new(held);
    port::drive_with(&mut port, &mut machine, app, Some(&mut player)).expect("the loop");
    assert!(port.released, "the font helper was asked a question");
    assert_eq!(
        port.said_while_held,
        Some(true),
        "the message row said the fix waits while the answer was held"
    );
    assert!(
        port.gone_before_fix,
        "the line went once the answer came, before the fix's first key"
    );
    assert_eq!(player.outcome(), &Outcome::Passed, "{:?}", player.outcome());
    ended_saying(&player, "No automatic fix: the font's owner");
}
