//! The live console's tests: the App driven over the screen map's machine
//! and the large machine, with two stand-in tabs of this file's own, the
//! Looks tab's using a look on `u`, and a stand-in terminal that answers as a
//! vtium console, a vtium console with `allow-font-ops` off, or another
//! terminal. A key, a reply or the end of a wait goes in, and the test
//! reads the console's state, the document, the screen and the effects
//! that come out.
//!
//! The screens are kept as snapshots under `tests/snapshots/`, each with
//! a grid of the attributes every cell keeps without color.
//! `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-tui --test live`
//! writes them again.
//!
//! References:
//! - ADR-1206 D2: replies in order to whoever asked, DA1 at the end of
//!   every batch, and Esc while replies are due.
//! - ADR-1201 D4: the questions at start, Use and its question, and the
//!   font given back on leaving.
//! - ADR-1201 D4, its note of 2026-11-29: Use, Enter that keeps the look and opens Save, and Esc or the countdown's end that writes nothing.
//! - ADR-1403 D11, "The menus": the Actions menu's items and their
//!   reasons.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use common::{Machine, SIZES, click, draw, keys, press, text};
use ratatui_core::layout::Rect;
use ratatui_core::terminal::Frame;
use vtium_config_core::apply::Placement;
use vtium_config_core::flowmodel::Present;
use vtium_config_core::ui::{Action, Change, Command, Effect, Live, Op, Shared};
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{App, Event, MIN_SIZE as MIN, Size};
use vtium_config_tui::live::machine::{self, Ready};
use vtium_config_tui::live::{WAIT, using, words as live_words};
use vtium_config_widgets::keys::{Decoder, Event as Input, Key, Reply};
use vtium_config_widgets::tab::Tab;

const MAP: (u16, u16) = (100, 30);

/// The font a vtium console in these tests draws at start.
const START: &str = "unifont";

/// The font file of the person's own that the stand-in Fonts tab
/// highlights where a test says so.
const OWN: &str = "/home/user/.local/share/fonts/Mine-Regular.ttf";

/// The stand-in Fonts tab, which highlights a font file of the person's
/// own where `own` is set.
struct Fonts {
    own: Rc<RefCell<bool>>,
}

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
        let line = if *self.own.borrow() {
            "▸ Mine Regular       Mine-Regular.ttf   your folder"
        } else {
            "▸ Terminus           ter-u16n.psf.gz"
        };
        frame.buffer_mut().set_stringn(
            area.x,
            area.y,
            line,
            usize::from(area.width),
            ratatui_core::style::Style::default(),
        );
    }
    fn update(&mut self, _shared: &Shared, _action: Action) -> Vec<Command> {
        Vec::new()
    }
    fn own_font(&self, _shared: &Shared) -> Option<PathBuf> {
        self.own.borrow().then(|| PathBuf::from(OWN))
    }
}

/// The stand-in Looks tab: `u` uses the document's first look, big in
/// the screen map's document, whose font set is proof, and `n` writes the
/// look evening before it.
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
    fn draw(&self, _shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
        frame.buffer_mut().set_stringn(
            area.x,
            area.y,
            "▸ big        font set proof · 11 pt",
            usize::from(area.width),
            ratatui_core::style::Style::default(),
        );
    }
    fn update(&mut self, shared: &Shared, action: Action) -> Vec<Command> {
        let text = shared.document().text();
        let flow = vtium_config_core::flowmodel::build(text, &shared.present, None);
        match (action.row, flow.looks.first()) {
            ("u.view.looks", Some(look)) => vec![Command::Change(Change::Use(look.name.clone()))],
            ("n.view.looks", _) => {
                let text = text.replacen(
                    "[look ",
                    "[look evening]\nfont-name = proof\nfont-size = 14\n[look ",
                    1,
                );
                vec![Command::Change(Change::Document(
                    vtium_config_core::document::Change::new(
                        "a look",
                        vtium_config_core::document::Edit::Text(text),
                    ),
                ))]
            }
            _ => Vec::new(),
        }
    }
}

/// The App on `machine` at `size` with the two stand-in tabs, and the
/// switch that makes the Fonts tab highlight a font of the person's own.
fn app_in(machine: Machine, (cols, rows): (u16, u16), color: bool) -> (App, Rc<RefCell<bool>>) {
    let own = Rc::new(RefCell::new(false));
    let tabs: Vec<BoxTab> = vec![
        Box::new(Fonts {
            own: Rc::clone(&own),
        }),
        Box::new(Looks),
    ];
    let app = App::new(
        tabs,
        common::console_shared(machine),
        Size::grid(cols, rows),
        color,
    );
    (app, own)
}

fn app(machine: Machine, size: (u16, u16)) -> App {
    app_in(machine, size, true).0
}

/// What the terminal answers to the questions at start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Terminal {
    /// A vtium console that draws [`START`].
    Vtium,
    /// A vtium console with `allow-font-ops` off, which leaves OSC 50's
    /// query unanswered.
    OpsOff,
    /// Another terminal, which answers DA1 alone.
    Other,
}

/// Starts `app` and answers its questions at start as `terminal` does.
fn started(app: &mut App, terminal: Terminal) {
    let size = app.size();
    let out = app.event(Event::Resize(size));
    assert!(
        matches!(out.as_slice(), [Effect::Write(_), Effect::Wait(w)] if *w == WAIT),
        "{out:?}"
    );
    if terminal != Terminal::Other {
        reply(app, Reply::Version("vtium(0.1.0-alpha.12)".into()));
    }
    if terminal == Terminal::Vtium {
        reply(app, Reply::Font(START.into()));
    }
    reply(app, Reply::Attributes);
}

fn reply(app: &mut App, reply: Reply) -> Vec<Effect> {
    app.event(Event::Reply(reply))
}

fn live(machine: Machine, size: (u16, u16)) -> App {
    let mut app = app(machine, size);
    started(&mut app, Terminal::Vtium);
    app
}

fn message(app: &App) -> Option<String> {
    app.shared().message.as_ref().map(|m| m.line.clone())
}

/// The bytes of a switch to `font` and its query, DA1 last.
fn switch(font: &str) -> Vec<u8> {
    format!("\x1b]50;{font}\x1b\\\x1b]50;?\x1b\\\x1b[c").into_bytes()
}

/// Use's switch to `font` at `size`, empty for the size the console draws,
/// in the console's trial form of OSC 50, then the font's query and the
/// trial's, with the line a macro's live run logs before the bytes go.
fn use_switch(size: &str, font: &str) -> Effect {
    Effect::Trial {
        command: live_words::use_command(font),
        bytes: format!(
            "\x1b]50;trial:{size}:{font}\x1b\\\x1b]50;?\x1b\\\x1b]50;trial:?\x1b\\\x1b[c"
        )
        .into_bytes(),
    }
}

/// The console's answers to the switch that starts Use of `font`: it
/// draws `font`, its trial of `font` runs at the size Use asked for, or at
/// 16 pt where it asked for none, and DA1. Returns what the
/// answers bring out.
fn took(app: &mut App, font: &str) -> Vec<Effect> {
    let size = app
        .live()
        .confirming
        .as_ref()
        .and_then(|c| c.points)
        .map_or_else(|| "16".to_owned(), |p| p.to_string());
    let mut out = reply(app, Reply::Font(font.into()));
    out.extend(reply(app, Reply::Font(format!("trial:{size}:{font}"))));
    out.extend(reply(app, Reply::Attributes));
    out
}

