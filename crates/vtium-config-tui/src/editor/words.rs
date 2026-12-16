//! What Edit as text says on screen: the name of its step in the undo
//! history, the message line after the editor returns, and the question
//! to edit again when the check found problems.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - ADR-1403 D11, "Show changes and Edit as text": the check on return
//!   and the question to edit again.

/// The step of the undo history, as the message line and the File menu
/// name it.
pub const STEP: &str = "Edit as text";

/// The message line on a loop with no editor to run.
pub const NO_EDITOR: &str = "Edit as text cannot run an editor here.";

/// The message line when the editor left the text as it was.
pub const UNCHANGED: &str = "No changes made in Edit as text.";

/// The message line when the editor `editor` ended with a failure.
pub fn failed(editor: &str) -> String {
    format!("The configuration is unchanged. The editor {editor} failed.")
}

/// The message line when the text came back changed: `added` lines
/// added and `removed` removed.
pub fn changed(added: usize, removed: usize) -> String {
    let lines = vtium_config_core::drafts::lines(added, removed);
    format!("Edit as text: {lines}, not saved. [Ctrl+Z] undoes the edit.")
}

/// The question after the check found `n` problems, the first of them
/// `first`.
pub fn again(n: usize, first: Option<&String>) -> String {
    match (n, first) {
        (1, Some(line)) => {
            let line = line.trim_end_matches('.');
            format!("The check found 1 problem: {line}. Edit again?")
        }
        (n, Some(line)) => {
            let line = line.trim_end_matches('.');
            format!("The check found {n} problems: {line}. Edit again?")
        }
        (1, None) => "The check found 1 problem. Edit again?".to_owned(),
        (n, None) => format!("The check found {n} problems. Edit again?"),
    }
}
