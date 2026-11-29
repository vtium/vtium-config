//! A script card: one sentence drawn in a font, as the console draws text.
//!
//! The Fonts tab shows a card for each script a font covers beyond Latin,
//! Greek and Cyrillic, with a sentence in a language of that script. The
//! sentence is passed through vtium's own terminal, vtium-term, at as many
//! columns and rows as the card holds in the font's character cell, so
//! each letter takes the cells, the order and the joined form that the
//! console gives it: a grapheme cluster with a spacing mark takes two
//! cells, a right-to-left line reads from the right, and an Arabic letter
//! is keyed with the joins its neighbours give it. The text of each cell is
//! then the key the console asks the font helper for, which the helper
//! shapes once and draws across the cell's columns. The sentence wraps
//! between words, and a word wider than the card is cut between its
//! clusters.
//!
//! A syllable that the grapheme rules cut into several clusters, as a
//! Kannada or Sinhala conjunct is cut, draws here as its clusters, each
//! from the helper: the card does not run the console's syllable finder.
//!
//! References:
//! - ADR-1201 D4, its note of 2026-11-29: the script cards.
//! - ADR-1004 D6, D7: the joined forms and mirrored characters of right-to-left text, and the keys the console asks for them.
//! - ADR-1006 D1: the cells a cluster with a spacing mark takes.

use vtium_font::set::SetFace;
use vtium_font::{CLUSTER_SCALARS_MAX, Cell, Face, Style};
use vtium_render::joined::{self, Span};
use vtium_term::{Age, ClusterWidth, Glyph, Palette, Terminal, Width};

use super::draw::{INK, MARK, PAPER, origin, outline, over};
use super::{Origin, PICTURE_MAX, Picture};

/// What a card asks for: its sentence, and the most pixels its picture
/// takes, across and down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardAsk {
    pub text: &'static str,
    pub max: (u32, u32),
}

/// A sentence laid out in a font's cell: the columns and rows it takes,
/// and each cell that draws.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Laid {
    pub cols: u32,
    pub rows: u32,
    pub cells: Vec<LaidCell>,
}

/// One cell of a laid out sentence that draws: its column and row, the
/// columns it draws across, and the text the console asks the font helper
/// for there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaidCell {
    pub col: u32,
    pub row: u32,
    pub span: u32,
    pub key: Vec<char>,
}

