//! What the font helper's steps say when a preview cannot be drawn, which
//! the Fonts and Looks tabs show in place of the picture: a font set that
//! is not installed, a font file that no font set can name, and a font
//! helper that gave no answer.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// A preview of the font set `font`, which is not installed.
pub fn no_font_set(font: &str) -> String {
    format!("font set {font} is not installed")
}

/// Why the font file at `path` cannot be previewed: the font set that
/// draws the file alone cannot name it.
pub fn unpreviewable(path: &str) -> String {
    format!(
        "{path}: vtium-config cannot preview this font file. A font set cannot name a file with a control character or a # in its name, or a space at its start or end."
    )
}

/// What a font set draws when the font helper gave no answer for it.
pub const FONT_HELPER_NO_ANSWER: &str = "the font helper did not respond";
