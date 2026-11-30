//! Save's last screen: what the save did, in vtium-config's words. It
//! names the file saved, then the fonts of the person's own it installed
//! as system fonts and how many of them are active, then what became of
//! vtium on the VTs: where it
//! runs with the new file, that it was not restarted, or what failed and
//! what to do; and the VTs `vtium console` would not enable it on. After
//! a save that failed it says why nothing was saved. `[o]` shows
//! everything the save printed, and shows the summary alone again. Enter
//! or Esc goes back to the tab.
//!
//! References:
//! - ADR-1403 D8, its note of 2026-11-28 on Save's last screen: the
//!   outcome in vtium-config's own words, with a key for the full output,
//!   which never reaches the terminal itself.
//! - ADR-1201 D5: what the step after the install enables, starts and
//!   restarts, and what a refusal of `vtium console` leaves.

use vtium_config_core::ui::Message;
use vtium_config_core::vts::{Applied, Outcome};
use vtium_config_widgets::roles::Role;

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
        }
    }

    /// The screen of a save that installed `installed` fonts of the
    /// person's own as system fonts and activated `activated` of them.
    pub fn with_fonts(mut self, installed: usize, activated: usize) -> Done {
        self.fonts = (installed, activated);
        self
    }

    /// A save that failed, with `why`, everything the step said.
    pub fn failed(why: &str) -> Done {
        Done {
            first: words::done_not_saved(why),
            saved: false,
            outcome: None,
            system: false,
            said: why.to_owned(),
            fonts: (0, 0),
            all: false,
            message: None,
        }
    }

    /// The screen, with `message` the done line the tab's message row
    /// shows once it closes.
    pub fn with_message(mut self, message: Message) -> Done {
        self.message = Some(message);
        self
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
            out.push((format!(" {}", words::DONE_HISTORY), Role::Dim));
        } else {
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
                vec![(words::DONE_ELSEWHERE.to_owned(), Role::Row)]
            };
        };
        let mut out = Vec::new();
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
            Applied::Nothing if !outcome.unread => {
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