/// How a stand-in vtium console answers Use's switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// It takes the trial, at the size Use asks for.
    Takes,
    /// It takes the trial's font but keeps its size, as for a size the
    /// font draws nothing at.
    KeepsSize,
    /// It keeps its font, as for a font that fails the trust rule.
    Keeps,
    /// It runs a vtium from before the trial's forms: it ignores
    /// `trial:SIZE:NAME`, `keep:`, `back:` and `trial:?`, since none of
    /// them names a font a switch takes, and answers the rest.
    Older,
}

/// A stand-in vtium console with font operations on: it reads what the
/// TUI writes, OSC 50 as vtium-term reads it, and answers each query in
/// order, as the console does.
struct Stand {
    kind: Kind,
    /// The font it draws.
    font: String,
    /// The size in points it draws at.
    size: String,
    /// The trial that runs, as `trial:?` reports it.
    trial: Option<String>,
}

impl Stand {
    fn new(kind: Kind, font: &str) -> Stand {
        Stand {
            kind,
            font: font.to_owned(),
            size: "16".to_owned(),
            trial: None,
        }
    }

    /// The replies to `bytes`, in order.
    fn read(&mut self, bytes: &[u8]) -> Vec<Reply> {
        let text = String::from_utf8_lossy(bytes).into_owned();
        let mut replies = Vec::new();
        let mut rest = text.as_str();
        while let Some(at) = rest.find('\x1b') {
            rest = &rest[at..];
            if let Some(after) = rest.strip_prefix("\x1b[c") {
                replies.push(Reply::Attributes);
                rest = after;
            } else if let Some(osc) = rest.strip_prefix("\x1b]50;") {
                let (pt, after) = osc.split_once("\x1b\\").expect("an OSC 50 ended by ST");
                rest = after;
                self.osc_50(pt, &mut replies);
            } else {
                rest = &rest[1..];
            }
        }
        replies
    }

    fn osc_50(&mut self, pt: &str, replies: &mut Vec<Reply>) {
        let older = self.kind == Kind::Older;
        if pt == "?" {
            replies.push(Reply::Font(self.font.clone()));
        } else if pt == "trial:?" {
            if !older {
                let ran = self.trial.clone().unwrap_or_default();
                replies.push(Reply::Font(format!("trial:{ran}")));
            }
        } else if let Some(rest) = pt.strip_prefix("trial:") {
            let (size, name) = rest.split_once(':').expect("trial:SIZE:NAME");
            match self.kind {
                Kind::Takes | Kind::KeepsSize => {
                    self.font = name.to_owned();
                    if self.kind == Kind::Takes && !size.is_empty() {
                        self.size = size.to_owned();
                    }
                    self.trial = Some(format!("{}:{name}", self.size));
                }
                Kind::Keeps | Kind::Older => {}
            }
        } else if let Some(name) = pt.strip_prefix("back:") {
            if !older {
                self.trial = None;
                self.font = name.to_owned();
            }
        } else if pt.starts_with("keep:") {
            if !older {
                self.trial = None;
            }
        } else {
            self.trial = None;
            self.font = pt.to_owned();
        }
    }
}

/// Hands the bytes of each effect in `out` to `console`, and its replies
/// to `app`, until no effect writes more; returns the effects the replies
/// brought out that write nothing.
fn answered(app: &mut App, console: &mut Stand, out: Vec<Effect>) -> Vec<Effect> {
    let mut rest = Vec::new();
    let mut queue = out;
    let mut first = true;
    while !queue.is_empty() {
        let mut next = Vec::new();
        for effect in queue {
            match effect {
                Effect::Write(bytes) | Effect::Trial { bytes, .. } => {
                    for answer in console.read(&bytes) {
                        next.extend(reply(app, answer));
                    }
                }
                other if !first => rest.push(other),
                _ => {}
            }
        }
        first = false;
        queue = next;
    }
    rest
}

/// `u` on the Looks tab, which uses the first look: big, in proof at
/// 11 pt, on the screen map's machine.
fn used(app: &mut App) -> Vec<Effect> {
    keys(app, &["Alt-L"]);
    common::use_look(app)
}

/// A vtium console that answered the questions at start with `font`.
fn live_on(font: &str) -> App {
    let mut app = app(Machine::Map, MAP);
    app.event(Event::Resize(app.size()));
    reply(&mut app, Reply::Version("vtium(0.1.0-alpha.12)".into()));
    reply(&mut app, Reply::Font(font.into()));
    reply(&mut app, Reply::Attributes);
    assert_eq!(app.shared().console.live, Live::On);
    app
}

/// The switch that ends Use's countdown and puts back `font` at the size
/// the console drew before it.
fn back(font: &str) -> Vec<u8> {
    switch(&format!("back:{font}"))
}

/// The bytes that end Use's countdown and keep `font`.
fn kept(font: &str) -> Vec<u8> {
    format!("\x1b]50;keep:{font}\x1b\\").into_bytes()
}

// The questions at start and the replies.

#[test]
fn the_answers_at_start_say_what_the_terminal_is() {
    for (terminal, want) in [
        (Terminal::Vtium, Live::On),
        (Terminal::OpsOff, Live::OpsOff),
        (Terminal::Other, Live::NotVtium),
    ] {
        let mut app = app(Machine::Map, MAP);
        assert_eq!(app.shared().console.live, Live::Asking);
        started(&mut app, terminal);
        assert_eq!(app.shared().console.live, want, "{terminal:?}");
        assert!(!app.awaiting(), "{terminal:?}: DA1 settled the batch");
    }
    // a terminal that answers nothing is settled at the end of the wait
    let mut app = app(Machine::Map, MAP);
    app.event(Event::Resize(app.size()));
    assert!(app.awaiting());
    // the end of the wait writes nothing more to the terminal, and asks
    // the font helper about the fonts found now that the terminal is known
    let out = app.event(Event::Timeout);
    assert!(
        out.iter()
            .all(|e| matches!(e, Effect::Sources(_) | Effect::Describe(_))),
        "{out:?}"
    );
    assert_eq!(app.shared().console.live, Live::NotVtium);
    assert!(!app.awaiting());
}

#[test]
fn replies_reach_their_askers_in_order() {
    // Use's switch and the switch back on leaving are both outstanding:
    // each reply goes to the asker at the front
    let mut app = live(Machine::Map, MAP);
    assert_eq!(
        used(&mut app),
        [use_switch("11", "proof"), Effect::Wait(using::TICK)]
    );
    assert_eq!(
        press(&mut app, Key::ctrl('c')),
        [Effect::Write(back(START)), Effect::Wait(WAIT)],
        "Ctrl+C ends the countdown and gives the start font back"
    );
    assert!(reply(&mut app, Reply::Font("proof".into())).is_empty());
    assert_eq!(app.shared().console.in_flight, None, "the switch heard it");
    assert!(reply(&mut app, Reply::Font("trial:11:proof".into())).is_empty());
    assert!(
        !app.shared().console.refused.contains("proof"),
        "the console took proof"
    );
    assert!(reply(&mut app, Reply::Attributes).is_empty());
    assert_eq!(app.shared().console.shown_font.as_deref(), Some("proof"));
    assert!(reply(&mut app, Reply::Font(START.into())).is_empty());
    assert_eq!(app.shared().console.shown_font.as_deref(), Some(START));
    assert_eq!(reply(&mut app, Reply::Attributes), [Effect::Exit(130)]);
}

