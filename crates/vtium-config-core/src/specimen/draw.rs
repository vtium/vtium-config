//! The drawing of a specimen: each character's glyph from the first face
//! that holds it, laid out in whole character cells, painted in its ink
//! over the paper, and a missing character marked with an empty box.
//!
//! References:
//! - ADR-1201 D4: the specimen shows which characters the font has.
//! - ADR-1202 D14, D15: the superscript and subscript glyphs of the frit and of the built-in font.

use vtium_font::set::SetFace;
use vtium_font::{Cell, Face, Format, Script, Style, Variant, Width};

use super::{Origin, PICTURE_MAX, Picture};

/// The specimen's ink and paper.
pub(super) const INK: [u8; 3] = [0xe8, 0xe8, 0xe8];
/// The ink of a character the built-in font draws in the detailed
/// specimen, and of the box that marks a missing one.
pub(super) const MARK: [u8; 3] = [0x70, 0x70, 0x70];
pub(super) const PAPER: [u8; 3] = [0x10, 0x10, 0x10];

/// The size of a picture of `content` columns and rows of `cell`, the
/// detailed specimen's and the picture of the console's alike: as many
/// whole columns and rows of it as `max` holds, and at most
/// [`PICTURE_MAX`], one pixel of the console to one pixel of the picture.
/// There is no picture where not one character cell fits.
pub(super) fn whole_cells(
    cell: Cell,
    content: (u32, u32),
    max: (u32, u32),
) -> Result<(u32, u32), String> {
    let room = |side: u32, most: u32, of: u32| side.min(most).checked_div(of).unwrap_or(0);
    let cols = content.0.min(room(max.0, PICTURE_MAX.0, cell.width));
    let rows = content.1.min(room(max.1, PICTURE_MAX.1, cell.height));
    if cols == 0 || rows == 0 {
        return Err(crate::words::NO_LINE_FITS.to_owned());
    }
    Ok((
        cols.saturating_mul(cell.width),
        rows.saturating_mul(cell.height),
    ))
}

/// The color of pixel (`x`, `y`) of a cell that draws `glyph` in `ink` on
/// `back`: the glyph's coverage of `ink` over `back`, or its own color.
pub(super) fn over(
    glyph: &vtium_font::Glyph,
    x: u32,
    y: u32,
    ink: [u8; 3],
    back: [u8; 3],
) -> [u8; 3] {
    let Some(px) = glyph.pixel(x, y) else {
        return back;
    };
    let (alpha, color, premultiplied) = match glyph.format() {
        Format::Mask => (px.first().copied().unwrap_or(0), ink, false),
        Format::Rgba => (
            px.get(3).copied().unwrap_or(0),
            [
                px.first().copied().unwrap_or(0),
                px.get(1).copied().unwrap_or(0),
                px.get(2).copied().unwrap_or(0),
            ],
            true,
        ),
    };
    let a = u32::from(alpha);
    let mut out = [0u8; 3];
    for (i, slot) in out.iter_mut().enumerate() {
        let c = u32::from(color.get(i).copied().unwrap_or(0));
        let b = u32::from(back.get(i).copied().unwrap_or(0));
        let ink = if premultiplied {
            c
        } else {
            c.saturating_mul(a) / 255
        };
        let value = ink.saturating_add(b.saturating_mul(255u32.saturating_sub(a)) / 255);
        *slot = u8::try_from(value.min(255)).unwrap_or(255);
    }
    out
}

/// Where `c` is drawn from among `faces`, of which the first `own` are
/// the frit's.
pub(super) fn origin(faces: &[SetFace], own: usize, c: char) -> Origin {
    match faces.iter().position(|f| f.has_glyph(c)) {
        Some(i) if i < own => Origin::Font,
        Some(_) => Origin::BuiltIn,
        None => Origin::Missing,
    }
}

