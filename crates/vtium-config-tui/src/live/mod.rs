//! The live console: what the TUI asks the terminal, how each reply reaches
//! the part of the TUI that asked, Use of a look, and the font given back
//! when the TUI leaves.
//!
//! At start the TUI asks the terminal what it is ([`start`]): XTVERSION,
//! the OSC 50 query, kitty's graphics query and XTWINOPS 14, the text area
//! in pixels, with DA1 last. The answers settle whether this terminal is a
//! vtium console that switches its font for vtium-config, one with
//! `allow-font-ops` off, or another terminal. The wait for them is at most
//! one second. A vtium console's text area is kept with the grid it held,
//! and asked again after each resize ([`resized`]), since a display that
//! comes or goes resizes the console; the previews count a picture's grid
//! from it. [`queue`] is the queue of askers that hands each reply to
//! whoever asked.
//!
//! The console shows the font in [`Console::want`] once no other switch is
//! in flight ([`follow`]), so at most one switch is outstanding. A reply
//! that names another font than the one asked for means the console
//! refused it, and the font is marked refused. [`using`] applies a look,
//! its font and its size, and asks for ten seconds whether to keep it,
//! once the console's answer shows the look runs, and [`guard`] says which
//! problem of the configuration stops it. [`leave`] gives the console its
//! start font back as the TUI leaves. Nothing here changes the document:
//! the shell makes a kept look the configuration's. [`machine`] reads the
//! machine for the Actions menu's items, and [`preview`] runs the Flow
//! tab's preview of a path through the root step.
//!
//! Every function here takes the shared state and this module's own
//! [`State`], and returns the effects for the loop, so the module stays a
//! part of the one update and writes nothing itself.
//!
//! References:
//! - ADR-1201 D4, "Finding out what the terminal is": the requests at
//!   start, the one-second wait, and what the answers decide.
//! - ADR-1201 D4, "The live trial, on a key", and its note of 2026-11-29:
//!   one switch outstanding at a time, a reply naming another font as the
//!   console's refusal, and Use in place of the trial.
//! - ADR-1206 D2: a reply goes to the live console's module, and the
//!   module returns effects.
//! - ADR-1201 D4, "Sizes, live on a vtium console": the text area that
//!   sizes the grid a size gives on the console.

pub mod grant;
pub mod guard;
pub mod helper;
pub mod leave;
pub mod machine;
pub mod preview;
pub mod queue;
pub mod sheet;
pub mod using;
pub mod words;

use std::collections::VecDeque;
use std::time::Duration;

use vtium_config_core::preview::TextArea;
use vtium_config_core::ui::{Asker, Console, Effect, Live, Query, Shared};
use vtium_config_widgets::keys::Reply;

use queue::{Answer, Batch};

/// The action that a yes to the question before a system font hands the
/// shell, which installs the fonts and activates them, and which the
/// install's sheet is drawn for.
pub const INSTALL_FONT: &str = "y.question.system-font";

/// The action that the question's `[n]` hands the shell, which installs
/// the fonts and leaves them not active.
pub const INSTALL_ONLY: &str = "n.question.system-font";

/// The action that Enter on the question before Use of a look whose font
/// set lacks a font hands the shell: Use goes on as if nothing lacked.
pub const USE_ANYWAY: &str = "enter.question.missing-font";

/// The action that `[f]` on that question hands the shell: the fix of the
/// set's missing font, which opens the set's form on the role.
pub const GO_TO_SET: &str = "f.question.missing-font";

/// How long the TUI waits for the terminal's answers at start, and for the
/// replies still due when it leaves.
pub const WAIT: Duration = Duration::from_secs(1);

