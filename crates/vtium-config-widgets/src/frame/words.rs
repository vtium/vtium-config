//! What the frame's top row says on screen besides the menus' and the
//! tabs' names: the mode a playing macro runs in, and the count of the
//! changes not saved.
//!
//! References:
//! - ADR-1208 D5: "scratch copy" or LIVE on the top row.
//! - ADR-1403 D11, "The frame": the facts at the top row's right.

/// The mode on the top row, after the document's name, while a macro
/// plays on a scratch copy of the configuration.
pub const SCRATCH_COPY: &str = "scratch copy";

/// The count of the changes not saved on the top row, after `●`, where
/// the row has room for the words.
pub fn not_saved(n: usize) -> String {
    format!("{n} not saved")
}
