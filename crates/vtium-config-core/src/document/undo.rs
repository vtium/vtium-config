//! The undo history of one document. Each change to the document is one
//! [`Step`], which keeps what the document held before and after it:
//! vtium.conf's text, the font set changes, the color scheme changes, the
//! changes to the active resources and the base. Ctrl+Z puts the step's before in place, and
//! Ctrl+Y its after. A new change after an undo drops the steps the undo
//! took back, as a word processor drops them.
//!
//! The draft keeps its history beside it ([`super::steps`]), written as
//! the draft is written, so the TUI and the commands take back and make
//! again the same steps. A history whose draft no longer holds what its
//! last step left, because the draft changed outside vtium-config, is not
//! replayed ([`History::matches`]). A document that opens with changes not
//! saved and no history that matches names each of them as Save's review
//! counts it, so the top row counts them and the question before quitting
//! names them, and no step of the history holds them.
//!
//! References:
//! - ADR-1403 D11, "Undo and redo": one change is one step, redo, and undo past a Save.
//! - ADR-1206 D3, "The undo history lives in `shared`": what a step keeps.
//! - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): `vtium-config undo` and `redo` read the steps the draft keeps beside it.

use std::collections::{BTreeMap, BTreeSet};

use super::{Content, Installed};
use crate::batch::{Change, Changes};

/// One change to the document, as the history keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// The change's name, which the message line and the File menu show.
    pub name: String,
    /// What the document held before the change.
    pub before: Content,
    /// What it held after.
    pub after: Content,
}

/// The steps of one document, oldest first, and how many of them are
/// made: the steps after that many are the ones undo took back, which
/// redo makes again. The history also knows where the saved document
/// stands among its steps, so it can say how many steps the open document
/// is from it: the count not saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct History {
    steps: Vec<Step>,
    made: usize,
    /// The last step that the saved document and the open one share: the
    /// saved document itself while no new change has left it behind.
    fork: usize,
    /// The changes not saved that no step the history holds stands for,
    /// by their names: those the document opened with, and the steps
    /// between the saved document and [`History::fork`] that a change
    /// after an undo dropped, taken back.
    lost: Vec<String>,
    /// How many steps have passed since the draft last returned to
    /// the installed state. Undo can cross this point, so keep
    /// the original save point and the names of earlier changes.
    restored: Option<usize>,
}

impl History {
    /// The history of a document that opens holding the changes not saved
    /// that `changes` names. No step of this run made them, so each counts
    /// as one step before the first.
    pub fn opened(changes: Vec<String>) -> History {
        History {
            lost: changes,
            ..History::default()
        }
    }

    /// Records `step`, made after the steps made so far. The steps an undo
    /// took back go, since redo cannot make them on top of a new change.
    pub fn record(&mut self, step: Step) {
        // the saved document was past this step: the steps that led to it
        // go, and it stays that many steps away
        if self.made < self.fork {
            self.lost = self.unsaved();
            self.restored = None;
            self.fork = self.made;
        }
        self.restored = self.restored.map(|count| count.saturating_add(1));
        self.steps.truncate(self.made);
        self.steps.push(step);
        self.made = self.steps.len();
    }

    /// Find the last return to the installed state, in either direction
    /// from Save. Undoing a removal can then bring back the changes that
    /// made the removed item.
    pub(super) fn recount(&mut self, saved: impl Fn(&Content) -> bool) {
        self.restored = self.since_saved(saved);
    }

    fn since_saved(&self, saved: impl Fn(&Content) -> bool) -> Option<usize> {
        let steps = self.steps_since_save();
        if self.made >= self.fork {
            steps.iter().rev().position(|step| saved(&step.after))
        } else {
            steps.iter().position(|step| saved(&step.before))
        }
    }

    fn steps_since_save(&self) -> &[Step] {
        let at = self.fork;
        self.steps
            .get(at.min(self.made)..at.max(self.made))
            .unwrap_or_default()
    }

