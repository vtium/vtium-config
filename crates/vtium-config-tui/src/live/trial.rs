//! The live trial: the console shows a font, or a look's font set, for ten
//! seconds. `k` keeps it for the session, and any other key, a click, or
//! the countdown's end puts back the font the console showed before. The
//! trial is a preview: it changes nothing in the document.
//!
//! A tab answers `t` with the font set or the look its highlight is on
//! ([`Change::Try`](vtium_config_core::ui::Change::Try) and
//! [`Change::TryLook`](vtium_config_core::ui::Change::TryLook)), and update
//! hands it here. Where the terminal cannot switch its font, the message
//! line says why and nothing is sent. While a macro plays on a scratch
//! copy, the message line says which font set or look the trial would
//! try, and nothing is sent either. During a live run, the switch goes as
//! an effect of its own, which the loop logs before the bytes go; where
//! the run cannot log it, the bytes do not go, and [`unlogged`] ends the
//! trial with the console as it was.
//!
//! References:
//! - ADR-1201 D4, "The live trial, on a key": `t`, the countdown of ten
//!   one-second waits, `k`, and any other key putting the font back and
//!   doing nothing else.
//! - ADR-1403 D11, "One flow for every change": the live trial is a
//!   preview, never a change.
//! - ADR-1208 D5, "A macro plays on a scratch copy by default": Try live
//!   shows the font set or look it would try, and does not act.
//! - ADR-1208 D5, "A live run says what it does": Try live's switch is
//!   logged before it goes, and one that cannot be logged does not go.

use std::time::Duration;

use vtium_config_core::ui::{Asker, Effect, Shared};
use vtium_config_widgets::keys::Key;

use super::{State, follow, words};

/// How many one-second waits the countdown takes.
pub const TICKS: u8 = 10;

/// One second of the countdown.
pub const TICK: Duration = Duration::from_secs(1);

/// A trial that counts down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trial {
    /// The font the console tries: a font set's name, a built-in font's,
    /// or a font file's path.
    pub font: String,
    /// What the countdown names: the font, or the look and its font set.
    pub what: String,
    /// The font the console showed before, which the trial puts back.
    pub before: String,
    /// The seconds left.
    pub left: u8,
}

/// What a key does while a trial counts down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Keyed {
    /// `k` kept the font for the session.
    Kept,
    /// The key put the font back and does nothing else; the effects send
    /// the switch back.
    PutBack(Vec<Effect>),
    /// Ctrl+C quits, and leaving gives the console its start font back.
    Quit,
}

/// `t` on the font `font`: switches the console to it and starts the
/// countdown, where the console can be switched.
pub fn try_font(shared: &mut Shared, state: &mut State, font: String) -> Vec<Effect> {
    let what = words::trial_of(&font, None);
    begin(shared, state, font, what)
}

/// `t` on the look `look`: tries its font set, or the font vtium.conf
/// names where the look names none. The look's size, color scheme and
/// vtlook take effect when vtium starts with them.
pub fn try_look(shared: &mut Shared, state: &mut State, look: &str) -> Vec<Effect> {
    if let Some(off) = words::off(shared.console.live) {
        shared.message = Some(off);
        return Vec::new();
    }
    let text = shared.document().text();
    let flow = vtium_config_core::flowmodel::build(text, &shared.present, None);
    let font = flow
        .looks
        .iter()
        .find(|l| l.name == look)
        .map(|l| l.frit.clone())
        .filter(|f| !f.is_empty())
        .or_else(|| vtium_settings::setting(text, "font-name"));
    let Some(font) = font else {
        shared.message = Some(words::look_has_no_font(look));
        return Vec::new();
    };
    let what = words::trial_of(&font, Some(look));
    begin(shared, state, font, what)
}

/// Starts the trial of `font`, named `what` on the countdown. While a
/// macro plays on a scratch copy, the message line says what the trial
/// would try, and nothing goes to the console.
fn begin(shared: &mut Shared, state: &mut State, font: String, what: String) -> Vec<Effect> {
    if let Some(off) = words::off(shared.console.live) {
        shared.message = Some(off);
        return Vec::new();
    }
    if state.scratch {
        shared.message = Some(words::scratch_trial(&what));
        return Vec::new();
    }
    if shared.console.refused.contains(&font) {
        shared.message = Some(words::refused(&font));
        return Vec::new();
    }
    let console = &shared.console;
    let before = console
        .want
        .clone()
        .or_else(|| console.shown_font.clone())
        .unwrap_or_default();
    if before == font {
        shared.message = Some(words::already(&font));
        return Vec::new();
    }
    // the trial's sheet counts down, so the message line stays clear
    shared.message = None;
    shared.console.want = Some(font.clone());
    state.trial = Some(Trial {
        font,
        what,
        before,
        left: TICKS,
    });
    let mut out = follow(shared, state);
    out.push(Effect::Wait(TICK));
    out
}

