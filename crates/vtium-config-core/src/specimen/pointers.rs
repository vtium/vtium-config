//! The picture of a pointer theme's pointers, which the Looks tab shows on
//! the card of the highlighted pointer theme as the Fonts tab shows a
//! font's sample: the arrow, the text cursor, the hand, the busy pointer
//! and the sideways resize pointer, side by side at the console's pointer
//! size.
//!
//! vtium-config reads the theme's files the way the console reads them,
//! and the font helper draws them in its sandbox, as it draws them for the
//! console. An SVG pointer file is read whole, and each shape's symbol is
//! drawn at the size. A cursor theme's folder serves each shape from the
//! first of the shape's file names in its `cursors` folder that the font
//! helper draws, at the theme's size nearest the size. So the TUI's
//! process parses no pointer file. A shape the theme has no picture of
//! shows an empty box, where the console draws its own picture instead.
//!
//! References:
//! - ADR-1309 D3: which file of a cursor theme serves each shape.
//! - ADR-1309 D5: the console reads the pointer file, and the font helper draws it in its sandbox.
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet: the highlighted pointer theme's preview card.

use std::io::{Read, Write};
use std::path::Path;

use vtium_render::{POINTER_SIDE_MAX, POINTER_SVG_BYTES_MAX, XCURSOR_FILE_MAX};
use vtium_term::PointerShape;

use super::{Helper, MARK, PAPER, Picture, frame, outline, text, with_helper};
use crate::serve::{
    FRAME_DONE, FRAME_FAILED, FRAME_NO_POINTER, FRAME_POINTER, FRAME_SANDBOX, NO_POINTER_MISSING,
    PointerAsk, PointerFile, shape_code,
};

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

/// The files one shape may come from, in the order they are tried: for an
/// SVG file, the file once; for a cursor theme, each of the shape's files
/// the folder holds. `Err` holds why a file could not be read.
type Tries = Vec<(PointerAsk, Result<(), String>)>;

/// Whether the theme at `path` is a cursor theme's folder rather than an
/// SVG pointer file, as the Looks tab lists it.
fn is_folder(path: &Path) -> bool {
    crate::found::pointers::is_folder(path)
}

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
        return Err(format!(
            "{} is larger than the {limit} bytes a pointer file may hold",
            path.display()
        ));
    }
    Ok(Some(bytes))
}

/// The asks for each shape of the theme at `theme`, drawn at `size`
/// pixels. An SVG file that cannot be read is the card's error.
fn asks(theme: &Path, size: u32) -> Result<Vec<(PointerShape, Tries)>, String> {
    if !is_folder(theme) {
        let bytes = read(theme, POINTER_SVG_BYTES_MAX)?
            .ok_or_else(|| format!("there is no pointer file {}", theme.display()))?;
        return Ok(SHAPES
            .iter()
            .map(|&(shape, _)| {
                let ask = PointerAsk {
                    file: PointerFile::Svg,
                    shape,
                    size: None,
                    heights: vec![size],
                    bytes: bytes.clone(),
                };
                (shape, vec![(ask, Ok(()))])
            })
            .collect());
    }
    let cursors = theme.join("cursors");
    let size = size.clamp(*SIZES.start(), *SIZES.end());
    Ok(SHAPES
        .iter()
        .map(|&(shape, _)| {
            let tries = shape
                .theme_names()
                .iter()
                .filter_map(|name| {
                    let ask = |bytes| PointerAsk {
                        file: PointerFile::Xcursor,
                        shape,
                        size: Some(size),
                        heights: Vec::new(),
                        bytes,
                    };
                    match read(&cursors.join(name), XCURSOR_FILE_MAX) {
                        Ok(None) => None,
                        Ok(Some(bytes)) => Some((ask(bytes), Ok(()))),
                        Err(why) => Some((ask(Vec::new()), Err(why))),
                    }
                })
                .collect();
            (shape, tries)
        })
        .collect())
}