#[test]
fn a_reply_lost_before_da1_is_heard_as_unanswered() {
    // the start's font reply is lost: a vtium console with allow-font-ops
    // off
    let mut app = app(Machine::Map, MAP);
    started(&mut app, Terminal::OpsOff);
    assert_eq!(app.shared().console.live, Live::OpsOff);
    // Use's font and trial replies are lost: DA1's reply settles the
    // switch, and the console said nothing of the trial
    let mut app = live(Machine::Map, MAP);
    used(&mut app);
    assert!(app.awaiting());
    reply(&mut app, Reply::Attributes);
    assert!(!app.awaiting());
    assert_eq!(app.shared().console.in_flight, None);
    assert!(!app.shared().console.refused.contains("proof"));
    assert!(app.live().using.is_none(), "Use ended");
    assert_eq!(app.shared().message, Some(live_words::no_answer()));
}

#[test]
fn a_reply_that_answers_nothing_due_is_dropped() {
    let mut app = live(Machine::Map, MAP);
    assert!(reply(&mut app, Reply::Font("tiny5".into())).is_empty());
    assert_eq!(app.shared().console.shown_font.as_deref(), Some(START));
    assert!(!app.awaiting());
}

/// Decodes `bytes` and hands each input to `app` as the loop does, asking
/// before each whether a reply is due; returns the effects the inputs
/// brought out.
fn feed(app: &mut App, decoder: &mut Decoder, bytes: &[u8]) -> Vec<Effect> {
    decoder.push(bytes);
    let mut out = Vec::new();
    while let Some(input) = decoder.next(app.awaiting()) {
        let event = match input {
            Input::Key(key) => Event::Key(key),
            Input::Mouse(mouse) => Event::Mouse(mouse),
            Input::Reply(reply) => Event::Reply(reply),
        };
        out.extend(app.event(event));
    }
    out
}

#[test]
fn esc_pressed_while_replies_arrive_stays_the_esc_key() {
    let mut app = app(Machine::Map, MAP);
    let mut decoder = Decoder::new();
    app.event(Event::Resize(app.size()));
    // a lone ESC at the end of a read waits while the answers are due
    feed(&mut app, &mut decoder, b"\x1bP>|vtium(0.1.0)");
    feed(&mut app, &mut decoder, b"\x1b\\");
    assert_eq!(
        app.shared().console.live,
        Live::Asking,
        "the version came, the batch is open"
    );
    // the person presses Esc as the font reply arrives: ESC ESC begins
    // with the Esc key, and the reply after it reaches its asker whole
    keys(&mut app, &["Enter"]);
    assert!(app.nav().levels(0).is_empty(), "the stand-in opens nothing");
    feed(&mut app, &mut decoder, b"\x1b");
    assert!(app.awaiting());
    feed(&mut app, &mut decoder, b"\x1b]50;unifont\x1b\\\x1b[?62;22c");
    assert_eq!(app.shared().console.live, Live::On);
    assert_eq!(app.shared().console.start_font.as_deref(), Some(START));
    assert!(!app.awaiting());
    // with nothing due, a lone ESC is the Esc key at once, which closes
    // an open menu
    keys(&mut app, &["Alt-F"]);
    assert_eq!(app.node(), "any.menu.file");
    feed(&mut app, &mut decoder, b"\x1b");
    assert_eq!(app.node(), "fonts", "Esc closed the menu at once");
}

// Use.

// Use applies the look at once and asks whether to keep it; the
// countdown's end puts the console back, and nothing is written: the
// document, and so the draft, are as they were.
//
// References:
// - ADR-1201 D4, its note of 2026-11-29: the countdown running out puts the console back and writes nothing.
#[test]
fn u_uses_the_look_and_the_countdown_s_end_puts_it_back_and_writes_nothing() {
    let mut app = live(Machine::Map, MAP);
    let text_before = app.shared().document().text().to_owned();
    let count = app.shared().document().count();
    assert_eq!(
        used(&mut app),
        [use_switch("11", "proof"), Effect::Wait(using::TICK)]
    );
    assert_eq!(app.node(), "any.use");
    assert!(text(&app).contains(&live_words::asking("big (proof)")));
    assert_eq!(took(&mut app, "proof"), [Effect::Wait(using::TICK)]);
    assert!(text(&app).contains(&live_words::keep_question(using::TICKS)));
    for left in (1..using::TICKS).rev() {
        assert_eq!(app.event(Event::Timeout), [Effect::Wait(using::TICK)]);
        let screen = text(&app);
        assert!(
            screen.contains(&live_words::keep_question(left)),
            "{screen}"
        );
    }
    assert_eq!(app.event(Event::Timeout), [Effect::Write(back(START))]);
    assert!(app.live().using.is_none());
    assert_eq!(app.node(), "looks");
    assert_eq!(app.shared().message, Some(live_words::put_back(START)));
    assert_eq!(app.shared().document().text(), text_before);
    assert_eq!(
        app.shared().document().count(),
        count,
        "nothing was written"
    );
    assert!(app.nav().sheets().is_empty(), "no Save opened");
}

// Esc, or any other key or a click, puts the console back while the
// question counts down, does nothing else, and writes nothing.
//
// References:
// - ADR-1201 D4, its note of 2026-11-29: Esc puts the console back and writes nothing.
#[test]
fn esc_any_other_key_or_a_click_puts_the_console_back_and_writes_nothing() {
    for put_back in ["Esc", "q", "Tab", "Space", "Alt-F", "click"] {
        let mut app = live(Machine::Map, MAP);
        let text_before = app.shared().document().text().to_owned();
        used(&mut app);
        took(&mut app, "proof");
        let out = if put_back == "click" {
            click(&mut app, 5, 1)
        } else {
            keys(&mut app, &[put_back])
        };
        assert_eq!(out, [Effect::Write(back(START))], "{put_back}");
        assert_eq!(app.node(), "looks", "{put_back} did nothing else");
        assert_eq!(app.leaving(), None, "{put_back}");
        assert_eq!(app.nav().tab(), 1, "{put_back}");
        assert_eq!(app.shared().document().text(), text_before, "{put_back}");
        assert!(app.nav().sheets().is_empty(), "{put_back}: no Save opened");
    }
}

// A look that leaves the console below the minimum size still counts
// down: the question takes the screen and says the grid the look gives
// beside the countdown. Enter there keeps the look, and any other key, `q`
// too, puts the console back, as on any screen of the countdown.
//
// References:
// - ADR-1201 D3: below the minimum size the screen shows only what it needs.
// - ADR-1201 D4, its note of 2026-11-29: the countdown, Enter keeps the look, any other key puts the console back.
#[test]
fn a_look_below_the_minimum_asks_with_the_grid_it_gives() {
    let small_question = |left: u8| live_words::keep_small_question(left, 64, 20, MIN.0, MIN.1);
    // the screen's rows joined by spaces, as the question reads across
    // them
    let read = |app: &App| {
        text(app)
            .lines()
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join(" ")
    };
    for (key, keeps) in [("Enter", true), ("q", false), ("Esc", false)] {
        let mut app = live(Machine::Map, MAP);
        with_evening(&mut app);
        used(&mut app);
        took(&mut app, "proof");
        let out = app.event(Event::Resize(Size::grid(64, 20)));
        assert!(out.is_empty(), "{key}: the countdown goes on: {out:?}");
        assert!(app.live().using.is_some(), "{key}");
        assert_eq!(app.node(), "any.use", "{key}");
        let screen = read(&app);
        assert!(screen.contains(&small_question(using::TICKS)), "{screen}");
        assert_eq!(app.event(Event::Timeout), [Effect::Wait(using::TICK)]);
        let screen = read(&app);
        assert!(
            screen.contains(&small_question(using::TICKS - 1)),
            "{screen}"
        );
        let out = keys(&mut app, &[key]);
        assert!(app.live().using.is_none(), "{key}");
        if keeps {
            assert_eq!(
                out.first(),
                Some(&Effect::Write(kept("proof"))),
                "{key}: {out:?}"
            );
            assert_eq!(look_of(&app, HEAD).as_deref(), Some("evening"));
            assert_eq!(app.node(), "any.too-small");
        } else {
            assert_eq!(out, [Effect::Write(back(START))], "{key}");
            assert_eq!(look_of(&app, HEAD).as_deref(), Some("big"));
        }
    }
    // at the minimum size the question is the usual one
    let mut app = live(Machine::Map, MAP);
    used(&mut app);
    took(&mut app, "proof");
    app.event(Event::Resize(Size::grid(80, 25)));
    assert!(text(&app).contains(&live_words::keep_question(using::TICKS)));
}

