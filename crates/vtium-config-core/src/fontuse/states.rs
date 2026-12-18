//! The state of one font file that a configuration uses, how vtium-config
//! judges it, and the marks every screen shows for it.
//!
//! A file is judged against the open document's batch: what vtium reads
//! from batch.conf and the lists of both `batch.d` folders, less what
//! batch.conf turns off, with the document's own changes to the active
//! resources over it. The trust rule's verdict comes from the scan of the
//! font folders, which judged each file once when vtium-config started,
//! so a judgement opens no file.
//!
//! References:
//! - ADR-1205 D4, "Fonts a configuration uses but has not activated": the five states and how each is found.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated": the marks, their words and their color roles.

use std::path::{Path, PathBuf};

use vtium_config_widgets::roles::Role;

use crate::batch::{Change, Changes};

use super::{Machine, words};

/// How a font that is installed and trusted was turned off on purpose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Off {
    /// A `-PATH` line of batch.conf turns it off.
    BatchFile,
    /// Root's entry at this path, in `/etc/vtium/batch.d/`, turns off or
    /// replaces the package's list that names the font.
    List(PathBuf),
    /// The open document deactivates it, which Save makes real.
    Document,
}

/// Where one font file that the configuration uses stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// The batch holds the file, or the document activates it, and the
    /// file passes the trust rule.
    Active,
    /// The file is installed and passes the trust rule, but nothing in the
    /// batch lists it, so the configuration draws without it. Activate
    /// needed fonts activates it.
    NotActive,
    /// The file is installed and passes the trust rule, and root turned it
    /// off, or the document does. Activate needed fonts leaves it off.
    TurnedOff(Off),
    /// A file of the font is installed but fails the trust rule. `check`
    /// names the file and the check it failed, in the words of `vtium
    /// check-config`. `own` is set for a file in the person's own folders,
    /// where vtium takes no font until it is installed for everyone. Such
    /// a file is no trust problem: its `check` is
    /// [`crate::words::OWN_FOLDER`], and [`Counts`] counts it apart.
    FailsTrust { check: String, own: bool },
    /// No file of the font is installed: the reason is
    /// [`crate::batch::words::NOT_INSTALLED`], the words `vtium config
    /// active` prints for a listed file that is not at its path.
    Missing,
}

/// The mark of a look, or of the configuration, whose fonts are not all
/// active, as in `My-Look · 2 fonts not active`.
pub const NOT_ALL_ACTIVE: (&str, Role) = (words::NOT_ALL_ACTIVE, Role::Warning);

impl State {
    /// The mark every screen shows for the state, in one or two parts,
    /// each with its color role. The words carry the meaning, so the mark
    /// reads the same without color: `● active`, `○ not active`, `○
    /// turned off on purpose`, `○ not active · fails trust`, `not usable
    /// yet` and `✗ missing`.
    pub fn mark(&self) -> Vec<(&'static str, Role)> {
        match self {
            State::Active => vec![(words::ACTIVE, Role::Active)],
            State::NotActive => vec![(words::NOT_ACTIVE, Role::Inactive)],
            State::TurnedOff(_) => vec![(words::TURNED_OFF, Role::Inactive)],
            State::FailsTrust { own: true, .. } => vec![(words::NOT_USABLE_YET, Role::Warning)],
            State::FailsTrust { own: false, .. } => vec![
                (words::NOT_ACTIVE_BESIDE, Role::Inactive),
                (words::FAILS_TRUST, Role::Warning),
            ],
            State::Missing => vec![(words::MISSING, Role::Missing)],
        }
    }

    /// The mark's words, its parts joined, as a line without color shows
    /// them.
    pub fn words(&self) -> String {
        self.mark().into_iter().map(|(w, _)| w).collect()
    }

    /// Why the font cannot be activated, for the list behind `[F1]`: the
    /// check it failed, or that it is not installed. `None` for a font
    /// that is active, not active or turned off on purpose.
    pub fn reason(&self) -> Option<&str> {
        match self {
            State::FailsTrust { check, .. } => Some(check),
            State::Missing => Some(crate::batch::words::NOT_INSTALLED),
            _ => None,
        }
    }
}

/// How many fonts a configuration, or one look, uses in each state but
/// active.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// The fonts Activate needed fonts activates.
    pub not_active: usize,
    /// The fonts turned off on purpose, which Activate needed fonts leaves off
    /// and the Problems list does not warn of.
    pub turned_off: usize,
    /// The fonts installed for everyone that fail the trust rule.
    pub fails_trust: usize,
    /// The fonts in the person's home folder, which vtium draws once they
    /// are installed for everyone.
    pub home: usize,
    pub missing: usize,
}

