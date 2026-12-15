//! What File › History says on screen: its submenu's line with no earlier
//! version, the sheet of a version with its two buttons, and the message
//! line after Use this version.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - ADR-1403 D11, "One flow for every change": History's sheet offers
//!   View changes and Use this version.

/// The one line of History's submenu with no earlier version.
pub const NONE: &str = "No earlier version";

/// Why there is none, beside that line.
pub const NONE_WHY: &str = "no save replaced one yet";

/// The message line after Use this version loaded the snapshot of
/// `when` into the draft as one change. The top row says that the change
/// is not saved, so the line leaves that out and fits 80 columns.
pub fn used(when: &str) -> String {
    format!("Restored the snapshot of {when} as 1 change. Press [Ctrl+Z] to undo.")
}

/// View changes' line on the version's sheet, after its key.
pub const VIEW: &str = "View changes       what it would change in the open document, read-only";

/// Use this version's line on the version's sheet, after its key.
pub const USE: &str = "Use this version   loads it as one change; [Ctrl+Z] takes it back";

/// The version's sheet's title, by `when` it was replaced.
pub fn title(when: &str) -> String {
    format!("The version of {when}")
}

/// The version's sheet's first line: until `when` it was installed, and
/// the save of the configuration `draft` that replaced it.
pub fn replaced(draft: &str, when: &str) -> String {
    format!("Installed until {when}, when a save of {draft} replaced it.")
}
