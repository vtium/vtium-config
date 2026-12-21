//! Help and errors from the standalone spectrum player.

/// The command line accepted by the player.
pub const USAGE: &str = "vtium-spectrum [play|loop|sample|ans|cp437] [80|160] [turn] [1-4]";
/// The output file must receive all bytes, including binary metadata.
pub const PIPE: &str = "Redirect the picture to a file.";
/// A live run needs the host to support the picture.
pub const CONSOLE: &str =
    "Live playback needs a vtium console with color. Use sample to save a frame.";
/// A window cannot hold the selected grid.
pub fn small(cols: usize, rows: usize) -> String {
    format!("The picture needs at least {cols} columns and {rows} rows.")
}
