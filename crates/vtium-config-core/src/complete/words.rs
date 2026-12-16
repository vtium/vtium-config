//! What `vtium-config completion` says when the words after it name no
//! shell it writes a script for. The candidates `vtium-config complete`
//! prints carry the command tree's own words, and a draft's and the
//! library's names as their files write them.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// The usage error of `vtium-config completion` with no shell, or with
/// more words after the shell.
pub const COMPLETION_TAKES: &str =
    "completion takes one shell to write the script for: zsh, bash or fish.";

/// The usage error of `vtium-config completion SHELL` when SHELL is no
/// shell vtium-config writes a script for.
pub fn no_such_shell(shell: &str) -> String {
    format!(
        "vtium-config has no completion script for {shell}. vtium-config writes completion scripts for zsh, bash and fish."
    )
}