// Below the minimum size, `[u]` puts back the console's font where
// vtium-config changed it, as a look that Enter kept while Save's review
// is open, and the screen offers `[u]` only then.
//
// References:
// - ADR-1201 D3: below the minimum size, `u` puts back the start font and the start grid.
#[test]
fn u_below_the_minimum_puts_back_a_kept_look_and_says_so_only_then() {
    let mut app = live(Machine::Map, MAP);
    with_evening(&mut app);
    used(&mut app);
    took(&mut app, "proof");
    keys(&mut app, &["Enter"]);
    app.event(Event::Resize(Size::grid(79, 24)));
    assert_eq!(app.node(), "any.too-small");
    let offered = |app: &App| text(app).contains(vtium_config_tui::words::PUT_FONT_BACK);
    assert!(offered(&app), "{}", text(&app));
    assert_eq!(common::use_look(&mut app), [Effect::Write(switch(START))]);
    assert!(!app.live().kept, "no kept look is left to give back");
    reply(&mut app, Reply::Font(START.into()));
    assert!(!offered(&app), "{}", text(&app));
    assert!(common::use_look(&mut app).is_empty(), "nothing to put back");
}

#[test]
fn a_put_back_asked_while_the_switch_is_in_flight_goes_when_it_is_answered() {
    let mut app = live(Machine::Map, MAP);
    used(&mut app);
    assert!(
        keys(&mut app, &["Esc"]).is_empty(),
        "the switch is in flight"
    );
    assert!(reply(&mut app, Reply::Font("proof".into())).is_empty());
    assert_eq!(
        reply(&mut app, Reply::Font("trial:11:proof".into())),
        [Effect::Write(back(START))]
    );
}

/// The console's terminal on the screen map's machine, as the session
/// that runs vtium-config there names it.
const HEAD: &str = "desk";

/// The look `head` runs in `app`'s document.
fn look_of(app: &App, head: &str) -> Option<String> {
    vtium_config_core::ops::heads_run(app.shared().document().text())
        .into_iter()
        .find(|h| h.name == head)
        .map(|h| h.look)
}

/// A second look, `evening`, in proof at 14 pt, which no terminal uses, so
/// that keeping it changes the document: `n` on the stand-in Looks tab
/// writes it before the look big, so `u` uses it.
fn with_evening(app: &mut App) {
    keys(app, &["Alt-L", "n"]);
    assert_eq!(
        app.shared()
            .document()
            .text()
            .matches("[look evening]")
            .count(),
        1
    );
}

// Enter within the countdown keeps the look: the console's terminal gets
// it as one change, and Save's review opens at once, so one Save makes it
// saved and in use.
//
// References:
// - ADR-1201 D4, its note of 2026-11-29: Enter makes the look the configuration's look and goes straight into Save.
#[test]
fn enter_keeps_the_look_makes_it_the_configuration_s_and_opens_save() {
    use vtium_config_tui::save::Came;
    let mut app = live(Machine::Map, MAP);
    with_evening(&mut app);
    assert_eq!(look_of(&app, HEAD).as_deref(), Some("big"));
    let count = app.shared().document().count();
    assert_eq!(
        used(&mut app),
        [use_switch("14", "proof"), Effect::Wait(using::TICK)]
    );
    took(&mut app, "proof");
    assert_eq!(
        keys(&mut app, &["Enter"]),
        [Effect::Write(kept("proof")), Effect::Desk(Op::Prepare)]
    );
    assert!(app.live().using.is_none());
    assert_eq!(look_of(&app, HEAD).as_deref(), Some("evening"));
    assert_eq!(app.shared().document().count(), count + 1, "one change");
    let installed = app.shared().document().installed().clone();
    app.event(Event::Save(Came::Read(Ok(installed))));
    assert_eq!(app.node(), "any.save", "Save's review is open");
    let screen = text(&app);
    assert!(screen.contains("look = evening"), "{screen}");
}

// Save writes the whole draft: a save that goes through leaves the look
// in use, and leaving afterwards puts nothing back. A save the person
// leaves, or one that fails, puts the console back, and the look's change
// stays in the draft.
#[test]
fn a_kept_look_that_is_not_saved_goes_back_and_stays_in_the_draft() {
    use vtium_config_tui::save::{Came, Saved};
    let keep = |app: &mut App| {
        with_evening(app);
        used(app);
        took(app, "proof");
        keys(app, &["Enter"]);
        let installed = app.shared().document().installed().clone();
        app.event(Event::Save(Came::Read(Ok(installed))));
        assert_eq!(app.node(), "any.save");
    };
    // Esc on Save's review
    let mut app = live(Machine::Map, MAP);
    keep(&mut app);
    assert_eq!(keys(&mut app, &["Esc"]), [Effect::Write(switch(START))]);
    assert_eq!(
        app.shared().message,
        Some(live_words::not_kept("evening", START))
    );
    assert_eq!(
        look_of(&app, HEAD).as_deref(),
        Some("evening"),
        "in the draft"
    );
    // the plain switch gave back the font and the size from before Use, so
    // leaving sends nothing more and only waits for the answer due
    assert_eq!(press(&mut app, Key::ctrl('c')), [Effect::Wait(WAIT)]);
    // a save that fails
    let mut app = live(Machine::Map, MAP);
    keep(&mut app);
    press(&mut app, Key::ctrl('s'));
    app.event(Event::Save(Came::Saved(Err("sudo said no".to_owned()))));
    assert_eq!(keys(&mut app, &["Enter"]), [Effect::Write(switch(START))]);
    assert_eq!(
        app.shared().message,
        Some(live_words::not_kept("evening", START))
    );
    // a save that goes through: the look stays, and leaving puts nothing
    // back
    let mut app = live(Machine::Map, MAP);
    keep(&mut app);
    press(&mut app, Key::ctrl('s'));
    let document = app.shared().document();
    let installed =
        vtium_config_tui::player::scratch::would_install(document.installed(), document.content());
    app.event(Event::Save(Came::Saved(Ok(Saved::done(
        installed,
        String::new(),
    )))));
    assert!(keys(&mut app, &["Enter"]).is_empty(), "the look stays");
    assert_eq!(press(&mut app, Key::char('q')), [Effect::Exit(0)]);
}

