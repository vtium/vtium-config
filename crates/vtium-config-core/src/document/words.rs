//! The words of a document's refusals, of its undo and redo, which the
//! message line shows, and of the edits of vtium.conf that no command of
//! vtium config makes, which a step's command shows in their place.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// Why a font set cannot take a built-in font's name.
pub fn built_in(set: &str) -> String {
    format!("{set} is a built-in font, not a font set.")
}

/// Why a font set cannot have the name `set`.
pub fn bad_name(set: &str) -> String {
    format!(
        "{set:?} cannot be a font set's name. A font set's name holds only letters, digits, ., _, + and -."
    )
}

/// Why the font set `set` cannot be removed.
pub fn nothing_to_remove(set: &str) -> String {
    format!("No font set named {set} is installed or added, so there is nothing to remove.")
}

/// What Ctrl+Z did.
pub fn undid(step: &str) -> String {
    format!("Undid {step}. [Ctrl+Y] redoes it.")
}

/// What Ctrl+Y did.
pub fn redid(step: &str) -> String {
    format!("Redid {step}. [Ctrl+Z] undoes it.")
}

/// Ctrl+Z with nothing to undo.
pub const NOTHING_TO_UNDO: &str = "Nothing to undo.";

/// Ctrl+Y with nothing to redo.
pub const NOTHING_TO_REDO: &str = "Nothing to redo.";

/// The command of a step that adds a look with a vtlook, on the line after
/// the `vtium config look add` command, since no command sets a vtlook.
pub fn wrote_vtlook(vtlook: &str, look: &str) -> String {
    format!("vtium-config wrote vtlook = {vtlook} into [look {look}]")
}

/// The command of a step that writes the `[labels]` section, which no
/// command of `vtium config` writes.
pub const WROTE_LABELS: &str = "vtium-config wrote the [labels] section";