/// A key while the trial counts down.
pub fn key(shared: &mut Shared, state: &mut State, key: &Key) -> Keyed {
    if *key == Key::char('k') {
        if let Some(t) = state.trial.take() {
            shared.message = Some(words::kept(&t.font));
        }
        return Keyed::Kept;
    }
    if *key == Key::ctrl('c') {
        return Keyed::Quit;
    }
    Keyed::PutBack(put_back(shared, state))
}

/// Ends the trial and gives the console the font it showed before. While
/// the trial's own switch is in flight, the switch back goes once the
/// console answers it.
pub fn put_back(shared: &mut Shared, state: &mut State) -> Vec<Effect> {
    let Some(t) = state.trial.take() else {
        return Vec::new();
    };
    shared.message = Some(words::put_back(&t.before));
    shared.console.want = Some(t.before);
    follow(shared, state)
}

/// The trial's switch did not go to the console: a macro's live run could
/// not log it, for the reason `why`. The trial ends with the console as it
/// was, and the queries sent with the switch are forgotten, since no reply
/// to them will come.
pub fn unlogged(shared: &mut Shared, state: &mut State, why: String) {
    let console = &mut shared.console;
    if let Some(t) = state.trial.take() {
        console.want = Some(t.before);
    }
    console.in_flight = None;
    shared.askers.forget(Asker::Switch);
    shared.message = Some(vtium_config_core::ui::Message {
        line: why,
        more: None,
    });
}

/// One second of the countdown: the next wait, or at its end, the font
/// put back.
pub fn tick(shared: &mut Shared, state: &mut State) -> Vec<Effect> {
    let Some(t) = state.trial.as_mut() else {
        return Vec::new();
    };
    t.left = t.left.saturating_sub(1);
    if t.left == 0 {
        return put_back(shared, state);
    }
    vec![Effect::Wait(TICK)]
}

#[cfg(test)]
#[expect(clippy::expect_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;
    use vtium_config_core::ui::Live;
    use vtium_config_widgets::keys::Reply;

    /// A vtium console that answered the questions at start with
    /// `unifont`, with a trial of the look `big` to hand.
    fn on_vtium() -> (Shared, State) {
        let mut shared = vtium_config_core::fixture::padnoir::shared();
        let mut state = State::default();
        super::super::start(&mut shared, &mut state, (80, 25));
        for answer in [
            Reply::Version("vtium(0.1.0)".into()),
            Reply::Font("unifont".into()),
            Reply::Attributes,
        ] {
            super::super::reply(&mut shared, &mut state, answer);
        }
        assert_eq!(shared.console.live, Live::On);
        (shared, state)
    }

    /// While a macro plays on a scratch copy, `t` says what it would try
    /// and sends nothing, so the console keeps its font.
    #[test]
    fn a_trial_on_a_scratch_copy_says_what_it_would_try_and_sends_nothing() {
        let (mut shared, mut state) = on_vtium();
        state.scratch = true;
        assert_eq!(try_font(&mut shared, &mut state, "tiny5".into()), []);
        assert_eq!(state.trial, None);
        assert_eq!(shared.console.want, None);
        assert_eq!(
            shared.message.take().map(|m| m.line).as_deref(),
            Some("Try live would try tiny5, but a scratch copy changes nothing.")
        );
        // a look names its font set, which it would try
        let look =
            vtium_config_core::flowmodel::build(shared.document().text(), &shared.present, None)
                .looks
                .into_iter()
                .find(|l| !l.frit.is_empty())
                .expect("a look that names a font set");
        assert_eq!(try_look(&mut shared, &mut state, &look.name), []);
        assert_eq!(state.trial, None);
        assert_eq!(
            shared.message.take().map(|m| m.line),
            Some(format!(
                "Try live would try {} ({}), but a scratch copy changes nothing.",
                look.name, look.frit
            ))
        );
        // off the scratch copy, the same key tries the font
        state.scratch = false;
        assert!(!try_font(&mut shared, &mut state, "tiny5".into()).is_empty());
        assert!(state.trial.is_some());
    }
}
