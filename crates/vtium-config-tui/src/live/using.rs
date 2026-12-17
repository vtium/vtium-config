//! Use: `u` asks vtium for the trial of a look in the person's own
//! session, and vtium's banner on the console confirms it.
//!
//! The request is OSC 50's trial form, which carries the look's section
//! of the open configuration, written to the terminal vtium-config runs
//! in, so Use needs no sudo. vtium draws the whole look at once, its font
//! set at its size, its color scheme and its effect, shows its banner
//! across the top of the display group's displays, and counts down. `k`
//! on a keyboard of that display group keeps the look until the person
//! logs out of the VT. Any other key puts the console back at once, and
//! so does the end of the countdown. vtium-config draws no countdown and
//! asks no question of its own: while the trial runs, the message row
//! says that vtium's banner asks.
//!
//! Use runs the code that `vtium-config look use` runs too
//! ([`vtium_config_core::using`]): [`using::ask`](vtium_config_core::using::ask)
//! judges the look, makes the request and gives the look to the console's
//! display group as one change, [`Trying::hear`] reads each answer to the
//! trial's query, and [`using::end`](vtium_config_core::using::end) takes
//! the change back unless the person kept the look, and says how the
//! trial went. vtium never sends the trial's outcome unasked, so
//! vtium-config asks with `trial:?` after the request and again every
//! [`POLL`] while vtium answers that the trial runs ([`heard`]). While the
//! trial runs, vtium reads the keys itself, so a key that still reaches
//! vtium-config does nothing, apart from Ctrl+C, which stops vtium-config:
//! the trial goes on in vtium's banner, and the draft keeps the change.
//!
//! The Looks tab answers `u` with the look its highlight is on, or the
//! look whose card is open ([`Change::Use`](vtium_config_core::ui::Change::Use)),
//! and update hands it here. Before the shared code judges the look, the
//! terminal can stop Use: one that is not a vtium console, or a macro
//! that plays on a scratch copy, where the message line says which look
//! Use would apply. allow-font-ops stops no trial, because a trial lasts
//! only once a person at the machine keeps it. During a live run, the
//! request goes as an effect of its own, which the loop logs before the
//! bytes go; where the run cannot log it, the bytes do not go, and
//! [`unlogged`] takes the change back.
//!
//! References:
//! - The UI spec's rules on every screen, rule 4 (docs/design-notes/vtium-config/ui-spec/every-screen.md): Use asks through the terminal with no sudo, vtium's banner confirms it, and the configuration records the look as one change that is not saved.
//! - The UI spec's rules on every screen, rule 5: vtium counts the one trial, reports its outcome only when asked, and vtium-config takes its change back when the trial goes back or times out.
//! - The UI spec's rules on every screen, rule 9: the TUI's `u` and `vtium-config look use` run the same code.
//! - The UI spec's rules on every screen, rule 10: Ctrl+C stops vtium-config while a trial runs, and the draft keeps the change.
//! - ADR-1206 D2, "Every batch of queries ends with DA1": DA1's reply settles the trial's query as unanswered, which tells an older console.
//! - ADR-1208 D5, "A macro plays on a scratch copy by default": Use says the look it would apply, and does not act.
//! - ADR-1208 D5, "A live run says what it does": Use's request is logged before it goes, and one that cannot be logged does not go.

use vtium_config_core::ui::{Asker, Effect, Live, Query, Shared};
use vtium_config_core::using::{self, Ended, Heard};
use vtium_term::TrialOutcome;

use super::queue::{self, Batch};
use super::{State, words};

// The trial's state, its pace and the console's display group, which
// vtium-config-core's Use holds, at the paths they had here.
pub use vtium_config_core::using::{POLL, Trying, console_head};

