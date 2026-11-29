//! The live trial: the console shows a font, or a look's font set at the
//! look's size, for ten seconds. `k` keeps it for the session, and any
//! other key, a click, or the countdown's end puts back the font and the
//! size the console showed before. The trial is a preview: it changes
//! nothing in the document.
//!
//! The countdown starts only once the console's answer shows that the
//! trial runs, with the font tried and, where the trial sets a size, at
//! that size ([`heard`]). Until then the sheet says that vtium-config asks
//! the console. Where the answer shows no trial, the message line says
//! what happened instead: the console kept its font, which it names; the
//! console cannot draw the font at the look's size; the console runs a
//! vtium older than the trial's forms, which leaves the trial's query
//! unanswered; or the console gave no answer within the countdown's first
//! second.
//!
//! A tab answers `t` with the font set or the look its highlight is on
//! ([`Change::Try`](vtium_config_core::ui::Change::Try) and
//! [`Change::TryLook`](vtium_config_core::ui::Change::TryLook)), and update
//! hands it here. A trial always goes to the console, whatever the
//! console draws now. Two things stop it. One is a problem of the
//! configuration, judged as Save judges it ([`guard`]),
//! which the message line says in that problem's words. The other is the
//! console's own limits: this terminal is not a vtium console, the
//! console has `allow-font-ops` off, or a macro plays on a scratch copy,
//! where the message line says which font set or look the trial would
//! try. During a live run, the switch goes as an effect of its own, which
//! the loop logs before the bytes go; where the run cannot log it, the
//! bytes do not go, and [`unlogged`] ends the trial with the console as
//! it was.
//!
//! The switch names the font in the trial's own form of OSC 50,
//! `trial:SIZE:NAME`, so the console remembers the size it drew before and
//! lets the font set's helper open the trusted fonts the document
//! activates, and then asks `trial:?`, which the console answers with the
//! trial that runs. `k` sends `keep:NAME`, and the switch back
//! `back:NAME`.
//!
//! References:
//! - ADR-1201 D4, "The live trial, on a key": `t`, the countdown of ten
//!   one-second waits, `k`, and any other key putting the font back and
//!   doing nothing else.
//! - ADR-1201 D4, its note of 2026-11-28: a trial always goes, refused only by a problem of the configuration or the console's own limits, and sends the font and the size.
//! - ADR-1206 D2, "Every batch of queries ends with DA1": DA1's reply settles the trial's query as unanswered, which tells an older console.
//! - ADR-1403 D11, "One flow for every change": the live trial is a
//!   preview, never a change.
//! - ADR-1208 D5, "A macro plays on a scratch copy by default": Try live
//!   shows the font set or look it would try, and does not act.
//! - ADR-1208 D5, "A live run says what it does": Try live's switch is
//!   logged before it goes, and one that cannot be logged does not go.

use std::time::Duration;

use vtium_config_core::ui::{Asker, Effect, Shared};
use vtium_config_widgets::keys::Key;

use super::guard::{self, Tried};
use super::{Pending, State, follow, keep, words};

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
    /// Whether the console's answer showed that the trial runs, which
    /// starts the countdown.
    pub answered: bool,
}

/// What the console's answers to the switch that starts a trial showed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// The trial runs, with the font tried and at the size asked for.
    Taken,
    /// No trial runs: the console kept its font, the one it named.
    Kept(Option<String>),
    /// The trial runs with the font, but the console kept its size where
    /// the trial asked for this size in points.
    SizeKept(u32),
    /// The console left the trial's query unanswered while it named its
    /// font: a vtium older than the trial's forms.
    Older,
    /// The console named no font.
    Silent,
}

/// What a key does while a trial counts down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Keyed {
    /// `k` kept the font for the session; the effects tell the console.
    Kept(Vec<Effect>),
    /// The key put the font back and does nothing else; the effects send
    /// the switch back.
    PutBack(Vec<Effect>),
    /// Ctrl+C quits, and leaving gives the console its start font back.
    Quit,
}

