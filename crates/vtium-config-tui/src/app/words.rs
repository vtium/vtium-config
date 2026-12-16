//! What the TUI's state machine says on its own: the message line of the
//! first screen while the resources on this machine are read, the message
//! line while a fix waits for the font helper before it starts, the message
//! line for an Actions item that cannot act or is not built, the name of a
//! device with no connector and no name, the question before quitting with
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

/// The message line while a fix that `[f] Fix` asked for waits to start,
/// because the font helper has not answered everything the TUI asked it,
/// such as what each font found is on a first start.
pub const FIX_WAITS: &str = "The fix waits for the font helper to finish its work.";

/// The message line of the first screen while vtium-config reads the
/// fonts, effects, color schemes and pointer themes on this machine, which
/// it reads once that screen shows.
pub const READING: &str =
    "vtium-config reads the fonts, effects, color schemes and pointer themes here…";

/// A device that came or went, in the line after Read devices again,
/// where it has neither a connector nor a name.
pub const A_DEVICE: &str = "a device";

/// The line vtium-config prints as it leaves while the configuration
/// `name` has `n` changes not saved.
pub fn farewell(name: &str, n: usize) -> String {
    match n {
        1 => format!(
            "vtium-config: {name} has 1 change that is not saved. Run vtium config tui to open {name} again."
        ),
        n => format!(
            "vtium-config: {name} has {n} changes that are not saved. Run vtium config tui to open {name} again."
        ),
    }
}

/// The question on the message row when `q` would quit while `n` changes
/// are not saved: the fact, and that quitting leaves them in the draft.
/// The action bar under it names the keys: Save, then quit; Quit; or
/// Cancel, which stays.
pub fn quit_question(n: usize) -> String {
    match n {
        1 => "1 change is not saved. If you quit, the draft keeps the change.".to_owned(),
        n => format!("{n} changes are not saved. If you quit, the draft keeps the changes."),
    }
}
