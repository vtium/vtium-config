//! The words of the one question that every check point asks before a
//! save or an install of a configuration the check finds problems in:
//! Save's question and Edit as text's in the TUI, and the prompt of the
//! commands that install.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 19: the
//!   question's words and its prompt at a terminal.

use super::Verb;

/// The question over `n` problems: Save's in the TUI, on the message row,
/// and an install's at a terminal, before its keys.
pub fn question(verb: Verb, n: usize) -> String {
    match (verb, n) {
        (Verb::Save, 1) => "Save anyway, with 1 problem?".to_owned(),
        (Verb::Save, n) => format!("Save anyway, with {n} problems?"),
        (Verb::Install, 1) => "Install anyway, with 1 problem?".to_owned(),
        (Verb::Install, n) => format!("Install anyway, with {n} problems?"),
    }
}

/// The question over `n` problems as a command asks it at a terminal,
/// with the keys that answer it, no first among the others because it is
/// the default.
pub fn prompt(verb: Verb, n: usize) -> String {
    let question = question(verb, n);
    format!("{question} [y/N/p/e]")
}