    /// How many steps of Undo or Redo the open document is from the saved
    /// one, counting each change it opened with as one step.
    pub fn away(&self) -> usize {
        self.restored.unwrap_or_else(|| {
            self.made
                .abs_diff(self.fork)
                .saturating_add(self.lost.len())
        })
    }

    /// The name of each change between the saved document and the open
    /// one, oldest first, as many as [`History::away`] counts.
    pub fn unsaved(&self) -> Vec<String> {
        let mut names = self.names_for_file();
        names.drain(..names.len().saturating_sub(self.away()));
        names
    }

    /// A cancelled edit still needs its name if Undo can bring it back.
    pub(super) fn names_for_file(&self) -> Vec<String> {
        let steps = self.steps_since_save();
        let named: Vec<String> = if self.made >= self.fork {
            steps.iter().map(|s| s.name.clone()).collect()
        } else {
            steps
                .iter()
                .rev()
                .map(|s| super::words::taken_back(&s.name))
                .collect()
        };
        self.lost.iter().cloned().chain(named).collect()
    }

    /// Records that the open document is now the saved one.
    pub(super) fn saved_here(&mut self) {
        self.fork = self.made;
        self.lost.clear();
        self.restored = None;
    }

    /// Marks the step Save installed when a command has since changed the draft or undone the saved step.
    pub(super) fn saved_at(&mut self, saved: &Content) -> bool {
        let states = self
            .steps
            .iter()
            .map(|step| &step.before)
            .chain(self.steps.last().map(|step| &step.after));
        let Some(fork) = states
            .enumerate()
            .filter(|(_, content)| content.holds_same(saved))
            .map(|(at, _)| at)
            .min_by_key(|at| at.abs_diff(self.made))
        else {
            return false;
        };
        self.fork = fork;
        self.lost.clear();
        self.restored = None;
        true
    }

    /// The step Ctrl+Z would take back.
    pub fn to_undo(&self) -> Option<&Step> {
        self.steps.get(self.made.checked_sub(1)?)
    }

    /// The step Ctrl+Y would make again.
    pub fn to_redo(&self) -> Option<&Step> {
        self.steps.get(self.made)
    }

    /// Counts the step to undo as taken back.
    pub(super) fn back(&mut self) {
        self.made = self.made.saturating_sub(1);
    }

    /// Counts the step to redo as made again.
    pub(super) fn forward(&mut self) {
        self.made = self.made.saturating_add(1).min(self.steps.len());
    }

    /// Every step, oldest first.
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// How many steps are made, which undo can take back.
    pub fn made(&self) -> usize {
        self.made
    }

    /// What the document holds where the history stands: the content the
    /// last step made left, or with every step taken back, what the first
    /// one found; `None` for a history of no step.
    pub fn current(&self) -> Option<&Content> {
        match self.made.checked_sub(1) {
            Some(last) => self.steps.get(last).map(|s| &s.after),
            None => self.steps.first().map(|s| &s.before),
        }
    }

    /// Whether `draft`, what the draft holds now, is where the history
    /// stands ([`Content::holds_same`]), so its steps can be taken back and
    /// made again. A history of no step matches any draft.
    pub fn matches(&self, draft: &Content) -> bool {
        self.current().is_none_or(|c| c.holds_same(draft))
    }

    /// How many steps the saved document and the open one share.
    pub(super) fn fork(&self) -> usize {
        self.fork
    }

    /// Reads the history from the file's records. A count past the last step gives `None`.
    pub(super) fn of_parts(
        steps: Vec<Step>,
        made: usize,
        fork: usize,
        lost: Vec<String>,
        restored: Option<usize>,
    ) -> Option<History> {
        if restored.is_some_and(|count| count >= made.abs_diff(fork)) {
            return None;
        }
        let mut history = (made <= steps.len() && fork <= steps.len()).then_some(History {
            steps,
            made,
            fork,
            lost,
            restored,
        })?;
        // The file alone can recognize exact copies of the saved draft.
        // Opening it also checks the files installed on this machine.
        if history.lost.is_empty()
            && let Some(saved) = history
                .steps
                .get(fork)
                .map(|s| &s.before)
                .or_else(|| history.steps.last().map(|s| &s.after))
        {
            history.restored = history.since_saved(|c| c.holds_same(saved));
        }
        Some(history)
    }

