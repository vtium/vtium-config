//! When each part of an install takes effect: what an install changes,
//! which Save's review in the TUI and `vtium config restore N --apply`
//! both read, and the lines that say when each part applies, in
//! [`words::takes_effect`].
//!
//! References:
//! - ADR-1201 D5: vtium reads vtium.conf when it starts on a VT, and
//!   after an install of the system's file vtium-config offers to start
//!   vtium on the VTs the file names and restart it where it runs.
//! - ADR-1205 D4, its note of 2026-11-19: an activation or a
//!   deactivation takes effect at the next login, with no restart.

pub mod words;

use crate::drafts::Session;
use crate::outcome::Fail;

/// When vtium-config offers to start and restart vtium after an install
/// of the system's file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Offer {
    /// The TUI's Save asks on a screen of its own before it saves, and
    /// the install bundle keeps the answer.
    #[default]
    BeforeSaving,
    /// The command line, at a terminal, asks once the install is done.
    AfterInstalling,
    /// The command line, with no terminal, prints the commands that
    /// would start and restart vtium once the install is done.
    PrintsCommands,
}

/// What an install changes, for the lines on when it takes effect.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    /// vtium.conf's text differs from the installed file's.
    pub conf: bool,
    /// The install writes or removes a font set.
    pub font_sets: bool,
    /// The install writes or removes a color scheme.
    pub schemes: bool,
    /// The install activates or deactivates a resource: the batch file.
    pub batch: bool,
    /// The install writes the system's vtium.conf, which the vtium on
    /// each VT reads.
    pub system: bool,
    /// The install runs sudo, because vtium-config runs as a user other
    /// than root.
    pub sudo: bool,
    /// When vtium-config offers to start and restart vtium.
    pub offer: Offer,
}

impl Parts {
    /// What installing the draft `name` of `session`, with `text` as its
    /// vtium.conf, changes, with the start and restart offered as `offer`
    /// says: the vtium.conf against the installed one, and the font sets,
    /// color schemes and activations that wait beside the draft.
    pub fn of(session: &Session<'_>, name: &str, text: &str, offer: Offer) -> Result<Parts, Fail> {
        let installed = session.installed()?.unwrap_or_default();
        let (font_sets, _) = session.frit_changes(name)?;
        let via = session.via();
        Ok(Parts {
            conf: installed != text,
            font_sets: !font_sets.is_empty(),
            schemes: !session.scheme_changes(name)?.is_empty(),
            batch: session.batch_edit(name)?.is_some(),
            system: via.is_some(),
            // as root, the install writes the files itself, with no sudo
            sudo: via.is_some_and(|via| !via.is_empty()),
            offer,
        })
    }
}
