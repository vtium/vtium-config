//! What the files at the crate's root say on screen: the lines of the
//! screen while it is smaller than vtium-config's minimum, and the box
//! over the question before quitting, which names the changes not saved.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// The screen's only line below the minimum size: the `need_cols` by
/// `need_rows` vtium-config needs, and the `cols` by `rows` this screen
/// has.
pub fn too_small(need_cols: u16, need_rows: u16, cols: u16, rows: u16) -> String {
    format!("vtium-config needs {need_cols}×{need_rows}. This screen is {cols}×{rows}. [q] Quit")
}

/// The second line of the screen below the minimum size, while the
/// console draws a font vtium-config gave it: `u` gives back the font
/// and size it had when vtium-config started or last saved.
pub const PUT_FONT_BACK: &str = "[u] Put the font back";

/// The title of the box over the question before quitting and over
/// Revert to saved's question, which names each change that is not saved
/// on its own line.
pub const QUIT_CHANGES: &str = "Not saved";

/// The last row of that box, where the screen has no room to name the
/// `n` changes left: Save's review lists every change.
pub fn more_changes(n: usize) -> String {
    match n {
        1 => "1 more change. Save's review lists every change.".to_owned(),
        n => format!("{n} more changes. Save's review lists every change."),
    }
}
