//! Save's last screen: what the save did, in vtium-config's words. It
//! names the file saved, then the fonts of the person's own it installed
//! as system fonts and how many of them are active, then how the trial
//! of the install ended: kept with `k`, or installed without one because
//! the vtium is older than the trial or none runs; then what became of
//! vtium on the VTs: for each VT whose vtium reloaded, that the new file
//! applies now and which changes wait for the next session or a restart,
//! or why it did not reload; then where vtium started or restarted with
//! the new file, that it was not restarted, or what failed and what to
//! do; and the VTs `vtium console` would not enable it on. It ends
//! with History, which keeps the file the save replaced where it replaced
//! one, or with why the save could not record the install there, a
//! failure that leaves the save made. After a save that failed it says
//! why nothing was saved: a trial that went back, and why, in the words
//! `vtium config install` prints, or the failure. `[o]` shows everything
//! the save printed, and shows the summary alone again. Enter or Esc goes
//! back to the tab.
//!
//! References:
//! - ADR-1403 D8, its note of 2026-11-28 on Save's last screen: the
//!   outcome in vtium-config's own words, with a key for the full output,
//!   which never reaches the terminal itself.
//! - ADR-1201 D5: what the step after the install enables, starts and
//!   restarts, and what a refusal of `vtium console` leaves.
//! - ADR-1406 D9: the last screen says for each VT what applied now and
//!   what waits, from the answer's codes.
//! - ADR-1401 D12, its note of 2026-12-03: how the trial ended, and that
//!   a trial that went back installed nothing.

use vtium_config_core::ui::Message;
use vtium_config_core::vts::{Applied, Outcome, Reload, Trial, Waiting};
use vtium_config_widgets::roles::Role;
use vtium_settings::control::{Answer, Reason};

use super::words;

/// What the save did, and whether the full output shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Done {
    /// The first line: what was saved where, or why nothing was saved.
    first: String,
    /// The save went through.
    saved: bool,
    /// What became of the step on the VTs, `None` for a save that took
    /// none, as on a scratch copy or after a failure.
    outcome: Option<Outcome>,
    /// The save wrote the system's vtium.conf, which the vtium on each VT
    /// reads.
    system: bool,
    /// Everything the save printed.
    said: String,
    /// How many fonts of the person's own the save installed as system
    /// fonts, and how many of those it activated.
    fonts: (usize, usize),
    /// Whether the full output shows.
    all: bool,
    /// The done line the tab's message row shows once the screen closes.
    message: Option<Message>,
    /// Why a save that went through could not record the install, in
    /// History among others, `None` where it recorded it.
    unrecorded: Option<String>,
    /// Whether the save replaced an installed vtium.conf, which History
    /// then keeps. A save with nothing changed writes the same file again.
    replaced: bool,
    /// The trial of a save that failed because the trial went back, which
    /// installed nothing.
    went_back: Option<Trial>,
}

impl Done {
    /// A save that went through: `first` names what it saved, `outcome`
    /// what became of the step on the VTs, `system` whether it saved the
    /// system's file, and `said` everything it printed.
    pub fn saved(first: String, outcome: Option<Outcome>, system: bool, said: String) -> Done {
        Done {
            first,
            saved: true,
            outcome,
            system,
            said,
            fonts: (0, 0),
            all: false,
            message: None,
            unrecorded: None,
            replaced: true,
            went_back: None,
        }
    }

    /// The screen of a save that `replaced` an installed vtium.conf or
    /// wrote the same file again.
    pub fn replaced(mut self, replaced: bool) -> Done {
        self.replaced = replaced;
        self
    }

    /// The screen of a save that went through and could not record the
    /// install as `unrecorded` says, where it says anything.
    pub fn unrecorded(mut self, unrecorded: Option<String>) -> Done {
        self.unrecorded = unrecorded;
        self
    }

    /// The screen of a save that installed `installed` fonts of the
    /// person's own as system fonts and activated `activated` of them.
    pub fn with_fonts(mut self, installed: usize, activated: usize) -> Done {
        self.fonts = (installed, activated);
        self
    }

