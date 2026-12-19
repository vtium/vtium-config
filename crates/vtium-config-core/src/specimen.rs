//! A size's specimen (ADR-1201 D4): a few lines of Latin and box drawing
//! in a frit at the pixel height a size gives, as an RGBA picture.
//!
//! The glyph engine runs where the console runs it, in the helper the
//! console starts, `vtium-font-helper`, under the helper's own sandbox:
//! [`draw`] starts it, asks it for the frit's cell at the height, then for
//! the specimen's characters at that cell, and lays out the glyphs it
//! answers with. The TUI's process parses no font, only the glyph chunk
//! format the console reads, through vtium-font's reader. The helper is
//! given [`HELPER_WAIT`] to answer, and is ended past it.
//!
//! The detailed specimen ends with a line of superscripts and subscripts,
//! [`SCRIPT_LINE`] (ADR-1202 D14). Its small glyphs come from the helper,
//! which makes them as it makes the console's, and the helper says how it
//! made them, which the summary carries for the caption.
//!
//! [`pointers`] draws a pointer theme's pointers the same way, through the
//! same font helper, for the Looks tab's card of a pointer theme.

mod card;
mod draw;
mod gpu;
mod helper;
mod lines;
pub mod pointers;
mod sample;
mod shot;
mod sources;

use std::time::Duration;

pub use card::{
    CardAsk, Laid, LaidCell, asks, braille_source, draw_laid, frit_braille_source, lay_out_card,
};
pub use gpu::GlAt;
pub use helper::Helper;
pub(crate) use helper::{frame, start_as};
pub(crate) use lines::sample_text;
pub use lines::{DETAIL, LINES, SCRIPT_LINE, detail_lines, lines};
pub use sample::{
    Sample, Summary, detail, draw, drawn_cell, font_sample, own_cell, sample, screen,
};
pub use shot::{Filter, Filtered, Outcome, SchemeColors, Shot, shown, through, through_at};
pub use sources::{Found, Sources, found_of, sources_through, warnings_of};

use draw::{MARK, PAPER, outline};
use helper::{failure_sent, text, with_helper};

/// Where a character of a specimen is drawn from (ADR-1201 D4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The frit's own sources.
    Font,
    /// The built-in font, which draws what the frit lacks.
    BuiltIn,
    /// Neither: the console draws nothing there.
    Missing,
}

/// The most pixels a picture takes, across and down: 3 MiB of RGBA, and
/// 4 MiB of kitty graphics' base64. A picture is cut to its area on the
/// screen first, and to this past it.
pub const PICTURE_MAX: (u32, u32) = (1024, 768);

/// How long the helper has to answer.
pub const HELPER_WAIT: Duration = Duration::from_secs(5);

/// A picture: its size in pixels and its pixels, RGBA, row by row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Picture {
    /// Fit a preview to its pixel budget before sending it to the terminal.
    /// Repeating whole pixels keeps the edges of bitmap letters sharp.
    pub(crate) fn fit_sample(self, (w, h): (u32, u32)) -> Self {
        use vtium_font_helper::resample::{Image, Method, resize};

        let (sw, sh) = (self.width, self.height);
        let (width, height) = if sw > w || sh > h {
            // Both rectangles are bounded by PICTURE_MAX.
            if w * sh <= h * sw {
                (w, (w * sh + sw / 2) / sw)
            } else {
                ((h * sw + sh / 2) / sh, h)
            }
        } else {
            let scale = even_scale((w / sw).min(h / sh));
            if scale == 1 {
                return self;
            }
            (sw * scale, sh * scale)
        };
        let source = Image {
            width: sw,
            height: sh,
            pixels: self.rgba,
        };
        let image = resize(&source, width, height, Method::Nearest);
        Self {
            width: image.width,
            height: image.height,
            rgba: image.pixels,
        }
    }

    /// Sets pixel (`x`, `y`) to `color`, where the picture has it.
    fn put(&mut self, x: u32, y: u32, color: [u8; 3]) {
        if x >= self.width || y >= self.height {
            return;
        }
        let at = usize::try_from(
            u64::from(y)
                .saturating_mul(u64::from(self.width))
                .saturating_add(u64::from(x))
                .saturating_mul(4),
        )
        .unwrap_or(usize::MAX);
        if let Some(px) = self.rgba.get_mut(at..at.saturating_add(3)) {
            px.copy_from_slice(&color);
        }
    }

    /// The color of pixel (`x`, `y`), where the picture has it.
    fn at(&self, x: u32, y: u32) -> Option<[u8; 3]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let at = usize::try_from(
            u64::from(y)
                .saturating_mul(u64::from(self.width))
                .saturating_add(u64::from(x))
                .saturating_mul(4),
        )
        .ok()?;
        let px = self.rgba.get(at..at.checked_add(3)?)?;
        Some([*px.first()?, *px.get(1)?, *px.get(2)?])
    }
}

/// Enlarge by an even factor, or keep the original when two copies do not fit.
fn even_scale(fits: u32) -> u32 {
    (fits / 2 * 2).max(1)
}

/// The largest even multiple that leaves 32 columns and five rows for
/// the sample. In a shallow pane, four rows still show a command and
/// its output, the digit comparisons, and common symbols at twice the size.
pub(crate) fn sample_scale(cell: vtium_font::Cell, max: (u32, u32)) -> u32 {
    let cols = max
        .0
        .min(PICTURE_MAX.0)
        .checked_div(cell.width)
        .unwrap_or(0);
    let rows = max
        .1
        .min(PICTURE_MAX.1)
        .checked_div(cell.height)
        .unwrap_or(0);
    let down = (rows / 5).max((rows / 4).min(2));
    even_scale((cols / 32).min(down).min(4))
}

/// The column count for a single character in a specimen. The preview
/// paints isolated marks in a cell of their own.
fn columns(c: char) -> u8 {
    vtium_term::cluster_width(&[c]).max(1)
}

/// The pixel height `points` gives at `dpi` dots per inch, to the nearest
/// pixel: a point is 1/72 of an inch.
pub fn pixel_height(points: u32, dpi: u32) -> u32 {
    points.saturating_mul(dpi).saturating_add(36) / 72
}

#[cfg(test)]
#[expect(
    clippy::indexing_slicing,
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "a test fails by panicking"
)]
mod tests;
