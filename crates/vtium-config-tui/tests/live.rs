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
//! - ADR-1201 D4: the questions at start.
//! - The UI spec's rules on every screen, rules 4, 5 and 10 (docs/design-notes/vtium-config/ui-spec/every-screen.md): Use asks vtium for the trial of a look, vtium's banner confirms it, vtium-config reads the outcome and takes its change back when the trial goes back, and leaving gives nothing back.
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
use vtium_config_tui::app::{App, Event, Size};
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

/// Use's request for the trial of the look `look` of `app`'s document as
/// it stands, then the trial's query, with the line a macro's live run
/// logs before the bytes go.
fn use_request(app: &App, look: &str) -> Effect {
    let mut bytes =
        vtium_config_core::using::request(app.shared().document().text(), look, None, None)
            .expect("the request");
    bytes.extend_from_slice(b"\x1b]50;trial:?\x1b\\\x1b[c");
    Effect::Trial {
        command: live_words::use_command(look),
        bytes,
    }
}

/// vtium's answers to the trial's query: `outcome` for the look `look`,
/// then DA1's. Where no query waits for its answer, the wait before the
/// next one ends first, so vtium-config asks again. Returns what the
/// answers bring out.
fn outcome(app: &mut App, outcome: &str, look: &str) -> Vec<Effect> {
    if !app.awaiting() {
        assert!(
            matches!(app.event(Event::Timeout).as_slice(), [Effect::Write(_)]),
            "Use asks again: {:?}",
            app.shared().message
        );
    }
    let mut out = reply(app, Reply::Font(format!("trial:{outcome}:{look}")));
    out.extend(reply(app, Reply::Attributes));
    out
}

/// `u` on the Looks tab, which uses the first look: big, in proof at
/// 11 pt, on the screen map's machine.
fn used(app: &mut App) -> Vec<Effect> {
    keys(app, &["Alt-L"]);
    common::use_look(app)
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
    // below the minimum size, u's switch back to the start font and the
    // query of the kept look's font are both outstanding: each reply goes
    // to the asker at the front
    let mut app = live(Machine::Map, MAP);
    used(&mut app);
    outcome(&mut app, "running", "big");
    assert_eq!(
        outcome(&mut app, "kept", "big"),
        [Effect::Write(b"\x1b]50;?\x1b\\\x1b[c".to_vec())]
    );
    assert!(reply(&mut app, Reply::Font("proof".into())).is_empty());
    assert!(reply(&mut app, Reply::Attributes).is_empty());
    assert_eq!(app.shared().console.shown_font.as_deref(), Some("proof"));
    // the resize asks the console's text area again, which it leaves
    // unanswered
    app.event(Event::Resize(Size::grid(60, 20)));
    reply(&mut app, Reply::Attributes);
    assert_eq!(
        keys(&mut app, &["u"]),
        [Effect::Write(switch(START))],
        "u puts the start font back"
    );
    assert!(reply(&mut app, Reply::Font(START.into())).is_empty());
    assert_eq!(app.shared().console.in_flight, None, "the switch heard it");
    assert_eq!(app.shared().console.shown_font.as_deref(), Some(START));
    assert!(reply(&mut app, Reply::Attributes).is_empty());
    assert!(!app.awaiting());
}

