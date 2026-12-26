//! Why a pointer file could not be read, shown beside the theme's box.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// A pointer file larger than vtium reads.
pub fn too_large(path: &dyn std::fmt::Display, limit: usize) -> String {
    format!("{path} is larger than {limit} bytes, the largest pointer file that vtium reads")
}

/// A pointer theme given as a file that is not there.
pub fn no_pointer_file(path: &dyn std::fmt::Display) -> String {
    format!("there is no pointer file {path}")
}