/// `t` on the font `font`: switches the console to it at the size it
/// draws and starts the countdown, where the console can be switched and
/// the configuration can draw the font.
pub fn try_font(shared: &mut Shared, state: &mut State, font: String) -> Vec<Effect> {
    let what = words::trial_of(&font, None);
    let set = shared
        .document()
        .content()
        .font_sets
        .kept
        .contains_key(&font)
        || shared.document().installed().frits.contains_key(&font);
    let refusal = set
        .then(|| guard::refusal(shared, Tried::FontSet(&font)))
        .flatten();
    begin(shared, state, (font, what, None), refusal)
}

/// `t` on the look `look`: tries its font set, or the font vtium.conf
/// names where the look names none, or else the font the console draws,
/// at the look's size, or vtium.conf's where the look sets none. The
/// look's color scheme and vtlook take effect when vtium starts with
/// them.
pub fn try_look(shared: &mut Shared, state: &mut State, look: &str) -> Vec<Effect> {
    if let Some(off) = words::off(shared.console.live) {
        shared.message = Some(off);
        return Vec::new();
    }
    let text = shared.document().text();
    let flow = vtium_config_core::flowmodel::build(text, &shared.present, None);
    let found = flow.looks.iter().find(|l| l.name == look);
    let font = found
        .map(|l| l.frit.clone())
        .filter(|f| !f.is_empty())
        .or_else(|| vtium_settings::setting(text, "font-name"))
        .or_else(|| shared.console.shown_font.clone());
    // a vtium console that switches its font always names the font it
    // draws, so this holds once Try live is on
    let Some(font) = font else {
        return Vec::new();
    };
    let points = found
        .map(|l| l.points)
        .filter(|&p| p != 0)
        .or_else(|| vtium_settings::setting(text, "font-size").and_then(|v| v.trim().parse().ok()));
    let what = words::trial_of(&font, Some(look));
    let refusal = guard::refusal(shared, Tried::Look { look, set: &font });
    begin(
        shared,
        state,
        (font, what, Some(points.unwrap_or(0))),
        refusal,
    )
}

/// Starts the trial of `font` at `points`, named `what` on the countdown,
/// unless `refusal`, a problem of the configuration, stops it. While a
/// macro plays on a scratch copy, the message line says what the trial
/// would try, and nothing goes to the console.
fn begin(
    shared: &mut Shared,
    state: &mut State,
    (font, what, points): (String, String, Option<u32>),
    refusal: Option<vtium_config_core::ui::Message>,
) -> Vec<Effect> {
    if let Some(off) = words::off(shared.console.live) {
        shared.message = Some(off);
        return Vec::new();
    }
    if state.scratch {
        shared.message = Some(words::scratch_trial(&what));
        return Vec::new();
    }
    if let Some(refusal) = refusal {
        shared.message = Some(refusal);
        return Vec::new();
    }
    let console = &mut shared.console;
    let before = console
        .want
        .clone()
        .or_else(|| console.shown_font.clone())
        .unwrap_or_default();
    // the trial asks the console again, which says afresh whether it
    // takes the font
    console.refused.remove(&font);
    // the trial's sheet counts down, so the message line stays clear
    shared.message = None;
    shared.console.want = Some(font.clone());
    state.pending = Some(Pending::Trial(points));
    state.trial = Some(Trial {
        font,
        what,
        before,
        left: TICKS,
        answered: false,
    });
    // the wait is the console's time to answer, and the countdown starts
    // once it does
    let mut out = follow(shared, state);
    out.push(Effect::Wait(TICK));
    out
}

/// What the console's answers to the switch that starts the trial of
/// `asked` showed, `heard`. A trial the console runs starts its countdown;
/// otherwise the trial ends, and the message line says what happened. A
/// trial put back while its switch was in flight is already over, and
/// only the console's state is kept.
pub fn heard(shared: &mut Shared, state: &mut State, asked: &str, heard: Heard) -> Vec<Effect> {
    let console = &mut shared.console;
    if let Heard::Kept(_) = heard {
        console.refused.insert(asked.to_owned());
    }
    let Some(t) = state.trial.as_mut().filter(|t| t.font == asked) else {
        return Vec::new();
    };
    if heard == Heard::Taken {
        t.answered = true;
        t.left = TICKS;
        return vec![Effect::Wait(TICK)];
    }
    let before = t.before.clone();
    state.trial = None;
    let shown = console.shown_font.clone();
    let (message, want) = match heard {
        Heard::Kept(kept) => {
            let kept = kept.or_else(|| shown.clone()).unwrap_or_default();
            (words::kept_its_font(&kept, asked), shown)
        }
        Heard::SizeKept(points) => {
            // the console tries the font, and back: ends that trial
            state.pending = Some(Pending::Back);
            (words::size_kept(asked, points), Some(before))
        }
        Heard::Older => {
            state.pending = None;
            (words::older_console(), shown)
        }
        Heard::Silent | Heard::Taken => {
            state.pending = None;
            (words::no_answer(), shown)
        }
    };
    shared.message = Some(message);
    if want.is_some() {
        shared.console.want = want;
    }
    Vec::new()
}