/// `c`'s glyph in `script`, drawn by the first of `faces` that holds it, of
/// which the first `own` are the frit's. A normal glyph is that face's. A
/// superscript or subscript glyph of the frit's is the one the helper made
/// for it, from `scripts` (ADR-1202 D14), and one of the built-in font's,
/// which draws what the frit lacks, is the one the console makes for it
/// (ADR-1202 D15).
fn glyph_in(
    faces: &[SetFace],
    own: usize,
    scripts: &[(Script, SetFace)],
    (c, script): (char, Script),
) -> Option<vtium_font::Glyph> {
    let i = faces.iter().position(|f| f.has_glyph(c))?;
    let face = faces.get(i)?;
    if script == Script::Baseline {
        return face.draw(&[c], Style::default());
    }
    let variant = Variant {
        style: Style::default(),
        script,
    };
    if i < own {
        return scripts
            .iter()
            .filter(|(s, _)| *s == script)
            .find_map(|(_, f)| f.draw_variant(&[c], variant));
    }
    vtium_font::Font::new(face.clone())
        .drawn_variant(&[c], Width::Narrow, variant)
        .map(|d| d.glyph)
}

/// `lines` drawn with `faces`, the first that holds a character drawing
/// it, in the first face's cell, as many whole lines and columns as fit in
/// `max` pixels; the first `own` of `faces` are the frit's, and its
/// superscripts and subscripts are drawn from `scripts` ([`glyph_in`]). A
/// glyph wider than the cell, as a CJK character, takes two cells, as the
/// console draws it. Where `marked`, each character shows where it comes
/// from: the built-in font's in grey, and a missing one as an empty grey
/// box as wide as the character.
pub(super) fn lay_out(
    faces: &[SetFace],
    (own, marked): (usize, bool),
    lines: &[Vec<(char, Script)>],
    scripts: &[(Script, SetFace)],
    max: (u32, u32),
) -> Result<Picture, String> {
    let cell = faces
        .first()
        .map(Face::cell)
        .ok_or(crate::words::HELPER_DREW_NOTHING)?;
    let room = max.0.checked_div(cell.width).unwrap_or(0);
    // each line's glyphs and the cells each takes, as many as fit the room
    let laid: Vec<Vec<Placed>> = lines
        .iter()
        .map(|line| {
            let mut used = 0u32;
            line.iter()
                .map(|&(c, script)| {
                    let glyph = glyph_in(faces, own, scripts, (c, script));
                    let wide = u32::try_from(vtium_config_widgets::canvas::width(&c.to_string()))
                        .unwrap_or(1)
                        .clamp(1, 2);
                    let cells = glyph
                        .as_ref()
                        .map_or(wide, |g| g.width().div_ceil(cell.width.max(1)).clamp(1, 2));
                    let (ink, boxed) = match marked.then(|| origin(faces, own, c)) {
                        Some(Origin::BuiltIn) => (MARK, false),
                        Some(Origin::Missing) => (MARK, c != ' '),
                        _ => (INK, false),
                    };
                    Placed {
                        glyph,
                        cells,
                        ink,
                        boxed,
                    }
                })
                .take_while(|p| {
                    used = used.saturating_add(p.cells);
                    used <= room
                })
                .collect()
        })
        .collect();
    let cols = laid
        .iter()
        .map(|l| l.iter().map(|p| p.cells).sum::<u32>())
        .max()
        .unwrap_or(0);
    let (width, height) = whole_cells(
        cell,
        (cols, u32::try_from(laid.len()).unwrap_or(u32::MAX)),
        max,
    )?;
    let shown = height.checked_div(cell.height).unwrap_or(0);
    let stride = usize::try_from(width).unwrap_or(0).saturating_mul(4);
    let mut rgba: Vec<u8> = std::iter::repeat_n([PAPER[0], PAPER[1], PAPER[2], 255], {
        usize::try_from(width.saturating_mul(height)).unwrap_or(0)
    })
    .flatten()
    .collect();
    for (row, line) in laid
        .iter()
        .take(usize::try_from(shown).unwrap_or(0))
        .enumerate()
    {
        let top = u32::try_from(row).unwrap_or(0).saturating_mul(cell.height);
        let mut left = 0u32;
        for p in line {
            let span = cell.width.saturating_mul(p.cells);
            if let Some(glyph) = &p.glyph {
                paint(
                    &mut rgba,
                    stride,
                    glyph,
                    p.ink,
                    (left, top),
                    (span, cell.height),
                );
            } else if p.boxed {
                outline(&mut rgba, stride, p.ink, (left, top), (span, cell.height));
            }
            left = left.saturating_add(span);
        }
    }
    Ok(Picture {
        width,
        height,
        rgba,
    })
}