// Once Save's reload applied a kept look, vtium-config resets the
// console's colors with OSC 104, 110 and 111, so the console draws the
// scheme the configuration now names, and a later reload reaches it too. A save after
// which no vtium reloaded leaves the colors as they are.
//
// References:
// - ADR-1406 D9: Use's colors give way to the saved scheme after Save's reload.
// - ADR-1406 D4: a color a program set stays through a reload until the program resets it.
#[test]
fn a_kept_look_s_reload_resets_the_console_s_colors() {
    use vtium_config_core::vts::{Outcome, Reload};
    use vtium_config_tui::save::{Came, Saved, Step};
    use vtium_settings::control::Answer;
    let kept_and_saved = |outcome: Option<Outcome>| {
        let mut app = live(Machine::Map, MAP);
        with_evening(&mut app);
        used(&mut app);
        took(&mut app, "proof");
        keys(&mut app, &["Enter"]);
        let installed = app.shared().document().installed().clone();
        app.event(Event::Save(Came::Read(Ok(installed))));
        press(&mut app, Key::ctrl('s'));
        let document = app.shared().document();
        let installed = vtium_config_tui::player::scratch::would_install(
            document.installed(),
            document.content(),
        );
        // a save with nothing more to say closes at once, and one that
        // says more closes on Enter
        let mut effects = app.event(Event::Save(Came::Saved(Ok(Saved {
            installed,
            said: String::new(),
            step: Step::Done(outcome),
        }))));
        if app.node() == "any.save.done" {
            effects.extend(keys(&mut app, &["Enter"]));
        }
        effects
    };
    let answered = |answer: Answer| Outcome {
        reloaded: [(1, Reload::Answered(answer))].into_iter().collect(),
        ..Outcome::default()
    };
    assert_eq!(
        kept_and_saved(Some(answered(Answer::Ok(Vec::new())))),
        [Effect::Write(
            b"\x1b]104\x1b\\\x1b]110\x1b\\\x1b]111\x1b\\".to_vec()
        )],
        "the reload applied the look"
    );
    for outcome in [
        None,
        Some(answered(Answer::NotAllowed)),
        Some(Outcome {
            reloaded: [(1, Reload::Unanswered)].into_iter().collect(),
            ..Outcome::default()
        }),
    ] {
        assert!(
            kept_and_saved(outcome.clone()).is_empty(),
            "no reload applied: {outcome:?}"
        );
    }
}

// A kept look in the font set the console drew at start, at another size,
// whose Save does not go through, still goes back: the plain switch to that
// font set is what makes the console give back the size from before Use.
//
// References:
// - ADR-1201 D4, its note of 2026-11-29: a Save that does not go through puts the console back.
#[test]
fn a_kept_look_in_the_start_font_set_that_is_not_saved_gives_its_size_back() {
    use vtium_config_tui::save::Came;
    let mut app = live_on("proof");
    with_evening(&mut app);
    assert_eq!(
        used(&mut app),
        [use_switch("14", "proof"), Effect::Wait(using::TICK)]
    );
    took(&mut app, "proof");
    assert_eq!(
        keys(&mut app, &["Enter"]),
        [Effect::Write(kept("proof")), Effect::Desk(Op::Prepare)]
    );
    let installed = app.shared().document().installed().clone();
    app.event(Event::Save(Came::Read(Ok(installed))));
    assert_eq!(app.node(), "any.save");
    assert_eq!(keys(&mut app, &["Esc"]), [Effect::Write(switch("proof"))]);
    assert_eq!(
        app.shared().message,
        Some(live_words::not_kept("evening", "proof"))
    );
    // the switch gave the size back, so leaving only waits for its answer
    assert_eq!(press(&mut app, Key::ctrl('c')), [Effect::Wait(WAIT)]);
}

/// Saves `app`'s document through Save's review, and the step answers
/// that the save went through.
fn save(app: &mut App) {
    use vtium_config_tui::save::{Came, Saved};
    assert_eq!(press(app, Key::ctrl('s')), [Effect::Desk(Op::Prepare)]);
    let installed = app.shared().document().installed().clone();
    app.event(Event::Save(Came::Read(Ok(installed.clone()))));
    assert_eq!(app.node(), "any.save");
    press(app, Key::ctrl('s'));
    app.event(Event::Save(Came::Saved(Ok(Saved::done(
        installed,
        String::new(),
    )))));
    keys(app, &["Enter"]);
}

#[test]
fn a_look_used_after_a_save_goes_back_to_the_saved_font_on_leaving() {
    // a look used after a save, still counting down as the TUI leaves,
    // goes back to the font the console drew, at the size from before it
    let mut app = live(Machine::Map, MAP);
    save(&mut app);
    assert_eq!(
        used(&mut app),
        [use_switch("11", "proof"), Effect::Wait(using::TICK)]
    );
    took(&mut app, "proof");
    assert_eq!(
        press(&mut app, Key::ctrl('c')),
        [Effect::Write(back(START)), Effect::Wait(WAIT)]
    );
}

#[test]
fn leaving_waits_at_most_a_second_for_a_console_that_does_not_answer() {
    let mut app = live(Machine::Map, MAP);
    used(&mut app);
    took(&mut app, "proof");
    press(&mut app, Key::ctrl('c'));
    assert_eq!(app.event(Event::Timeout), [Effect::Exit(130)]);
    // a signal while it waits leaves at once; the look whose question
    // still counts down goes back with its size
    let mut app = live(Machine::Map, MAP);
    used(&mut app);
    assert_eq!(
        app.event(Event::Signal(15)),
        [Effect::Write(back(START)), Effect::Wait(WAIT)]
    );
    assert_eq!(app.event(Event::Signal(1)), [Effect::Exit(143)]);
}

#[test]
fn leaving_with_the_start_font_shown_sends_nothing() {
    let mut app = live(Machine::Map, MAP);
    assert_eq!(press(&mut app, Key::ctrl('c')), [Effect::Exit(130)]);
    // a look put back and answered leaves nothing to give back
    let mut app = live(Machine::Map, MAP);
    used(&mut app);
    took(&mut app, "proof");
    keys(&mut app, &["Esc"]);
    reply(&mut app, Reply::Font(START.into()));
    reply(&mut app, Reply::Attributes);
    assert_eq!(press(&mut app, Key::ctrl('c')), [Effect::Exit(130)]);
}

// Where the console cannot take a look, Use says why and offers nothing
// else: another terminal, allow-font-ops off. A font the console refused
// before is asked for again, and the console's answer decides.
//
// References:
// - ADR-1201 D4, its note of 2026-11-29: Use says why where the console cannot take the look.
#[test]
fn u_says_why_where_the_console_cannot_take_the_look_and_sends_nothing() {
    for (terminal, live) in [
        (Terminal::Other, Live::NotVtium),
        (Terminal::OpsOff, Live::OpsOff),
    ] {
        let line = live_words::off(live).map(|m| m.line);
        let mut app = app(Machine::Map, MAP);
        started(&mut app, terminal);
        assert!(used(&mut app).is_empty(), "{terminal:?}");
        assert_eq!(message(&app), line);
        assert!(app.live().using.is_none());
        assert!(
            app.shared()
                .message
                .as_ref()
                .is_some_and(|m| m.more.is_some())
        );
    }
    let mut app = live(Machine::Map, MAP);
    used(&mut app);
    reply(&mut app, Reply::Font(START.into()));
    reply(&mut app, Reply::Font("trial:".into()));
    reply(&mut app, Reply::Attributes);
    assert_eq!(
        app.shared().message,
        Some(live_words::kept_its_font(START, "proof"))
    );
    assert_eq!(
        common::use_look(&mut app),
        [use_switch("11", "proof"), Effect::Wait(using::TICK)]
    );
}

// What the console's answer shows.