/// A key while the trial counts down.
pub fn key(shared: &mut Shared, state: &mut State, key: &Key) -> Keyed {
    if *key == Key::char('k') {
        let mut out = Vec::new();
        // until the console's answer shows the trial runs, there is
        // nothing to keep yet
        if state.trial.as_ref().is_some_and(|t| !t.answered) {
            return Keyed::Kept(out);
        }
        if let Some(t) = state.trial.take() {
            shared.message = Some(words::kept(&t.font));
            state.kept = true;
            // a trial whose switch has not gone yet goes as a plain one
            if matches!(state.pending, Some(Pending::Trial(_))) {
                state.pending = None;
            } else {
                out.push(Effect::Write(keep(&t.font)));
            }
        }
        return Keyed::Kept(out);
    }
    if *key == Key::ctrl('c') {
        return Keyed::Quit;
    }
    Keyed::PutBack(put_back(shared, state))
}

/// Ends the trial and gives the console the font and the size it showed
/// before. While the trial's own switch is in flight, the switch back goes
/// once the console answers it, and a trial whose switch has not gone yet
/// sends nothing.
pub fn put_back(shared: &mut Shared, state: &mut State) -> Vec<Effect> {
    let Some(t) = state.trial.take() else {
        return Vec::new();
    };
    shared.message = Some(words::put_back(&t.before));
    shared.console.want = Some(t.before);
    state.pending = match state.pending {
        Some(Pending::Trial(_)) => None,
        _ => Some(Pending::Back),
    };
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
    state.pending = None;
    state.confirming = None;
    console.in_flight = None;
    shared.askers.forget(Asker::Switch);
    shared.message = Some(vtium_config_core::ui::Message {
        line: why,
        more: None,
    });
}

