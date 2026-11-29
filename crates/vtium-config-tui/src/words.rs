//! What the files at the crate's root say on screen: the lines of the
//! screen while it is smaller than vtium-config's minimum.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// The screen's only line below the minimum size: the `need_cols` by
/// `need_rows` vtium-config needs, and the `cols` by `rows` this screen
/// has.
pub fn too_small(need_cols: u16, need_rows: u16, cols: u16, rows: u16) -> String {
    format!("vtium-config needs {need_cols}×{need_rows}; this screen is {cols}×{rows}. [q] Quit")
}

/// The second line of the screen below the minimum size, while the
/// console draws a font vtium-config gave it: `u` gives back the font
/// and size it had when vtium-config started or last saved.
pub const PUT_FONT_BACK: &str = "[u] Put the font back";
