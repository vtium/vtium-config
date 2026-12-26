//! The picture of a pointer theme's pointers, which the Looks tab shows on
//! the card of the highlighted pointer theme as the Fonts tab shows a
//! font's sample: the arrow, the text cursor, the hand, the busy pointer
//! and the sideways resize pointer. The console size sets the layout.
//! The helper draws the sample at up to [`POINTER_SIDE_MAX`] pixels.
//!
//! vtium-config reads the theme's files the way the console reads them,
//! and the font helper draws them in its sandbox, as it draws them for the
//! console. An SVG pointer file is read whole, and each shape's symbol is
//! drawn at that limit. A cursor theme's folder serves each shape from the
//! first of the shape's file names in its `cursors` folder that the font
//! helper draws, at the size nearest that limit. So the TUI's
//! process parses no pointer file. A shape the theme has no picture of
//! shows an empty box, where the console draws its own picture instead.
//!
//! References:
//! - ADR-1210 D3 and D4: ask the client for each shape and keep a failed request apart from a missing shape.
//! - ADR-1309 D3: which file of a cursor theme serves each shape.
//! - ADR-1309 D5: the console reads the pointer file, and the font helper draws it in its sandbox.
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet: the highlighted pointer theme's preview card.

use std::io::Read;
use std::path::Path;
use std::sync::Arc;

use vtium_font_helper::client::{Client, Pointer, PointerAnswer};
use vtium_render::{POINTER_SIDE_MAX, POINTER_SVG_BYTES_MAX, XCURSOR_FILE_MAX};
use vtium_term::PointerShape;

use super::{Helper, MARK, PAPER, Picture, PreviewError, outline};

pub mod words;

/// The shapes the card shows, in order, each with the word the line
/// beside the card names it by.
pub const SHAPES: [(PointerShape, &str); 5] = [
    (PointerShape::Default, "arrow"),
    (PointerShape::Text, "text"),
    (PointerShape::Pointer, "hand"),
    (PointerShape::Wait, "wait"),
    (PointerShape::EwResize, "resize"),
];

/// The sizes a cursor theme's picture is asked at, as `pointer-size`
/// allows.
pub const SIZES: std::ops::RangeInclusive<u32> = 8..=POINTER_SIDE_MAX;

/// What came of one shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Got {
    /// The font helper drew the theme's picture of the shape.
    Drawn,
    /// The theme has no picture of the shape, so the console draws its
    /// own.
    Missing,
    /// The font helper cannot draw the theme's picture of the shape, for
    /// this reason, so the console draws its own.
    Refused(String),
}

/// The card: the picture of the shapes, and what came of each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub picture: Picture,
    pub shapes: Vec<(PointerShape, Got)>,
}

/// One pointer drawn: its sides and its premultiplied RGBA pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Drawn {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

/// All five shapes share the same SVG file.
enum Artwork {
    Svg(Arc<[u8]>),
    Xcursor(Vec<u8>),
}

/// The files one shape may come from, in the order they are tried: for an
/// SVG file, the file once; for a cursor theme, each of the shape's files
/// the folder holds. `Err` holds why a file could not be read.
type Tries = Vec<Result<Artwork, String>>;

/// The bytes of the file at `path`, at most `limit` of them; `Ok(None)`
/// when there is no file there.
fn read(path: &Path, limit: usize) -> Result<Option<Vec<u8>>, String> {
    let file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut bytes = Vec::new();
    let most = u64::try_from(limit).unwrap_or(u64::MAX).saturating_add(1);
    file.take(most)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() > limit {
        return Err(words::too_large(&path.display(), limit));
    }
    Ok(Some(bytes))
}

