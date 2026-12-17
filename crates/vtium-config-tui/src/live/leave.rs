//! Leaving, and the font put back below the minimum size.
//!
//! As the TUI leaves, it waits up to one second for the replies still
//! due, so that no late reply reaches the shell after it exits. Leaving
//! gives the console nothing back: a look the person kept in vtium's
//! banner stays in that session until the person logs out of the VT, and
//! a trial that still runs goes on in vtium's banner, where the person
//! answers it.
//!
//! Below the minimum size, `u` gives the console back the font it showed
//! when the TUI started or last saved, where it shows another
//! ([`give_back`]).
//!
//! References:
//! - ADR-1206 D2, the note of 2026-11-19: the wait of up to one second for
//!   the replies still due when the TUI leaves.
//! - The UI spec's rules on every screen, rules 4 and 10 (docs/design-notes/vtium-config/ui-spec/every-screen.md): a confirmed Use stays for the session, a trial that runs goes on in vtium's banner, and leaving gives nothing back.
//! - ADR-1201 D3: below the minimum size, `u` puts back the start font.

use vtium_config_core::ui::{Console, Effect, Live, Shared};

use super::{State, WAIT, follow, words};

/// Leaves with `status`: at once where no reply is due, and otherwise once
/// the replies due have come, or once the wait ends. Leaving stops Use
/// first, so a trial's outcome that comes while the TUI waits takes
/// nothing back: the draft keeps Use's change.
pub fn leave(shared: &mut Shared, state: &mut State, status: u8) -> Vec<Effect> {
    if state.leaving.is_some() {
        return Vec::new();
    }
    state.leaving = Some(status);
    state.trying = None;
    if shared.askers.awaiting() {
        vec![Effect::Wait(WAIT)]
    } else {
        vec![Effect::Exit(status)]
    }
}

/// Whether the console draws another font than the one it showed when
/// vtium-config started or last saved, so that [`give_back`] has
/// something to put back. The screen below the minimum size offers `[u]`
/// only then.
pub fn changed(shared: &Shared) -> bool {
    let console = &shared.console;
    let last = console.in_flight.as_ref().or(console.shown_font.as_ref());
    console.live == Live::On && console.start_font.is_some() && last != console.start_font.as_ref()
}

/// `u` on the screen below the minimum size: the console gets back the
/// font it had when vtium-config started or last saved, and vtium-config
/// goes on running. Where there is nothing to put back, `u` only says so.
///
/// References:
/// - ADR-1201 D3: below the minimum size, `u` puts back the start font and the start grid.
pub fn give_back(shared: &mut Shared) -> Vec<Effect> {
    if !changed(shared) {
        shared.say(words::NOTHING_TO_PUT_BACK.to_owned());
        return Vec::new();
    }
    let Some(start) = shared.console.start_font.clone() else {
        return Vec::new();
    };
    shared.message = Some(words::put_back(&start));
    shared.console.want = Some(start);
    follow(shared)
}

/// A save went through: the font the console ends on is the saved
/// configuration's, so it becomes the one the screen below the minimum
/// size puts back.
pub fn saved(console: &mut Console) {
    let last = console
        .in_flight
        .clone()
        .or_else(|| console.shown_font.clone());
    if last.is_some() {
        console.start_font = last;
    }
}
