//! Save's question whether to restart vtium, before sudo: why a restart
//! is needed, which is the keys that wait for one and the VTs whose vtium
//! cannot reload, what a yes starts and restarts and what a restart does
//! to the sessions, what a no leaves for later, and what happens either
//! way: each vtium that can reload applies the new file, and vtium-config
//! enables vtium on the VTs the heads name. `[y]` and `[n]` save with the
//! answer, which the install bundle records, and Esc goes back to the
//! review without saving.
//!
//! References:
//! - ADR-1406 D9: the question narrows to the keys that wait for a
//!   restart and the VTs whose vtium cannot reload, and names those keys.
//! - ADR-1403 D8, its note of 2026-11-28 on Save's last screen: the
//!   question before sudo, the answer in the bundle, and the TUI stepping
//!   aside only for sudo's password.
//! - ADR-1201 D5, "The VTs a head names, and the restart that applies the
//!   file": what vtium-config enables, starts and restarts, and what a
//!   restart keeps and loses.

use vtium_config_core::draft::Accepts;
use vtium_config_core::vts::Question;
use vtium_config_widgets::roles::Role;

use super::review::Review;
use super::words;

/// The question, with what the person accepted on the review and the
/// review Esc goes back to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Restart {
    question: Question,
    /// What the person accepted from the check, which the save keeps.
    accepts: Accepts,
    /// Whether sudo asks for the password after the answer.
    sudo: bool,
    /// The review Esc goes back to.
    from: Review,
}

impl Restart {
    /// The question `question`, asked after the person saved the review
    /// `from` accepting `accepts`; `sudo` where sudo then asks for the
    /// password.
    pub fn new(question: Question, accepts: Accepts, sudo: bool, from: Review) -> Restart {
        Restart {
            question,
            accepts,
            sudo,
            from,
        }
    }

    /// What the person accepted from the check before the question.
    pub fn accepts(&self) -> Accepts {
        self.accepts
    }

    /// The review Esc goes back to.
    pub fn back(&self) -> Review {
        self.from.clone()
    }

    /// The screen's lines: the question, why it is asked, what each
    /// answer does, and what happens either way.
    pub fn lines(&self) -> Vec<(String, Role)> {
        let q = &self.question;
        let mut out = vec![(format!(" {}", words::RESTART_TITLE), Role::Heading)];
        if !q.keys.is_empty() {
            out.push((format!(" {}", words::restart_keys(&q.keys)), Role::Dim));
        }
        if !q.cannot_reload.is_empty() {
            out.push((
                format!(" {}", words::restart_old(&q.cannot_reload)),
                Role::Dim,
            ));
        }
        if q.keys.is_empty() && q.cannot_reload.is_empty() {
            out.push((format!(" {}", words::RESTART_WHY), Role::Dim));
        }
        out.extend([
            (String::new(), Role::Row),
            (
                format!(" {}", words::restart_yes(&q.start, &q.restart)),
                Role::Row,
            ),
        ]);
        if !q.restart.is_empty() {
            out.push((format!(" {}", words::RESTART_KEEPS), Role::Dim));
        }
        for (vt, other) in &q.ends {
            out.push((
                format!(" {}", words::restart_ends(*vt, other)),
                Role::Warning,
            ));
        }
        out.push((format!(" {}", words::RESTART_NO), Role::Row));
        if !q.reload.is_empty() || !q.enable.is_empty() {
            out.push((String::new(), Role::Row));
        }
        if !q.reload.is_empty() {
            out.push((format!(" {}", words::restart_reloads(&q.reload)), Role::Dim));
        }
        if !q.enable.is_empty() {
            out.push((format!(" {}", words::restart_enables(&q.enable)), Role::Dim));
        }
        if self.sudo {
            out.push((String::new(), Role::Row));
            out.push((format!(" {}", words::RESTART_SUDO), Role::Dim));
        }
        out
    }
}
