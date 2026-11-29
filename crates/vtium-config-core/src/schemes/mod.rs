//! The color schemes of the person's own: palette files in the
//! administrator's palette folder, `/etc/vtium/palettes/NAME.palette`,
//! which a draft adds, replaces and removes as it does font sets. vtium
//! reads a palette file as a color scheme, and vtium-config calls it one
//! on screen.
//!
//! A draft keeps its scheme changes in a folder beside it,
//! `NAME.palettes/`: `SCHEME.palette` with the whole text of a scheme the
//! draft adds or replaces, and an empty `SCHEME.removed` for an installed
//! scheme it removes ([`store`]). The open document carries the same
//! changes ([`crate::document::Content::schemes`]), and Save installs them
//! through the privileged step ([`install`]), which checks each scheme with
//! vtium's own strict reader first.
//!
//! References:
//! - ADR-1205 D10, "Where palette files live": the administrator's folder, the file's name and the name rule.
//! - ADR-1403 D8, "A draft's font set changes": the folder beside the draft that a scheme's changes copy.

pub mod install;
pub mod session;
pub mod store;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use vtium_settings::palette;

use crate::apply::Targets;
use crate::drafts::FritEdit;

/// The scheme changes a draft's folder holds, or the open document holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SchemeChanges {
    /// Each scheme the draft adds or replaces, by name, with its whole
    /// text.
    pub kept: BTreeMap<String, String>,
    /// Each installed scheme the draft removes, by name.
    pub removed: BTreeSet<String>,
    /// Each entry of the folder that is not a scheme change, by its path
    /// and why. Install refuses the draft while one is there.
    pub problems: Vec<String>,
}

impl SchemeChanges {
    /// How many scheme changes the folder holds.
    pub fn len(&self) -> usize {
        self.kept.len().saturating_add(self.removed.len())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0 && self.problems.is_empty()
    }
}

/// The folder an install to `targets` writes schemes into: the
/// administrator's palette folder for the system's directories, and
/// `palettes` in the configuration directory for any other, such as a
/// test's.
pub fn folder(targets: &Targets) -> PathBuf {
    if targets.is_system() {
        PathBuf::from(palette::PALETTES)
    } else {
        targets.configdir.join("palettes")
    }
}

/// The folders vtium-config finds color schemes in for an install to
/// `targets`, in the order vtium looks a name up: [`folder`], which the
/// install writes and the installed schemes are read from, then the
/// package's folder.
pub fn folders(targets: &Targets) -> Vec<PathBuf> {
    vec![folder(targets), PathBuf::from(palette::PACKAGE_PALETTES)]
}

/// Whether `path` is a color scheme's file, one named `NAME.palette`. Only
/// a palette file has that ending, so the name alone tells it from a font
/// or another resource, in whichever folder it is.
pub fn is_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.ends_with(palette::SUFFIX))
}

/// The file of the scheme `scheme` in the folder `dir`.
pub fn file(dir: &Path, scheme: &str) -> PathBuf {
    dir.join(format!("{scheme}{}", palette::SUFFIX))
}

/// Whether `scheme` can name a scheme of the person's own: a palette
/// file's name that no built-in scheme has.
pub fn valid_name(scheme: &str) -> bool {
    palette::named(scheme) && !palette::built_in(scheme)
}

/// `Ok` when `scheme` can name a scheme of the person's own, else why it
/// cannot, as the message line says it.
pub fn name(scheme: &str) -> Result<(), String> {
    if palette::built_in(scheme) {
        return Err(words::built_in(scheme));
    }
    if !palette::named(scheme) {
        return Err(words::bad_name(scheme));
    }
    Ok(())
}

/// Why the strict reader refuses the scheme `scheme`, `text`, or `None`
/// when vtium reads it: the first error, with its line where it has one.
/// vtium treats a scheme with any error as missing, so the install
/// refuses it.
///
/// References:
/// - ADR-1205 D10, "The file format": the errors that make the whole file count as missing.
pub fn refusal(scheme: &str, text: &[u8]) -> Option<String> {
    let (faults, _) = palette::parse(text).err()?;
    let fault = faults.first()?;
    Some(match fault.line {
        Some(line) => words::unreadable_line(scheme, line, &fault.reason.to_string()),
        None => words::unreadable(scheme, &fault.reason.to_string()),
    })
}

