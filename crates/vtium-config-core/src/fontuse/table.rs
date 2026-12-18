//! The font states every screen of the TUI reads: the state of each font
//! file the scan found, the fonts the open document uses with their states
//! and users, and the counts, worked out in one function and kept once in
//! the shared state.
//!
//! [`FontStates`] holds what the states judge from besides the document
//! and the scan: the system's batch, the layers' folder, kbd's folders and
//! the trust rule's user, as the loop read them ([`FontReads`]). Its
//! [`FontStates::refresh`] works the states out again when the document,
//! the fonts found or what the loop read has changed since the last time,
//! which it tells by their stamps ([`crate::stamp`]), and otherwise
//! leaves them as they are. Update calls it after each message, so the
//! Fonts tab, the Looks tab, the install's question, the tryout's guard
//! and the Problems list read the same states, and none of them judges a
//! font or keeps a copy of a state. A refresh reads no font folder: the
//! scan holds the fonts, and only a font set's layers, a kbd font, a file
//! the scan did not find and a system copy's metadata are looked up on
//! disk.
//!
//! References:
//! - ADR-1206 D2, its note of 2026-11-28: `shared` holds the font states, one step of update recomputes them, and no tab keeps a copy.
//! - ADR-1205 D4, "Fonts a configuration uses but has not activated": the walk, its five states, and walking again after each change, never on a keypress.
//! - ADR-1206 D10, "Responsive on a small board": no scan of the font folders on a keypress.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::batch::{Folders, Start, View};
use crate::document::{Document, Documents};
use crate::found::{Fonts, Found};
use crate::stamp::Stamp;
use crate::ui::shared::FontReads;

use super::{Copies, Counts, Machine, State, Used, User};

/// The font states for one state of the document and of the machine.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    /// The fonts the document uses, each with its state and users.
    pub used: Used,
    /// The state of each file the scan found, in the scan's order.
    files: Vec<State>,
    /// Where each file the document uses sits in `used`.
    used_at: BTreeMap<PathBuf, usize>,
    /// The system copy that stands for each font of the person's own the
    /// scan found that is a system font too ([`super::copy_of`]).
    copies: BTreeMap<PathBuf, PathBuf>,
    /// How many of the fonts the document uses are in each state but
    /// active.
    pub counts: Counts,
}

impl Table {
    /// The states of `document`'s fonts and of every file in `fonts`,
    /// judged against `machine`.
    pub fn of(document: &Document, fonts: &Fonts, machine: &Machine<'_>) -> Table {
        let used = Used::of(document, machine);
        let used_at: BTreeMap<PathBuf, usize> = used
            .fonts
            .iter()
            .enumerate()
            .filter_map(|(i, f)| f.path.clone().map(|p| (p, i)))
            .collect();
        let changes = &document.content().active;
        let copies = fonts
            .files()
            .iter()
            .filter(|f| f.resource.own)
            .filter_map(|f| {
                let copy = super::copy_of(f.path(), changes, machine)?;
                Some((f.path().to_path_buf(), copy))
            })
            .collect();
        let files = fonts
            .files()
            .iter()
            .map(
                |f| match used_at.get(f.path()).and_then(|&u| used.fonts.get(u)) {
                    Some(font) => font.state.clone(),
                    None => super::judge(f.path(), changes, machine),
                },
            )
            .collect();
        Table {
            counts: used.counts(),
            used,
            files,
            used_at,
            copies,
        }
    }

    /// The path Space and Activate needed fonts act on for the font file at
    /// `path`: the system copy that stands for a font of the person's own,
    /// else `path` itself.
    pub fn acting<'a>(&'a self, path: &'a Path) -> &'a Path {
        self.copies.get(path).map_or(path, PathBuf::as_path)
    }

    /// The state of the file numbered `i` among the files the scan found.
    pub fn file(&self, i: usize) -> Option<&State> {
        self.files.get(i)
    }

    /// Where the file at `path` sits among the fonts the document uses.
    pub fn used_at(&self, path: &Path) -> Option<usize> {
        self.used_at.get(path).copied()
    }

    /// The users of the file at `path`, where the document uses it.
    pub fn users(&self, path: &Path) -> &[User] {
        self.used_at(path)
            .and_then(|u| self.used.fonts.get(u))
            .map_or(&[], |f| f.users.as_slice())
    }
}

/// The font states of the shared state, with what they judge from besides
/// the document and the scan.
#[derive(Debug, Default)]
pub struct FontStates {
    /// What the loop read of the machine, `None` until it has.
    reads: Option<FontReads>,
    /// How many times the loop has handed what it read.
    read: u64,
    /// The system copies of the person's own fonts found so far.
    copies: Copies,
    /// The stamps of the document and of the fonts found, and the read,
    /// that the table was worked out for; `None` before the first time.
    judged: Option<(Stamp, Stamp, u64)>,
    /// How many times the table was worked out.
    revision: u64,
    table: Arc<Table>,
}

