//! What the Looks tab knows about a color scheme beyond the scan: whether
//! it is built into vtium, shipped in the package's folder, or the
//! person's own in the administrator's folder; the colors the document
//! gives it; the schemes only the document adds; the mark its row shows;
//! the names it can take; and the lines of vtium.conf that name it.
//!
//! A scheme of the person's own is a palette file in the administrator's
//! folder, `/etc/vtium/palettes/NAME.palette`, which the document adds,
//! changes and removes as it does font sets. The scheme's colors are the
//! document's text where the document holds one, so a scheme the document
//! adds or changes shows its new colors before Save. Everything here reads
//! the document and the resources found at start, and no folder.
//!
//! [`editor`] is the editor of a scheme of the person's own, which sets
//! its colors one change at a time, [`screen`] draws it, and [`words`]
//! holds what it says.
//!
//! References:
//! - ADR-1205 D10, "Where palette files live": the two folders, the administrator's file winning on a name, the name rule, and `custom`.
//! - ADR-1205 D10, "How a look picks a palette": a look's `palette` wins over the top level's, and with neither set a head draws `legacy`.

pub mod editor;
pub mod screen;
pub mod words;

use std::path::PathBuf;

use vtium_config_core::batch::Change as Batch;
use vtium_config_core::ui::Shared;
use vtium_term::Palette;

use crate::card;
use crate::list::{self, Scheme};
use crate::words as tab_words;

/// Where a color scheme comes from, which decides what the person can do
/// with it: a built-in or shipped scheme is copied before it is edited,
/// and only the person's own is renamed or removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Built into vtium, with no file.
    BuiltIn,
    /// A file of the package's folder, which the package installs.
    Shipped,
    /// A file of the administrator's folder, installed or added by the
    /// document.
    Own,
}

/// The scheme vtium draws where nothing names one, whose colors New
/// starts from.
pub fn default_scheme() -> &'static str {
    vtium_term::PALETTE_NAMES
        .first()
        .copied()
        .unwrap_or("legacy")
}

/// The file of the person's own scheme `name`, in the administrator's
/// palette folder as the scan found it, which Save writes and the batch
/// activates.
pub fn path(shared: &Shared, name: &str) -> PathBuf {
    vtium_config_core::schemes::file(shared.found.palettes.own_folder(), name)
}

/// The file the batch names for the person's own scheme `name`: the file
/// found where the scan found one, else the one Save writes.
pub fn file(shared: &Shared, name: &str) -> PathBuf {
    shared
        .found
        .palettes
        .file_named(name)
        .map_or_else(|| path(shared, name), |f| f.resource.path.clone())
}

/// The schemes of the person's own that only the document adds, in the
/// order of their names: each scheme it keeps that no listed file has.
pub fn added(shared: &Shared) -> Vec<String> {
    let files = &shared.found.palettes;
    shared
        .document()
        .content()
        .schemes
        .kept
        .keys()
        .filter(|n| files.file_named(n).is_none())
        .cloned()
        .collect()
}

/// The scheme of the list named `name`.
pub fn by_name(shared: &Shared, name: &str) -> Option<Scheme> {
    list::items(shared).into_iter().find_map(|i| match i {
        list::Item::Scheme(s) if self::name(shared, &s) == name => Some(s),
        _ => None,
    })
}

/// Where the scheme `s` comes from.
pub fn kind(shared: &Shared, s: &Scheme) -> Kind {
    match s {
        Scheme::BuiltIn(_) => Kind::BuiltIn,
        Scheme::Added(_) => Kind::Own,
        Scheme::File(at) => match shared.found.palettes.files.get(*at) {
            Some(f) if shared.document().installed().schemes.contains_key(&f.name) => Kind::Own,
            _ => Kind::Shipped,
        },
    }
}

/// The scheme's name, as a look's `palette` line names it.
pub fn name(shared: &Shared, s: &Scheme) -> String {
    match s {
        Scheme::BuiltIn(n) => (*n).to_owned(),
        Scheme::Added(n) => n.clone(),
        Scheme::File(at) => shared
            .found
            .palettes
            .files
            .get(*at)
            .map(|f| f.name.clone())
            .unwrap_or_default(),
    }
}

