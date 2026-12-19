//! The font sets on the machine, as the console finds them: the frits'
//! directory that vtium.conf names ([`frits_dir`]), a set by its name in
//! that directory and its category folders ([`frit_file`]), and whether a
//! `font-name` gives a font that the console loads ([`font_found`]).
//!
//! References:
//! - ADR-1204 D9: the directory itself first, then each category folder.

use std::os::fd::AsFd;
use std::path::{Path, PathBuf};

use crate::frit::{RESERVED, valid_name};

/// The frits' directory, or why vtium-config knows of none: the commands
/// that list, write or remove frits fail with the reason, and the others
/// go on without it.
pub type Frits = Result<PathBuf, String>;

/// The frits' directory the console reads with the vtium.conf in
/// `configdir`, the one file it reads (ADR-1403 D2): the `font-frits` of
/// the last line of its top level that sets it, else the key's default,
/// the directory the build names ([`crate::places::system_frits`]).
///
/// vtium-config takes `font-frits` only as an absolute path, as the
/// console does. The console ignores a relative or empty one and keeps the
/// directory an earlier line names. vtium-config refuses it and names the
/// file and the key, so it never lists or writes frits in a directory the
/// user did not mean. A file that cannot be read is refused with its
/// reason, as the TUI's start refuses it.
pub fn frits_dir(configdir: &Path) -> Frits {
    let key = vtium_settings::keys::FONT_FRITS.name;
    let file = configdir.join("vtium.conf");
    let set = crate::places::read_conf(&file)?.and_then(|text| vtium_settings::setting(&text, key));
    let Some(value) = set else {
        return Ok(crate::places::system_frits());
    };
    if vtium_settings::keys::absolute(&value) {
        Ok(PathBuf::from(value))
    } else {
        Err(crate::words::frits_not_absolute(
            file.display(),
            key,
            &value,
            vtium_settings::keys::NOT_ABSOLUTE,
        ))
    }
}

/// The category folders of the catalog of font sets, in the order
/// vtium-config searches them, as the console searches them.
///
/// References:
/// - ADR-1204 D3 and D9: the six categories and their folders.
pub const CATEGORIES: [&str; 6] = ["console", "classic", "code", "nerd", "scripts", "small"];

/// Whether `path` names a regular file.
fn is_file(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file())
}

/// The set `name` names in `frits`: `NAME.vtfrit` in the frits' directory
/// itself, where a person's own sets live, else in the first category
/// folder that holds it. Only a frit's name is looked up, so no name
/// reaches outside the directory.
///
/// References:
/// - ADR-1204 D9: the directory itself first, then each category folder.
pub fn frit_file(frits: &Path, name: &str) -> Option<PathBuf> {
    if !valid_name(name) {
        return None;
    }
    let own = frits.join(format!("{name}.vtfrit"));
    if is_file(&own) {
        return Some(own);
    }
    category_file(frits, name)
}

/// The set `name` in the first category folder of `frits` that holds it,
/// whether or not the frits' directory itself holds one of that name.
/// vtium-config installs no set of a name that a category folder holds.
///
/// References:
/// - ADR-1204 D9: a name stays unique across every folder.
pub fn category_file(frits: &Path, name: &str) -> Option<PathBuf> {
    if !valid_name(name) {
        return None;
    }
    let file = format!("{name}.vtfrit");
    CATEGORIES
        .iter()
        .map(|c| frits.join(c).join(&file))
        .find(|path| is_file(path))
}

/// Ok when vtium-config may install a set named `name` in the frits'
/// directory `frits`; else why not: a category folder of the catalog holds
/// a set of that name already. vtium-config opens the directory and asks
/// [`unheld_at`]. A directory it cannot open holds nothing to compare.
///
/// References:
/// - ADR-1204 D9: vtium-config refuses a name that another folder holds.
pub fn unheld(frits: &Path, name: &str) -> Result<(), String> {
    use rustix::fs::{Mode, OFlags};
    match rustix::fs::open(
        frits,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
    ) {
        Ok(dir) => unheld_at(&dir, frits, name),
        Err(_) => Ok(()),
    }
}

