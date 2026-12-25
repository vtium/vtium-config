//! The colors of the configuration screens.
//!
//! References:
//! - ADR-1403 D7: the colors of the sections in Flow.

pub use vtium_widgets::color::{Color, Style, enabled, sgr_cells};

/// The section colors used by the tests of the palette and roles.
#[cfg(test)]
pub(crate) mod palette {
    use super::Color;

    pub const DISPLAYS: Color = Color::BrightCyan;
    pub const DISPLAY_RULES: Color = Color::Cyan;
    pub const LOOKS: Color = Color::BrightMagenta;
    pub const INPUT_RULES: Color = Color::Green;
    pub const INPUTS: Color = Color::BrightGreen;
    /// An error.
    pub const ERROR: Color = Color::BrightRed;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sections_take_the_record_s_colors() {
        use palette::*;
        assert_eq!(
            [DISPLAYS, DISPLAY_RULES, LOOKS, INPUT_RULES, INPUTS, ERROR].map(Color::index),
            [14, 6, 13, 2, 10, 9]
        );
    }
}