/// The 32-bit number at word `i` of `b`.
fn word(b: &[u8], i: usize) -> Option<u32> {
    let at = i.checked_mul(4)?;
    Some(u32::from_le_bytes(
        b.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}

/// A picture frame of the font helper, checked as the console checks it:
/// the shape asked for, sides from 1 to [`POINTER_SIDE_MAX`], and exactly
/// that many pixels.
fn picture_of(payload: &[u8], shape: PointerShape) -> Result<Drawn, String> {
    let bad = || "the font helper sent a pointer picture that does not read".to_owned();
    let numbers: Option<Vec<u32>> = (0..6).map(|i| word(payload, i)).collect();
    let Some([code, _size, width, height, _hx, _hy]) = numbers.as_deref() else {
        return Err(bad());
    };
    let side = 1..=POINTER_SIDE_MAX;
    if *code != shape_code(shape) || !side.contains(width) || !side.contains(height) {
        return Err(bad());
    }
    let rgba = payload.get(24..).unwrap_or_default();
    let want = u64::from(*width)
        .saturating_mul(u64::from(*height))
        .saturating_mul(4);
    if u64::try_from(rgba.len()).ok() != Some(want) {
        return Err(bad());
    }
    Ok(Drawn {
        width: *width,
        height: *height,
        rgba: rgba.to_vec(),
    })
}

/// Sends `ask` on `stdin` and reads its answer from `stdout` to its done
/// frame: the picture, or what the font helper said of the shape.
fn ask_pointer(
    stdin: &mut dyn Write,
    stdout: &mut dyn Read,
    ask: &PointerAsk,
) -> Result<Result<Drawn, Got>, String> {
    let sent = stdin
        .write_all(&ask.encode())
        .and_then(|()| stdin.flush())
        .map_err(|e| format!("the font helper: {e}"));
    if let Err(why) = sent {
        return Err(super::failure_sent(stdout).unwrap_or(why));
    }
    let mut got = Err(Got::Missing);
    loop {
        let (kind, payload) = frame(stdout)?;
        match kind {
            FRAME_POINTER if got.is_err() => got = Ok(picture_of(&payload, ask.shape)?),
            FRAME_NO_POINTER => {
                got = Err(if word(&payload, 1) == Some(NO_POINTER_MISSING) {
                    Got::Missing
                } else {
                    Got::Refused(text(payload.get(8..).unwrap_or_default()))
                });
            }
            FRAME_DONE => return Ok(got),
            FRAME_FAILED => return Err(text(&payload)),
            FRAME_POINTER | FRAME_SANDBOX => {}
            _ => return Err("the font helper sent an unexpected answer".to_owned()),
        }
    }
}

/// Each shape and its picture, or what came of it.
type Answered = Vec<(PointerShape, Result<Drawn, Got>)>;

/// Each shape's picture, tried file by file in the order of its tries
/// until one draws, or what came of the last file tried.
fn draw_all(
    stdin: &mut dyn Write,
    stdout: &mut dyn Read,
    shapes: Vec<(PointerShape, Tries)>,
) -> Result<Answered, String> {
    let mut out = Vec::new();
    for (shape, tries) in shapes {
        let mut got = Err(Got::Missing);
        for (ask, readable) in tries {
            got = match readable {
                Err(why) => Err(Got::Refused(why)),
                Ok(()) => ask_pointer(stdin, stdout, &ask)?,
            };
            if got.is_ok() {
                break;
            }
        }
        out.push((shape, got));
    }
    Ok(out)
}

/// The empty space around each pointer in its square, in pixels.
fn margin(size: u32) -> u32 {
    (size / 4).max(4)
}

/// Lays the pointers out side by side, each centered in a square of its
/// own on the preview's paper, in as many rows as `max` pixels need, and
/// marks a shape with no picture with an empty box of `size` pixels.
fn lay_out(
    drawn: &[(PointerShape, Result<Drawn, Got>)],
    size: u32,
    max: (u32, u32),
) -> Result<Picture, String> {
    let widest = drawn
        .iter()
        .filter_map(|(_, d)| d.as_ref().ok())
        .map(|d| d.width.max(d.height))
        .fold(size, u32::max);
    let square = widest.saturating_add(margin(size).saturating_mul(2));
    let count = u32::try_from(drawn.len()).unwrap_or(u32::MAX).max(1);
    let across = (max.0 / square.max(1)).min(count);
    if across == 0 {
        return Err(words::NO_ROOM.to_owned());
    }
    let rows = count.div_ceil(across);
    let (width, height) = (across.saturating_mul(square), rows.saturating_mul(square));
    if height > max.1 {
        return Err(words::NO_ROOM.to_owned());
    }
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
                let side = size.saturating_add(2);
                let corner = square.saturating_sub(side) / 2;
                let at = (left.saturating_add(corner), top.saturating_add(corner));
                outline(&mut picture.rgba, stride, MARK, at, (side, side));
            }
        }
    }
    Ok(picture)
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

