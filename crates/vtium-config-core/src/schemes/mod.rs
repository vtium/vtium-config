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

pub mod change;
pub mod install;
pub mod session;
pub mod store;
pub mod words;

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
/// test's. A test build reads the administrator's folder where the test
/// lays the machine out (`places::test_machine_path`), so a test that
/// installs to the system's directories writes the test's own folder.
///
/// A batch line names a file by an absolute path with no `..`, so the
/// folder is written as one. A configuration directory that exists is
/// resolved as the kernel resolves it, each symbolic link and `..` in
/// turn, so `--configdir etc/../etc/vtium` activates its schemes too. One
/// that does not exist is made absolute against the current directory,
/// and refused while its path still holds `..`, since a `..` after a
/// symbolic link leads somewhere other than the name before it.
///
/// References:
/// - ADR-1205 D4: a batch line names a file by an absolute path with no `..`.
pub fn folder(targets: &Targets) -> Result<PathBuf, String> {
    if targets.is_system() {
        return Ok(machine(palette::PALETTES));
    }
    Ok(resolved(&targets.configdir)?.join("palettes"))
}

/// The configuration directory `dir` as [`folder`] names it: resolved
/// where it exists, else absolute and without `..`; or why not.
fn resolved(dir: &Path) -> Result<PathBuf, String> {
    let shown = dir.display();
    if dir.exists() {
        return std::fs::canonicalize(dir).map_err(|e| words::unresolved_configdir(&shown, &e));
    }
    let absolute = std::path::absolute(dir).map_err(|e| words::unresolved_configdir(&shown, &e))?;
    if absolute
        .components()
        .any(|c| c == std::path::Component::ParentDir)
    {
        return Err(words::dotted_configdir(&shown));
    }
    Ok(absolute)
}

/// Why no new scheme can be activated in `folder`, the folder a new
/// scheme of the person's own goes in, `None` where one can. A batch line
/// names a file by an absolute path with no `..`, and [`folders`] gives a
/// folder named otherwise only for a configuration directory that
/// [`folder`] refuses, so the reason is [`folder`]'s for that directory.
///
/// References:
/// - ADR-1205 D4: a batch line names a file by an absolute path with no `..`.
pub fn unnamed(folder: &Path) -> Option<String> {
    let named = folder.is_absolute()
        && !folder
            .components()
            .any(|c| c == std::path::Component::ParentDir);
    if named {
        return None;
    }
    let dir = folder.parent().unwrap_or(folder);
    Some(
        resolved(dir)
            .err()
            .unwrap_or_else(|| words::dotted_configdir(&dir.display())),
    )
}

/// The folders vtium-config finds color schemes in for an install to
/// `targets`, in the order vtium looks a name up: [`folder`], which the
/// install writes and the installed schemes are read from, then the
/// package's folder. Where [`folder`] refuses the configuration
/// directory, which then does not exist, the first folder is that
/// directory's `palettes` as the path names it, where no scheme is found,
/// and each command that writes a scheme gives [`folder`]'s reason.
pub fn folders(targets: &Targets) -> Vec<PathBuf> {
    let own = folder(targets).unwrap_or_else(|_| targets.configdir.join("palettes"));
    vec![own, machine(palette::PACKAGE_PALETTES)]
}

/// The machine's folder `path`, where this build reads it: a test build
/// reads it where the test lays the machine out.
fn machine(path: &str) -> PathBuf {
    let path = PathBuf::from(path);
    #[cfg(any(test, feature = "test-hooks"))]
    let path = crate::places::test_machine_path(&path);
    path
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

/// [`words::count`], at the path the crate's root and vtium-config-tui
/// name it by until their own moves of their words name it there
/// (ADR-1514 D8, slice 2).
pub fn count(n: usize) -> String {
    words::count(n)
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    /// Targets whose configuration directory is `configdir`.
    fn targets(configdir: PathBuf) -> Targets {
        Targets {
            configdir,
            frits: Err(String::new()),
            vtium: "vtium".into(),
        }
    }

    // a batch line names a file by an absolute path with no `..`, and the
    // kernel reads `link/..` as the folder above the link's target, so an
    // existing configuration directory is resolved as the kernel resolves
    // it, not by taking the name before each `..` away
    #[test]
    fn an_existing_configuration_directory_is_resolved_through_its_links() {
        let scratch = crate::scratch::Scratch::new("schemes-folder-link");
        std::fs::create_dir_all(scratch.join("real/etc")).unwrap();
        std::fs::create_dir_all(scratch.join("real/other")).unwrap();
        std::os::unix::fs::symlink(scratch.join("real/other"), scratch.join("link")).unwrap();
        let real = std::fs::canonicalize(scratch.join("real/etc")).unwrap();
        let dir = folder(&targets(scratch.join("link/../etc"))).unwrap();
        assert_eq!(dir, real.join("palettes"));
    }

    // a configuration directory that does not exist cannot be resolved,
    // and a `..` in its path may follow a link, so it is refused with why
    #[test]
    fn a_missing_configuration_directory_whose_path_holds_dots_is_refused() {
        let scratch = crate::scratch::Scratch::new("schemes-folder-dots");
        let missing = scratch.join("gone/../etc");
        assert_eq!(
            folder(&targets(missing.clone())),
            Err(words::dotted_configdir(&missing.display()))
        );
    }

    // one with no `..` names its folder plainly, made absolute against the
    // current directory
    #[test]
    fn a_missing_configuration_directory_named_from_here_is_made_absolute() {
        let dir = folder(&targets(PathBuf::from("./vtium-no-such-dir/etc"))).unwrap();
        assert!(dir.is_absolute(), "{}", dir.display());
        assert!(
            dir.ends_with("vtium-no-such-dir/etc/palettes"),
            "{}",
            dir.display()
        );
        assert!(
            !dir.components().any(|c| matches!(
                c,
                std::path::Component::ParentDir | std::path::Component::CurDir
            )),
            "{}",
            dir.display()
        );
    }
}
