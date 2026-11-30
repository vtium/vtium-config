//! The Active fonts category at the tree's end: where each active font's
//! activation comes from, and the place each one takes there.
//!
//! Active fonts lists every font the configuration presents to vtium, a
//! second time, below a divider: the fonts built into vtium first, then
//! each family with its active styles. Each row names its source, the
//! place that makes the font active: batch.conf, the list of a fresh
//! install, a package's list or one of root's lists in a `batch.d`
//! folder, vtium itself, or the changes not saved. The source comes from
//! what the scan recorded of the installed batch and from the document's
//! draft, both already in memory, so drawing the category reads no file.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Fonts bullet, note of
//!   2026-11-28, evening: the category, its divider, its rows and what
//!   Space does there.
//! - ADR-1205 D4, "A package's list of active resources": where the lists
//!   live, how vtium reads them, and how one font of a list is turned off.

use std::path::{Path, PathBuf};

use vtium_config_core::batch::Change;
use vtium_config_core::fontuse::Used;
use vtium_config_core::found::Origin;
use vtium_config_core::found::fonts::FontFile;
use vtium_config_core::ui::Shared;
use vtium_settings::batch::{Folder, Origin as BatchOrigin};

use crate::states::Item;

/// Where an active font's activation comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// vtium itself: the font is built in, and always active.
    BuiltIn,
    /// A line of batch.conf.
    BatchFile,
    /// The list of a fresh install, which vtium reads while there is no
    /// batch.conf.
    FreshInstall,
    /// A package's list in the packages' `batch.d` folder, by its name,
    /// such as `vtium-fonts`.
    Package(String),
    /// One of root's lists in `/etc/vtium/batch.d`, by its name.
    Root(String),
    /// Only the document's changes not saved activate it.
    NotSaved,
    /// The document's changes not saved install this font of your own as
    /// a system font and activate the copy.
    Installs,
    /// Nothing that vtium-config read names the source.
    Unknown,
}

impl Source {
    /// Whether the source is the changes not saved.
    pub fn not_saved(&self) -> bool {
        matches!(self, Source::NotSaved | Source::Installs)
    }
}

/// The source of a list's activation, from its folder.
fn list(name: &str, folder: Folder) -> Source {
    match folder {
        Folder::Package => Source::Package(name.to_owned()),
        Folder::Admin => Source::Root(name.to_owned()),
    }
}

/// The source the installed batch, as the loop last read it, gives
/// `path`.
fn installed(shared: &Shared, path: &Path) -> Source {
    match shared.batch().and_then(|view| view.batch().origin(path)) {
        Some(BatchOrigin::BatchFile) => Source::BatchFile,
        Some(BatchOrigin::FreshInstall) => Source::FreshInstall,
        Some(BatchOrigin::List(l)) => list(&l.name, l.folder),
        None => Source::Unknown,
    }
}

/// The source of the active font file `f`: the changes not saved where
/// they activate it or install it, else what the scan recorded of the
/// installed batch, else the batch as the loop last read it. A font of
/// your own that is a system font too is active through its system copy,
/// so the changes and the batch are looked up by the copy's path, the one
/// Space activates.
fn of_file(shared: &Shared, f: &FontFile) -> Source {
    let changes = &shared.document().content().active;
    if f.resource.own && changes.install_of(f.path()).is_some() {
        return Source::Installs;
    }
    let table = shared.fonts.table();
    let path = table.acting(f.path());
    if changes.get(path) == Some(Change::Activate) {
        return Source::NotSaved;
    }
    match &f.resource.origin {
        Origin::BatchFile => Source::BatchFile,
        Origin::FreshInstall => Source::FreshInstall,
        Origin::List { name, folder } => list(name, *folder),
        Origin::Nothing | Origin::TurnedOff { .. } => installed(shared, path),
    }
}

/// The source of the active font `item`, where `used` holds the fonts
/// the configuration uses.
pub fn source(shared: &Shared, used: &Used, item: Item) -> Source {
    match item {
        Item::BuiltIn(_) => Source::BuiltIn,
        Item::File(i) => shared
            .found
            .fonts
            .files()
            .get(i)
            .map_or(Source::Unknown, |f| of_file(shared, f)),
        Item::Named(u) => {
            let Some(path) = used.fonts.get(u).and_then(|f| f.path.as_deref()) else {
                return Source::Unknown;
            };
            if shared.document().content().active.get(path) == Some(Change::Activate) {
                return Source::NotSaved;
            }
            installed(shared, path)
        }
    }
}

/// The path a row under Active fonts shows for the font file `f`: where
/// the document installs it as a system font, for a font of your own it
/// installs, else its own path.
pub fn shown_path(shared: &Shared, f: &FontFile) -> PathBuf {
    shared
        .document()
        .content()
        .active
        .install_of(f.path())
        .unwrap_or(f.path())
        .to_path_buf()
}