// The countdown starts only once the console's answer shows the look's
// font runs, at the look's size; until then the message row says
// vtium-config asks the console, and Enter has nothing to keep.
//
// References:
// - ADR-1201 D4, its note of 2026-11-28: the console's trial forms, which Use sends.
#[test]
fn a_console_that_takes_the_look_starts_the_countdown_once_it_answers() {
    let mut app = live(Machine::Map, MAP);
    let out = used(&mut app);
    assert_eq!(out, [use_switch("11", "proof"), Effect::Wait(using::TICK)]);
    let screen = text(&app);
    assert!(
        screen.contains(&live_words::asking("big (proof)")),
        "{screen}"
    );
    assert!(
        !screen.contains("Keep this look?"),
        "no countdown yet:\n{screen}"
    );
    assert!(keys(&mut app, &["Enter"]).is_empty(), "nothing to keep yet");
    assert!(app.live().using.is_some());
    let mut console = Stand::new(Kind::Takes, START);
    assert_eq!(
        answered(&mut app, &mut console, out),
        [Effect::Wait(using::TICK)],
        "the countdown's first second"
    );
    let screen = text(&app);
    assert!(
        screen.contains(&live_words::keep_question(using::TICKS)),
        "{screen}"
    );
    assert_eq!(message(&app), None);
    assert_eq!(app.shared().console.shown_font.as_deref(), Some("proof"));
    assert_eq!(app.event(Event::Timeout), [Effect::Wait(using::TICK)]);
    assert!(text(&app).contains(&live_words::keep_question(using::TICKS - 1)));
}

// A console that keeps its font says so, naming the font it kept, and no
// countdown runs.
#[test]
fn a_console_that_keeps_its_font_says_which_and_counts_nothing_down() {
    let mut app = live(Machine::Map, MAP);
    let out = used(&mut app);
    let mut console = Stand::new(Kind::Keeps, START);
    assert_eq!(answered(&mut app, &mut console, out), []);
    assert!(app.live().using.is_none());
    assert_eq!(app.node(), "looks");
    assert_eq!(
        app.shared().message,
        Some(live_words::kept_its_font(START, "proof"))
    );
    assert!(app.shared().console.refused.contains("proof"));
    assert_eq!(app.shared().console.shown_font.as_deref(), Some(START));
    assert_eq!(app.event(Event::Timeout), [], "no countdown");
}

// A console that draws the font but keeps its size has not shown the look:
// Use ends, the font goes back, and the message says the size.
#[test]
fn a_console_that_keeps_its_size_puts_the_font_back_and_says_so() {
    let mut app = live(Machine::Map, MAP);
    let out = used(&mut app);
    let mut console = Stand::new(Kind::KeepsSize, START);
    assert_eq!(answered(&mut app, &mut console, out), []);
    assert!(app.live().using.is_none());
    assert_eq!(
        app.shared().message,
        Some(live_words::size_kept("proof", 11))
    );
    assert_eq!(console.font, START, "back: put the font back");
    assert_eq!(console.trial, None, "and ended the trial");
    assert!(!app.awaiting());
}

// A console that gives no answer within the first second has not shown
// the look: Use stops, and the switch's answers are still awaited. Once
// they come, `back:` follows them, so a trial the console started late
// ends too.
//
// References:
// - ADR-1201 D4, its note of 2026-11-29: the countdown's end puts the console back.
#[test]
fn a_console_that_answers_use_late_is_put_back_once_it_answers() {
    let mut app = live(Machine::Map, MAP);
    let out = used(&mut app);
    assert_eq!(app.event(Event::Timeout), []);
    assert!(app.live().using.is_none());
    assert_eq!(app.node(), "looks");
    assert_eq!(app.shared().message, Some(live_words::no_answer()));
    assert!(app.awaiting(), "the switch's answers are still due");
    let mut console = Stand::new(Kind::Takes, START);
    assert_eq!(answered(&mut app, &mut console, out), []);
    assert_eq!(console.trial, None, "back: ended the trial");
    assert_eq!(console.font, START);
    assert!(!app.awaiting());
    assert_eq!(app.shared().console.shown_font.as_deref(), Some(START));
}

// Quitting after a Use of the console's own font set that the console did
// not answer in time still ends the trial it may run: leaving sends
// `back:`, which gives back the size from before.
#[test]
fn leaving_after_a_use_with_no_answer_in_time_puts_the_console_back() {
    let mut app = live_on("proof");
    used(&mut app);
    assert_eq!(app.event(Event::Timeout), []);
    assert_eq!(
        press(&mut app, Key::ctrl('c')),
        [Effect::Write(back("proof")), Effect::Wait(WAIT)]
    );
}

// `u` again after a Use the console did not answer in time: the new
// switch waits for the first one's answers, which settle the first switch
// alone, and a read that ends inside a reply still decodes as the reply,
// never as keys that would end the second Use.
#[test]
fn a_console_that_gives_no_answer_in_time_stops_use() {
    let mut app = live(Machine::Map, MAP);
    let mut decoder = Decoder::new();
    used(&mut app);
    assert_eq!(app.event(Event::Timeout), []);
    assert_eq!(app.shared().message, Some(live_words::no_answer()));
    assert_eq!(
        common::use_look(&mut app),
        [Effect::Wait(using::TICK)],
        "the second switch waits for the first one's answers"
    );
    assert!(feed(&mut app, &mut decoder, b"\x1b]50;proof\x1b\\\x1b]50;tri").is_empty());
    assert_eq!(
        feed(&mut app, &mut decoder, b"al:11:proof\x1b\\\x1b[?62;22c"),
        [use_switch("11", "proof")]
    );
    let using = |app: &App| app.live().using.as_ref().map(|u| u.answered);
    assert_eq!(
        using(&app),
        Some(false),
        "the first switch's answers do not answer the second"
    );
    assert!(feed(&mut app, &mut decoder, b"\x1b]5").is_empty());
    assert_eq!(
        feed(
            &mut app,
            &mut decoder,
            b"0;proof\x1b\\\x1b]50;trial:11:proof\x1b\\\x1b[?62;22c"
        ),
        [Effect::Wait(using::TICK)]
    );
    assert_eq!(using(&app), Some(true), "the second Use counts down");
    assert!(!app.awaiting());
}

// A console that runs a vtium from before the trial's forms, as after an
// update that did not restart it, leaves the trial's query unanswered.
// vtium-config says so, whether or not the font is the one it draws, and
// does not count down.
#[test]
fn an_older_console_is_told_apart_and_counts_nothing_down() {
    let mut app = live_on("proof");
    let out = used(&mut app);
    assert_eq!(out, [use_switch("11", "proof"), Effect::Wait(using::TICK)]);
    let mut console = Stand::new(Kind::Older, "proof");
    assert_eq!(answered(&mut app, &mut console, out), []);
    assert!(app.live().using.is_none());
    assert_eq!(app.node(), "looks");
    assert_eq!(app.shared().message, Some(live_words::older_console()));
    assert!(!text(&app).contains("Keep this look?"));
    assert_eq!(app.event(Event::Timeout), [], "no countdown");
    // another font: the older console ignores the trial and keeps its font,
    // which it has not refused
    let mut app = live(Machine::Map, MAP);
    let out = used(&mut app);
    let mut console = Stand::new(Kind::Older, START);
    assert_eq!(answered(&mut app, &mut console, out), []);
    assert_eq!(app.shared().message, Some(live_words::older_console()));
    assert!(!app.shared().console.refused.contains("proof"));
    assert_eq!(app.shared().console.want.as_deref(), Some(START));
    assert_eq!(console.font, START, "no plain switch went after");
}

// The Actions menu.

