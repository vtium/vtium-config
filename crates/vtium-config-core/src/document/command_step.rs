//! The step a command makes. Each command that changes the current draft
//! makes one step of the draft's undo history, as each change in the TUI
//! does, so `vtium-config undo` and the TUI's Ctrl+Z take it back. A
//! command that changes the draft through [`super::Documents`] records its
//! own step, named in the TUI's words. For every other command,
//! [`Before`] reads the draft before the command runs and records what
//! the command changed as one step once it ends, named for what changed.
//!
//! An install ends the steps: the draft is then the installed file, and
//! the steps kept before it would take back what is installed now, so
//! neither `undo` nor the TUI replays them. A command that installs and
//! fails leaves them, with the change it made recorded as a step.
//!
//! References:
//! - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): every change to the draft, from the TUI or from a command, is one step that `vtium-config undo` takes back.
//! - ADR-1403 D11, "Undo and redo": one change is one step.

use super::{Base, Content, Desk, Document, History, OnDisk, Step};
use crate::drafts::Session;

/// What the current draft held before a command ran.
#[derive(Debug)]
pub struct Before {
    /// The current draft's name, `None` when no draft was current.
    name: Option<String>,
    /// What it held, `None` when no draft was current.
    content: Option<Content>,
    /// Whether the command installs the draft once it has changed it.
    installs: bool,
}

impl Before {
    /// What the current draft of `session` holds before a command runs,
    /// which `installs` when it ends well. It reads and never makes a
    /// draft, so a command that makes the first draft records what it made
    /// against the installed file.
    pub fn read(session: &Session<'_>, installs: bool) -> Before {
        let name = session.store.settings().ok().and_then(|s| s.draft);
        let content = name
            .as_deref()
            .and_then(|name| desk(session).read(name).ok().flatten());
        Before {
            name,
            content,
            installs,
        }
    }

    /// Records the change the command made to the current draft as one
    /// step, once the command ended with the exit status `status`. A
    /// command that left another draft current, changed nothing, or
    /// recorded its own step records nothing here; an install that went
    /// through ends the steps. Nothing here fails the command: a step that
    /// cannot be written leaves the steps kept before, which then no
    /// longer match the draft and are not replayed.
    pub fn record(self, session: &Session<'_>, status: u8, words: &[String]) {
        let mut desk = desk(session);
        let Some(name) = session.store.settings().ok().and_then(|s| s.draft) else {
            return;
        };
        if self.name.as_deref().is_some_and(|n| n != name) {
            return;
        }
        if self.installs && status == 0 {
            let _ = desk.keep_steps(&name, None);
            return;
        }
        let Ok(Some(after)) = desk.read(&name) else {
            return;
        };
        let installed = OnDisk::installed(session).unwrap_or_default();
        let mut before = self.content.unwrap_or_else(|| Content {
            text: installed
                .text
                .clone()
                .unwrap_or_else(|| crate::drafts::HEADER.to_owned()),
            base: Base::of(installed.text.as_deref()),
            ..Content::default()
        });
        // a draft that had no base gets one on its first read, which is no
        // change of the command's
        if before.base.hash.is_none() {
            before.base.clone_from(&after.base);
        }
        let same = before.text == after.text
            && before.font_sets == after.font_sets
            && before.schemes == after.schemes
            && before.active == after.active;
        let kept = desk.steps(&name).ok().flatten().unwrap_or_default();
        if same || (!kept.steps().is_empty() && kept.matches(&after)) {
            return;
        }
        let mut history = if kept.matches(&before) && !kept.steps().is_empty() {
            kept
        } else {
            History::opened(Document::new(name.clone(), before.clone(), installed).changes_named())
        };
        let names = after.changes_from(&before);
        let step = if names.is_empty() {
            super::words::command_change(&words.join(" "))
        } else {
            names.join(", ")
        };
        history.record(Step {
            name: step,
            before,
            after,
        });
        let _ = desk.keep_steps(&name, Some(&history));
    }
}

/// The desk of `session`'s store.
fn desk(session: &Session<'_>) -> OnDisk {
    OnDisk::new(session.store.clone(), session.installed_path())
}
