//! What the File and Actions menus say: their items' names of more than
//! one word, and the reasons beside a greyed item.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - ADR-1403 D11, "The menus": an item with nothing to act on is greyed
//!   out with its reason.

/// The reason beside an item whose action no card has built yet.
pub const NOT_BUILT: &str = "not built yet";

/// The reason beside Undo with nothing to undo.
pub const NOTHING_TO_UNDO: &str = "nothing to undo";

/// The reason beside Redo with nothing to redo.
pub const NOTHING_TO_REDO: &str = "nothing to redo";

/// File › Undo with a step to take back: the step's name, which a change
/// to vtium.conf's keys gives in the words of Save's review.
pub fn undo_step(step: &str) -> String {
    format!("Undo: {step}")
}

/// File › Redo with a step to make again.
pub fn redo_step(step: &str) -> String {
    format!("Redo: {step}")
}

/// File › Show changes.
pub const SHOW_CHANGES: &str = "Show changes";

/// File › Edit as text….
pub const EDIT_AS_TEXT: &str = "Edit as text…";

/// File › Revert to saved….
pub const REVERT_TO_SAVED: &str = "Revert to saved…";

/// The last item of File › Open ›, which opens the Manage sheet.
pub const MANAGE_CONFIGURATIONS: &str = "Manage configurations…";

/// Actions › Install as a system font….
pub const INSTALL_SYSTEM_FONT: &str = "Install as a system font…";

/// Actions menu entry while sudo is available.
pub const FORGET_SUDO: &str = "Forget sudo authorization";

/// Status on the rule above the action bar.
pub const SUDO_ACTIVE: &str = " sudo active ";

/// The action failed, so the indicator stays on.
pub const SUDO_FAILED: &str = "Could not clear this session's sudo authorization.";

/// Actions › Read devices again.
pub const READ_DEVICES_AGAIN: &str = "Read devices again";