#[test]
fn the_actions_menu_greys_install_with_its_reason_and_offers_no_try_live() {
    for terminal in [Terminal::Other, Terminal::OpsOff, Terminal::Vtium] {
        let mut app = app(Machine::Map, MAP);
        started(&mut app, terminal);
        keys(&mut app, &["Alt-A"]);
        let screen = text(&app);
        assert!(!screen.contains("Try live"), "{terminal:?}:\n{screen}");
        assert!(screen.contains("Install as a system font… · on a font of your own"));
    }
}

#[test]
fn actions_read_devices_again_says_what_came_and_what_went() {
    let mut app = live(Machine::Map, MAP);
    let old = app.shared().present.clone();
    assert_eq!(keys(&mut app, &["Alt-A", "r"]), [Effect::Desk(Op::Devices)]);
    assert!(app.event(Event::Devices(Some(old.clone()))).is_empty());
    assert_eq!(
        message(&app).as_deref(),
        Some(live_words::devices(&[], &[]).line.as_str())
    );
    let mut fewer = old.clone();
    let gone = fewer.devices.pop().expect("a device that goes");
    app.event(Event::Devices(Some(fewer)));
    let name = gone
        .connector
        .clone()
        .or(gone.name.clone())
        .unwrap_or_else(|| vtium_config_tui::app::words::A_DEVICE.to_owned());
    assert_eq!(
        message(&app),
        Some(live_words::devices(&[], std::slice::from_ref(&name)).line)
    );
    app.event(Event::Devices(Some(old)));
    assert_eq!(
        message(&app),
        Some(live_words::devices(std::slice::from_ref(&name), &[]).line)
    );
    app.event(Event::Devices(None));
    assert_eq!(
        message(&app).as_deref(),
        Some("Read devices again: vtium-config cannot read the devices here.")
    );
}

/// A machine that stands in for this one: it lists `devices`, readies any
/// font, and counts the reads it ran.
#[derive(Default)]
struct StandIn {
    devices: Present,
    reads: usize,
}

impl machine::Machine for StandIn {
    fn devices(&mut self) -> Option<Present> {
        self.reads += 1;
        Some(self.devices.clone())
    }
    fn ready_font(&mut self, source: &Path) -> Result<Ready, String> {
        Ok(Ready {
            source: source.to_path_buf(),
            target: PathBuf::from("/usr/local/share/fonts/Mine-Regular.ttf"),
            placement: Placement::New,
        })
    }
}

/// Actions › Install as a system font… on the highlighted font of your
/// own, readied by the stand-in machine: the question is open.
fn asked(app: &mut App) {
    keys(app, &["Alt-A", "i"]);
    let mut stand_in = StandIn::default();
    let ready =
        machine::Machine::ready_font(&mut stand_in, Path::new(OWN)).map(|r| machine::Readied {
            name: "Mine-Regular.ttf".to_owned(),
            fonts: vec![r],
        });
    app.event(Event::FontReady(ready));
}

/// The installed copy of the font of your own, where the stand-in
/// machine readies it.
const TARGET: &str = "/usr/local/share/fonts/Mine-Regular.ttf";

#[test]
fn actions_install_as_a_system_font_asks_then_installs_and_activates_as_one_change() {
    let (mut app, own) = app_in(Machine::Map, MAP, true);
    started(&mut app, Terminal::Vtium);
    // greyed on a system font: its letter does nothing
    assert!(keys(&mut app, &["Alt-A", "i"]).is_empty());
    assert_eq!(app.node(), "any.menu.actions");
    keys(&mut app, &["Esc"]);
    *own.borrow_mut() = true;
    assert_eq!(
        keys(&mut app, &["Alt-A", "i"]),
        [Effect::Desk(Op::SystemFont {
            name: "Mine-Regular.ttf".to_owned(),
            paths: vec![PathBuf::from(OWN)],
        })]
    );
    keys(&mut app, &["Esc"]);
    let before = app.shared().document().count();
    asked(&mut app);
    let question = app.nav().question().map(|q| q.text.clone());
    assert_eq!(
        question.as_deref(),
        Some(live_words::system_font_question("Mine-Regular.ttf", 1).as_str())
    );
    assert_eq!(app.node(), "any.question.system-font");
    let screen = text(&app);
    for line in [
        "Copy Mine-Regular.ttf to /usr/local/share/fonts/Mine-Regular.ttf.",
        "Nothing is copied yet.",
    ] {
        assert!(screen.contains(line), "{line:?}:\n{screen}");
    }
    // the yes is one change of the document, and runs nothing
    assert!(press(&mut app, Key::char('y')).is_empty());
    let active = &app.shared().document().content().active;
    assert_eq!(active.install_of(Path::new(OWN)), Some(Path::new(TARGET)));
    assert_eq!(
        active.get(Path::new(TARGET)),
        Some(vtium_config_core::batch::Change::Activate)
    );
    assert_eq!(app.shared().document().count(), before + 1, "one step");
    assert_eq!(
        message(&app),
        Some(live_words::install_activated("Mine-Regular.ttf").line)
    );
    // Undo takes the install and the activation back together
    keys(&mut app, &["Ctrl-Z"]);
    let active = &app.shared().document().content().active;
    assert_eq!(active.install_of(Path::new(OWN)), None);
    assert_eq!(active.get(Path::new(TARGET)), None);
    assert_eq!(app.shared().document().count(), before);
}

#[test]
fn a_family_of_your_own_installs_and_activates_every_file_as_one_change() {
    let (mut app, own) = app_in(Machine::Map, MAP, true);
    started(&mut app, Terminal::Vtium);
    *own.borrow_mut() = true;
    let bold = "/home/user/.local/share/fonts/Mine-Bold.ttf";
    let ready = |source: &str, target: &str| Ready {
        source: PathBuf::from(source),
        target: PathBuf::from(target),
        placement: Placement::New,
    };
    let bold_target = "/usr/local/share/fonts/Mine-Bold.ttf";
    app.event(Event::FontReady(Ok(machine::Readied {
        name: "Mine".to_owned(),
        fonts: vec![ready(OWN, TARGET), ready(bold, bold_target)],
    })));
    assert_eq!(
        app.nav().question().map(|q| q.text.clone()),
        Some(live_words::system_font_question("Mine", 2))
    );
    let steps = app.shared().documents.history().steps().len();
    assert!(press(&mut app, Key::char('y')).is_empty());
    assert_eq!(
        app.shared().documents.history().steps().len(),
        steps + 1,
        "one change"
    );
    let active = &app.shared().document().content().active;
    for (source, target) in [(OWN, TARGET), (bold, bold_target)] {
        assert_eq!(
            active.install_of(Path::new(source)),
            Some(Path::new(target))
        );
        assert_eq!(
            active.get(Path::new(target)),
            Some(vtium_config_core::batch::Change::Activate)
        );
    }
}

#[test]
fn the_install_s_n_installs_the_font_and_leaves_it_not_active() {
    let (mut app, own) = app_in(Machine::Map, MAP, true);
    started(&mut app, Terminal::Vtium);
    *own.borrow_mut() = true;
    asked(&mut app);
    assert!(press(&mut app, Key::char('n')).is_empty());
    assert!(app.nav().question().is_none());
    let active = &app.shared().document().content().active;
    assert_eq!(active.install_of(Path::new(OWN)), Some(Path::new(TARGET)));
    assert_eq!(active.get(Path::new(TARGET)), None, "nothing is activated");
    assert_eq!(
        message(&app),
        Some(live_words::install_only("Mine-Regular.ttf").line)
    );
    // Esc goes back without acting
    asked(&mut app);
    keys(&mut app, &["Ctrl-Z"]);
    let count = app.shared().document().count();
    asked(&mut app);
    assert!(keys(&mut app, &["Esc"]).is_empty());
    assert!(app.nav().question().is_none());
    assert_eq!(app.shared().document().count(), count);
}