/// The live console's module's own state: whether the questions at start
/// went out, what came back to them, the look Use applies, and the exit
/// status once the TUI is leaving.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    started: bool,
    answers: Answers,
    /// The look whose question counts down, while one does.
    pub using: Option<using::Using>,
    /// The exit status, once the TUI leaves and waits for the replies
    /// still due.
    pub leaving: Option<u8>,
    /// The fonts readied as system fonts, while the question before their
    /// install is open.
    pub font: Option<machine::Readied>,
    /// A vtium console's text area, as it answered last, with the grid it
    /// held when vtium-config asked. Another terminal's text area is its
    /// window's, which says nothing of the console's displays, so it is
    /// not kept.
    pub text_area: Option<TextArea>,
    /// The grid at each question of the text area still due, oldest first.
    text_area_asked: VecDeque<(usize, usize)>,
    /// A macro plays on a scratch copy, which changes nothing outside it:
    /// Use says what it would apply, and sends nothing to the console.
    pub scratch: bool,
    /// The form of OSC 50 the next switch goes in, where it is one of the
    /// console's trial forms that Use sends: it then goes whatever the
    /// console draws.
    pub pending: Option<Pending>,
    /// Whether Enter kept a look since the TUI started or last saved, so
    /// leaving gives the console its start font back even where it draws
    /// that font, to give back the size from before Use too.
    pub kept: bool,
    /// The switch that starts Use, while its answers are due.
    pub confirming: Option<Confirming>,
    /// The look Use draws once root grants the trial of its font, while
    /// root's step runs.
    pub granting: Option<String>,
    /// The font root just granted a trial of, which the next Use of it
    /// goes ahead with once.
    pub granted: Option<String>,
    /// The look and its font set, while the question before Use of a look
    /// whose font set lacks a font is open.
    pub lacking: Option<(String, String)>,
}

/// The switch that starts Use, while the console's answers to it are due:
/// the font query's, then the trial query's, which says whether the look's
/// font runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Confirming {
    /// The size in points Use asked for, 0 for the automatic size, or
    /// `None` for the size the console draws.
    pub points: Option<u32>,
    /// What the font query heard, once it has: the font the console
    /// named, or `None` where it named none.
    pub named: Option<Option<String>>,
}

/// A switch that waits to go whatever the console draws, in the form of
/// OSC 50 that it goes in: one of the console's trial forms that Use
/// sends, or the plain switch that gives back a kept look's size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pending {
    /// `trial:SIZE:NAME`: draws the font wanted for Use's countdown, at
    /// the size in points where it is given, 0 for the automatic size.
    Trial(Option<u32>),
    /// `back:NAME`: ends the countdown and puts back the font wanted at
    /// the size the console drew before Use.
    Back,
    /// `NAME`, a plain switch: the console gives back the size it drew
    /// before the first look Enter kept, even where it draws the font
    /// wanted already, so the switch goes then too.
    Plain,
}

/// The answers to the questions at start, until DA1's reply settles what
/// the terminal is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Answers {
    version: Option<String>,
    font: Option<String>,
    graphics: bool,
    text_area: Option<(u32, u32)>,
}

/// The bytes of one font switch, `OSC 50 ; PT ST` with `pt` the font's
/// name or one of the console's trial forms, then the query that asks which font
/// the console draws.
fn switch(asker: Asker, pt: &str) -> Batch {
    let pt = carried(pt);
    Batch::new(asker)
        .write(format!("\x1b]50;{pt}\x1b\\").as_bytes())
        .ask(Query::Font)
}

