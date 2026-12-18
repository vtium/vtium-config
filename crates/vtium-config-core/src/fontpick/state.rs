//! The state of a font, in one word, which every screen and the check
//! read from this one function, so no two of them disagree.
//!
//! A font is the files a pick of it activates ([`super::names::pick_files`]),
//! and each file is judged as [`crate::fontuse::judge`] judges a file a font
//! set names: against the document's batch, with its own changes to the
//! active resources, and the trust rule. The font's state is the one that
//! decides what a pick of it costs.
//!
//! References:
//! - ADR-1205 D4, "Fonts a configuration uses but has not activated": the states of a font file and how each is found.
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "What vtium-config does behind the task": one function gives a font's state, and every screen and the check read it.
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "When the font is not ready": ready, not active, and in your home folder.

use std::path::PathBuf;

use crate::batch::Changes;
use crate::fontuse::{Machine, State, judge};

use super::words;

/// Where a font stands, as a person reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontState {
    /// Installed for everyone, and every file a pick takes is active.
    Ready,
    /// Installed for everyone, and vtium does not draw a file of it yet.
    /// A pick activates it, as part of the same change.
    NotActive,
    /// Installed for this user alone, so vtium does not draw it until it
    /// is installed for everyone.
    InHome,
    /// Installed for everyone, and root or the draft turned it off on
    /// purpose. A pick leaves it off.
    TurnedOff,
    /// Installed for everyone, and a file of it fails the trust rule.
    NotTrusted,
    /// No file of it is installed.
    NotInstalled,
}

impl FontState {
    /// The state in one word, as the font picker and the Fonts tab show
    /// it.
    pub const fn word(self) -> &'static str {
        match self {
            FontState::Ready => words::READY,
            FontState::NotActive => words::NOT_ACTIVE,
            FontState::InHome => words::IN_HOME,
            FontState::TurnedOff => words::TURNED_OFF,
            FontState::NotTrusted => words::NOT_TRUSTED,
            FontState::NotInstalled => words::NOT_INSTALLED,
        }
    }
}

/// The state of the font whose files a pick takes are `files`, with the
/// document's changes to the active resources `changes`, on `machine`.
/// Every file active makes it ready. Otherwise the first of these that
/// one of its files is in gives its state: not active, which a pick
/// activates; in the person's home folder; turned off on purpose; failing
/// the trust rule; and not installed.
pub fn font_state(files: &[PathBuf], changes: &Changes, machine: &Machine<'_>) -> FontState {
    let states: Vec<State> = files.iter().map(|p| judge(p, changes, machine)).collect();
    state_of(&states)
}

/// The state of a font whose files a pick takes stand in `states`, each
/// judged as [`judge`] judges it, in the order [`font_state`] reads them.
/// A screen that already holds each file's state, such as the Fonts tab,
/// reads the font's state here, so it says the word the picker says.
pub fn state_of(states: &[State]) -> FontState {
    if states.is_empty() || states.iter().all(|s| *s == State::Missing) {
        return FontState::NotInstalled;
    }
    if states.iter().all(|s| *s == State::Active) {
        return FontState::Ready;
    }
    let any = |f: &dyn Fn(&State) -> bool| states.iter().any(f);
    if any(&|s| *s == State::NotActive) {
        FontState::NotActive
    } else if any(&|s| matches!(s, State::FailsTrust { own: true, .. })) {
        FontState::InHome
    } else if any(&|s| matches!(s, State::TurnedOff(_))) {
        FontState::TurnedOff
    } else if any(&|s| matches!(s, State::FailsTrust { own: false, .. })) {
        FontState::NotTrusted
    } else {
        FontState::NotInstalled
    }
}
