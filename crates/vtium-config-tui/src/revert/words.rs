//! What File › Revert to saved… says on screen: the File menu's reason
//! beside the greyed item, the question that counts what is lost, and the
//! message line after the revert.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - ADR-1403 D11, "One flow for every change": Revert to saved asks
//!   first, and its question counts what is lost.

use vtium_config_core::versions::revert::Lost;
use vtium_config_core::versions::words as said;

/// The message line, with nothing to drop.
pub const NOTHING: &str = "Nothing to revert: the configuration is what is saved.";

/// The File menu's reason beside the greyed item, with nothing to drop.
pub const NOTHING_TO_DROP: &str = "nothing to drop";

/// The question before the revert, which counts what is `lost`.
pub fn question(lost: &Lost) -> String {
    let question = said::REVERT_QUESTION;
    let lost = said::lost(lost);
    format!("{question} {lost}")
}

/// The message line after the revert of `n` changes.
pub fn done(n: usize) -> String {
    match n {
        1 => {
            "Reverted to saved, as /etc/vtium/vtium.conf holds it. [Ctrl+Z] brings back the change."
                .to_owned()
        }
        n => format!(
            "Reverted to saved, as /etc/vtium/vtium.conf holds it. [Ctrl+Z] brings back the {n} changes."
        ),
    }
}