impl FontStates {
    /// Puts `reads`, what the loop read of the machine, in place of what
    /// the states judged from, so the next refresh works them out again.
    pub fn read(&mut self, reads: FontReads) {
        self.reads = Some(reads);
        self.read = self.read.wrapping_add(1);
    }

    /// What the loop read of the machine, `None` until it has.
    pub fn reads(&self) -> Option<&FontReads> {
        self.reads.as_ref()
    }

    /// The system copies of the person's own fonts found so far, which a
    /// pick of a font judges the fonts against, as the states do.
    pub fn copies(&self) -> &Copies {
        &self.copies
    }

    /// The batch the system holds, with the packages' and root's lists,
    /// as the loop last read it; `None` until it has.
    pub fn batch(&self) -> Option<&View> {
        self.reads.as_ref().map(|r| &r.view)
    }

    /// Whether the batch the system holds lists `path`, the document's
    /// own changes aside; `false` until the loop has read the batch.
    pub fn held(&self, path: &Path) -> bool {
        self.batch().is_some_and(|v| v.batch().holds(path))
    }

    /// Whether the installed batch already holds the file the trial needs.
    /// A replacement keeps the same path, but Save still has to copy the new font.
    pub(crate) fn held_for_trial(&self, path: &Path, changes: &crate::batch::Changes) -> bool {
        self.held(path) && !changes.installs().any(|(_, target)| target == path)
    }

    /// Works the states out again for the open document of `documents`
    /// and the resources `found`, where either or what the loop read
    /// changed since the last time, and returns whether it did. Before
    /// the loop has read the machine, every font is judged against a batch
    /// that activates nothing, so each one that is installed shows as not
    /// active.
    pub fn refresh(&mut self, documents: &Documents, found: &Found) -> bool {
        let key = (documents.stamp(), found.fonts.stamp(), self.read);
        if self.judged == Some(key) {
            return false;
        }
        let unread;
        let reads = match &self.reads {
            Some(reads) => reads,
            None => {
                unread = FontReads::unread(found.places.as_ref().map_or(0, |p| p.euid));
                &unread
            }
        };
        let table = with_machine(reads, &found.fonts, &self.copies, |machine| {
            Table::of(documents.document(), &found.fonts, machine)
        });
        self.table = Arc::new(table);
        self.judged = Some(key);
        self.revision = self.revision.wrapping_add(1);
        true
    }

    /// How many times the states were worked out, so a screen that keeps
    /// what it built from them knows when to build it again.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// The states, shared: a screen that builds from them holds this one
    /// value, not a copy.
    pub fn table(&self) -> &Arc<Table> {
        &self.table
    }

    /// The fonts the document uses, each with its state and users.
    pub fn used(&self) -> &Used {
        &self.table.used
    }

    /// How many fonts the document uses in each state but active.
    pub fn counts(&self) -> Counts {
        self.table.counts
    }
}

/// Runs `f` with the machine view and the trust rule that `reads`
/// describes over the fonts `fonts`, built once, with the system copies
/// of the person's own fonts that `copies` finds.
pub fn with_machine<R>(
    reads: &FontReads,
    fonts: &Fonts,
    copies: &Copies,
    f: impl FnOnce(&Machine<'_>) -> R,
) -> R {
    let euid = reads.euid;
    let judge = |path: &Path| crate::batch::trusted(path, euid);
    let folder = reads.system_fonts.as_deref();
    let copy = |own: &Path| copies.of(own, folder);
    let machine = Machine {
        fonts,
        view: &reads.view,
        layers: reads.layers.as_deref(),
        kbd_dirs: &reads.kbd_dirs,
        judge: &judge,
        copy: &copy,
    };
    f(&machine)
}

impl FontReads {
    /// What the states judge from before the loop has read the machine: a
    /// batch file that does not exist, a fresh install's list that holds
    /// nothing, and no folder of lists, so it activates nothing and reads
    /// no file; no layers, no system fonts folder, and kbd's folders on
    /// this machine, with vtium-config running as `euid`.
    pub fn unread(euid: u32) -> FontReads {
        let start = Start {
            fresh: vtium_settings::batch::Batch::default(),
            folders: Folders {
                package: PathBuf::new(),
                admin: PathBuf::new(),
            },
            trust: vtium_settings::Trust::running_as(0),
        };
        FontReads {
            view: View::new(None, &start),
            layers: None,
            frits: None,
            kbd_dirs: super::kbd_dirs(),
            system_fonts: None,
            euid,
        }
    }

    /// Every font `document` uses, each with its state against what this
    /// read of the machine says and the font files `fonts`, for a command
    /// that judges the fonts once, such as `vtium-config active`.
    pub fn walk(&self, document: &Document, fonts: &Fonts) -> Used {
        with_machine(self, fonts, &Copies::default(), |machine| {
            Used::of(document, machine)
        })
    }
}