/// One second of the countdown: the next wait, or at its end, the font
/// put back. Before the console's answer showed the trial runs, it is the
/// end of the wait for that answer: the trial ends, and the queries sent
/// with its switch are forgotten, since no reply to them is awaited now.
pub fn tick(shared: &mut Shared, state: &mut State) -> Vec<Effect> {
    let Some(t) = state.trial.as_mut() else {
        return Vec::new();
    };
    if !t.answered {
        let console = &mut shared.console;
        if let Some(t) = state.trial.take() {
            console.want = Some(t.before);
        }
        state.pending = None;
        state.confirming = None;
        console.in_flight = None;
        shared.askers.forget(Asker::Switch);
        shared.message = Some(words::no_answer());
        return Vec::new();
    }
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

    /// A vtium console that answered the questions at start with `font`.
    fn showing(font: &str) -> (Shared, State) {
        let mut shared = vtium_config_core::fixture::padnoir::shared();
        let mut state = State::default();
        super::super::start(&mut shared, &mut state, (80, 25));
        for answer in [
            Reply::Version("vtium(0.1.0)".into()),
            Reply::Font(font.into()),
            Reply::Attributes,
        ] {
            super::super::reply(&mut shared, &mut state, answer);
        }
        (shared, state)
    }

    /// The trial's switch to `pt`, then its two queries, with the line a
    /// macro's live run logs.
    fn trial_switch(pt: &str, font: &str) -> Effect {
        Effect::Trial {
            command: words::trial_command(font),
            bytes: format!("\x1b]50;{pt}\x1b\\\x1b]50;?\x1b\\\x1b]50;trial:?\x1b\\\x1b[c")
                .into_bytes(),
        }
    }

    /// The console's answers to a trial of `font` at `size` that it runs.
    fn took(shared: &mut Shared, state: &mut State, font: &str, size: &str) -> Vec<Effect> {
        let mut out = super::super::reply(shared, state, Reply::Font(font.into()));
        out.extend(super::super::reply(
            shared,
            state,
            Reply::Font(format!("trial:{size}:{font}")),
        ));
        out.extend(super::super::reply(shared, state, Reply::Attributes));
        out
    }

    // A trial of the font set the console draws goes to the console and
    // counts down as any other: the look big, which draws proof at 11 pt,
    // while the console draws proof at the size it draws now, and then
    // proof alone, exactly what the console draws.
    //
    // References:
    // - ADR-1201 D4, its note of 2026-11-28: a trial always goes, whatever the console draws.
    #[test]
    fn a_trial_of_what_the_console_draws_sends_and_counts_down() {
        let (mut shared, mut state) = showing("proof");
        assert_eq!(
            try_look(&mut shared, &mut state, "big"),
            [trial_switch("trial:11:proof", "proof"), Effect::Wait(TICK)],
            "{:?}",
            shared.message
        );
        assert_eq!(state.trial.as_ref().map(|t| t.answered), Some(false));
        assert_eq!(
            took(&mut shared, &mut state, "proof", "11"),
            [Effect::Wait(TICK)]
        );
        assert_eq!(state.trial.as_ref().map(|t| t.left), Some(TICKS));
        assert_eq!(tick(&mut shared, &mut state), [Effect::Wait(TICK)]);
        assert_eq!(state.trial.as_ref().map(|t| t.left), Some(TICKS - 1));
        // the switch back names proof, which the console draws again
        assert_eq!(
            put_back(&mut shared, &mut state),
            [Effect::Write(
                b"\x1b]50;back:proof\x1b\\\x1b]50;?\x1b\\\x1b[c".to_vec()
            )]
        );
        super::super::reply(&mut shared, &mut state, Reply::Font("proof".into()));
        super::super::reply(&mut shared, &mut state, Reply::Attributes);
        // exactly what the console draws: the font set at its size
        assert_eq!(
            try_font(&mut shared, &mut state, "proof".into()),
            [trial_switch("trial::proof", "proof"), Effect::Wait(TICK)],
            "{:?}",
            shared.message
        );
        took(&mut shared, &mut state, "proof", "16");
        assert_eq!(state.trial.as_ref().map(|t| t.left), Some(TICKS));
        assert_eq!(tick(&mut shared, &mut state), [Effect::Wait(TICK)]);
    }

    // A look whose font the document does not activate is refused, worded
    // as that problem. Once the document activates the trusted font, the
    // trial goes before the document is saved, since the console's font
    // helper may open it while the trial runs.
    //
    // References:
    // - ADR-1201 D4, its note of 2026-11-28: a trial is refused only by a problem of the configuration.
    // - ADR-1205 D4, its note of 2026-11-28: a trial may draw trusted fonts the batch does not list yet.
    #[test]
    fn a_look_whose_fonts_the_document_does_not_activate_says_so_until_it_does() {
        use vtium_config_core::document::{Change, Edit};
        let (mut shared, mut state) = showing("unifont");
        let terminus = "/usr/share/fonts/misc/ter-u16n.otb";
        let text = format!(
            "{}[look strike]\nfont-name = {terminus}\nfont-size = 12\n",
            shared.document().text()
        );
        shared
            .change(Change::new("a look".to_owned(), Edit::Text(text)))
            .expect("the look");
        assert_eq!(try_look(&mut shared, &mut state, "strike"), []);
        assert_eq!(
            shared.message,
            Some(words::fonts_not_active(words::Tried::Look("strike"), 1))
        );
        assert_eq!(state.trial, None);
        shared
            .change(Change::new(
                "activate".to_owned(),
                Edit::Active {
                    path: terminus.into(),
                    change: Some(vtium_config_core::batch::Change::Activate),
                },
            ))
            .expect("the activation");
        assert_eq!(
            try_look(&mut shared, &mut state, "strike"),
            [
                trial_switch(&format!("trial:12:{terminus}"), terminus),
                Effect::Wait(TICK)
            ],
            "{:?}",
            shared.message
        );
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