/// Read the artwork before starting the font helper's wait.
fn artwork(theme: &Path) -> Result<Vec<(PointerShape, Tries)>, String> {
    if !crate::found::pointers::is_folder(theme) {
        let bytes: Arc<[u8]> = read(theme, POINTER_SVG_BYTES_MAX)?
            .ok_or_else(|| words::no_pointer_file(&theme.display()))?
            .into();
        return Ok(SHAPES
            .iter()
            .map(|&(shape, _)| (shape, vec![Ok(Artwork::Svg(bytes.clone()))]))
            .collect());
    }
    let cursors = theme.join("cursors");
    Ok(SHAPES
        .iter()
        .map(|&(shape, _)| {
            let tries = shape
                .theme_names()
                .iter()
                .filter_map(|name| {
                    read(&cursors.join(name), XCURSOR_FILE_MAX)
                        .transpose()
                        .map(|file| file.map(Artwork::Xcursor))
                })
                .collect();
            (shape, tries)
        })
        .collect())
}

/// Each shape and its picture, or what came of it.
type Answered = Vec<(PointerShape, Result<Drawn, Got>)>;

/// Try each name until one draws. An unreadable or refused file leaves
/// the next name to try. A failed request ends the whole card.
fn draw_all(
    client: &mut Client,
    shapes: Vec<(PointerShape, Tries)>,
) -> Result<Answered, PreviewError> {
    let mut out = Vec::new();
    for (shape, tries) in shapes {
        let mut got = Err(Got::Missing);
        for file in &tries {
            let file = match file {
                Ok(Artwork::Svg(bytes)) => Pointer::Svg(bytes),
                Ok(Artwork::Xcursor(bytes)) => Pointer::Xcursor(bytes),
                Err(why) => {
                    got = Err(Got::Refused(why.clone()));
                    continue;
                }
            };
            match client.pointer(shape, file, POINTER_SIDE_MAX)? {
                PointerAnswer::Picture(p) => {
                    got = Ok(Drawn {
                        width: p.width,
                        height: p.height,
                        rgba: p.rgba,
                    });
                    break;
                }
                PointerAnswer::Missing => got = Err(Got::Missing),
                PointerAnswer::Refused(why) => got = Err(Got::Refused(why)),
            };
        }
        out.push((shape, got));
    }
    Ok(out)
}

/// The empty space around each pointer in its square, in pixels.
fn margin(size: u32) -> u32 {
    (size / 4).max(4)
}

/// Wrap at the console size, then draw each square at the resolution of
/// the supplied artwork. The shared preview fits the whole card once.
fn lay_out(drawn: &[(PointerShape, Result<Drawn, Got>)], size: u32, max: (u32, u32)) -> Picture {
    let side = drawn
        .iter()
        .filter_map(|(_, d)| d.as_ref().ok())
        .map(|d| d.width.max(d.height))
        .max()
        .unwrap_or(size);
    let square = side + 2 * margin(side);
    let slot = size + 2 * margin(size);
    let count = u32::try_from(drawn.len()).unwrap_or(1).max(1);
    let across = (max.0 / slot).clamp(1, count);
    let (width, height) = (across * square, count.div_ceil(across) * square);
    let pixels = usize::try_from(u64::from(width) * u64::from(height)).unwrap_or(0);
    let mut picture = Picture {
        width,
        height,
        rgba: [PAPER[0], PAPER[1], PAPER[2], 0xff].repeat(pixels),
    };
    let stride = usize::try_from(width).unwrap_or(0).saturating_mul(4);
    for (at, (_, d)) in (0u32..).zip(drawn) {
        let left = (at % across).saturating_mul(square);
        let top = (at / across).saturating_mul(square);
        match d {
            Ok(d) => {
                let x = left.saturating_add(square.saturating_sub(d.width) / 2);
                let y = top.saturating_add(square.saturating_sub(d.height) / 2);
                over(&mut picture, d, (x, y));
            }
            Err(_) => {
                let side = side.saturating_add(2);
                let corner = square.saturating_sub(side) / 2;
                let at = (left.saturating_add(corner), top.saturating_add(corner));
                outline(&mut picture.rgba, stride, MARK, at, (side, side));
            }
        }
    }
    picture
}

