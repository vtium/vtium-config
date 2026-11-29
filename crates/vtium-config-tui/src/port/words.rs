//! What the terminal's side of the loop says on standard error: why the
//! step that runs a program with its signals released could not run it.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// The line on standard error when `program` could not run, for the
/// reason `why`.
pub fn cannot_run(program: &str, why: &std::io::Error) -> String {
    format!("vtium-config: cannot run {program}: {why}")
}