    /// A save that failed, with `why`, everything the step said: a trial
    /// that went back, where `why` holds one, or the failure.
    pub fn failed(why: &str) -> Done {
        let went_back = Trial::read(why).filter(Trial::went_back);
        let first = match went_back.as_ref().and_then(Trial::vt) {
            Some(vt) => words::done_not_saved(&words::went_back(vt)),
            None => words::done_not_saved(why),
        };
        Done {
            first,
            saved: false,
            outcome: None,
            system: false,
            said: why.to_owned(),
            fonts: (0, 0),
            all: false,
            message: None,
            unrecorded: None,
            replaced: false,
            went_back,
        }
    }

    /// The screen, with `message` the done line the tab's message row
    /// shows once it closes.
    pub fn with_message(mut self, message: Message) -> Done {
        self.message = Some(message);
        self
    }

    /// Whether the screen has more to say than that the configuration is
    /// saved, so that it stays open: a save that failed or could not
    /// record the install, fonts it installed, a trial that did not end
    /// with `k`, a vtium that did not reload the new file or that leaves a
    /// change waiting, what became of a restart or a start of vtium, and
    /// VTs that `vtium console` would not enable or could not read.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 12:
    ///   a save with nothing more to say closes its review, and its result
    ///   stays open only to show output or offer a choice.
    pub fn says_more(&self) -> bool {
        if !self.saved || self.unrecorded.is_some() || self.fonts.0 > 0 {
            return true;
        }
        let Some(outcome) = &self.outcome else {
            return false;
        };
        let trial = !matches!(
            outcome.trial,
            None | Some(
                Trial::Kept(_) | Trial::Runs(_) | Trial::Nothing | Trial::Away | Trial::Older(_)
            )
        );
        let reloads = outcome.reloaded.values().any(|reload| match reload {
            Reload::Answered(Answer::Ok(waits)) => {
                let waiting = Waiting::of(waits);
                !(waiting.next_session.is_empty()
                    && waiting.restart.is_empty()
                    && waiting.sessions_end.is_empty()
                    && waiting.other.is_empty())
            }
            _ => true,
        });
        trial
            || reloads
            || outcome.unread
            || !outcome.refused.is_empty()
            || !matches!(outcome.applied, Applied::Nothing)
    }

    /// The done line for the tab's message row.
    pub fn message(&self) -> Option<Message> {
        self.message.clone()
    }

    /// Shows everything the save printed, or the summary alone again.
    pub fn toggle(&mut self) {
        self.all = !self.all;
    }

    /// The screen's lines: the summary, and everything the save printed
    /// after `[o]`.
    pub fn lines(&self) -> Vec<(String, Role)> {
        let mut out = vec![(
            format!(" {}", self.first),
            if self.saved {
                Role::Heading
            } else {
                Role::Problems
            },
        )];
        if self.saved {
            let (installed, activated) = self.fonts;
            if installed > 0 {
                out.push((
                    format!(" {}", words::done_fonts(installed, activated)),
                    Role::Row,
                ));
            }
            out.extend(self.vts().into_iter().map(|(l, r)| (format!(" {l}"), r)));
            match &self.unrecorded {
                None if self.replaced => {
                    out.push((format!(" {}", words::DONE_HISTORY), Role::Dim));
                }
                None => {}
                // vtium-config-core's words say the file is installed,
                // and what could not be recorded
                Some(why) => out.push((
                    format!(" {}", why.lines().next().unwrap_or_default().trim()),
                    Role::Problems,
                )),
            }
        } else {
            if let Some(said) = self.went_back.as_ref().and_then(Trial::sentence) {
                out.push((format!(" {said}"), Role::Row));
            }
            out.push((format!(" {}", words::DONE_KEPT), Role::Row));
        }
        out.push((String::new(), Role::Row));
        if self.all {
            out.push((format!(" {}", words::DONE_OUTPUT), Role::Dim));
            // `apply` separates a line's words with tabs, which the
            // screen draws as two blanks
            out.extend(
                self.said
                    .lines()
                    .map(|l| (format!("   {}", l.replace('\t', "  ")), Role::Row)),
            );
        } else {
            out.push((format!(" {}", words::DONE_MORE), Role::Dim));
        }
        out
    }