/// One character laid out: its glyph, the cells it takes, its ink, and
/// whether it is drawn as the empty box of a missing character.
struct Placed {
    glyph: Option<vtium_font::Glyph>,
    cells: u32,
    ink: [u8; 3],
    boxed: bool,
}

/// Draws an empty box of `ink` one pixel inside the cells at `at` of
/// `size` pixels: the mark of a missing character.
pub(super) fn outline(
    rgba: &mut [u8],
    stride: usize,
    ink: [u8; 3],
    at: (u32, u32),
    size: (u32, u32),
) {
    let (left, top) = at;
    let (w, h) = size;
    if w < 4 || h < 4 {
        return;
    }
    let (x0, y0, x1, y1) = (1, 1, w.saturating_sub(2), h.saturating_sub(2));
    let mut put = |x: u32, y: u32| {
        let at = usize::try_from(top.saturating_add(y))
            .unwrap_or(0)
            .saturating_mul(stride)
            .saturating_add(
                usize::try_from(left.saturating_add(x))
                    .unwrap_or(0)
                    .saturating_mul(4),
            );
        for (i, c) in ink.iter().enumerate() {
            if let Some(slot) = rgba.get_mut(at.saturating_add(i)) {
                *slot = *c;
            }
        }
    };
    for x in x0..=x1 {
        put(x, y0);
        put(x, y1);
    }
    for y in y0..=y1 {
        put(x0, y);
        put(x1, y);
    }
}

/// Draws `glyph` in `ink` over the paper in `rgba`, `stride` bytes a row,
/// with its top left at `at`, cut to `size` pixels.
fn paint(
    rgba: &mut [u8],
    stride: usize,
    glyph: &vtium_font::Glyph,
    ink: [u8; 3],
    at: (u32, u32),
    size: (u32, u32),
) {
    let (left, top) = at;
    for y in 0..glyph.height().min(size.1) {
        for x in 0..glyph.width().min(size.0) {
            let Some(px) = glyph.pixel(x, y) else {
                continue;
            };
            // coverage, or premultiplied color over the paper
            let (alpha, color) = match glyph.format() {
                Format::Mask => (px.first().copied().unwrap_or(0), ink),
                Format::Rgba => (
                    px.get(3).copied().unwrap_or(0),
                    [
                        px.first().copied().unwrap_or(0),
                        px.get(1).copied().unwrap_or(0),
                        px.get(2).copied().unwrap_or(0),
                    ],
                ),
            };
            let at = usize::try_from(top.saturating_add(y))
                .unwrap_or(0)
                .saturating_mul(stride)
                .saturating_add(
                    usize::try_from(left.saturating_add(x))
                        .unwrap_or(0)
                        .saturating_mul(4),
                );
            for (i, &c) in color.iter().enumerate() {
                let paper = u32::from(PAPER.get(i).copied().unwrap_or(0));
                let a = u32::from(alpha);
                let ink = match glyph.format() {
                    Format::Mask => u32::from(c).saturating_mul(a) / 255,
                    Format::Rgba => u32::from(c),
                };
                let value =
                    ink.saturating_add(paper.saturating_mul(255u32.saturating_sub(a)) / 255);
                if let Some(slot) = rgba.get_mut(at.saturating_add(i)) {
                    *slot = u8::try_from(value.min(255)).unwrap_or(255);
                }
            }
        }
    }
}