/// Ok when vtium-config may install a set named `name` in the frits'
/// directory that `dir` holds open, which the messages name as `frits`;
/// else why not. Each category folder is opened relative to `dir`, and the
/// name is looked up in it without following a symbolic link, so the
/// answer never depends on what a link points to. Anything at
/// `CATEGORY/NAME.vtfrit` counts as a set of that name: a link or a folder
/// as much as a regular file. vtium-config does not look into a category
/// folder that is itself a link, and adds no font set while one is a link,
/// because the console follows the link and could find a set of the same
/// name behind it. A name a frit cannot have is never looked up.
///
/// References:
/// - ADR-1204 D9: vtium-config refuses a name that another folder holds.
pub fn unheld_at(dir: &impl AsFd, frits: &Path, name: &str) -> Result<(), String> {
    use rustix::fs::{AtFlags, FileType, Mode, OFlags};
    use rustix::io::Errno;
    if !valid_name(name) {
        return Ok(());
    }
    let file = format!("{name}.vtfrit");
    let linked = |folder: &Path| crate::words::catalog_linked(folder.display(), name);
    for category in CATEGORIES {
        let folder = frits.join(category);
        match rustix::fs::statat(dir, category, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(st) => match FileType::from_raw_mode(st.st_mode) {
                FileType::Directory => {}
                FileType::Symlink => return Err(linked(&folder)),
                // the console finds no set below a file that is not a folder
                _ => continue,
            },
            Err(Errno::NOENT) => continue,
            Err(e) => return Err(format!("{}: {e}", folder.display())),
        }
        let held = rustix::fs::openat(
            dir,
            category,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(|e| match e {
            // the folder became a link or a file after the look above
            Errno::LOOP | Errno::NOTDIR => linked(&folder),
            e => format!("{}: {e}", folder.display()),
        })?;
        let path = folder.join(&file);
        match rustix::fs::statat(&held, file.as_str(), AtFlags::SYMLINK_NOFOLLOW) {
            Ok(_) => {
                return Err(crate::words::in_catalog(name, path.display()));
            }
            Err(Errno::NOENT) => {}
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    Ok(())
}

/// Every set in `frits` by its name, sorted by name, each with the file
/// that [`frit_file`] finds for it.
pub fn frit_files(frits: &Path) -> Vec<(String, PathBuf)> {
    let mut names = std::collections::BTreeSet::new();
    for dir in std::iter::once(frits.to_owned()).chain(CATEGORIES.iter().map(|c| frits.join(c))) {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let file = entry.file_name();
            if let Some(name) = file.to_str().and_then(|n| n.strip_suffix(".vtfrit")) {
                names.insert(name.to_owned());
            }
        }
    }
    names
        .into_iter()
        .filter_map(|name| frit_file(frits, &name).map(|path| (name, path)))
        .collect()
}

/// Whether a `font-name` of `name` gives a font that the console loads,
/// with a draft's font set changes `draft`, as `vtium check-config` finds
/// it: a font file's path, which starts with `/`; a built-in font; a frit
/// the draft adds or replaces; a frit in `frits` or its category folders
/// that the draft does not remove; or else a kbd console font of that
/// name in one of `console_fonts`, which the font helper reads for the
/// frit the console makes on the fly. `frits` is `None` where there is no
/// frits' directory.
pub fn font_found(
    name: &str,
    frits: Option<&Path>,
    draft: &crate::store::FritChanges,
    console_fonts: &[PathBuf],
) -> bool {
    name.starts_with('/')
        || RESERVED.contains(&name)
        || draft.kept.contains_key(name)
        || (!draft.removed.contains(name) && frits.is_some_and(|f| frit_file(f, name).is_some()))
        || console_fonts.iter().any(|folder| kbd_font(name, folder))
}

/// Whether `folder` holds the kbd console font `name` as the font helper
/// finds it, which is how kbd's `setfont` finds it: the name, then the
/// name with each suffix `setfont` tries, each plain and then compressed.
/// A name with `/` in it names a font in a folder below `folder`, and one
/// with an empty, `.` or `..` component, which reaches outside it, names
/// none.
fn kbd_font(name: &str, folder: &Path) -> bool {
    use vtium_settings::batch::{COMPRESSED, FONT_SUFFIXES};
    if name
        .split('/')
        .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return false;
    }
    FONT_SUFFIXES.iter().any(|suffix| {
        COMPRESSED
            .iter()
            .any(|z| is_file(&folder.join(format!("{name}{suffix}{z}"))))
    })
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    /// A frits' directory with a set in it and the catalog's sets in their
    /// category folders, under the test's own scratch path.
    fn catalog(test: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("vtium-config-switch-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (folder, name) in [
            ("console", "terminus"),
            ("code", "both"),
            ("small", "both"),
            ("code", "mine"),
            ("", "mine"),
            ("elsewhere", "stray"),
            ("layers", "layered"),
        ] {
            std::fs::create_dir_all(dir.join(folder)).unwrap();
            std::fs::write(
                dir.join(folder).join(format!("{name}.vtfrit")),
                "source=kbd:x\n",
            )
            .unwrap();
        }
        dir
    }

    // A font-name is found as check-config finds it: a path, a built-in
    // font, a set the draft adds, an installed set the draft does not
    // remove, or a kbd console font by its name with kbd's suffixes. A
    // name that reaches outside kbd's folder, a set that only a folder
    // other than a category holds, and a name nothing gives are not.
    #[test]
    fn a_font_name_is_found_as_check_config_finds_it() {
        let dir = catalog("font-found");
        let kbd = dir.join("kbd");
        std::fs::create_dir_all(kbd.join("sub")).unwrap();
        std::fs::write(kbd.join("ter-v16n.psf.gz"), "x").unwrap();
        std::fs::write(kbd.join("sub/lat1.psfu"), "x").unwrap();
        std::fs::write(dir.join("outside.psf"), "x").unwrap();
        let mut draft = crate::store::FritChanges::default();
        draft
            .kept
            .insert("new".to_owned(), "source=kbd:x\n".to_owned());
        draft.removed.insert("mine".to_owned());
        let found = |name: &str| font_found(name, Some(&dir), &draft, std::slice::from_ref(&kbd));
        for name in [
            "/any/font.ttf",
            "vtium-builtin",
            "new",
            "terminus",
            "both",
            "ter-v16n",
            "sub/lat1",
        ] {
            assert!(found(name), "{name}");
        }
        for name in [
            "mine",
            "stray",
            "layered",
            "nothing",
            "../outside",
            "sub//lat1",
            "",
        ] {
            assert!(!found(name), "{name}");
        }
        // with no frits' directory, only the other places count
        let none = font_found("terminus", None, &draft, std::slice::from_ref(&kbd));
        assert!(!none);
        assert!(font_found("new", None, &draft, &[]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // A set is found by its name in the frits' directory itself, then in
    // each category folder in the catalog's order. A folder that is not a
    // category, and the layers' folder, hold no set.
    //
    // References:
    // - ADR-1204 D9: the category folders and the order of the search.
    #[test]
    fn a_set_is_found_in_the_frits_directory_and_then_in_its_category_folder() {
        let dir = catalog("found");
        let found = |name| frit_file(&dir, name);
        assert_eq!(found("terminus"), Some(dir.join("console/terminus.vtfrit")));
        assert_eq!(found("mine"), Some(dir.join("mine.vtfrit")));
        assert_eq!(found("both"), Some(dir.join("code/both.vtfrit")));
        assert_eq!(found("stray"), None);
        assert_eq!(found("layered"), None);
        assert_eq!(found("absent"), None);
        assert_eq!(found("../console/terminus"), None);
        let listed: Vec<(String, PathBuf)> = frit_files(&dir);
        assert_eq!(
            listed,
            [
                ("both".to_owned(), dir.join("code/both.vtfrit")),
                ("mine".to_owned(), dir.join("mine.vtfrit")),
                ("terminus".to_owned(), dir.join("console/terminus.vtfrit")),
            ]
        );
        assert_eq!(
            category_file(&dir, "mine"),
            Some(dir.join("code/mine.vtfrit"))
        );
        assert_eq!(
            category_file(&dir, "terminus"),
            Some(dir.join("console/terminus.vtfrit"))
        );
        assert_eq!(category_file(&dir, "absent"), None);
    }
}