/// Draws the premultiplied pointer `d` over `picture` with its top left
/// at `at`.
fn over(picture: &mut Picture, d: &Drawn, at: (u32, u32)) {
    let (pixels, _) = d.rgba.as_chunks::<4>();
    for (i, px) in (0u32..).zip(pixels) {
        let (x, y) = (
            at.0.saturating_add(i % d.width),
            at.1.saturating_add(i / d.width),
        );
        if x >= picture.width || y >= picture.height {
            continue;
        }
        let Ok(spot) = usize::try_from(
            (u64::from(y) * u64::from(picture.width) + u64::from(x)).saturating_mul(4),
        ) else {
            continue;
        };
        let Some(dst) = picture.rgba.get_mut(spot..spot.saturating_add(3)) else {
            continue;
        };
        let alpha = u32::from(px.get(3).copied().unwrap_or(0));
        for (out, src) in dst.iter_mut().zip(px) {
            let below = u32::from(*out) * (255 - alpha) / 255;
            *out = u8::try_from((u32::from(*src) + below).min(255)).unwrap_or(u8::MAX);
        }
    }
}

/// Draw the five shapes at preview resolution, using the console's
/// pointer size for their spacing and line breaks.
pub fn card(
    helper: &Helper,
    theme: &Path,
    size: u32,
    max: (u32, u32),
) -> Result<Card, PreviewError> {
    let shapes = artwork(theme)?;
    let drawn = draw_all(&mut helper.client()?, shapes)?;
    let picture = lay_out(&drawn, size.clamp(*SIZES.start(), *SIZES.end()), max);
    Ok(Card {
        picture,
        shapes: drawn
            .into_iter()
            .map(|(shape, d)| (shape, d.map_or_else(|got| got, |_| Got::Drawn)))
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(side: u32) -> Drawn {
        Drawn {
            width: side,
            height: side,
            rgba: [0xff, 0xff, 0xff, 0xff].repeat(usize::try_from(side * side).unwrap_or(0)),
        }
    }

    /// Five pointers lie side by side where the place is wide enough, and
    /// wrap into a second row where it is not; a very narrow card stacks them.
    #[test]
    fn the_pointers_lie_side_by_side_and_wrap_where_the_place_is_narrow() {
        let five: Vec<_> = SHAPES.iter().map(|&(s, _)| (s, Ok(drawn(16)))).collect();
        // a square of 16 pixels and a margin of 4 on each side
        let wide = lay_out(&five, 16, (400, 100));
        assert_eq!((wide.width, wide.height), (120, 24));
        let narrow = lay_out(&five, 16, (72, 100));
        assert_eq!((narrow.width, narrow.height), (72, 48));
        let column = lay_out(&five, 16, (20, 100));
        assert_eq!((column.width, column.height), (24, 120));
    }

    /// A pointer's white pixels land on the paper inside its square, and
    /// a missing shape leaves an empty box with paper inside it.
    #[test]
    fn a_drawn_pointer_covers_the_paper_and_a_missing_one_is_an_empty_box() {
        let two = vec![
            (PointerShape::Default, Ok(drawn(16))),
            (PointerShape::Text, Err(Got::Missing)),
        ];
        let p = lay_out(&two, 16, (400, 100));
        let at = |x: u32, y: u32| {
            let i = usize::try_from((y * p.width + x) * 4).unwrap_or(0);
            p.rgba.get(i..i + 3).map(<[u8]>::to_vec).unwrap_or_default()
        };
        assert_eq!(at(12, 12), [0xff; 3], "the arrow's pixel");
        assert_eq!(at(1, 1), PAPER, "the margin");
        // the empty box starts 2 pixels in from the second square's
        // corner, with its edge a pixel inside that
        assert_eq!(at(24 + 4, 4), MARK, "the box's edge");
        assert_eq!(at(24 + 12, 12), PAPER, "inside the box");
    }
}
