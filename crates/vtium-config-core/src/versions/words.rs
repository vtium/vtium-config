//! The words of the versions' changes, which the message line, the File
//! menu and the command line show: the steps' names, Revert to saved's
//! question, and what vtium config update, install --overwrite and draft
//! rename print.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

use crate::document::Version;

use super::merge::Both;
use super::revert::Lost;

/// Update's step.
pub const UPDATE: &str = "Update from the installed file";

/// The step that brings in an installed file no change of the
/// person's meets.
pub const TAKEN: &str = "the installed file's change";

/// Overwrite's step.
pub const OVERWRITE: &str = "Overwrite";

/// Revert's step, on the screen for a file changed on disk and in the
/// File menu.
pub const REVERT: &str = "Revert to saved";

/// Why Update is greyed out for a draft whose base vtium-config knows
/// only by its hash.
pub const NO_BASE_TEXT: &str = "vtium-config cannot merge the change on disk. vtium-config does not have the file that this draft came from.";

/// The step of a snapshot from History, named for when it was
/// replaced, to the minute, as History names it.
pub fn version(version: &Version) -> String {
    let when = crate::report::utc_minute(version.when);
    format!("the snapshot of {when}")
}

/// Revert to saved's question.
pub const REVERT_QUESTION: &str = "Drop every change since the last save?";

/// What Revert to saved drops, as its question counts it.
pub fn lost(lost: &Lost) -> String {
    let changes = match lost.changes {
        1 => "You lose 1 change".to_owned(),
        n => format!("You lose {n} changes"),
    };
    let mut parts = Vec::new();
    if lost.added > 0 || lost.removed > 0 {
        parts.push(crate::drafts::lines(lost.added, lost.removed));
    }
    if lost.font_sets > 0 {
        parts.push(crate::drafts::frit_count(lost.font_sets));
    }
    if lost.schemes > 0 {
        parts.push(crate::schemes::count(lost.schemes));
    }
    if lost.active > 0 {
        parts.push(match lost.active {
            1 => "1 change to the active fonts".to_owned(),
            n => format!("{n} changes to the active fonts"),
        });
    }
    match parts.split_last() {
        None => format!("{changes}."),
        Some((last, [])) => format!("{changes}: {last}."),
        Some((last, rest)) => {
            let rest = rest.join(", ");
            format!("{changes}: {rest}, and {last}.")
        }
    }
}

/// `update` with no installed file.
pub fn nothing_missing(installed: &dyn std::fmt::Display) -> String {
    format!("Nothing to update: nothing changed on disk. {installed} does not exist.")
}

/// `update` when the installed file is the draft's base.
pub fn nothing_changed(installed: &dyn std::fmt::Display, name: &str) -> String {
    format!(
        "Nothing to update: {installed} has not changed since vtium-config made draft {name} from that file."
    )
}

/// `update` after it merged.
pub fn updated(
    name: &str,
    installed: &dyn std::fmt::Display,
    added: usize,
    removed: usize,
) -> String {
    let lines = crate::drafts::lines(added, removed);
    format!("updated draft {name} with the change to {installed}: {lines}")
}

/// Why `update` changed nothing, for a draft whose base vtium-config
/// knows only by its hash.
pub fn cannot_merge(why: &str, name: &str) -> String {
    format!(
        "Nothing changed in draft {name}: {why} Run vtium config install --overwrite to install the draft over the installed file. Or run vtium config revert to start again from the installed file."
    )
}

/// Why `update` changed nothing, where both sides changed the same
/// lines.
pub fn both_changed(places: usize, name: &str, installed: &dyn std::fmt::Display) -> String {
    let places = match places {
        1 => "1 place".to_owned(),
        n => format!("{n} places"),
    };
    format!(
        "Nothing changed in draft {name}: the draft and {installed} changed the same lines in {places}. The list above shows those places. Settle the differences in vtium config tui, or edit the draft with vtium config edit."
    )
}

/// Where a place both sides changed is, as `update` lists it above the
/// draft's lines and the installed file's.
pub fn both_place(both: &Both, name: &str, installed: &dyn std::fmt::Display) -> String {
    let (mine, theirs) = (both.mine_line, both.installed_line);
    format!("draft {name} line {mine} and {installed} line {theirs}:")
}

/// One side of a place both sides changed, where that side has no lines.
pub const NO_LINES: &str = "(no lines)";

/// Why a draft cannot take the name `name`.
pub fn bad_name(name: &str) -> String {
    format!(
        "{name:?} cannot be a draft's name: a name has 1 to 64 letters, digits, '.', '_', '+' or '-'"
    )
}

/// `draft rename` after it renamed.
pub fn renamed(name: &str, new: &str) -> String {
    format!("renamed draft {name} to {new}")
}

/// A failure of `update`, `install --overwrite` or `draft rename` on
/// standard error, after the program's name.
pub fn failed(why: &str) -> String {
    format!("vtium-config: {why}")
}

/// The line after a usage error of `update`, `install --overwrite` or
/// `draft rename`.
pub const TRY_HELP: &str = "Try vtium-config --help.";

/// `update` given an argument other than `--dry-run`.
pub const UPDATE_TAKES: &str = "update accepts only --dry-run";

/// `install --overwrite` given an argument it does not take.
pub const INSTALL_TAKES: &str = "install takes only --force and --overwrite";

/// `draft rename` given other than two names.
pub const RENAME_TAKES: &str = "draft rename requires NAME and NEW";

/// The name of the merged side of `update --dry-run`'s diff.
pub fn after_update(draft: &dyn std::fmt::Display) -> String {
    format!("{draft} (after update)")
}
