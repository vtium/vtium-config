//! What the TUI's state machine says on its own: the message line for
//! an Actions item that cannot act or is not built, the name of a device
//! with no connector and no name, the question before quitting with
//! changes not saved, and the line vtium-config prints as it leaves with
//! changes not saved.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - ADR-1403 D11, "Quitting": leaving says how many changes wait.
//! - ADR-1403 D11, its note of 2026-11-29 under "Quitting, Ctrl-C and the signals": `q` asks first while changes are not saved.

/// The message line when Install as a system font… is chosen where the
/// highlighted item is not a font of the person's own: on what it acts,
/// `on`.
pub fn install_acts(on: &str) -> String {
    format!("Install as a system font… acts {on}.")
}

/// The message line when an item whose action is not built yet, `what`,
/// is chosen.
pub fn not_built(what: &str) -> String {
    format!("{what} is not built yet.")
}

/// A device that came or went, in the line after Read devices again,
/// where it has neither a connector nor a name.
pub const A_DEVICE: &str = "a device";

/// The line vtium-config prints as it leaves while the configuration
/// `name` has `n` changes not saved.
pub fn farewell(name: &str, n: usize) -> String {
    match n {
        1 => format!(
            "vtium-config: {name} has 1 change, not saved. vtium config tui opens it again."
        ),
        n => format!(
            "vtium-config: {name} has {n} changes, not saved. vtium config tui opens them again."
        ),
    }
}

/// The question on the message row when `q` would quit while `n` changes
/// are not saved: Save, then quit; quit, which leaves them in the draft;
/// or stay.
pub fn quit_question(n: usize) -> String {
    match n {
        1 => "1 change is not saved. [s] Save, then quit  [q] Quit, the draft keeps it  [Esc] Stay"
            .to_owned(),
        n => format!(
            "{n} changes are not saved. [s] Save, then quit  [q] Quit, the draft keeps them  [Esc] Stay"
        ),
    }
}