/// `u` on the look `look`: asks vtium for the trial of the look, gives the
/// look to the console's display group as one change, and asks how the
/// trial goes.
pub fn use_look(shared: &mut Shared, state: &mut State, look: &str) -> Vec<Effect> {
    if let Some(off) = words::off(shared.console.live) {
        shared.message = Some(off);
        return Vec::new();
    }
    if state.trying.is_some() {
        return Vec::new();
    }
    if state.scratch {
        shared.message = Some(words::scratch_use(look));
        return Vec::new();
    }
    let request = match using::ask(shared, look) {
        Ok((trying, request)) => {
            state.trying = Some(trying);
            request
        }
        Err(why) => {
            shared.message = Some(why);
            return Vec::new();
        }
    };
    shared.message = Some(words::trying(look));
    let batch = Batch::new(Asker::Switch).write(&request).ask(Query::Trial);
    vec![Effect::Trial {
        command: words::use_command(look),
        bytes: queue::send(&mut shared.askers, batch),
    }]
}

/// The end of a wait while a trial runs: asks vtium again how it goes.
pub fn poll(shared: &mut Shared, state: &State) -> Vec<Effect> {
    if state.trying.is_none() {
        return Vec::new();
    }
    let batch = Batch::new(Asker::Switch).ask(Query::Trial);
    vec![Effect::Write(queue::send(&mut shared.askers, batch))]
}

/// What vtium answered to the trial's query: `ran`, the text after
/// `trial:`, or `None` where the console left the query unanswered. While
/// the trial runs, vtium-config asks again after [`POLL`]. Once vtium
/// reports how it went, Use ends ([`using::end`]).
pub fn heard(shared: &mut Shared, state: &mut State, ran: Option<&str>) -> Vec<Effect> {
    let Some(t) = state.trying.as_mut() else {
        return Vec::new();
    };
    let ended = match t.hear(ran) {
        Heard::Again => return vec![Effect::Wait(POLL)],
        Heard::Ended(ended) => ended,
    };
    if let Some(t) = state.trying.take() {
        using::end(shared, &t, ended);
    }
    // the console now draws the kept look's font, which the screen below
    // the minimum size compares with the start font
    if ended == Ended::Reported(TrialOutcome::Kept) && shared.console.live == Live::On {
        let batch = Batch::new(Asker::Switch).ask(Query::Font);
        return vec![Effect::Write(queue::send(&mut shared.askers, batch))];
    }
    Vec::new()
}

/// Use's request did not go to the console: a macro's live run could not
/// log it, for the reason `why`. Use ends, its change goes back, and the
/// query sent with the request is forgotten, since no reply to it will
/// come.
pub fn unlogged(shared: &mut Shared, state: &mut State, why: String) {
    if let Some(t) = state.trying.take() {
        using::take_back(shared, &t);
    }
    shared.askers.forget(Asker::Switch);
    shared.message = Some(vtium_config_core::ui::Message {
        line: why,
        more: None,
    });
}