// The screens.

/// A message line as the screen shows it in full at 80 columns: the
/// sentences before the `[F1]` that opens the rest.
fn said(line: String) -> String {
    line.split(" [F1]").next().unwrap_or_default().to_owned()
}

/// Draws the screen that `setup` reaches, on both machines at both sizes,
/// checks that each row is the screen's width, that no mark is carried by
/// color alone, and that `musts` show at both sizes, and compares the four
/// screens with the snapshot `name`.
fn screens(name: &str, setup: &dyn Fn(&mut App, &Rc<RefCell<bool>>), musts: &[&str]) {
    let mut out = String::new();
    for machine in Machine::BOTH {
        for size in SIZES {
            let (mut app, own) = app_in(machine, size, true);
            setup(&mut app, &own);
            let color = draw(&app);
            let (mut mono, own) = app_in(machine, size, false);
            setup(&mut mono, &own);
            let mono = draw(&mono);
            let what = format!("{name} on {} at {}×{}", machine.name(), size.0, size.1);
            common::rows_fit(&color, &what);
            common::marks_survive_without_color(&color, &mono, &what);
            let screen = common::rows(&color).join("\n");
            for must in musts {
                assert!(
                    screen.contains(must),
                    "{what}: {must:?} is missing:\n{screen}"
                );
            }
            out.push_str(&format!("== {what}\n"));
            out.push_str(&common::snapshot_text(&color));
        }
    }
    common::snapshot(name, &out);
}

#[test]
fn the_actions_menu_on_a_vtium_console() {
    screens(
        "live-actions-menu",
        &|app, _| {
            started(app, Terminal::Vtium);
            keys(app, &["Alt-A"]);
        },
        &[
            vtium_config_tui::menus::words::READ_DEVICES_AGAIN,
            live_words::NOT_OWN,
        ],
    );
}

#[test]
fn the_question_of_use_counts_down_on_the_message_row() {
    screens(
        "live-use",
        &|app, _| {
            started(app, Terminal::Vtium);
            keys(app, &["Alt-L"]);
            common::use_look(app);
            took(app, "proof");
            for _ in 0..3 {
                app.event(Event::Timeout);
            }
        },
        &[
            &live_words::keep_question(using::TICKS - 3),
            "[Enter] Keep",
            "[Esc] Go back",
        ],
    );
}

/// Use's question is one line on the message row, whole at the size the
/// TUI is designed for and at the smallest it supports, with the action
/// bar under it.
#[test]
fn the_question_of_use_holds_its_line_at_100_by_30_and_80_by_25() {
    for machine in Machine::BOTH {
        for size in SIZES {
            let (mut app, _) = app_in(machine, size, false);
            started(&mut app, Terminal::Vtium);
            keys(&mut app, &["Alt-L"]);
            common::use_look(&mut app);
            took(&mut app, "proof");
            let rows = common::rows(&draw(&app));
            let what = format!("{} at {}×{}", machine.name(), size.0, size.1);
            let question = live_words::keep_question(using::TICKS);
            let at = usize::from(size.1) - 3;
            assert_eq!(rows[at].trim(), question, "{what}:\n{}", rows.join("\n"));
        }
    }
}

#[test]
fn a_kept_look_that_was_not_saved_says_so() {
    screens(
        "live-not-kept",
        &|app, _| {
            use vtium_config_tui::save::Came;
            started(app, Terminal::Vtium);
            with_evening(app);
            keys(app, &["Alt-L"]);
            common::use_look(app);
            took(app, "proof");
            keys(app, &["Enter"]);
            let installed = app.shared().document().installed().clone();
            app.event(Event::Save(Came::Read(Ok(installed))));
            keys(app, &["Esc"]);
        },
        &[&live_words::not_kept("evening", "unifont").line],
    );
}

#[test]
fn the_console_refused_the_font() {
    screens(
        "live-refused",
        &|app, _| {
            started(app, Terminal::Vtium);
            keys(app, &["Alt-L"]);
            common::use_look(app);
            reply(app, Reply::Font(START.into()));
            reply(app, Reply::Font("trial:".into()));
        },
        &[&said(live_words::kept_its_font("unifont", "proof").line)],
    );
}

#[test]
fn use_waits_for_the_console_s_answer() {
    screens(
        "live-asking",
        &|app, _| {
            started(app, Terminal::Vtium);
            keys(app, &["Alt-L"]);
            common::use_look(app);
        },
        &[live_words::asking("").trim_end_matches('.')],
    );
}

#[test]
fn an_older_console_says_so() {
    screens(
        "live-older",
        &|app, _| {
            started(app, Terminal::Vtium);
            keys(app, &["Alt-L"]);
            common::use_look(app);
            reply(app, Reply::Font(START.into()));
            reply(app, Reply::Attributes);
        },
        &[&said(live_words::older_console().line)],
    );
}

#[test]
fn no_answer_in_time_says_so() {
    screens(
        "live-no-answer",
        &|app, _| {
            started(app, Terminal::Vtium);
            keys(app, &["Alt-L"]);
            common::use_look(app);
            app.event(Event::Timeout);
        },
        &[&live_words::no_answer().line],
    );
}

#[test]
fn use_refused_outside_a_vtium_console() {
    screens(
        "live-not-vtium",
        &|app, _| {
            started(app, Terminal::Other);
            keys(app, &["Alt-L"]);
            common::use_look(app);
        },
        &[&said(
            live_words::off(Live::NotVtium).expect("Use is off").line,
        )],
    );
}

#[test]
fn use_refused_with_allow_font_ops_off() {
    screens(
        "live-ops-off",
        &|app, _| {
            started(app, Terminal::OpsOff);
            keys(app, &["Alt-L"]);
            common::use_look(app);
        },
        &["Use is off: allow-font-ops is off."],
    );
}

#[test]
fn read_devices_again_names_what_came() {
    screens(
        "live-read-devices",
        &|app, _| {
            started(app, Terminal::Vtium);
            keys(app, &["Alt-A", "r"]);
            let mut now = app.shared().present.clone();
            let mut more = now.devices.first().cloned().expect("the first device");
            more.connector = Some("HDMI-A-9".to_owned());
            more.name = Some("Logitech USB Receiver".to_owned());
            now.devices.push(more);
            app.event(Event::Devices(Some(now)));
        },
        &[&live_words::devices(&["HDMI-A-9".to_owned()], &[]).line],
    );
}

#[test]
fn install_as_a_system_font_asks_first() {
    screens(
        "live-system-font",
        &|app, own| {
            started(app, Terminal::Vtium);
            *own.borrow_mut() = true;
            asked(app);
        },
        &[
            "Install Mine-Regular.ttf as a system font and activate it?",
            "Copy Mine-Regular.ttf to",
            "[y] Install and activate",
            "[n] Install only",
        ],
    );
}

#[test]
fn the_bar_names_use_s_keys_at_the_minimum_size() {
    let mut app = live(Machine::Map, (80, 25));
    keys(&mut app, &["Alt-L"]);
    common::use_look(&mut app);
    took(&mut app, "proof");
    assert_eq!(app.node(), "any.use");
    let rows = common::rows(&draw(&app));
    let bar = &rows[24];
    assert!(bar.contains("[Enter] Keep"), "the bar names Enter: {bar}");
    assert!(bar.contains("[Esc] Go back"), "the bar names Esc: {bar}");
    assert!(
        rows[22].contains(&live_words::keep_question(using::TICKS)),
        "the message row asks: {}",
        rows[22]
    );
}
