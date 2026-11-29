//! The live console's tests: the App driven over the screen map's machine
//! and the large machine, with two stand-in tabs of this file's own that
//! try a font and a look on `t`, and a stand-in terminal that answers as a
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
//! - ADR-1201 D4: the questions at start, the live trial, and the font
//!   given back on leaving.
//! - ADR-1403 D11, "The menus": the Actions menu's items and their
//!   reasons.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use common::{Machine, SIZES, click, draw, keys, locate, press, text};
use ratatui_core::layout::Rect;
use ratatui_core::terminal::Frame;
use vtium_config_core::apply::Placement;
use vtium_config_core::flowmodel::Present;
use vtium_config_core::ui::{Action, Change, Command, Effect, Live, Op, Shared};
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{App, Event, Size};
use vtium_config_tui::live::machine::{self, Ready};
use vtium_config_tui::live::{WAIT, trial, words as live_words};
use vtium_config_widgets::keys::{Decoder, Event as Input, Key, Reply};
use vtium_config_widgets::tab::Tab;

const MAP: (u16, u16) = (100, 30);

/// The font a vtium console in these tests draws at start.
const START: &str = "unifont";

/// The font file of the person's own that the stand-in Fonts tab
/// highlights where a test says so.
const OWN: &str = "/home/user/.local/share/fonts/Mine-Regular.ttf";

/// The stand-in Fonts tab: `t` tries Terminus, and the tab highlights a
/// font file of the person's own where `own` is set.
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
    fn update(&mut self, _shared: &Shared, action: Action) -> Vec<Command> {
        match action.row {
            "t.view.fonts" => vec![Command::Change(Change::Try("Terminus".to_owned()))],
            _ => Vec::new(),
        }
    }
    fn own_font(&self, _shared: &Shared) -> Option<PathBuf> {
        self.own.borrow().then(|| PathBuf::from(OWN))
    }
}

/// The stand-in Looks tab: `t` tries the document's first look, big in
/// the screen map's document, whose font set is proof.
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
            ("t.view.looks", Some(look)) => {
                vec![Command::Change(Change::TryLook(look.name.clone()))]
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
    let app = App::new(tabs, machine.shared(), Size::grid(cols, rows), color);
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

/// Try live's switch to `font` at `size`, empty for the size the console
/// draws, in the trial's own form of OSC 50, then the font's query and
/// the trial's, with the line a macro's live run logs before the bytes go.
fn trial_switch(size: &str, font: &str) -> Effect {
    Effect::Trial {
        command: format!("Try live, which switches the console's font to {font}"),
        bytes: format!(
            "\x1b]50;trial:{size}:{font}\x1b\\\x1b]50;?\x1b\\\x1b]50;trial:?\x1b\\\x1b[c"
        )
        .into_bytes(),
    }
}

/// The console's answers to the switch that starts the trial of `font`:
/// it draws `font`, its trial of `font` runs at the size the trial asked
/// for, or at 16 pt where it asked for none, and DA1. Returns what the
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

/// How a stand-in vtium console answers Try live.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// It takes the trial, at the size the trial asks for.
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

/// The switch that ends a trial and puts back `font` at the size the
/// console drew before it.
fn back(font: &str) -> Vec<u8> {
    switch(&format!("back:{font}"))
}

/// The bytes that end a trial and keep `font`.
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
    // the trial's switch and the switch back on leaving are both
    // outstanding: each reply goes to the asker at the front
    let mut app = live(Machine::Map, MAP);
    assert_eq!(
        press(&mut app, Key::char('t')),
        [trial_switch("", "Terminus"), Effect::Wait(trial::TICK)]
    );
    assert_eq!(
        press(&mut app, Key::ctrl('c')),
        [Effect::Write(back(START)), Effect::Wait(WAIT)],
        "Ctrl+C ends the trial and gives the start font back"
    );
    assert!(reply(&mut app, Reply::Font("Terminus".into())).is_empty());
    assert_eq!(app.shared().console.in_flight, None, "the switch heard it");
    assert!(reply(&mut app, Reply::Font("trial:16:Terminus".into())).is_empty());
    assert!(
        !app.shared().console.refused.contains("Terminus"),
        "the console took Terminus"
    );
    assert!(reply(&mut app, Reply::Attributes).is_empty());
    assert_eq!(app.shared().console.shown_font.as_deref(), Some("Terminus"));
    assert!(reply(&mut app, Reply::Font(START.into())).is_empty());
    assert_eq!(app.shared().console.shown_font.as_deref(), Some(START));
    assert_eq!(reply(&mut app, Reply::Attributes), [Effect::Exit(0)]);
}

