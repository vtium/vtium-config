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
//! neither `undo` nor the TUI replays them. [`Before`] reads the installed
//! vtium.conf too, and a command ended the steps where the installed file
//! changed while it ran and now holds the draft's text. That is what a
//! command did, whatever its words or its exit status: a dry run installs
//! nothing and keeps the steps, and an install that went through and then
//! failed ends them.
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
    /// The installed vtium.conf's text, `Some(None)` when none is
    /// installed, and `None` when it cannot be read.
    installed: Option<Option<String>>,
}

impl Before {
    /// What the current draft of `session` and the installed vtium.conf
    /// hold before a command runs. It reads and never makes a draft, so a
    /// command that makes the first draft records what it made against the
    /// installed file.
    pub fn read(session: &Session<'_>) -> Before {
        let name = session.store.settings().ok().and_then(|s| s.draft);
        let content = name
            .as_deref()
            .and_then(|name| desk(session).read(name).ok().flatten());
        Before {
            name,
            content,
            installed: session.installed().ok(),
        }
    }

    /// Records the change the command `words` made to the current draft
    /// as one step, once the command ended. A command that left another
    /// draft current, changed nothing, or recorded its own step records
    /// nothing here; one that installed the draft ends the steps. Nothing
    /// here fails the command: a step that cannot be written leaves the
    /// steps kept before, which then no longer match the draft and are not
    /// replayed.
    pub fn record(self, session: &Session<'_>, words: &[String]) {
        let mut desk = desk(session);
        let Some(name) = session.store.settings().ok().and_then(|s| s.draft) else {
            return;
        };
        if self.name.as_deref().is_some_and(|n| n != name) {
            return;
        }
        let Ok(Some(after)) = desk.read(&name) else {
            return;
        };
        if let (Some(was), Ok(now)) = (&self.installed, session.installed())
            && *was != now
            && now.as_deref() == Some(after.text.as_str())
        {
            let _ = desk.keep_steps(&name, None);
            return;
        }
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

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;
    use crate::scratch::Scratch;

    const INSTALLED: &str = "version = 1\nfont-size = 12\n";

    /// A command's step is recorded whatever its exit status, and a
    /// command that installed the draft ends the steps, whatever its exit
    /// status: here the install wrote the installed file and then failed.
    #[test]
    fn a_command_that_installed_the_draft_ends_the_steps_whatever_its_status() {
        let dir = Scratch::new("command-step-install");
        let etc = dir.join("etc");
        std::fs::create_dir_all(&etc).unwrap();
        std::fs::write(etc.join("vtium.conf"), INSTALLED).unwrap();
        let paths = crate::places::Paths {
            configdir: etc.clone(),
            frits: Err("no font sets here".to_owned()),
            drafts: dir.join("bundles"),
            sudo: "sudo".into(),
            vtium: "vtium".into(),
            helper: crate::specimen::Helper::at(dir.join("no-helper")),
            sys: dir.join("sys"),
        };
        let store = crate::store::Store {
            config: dir.join("config"),
            state: dir.join("state"),
        };
        let session = Session {
            store: store.clone(),
            paths: &paths,
        };
        let (name, _) = session.current().unwrap();
        let words = ["set".to_owned()];
        let before = Before::read(&session);
        store
            .write_draft(&name, &format!("{INSTALLED}mouse\n"))
            .unwrap();
        before.record(&session, &words);
        assert!(store.read_steps(&name).unwrap().is_some(), "a step");
        // the install writes the draft's text into /etc and then fails
        let before = Before::read(&session);
        let text = format!("{INSTALLED}mouse\nfont-size = 14\n");
        store.write_draft(&name, &text).unwrap();
        std::fs::write(etc.join("vtium.conf"), &text).unwrap();
        before.record(&session, &words);
        assert_eq!(store.read_steps(&name).unwrap(), None, "the steps end");
    }
}
