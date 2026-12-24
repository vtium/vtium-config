//! What kind of resource a path is, and the trust rule it passes.

use std::path::{Path, PathBuf};

use crate::apply::{Route, Targets};

use super::words;

/// The user whose files the trust rule accepts for an install to
/// `targets` through `sudo`: root for the system's directories, which
/// root installs, and this process's user for any other, as `apply`
/// runs as that user there.
pub fn rule_user(targets: &Targets, sudo: &std::ffi::OsString) -> u32 {
    let euid = rustix::process::geteuid().as_raw();
    match crate::apply::route(targets, sudo) {
        Route::Sudo(_) => 0,
        Route::User => euid,
    }
}

/// Whether the resource at `path` passes the trust rule for the user
/// `euid`'s files: it and every folder above it belong to root, or to
/// `euid`, and no one else can write them, none is a symbolic link, and
/// its filesystem stays mounted. A pointer theme is a folder, and passes
/// when a picture in its `cursors` folder passes the rule for a theme,
/// whose links may stay inside the theme. `Err` says why, file first.
pub fn trusted(path: &Path, euid: u32) -> Result<(), String> {
    use vtium_settings::cullet::{Rule, check, check_in_theme};
    let rule = Rule::running_as(euid);
    let mounts = vtium_settings::mounts::Mounts::system()
        .map_err(|e| words::no_mount_table(&path.display().to_string(), &e))?;
    let is_folder = std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir());
    if !is_folder {
        return check(path, &rule, &mounts).map_err(|refused| refused.to_string());
    }
    let cursors = path.join("cursors");
    let mut pictures: Vec<PathBuf> = std::fs::read_dir(&cursors)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    pictures.sort();
    let Some(picture) = pictures.first() else {
        return Err(words::not_a_pointer_theme(&path.display().to_string()));
    };
    check_in_theme(path, picture, &rule, &mounts).map_err(|refused| refused.to_string())
}
