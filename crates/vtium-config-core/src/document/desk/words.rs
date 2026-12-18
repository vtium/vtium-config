//! The words of the desk, which keeps the drafts: why it refuses to
//! rename or delete a configuration, which the Manage sheet and the
//! message line show.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// Why a desk that cannot rename a draft refuses.
pub const NO_RENAME: &str = "vtium-config cannot rename a configuration here.";

/// Why a desk that cannot delete a draft refuses.
pub const NO_REMOVE: &str = "vtium-config cannot delete a configuration here.";

/// Why a configuration that does not exist cannot be renamed or
/// deleted.
pub fn no_such(name: &str) -> String {
    format!("There is no configuration named {name}.")
}

/// Why a configuration cannot take a name another one has.
pub fn taken(name: &str) -> String {
    format!("{name} is taken: another configuration has that name.")
}

/// Why the open configuration cannot be deleted.
pub fn open_now(name: &str) -> String {
    format!(
        "vtium-config cannot delete {name}, because {name} is open. Open another configuration first."
    )
}

/// Why the real desk cannot write a base it knows only by its hash.
pub const BASE_WITHOUT_TEXT: &str = "vtium-config cannot record the base of this draft. vtium-config knows only the hash of the base, and the store needs the text of the installed file.";

/// Why a change was not made, on the message line, when the desk could
/// write only part of the draft `name` and could not put back what it
/// held: `why` is the first failure.
pub fn cut_short(name: &str, why: &str) -> String {
    format!(
        "{why} vtium-config wrote only part of draft {name}, and could not put back the earlier text. The draft on disk can differ from the screen until the next change writes the draft again."
    )
}

/// The family name cannot be stored in vtium-config.conf.
pub const BAD_FAMILY: &str =
    "This font has a name that vtium-config cannot save in the settings file.";