#[test]
fn a_reply_lost_before_da1_is_heard_as_unanswered() {
    // the start's font reply is lost: a vtium console with allow-font-ops
    // off
    let mut app = app(Machine::Map, MAP);
    started(&mut app, Terminal::OpsOff);
    assert_eq!(app.shared().console.live, Live::OpsOff);
    // the trial's font and trial replies are lost: DA1's reply settles the
    // switch, and the console said nothing of the trial
    let mut app = live(Machine::Map, MAP);
    press(&mut app, Key::char('t'));
    assert!(app.awaiting());
    reply(&mut app, Reply::Attributes);
    assert!(!app.awaiting());
    assert_eq!(app.shared().console.in_flight, None);
    assert!(!app.shared().console.refused.contains("Terminus"));
    assert!(app.live().trial.is_none(), "the trial ended");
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
/// before each whether a reply is due.
fn feed(app: &mut App, decoder: &mut Decoder, bytes: &[u8]) {
    decoder.push(bytes);
    while let Some(input) = decoder.next(app.awaiting()) {
        let event = match input {
            Input::Key(key) => Event::Key(key),
            Input::Mouse(mouse) => Event::Mouse(mouse),
            Input::Reply(reply) => Event::Reply(reply),
        };
        app.event(event);
    }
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

// The live trial.

#[test]
fn t_tries_the_font_for_ten_seconds_and_puts_it_back() {
    let mut app = live(Machine::Map, MAP);
    let text_before = app.shared().document().text().to_owned();
    press(&mut app, Key::char('t'));
    assert_eq!(app.node(), "any.trial");
    assert!(text(&app).contains(&live_words::asking("Terminus").line));
    assert_eq!(took(&mut app, "Terminus"), [Effect::Wait(trial::TICK)]);
    assert!(text(&app).contains("Trying Terminus on this console: 10 s left."));
    assert_eq!(
        message(&app),
        None,
        "the sheet counts down, not the message"
    );
    for left in (1..10).rev() {
        assert_eq!(app.event(Event::Timeout), [Effect::Wait(trial::TICK)]);
        let screen = text(&app);
        assert!(
            screen.contains(&format!("Trying Terminus on this console: {left} s left.")),
            "{screen}"
        );
    }
    assert_eq!(app.event(Event::Timeout), [Effect::Write(back(START))]);
    assert!(app.live().trial.is_none());
    assert_eq!(app.node(), "fonts");
    assert_eq!(
        message(&app).as_deref(),
        Some("The console shows unifont again.")
    );
    assert_eq!(app.shared().document().text(), text_before);
    assert_eq!(app.shared().document().count(), 1, "the change it had");
}

#[test]
fn any_other_key_or_a_click_puts_the_font_back_and_does_nothing_else() {
    for put_back in ["q", "Esc", "Tab", "Space", "Alt-F", "click"] {
        let mut app = live(Machine::Map, MAP);
        press(&mut app, Key::char('t'));
        took(&mut app, "Terminus");
        let out = if put_back == "click" {
            click(&mut app, 5, 1)
        } else {
            keys(&mut app, &[put_back])
        };
        assert_eq!(out, [Effect::Write(back(START))], "{put_back}");
        assert_eq!(app.node(), "fonts", "{put_back} did nothing else");
        assert_eq!(app.leaving(), None, "{put_back}");
        assert_eq!(app.nav().tab(), 0, "{put_back}");
        assert_eq!(app.shared().document().count(), 1, "{put_back}");
    }
}

#[test]
fn a_put_back_asked_while_the_switch_is_in_flight_goes_when_it_is_answered() {
    let mut app = live(Machine::Map, MAP);
    press(&mut app, Key::char('t'));
    assert!(
        keys(&mut app, &["Esc"]).is_empty(),
        "the switch is in flight"
    );
    assert!(reply(&mut app, Reply::Font("Terminus".into())).is_empty());
    assert_eq!(
        reply(&mut app, Reply::Font("trial:16:Terminus".into())),
        [Effect::Write(back(START))]
    );
}

#[test]
fn k_keeps_the_font_for_the_session_and_leaving_gives_the_start_font_back() {
    let mut app = live(Machine::Map, MAP);
    let text_before = app.shared().document().text().to_owned();
    press(&mut app, Key::char('t'));
    took(&mut app, "Terminus");
    assert_eq!(
        press(&mut app, Key::char('k')),
        [Effect::Write(kept("Terminus"))]
    );
    assert!(app.live().trial.is_none());
    assert_eq!(
        message(&app).as_deref(),
        Some("The console keeps Terminus until you quit. To keep it after, choose it and save.")
    );
    assert_eq!(app.event(Event::Timeout), [], "the countdown ended");
    assert_eq!(app.shared().console.shown_font.as_deref(), Some("Terminus"));
    assert_eq!(app.shared().document().text(), text_before);
    // q gives the start font back, then waits for the console's answer
    assert_eq!(
        press(&mut app, Key::char('q')),
        [Effect::Write(switch(START)), Effect::Wait(WAIT)]
    );
    assert_eq!(app.leaving(), Some(0));
    assert_eq!(message(&app).as_deref(), Some(live_words::LEAVING));
    // keys no longer count, and the answer lets it leave
    assert!(press(&mut app, Key::char('t')).is_empty());
    assert!(reply(&mut app, Reply::Font(START.into())).is_empty());
    assert_eq!(reply(&mut app, Reply::Attributes), [Effect::Exit(0)]);
    assert_eq!(app.shared().console.shown_font.as_deref(), Some(START));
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
fn a_trial_k_kept_and_saved_stays_on_leaving_and_a_later_trial_goes_back_to_it() {
    // k keeps Terminus, and a save makes it the configuration's: q sends
    // nothing, neither the start font nor the size from before the trial
    let mut app = live(Machine::Map, MAP);
    press(&mut app, Key::char('t'));
    took(&mut app, "Terminus");
    press(&mut app, Key::char('k'));
    save(&mut app);
    assert_eq!(press(&mut app, Key::char('q')), [Effect::Exit(0)]);
    // a trial after the save, still counting down as the TUI leaves, goes
    // back to the saved font, at the size from before that trial alone
    let mut app = live(Machine::Map, MAP);
    press(&mut app, Key::char('t'));
    took(&mut app, "Terminus");
    press(&mut app, Key::char('k'));
    save(&mut app);
    assert_eq!(
        press(&mut app, Key::char('t')),
        [trial_switch("", "Terminus"), Effect::Wait(trial::TICK)]
    );
    took(&mut app, "Terminus");
    assert_eq!(
        press(&mut app, Key::ctrl('c')),
        [Effect::Write(back("Terminus")), Effect::Wait(WAIT)]
    );
}

#[test]
fn leaving_waits_at_most_a_second_for_a_console_that_does_not_answer() {
    let mut app = live(Machine::Map, MAP);
    press(&mut app, Key::char('t'));
    took(&mut app, "Terminus");
    press(&mut app, Key::char('k'));
    press(&mut app, Key::char('q'));
    assert_eq!(app.event(Event::Timeout), [Effect::Exit(0)]);
    // a signal while it waits leaves at once; the trial that still runs
    // goes back with its size
    let mut app = live(Machine::Map, MAP);
    press(&mut app, Key::char('t'));
    assert_eq!(
        app.event(Event::Signal(15)),
        [Effect::Write(back(START)), Effect::Wait(WAIT)]
    );
    assert_eq!(app.event(Event::Signal(1)), [Effect::Exit(143)]);
}

#[test]
fn leaving_with_the_start_font_shown_sends_nothing() {
    let mut app = live(Machine::Map, MAP);
    assert_eq!(press(&mut app, Key::char('q')), [Effect::Exit(0)]);
    // a trial put back and answered leaves nothing to give back
    let mut app = live(Machine::Map, MAP);
    press(&mut app, Key::char('t'));
    took(&mut app, "Terminus");
    keys(&mut app, &["Esc"]);
    reply(&mut app, Reply::Font(START.into()));
    reply(&mut app, Reply::Attributes);
    assert_eq!(press(&mut app, Key::char('q')), [Effect::Exit(0)]);
}

#[test]
fn t_on_a_look_tries_its_font_set() {
    let mut app = live(Machine::Map, MAP);
    keys(&mut app, &["Alt-L"]);
    assert_eq!(
        press(&mut app, Key::char('t')),
        [trial_switch("11", "proof"), Effect::Wait(trial::TICK)]
    );
    took(&mut app, "proof");
    assert!(text(&app).contains("Trying big (proof) on this console: 10 s left."));
}

#[test]
fn t_says_why_where_the_trial_cannot_run_and_sends_nothing() {
    for (terminal, line) in [
        (
            Terminal::Other,
            "Try live is off: this terminal is not a vtium console. [F1] says more.",
        ),
        (
            Terminal::OpsOff,
            "Try live is off: allow-font-ops is off. Settings › Running vtium turns it on.",
        ),
    ] {
        let mut app = app(Machine::Map, MAP);
        started(&mut app, terminal);
        assert!(press(&mut app, Key::char('t')).is_empty(), "{terminal:?}");
        assert_eq!(message(&app).as_deref(), Some(line));
        assert!(app.live().trial.is_none());
        assert!(
            app.shared()
                .message
                .as_ref()
                .is_some_and(|m| m.more.is_some())
        );
    }
    // a font the console refused before is asked for again, and the
    // console's answer decides
    let mut app = live(Machine::Map, MAP);
    press(&mut app, Key::char('t'));
    reply(&mut app, Reply::Font(START.into()));
    reply(&mut app, Reply::Font("trial:".into()));
    reply(&mut app, Reply::Attributes);
    assert_eq!(
        app.shared().message,
        Some(live_words::kept_its_font(START, "Terminus"))
    );
    assert_eq!(
        press(&mut app, Key::char('t')),
        [trial_switch("", "Terminus"), Effect::Wait(trial::TICK)]
    );
}

// What the console's answer shows.

// The countdown starts only once the console's answer shows the trial
// runs, with its font and at the look's size; until then the sheet says
// vtium-config asks the console.
//
// References:
// - ADR-1201 D4, its note of 2026-11-28: the forms of the live trial's request.
#[test]
fn a_console_that_takes_the_trial_starts_the_countdown_once_it_answers() {
    let mut app = live(Machine::Map, MAP);
    keys(&mut app, &["Alt-L"]);
    let out = press(&mut app, Key::char('t'));
    assert_eq!(
        out,
        [trial_switch("11", "proof"), Effect::Wait(trial::TICK)]
    );
    let screen = text(&app);
    assert!(
        screen.contains(&live_words::asking("big (proof)").line),
        "{screen}"
    );
    assert!(!screen.contains("s left."), "no countdown yet:\n{screen}");
    assert!(
        press(&mut app, Key::char('k')).is_empty(),
        "nothing to keep yet"
    );
    let mut console = Stand::new(Kind::Takes, START);
    assert_eq!(
        answered(&mut app, &mut console, out),
        [Effect::Wait(trial::TICK)],
        "the countdown's first second"
    );
    let screen = text(&app);
    assert!(
        screen.contains("Trying big (proof) on this console: 10 s left."),
        "{screen}"
    );
    assert_eq!(message(&app), None);
    assert_eq!(app.shared().console.shown_font.as_deref(), Some("proof"));
    assert_eq!(app.event(Event::Timeout), [Effect::Wait(trial::TICK)]);
    assert!(text(&app).contains("9 s left."));
}

// A console that keeps its font says so, naming the font it kept, and no
// countdown runs.
#[test]
fn a_console_that_keeps_its_font_says_which_and_counts_nothing_down() {
    let mut app = live(Machine::Map, MAP);
    let out = press(&mut app, Key::char('t'));
    let mut console = Stand::new(Kind::Keeps, START);
    assert_eq!(answered(&mut app, &mut console, out), []);
    assert!(app.live().trial.is_none());
    assert_eq!(app.node(), "fonts");
    assert_eq!(
        app.shared().message,
        Some(live_words::kept_its_font(START, "Terminus"))
    );
    assert!(app.shared().console.refused.contains("Terminus"));
    assert_eq!(app.shared().console.shown_font.as_deref(), Some(START));
    assert_eq!(app.event(Event::Timeout), [], "no countdown");
}

// A console that tries the font but keeps its size has not shown the look:
// the trial ends, the font goes back, and the message says the size.
#[test]
fn a_console_that_keeps_its_size_puts_the_font_back_and_says_so() {
    let mut app = live(Machine::Map, MAP);
    keys(&mut app, &["Alt-L"]);
    let out = press(&mut app, Key::char('t'));
    let mut console = Stand::new(Kind::KeepsSize, START);
    assert_eq!(answered(&mut app, &mut console, out), []);
    assert!(app.live().trial.is_none());
    assert_eq!(
        app.shared().message,
        Some(live_words::size_kept("proof", 11))
    );
    assert_eq!(console.font, START, "back: put the font back");
    assert_eq!(console.trial, None, "and ended the trial");
    assert!(!app.awaiting());
}

// A console that gives no answer within the countdown's first second has
// not shown the trial: the trial stops, nothing more is awaited, and `t`
// asks again.
#[test]
fn a_console_that_gives_no_answer_in_time_stops_the_trial() {
    let mut app = live(Machine::Map, MAP);
    press(&mut app, Key::char('t'));
    assert!(app.awaiting());
    assert_eq!(app.event(Event::Timeout), []);
    assert!(app.live().trial.is_none());
    assert_eq!(app.node(), "fonts");
    assert_eq!(app.shared().message, Some(live_words::no_answer()));
    assert!(!app.awaiting(), "the late answers are not awaited");
    assert_eq!(app.shared().console.in_flight, None);
    assert_eq!(
        press(&mut app, Key::char('t')),
        [trial_switch("", "Terminus"), Effect::Wait(trial::TICK)]
    );
}

// A console that runs a vtium from before Try live's forms, as after an
// update that did not restart it, leaves the trial's query unanswered.
// That is the maintainer's case on padnoir: a look whose font set the
// console already draws, at another size, which such a console never
// tries. vtium-config says so, whether or not the font is the one it
// draws, and does not count down.
#[test]
fn an_older_console_is_told_apart_and_counts_nothing_down() {
    let mut app = live_on("proof");
    keys(&mut app, &["Alt-L"]);
    let out = press(&mut app, Key::char('t'));
    assert_eq!(
        out,
        [trial_switch("11", "proof"), Effect::Wait(trial::TICK)]
    );
    let mut console = Stand::new(Kind::Older, "proof");
    assert_eq!(answered(&mut app, &mut console, out), []);
    assert!(app.live().trial.is_none());
    assert_eq!(app.node(), "looks");
    assert_eq!(app.shared().message, Some(live_words::older_console()));
    assert!(!text(&app).contains("s left."));
    assert_eq!(app.event(Event::Timeout), [], "no countdown");
    // another font: the older console ignores the trial and keeps its font,
    // which it has not refused
    let mut app = live(Machine::Map, MAP);
    let out = press(&mut app, Key::char('t'));
    let mut console = Stand::new(Kind::Older, START);
    assert_eq!(answered(&mut app, &mut console, out), []);
    assert_eq!(app.shared().message, Some(live_words::older_console()));
    assert!(!app.shared().console.refused.contains("Terminus"));
    assert_eq!(app.shared().console.want.as_deref(), Some(START));
    assert_eq!(console.font, START, "no plain switch went after");
}

// The Actions menu.

#[test]
fn the_actions_menu_greys_each_item_with_its_reason() {
    for (terminal, reason) in [
        (Terminal::Other, Some(live_words::NOT_VTIUM)),
        (Terminal::OpsOff, Some(live_words::OPS_OFF)),
        (Terminal::Vtium, None),
    ] {
        let mut app = app(Machine::Map, MAP);
        started(&mut app, terminal);
        keys(&mut app, &["Alt-A"]);
        let screen = text(&app);
        match reason {
            Some(why) => assert!(
                screen.contains(&format!("Try live · {why}")),
                "{terminal:?}:\n{screen}"
            ),
            None => assert!(!screen.contains("Try live ·"), "{screen}"),
        }
        assert!(screen.contains("Install as a system font… · on a font of your own"));
    }
}

#[test]
fn actions_try_live_tries_what_the_screen_highlights() {
    let mut app = live(Machine::Map, MAP);
    assert_eq!(
        keys(&mut app, &["Alt-A", "t"]),
        [trial_switch("", "Terminus"), Effect::Wait(trial::TICK)]
    );
    assert_eq!(app.node(), "any.trial");
}

#[test]
fn actions_read_devices_again_says_what_came_and_what_went() {
    let mut app = live(Machine::Map, MAP);
    let old = app.shared().present.clone();
    assert_eq!(keys(&mut app, &["Alt-A", "r"]), [Effect::Desk(Op::Devices)]);
    assert!(app.event(Event::Devices(Some(old.clone()))).is_empty());
    assert_eq!(
        message(&app).as_deref(),
        Some("Read devices again: nothing came or went.")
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
        Some(format!("Read devices again: disconnected {name}."))
    );
    app.event(Event::Devices(Some(old)));
    assert_eq!(
        message(&app),
        Some(format!("Read devices again: connected {name}."))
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
    assert_eq!(app.shared().document().count(), before + 2);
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
            live_words::TRIAL_TITLE,
            vtium_config_tui::menus::words::READ_DEVICES_AGAIN,
            live_words::NOT_OWN,
        ],
    );
}

#[test]
fn the_actions_menu_where_try_live_cannot_run() {
    screens(
        "live-actions-greyed",
        &|app, own| {
            started(app, Terminal::Other);
            *own.borrow_mut() = true;
            keys(app, &["Alt-A"]);
        },
        &[
            "Try live · not a vtium console",
            vtium_config_tui::menus::words::INSTALL_SYSTEM_FONT,
        ],
    );
}

#[test]
fn the_countdown_of_the_trial() {
    screens(
        "live-countdown",
        &|app, _| {
            started(app, Terminal::Vtium);
            keys(app, &["Alt-L", "t"]);
            took(app, "proof");
            for _ in 0..3 {
                app.event(Event::Timeout);
            }
        },
        &["(proof) on this console: 7 s left.", "[k] Keep"],
    );
}

/// The trial's sheet is as wide as its longer line needs, so each of its
/// two lines stays whole on one row, at the size the TUI is designed for
/// and at the smallest it supports. It sits at the viewer's right edge,
/// above the message row, so the left of the screen stays in sight.
#[test]
fn the_trial_s_sheet_holds_its_two_lines_at_100_by_30_and_80_by_25() {
    for machine in Machine::BOTH {
        for size in SIZES {
            let (mut app, _) = app_in(machine, size, false);
            started(&mut app, Terminal::Vtium);
            keys(&mut app, &["Alt-L", "t"]);
            took(&mut app, "proof");
            let rows = common::rows(&draw(&app));
            let what = format!("{} at {}×{}", machine.name(), size.0, size.1);
            let screen = rows.join("\n");
            let top = rows
                .iter()
                .position(|r| r.contains("┌ Try live"))
                .unwrap_or_else(|| panic!("{what}: no sheet:\n{screen}"));
            let row: Vec<char> = rows[top].chars().collect();
            let left = row.iter().position(|&c| c == '┌').expect("its corner");
            let right = row.iter().rposition(|&c| c == '┐').expect("its corner");
            let inside = |r: usize| -> String {
                rows[r]
                    .chars()
                    .skip(left + 2)
                    .take(right - left - 3)
                    .collect::<String>()
            };
            // the look the stand-in Looks tab highlights first
            let look = if machine == Machine::Map {
                "big"
            } else {
                "card0"
            };
            let lines = [
                format!("Trying {look} (proof) on this console: 10 s left."),
                "[k] keeps it for this session; any other key, or the end, puts it back."
                    .to_owned(),
            ];
            for (i, line) in lines.iter().enumerate() {
                assert_eq!(inside(top + 1 + i).trim_end(), line, "{what}:\n{screen}");
            }
            let widest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
            assert_eq!(
                right - left + 1,
                widest + 4,
                "{what}: the sheet's width\n{screen}"
            );
            assert_eq!(
                right,
                usize::from(size.0) - 1,
                "{what}: the right edge\n{screen}"
            );
            assert!(rows[top + 3].contains('└'), "{what}: two lines\n{screen}");
            // the action bar's rule, then the message row above it, stay
            // below the sheet
            assert!(
                top + 3 < usize::from(size.1) - 3,
                "{what}: above the message row\n{screen}"
            );
            // the sheet keeps its place while the seconds count down
            app.event(Event::Timeout);
            let rows = common::rows(&draw(&app));
            assert!(rows[top + 1].contains("9 s left."), "{what}");
            assert_eq!(
                rows[top].chars().position(|c| c == '┌'),
                Some(left),
                "{what}"
            );
        }
    }
}

#[test]
fn the_font_kept_for_the_session() {
    screens(
        "live-kept",
        &|app, _| {
            started(app, Terminal::Vtium);
            keys(app, &["t"]);
            took(app, "Terminus");
            keys(app, &["k"]);
        },
        &["The console keeps Terminus until you quit."],
    );
}

#[test]
fn the_console_refused_the_font() {
    screens(
        "live-refused",
        &|app, _| {
            started(app, Terminal::Vtium);
            keys(app, &["t"]);
            reply(app, Reply::Font(START.into()));
            reply(app, Reply::Font("trial:".into()));
        },
        &["The console kept unifont and did not take Terminus."],
    );
}

#[test]
fn the_trial_waits_for_the_console_s_answer() {
    screens(
        "live-asking",
        &|app, _| {
            started(app, Terminal::Vtium);
            keys(app, &["Alt-L", "t"]);
        },
        &["Asking the console to try"],
    );
}

#[test]
fn an_older_console_says_so() {
    screens(
        "live-older",
        &|app, _| {
            started(app, Terminal::Vtium);
            keys(app, &["Alt-L", "t"]);
            reply(app, Reply::Font(START.into()));
            reply(app, Reply::Attributes);
        },
        &["The console on this VT runs an older vtium."],
    );
}

#[test]
fn no_answer_in_time_says_so() {
    screens(
        "live-no-answer",
        &|app, _| {
            started(app, Terminal::Vtium);
            keys(app, &["Alt-L", "t"]);
            app.event(Event::Timeout);
        },
        &["The console gave no answer in time"],
    );
}

#[test]
fn try_live_refused_outside_a_vtium_console() {
    screens(
        "live-not-vtium",
        &|app, _| {
            started(app, Terminal::Other);
            keys(app, &["Alt-L", "t"]);
        },
        &["Try live is off: this terminal is not a vtium console."],
    );
}

#[test]
fn try_live_refused_with_allow_font_ops_off() {
    screens(
        "live-ops-off",
        &|app, _| {
            started(app, Terminal::OpsOff);
            keys(app, &["Alt-L", "t"]);
        },
        &["Try live is off: allow-font-ops is off."],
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
        &["Read devices again: connected HDMI-A-9."],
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
fn the_bar_names_the_trial_s_keys_at_the_minimum_size() {
    let mut app = live(Machine::Map, (80, 25));
    keys(&mut app, &["t"]);
    let (_, y) = locate(&app, "[k] Keep");
    assert_eq!(y, 24, "the bar names k");
    assert_eq!(app.node(), "any.trial");
}