    /// The lines on what became of vtium on the VTs.
    fn vts(&self) -> Vec<(String, Role)> {
        let Some(outcome) = &self.outcome else {
            return if self.system {
                vec![(words::DONE_AT_START.to_owned(), Role::Row)]
            } else {
                vec![(vtium_config_core::effect::words::elsewhere(), Role::Row)]
            };
        };
        let mut out = Vec::new();
        // how the trial ended, in the words `apply` prints for it
        if let Some(said) = outcome.trial.as_ref().and_then(Trial::sentence) {
            out.push((said, Role::Row));
        }
        let restarted: &[u16] = match &outcome.applied {
            Applied::Done(vts) => vts,
            _ => &[],
        };
        for (vt, reload) in &outcome.reloaded {
            out.extend(reloaded(*vt, reload, restarted.contains(vt)));
        }
        if outcome.unread {
            out.push((words::DONE_UNREAD.to_owned(), Role::Warning));
        }
        match &outcome.applied {
            Applied::Done(vts) => out.push((words::done_applied(vts), Role::Row)),
            Applied::Declined => out.push((words::DONE_DECLINED.to_owned(), Role::Row)),
            Applied::Failed => {
                out.push((words::DONE_FAILED.to_owned(), Role::Problems));
                out.push((words::DONE_FAILED_DO.to_owned(), Role::Row));
            }
            Applied::Nothing if !outcome.unread && outcome.reloaded.is_empty() => {
                out.push((words::DONE_AT_START.to_owned(), Role::Row));
            }
            Applied::Nothing => {}
        }
        for (vt, heads) in &outcome.refused {
            out.push((words::done_refused(*vt, heads), Role::Warning));
        }
        out
    }
}

/// The lines for VT `vt`, whose reload came to `reload`: that the new file
/// applies now and what waits, or why it did not reload; after a Save away
/// from the console, that the next login there takes the new file. Where vtium then
/// restarted there, `restarted`, nothing waits for a restart.
fn reloaded(vt: u16, reload: &Reload, restarted: bool) -> Vec<(String, Role)> {
    let answer = match reload {
        Reload::Unanswered => return vec![(words::done_unanswered(vt), Role::Warning)],
        Reload::Waits(Some(Answer::Ok(_))) => return vec![(words::done_waits(vt), Role::Row)],
        Reload::Waits(_) => return vec![(words::done_waits_start(vt), Role::Dim)],
        Reload::Answered(answer) => answer,
    };
    let line = match answer {
        Answer::Ok(waits) => {
            let waiting = Waiting::of(waits);
            let mut out = vec![(words::done_reloaded(vt), Role::Row)];
            if !waiting.next_session.is_empty() {
                out.push((
                    words::done_next_session(vt, &waiting.next_session),
                    Role::Dim,
                ));
            }
            if !waiting.restart.is_empty() && !restarted {
                out.push((words::done_waits_restart(vt, &waiting.restart), Role::Dim));
            }
            for head in waiting.sessions_end {
                out.push((words::done_sessions_end(vt, head), Role::Dim));
            }
            for item in waiting.other {
                out.push((words::done_also(vt, item), Role::Dim));
            }
            return out;
        }
        Answer::NotApplied(Reason::Invalid) => words::done_invalid(vt),
        Answer::NotApplied(Reason::Untrusted) => words::done_untrusted(vt),
        Answer::NotApplied(Reason::Missing) => words::done_missing(vt),
        Answer::NotApplied(Reason::ClosedPolicy) => words::done_closed(vt),
        Answer::NotAllowed => words::done_not_allowed(vt),
        Answer::TrialRunning => words::done_trial(vt),
        Answer::UnknownRequest => words::done_unknown(vt),
        // Answers about a trial, which a reload never gets, are shown as
        // vtium sent them.
        Answer::Kept
        | Answer::Runs
        | Answer::NoCandidate
        | Answer::CandidateInvalid
        | Answer::NoSupervisor
        | Answer::NoSession
        | Answer::ClosesPolicy
        | Answer::Reverted
        | Answer::TimedOut
        | Answer::NotApplied(Reason::Other(_))
        | Answer::Other(_) => words::done_answered(vt, &answer.to_string()),
    };
    vec![(line, Role::Warning)]
}
