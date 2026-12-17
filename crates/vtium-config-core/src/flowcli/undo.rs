//! `undo` and `redo`: the TUI's Ctrl+Z and Ctrl+Y on the command line.
//! Each opens the current draft as the TUI opens it, with the undo steps
//! the draft keeps beside it, and takes back or makes again the last step
//! through the same [`crate::document::Documents`] that the TUI's keys
//! call, so a command takes back a change the TUI made, and the TUI one a
//! command made. Each says what it did in the words of the TUI's message
//! line, and with nothing to take back or make again says so and exits 1.
//!
//! References:
//! - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): `vtium-config undo` and `redo`, which run the code that Ctrl+Z and Ctrl+Y run and say the same words.
//! - ADR-1403 D11, "Undo and redo": one change is one step, and redo makes again what undo took back.

use super::{Command, words};
use crate::document::{self, Documents, OnDisk};
use crate::outcome::Fail;

/// Which way a step goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Undo,
    Redo,
}

impl Command<'_, '_> {
    /// `undo` or `redo`, as `way` says: takes back the last step of the
    /// current draft, or makes again the last step taken back.
    pub(super) fn step(&mut self, way: Way, words: &[String]) -> Result<(), Fail> {
        if !words.is_empty() {
            return Err(Fail::Usage(
                match way {
                    Way::Undo => words::UNDO_TAKES,
                    Way::Redo => words::REDO_TAKES,
                }
                .to_owned(),
            ));
        }
        let document = OnDisk::open(self.session)?;
        let desk = OnDisk::new(self.session.store.clone(), self.session.installed_path());
        let mut documents = Documents::new(document, Box::new(desk));
        let done = match way {
            Way::Undo => documents.undo(),
            Way::Redo => documents.redo(),
        };
        let said = match (way, done.map_err(Fail::Check)?) {
            (Way::Undo, Some(step)) => document::words::undid_command(&step),
            (Way::Redo, Some(step)) => document::words::redid_command(&step),
            (Way::Undo, None) => {
                return Err(Fail::Check(document::words::NOTHING_TO_UNDO.to_owned()));
            }
            (Way::Redo, None) => {
                return Err(Fail::Check(document::words::NOTHING_TO_REDO.to_owned()));
            }
        };
        self.say(&said);
        Ok(())
    }
}