#[test]
fn a_reply_lost_before_da1_is_heard_as_unanswered() {
    // the start's font reply is lost: a vtium console with allow-font-ops
    // off
    let mut app = app(Machine::Map, MAP);
    started(&mut app, Terminal::OpsOff);
    assert_eq!(app.shared().console.live, Live::OpsOff);
    // the trial's reply is lost: DA1's reply settles the query, and the
    // console said nothing of the trial
    let mut app = live(Machine::Map, MAP);
    used(&mut app);
    assert!(app.awaiting());
    reply(&mut app, Reply::Attributes);
    assert!(!app.awaiting());
    assert!(!app.trying(), "Use ended");
    assert_eq!(app.shared().message, Some(live_words::older_console()));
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

/// The look of the display group desk in `app`'s document.
fn look_of(app: &App, head: &str) -> Option<String> {
    vtium_config_core::ops::heads_run(app.shared().document().text())
        .into_iter()
        .find(|h| h.name == head)
        .map(|h| h.look)
}

/// Writes the look evening before big, so the stand-in Looks tab's `u`
/// uses evening, which no display group has.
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

// u asks vtium for the trial of the look through the terminal, and gives
// the look to the console's display group at once, as one change. While
// vtium's banner asks, vtium-config waits on Use's node, and a key that
// reaches it does nothing. Once vtium reports that the person kept the
// look, the change stays and the message row names it.
//
// References:
// - The UI spec's rules on every screen, rules 4 and 5: Use asks with OSC 50's trial form, makes the change when it asks, and reads the outcome with trial:?.
#[test]
fn u_asks_vtium_for_the_trial_and_k_in_the_banner_keeps_the_change() {
    let mut app = live(Machine::Map, MAP);
    with_evening(&mut app);
    let count = app.shared().document().count();
    let request = use_request(&app, "evening");
    assert_eq!(common::use_look(&mut app), [request]);
    assert_eq!(look_of(&app, "desk").as_deref(), Some("evening"));
    assert_eq!(app.shared().document().count(), count + 1);
    assert_eq!(app.node(), "any.use");
    assert!(
        app.trying(),
        "the step that pressed u waits for the outcome"
    );
    assert_eq!(
        outcome(&mut app, "running", "evening"),
        [Effect::Wait(using::POLL)]
    );
    // vtium reads the console's keys while its banner asks
    for key in ["Esc", "Enter", "q", "u"] {
        assert!(keys(&mut app, &[key]).is_empty(), "{key}");
        assert!(app.trying(), "{key}");
    }
    assert!(click(&mut app, 10, 10).is_empty());
    outcome(&mut app, "kept", "evening");
    assert!(!app.trying());
    assert_eq!(
        message(&app),
        Some(vtium_config_core::using::words::changed("evening", "desk"))
    );
    assert_eq!(look_of(&app, "desk").as_deref(), Some("evening"));
    assert_eq!(app.shared().document().count(), count + 1);
}

// A key other than k in vtium's banner, or the end of its countdown, puts
// the console back, and vtium-config takes its change back, so the
// configuration is as it was.
//
// References:
// - The UI spec's rules on every screen, rule 5: vtium-config takes its change back when vtium reports the trial reverted or timed out.
#[test]
fn a_trial_that_goes_back_takes_the_change_back() {
    for (said, said_line) in [
        (
            "reverted",
            vtium_config_core::using::words::reverted("desk"),
        ),
        (
            "timed-out",
            vtium_config_core::using::words::TIMED_OUT.to_owned(),
        ),
    ] {
        let mut app = live(Machine::Map, MAP);
        with_evening(&mut app);
        let before = app.shared().document().text().to_owned();
        common::use_look(&mut app);
        outcome(&mut app, "running", "evening");
        outcome(&mut app, said, "evening");
        assert!(!app.trying(), "{said}");
        assert_eq!(app.shared().document().text(), before, "{said}");
        assert_eq!(message(&app), Some(said_line), "{said}");
    }
}

// Ctrl+C while vtium's banner asks stops vtium-config at once. The trial
// goes on in vtium's banner, the draft keeps the change, and leaving
// writes nothing to the console.
//
// References:
// - The UI spec's rules on every screen, rule 10: Ctrl+C stops vtium-config at once, and the draft keeps the change the trial's request made.
#[test]
fn ctrl_c_while_the_banner_asks_stops_and_keeps_the_change() {
    let mut app = live(Machine::Map, MAP);
    with_evening(&mut app);
    common::use_look(&mut app);
    outcome(&mut app, "running", "evening");
    assert_eq!(press(&mut app, Key::ctrl('c')), [Effect::Exit(130)]);
    assert_eq!(look_of(&app, "desk").as_deref(), Some("evening"));
}

// Ctrl+C while the trial's query waits for its answer waits up to a second
// for that answer, and an answer that says the trial went back takes
// nothing back: leaving stops Use, and the draft keeps the change.
//
// References:
// - The UI spec's rules on every screen, rule 10: Ctrl+C stops vtium-config at once, and the draft keeps the change the trial's request made, whatever the person answers.
#[test]
fn a_late_answer_while_leaving_leaves_the_change_in_the_draft() {
    let mut app = live(Machine::Map, MAP);
    with_evening(&mut app);
    common::use_look(&mut app);
    outcome(&mut app, "running", "evening");
    assert!(matches!(
        app.event(Event::Timeout).as_slice(),
        [Effect::Write(_)]
    ));
    assert!(app.awaiting(), "the trial's query waits for its answer");
    assert_eq!(press(&mut app, Key::ctrl('c')), [Effect::Wait(WAIT)]);
    reply(&mut app, Reply::Font("trial:reverted:evening".into()));
    assert_eq!(reply(&mut app, Reply::Attributes), [Effect::Exit(130)]);
    assert_eq!(look_of(&app, "desk").as_deref(), Some("evening"));
}

// Leaving gives the console nothing back: a look kept in vtium's banner
// stays in that session until the person logs out.
//
// References:
// - The UI spec's rules on every screen, rules 4 and 10: a confirmed Use stays for the session, and leaving gives nothing back.
#[test]
fn leaving_after_a_kept_look_gives_nothing_back() {
    let mut app = live(Machine::Map, MAP);
    with_evening(&mut app);
    common::use_look(&mut app);
    outcome(&mut app, "running", "evening");
    let out = outcome(&mut app, "kept", "evening");
    // the console names the kept look's font
    assert_eq!(out, [Effect::Write(b"\x1b]50;?\x1b\\\x1b[c".to_vec())]);
    reply(&mut app, Reply::Font("proof".into()));
    reply(&mut app, Reply::Attributes);
    assert_eq!(press(&mut app, Key::ctrl('c')), [Effect::Exit(130)]);
}

#[test]
fn leaving_waits_at_most_a_second_for_a_console_that_does_not_answer() {
    let mut app = live(Machine::Map, MAP);
    used(&mut app);
    assert_eq!(press(&mut app, Key::ctrl('c')), [Effect::Wait(WAIT)]);
    assert_eq!(app.event(Event::Timeout), [Effect::Exit(130)]);
    // a signal while it waits leaves at once
    let mut app = live(Machine::Map, MAP);
    used(&mut app);
    assert_eq!(app.event(Event::Signal(15)), [Effect::Wait(WAIT)]);
    assert_eq!(app.event(Event::Signal(1)), [Effect::Exit(143)]);
}

#[test]
fn leaving_with_nothing_due_sends_nothing() {
    let mut app = live(Machine::Map, MAP);
    assert_eq!(press(&mut app, Key::ctrl('c')), [Effect::Exit(130)]);
}

// Use says why where the terminal is not a vtium console, and sends
// nothing. allow-font-ops off stops no trial, because a trial lasts only
// once a person at the machine keeps it.
//
// References:
// - The UI spec's rules on every screen, rule 4: allow-font-ops does not stop Use.
#[test]
fn u_needs_a_vtium_console_and_allow_font_ops_does_not_stop_it() {
    let line = live_words::off(Live::NotVtium).map(|m| m.line);
    let mut other = app(Machine::Map, MAP);
    started(&mut other, Terminal::Other);
    assert!(used(&mut other).is_empty());
    assert_eq!(message(&other), line);
    assert!(!other.trying());
    let mut ops_off = app(Machine::Map, MAP);
    started(&mut ops_off, Terminal::OpsOff);
    assert!(matches!(
        used(&mut ops_off).as_slice(),
        [Effect::Trial { .. }]
    ));
    assert!(ops_off.trying());
}

// A console that names no outcome runs a vtium older than the request:
// Use ends, says so, and takes its change back.
#[test]
fn an_older_console_is_told_apart_and_the_change_goes_back() {
    let mut app = live(Machine::Map, MAP);
    with_evening(&mut app);
    let before = app.shared().document().text().to_owned();
    common::use_look(&mut app);
    assert_eq!(reply(&mut app, Reply::Attributes), []);
    assert!(!app.trying());
    assert_eq!(app.shared().message, Some(live_words::older_console()));
    assert_eq!(app.shared().document().text(), before);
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
fn the_install_s_i_installs_the_font_and_leaves_it_not_active() {
    let (mut app, own) = app_in(Machine::Map, MAP, true);
    started(&mut app, Terminal::Vtium);
    *own.borrow_mut() = true;
    // [n] answers no: the question closes and nothing changes
    asked(&mut app);
    let count = app.shared().document().count();
    assert!(press(&mut app, Key::char('n')).is_empty());
    assert!(app.nav().question().is_none());
    assert_eq!(app.shared().document().count(), count, "n changes nothing");
    asked(&mut app);
    assert!(press(&mut app, Key::char('i')).is_empty());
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
fn the_message_row_says_where_to_answer_while_vtium_s_banner_asks() {
    screens(
        "live-use",
        &|app, _| {
            started(app, Terminal::Vtium);
            used(app);
            let look = app.live().trying.as_ref().map(|t| t.look.clone());
            outcome(app, "running", &look.expect("a trial runs"));
        },
        &["in vtium's banner keeps it."],
    );
}

/// The line while vtium's banner asks is one line on the message row,
/// whole at the size the TUI is designed for and at the smallest it
/// supports, with the action bar under it.
#[test]
fn the_line_while_the_banner_asks_holds_at_100_by_30_and_80_by_25() {
    for machine in Machine::BOTH {
        for size in SIZES {
            let (mut app, _) = app_in(machine, size, false);
            started(&mut app, Terminal::Vtium);
            used(&mut app);
            let rows = common::rows(&draw(&app));
            let what = format!("{} at {}×{}", machine.name(), size.0, size.1);
            let look = app.live().trying.as_ref().map(|t| t.look.clone());
            let line = live_words::trying(&look.expect("a trial runs")).line;
            let at = usize::from(size.1) - 3;
            assert_eq!(rows[at].trim(), line, "{what}:\n{}", rows.join("\n"));
        }
    }
}

#[test]
fn a_kept_look_names_the_change() {
    screens(
        "live-kept",
        &|app, _| {
            started(app, Terminal::Vtium);
            with_evening(app);
            common::use_look(app);
            outcome(app, "running", "evening");
            outcome(app, "kept", "evening");
        },
        &["changed to evening."],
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
            reply(app, Reply::Attributes);
        },
        &[&said(live_words::older_console().line)],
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
            "[i] Install only",
        ],
    );
}