/// `text` as OSC 50 can carry it: without its C0 and C1 controls. BEL or
/// ESC would end the sequence early, and the console would run the rest
/// as sequences of its own. No name the console takes holds a control,
/// so dropping them loses no font.
fn carried(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// What OSC 50 carries for a switch to `name`: the name, or the trial
/// form of Use's switch `pending`.
///
/// References:
/// - ADR-1201 D4, its note of 2026-11-28: the console's trial forms, which Use sends.
fn osc_50(name: &str, pending: Option<Pending>) -> String {
    match pending {
        None | Some(Pending::Plain) => name.to_owned(),
        Some(Pending::Trial(points)) => {
            let size = points.map(|p| p.to_string()).unwrap_or_default();
            format!("trial:{size}:{name}")
        }
        Some(Pending::Back) => format!("back:{name}"),
    }
}

/// The bytes that end Use's countdown of `name` and keep the font,
/// `OSC 50 ; keep:NAME ST`. The console answers nothing, and the font it
/// draws stays.
fn keep(name: &str) -> Vec<u8> {
    let name = carried(name);
    format!("\x1b]50;keep:{name}\x1b\\").into_bytes()
}

/// The bytes that reset the console's colors to the scheme its
/// configuration names: OSC 104 for every palette entry, OSC 110 for the
/// default foreground and OSC 111 for the default background. A color set
/// on the console with OSC 4, 10 or 11 is a program's own, which a reload
/// keeps until a reset, so without one the console would not draw a saved
/// scheme.
///
/// References:
/// - ADR-1406 D9: vtium-config resets Use's colors with OSC 104, 110 and 111 after Save's reload.
/// - ADR-1406 D4: a color a program set stays through a reload until OSC 104, 110 or 111 resets it.
pub(crate) fn reset_colors() -> Vec<u8> {
    b"\x1b]104\x1b\\\x1b]110\x1b\\\x1b]111\x1b\\".to_vec()
}

/// Asks the terminal what it is, once, on a screen of `grid` cells: the
/// requests at start and the wait for their answers.
pub fn start(shared: &mut Shared, state: &mut State, grid: (usize, usize)) -> Vec<Effect> {
    if state.started {
        return Vec::new();
    }
    state.started = true;
    state.text_area_asked.push_back(grid);
    let batch = Batch::new(Asker::Start)
        .ask(Query::Version)
        .ask(Query::Font)
        .ask(Query::Graphics)
        .ask(Query::TextArea);
    let bytes = queue::send(&mut shared.askers, batch);
    vec![Effect::Write(bytes), Effect::Wait(WAIT)]
}

/// The screen is now `grid` cells: the requests at start, the first time,
/// and after that a vtium console's text area again, while no countdown
/// runs and the TUI is not leaving.
pub fn resized(shared: &mut Shared, state: &mut State, grid: (usize, usize)) -> Vec<Effect> {
    if !state.started {
        return start(shared, state, grid);
    }
    if !matches!(shared.console.live, Live::On | Live::OpsOff)
        || state.using.is_some()
        || state.leaving.is_some()
    {
        return Vec::new();
    }
    state.text_area_asked.push_back(grid);
    let batch = Batch::new(Asker::TextArea).ask(Query::TextArea);
    vec![Effect::Write(queue::send(&mut shared.askers, batch))]
}

/// A reply from the terminal, which the queue hands to whoever asked. Once
/// the TUI is leaving and the last reply due has come, it leaves.
pub fn reply(shared: &mut Shared, state: &mut State, reply: Reply) -> Vec<Effect> {
    let heard = queue::answer(&mut shared.askers, reply);
    let settled = !heard.is_empty();
    let mut out = Vec::new();
    for (asker, answer) in heard {
        match asker {
            Asker::Start => start_answer(&mut shared.console, state, answer),
            Asker::Switch => out.extend(switch_answer(shared, state, answer)),
            Asker::Leave => {
                if let Answer::Reply(Reply::Font(name)) = answer {
                    shared.console.shown_font = Some(name);
                }
            }
            Asker::TextArea => text_area_answer(state, &answer),
            // no part of the TUI asks these yet, so their replies settle
            // the queue and go no further
            Asker::Tab(_) => {}
        }
    }
    if let Some(status) = state.leaving
        && settled
        && !shared.askers.awaiting()
    {
        out.push(Effect::Exit(status));
    }
    out
}

/// What the requests at start hear back. DA1's reply settles what the
/// terminal is.
fn start_answer(console: &mut Console, state: &mut State, answer: Answer) {
    if console.live != Live::Asking {
        return;
    }
    match answer {
        Answer::Reply(Reply::Version(v)) => state.answers.version = Some(v),
        Answer::Reply(Reply::Font(f)) => state.answers.font = Some(f),
        Answer::Reply(Reply::Graphics(ok)) => state.answers.graphics |= ok,
        Answer::Reply(Reply::TextArea(px)) => state.answers.text_area = Some(px),
        Answer::Reply(Reply::Attributes) => decide(console, state),
        Answer::Unanswered(_) => {}
    }
}

/// What a question of the text area after a resize hears back: the text
/// area, kept with the grid the console held when vtium-config asked, or
/// that the console left it unanswered, which keeps the text area known
/// before.
fn text_area_answer(state: &mut State, answer: &Answer) {
    match answer {
        Answer::Reply(Reply::TextArea(pixels)) => {
            if let Some(grid) = state.text_area_asked.pop_front() {
                state.text_area = Some(TextArea {
                    pixels: *pixels,
                    grid,
                });
            }
        }
        Answer::Unanswered(Query::TextArea) => {
            state.text_area_asked.pop_front();
        }
        _ => {}
    }
}

/// Settles what the terminal is from the answers that came: a vtium
/// console that names its font, one that does not, which has
/// `allow-font-ops` off, or another terminal.
fn decide(console: &mut Console, state: &mut State) {
    let answers = std::mem::take(&mut state.answers);
    let vtium = answers
        .version
        .as_deref()
        .is_some_and(vtium_config_terminal::reply::is_vtium);
    let grid = state.text_area_asked.pop_front();
    state.text_area = answers
        .text_area
        .filter(|_| vtium)
        .zip(grid)
        .map(|(pixels, grid)| TextArea { pixels, grid });
    console.version = answers.version;
    console.graphics = answers.graphics;
    console.live = match (vtium, answers.font) {
        (true, Some(font)) => {
            console.start_font = Some(font.clone());
            console.shown_font = Some(font);
            Live::On
        }
        (true, None) => Live::OpsOff,
        (false, _) => Live::NotVtium,
    };
}

/// What the switch in flight hears back: the font the console draws now,
/// or that the console left the query unanswered. A font the console did
/// not take is marked refused, Use of it ends, and the next switch
/// goes now that none is in flight.
///
/// The switch that starts Use waits for the answer to the trial's own
/// query too, which [`using::heard`] reads: the look's font runs, the
/// console kept its font, the console predates the trial's forms, or it
/// named no font.
fn switch_answer(shared: &mut Shared, state: &mut State, answer: Answer) -> Vec<Effect> {
    let shown = match answer {
        Answer::Reply(Reply::Font(text)) if text.starts_with(queue::TRIAL) => {
            let ran = text.strip_prefix(queue::TRIAL).map(str::to_owned);
            return trial_answer(shared, state, ran);
        }
        Answer::Unanswered(Query::Trial) => return trial_answer(shared, state, None),
        Answer::Reply(Reply::Font(name)) => Some(name),
        Answer::Unanswered(Query::Font) => None,
        _ => return Vec::new(),
    };
    if state.leaving.is_none()
        && let Some(c) = state.confirming.as_mut()
    {
        // Use's switch is settled once its trial query is
        c.named = Some(shown);
        return Vec::new();
    }
    let console = &mut shared.console;
    let asked = console.in_flight.take();
    if state.leaving.is_some() {
        state.confirming = None;
        console.shown_font = shown.or(console.shown_font.take());
        return Vec::new();
    }
    if let Some(asked) = asked
        && shown.as_ref() != Some(&asked)
    {
        console.refused.insert(asked.clone());
        if console.want.as_deref() == Some(asked.as_str()) {
            console.want = shown.clone().or_else(|| console.shown_font.clone());
        }
    }
    if shown.is_some() {
        shared.console.shown_font = shown;
    }
    follow(shared, state)
}

/// What the trial's own query heard: `ran`, the text after `trial:` that
/// says which trial runs, empty for none, or `None` where the console left
/// the query unanswered. The switch that started Use is settled,
/// and the next switch goes.
fn trial_answer(shared: &mut Shared, state: &mut State, ran: Option<String>) -> Vec<Effect> {
    let Some(c) = state.confirming.take() else {
        return Vec::new();
    };
    if state.leaving.is_some() {
        return Vec::new();
    }
    let asked = shared.console.in_flight.take().unwrap_or_default();
    let named = c.named.flatten();
    if named.is_some() {
        shared.console.shown_font.clone_from(&named);
    }
    let heard = match (ran, named) {
        (None, None) => using::Heard::Silent,
        (None, Some(_)) => using::Heard::Older,
        (Some(ran), named) => match ran.split_once(':') {
            Some((size, name)) if name == asked => match c.points {
                Some(p) if size != p.to_string() => using::Heard::SizeKept(p),
                _ => using::Heard::Taken,
            },
            _ => using::Heard::Kept(named),
        },
    };
    let mut out = using::heard(shared, state, &asked, heard);
    out.extend(follow(shared, state));
    out
}

/// The end of a wait. At start it is the deadline for a terminal that does
/// not answer DA1: the TUI settles what the terminal is from the answers
/// that came, and forgets the queries, which no reply will settle now.
/// While the TUI leaves it is the end of the wait for the replies due.
/// Otherwise it is one second of Use's countdown.
pub fn timeout(shared: &mut Shared, state: &mut State) -> Vec<Effect> {
    if shared.console.live == Live::Asking {
        shared.askers.clear();
        decide(&mut shared.console, state);
    }
    match state.leaving {
        Some(status) => vec![Effect::Exit(status)],
        None => using::tick(shared, state),
    }
}

/// Sends the font the console is to draw, where no switch is outstanding:
/// one switch at a time, naming whatever is wanted when the last reply
/// came. A plain switch goes only where the console draws another font
/// and has not refused this one. A [`Pending`] switch goes whatever the
/// console draws, so Use of the font it draws, at its size or another,
/// runs as any other, and a kept look's size goes back even where its
/// font was the console's already; the switch that starts Use goes
/// as [`Effect::Trial`], with the line a macro's live run logs before the
/// bytes go, and asks after the font query whether the trial runs.
pub fn follow(shared: &mut Shared, state: &mut State) -> Vec<Effect> {
    let console = &shared.console;
    if console.live != Live::On || console.in_flight.is_some() {
        return Vec::new();
    }
    let Some(name) = console.want.clone() else {
        return Vec::new();
    };
    let pending = state.pending.take();
    if pending.is_none()
        && (console.shown_font.as_deref() == Some(name.as_str()) || console.refused.contains(&name))
    {
        return Vec::new();
    }
    let pt = osc_50(&name, pending);
    let mut batch = switch(Asker::Switch, &pt);
    if let Some(Pending::Trial(points)) = pending {
        batch = batch.ask(Query::Trial);
        state.confirming = Some(Confirming {
            points,
            named: None,
        });
        // the answers to this switch are now the Use's own
        if let Some(u) = state.using.as_mut() {
            u.sent = true;
        }
    }
    let bytes = queue::send(&mut shared.askers, batch);
    let effect = match pending {
        Some(Pending::Trial(_)) => Effect::Trial {
            command: words::use_command(&name),
            bytes,
        },
        _ => Effect::Write(bytes),
    };
    shared.console.in_flight = Some(name);
    vec![effect]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shared() -> Shared {
        vtium_config_core::fixture::padnoir::shared()
    }

    /// A vtium console that answers the questions at start with `font`.
    fn on_vtium(font: &str) -> (Shared, State) {
        let mut shared = shared();
        let mut state = State::default();
        start(&mut shared, &mut state, (80, 25));
        reply(
            &mut shared,
            &mut state,
            Reply::Version("vtium(0.1.0)".into()),
        );
        reply(&mut shared, &mut state, Reply::Font(font.into()));
        reply(&mut shared, &mut state, Reply::Attributes);
        (shared, state)
    }

    // Every switch's bytes are built here, so a font name that holds a C0
    // or C1 control, BEL and ESC among them, never reaches OSC 50 with it:
    // the control would end the sequence early, and the console would run
    // the rest as sequences of its own.
    #[test]
    fn a_switch_never_carries_a_control_character() {
        let name = "x\x07\x1b]2;owned\u{9c}\x1b\\";
        let bytes = queue::send(
            &mut Default::default(),
            switch(Asker::Switch, &osc_50(name, Some(Pending::Trial(Some(12))))),
        );
        assert_eq!(
            bytes,
            b"\x1b]50;trial:12:x]2;owned\\\x1b\\\x1b]50;?\x1b\\\x1b[c"
        );
        assert_eq!(keep(name), b"\x1b]50;keep:x]2;owned\\\x1b\\");
    }

    #[test]
    fn the_questions_at_start_go_once_and_wait_a_second() {
        let mut shared = shared();
        let mut state = State::default();
        let out = start(&mut shared, &mut state, (80, 25));
        assert_eq!(
            out,
            [
                Effect::Write(
                    b"\x1b[>q\x1b]50;?\x1b\\\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[14t\x1b[c"
                        .to_vec()
                ),
                Effect::Wait(WAIT)
            ]
        );
        assert!(start(&mut shared, &mut state, (80, 25)).is_empty());
    }

    #[test]
    fn the_answers_at_start_settle_what_the_terminal_is() {
        let (shared, _) = on_vtium("unifont");
        assert_eq!(shared.console.live, Live::On);
        assert_eq!(shared.console.start_font.as_deref(), Some("unifont"));
        // a vtium console with allow-font-ops off answers XTVERSION and DA1
        let mut shared = super::tests::shared();
        let mut state = State::default();
        start(&mut shared, &mut state, (80, 25));
        reply(
            &mut shared,
            &mut state,
            Reply::Version("vtium(0.1.0)".into()),
        );
        reply(&mut shared, &mut state, Reply::Attributes);
        assert_eq!(shared.console.live, Live::OpsOff);
        assert!(!shared.askers.awaiting());
        // another terminal answers DA1 alone
        let mut shared = super::tests::shared();
        let mut state = State::default();
        start(&mut shared, &mut state, (80, 25));
        reply(&mut shared, &mut state, Reply::Attributes);
        assert_eq!(shared.console.live, Live::NotVtium);
        // a terminal that answers nothing is settled by the deadline
        let mut shared = super::tests::shared();
        let mut state = State::default();
        start(&mut shared, &mut state, (80, 25));
        assert!(timeout(&mut shared, &mut state).is_empty());
        assert_eq!(shared.console.live, Live::NotVtium);
        assert!(!shared.askers.awaiting());
    }

    #[test]
    fn one_switch_is_outstanding_at_a_time() {
        let (mut shared, mut state) = on_vtium("unifont");
        shared.console.want = Some("tiny5".into());
        let out = follow(&mut shared, &mut state);
        assert_eq!(
            out,
            [Effect::Write(
                b"\x1b]50;tiny5\x1b\\\x1b]50;?\x1b\\\x1b[c".to_vec()
            )]
        );
        shared.console.want = Some("proof".into());
        assert!(
            follow(&mut shared, &mut state).is_empty(),
            "tiny5's switch is in flight"
        );
        // the answer to tiny5's switch sends the font wanted since
        let out = reply(&mut shared, &mut state, Reply::Font("tiny5".into()));
        assert_eq!(
            out,
            [Effect::Write(
                b"\x1b]50;proof\x1b\\\x1b]50;?\x1b\\\x1b[c".to_vec()
            )]
        );
        assert_eq!(shared.console.shown_font.as_deref(), Some("tiny5"));
    }

    #[test]
    fn a_reply_naming_another_font_is_the_console_s_refusal() {
        let (mut shared, mut state) = on_vtium("unifont");
        shared.console.want = Some("tiny5".into());
        follow(&mut shared, &mut state);
        reply(&mut shared, &mut state, Reply::Font("unifont".into()));
        assert!(shared.console.refused.contains("tiny5"));
        assert_eq!(shared.console.want.as_deref(), Some("unifont"));
        // a refused font is not sent again
        reply(&mut shared, &mut state, Reply::Attributes);
        shared.console.want = Some("tiny5".into());
        assert!(follow(&mut shared, &mut state).is_empty());
    }

    /// A vtium console's text area comes with the requests at start, and
    /// vtium-config asks again after a resize, so a display that came or
    /// went changes the grid a picture counts. Another terminal's text
    /// area is its window's, which vtium-config does not keep.
    #[test]
    fn the_text_area_comes_at_start_and_again_after_a_resize() {
        let start_on = |version: &str| {
            let mut shared = shared();
            let mut state = State::default();
            start(&mut shared, &mut state, (80, 25));
            for answer in [
                Reply::Version(version.into()),
                Reply::Font("unifont".into()),
                Reply::TextArea((640, 400)),
                Reply::Attributes,
            ] {
                reply(&mut shared, &mut state, answer);
            }
            (shared, state)
        };
        let (mut other, mut other_state) = start_on("xterm(390)");
        assert_eq!(other_state.text_area, None);
        assert!(
            resized(&mut other, &mut other_state, (100, 30)).is_empty(),
            "another terminal is not asked again"
        );
        let area = |pixels, grid| Some(TextArea { pixels, grid });
        let (mut shared, mut state) = start_on("vtium(test)");
        assert_eq!(state.text_area, area((640, 400), (80, 25)));
        let asked = resized(&mut shared, &mut state, (100, 30));
        assert_eq!(asked, [Effect::Write(b"\x1b[14t\x1b[c".to_vec())]);
        reply(&mut shared, &mut state, Reply::TextArea((800, 480)));
        reply(&mut shared, &mut state, Reply::Attributes);
        assert_eq!(state.text_area, area((800, 480), (100, 30)));
        assert!(!shared.askers.awaiting());
        // a console that leaves the question unanswered keeps the last
        resized(&mut shared, &mut state, (90, 30));
        reply(&mut shared, &mut state, Reply::Attributes);
        assert_eq!(state.text_area, area((800, 480), (100, 30)));
    }
}