/// What in vtium.conf's text `conf` names the scheme `scheme` and so
/// keeps it from being removed: the top level's `palette`, or a look's
/// `palette` in its `[look NAME]` section, with its line; `None` when
/// nothing does.
pub fn naming(scheme: &str, conf: &str) -> Option<String> {
    crate::apply::naming(vtium_settings::keys::PALETTE.name, scheme, Some(conf))
}

/// Each scheme in the folder `dir`, by its name, as its bytes: the
/// regular files named `NAME.palette` for a name a scheme of the person's
/// own can have, each no larger than the largest palette file vtium
/// reads. A missing folder holds none.
pub fn installed(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    use std::io::Read;
    let max = u64::try_from(vtium_settings::PALETTE_FILE_MAX).unwrap_or(0);
    let mut out = BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let file = entry.file_name();
        let Some(scheme) = file
            .to_str()
            .and_then(|f| f.strip_suffix(palette::SUFFIX))
            .filter(|s| valid_name(s))
        else {
            continue;
        };
        if !entry.file_type().is_ok_and(|t| t.is_file()) {
            continue;
        }
        let mut bytes = Vec::new();
        let read = std::fs::File::open(entry.path())
            .and_then(|f| f.take(max.saturating_add(1)).read_to_end(&mut bytes));
        if read.is_ok() && bytes.len() <= vtium_settings::PALETTE_FILE_MAX {
            out.insert(scheme.to_owned(), bytes);
        }
    }
    out
}

/// One scheme change of a draft against the installed schemes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemeChange {
    /// The scheme's name.
    pub name: String,
    /// Its file in the palette folder, which the install writes or
    /// removes.
    pub path: PathBuf,
    /// The installed scheme's bytes, `None` for a scheme the draft adds.
    pub old: Option<Vec<u8>>,
    /// The scheme's text after the install, `None` for a removal.
    pub new: Option<String>,
}

impl SchemeChange {
    /// What the change does to the installed schemes.
    pub const fn edit(&self) -> FritEdit {
        match (&self.old, &self.new) {
            (_, None) => FritEdit::Remove,
            (None, Some(_)) => FritEdit::Add,
            (Some(_), Some(_)) => FritEdit::Replace,
        }
    }
}

