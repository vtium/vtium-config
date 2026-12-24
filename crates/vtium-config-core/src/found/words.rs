//! The classes of the Fonts tab's tree and why a
//! font file or a color scheme cannot be used.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

pub use vtium_settings::batch::words::COLOR_MAP;

/// The Fonts tab's tree: the class of monospace outline fonts.
pub const MONOSPACE: &str = "Monospace";

/// The Fonts tab's tree: the class of sans serif outline fonts.
pub const SANS_SERIF: &str = "Sans serif";

/// The Fonts tab's tree: the class of serif outline fonts.
pub const SERIF: &str = "Serif";

/// The Fonts tab's tree: the class of the kernel's console fonts.
pub const CONSOLE: &str = "Console fonts (PSF)";

/// The Fonts tab's tree: the class of OpenType files that hold bitmaps.
pub const OPENTYPE_BITMAP: &str = "OpenType bitmaps";

/// The Fonts tab's tree: the class of BDF and PCF bitmap fonts.
pub const BDF_PCF: &str = "BDF and PCF fonts";

/// The Fonts tab's tree: the class of Unifont's `.hex` fonts.
pub const HEX: &str = "Unifont .hex fonts";

/// The Fonts tab's tree: the class of proportional fonts.
pub const PROPORTIONAL: &str = "Proportional";

/// The Fonts tab's tree: the class of symbol and glyph fonts.
pub const SYMBOLS: &str = "Symbols and glyphs";

/// The Fonts tab's tree: the class of the fonts built into vtium.
pub const BUILT_IN: &str = "Built into vtium";

/// The Fonts tab's tree: the class of files the font helper has not
/// described yet.
pub const WAITING: &str = "Not described yet";

/// The Fonts tab's tree: the class of files the font helper cannot read.
pub const UNREADABLE: &str = "Cannot be read";

/// The note of the list of font files when vtium-config cannot read the
/// mount table, which the trust rule needs.
pub fn no_mount_table(e: &dyn std::fmt::Display) -> String {
    format!("vtium-config cannot check the font files because it cannot read the mount table: {e}.")
}

/// Why vtium never reads a color scheme file whose name a look cannot
/// name, beside the file in the Looks tab.
pub const BAD_SCHEME_NAME: &str = "A look cannot name the color scheme in this file. A color scheme's name is the part before .palette. The name holds 1 to 64 characters. Each character is a letter from A to Z or a to z, a digit from 0 to 9, or one of . _ + and -.";

/// Why the Effects tab shows no header for a shader file: the file of
/// its name is a pipe, a device or a socket, which vtium does not read.
pub const NOT_A_REGULAR_FILE: &str = "this path is not a regular file";

/// A face's kind: drawn with outlines or bitmaps, and its spacing.
pub fn drawn(outline: bool, monospaced: bool) -> String {
    let drawn = if outline { "outline" } else { "bitmap" };
    let spacing = if monospaced {
        "monospaced"
    } else {
        "proportional"
    };
    format!("{drawn}, {spacing}")
}
