//! The install of fonts of the person's own as system fonts, in the TUI:
//! the question the readied fonts open, and its answers. The yes installs
//! the fonts and activates them as one change of the document, and `[n]`
//! installs them and leaves them not active. Either way Save copies the
//! fonts with the rest of the configuration, through the one privileged
//! step, and Undo takes the change back before then.
//!
//! References:
//! - ADR-1205 D5, its note of 2026-11-28: the install of a font of the
//!   person's own offers to activate it, as one change that Save makes.
//! - ADR-1403 D11, "Fonts": the question, its keys, and the sheet of what
//!   the install copies where.

use std::path::Path;

use vtium_config_core::apply::Placement;
use vtium_config_core::batch::Change as Batch;
use vtium_config_core::document::{Change, Edit};
use vtium_config_core::ui::Action;

use super::App;
use crate::live::machine::Readied;
use crate::live::{self, words};

impl App {
    /// The fonts the loop readied as system fonts: the question, with the
    /// sheet of what the install copies where, or why they cannot be
    /// installed. Fonts already installed with the same bytes need no
    /// copy, and where every font is, the message says so.
    pub(super) fn font_ready(&mut self, ready: Result<Readied, String>) {
        let readied = match ready {
            Ok(readied) => readied,
            Err(why) => {
                self.shared.message = Some(words::system_font_failed(&why));
                return;
            }
        };
        let copies = readied
            .fonts
            .iter()
            .filter(|r| r.placement != Placement::Identical)
            .count();
        if copies == 0 {
            let target = readied
                .fonts
                .first()
                .map(|r| r.target.display().to_string())
                .unwrap_or_default();
            self.shared.message = Some(words::system_font_identical(&target));
            return;
        }
        let question = words::system_font_question(&readied.name, copies);
        self.live.font = Some(readied);
        self.nav.ask_with(
            "any.question.system-font",
            question,
            Action::of(live::INSTALL_FONT),
            Action::of(live::INSTALL_ONLY),
        );
    }

    /// The answer to the question: each readied font that needs a copy
    /// installed, and with `activate` every readied font activated, as one
    /// change of the document, which the message line then names.
    pub(super) fn install_fonts(&mut self, activate: bool) {
        let Some(readied) = self.live.font.take() else {
            return;
        };
        let mut edits: Vec<Edit> = Vec::new();
        let mut copied = 0usize;
        for ready in &readied.fonts {
            if ready.placement != Placement::Identical {
                copied = copied.saturating_add(1);
                edits.push(Edit::Install {
                    source: ready.source.clone(),
                    target: Some(ready.target.clone()),
                });
            }
            if activate && !self.active(&ready.target) {
                edits.push(Edit::Active {
                    path: ready.target.clone(),
                    change: Some(Batch::Activate),
                });
            }
        }
        let (step, said) = if activate {
            (
                words::install_activate_step(&readied.name, copied),
                words::install_activated(&readied.name),
            )
        } else {
            (
                words::install_step(&readied.name, copied),
                words::install_only(&readied.name),
            )
        };
        let edit = match <[Edit; 1]>::try_from(edits) {
            Ok([one]) => one,
            Err(edits) => Edit::All(edits),
        };
        if self.shared.change(Change::new(step, edit)).is_ok() {
            self.shared.message = Some(said);
        }
        crate::changes::refresh(self.nav.sheets_mut(), &self.shared);
    }

    /// Whether the batch the system holds lists `path` already, with no
    /// change of the document's to it, so activating it changes nothing.
    fn active(&self, path: &Path) -> bool {
        let content = self.shared.document().content();
        content.active.get(path).is_none()
            && self
                .shared
                .in_use
                .reads()
                .is_some_and(|r| r.view.batch().holds(path))
    }
}