/// `text`'s lines of at most `cols` columns, broken between words, a word
/// wider than `cols` cut between its clusters; as many lines as `rows`
/// holds.
fn wrap(text: &str, cols: usize, rows: usize) -> Vec<String> {
    let width = |s: &str| -> usize {
        vtium_term::clusters(s, ClusterWidth::Double)
            .map(|(_, w)| usize::from(w))
            .sum()
    };
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    let mut used = 0usize;
    for word in text.split(' ').filter(|w| !w.is_empty()) {
        let w = width(word);
        let gap = usize::from(used > 0);
        if used.saturating_add(gap).saturating_add(w) <= cols {
            if gap > 0 {
                line.push(' ');
            }
            line.push_str(word);
            used = used.saturating_add(gap).saturating_add(w);
            continue;
        }
        if used > 0 {
            lines.push(std::mem::take(&mut line));
            used = 0;
        }
        for (cluster, cw) in vtium_term::clusters(word, ClusterWidth::Double) {
            let cw = usize::from(cw);
            if used.saturating_add(cw) > cols && used > 0 {
                lines.push(std::mem::take(&mut line));
                used = 0;
            }
            line.push_str(cluster);
            used = used.saturating_add(cw);
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines.truncate(rows);
    lines
}

/// `text` laid out in `cell`, in as many whole columns and rows as `max`
/// pixels hold, and at most [`PICTURE_MAX`], through vtium's terminal; an
/// empty layout where not one cell fits.
pub fn lay_out_text(text: &str, cell: Cell, max: (u32, u32)) -> Laid {
    let room = |side: u32, most: u32, of: u32| side.min(most).checked_div(of).unwrap_or(0);
    let cols = room(max.0, PICTURE_MAX.0, cell.width);
    let rows = room(max.1, PICTURE_MAX.1, cell.height);
    let (Ok(cols), Ok(rows)) = (usize::try_from(cols), usize::try_from(rows)) else {
        return Laid::default();
    };
    if cols == 0 || rows == 0 {
        return Laid::default();
    }
    let lines = wrap(text, cols, rows);
    let mut terminal = Terminal::new(cols, lines.len().max(1), 0);
    // mode 2501 gives each line the direction of its first strong letter,
    // so a right-to-left sentence stands at the card's right edge
    let mut bytes = String::from("\x1b[?2501h");
    for (i, line) in lines.iter().enumerate() {
        bytes.push_str(&format!("\x1b[{};1H{line}", i.saturating_add(1)));
    }
    terminal.input(bytes.as_bytes());
    let palette = Palette::default();
    let frame = terminal.screen().frame(&palette, Age::NEVER);
    let mut laid = Laid::default();
    for row in 0..lines.len() {
        for col in 0..cols {
            let Some(fc) = frame.cell(row, col) else {
                continue;
            };
            if matches!(fc.width, Width::WideTail | Width::Pad) || matches!(fc.glyph, Glyph::Empty)
            {
                continue;
            }
            let mut key = Vec::new();
            let span = match joined::drawn(&frame, (col, row), &fc, None, &mut key) {
                Span::Tail => continue,
                Span::Pair => 2,
                Span::One if fc.width == Width::Wide => 2,
                Span::One => 1,
            };
            if key.is_empty() || key == [' '] {
                continue;
            }
            let (Ok(col), Ok(row)) = (u32::try_from(col), u32::try_from(row)) else {
                continue;
            };
            laid.cols = laid.cols.max(col.saturating_add(span));
            laid.rows = laid.rows.max(row.saturating_add(1));
            laid.cells.push(LaidCell {
                col,
                row,
                span,
                key,
            });
        }
    }
    laid
}

/// What to ask the font helper for to draw `laid`: the codepoints of its
/// cells of one character, and the clusters of its cells of several, each
/// once; a cluster longer than the helper takes is asked for as its
/// characters.
pub fn asks(laid: &[Laid]) -> (Vec<u32>, Vec<Vec<u32>>) {
    let max = usize::try_from(CLUSTER_SCALARS_MAX).unwrap_or(usize::MAX);
    let (mut codepoints, mut clusters): (Vec<u32>, Vec<Vec<u32>>) = (Vec::new(), Vec::new());
    for cell in laid.iter().flat_map(|l| &l.cells) {
        let key: Vec<u32> = cell.key.iter().map(|&c| u32::from(c)).collect();
        if key.len() > 1 && key.len() <= max && !clusters.contains(&key) {
            clusters.push(key.clone());
        }
        for c in key {
            if c != u32::from(joined::ZWJ) && !codepoints.contains(&c) {
                codepoints.push(c);
            }
        }
    }
    (codepoints, clusters)
}

/// `laid` drawn with `faces`, of which the first `own` are the font's, in
/// the first face's cell, one pixel of the console to one pixel of the
/// picture. A cell draws the glyph its key names: a character's, or a
/// cluster's that the helper shaped. Where no face holds the cluster, its
/// characters are drawn one over another, as the console lays a mark over
/// its letter. A character the built-in font draws is grey, and one no
/// face holds is an empty grey box, as on the sample characters card.
pub fn draw_laid(faces: &[SetFace], own: usize, laid: &Laid) -> Result<Picture, String> {
    let cell = faces
        .first()
        .map(Face::cell)
        .ok_or(crate::words::HELPER_DREW_NOTHING)?;
    if laid.cols == 0 || laid.rows == 0 {
        return Err(crate::words::NO_LINE_FITS.to_owned());
    }
    let width = laid.cols.saturating_mul(cell.width);
    let height = laid.rows.saturating_mul(cell.height);
    let mut picture = Picture {
        width,
        height,
        rgba: std::iter::repeat_n([PAPER[0], PAPER[1], PAPER[2], 255], {
            usize::try_from(u64::from(width).saturating_mul(u64::from(height))).unwrap_or(0)
        })
        .flatten()
        .collect(),
    };
    let stride = usize::try_from(width).unwrap_or(0).saturating_mul(4);
    for c in &laid.cells {
        let left = c.col.saturating_mul(cell.width);
        let top = c.row.saturating_mul(cell.height);
        let span = (c.span.saturating_mul(cell.width), cell.height);
        let letters: Vec<char> = c
            .key
            .iter()
            .copied()
            .filter(|&k| k != joined::ZWJ)
            .collect();
        let Some(&first) = letters.first() else {
            continue;
        };
        let ink = match origin(faces, own, first) {
            Origin::Font => INK,
            Origin::BuiltIn => MARK,
            Origin::Missing => {
                outline(&mut picture.rgba, stride, MARK, (left, top), span);
                continue;
            }
        };
        let whole = (c.key.len() > 1)
            .then(|| {
                faces
                    .iter()
                    .find_map(|f| f.cluster(&c.key, Style::default()))
            })
            .flatten();
        let glyphs: Vec<vtium_font::Glyph> = match whole {
            Some(g) => vec![g],
            None => letters
                .iter()
                .filter_map(|&l| {
                    faces
                        .iter()
                        .find(|f| f.has_glyph(l))
                        .and_then(|f| f.draw(&[l], Style::default()))
                })
                .collect(),
        };
        for glyph in &glyphs {
            for y in 0..span.1.min(glyph.height()) {
                for x in 0..span.0.min(glyph.width()) {
                    let (px, py) = (left.saturating_add(x), top.saturating_add(y));
                    let back = picture.at(px, py).unwrap_or(PAPER);
                    picture.put(px, py, over(glyph, x, y, ink, back));
                }
            }
        }
    }
    Ok(picture)
}

#[cfg(test)]
#[expect(clippy::indexing_slicing, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    const CELL: Cell = Cell {
        width: 8,
        height: 16,
    };

    #[test]
    fn a_sentence_wraps_between_words_in_the_card_s_columns() {
        assert_eq!(
            wrap("Be kind to old people.", 10, 5),
            ["Be kind to", "old", "people."]
        );
        // a word wider than the card is cut between its clusters
        assert_eq!(wrap("abcdefghij", 4, 5), ["abcd", "efgh", "ij"]);
        // and the lines stop at the card's rows
        assert_eq!(wrap("a b c d", 1, 2), ["a", "b"]);
    }

    #[test]
    fn a_line_takes_the_cells_the_console_gives_it() {
        let laid = lay_out_text("Hi 我", CELL, (80, 32));
        let keys: Vec<(u32, u32, String)> = laid
            .cells
            .iter()
            .map(|c| (c.col, c.span, c.key.iter().collect()))
            .collect();
        assert_eq!(
            keys,
            [
                (0, 1, "H".to_owned()),
                (1, 1, "i".to_owned()),
                (3, 2, "我".to_owned())
            ]
        );
        assert_eq!((laid.cols, laid.rows), (5, 1));
    }

    // a right-to-left sentence stands at the card's right edge, read from
    // the right, and its Arabic letters carry their joins
    #[test]
    fn an_arabic_word_reads_from_the_right_with_its_letters_joined() {
        // seen, lam, alef, meem: سلام
        let laid = lay_out_text("سلام", CELL, (80, 16));
        let keys: Vec<String> = laid.cells.iter().map(|c| c.key.iter().collect()).collect();
        assert_eq!(laid.cols, 10, "{keys:?}");
        // drawn left to right: meem on its own, since alef joins only the
        // letter before it, then the lam-alef ligature across two cells,
        // then seen, joined to lam, at the right edge
        assert_eq!(laid.cells.len(), 3, "{keys:?}");
        assert_eq!(laid.cells[0].key, ['م']);
        assert_eq!(laid.cells[1].span, 2);
        assert_eq!(laid.cells[2].key, ['س', '\u{200d}']);
        assert_eq!(laid.cells[2].col, 9);
    }

    #[test]
    fn a_mark_stays_in_its_letter_s_cluster() {
        // Devanagari ho: ha and the vowel sign o, one cluster of two cells
        let laid = lay_out_text("हो", CELL, (80, 16));
        assert_eq!(laid.cells.len(), 1);
        assert_eq!(laid.cells[0].key, ['ह', 'ो']);
        assert_eq!(laid.cells[0].span, 2);
        let (codepoints, clusters) = asks(&[laid]);
        assert_eq!(codepoints, [0x939, 0x94b]);
        assert_eq!(clusters, [vec![0x939, 0x94b]]);
    }

    #[test]
    fn no_cell_fits_no_layout() {
        assert_eq!(lay_out_text("abc", CELL, (7, 16)), Laid::default());
    }
}
