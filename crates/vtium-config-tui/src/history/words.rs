//! What File › History says on screen: its submenu's line with no earlier
//! snapshot, the sheet of a snapshot with its two buttons, and the message
//! line after Use this snapshot.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - ADR-1403 D11, "One flow for every change": History's sheet offers
//!   View changes and Use this snapshot.

/// The one line of History's submenu with no earlier snapshot.
pub const NONE: &str = "No earlier snapshot";

/// The first line of History's submenu, the snapshot the last save
/// replaced, with its time beside it. A step names it by these words.
pub const NEWEST: &str = "The newest snapshot";

/// Why there is none, beside that line.
pub const NONE_WHY: &str = "no save replaced one yet";

/// The message line after Use this snapshot loaded the snapshot of
/// `when` into the draft as one change. The top row says that the change
/// is not saved, so the line leaves that out and fits 80 columns.
pub fn used(when: &str) -> String {
    format!("Restored the snapshot of {when} as 1 change. Press [Ctrl+Z] to undo.")
}

/// View changes' line on the snapshot's sheet, after its key.
pub const VIEW: &str = "View changes       the snapshot against the open document, read-only";

/// Use this snapshot's line on the snapshot's sheet, after its key.
pub const USE: &str = "Use this snapshot  loads it as one change, which [Ctrl+Z] undoes";

/// The snapshot's sheet's title, by `when` it was replaced.
pub fn title(when: &str) -> String {
    format!("Snapshot of {when}")
}

/// The snapshot's sheet's first line: until `when` it was installed, and
/// the save of the configuration `draft` that replaced it.
pub fn replaced(draft: &str, when: &str) -> String {
    format!("Installed until {when}. Then {draft} replaced the file.")
}
