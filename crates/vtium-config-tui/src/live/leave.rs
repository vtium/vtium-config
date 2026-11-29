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

use super::{Pending, State, WAIT, osc_50, queue, switch, words};

/// Leaves with `status`: at once where nothing is due, and otherwise once
/// the console has answered the switch back, or once the wait ends.
pub fn leave(shared: &mut Shared, state: &mut State, status: u8) -> Vec<Effect> {
    if state.leaving.is_some() {
        return Vec::new();
    }
    let running = state.using.take().is_some();
    state.pending = None;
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
    let back = last != console.start_font.as_ref() || running || state.kept;
    let form = (running && !state.kept).then_some(Pending::Back);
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
    state.pending = None;
    state.kept = false;
    shared.console.want = Some(start.clone());
    // a switch in flight is answered first, and the font wanted then
    // follows it; otherwise the switch goes now, even to the font the
    // console draws, since a kept look's size goes back with it
    if shared.console.in_flight.is_some() {
        return Vec::new();
    }
    let pt = osc_50(&start, None);
    let bytes = queue::send(&mut shared.askers, switch(Asker::Switch, &pt));
    shared.console.in_flight = Some(start);
    vec![Effect::Write(bytes)]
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
