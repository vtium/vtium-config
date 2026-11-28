//! The folder beside a draft that keeps its scheme changes,
//! `NAME.palettes/`, in vtium-config's store. Each change is one file, as
//! in the draft's font set folder: `SCHEME.palette` with the whole text of
//! a scheme the draft adds or replaces, and an empty `SCHEME.removed` for
//! an installed scheme it removes. The folder never holds both files for
//! one scheme.
//!
//! References:
//! - ADR-1403 D8, "A draft's font set changes": one file a change, and the folder's lifetime, which the scheme folder copies.

use std::path::{Path, PathBuf};

use vtium_settings::palette::SUFFIX;

use super::SchemeChanges;
use crate::outcome::Fail;
use crate::store::{Store, named, write};

/// The ending of a removal's file in the draft's folder.
const REMOVED: &str = ".removed";

/// `scheme` when a scheme of the person's own can have that name, else the
/// usage error that says why.
fn scheme_name(scheme: &str) -> Result<&str, Fail> {
    super::name(scheme).map_err(Fail::Usage)?;
    Ok(scheme)
}

/// Removes `path`; a file already gone is no failure.
fn remove(path: &Path) -> Result<(), Fail> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(Fail::File(format!("{}: {e}", path.display()))),
    }
}

/// A scheme's file in a draft's folder, read whole when it is at most the
/// largest palette file vtium reads, as UTF-8 text.
fn read_bounded(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let max = vtium_settings::PALETTE_FILE_MAX;
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| {
            f.take(u64::try_from(max).unwrap_or(0).saturating_add(1))
                .read_to_end(&mut bytes)
        })
        .map_err(|e| e.to_string())?;
    if bytes.len() > max {
        return Err(format!("this color scheme is larger than {max} bytes"));
    }
    String::from_utf8(bytes).map_err(|_| "this color scheme is not UTF-8 text".to_owned())
}

impl Store {
    /// The folder beside the draft `name` that keeps its scheme changes,
    /// `NAME.palettes/`. A draft that never held a scheme change has no
    /// folder.
    pub fn schemes_path(&self, name: &str) -> Result<PathBuf, Fail> {
        Ok(self.drafts_dir().join(format!("{}.palettes", named(name)?)))
    }

    /// The draft `name`'s scheme changes as its folder holds them. Only
    /// regular files named for a scheme of the person's own with one of the
    /// two endings count, each at most the largest palette file vtium
    /// reads; every other entry is a problem. A missing folder and an
    /// empty one hold no change.
    pub fn scheme_changes(&self, name: &str) -> Result<SchemeChanges, Fail> {
        let dir = self.schemes_path(name)?;
        let mut changes = SchemeChanges::default();
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(changes),
            Err(e) => return Err(Fail::File(format!("{}: {e}", dir.display()))),
        };
        for entry in entries {
            let entry = entry.map_err(|e| Fail::File(format!("{}: {e}", dir.display())))?;
            let path = entry.path();
            let file = entry.file_name().to_string_lossy().into_owned();
            if crate::store::is_temporary(&file) {
                continue;
            }
            let problem = |why: &str| format!("{}: {why}", path.display());
            let regular = entry.file_type().is_ok_and(|t| t.is_file());
            let scheme = |ending: &str| {
                file.strip_suffix(ending)
                    .filter(|n| super::valid_name(n))
                    .map(str::to_owned)
            };
            match (scheme(SUFFIX), scheme(REMOVED)) {
                _ if !regular => changes.problems.push(problem(
                    "this is not a regular file, so it is not a color scheme change",
                )),
                (Some(scheme), _) => match read_bounded(&path) {
                    Ok(text) => {
                        changes.kept.insert(scheme, text);
                    }
                    Err(why) => changes.problems.push(problem(&why)),
                },
                (_, Some(scheme)) => {
                    changes.removed.insert(scheme);
                }
                _ => changes.problems.push(problem(
                    "this file is not a color scheme change. A draft's color scheme folder holds only NAME.palette and NAME.removed files.",
                )),
            }
        }
        for scheme in changes.kept.keys() {
            if changes.removed.remove(scheme) {
                changes.problems.push(format!(
                    "{}: the folder both adds and removes the color scheme {scheme}",
                    dir.display()
                ));
            }
        }
        Ok(changes)
    }

    /// Keeps `text` as the scheme `scheme` that the draft `name` adds or
    /// replaces: writes `SCHEME.palette` and deletes `SCHEME.removed`.
    pub fn keep_scheme(&self, name: &str, scheme: &str, text: &str) -> Result<(), Fail> {
        let dir = self.schemes_path(name)?;
        let scheme = scheme_name(scheme)?;
        write(&dir.join(format!("{scheme}{SUFFIX}")), text)?;
        remove(&dir.join(format!("{scheme}{REMOVED}")))
    }

    /// Keeps the removal of the installed scheme `scheme` in the draft
    /// `name`: writes an empty `SCHEME.removed` and deletes
    /// `SCHEME.palette`.
    pub fn keep_scheme_removal(&self, name: &str, scheme: &str) -> Result<(), Fail> {
        let dir = self.schemes_path(name)?;
        let scheme = scheme_name(scheme)?;
        write(&dir.join(format!("{scheme}{REMOVED}")), "")?;
        remove(&dir.join(format!("{scheme}{SUFFIX}")))
    }

    /// Takes the draft `name`'s change to the scheme `scheme` back,
    /// whichever it is. The folder stays, as the font set folder does.
    pub fn forget_scheme(&self, name: &str, scheme: &str) -> Result<(), Fail> {
        let dir = self.schemes_path(name)?;
        let scheme = scheme_name(scheme)?;
        remove(&dir.join(format!("{scheme}{SUFFIX}")))?;
        remove(&dir.join(format!("{scheme}{REMOVED}")))
    }

    /// Drops every scheme change of the draft `name`, as `revert`, `new`
    /// and `draft rm` do: deletes its folder.
    pub fn drop_schemes(&self, name: &str) -> Result<(), Fail> {
        let dir = self.schemes_path(name)?;
        match std::fs::remove_dir_all(&dir) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(Fail::File(format!("{}: {e}", dir.display()))),
        }
    }

    /// Gives the draft `to` the scheme changes of the draft `from`, as
    /// `draft new --from DRAFT` does, in place of any it had.
    pub fn copy_schemes(&self, from: &str, to: &str) -> Result<(), Fail> {
        let changes = self.scheme_changes(from)?;
        self.drop_schemes(to)?;
        for (scheme, text) in &changes.kept {
            self.keep_scheme(to, scheme, text)?;
        }
        for scheme in &changes.removed {
            self.keep_scheme_removal(to, scheme)?;
        }
        Ok(())
    }

    /// Makes the draft `name`'s folder hold `changes`, writing only the
    /// files that differ, as the desk writes a draft after each change.
    pub fn set_scheme_changes(&self, name: &str, changes: &SchemeChanges) -> Result<(), Fail> {
        let now = self.scheme_changes(name)?;
        for scheme in now.kept.keys().chain(&now.removed) {
            if !changes.kept.contains_key(scheme) && !changes.removed.contains(scheme) {
                self.forget_scheme(name, scheme)?;
            }
        }
        for (scheme, text) in &changes.kept {
            if now.kept.get(scheme) != Some(text) {
                self.keep_scheme(name, scheme, text)?;
            }
        }
        for scheme in &changes.removed {
            if !now.removed.contains(scheme) {
                self.keep_scheme_removal(name, scheme)?;
            }
        }
        Ok(())
    }
}
