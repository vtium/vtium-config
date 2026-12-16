//! The words of a pointer theme's card: why it has no picture, which the
//! line beside the theme's box shows, and why the font helper's answer
//! could not be read.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// Why the card has no picture where the preview area is too small.
pub const NO_ROOM: &str = "the preview area is too small to show the pointers at this size";

/// A pointer file larger than vtium reads.
pub fn too_large(path: &dyn std::fmt::Display, limit: usize) -> String {
    format!("{path} is larger than {limit} bytes, the largest pointer file that vtium reads")
}

/// A pointer theme given as a file that is not there.
pub fn no_pointer_file(path: &dyn std::fmt::Display) -> String {
    format!("there is no pointer file {path}")
}

/// A picture frame of the font helper that does not read.
pub const BAD_PICTURE: &str =
    "the font helper sent a pointer picture that vtium-config cannot read";

/// The font helper could not be sent a request.
pub fn helper_failed(e: &dyn std::fmt::Display) -> String {
    format!("the font helper: {e}")
}

/// A frame of the font helper that no pointer request expects.
pub const UNEXPECTED: &str = "the font helper sent an unexpected answer";
