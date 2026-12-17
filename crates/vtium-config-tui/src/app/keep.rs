//! What goes through Save on the person's behalf: a look that Use's Enter
//! kept, and the question before quitting with changes that are not
//! saved, whose Quit and discard drops them instead.
//!
//! Enter on Use's question makes the look the look of the console's
//! terminal, as one change of the document, and opens Save's review at
//! once, so one Save makes the look saved and in use. `[s]` on the quit
//! question opens the same review and quits once the save went through.
//! Either way the shell waits for Save's screens to close, then looks at
//! what came of them ([`App::settle_save`]): whether the privileged step
//! said the save went through, or nothing is left unsaved. A kept look
//! whose Save did not go through puts the console back, and the change
//! stays in the draft. Once Save's reload applied a kept look, the shell
//! resets the console's colors, so the console draws the scheme the
//! configuration now names.
//!
//! References:
//! - ADR-1201 D4, its note of 2026-11-29: Enter makes the look the configuration's look and opens Save, and a Save that does not go through puts the console back.
//! - ADR-1403 D11, its note of 2026-11-29 under "Quitting, Ctrl-C and the signals": the quit question, and `[s]` that saves, then quits.
//! - ADR-1403 D8, its note of 2026-11-29 under "Save: the review, then sudo once": Keep opens the review at once.
//! - ADR-1406 D9: once Save's reload applied a kept look, vtium-config resets the console's colors.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 7: the question names each change, and offers Save now, Quit and discard, and Go back.

use vtium_config_core::document::{self, ConfEdit, Edit, Installed};
use vtium_config_core::ui::{Action, Effect, Op};
use vtium_config_core::vts::Reload;
use vtium_settings::control::Answer;

use super::{App, words};
use crate::live::{self, leave, using};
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
    /// Whether a running vtium answered that it reloaded the saved files.
    reloaded: bool,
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
            reloaded: false,
        });
        save::press(Press::Open, &mut self.shared, &mut self.nav)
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
            return self.quit(0);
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
        self.quit(0)
    }

    /// `[s]` on the quit question: Save's review, and the quit once the
    /// save went through.
    pub(super) fn save_then_quit(&mut self) -> Vec<Effect> {
        self.after_save = Some(AfterSave {
            then: Then::Quit,
            seen: false,
            saved: false,
            reloaded: false,
        });
        save::press(Press::Open, &mut self.shared, &mut self.nav)
    }

    /// Save's answer from the loop came, `came`: its screens open now, or
    /// the read of the installed file failed and nothing opens, or the
    /// privileged step ended and said whether the save went through, and
    /// whether a running vtium reloaded the saved files.
    pub(super) fn save_came(&mut self, came: &save::Came) {
        if let Some(a) = self.after_save.as_mut() {
            a.seen = true;
            if let save::Came::Saved(Ok(s)) = came
                && let save::Step::Done(outcome) = &s.step
            {
                a.saved = true;
                a.reloaded = outcome.as_ref().is_some_and(|o| {
                    o.reloaded
                        .values()
                        .any(|r| matches!(r, Reload::Answered(Answer::Ok(_))))
                });
            }
        }
    }

    /// After each event: once the Save the shell opened has shown and its
    /// screens have closed, the console goes back for a kept look whose
    /// save did not go through, and vtium-config quits after a save that
    /// `[s]` on the quit question asked for. Where a running vtium
    /// reloaded a kept look's save, the console's colors are reset: a
    /// color set on the console with OSC 4, 10 or 11 is a program's own,
    /// which stays through a reload, so it would keep the console from
    /// the saved scheme, and from any later reload's.
    ///
    /// References:
    /// - ADR-1406 D9: Use's colors give way to the saved scheme after Save's reload.
    /// - ADR-1406 D4: a color a program set stays until the program resets it.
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
            Then::Back(_) if a.reloaded => vec![Effect::Write(live::reset_colors())],
            Then::Quit if saved => self.quit(0),
            Then::Back(_) | Then::Quit => Vec::new(),
        }
    }
}
