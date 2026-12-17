//! The question before quitting with changes that are not saved: `[s]`
//! Save now goes through Save on the person's behalf, and Quit and
//! discard drops the changes instead.
//!
//! `[s]` opens Save's review and quits once the save went through. The
//! shell waits for Save's screens to close, then looks at what came of
//! them ([`App::settle_save`]): whether the privileged step said the save
//! went through, or nothing is left unsaved.
//!
//! References:
//! - ADR-1403 D11, its note of 2026-11-29 under "Quitting, Ctrl-C and the signals": the quit question, and `[s]` that saves, then quits.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 7: the question names each change, and offers Save now, Quit and discard, and Go back.

use vtium_config_core::document::Installed;
use vtium_config_core::ui::{Action, Effect, Op};

use super::{App, words};
use crate::save::{self, Press};
use crate::sheets::Sheet;

/// The node of the question before quitting with changes not saved.
pub const QUIT_QUESTION: &str = "any.question.quit";

/// The row of `[s]` on the quit question, Save now: Save's review, and
/// the quit once the save went through.
pub const SAVE_THEN_QUIT: &str = "s.question.quit";

/// The row of `[q]` on the quit question: Quit and discard, which drops
/// every change not saved and quits.
pub const DISCARD: &str = "q.question.quit";

/// A Save the shell opened for `[s]` on the quit question, and whether
/// its screens have shown yet: Save first reads the installed file
/// through the loop, so its screens open an event later.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AfterSave {
    seen: bool,
    /// Whether the privileged step said the save went through.
    saved: bool,
}

impl App {
    /// Quits by q, or File › Quit, once nothing waits or the question is
    /// answered: the draft's undo steps end with the run, so neither a
    /// later run nor `vtium-config undo` takes them back. Ctrl+C and the
    /// signals quit another way, and the draft keeps its steps with its
    /// changes.
    ///
    /// References:
    /// - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): the draft keeps its undo steps beside it.
    /// - The UI spec's rules on every screen, rule 10: Ctrl+C keeps every change in the draft.
    pub(super) fn quit_by_q(&mut self) -> Vec<Effect> {
        self.shared.documents.end_steps();
        self.quit(0)
    }

    /// `q`, or File › Quit: quits at once where nothing waits to be saved,
    /// and otherwise asks first. The question counts the changes not
    /// saved, and the view names each of them on its own line.
    pub(super) fn ask_quit(&mut self) -> Vec<Effect> {
        let n = self.shared.document().count();
        // a scratch copy goes with the run, so nothing of the person's
        // waits
        let scratch = self.macro_mode == Some(vtium_config_widgets::frame::Mode::ScratchCopy);
        if n == 0 || scratch {
            return self.quit_by_q();
        }
        self.nav.ask_on(
            QUIT_QUESTION,
            words::quit_question(n),
            Action::of(SAVE_THEN_QUIT),
        );
        Vec::new()
    }

    /// `[q]` on the quit question, Quit and discard: the loop reads the
    /// installed files again, as it does for Save's review, because root
    /// may have changed vtium.conf since vtium-config read it at start.
    /// [`App::discard_read`] drops the changes once the read comes back.
    pub(super) fn discard(&mut self) -> Vec<Effect> {
        self.discarding = true;
        vec![Effect::Desk(Op::Prepare)]
    }

    /// The installed files as the loop read them again for Quit and
    /// discard, `read`: drops every change not saved, as Revert to saved
    /// does, so the draft is the installed file as it is now, and quits.
    /// The installed file stays as it was. Where the loop cannot read the
    /// installed files, the changes are dropped against the installed
    /// file as vtium-config read it at start, so Quit and discard still
    /// quits.
    ///
    /// A command may have written the draft while the question was open.
    /// Its change was not among those the question named, so it comes
    /// into the document as one change, and the question asks again and
    /// names it. Where the draft cannot be read or written, the message
    /// line says why, and vtium-config stays open with the changes.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 7:
    ///   the question names each change, and Quit and discard drops every
    ///   change not saved, so the draft is the installed file again.
    pub(super) fn discard_read(&mut self, read: Result<Installed, String>) -> Vec<Effect> {
        if let Ok(installed) = read {
            self.shared.documents.refresh(installed);
        }
        match save::take_draft(&mut self.shared) {
            Err(()) => return Vec::new(),
            Ok(save::Draft::Taken) => {
                self.refresh();
                return self.ask_quit();
            }
            Ok(save::Draft::Same | save::Draft::Gone) => {}
        }
        let (change, _) = crate::revert::revert(self.shared.document());
        let made = self.shared.change(change);
        self.refresh();
        if made.is_err() {
            return Vec::new();
        }
        self.quit_by_q()
    }

    /// `[s]` on the quit question: Save's review, and the quit once the
    /// save went through.
    pub(super) fn save_then_quit(&mut self) -> Vec<Effect> {
        self.after_save = Some(AfterSave {
            seen: false,
            saved: false,
        });
        save::press(Press::Open, &mut self.shared, &mut self.nav)
    }

    /// Save's answer from the loop came, `came`: its screens open now, or
    /// the read of the installed file failed and nothing opens, or the
    /// privileged step ended and said whether the save went through.
    pub(super) fn save_came(&mut self, came: &save::Came) {
        if let Some(a) = self.after_save.as_mut() {
            a.seen = true;
            if let save::Came::Saved(Ok(s)) = came
                && let save::Step::Done(_) = &s.step
            {
                a.saved = true;
            }
        }
    }

    /// After each event: once the Save that `[s]` on the quit question
    /// opened has shown and its screens have closed, vtium-config quits
    /// where the save went through.
    pub(super) fn settle_save(&mut self) -> Vec<Effect> {
        let open = self.shared.installs.running
            || self
                .nav
                .sheets()
                .iter()
                .any(|s| matches!(s, Sheet::Save(_)));
        let Some(a) = self.after_save.as_mut() else {
            return Vec::new();
        };
        if open {
            a.seen = true;
            return Vec::new();
        }
        if !a.seen || self.leaving.is_some() {
            return Vec::new();
        }
        let Some(a) = self.after_save.take() else {
            return Vec::new();
        };
        // nothing left unsaved: Save found the installed file already the
        // draft's
        if a.saved || self.shared.document().count() == 0 {
            return self.quit_by_q();
        }
        Vec::new()
    }
}
