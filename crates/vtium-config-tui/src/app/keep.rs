//! What goes through Save on the person's behalf: a look that Use's Enter
//! kept, and the question before quitting with changes that are not
//! saved.
//!
//! Enter on Use's question makes the look the look of the console's
//! terminal, as one change of the document, and opens Save's review at
//! once, so one Save makes the look saved and in use. `[s]` on the quit
//! question opens the same review and quits once the save went through.
//! Either way the shell waits for Save's screens to close, then looks at
//! what came of them ([`App::settle_save`]): whether the privileged step
//! said the save went through, or nothing is left unsaved. A kept look
//! whose Save did not go through puts the console back, and the change
//! stays in the draft.
//!
//! References:
//! - ADR-1201 D4, its note of 2026-11-29: Enter makes the look the configuration's look and opens Save, and a Save that does not go through puts the console back.
//! - ADR-1403 D11, its note of 2026-11-29 under "Quitting, Ctrl-C and the signals": the quit question, and `[s]` that saves, then quits.
//! - ADR-1403 D8, its note of 2026-11-29 under "Save: the review, then sudo once": Keep opens the review at once.

use vtium_config_core::document::{self, ConfEdit, Edit};
use vtium_config_core::ui::{Action, Effect};

use super::{App, words};
use crate::live::{self, leave, using};
use crate::save::{self, Press};
use crate::sheets::Sheet;

/// The node of the question before quitting with changes not saved.
pub const QUIT_QUESTION: &str = "any.question.quit";

/// The row of `[s]` on the quit question: Save, then quit.
pub const SAVE_THEN_QUIT: &str = "s.question.quit";

/// The row of `[q]` on the quit question: quit, and the draft keeps the
/// changes.
pub const QUIT_NOW: &str = "q.question.quit";

/// What the shell does once Save's screens close.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Then {
    /// A look Enter kept: the console goes back where the save did not
    /// go through.
    Back(using::Kept),
    /// `[s]` on the quit question: vtium-config quits where the save went
    /// through.
    Quit,
}

/// A Save the shell opened on the person's behalf, and whether its
/// screens have shown yet: Save first reads the installed file through
/// the loop, so its screens open an event later.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AfterSave {
    then: Then,
    seen: bool,
    /// Whether the privileged step said the save went through.
    saved: bool,
}

impl App {
    /// Enter on Use's question kept the look `kept`: the console's
    /// terminal gets the look as one change, where the document does not
    /// give it that look already, and Save's review opens. Where nothing
    /// then waits to be saved, the saved configuration already uses the
    /// look, and nothing opens.
    pub(super) fn keep(&mut self, kept: using::Kept) -> Vec<Effect> {
        let text = self.shared.document().text();
        let has = vtium_config_core::ops::heads_run(text)
            .iter()
            .any(|h| h.name == kept.head && h.look == kept.look);
        if !has {
            let change = document::Change::new(
                live::words::use_step(&kept.look, &kept.head),
                Edit::Conf(vec![ConfEdit::HeadKey {
                    name: kept.head.clone(),
                    key: "look", // not on screen: vtium.conf's key for a terminal's look
                    value: Some(kept.look.clone()),
                }]),
            );
            let made = self.shared.change(change);
            self.refresh();
            if made.is_err() {
                // the message line keeps why the document refused it
                let why = self.shared.message.clone();
                let out = using::go_back(&mut self.shared, &mut self.live, &kept);
                self.shared.message = why;
                return out;
            }
        }
        if self.shared.document().count() == 0 {
            leave::saved(&mut self.shared.console, &mut self.live);
            self.shared.message = Some(live::words::in_use(&kept.look));
            return Vec::new();
        }
        self.after_save = Some(AfterSave {
            then: Then::Back(kept),
            seen: false,
            saved: false,
        });
        save::press(Press::Open, &mut self.shared, &mut self.nav)
    }

    /// `q`, or File › Quit: quits at once where nothing waits to be saved,
    /// and otherwise asks first.
    pub(super) fn ask_quit(&mut self) -> Vec<Effect> {
        let n = self.shared.document().count();
        // a scratch copy goes with the run, so nothing of the person's
        // waits
        let scratch = self.macro_mode == Some(vtium_config_widgets::frame::Mode::ScratchCopy);
        if n == 0 || scratch {
            return self.quit(0);
        }
        self.nav.ask_on(
            QUIT_QUESTION,
            words::quit_question(n),
            Action::of(SAVE_THEN_QUIT),
        );
        Vec::new()
    }

    /// `[s]` on the quit question: Save's review, and the quit once the
    /// save went through.
    pub(super) fn save_then_quit(&mut self) -> Vec<Effect> {
        self.after_save = Some(AfterSave {
            then: Then::Quit,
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
                && matches!(s.step, save::Step::Done(_))
            {
                a.saved = true;
            }
        }
    }

    /// After each event: once the Save the shell opened has shown and its
    /// screens have closed, the console goes back for a kept look whose
    /// save did not go through, and vtium-config quits after a save that
    /// `[s]` on the quit question asked for.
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
        let saved = a.saved || self.shared.document().count() == 0;
        match a.then {
            Then::Back(kept) if !saved => using::go_back(&mut self.shared, &mut self.live, &kept),
            Then::Quit if saved => self.quit(0),
            Then::Back(_) | Then::Quit => Vec::new(),
        }
    }
}
