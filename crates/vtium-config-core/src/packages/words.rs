//! The words of the advice on a font a font set names and this machine
//! lacks, which the check's report and the Problems list add to the line.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// What resolves a font that is named but not found.
pub const MAKE_AVAILABLE: &str =
    "To resolve the problem, make the font files available on this machine.";

/// The package that installs a missing font.
pub fn install(package: &str) -> String {
    format!("Install the package {package}.")
}