/// The scheme changes that `changes` makes against the schemes installed
/// in the palette folder `dir`, in the order of their names. This one
/// function decides what counts as a change for the document's review,
/// the count not saved and the install. `read` gives the bytes of the
/// installed file at a path, `None` when there is none. A scheme the draft
/// adds or replaces counts when its text differs from the installed
/// scheme's, and a removal counts when the folder holds the scheme.
pub fn changes(
    changes: &SchemeChanges,
    dir: &Path,
    read: impl Fn(&Path) -> Option<Vec<u8>>,
) -> Vec<SchemeChange> {
    let mut out = Vec::new();
    for (scheme, text) in &changes.kept {
        let path = file(dir, scheme);
        let old = read(&path);
        if old.as_deref() == Some(text.as_bytes()) {
            continue;
        }
        out.push(SchemeChange {
            name: scheme.clone(),
            path,
            old,
            new: Some(text.clone()),
        });
    }
    for scheme in &changes.removed {
        let path = file(dir, scheme);
        if let Some(old) = read(&path) {
            out.push(SchemeChange {
                name: scheme.clone(),
                path,
                old: Some(old),
                new: None,
            });
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// The one change that New and Copy make: the scheme `scheme`, `text`, is
/// added to the palette folder `folder`, and its file there is activated,
/// since vtium draws a scheme only while the batch holds its file. Undo
/// takes both back at once. The install writes the scheme before the batch
/// file that activates it.
///
/// References:
/// - ADR-1205 D4, "The rule": a resource draws only while the batch holds it.
/// - ADR-1205 D10, "Trust and activation": a palette file is a resource under that rule.
pub fn created(scheme: &str, text: &str, folder: &Path) -> crate::document::Edit {
    use crate::document::{Edit, SchemeEdit};
    Edit::All(vec![
        Edit::Scheme {
            scheme: scheme.to_owned(),
            edit: SchemeEdit::Keep(text.to_owned()),
        },
        Edit::Active {
            path: file(folder, scheme),
            change: Some(crate::batch::Change::Activate),
        },
    ])
}

/// The text of a palette file that sets the colors of `palette`, with
/// `comment` on its first line: the sixteen colors, the foreground and
/// the background, and the cursor's and the selection's colors where the
/// palette sets them. Of colors 16 to 255, only those that differ from
/// xterm's cube and gray ramp are written, since vtium reads a color the
/// file leaves unset as the cube's or the ramp's. New, Copy and the editor
/// write a scheme with this.
///
/// References:
/// - ADR-1205 D10, "The file format": Ghostty's theme format and the keys vtium reads.
pub fn text(comment: &str, palette: &vtium_term::Palette) -> String {
    let mut out = format!("# {}\n", comment.replace('\n', " "));
    out.push_str(&keys(palette));
    out
}

/// The text of the scheme whose text was `old` once the editor changes its
/// colors to `palette`: the comment lines at the head of `old` kept as
/// they are, such as a copied file's license, then the keys [`text`]
/// writes. Where `old` has no comment at its head, or there is no `old`,
/// the first line is `comment`.
///
/// References:
/// - ADR-1205 D10, "The file format": a line that starts with `#` is a comment.
pub fn edited(old: Option<&str>, comment: &str, palette: &vtium_term::Palette) -> String {
    let head: String = old
        .unwrap_or_default()
        .split_inclusive('\n')
        .take_while(|l| l.trim_start().starts_with('#'))
        .map(|l| {
            if l.ends_with('\n') {
                l.to_owned()
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    if head.is_empty() {
        return text(comment, palette);
    }
    head + &keys(palette)
}

/// The key lines of a palette file that sets the colors of `palette`, as
/// [`text`] describes them.
fn keys(palette: &vtium_term::Palette) -> String {
    use vtium_term::{Palette, Rgb, Special};
    let hex = |c: Rgb| format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b);
    let unset = Palette::default();
    let mut out = String::new();
    for n in 0u8..=255 {
        if n < 16 || palette.color(n) != unset.color(n) {
            out.push_str(&format!("palette = {n}={}\n", hex(palette.color(n))));
        }
    }
    out.push_str(&format!("foreground = {}\n", hex(palette.fg())));
    out.push_str(&format!("background = {}\n", hex(palette.bg())));
    let specials = [
        ("cursor-color", Special::Cursor),
        ("selection-background", Special::SelectionBg),
        ("selection-foreground", Special::SelectionFg),
    ];
    for (key, which) in specials {
        if let Some(c) = palette.special(which) {
            out.push_str(&format!("{key} = {}\n", hex(c)));
        }
    }
    out
}

/// `2 color scheme changes`, as Save's review counts them.
pub fn count(n: usize) -> String {
    match n {
        1 => "1 color scheme change".to_owned(),
        n => format!("{n} color scheme changes"),
    }
}

/// The words of the refusals about schemes, which the message line and
/// the install show.
pub mod words {
    /// Why a scheme of the person's own cannot take a built-in scheme's
    /// name.
    pub fn built_in(scheme: &str) -> String {
        format!(
            "{scheme} is a built-in color scheme. Give your color scheme another name, and copy {scheme} to start from its colors."
        )
    }

    /// Why a scheme cannot have the name `scheme`.
    pub fn bad_name(scheme: &str) -> String {
        format!(
            "A color scheme cannot be named {scheme:?}. A color scheme's name has 1 to 64 letters, digits, ., _, + and -."
        )
    }

    /// Why the scheme `scheme` cannot be removed.
    pub fn nothing_to_remove(scheme: &str) -> String {
        format!("No color scheme of your own is named {scheme}, so there is nothing to remove.")
    }

    /// Why the install refuses the scheme `scheme`, whose line `line` the
    /// strict reader cannot read, for `why`.
    pub fn unreadable_line(scheme: &str, line: usize, why: &str) -> String {
        format!(
            "The color scheme {scheme} is not installed, because vtium cannot read its line {line}: {why}"
        )
    }

    /// Why the install refuses the scheme `scheme`, which the strict
    /// reader cannot read as a whole, for `why`.
    pub fn unreadable(scheme: &str, why: &str) -> String {
        format!("The color scheme {scheme} is not installed, because vtium cannot read it: {why}")
    }

    /// Why the install refuses to remove the scheme `scheme`, which `by`
    /// in vtium.conf names.
    pub fn named(scheme: &str, by: &str) -> String {
        format!(
            "The color scheme {scheme} is not removed, because {by} uses it. Choose another color scheme there first."
        )
    }
}