    /// Changes what every step keeps before and after it with `f`.
    pub(super) fn rebase(&mut self, mut f: impl FnMut(&mut Content)) {
        for step in &mut self.steps {
            f(&mut step.before);
            f(&mut step.after);
        }
    }
}

/// Counts `content`'s font set changes, color scheme changes and changes
/// to the active resources again after a save: they were counted against
/// `was`, what the system held before the save, and the save installed
/// `saved`'s changes to the active resources and left `now` installed. A
/// font set, a scheme or a resource that `content` holds as the save
/// installed it is then no change, and one that `content` holds as the
/// system held it before the save is now a change back. So undoing past a
/// save brings back what the document held then, as a change that is not
/// saved. A font the save installed as a system font stays installed, so
/// no step keeps its install.
pub(super) fn rebase(content: &mut Content, saved: &Changes, was: &Installed, now: &Installed) {
    let sets = &mut content.font_sets;
    rebase_files(&mut sets.kept, &mut sets.removed, &was.frits, &now.frits);
    let schemes = &mut content.schemes;
    rebase_files(
        &mut schemes.kept,
        &mut schemes.removed,
        &was.schemes,
        &now.schemes,
    );
    // a font the save installed as a system font stays installed, so no
    // step installs it again or takes the install back
    for (source, target) in saved.installs() {
        if content.active.install_of(source) == Some(target) {
            content.active.set_install(source.to_path_buf(), None);
        }
    }
    // a resource is active or not, so the save's change tells what the
    // system held before it
    for (path, installed) in saved.iter() {
        let path = path.to_path_buf();
        let back = match installed {
            Change::Activate => Change::Deactivate,
            Change::Deactivate => Change::Activate,
        };
        match content.active.get(&path) {
            Some(c) if c == installed => content.active.set(path, None),
            Some(_) => {}
            None => content.active.set(path, Some(back)),
        }
    }
}

/// Counts a document's changes to one kind of installed file again after a
/// save, for font sets and color schemes alike: `kept` holds each file the
/// document adds or replaces, with its text, and `removed` each it removes.
/// They were counted against `was`, the files installed before the save,
/// and `now` holds the files installed after it.
fn rebase_files(
    kept: &mut BTreeMap<String, String>,
    removed: &mut BTreeSet<String>,
    was: &BTreeMap<String, Vec<u8>>,
    now: &BTreeMap<String, Vec<u8>>,
) {
    // each file as the document would leave the system, then counted
    // against what the save left installed
    let mut names: BTreeSet<String> = kept.keys().chain(removed.iter()).cloned().collect();
    names.extend(
        was.iter()
            .filter(|(n, b)| now.get(*n) != Some(*b))
            .map(|(n, _)| n.clone()),
    );
    names.extend(now.keys().filter(|n| !was.contains_key(*n)).cloned());
    for name in names {
        let wanted: Option<Vec<u8>> = match kept.get(&name) {
            Some(text) => Some(text.clone().into_bytes()),
            None if removed.contains(&name) => None,
            None => was.get(&name).cloned(),
        };
        kept.remove(&name);
        removed.remove(&name);
        match wanted {
            Some(bytes) if now.get(&name) != Some(&bytes) => {
                // a file that is not UTF-8 text came from the disk and
                // cannot be a draft's change; the store refuses it too
                if let Ok(text) = String::from_utf8(bytes) {
                    kept.insert(name, text);
                }
            }
            None if now.contains_key(&name) => {
                removed.insert(name);
            }
            _ => {}
        }
    }
}