impl Counts {
    /// Whether every font is active, so the look or the configuration
    /// carries no mark of its own.
    pub fn all_active(&self) -> bool {
        *self == Counts::default()
    }

    /// The fonts Activate needed fonts cannot activate, which its message
    /// counts as "more": those in the home folder among them, which an
    /// install for everyone activates.
    pub fn cannot(&self) -> usize {
        self.fails_trust
            .saturating_add(self.home)
            .saturating_add(self.missing)
    }
}

/// The state of the font file at `path` against `machine` and the
/// document's changes to the active resources `changes`, the one rule for
/// a file a font set of the document names and for a file the Fonts tab
/// lists that none names. The scan's trust mark stands for a file the
/// scan found, and `machine.judge` judges any other. A font of the
/// person's own that is a system font too stands as its system copy
/// does: the copy the document installs, which is active where the
/// document activates it and else not active, or a copy with the same
/// bytes that the system fonts folder holds already, judged as any system
/// font is.
pub fn judge(path: &Path, changes: &Changes, machine: &Machine<'_>) -> State {
    let found = machine.fonts.file(path);
    if found.is_none()
        && let Err(error) = std::fs::symlink_metadata(path)
    {
        // Save checks the destination before copying the font. A file
        // already there still has to pass the normal trust check below.
        if error.kind() == std::io::ErrorKind::NotFound
            && machine
                .fonts
                .file(crate::fontset::original(changes, path))
                .is_some_and(|f| f.resource.own)
        {
            return staged(path, changes);
        }
        return State::Missing;
    }
    let (trust, own) = match found {
        Some(f) => (f.resource.trust.clone(), f.resource.own),
        None => ((machine.judge)(path), false),
    };
    if own {
        if let Some(target) = changes.install_of(path) {
            return staged(target, changes);
        }
        if let Some(copy) = (machine.copy)(path).filter(|c| c != path) {
            return system(&copy, changes, machine);
        }
    }
    // a font in the person's own folder is no trust problem, whatever
    // the trust rule says of the folder: vtium draws only fonts installed
    // for everyone
    if own {
        return State::FailsTrust {
            check: crate::words::OWN_FOLDER.to_owned(),
            own,
        };
    }
    if let Err(check) = trust {
        return State::FailsTrust { check, own };
    }
    activation(path, changes, machine)
}

/// Installing a home font and activating its system copy are separate choices.
fn staged(target: &Path, changes: &Changes) -> State {
    match changes.get(target) {
        Some(Change::Activate) => State::Active,
        _ => State::NotActive,
    }
}

/// The system copy that stands for the font file at `path`, where it is a
/// font of the person's own that is a system font too: the copy the
/// document installs, else a copy with the same bytes that the system
/// fonts folder holds already. Space and Activate needed fonts activate this
/// copy in the font's place, since vtium takes no font from the person's
/// own folders. `None` for any other file.
pub fn copy_of(path: &Path, changes: &Changes, machine: &Machine<'_>) -> Option<PathBuf> {
    let own = machine.fonts.file(path).is_some_and(|f| f.resource.own);
    if !own {
        return None;
    }
    match changes.install_of(path) {
        Some(target) => Some(target.to_path_buf()),
        None => (machine.copy)(path).filter(|c| c != path),
    }
}

/// The state of the system copy at `copy` of a font of the person's own:
/// its trust as the scan or `machine.judge` found it, then its
/// activation.
fn system(copy: &Path, changes: &Changes, machine: &Machine<'_>) -> State {
    let trust = match machine.fonts.file(copy) {
        Some(f) => f.resource.trust.clone(),
        None => (machine.judge)(copy),
    };
    match trust {
        Err(check) => State::FailsTrust { check, own: false },
        Ok(()) => activation(copy, changes, machine),
    }
}

/// Where the trusted file at `path` stands in the document's batch: the
/// document's own change to it, else the system's batch.
fn activation(path: &Path, changes: &Changes, machine: &Machine<'_>) -> State {
    match changes.get(path) {
        Some(Change::Activate) => State::Active,
        Some(Change::Deactivate) => State::TurnedOff(Off::Document),
        None if machine.view.batch().holds(path) => State::Active,
        None => match machine.view.off(path) {
            Some(crate::batch::Off::BatchFile) => State::TurnedOff(Off::BatchFile),
            Some(crate::batch::Off::List(by)) => State::TurnedOff(Off::List(by)),
            None => State::NotActive,
        },
    }
}
