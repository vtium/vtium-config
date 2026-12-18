//! Activate needed fonts: every font the configuration uses that is installed
//! and trusted but not active goes into the document's batch as one
//! change, through the one change function, so Undo takes it back as one
//! step and Save makes it real. Nothing is activated outside Save.
//!
//! Each font goes in as Space on one font puts it in, an activation of
//! its path in the document's changes to the active resources, and the
//! install then adds a line to batch.conf only where no list would
//! activate the path ([`crate::batch::applied`]). A font turned off on
//! purpose stays off, a font that fails the trust rule or is missing is
//! never activated, and the message counts each kind apart.
//!
//! References:
//! - ADR-1205 D4, "Fonts a configuration uses but has not activated": Activate needed fonts as one change through the normal activation path, and fonts turned off on purpose staying off.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated": the action's count, its message, a look's own action, and the Problems list's line and question.

use std::path::PathBuf;

use crate::batch::Change as Batch;
use crate::document::{Change, Documents, Done, Edit};
use crate::ui::{Change as UiChange, Command, Message};

use super::{State, Used};

pub mod words;

/// Which fonts the action activates: every font the configuration uses,
/// as the Fonts tab's `[A]` and the Problems list do, or one look's, the
/// top level's for `None`, as a look's card does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope<'a> {
    All,
    Look(Option<&'a str>),
}

/// What Activate needed fonts did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Activated {
    /// The files it activated in the document, in the walk's order.
    pub activated: Vec<PathBuf>,
    /// How many fonts turned off on purpose it left off.
    pub turned_off: usize,
    /// Each font it cannot activate, by name, with the reason: the check
    /// it failed, or that it is not installed.
    pub cannot: Vec<(String, String)>,
    /// Each font in the person's home folder, once by name, which an
    /// install for everyone activates and no trust rule refuses.
    pub home: Vec<String>,
}

/// Activates in the open document every font in `used`, within `scope`,
/// that is installed and trusted but not active, as one change. `Err` is
/// the document's refusal, and leaves the document as it was. With
/// nothing to activate, the document is left as it was and the result
/// activates nothing.
pub fn activate(
    documents: &mut Documents,
    used: &Used,
    scope: Scope<'_>,
) -> Result<Activated, String> {
    let done = Activated::within(used, scope);
    let Some(change) = done.change() else {
        return Ok(done);
    };
    match documents.change(change)? {
        Done::Made => Ok(done),
        // the document already activates each of them
        Done::Same => Ok(Activated {
            activated: Vec::new(),
            ..done
        }),
    }
}

impl Activated {
    /// Restrict the activation to one look when it comes from its card.
    pub fn within(used: &Used, scope: Scope<'_>) -> Self {
        match scope {
            Scope::All => Self::of(used),
            Scope::Look(look) => Self::of(&used.of_look(look)),
        }
    }

    /// What Activate needed fonts does with the fonts `used`: it activates each
    /// font that is installed and trusted but not active, leaves each font
    /// turned off on purpose off, and cannot activate a font that fails
    /// the trust rule or is missing, nor a font in the home folder, which
    /// it names once however many files it has. A font the font sets draw without by
    /// design ([`super::Font::optional_absent`]) counts as none of these.
    pub fn of(used: &Used) -> Activated {
        let mut done = Activated {
            activated: used.to_activate(),
            home: used.in_home(),
            ..Activated::default()
        };
        for font in used.fonts.iter().filter(|f| !f.optional_absent()) {
            match &font.state {
                State::TurnedOff(_) => done.turned_off = done.turned_off.saturating_add(1),
                State::FailsTrust { own: true, .. } => {}
                state => {
                    if let Some(why) = state.reason() {
                        done.cannot.push((font.name(), why.to_owned()));
                    }
                }
            }
        }
        done
    }

    /// The TUI's message and the single draft edit for this activation.
    /// The message goes first so the editor can replace it if the draft
    /// refuses the change.
    pub fn commands(&self) -> Vec<Command> {
        let mut commands = vec![Command::Change(UiChange::Say(self.message()))];
        if let Some(change) = self.change() {
            commands.push(Command::Change(UiChange::Document(change)));
        }
        commands
    }

    /// The one change that activates the fonts, which Undo takes back as
    /// one step; `None` where there is nothing to activate.
    pub fn change(&self) -> Option<Change> {
        if self.activated.is_empty() {
            return None;
        }
        let edits = self
            .activated
            .iter()
            .map(|path| Edit::Active {
                path: path.clone(),
                change: Some(Batch::Activate),
            })
            .collect();
        Some(Change::new(
            words::step(self.activated.len()),
            Edit::All(edits),
        ))
    }

    /// The message line after the action, one line at 80 columns, with
    /// the fonts it cannot activate and why behind `[F1]`, where there
    /// are any. The line names the fonts it activated, then those turned
    /// off on purpose and those it cannot activate, each counted apart.
    /// The fonts in the home folder count among those it cannot activate,
    /// and `[F1]` names them in one line, with what installs them.
    /// Where the line would name both, it says so in fewer words, and the
    /// hint that Undo takes the change back goes, as the action bar shows
    /// `[Ctrl+Z] Undo` beside it.
    pub fn message(&self) -> Message {
        let cannot = self.cannot.len().saturating_add(self.home.len());
        let (n, off) = (self.activated.len(), self.turned_off);
        let lead = match n {
            0 => words::NOTHING.to_owned(),
            n => words::activated(n),
        };
        let line = match (off, cannot) {
            (0, 0) if n == 0 => words::ALL_ACTIVE.to_owned(),
            (0, 0) => format!("{lead} {}", words::UNDO),
            (off, 0) => format!("{lead} {}", words::stays_off(off)),
            (0, cannot) => format!("{lead} {}", words::cannot(cannot, n > 0)),
            (off, cannot) => words::both(n, off, cannot),
        };
        let more = (cannot > 0).then(|| {
            let mut lines: Vec<String> = self
                .cannot
                .iter()
                .map(|(font, why)| format!("{font}: {why}"))
                .collect();
            if !self.home.is_empty() {
                lines.push(words::in_home(&self.home.join(", ")));
            }
            lines.join("\n")
        });
        Message { line, more }
    }
}
