//! Leaving: the console gets back the font it showed when the TUI started,
//! and the TUI waits up to one second for the replies still due, so that no
//! late reply reaches the shell after it exits. A look whose question
//! still counts down ends here with `back:NAME`, which also gives back the
//! size from before it, and a look that Enter kept goes back too, as a
//! plain switch, which makes the console give back the size it drew
//! before the first kept look. A save makes the font the console draws
//! the configuration's: after it, leaving gives back only what Use changed
//! since and no save made the configuration's ([`saved`]).
//!
//! References:
//! - ADR-1201 D4, "Giving the console back": leaving switches the console
//!   back to the font the start query named, then asks the query to check
//!   it, on `q`, Ctrl+C and the signals the loop holds.
//! - ADR-1206 D2, the note of 2026-11-19: the wait of up to one second for
//!   the replies still due when the TUI leaves.
//! - ADR-1201 D11: a switch the TUI could not give back lasts until the
//!   console's session ends.
//! - ADR-1201 D4, its notes of 2026-11-28: `back:NAME` ends a trial and
//!   gives back its size, a plain switch after a kept trial gives back the
//!   size, and after a save, the console's font is the saved
//!   configuration's, and leaving puts nothing back.
//! - ADR-1201 D4, its note of 2026-11-29 under "After saving": leaving gives back only a look that is not saved.

use vtium_config_core::ui::{Asker, Console, Effect, Live, Shared};

use super::{Pending, State, WAIT, follow, osc_50, queue, switch, words};

/// Leaves with `status`: at once where nothing is due, and otherwise once
/// the console has answered the switch back, or once the wait ends.
pub fn leave(shared: &mut Shared, state: &mut State, status: u8) -> Vec<Effect> {
    if state.leaving.is_some() {
        return Vec::new();
    }
    let pending = state.pending.take();
    // a trial may run on the console: a countdown, a switch that starts
    // one and has no answer yet, or the switch back that waits for it
    let running = state.using.take().is_some()
        || state.confirming.is_some()
        || pending == Some(Pending::Back);
    // a kept look whose plain switch back waits behind the switch in
    // flight is one to give back still
    let kept = state.kept || pending == Some(Pending::Plain);
    state.leaving = Some(status);
    let console = &shared.console;
    // the font the console ends on once the switch in flight, if any, is
    // answered: the start font is sent where it is another, and where a
    // countdown runs or Enter kept a look since the start or the last
    // save. A countdown alone goes back as `back:NAME`, which gives back
    // the size from before it and nothing a save already made the
    // configuration's; a kept look needs the plain switch, which also
    // gives back the size from before the first kept look
    let last = console.in_flight.as_ref().or(console.shown_font.as_ref());
    let back = last != console.start_font.as_ref() || running || kept;
    let form = (running && !kept).then_some(Pending::Back);
    match (console.live, console.start_font.clone()) {
        (Live::On, Some(start)) if back => {
            let pt = osc_50(&start, form);
            let bytes = queue::send(&mut shared.askers, switch(Asker::Leave, &pt));
            shared.console.want = Some(start);
            shared.say(words::LEAVING.to_owned());
            vec![Effect::Write(bytes), Effect::Wait(WAIT)]
        }
        // a reply is still due, such as DA1's after a switch already
        // answered, or the answers at start: the wait keeps them from
        // reaching the shell
        _ if shared.askers.awaiting() => vec![Effect::Wait(WAIT)],
        _ => vec![Effect::Exit(status)],
    }
}

/// Whether the console draws another font than the one leaving gives
/// back, or a look Enter kept since the start or the last save, so that
/// [`give_back`] has something to put back. The screen below the minimum
/// size offers `[u]` only then.
pub fn changed(shared: &Shared, state: &State) -> bool {
    let console = &shared.console;
    let last = console.in_flight.as_ref().or(console.shown_font.as_ref());
    console.live == Live::On
        && console.start_font.is_some()
        && (last != console.start_font.as_ref() || state.kept)
}

/// `u` on the screen below the minimum size: the console gets back the
/// font, and with it the size, it had when vtium-config started or last
/// saved, as leaving gives it back, and vtium-config goes on running. A
/// plain switch gives back the size from before the first kept look too.
/// Where there is nothing to put back, `u` only says so.
///
/// References:
/// - ADR-1201 D3: below the minimum size, `u` puts back the start font and the start grid.
pub fn give_back(shared: &mut Shared, state: &mut State) -> Vec<Effect> {
    if !changed(shared, state) {
        shared.say(words::NOTHING_TO_PUT_BACK.to_owned());
        return Vec::new();
    }
    let Some(start) = shared.console.start_font.clone() else {
        return Vec::new();
    };
    shared.message = Some(words::put_back(&start));
    state.kept = false;
    shared.console.want = Some(start);
    // the plain switch goes even to the font the console draws, since a
    // kept look's size goes back with it; a switch in flight is answered
    // first, and this one follows it
    state.pending = Some(Pending::Plain);
    follow(shared, state)
}

/// A save went through: the font the console ends on is the saved
/// configuration's, so it becomes the one leaving gives back, a look Enter
/// kept before is the configuration's too, and leaving switches the
/// console only after a later Use.
pub fn saved(console: &mut Console, state: &mut State) {
    state.kept = false;
    let last = console
        .in_flight
        .clone()
        .or_else(|| console.shown_font.clone());
    if last.is_some() {
        console.start_font = last;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::{reply, start};
    use vtium_config_widgets::keys::Reply;

    /// `u` below the minimum size after Enter kept a look in the font set
    /// the console drew at start, while a switch back to that font set is
    /// in flight: once the console answers it, the plain switch still
    /// goes, since only it gives back the kept look's size.
    #[test]
    fn a_kept_look_s_size_goes_back_after_the_switch_in_flight() {
        let mut shared = vtium_config_core::fixture::padnoir::shared();
        let mut state = State::default();
        start(&mut shared, &mut state, (80, 25));
        for answer in [
            Reply::Version("vtium(0.1.0)".into()),
            Reply::Font("proof".into()),
            Reply::Attributes,
        ] {
            reply(&mut shared, &mut state, answer);
        }
        state.kept = true;
        let bytes = queue::send(&mut shared.askers, switch(Asker::Switch, "proof"));
        assert!(!bytes.is_empty());
        shared.console.in_flight = Some("proof".to_owned());
        assert_eq!(give_back(&mut shared, &mut state), []);
        assert_eq!(
            reply(&mut shared, &mut state, Reply::Font("proof".into())),
            [Effect::Write(
                b"\x1b]50;proof\x1b\\\x1b]50;?\x1b\\\x1b[c".to_vec()
            )]
        );
    }
}