#[cfg(test)]
#[expect(clippy::expect_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;
    use vtium_config_widgets::keys::Reply;

    /// A vtium console that answered the questions at start with `font`,
    /// in a session of the display group desk, as `VTIUM_HEAD` names it.
    fn showing(font: &str) -> (Shared, State) {
        let mut shared = vtium_config_core::fixture::padnoir::shared();
        shared.machine.head = Some("desk".to_owned());
        let mut state = State::default();
        super::super::start(&mut shared, &mut state, (80, 25));
        for answer in [
            Reply::Version("vtium(0.1.0)".into()),
            Reply::Font(font.into()),
            Reply::Attributes,
        ] {
            super::super::reply(&mut shared, &mut state, answer);
        }
        assert_eq!(shared.console.live, Live::On);
        (shared, state)
    }

    /// The bytes of Use's request for the look `look` of `shared`'s
    /// document as it was before `u`, `text`, with the trial's query.
    fn request(text: &str, look: &str) -> Vec<u8> {
        let mut bytes = vtium_config_core::using::request(text, look).expect("the request");
        bytes.extend_from_slice(b"\x1b]50;trial:?\x1b\\\x1b[c");
        bytes
    }

    /// vtium's answers to the trial's query: `outcome` for the look
    /// `look`, then DA1's. Where no query waits for its answer, the wait
    /// before the next one ends first, so vtium-config asks again.
    fn answer(shared: &mut Shared, state: &mut State, outcome: &str, look: &str) -> Vec<Effect> {
        if !shared.askers.awaiting() {
            assert!(!poll(shared, state).is_empty(), "Use asks again");
        }
        let mut out = super::super::reply(
            shared,
            state,
            Reply::Font(format!("trial:{outcome}:{look}")),
        );
        out.extend(super::super::reply(shared, state, Reply::Attributes));
        out
    }

    // u asks vtium for the trial of the look through the terminal, makes
    // the change at once, and asks again every POLL while the trial runs.
    // Once vtium reports that the person kept the look, the change stays
    // and the message row names it.
    //
    // References:
    // - The UI spec's rules on every screen, rules 4 and 5: Use asks with OSC 50's trial form and reads the outcome with trial:?.
    #[test]
    fn use_asks_for_the_trial_and_keeps_the_change_once_vtium_reports_kept() {
        let (mut shared, mut state) = showing("proof");
        let text = shared.document().text().to_owned();
        let count = shared.document().count();
        assert_eq!(
            use_look(&mut shared, &mut state, "default"),
            [Effect::Trial {
                command: words::use_command("default"),
                bytes: request(&text, "default"),
            }],
            "{:?}",
            shared.message
        );
        let changed = vtium_config_core::using::words::changed("default", "desk");
        assert_eq!(
            shared.document().count(),
            count + 1,
            "the change is made at once"
        );
        assert_eq!(
            answer(&mut shared, &mut state, "running", "default"),
            [Effect::Wait(POLL)]
        );
        assert_eq!(
            poll(&mut shared, &state),
            [Effect::Write(b"\x1b]50;trial:?\x1b\\\x1b[c".to_vec())]
        );
        // the console's font is asked again, since it draws the kept look
        assert_eq!(
            answer(&mut shared, &mut state, "kept", "default"),
            [Effect::Write(b"\x1b]50;?\x1b\\\x1b[c".to_vec())]
        );
        assert_eq!(state.trying, None);
        assert_eq!(
            shared.message.as_ref().map(|m| m.line.as_str()),
            Some(changed.as_str())
        );
        assert_eq!(shared.document().count(), count + 1, "the change stays");
        assert!(poll(&mut shared, &state).is_empty(), "Use asks no more");
    }

    // A trial that goes back, by a key or by the end of the countdown,
    // takes Use's change back, and the message row says why.
    #[test]
    fn a_trial_that_goes_back_takes_the_change_back() {
        for (outcome, said) in [
            (
                "reverted",
                vtium_config_core::using::words::reverted("desk"),
            ),
            (
                "timed-out",
                vtium_config_core::using::words::TIMED_OUT.to_owned(),
            ),
            (
                "inactive",
                vtium_config_core::using::words::inactive("default"),
            ),
        ] {
            let (mut shared, mut state) = showing("proof");
            let before = shared.document().text().to_owned();
            let count = shared.document().count();
            use_look(&mut shared, &mut state, "default");
            answer(&mut shared, &mut state, "running", "default");
            assert_eq!(answer(&mut shared, &mut state, outcome, "default"), []);
            assert_eq!(shared.document().text(), before, "{outcome}");
            assert_eq!(shared.document().count(), count, "{outcome}");
            assert_eq!(
                shared.message.as_ref().map(|m| m.line.as_str()),
                Some(said.as_str())
            );
        }
    }

    // An answer that vtium gave before it took Use's request, such as
    // the outcome of an earlier trial of the same look, is no answer for
    // this trial: vtium-config asks again.
    #[test]
    fn an_earlier_trial_s_outcome_is_asked_again() {
        let (mut shared, mut state) = showing("proof");
        assert!(!use_look(&mut shared, &mut state, "default").is_empty());
        assert_eq!(
            answer(&mut shared, &mut state, "kept", "default"),
            [Effect::Wait(POLL)]
        );
        assert_eq!(
            answer(&mut shared, &mut state, "reverted", "big"),
            [Effect::Wait(POLL)]
        );
        assert!(state.trying.is_some());
    }

    // A console that answers no outcome runs a vtium older than the
    // request: Use ends, and its change goes back.
    #[test]
    fn an_older_console_ends_use_and_takes_the_change_back() {
        let (mut shared, mut state) = showing("proof");
        let before = shared.document().text().to_owned();
        use_look(&mut shared, &mut state, "default");
        assert_eq!(
            super::super::reply(&mut shared, &mut state, Reply::Attributes),
            []
        );
        assert_eq!(state.trying, None);
        assert_eq!(shared.document().text(), before);
        assert_eq!(shared.message, Some(words::older_console()));
    }

    /// A look whose fonts only the draft activates waits for Save: Use
    /// says so, offers Save first, and sends nothing.
    #[test]
    fn a_look_whose_fonts_only_the_draft_activates_offers_save_first() {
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
        assert_eq!(use_look(&mut shared, &mut state, "strike"), []);
        assert_eq!(shared.message, Some(words::fonts_not_active("strike", 1)));
        shared
            .change(Change::new(
                "activate".to_owned(),
                Edit::Active {
                    path: terminus.into(),
                    change: Some(vtium_config_core::batch::Change::Activate),
                },
            ))
            .expect("the activation");
        let count = shared.document().count();
        assert_eq!(use_look(&mut shared, &mut state, "strike"), []);
        assert_eq!(shared.message, Some(words::save_first("strike", 1)));
        assert_eq!(state.trying, None);
        assert_eq!(shared.document().count(), count, "Use made no change");
    }

    /// allow-font-ops stops no trial: a vtium console with it off still
    /// takes Use's request. Another terminal does not.
    #[test]
    fn allow_font_ops_off_does_not_stop_use() {
        let mut shared = vtium_config_core::fixture::padnoir::shared();
        shared.machine.head = Some("desk".to_owned());
        let mut state = State::default();
        super::super::start(&mut shared, &mut state, (80, 25));
        super::super::reply(
            &mut shared,
            &mut state,
            Reply::Version("vtium(0.1.0)".into()),
        );
        super::super::reply(&mut shared, &mut state, Reply::Attributes);
        assert_eq!(shared.console.live, Live::OpsOff);
        assert!(!use_look(&mut shared, &mut state, "big").is_empty());
        assert!(state.trying.is_some());
        shared.console.live = Live::NotVtium;
        state.trying = None;
        assert_eq!(use_look(&mut shared, &mut state, "big"), []);
        assert_eq!(shared.message, words::off(Live::NotVtium));
    }

    /// While a macro plays on a scratch copy, `u` says what it would apply
    /// and sends nothing.
    #[test]
    fn use_on_a_scratch_copy_says_what_it_would_apply_and_sends_nothing() {
        let (mut shared, mut state) = showing("unifont");
        state.scratch = true;
        assert_eq!(use_look(&mut shared, &mut state, "big"), []);
        assert_eq!(state.trying, None);
        assert_eq!(shared.message.take(), Some(words::scratch_use("big")));
        state.scratch = false;
        assert!(!use_look(&mut shared, &mut state, "big").is_empty());
    }

    /// A document that runs several display groups, none of which
    /// `VTIUM_HEAD` names, leaves Use no display group to give the look.
    #[test]
    fn use_needs_to_know_the_console_s_display_group() {
        let (mut shared, mut state) = showing("unifont");
        assert_eq!(console_head(&shared).as_deref(), Some("desk"));
        shared.machine.head = None;
        assert_eq!(console_head(&shared), None, "desk and panel");
        assert_eq!(use_look(&mut shared, &mut state, "big"), []);
        assert_eq!(shared.message, Some(words::no_head()));
        assert_eq!(state.trying, None);
        let one = vtium_config_core::fixture::fresh::shared();
        assert_eq!(console_head(&one).as_deref(), Some("console"));
    }
}