/// The card of the pointer theme at `theme`: its five shapes drawn by the
/// font helper at `helper` at `size` pixels, laid out in at most `max`
/// pixels, and what came of each shape; or why there is no card.
pub fn card(helper: &Helper, theme: &Path, size: u32, max: (u32, u32)) -> Result<Card, String> {
    let shapes = asks(theme, size)?;
    let drawn = with_helper(helper, move |stdin, stdout| draw_all(stdin, stdout, shapes))?;
    let picture = lay_out(&drawn, size, max)?;
    Ok(Card {
        picture,
        shapes: drawn
            .into_iter()
            .map(|(shape, d)| (shape, d.map_or_else(|got| got, |_| Got::Drawn)))
            .collect(),
    })
}

/// The words of the card's refusals.
pub mod words {
    /// Why the card has no picture where the preview area is too small.
    pub const NO_ROOM: &str = "the preview area is too small to show the pointers at this size";
}

#[cfg(test)]
#[expect(clippy::expect_used, reason = "a test fails by panicking")]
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
    /// wrap into a second row where it is not; a place too narrow for one
    /// square has no picture.
    #[test]
    fn the_pointers_lie_side_by_side_and_wrap_where_the_place_is_narrow() {
        let five: Vec<_> = SHAPES.iter().map(|&(s, _)| (s, Ok(drawn(16)))).collect();
        // a square of 16 pixels and a margin of 4 on each side
        let wide = lay_out(&five, 16, (400, 100)).expect("a picture");
        assert_eq!((wide.width, wide.height), (120, 24));
        let narrow = lay_out(&five, 16, (72, 100)).expect("a picture");
        assert_eq!((narrow.width, narrow.height), (72, 48));
        assert_eq!(
            lay_out(&five, 16, (20, 100)),
            Err(words::NO_ROOM.to_owned())
        );
    }

    /// A pointer's white pixels land on the paper inside its square, and
    /// a missing shape leaves an empty box with paper inside it.
    #[test]
    fn a_drawn_pointer_covers_the_paper_and_a_missing_one_is_an_empty_box() {
        let two = vec![
            (PointerShape::Default, Ok(drawn(16))),
            (PointerShape::Text, Err(Got::Missing)),
        ];
        let p = lay_out(&two, 16, (400, 100)).expect("a picture");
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

    /// A picture frame for another shape, or one whose pixels are not
    /// its sides' count, is refused.
    #[test]
    fn a_picture_frame_that_does_not_match_its_ask_is_refused() {
        let frame = |code: u32, w: u32, h: u32, pixels: usize| {
            let mut out = Vec::new();
            for v in [code, 16, w, h, 0, 0] {
                out.extend_from_slice(&v.to_le_bytes());
            }
            out.extend(std::iter::repeat_n(0u8, pixels * 4));
            out
        };
        let arrow = shape_code(PointerShape::Default);
        assert!(picture_of(&frame(arrow, 2, 2, 4), PointerShape::Default).is_ok());
        assert!(picture_of(&frame(arrow, 2, 2, 3), PointerShape::Default).is_err());
        assert!(picture_of(&frame(arrow, 2, 2, 4), PointerShape::Text).is_err());
        assert!(picture_of(&frame(arrow, 0, 2, 0), PointerShape::Default).is_err());
    }
}