/// The colors of the palette file `text`, as vtium reads them, or the
/// first error that makes vtium treat the file as missing, with its line.
pub fn parsed(text: &str) -> Result<Palette, String> {
    match vtium_settings::palette::parse(text.as_bytes()) {
        Ok((palette, ..)) => Ok(palette),
        Err((faults, _)) => Err(faults.first().map_or_else(String::new, |f| match f.line {
            Some(line) => tab_words::on_line(line, &f.reason.to_string()),
            None => f.reason.to_string(),
        })),
    }
}

/// The scheme's colors: the document's text for a scheme it adds or
/// changes, else the built-in table or the file as it was found.
pub fn colors(shared: &Shared, s: &Scheme) -> Option<Result<Palette, String>> {
    let kept = shared
        .document()
        .content()
        .schemes
        .kept
        .get(&name(shared, s));
    match (s, kept) {
        (Scheme::BuiltIn(n), _) => Palette::named(n).map(Ok),
        (_, Some(text)) => Some(parsed(text)),
        (Scheme::File(at), None) => shared
            .found
            .palettes
            .files
            .get(*at)
            .map(|f| f.colors.clone()),
        (Scheme::Added(_), None) => None,
    }
}

/// The text of the person's own scheme `name`: the document's, else the
/// installed file's, where that is text.
pub fn own_text(shared: &Shared, name: &str) -> Option<String> {
    let document = shared.document();
    if let Some(text) = document.content().schemes.kept.get(name) {
        return Some(text.clone());
    }
    let bytes = document.installed().schemes.get(name)?;
    String::from_utf8(bytes.clone()).ok()
}

/// Whether the document removes the scheme `name` at the next save.
pub fn removed(shared: &Shared, name: &str) -> bool {
    shared.document().content().schemes.removed.contains(name)
}

/// Whether the scheme `s` is active once the document's own changes
/// count. A built-in scheme always is, and a scheme only the document
/// adds is while the document activates its file.
pub fn active(shared: &Shared, s: &Scheme) -> bool {
    match s {
        Scheme::BuiltIn(_) => true,
        Scheme::Added(n) => {
            shared.document().content().active.get(&path(shared, n)) == Some(Batch::Activate)
        }
        Scheme::File(at) => shared
            .found
            .palettes
            .files
            .get(*at)
            .is_some_and(|f| card::active(shared, &f.resource)),
    }
}

/// The word beside a scheme that the document adds, changes or removes.
pub fn mark(shared: &Shared, s: &Scheme) -> Option<&'static str> {
    let n = name(shared, s);
    if removed(shared, &n) {
        return Some(tab_words::REMOVED_AT_SAVE);
    }
    match s {
        Scheme::Added(_) => Some(tab_words::NEW_NOT_SAVED),
        Scheme::File(_) if shared.document().content().schemes.kept.contains_key(&n) => {
            Some(tab_words::CHANGED_NOT_SAVED)
        }
        _ => None,
    }
}

/// Whether some scheme has the name `name` already: a built-in one, a
/// file found in either folder, one the document adds, or one installed.
pub fn taken(shared: &Shared, name: &str) -> bool {
    let document = shared.document();
    vtium_settings::palette::built_in(name)
        || name == vtium_settings::palette::CUSTOM
        || shared.found.palettes.files.iter().any(|f| f.name == name)
        || document.content().schemes.kept.contains_key(name)
        || document.installed().schemes.contains_key(name)
}

/// The first name of `base`, `base-2`, `base-3` and on that no scheme
/// has, cut so that it stays a name a look can name.
pub fn free(shared: &Shared, base: &str) -> String {
    let base: String = base.chars().take(56).collect();
    std::iter::once(base.clone())
        .chain((2..).map(|n| format!("{base}-{n}")))
        .find(|n| !taken(shared, n))
        .unwrap_or(base)
}

/// The lines of vtium.conf that name the scheme `name`: whether the top
/// level's `palette` does, and each look whose own `palette` does.
pub fn naming(shared: &Shared, name: &str) -> (bool, Vec<String>) {
    let text = shared.document().text();
    let top = vtium_settings::setting(text, "palette").is_some_and(|p| p == name);
    let looks = list::looks(text)
        .into_iter()
        .filter(|l| l.palette.as_deref() == Some(name))
        .map(|l| l.name)
        .collect();
    (top, looks)
}

/// The looks that draw with the scheme `name`, `None` for vtium.conf's
/// top level, as the scheme's detail and Remove's question name them.
pub fn users(shared: &Shared, name: &str) -> Vec<Option<String>> {
    vtium_config_core::batch::drawing_palette(shared.document().text(), name)
}
