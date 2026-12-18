//! A script card: sentences drawn in a font, as the console draws text.
//!
//! The Fonts tab shows a card for each script a font covers beyond Latin,
//! Greek and Cyrillic, with sentences in a language of that script, one
//! after another as running text, as many whole sentences as the card's
//! rows hold. The text is passed through vtium's own terminal, vtium-term,
//! at as many columns and rows as the card holds in the font's character
//! cell, so
//! each letter takes the cells, the order and the joined form that the
//! console gives it: a grapheme cluster with a spacing mark takes the one
//! or two cells that the console's `cluster-width` rule gives it, a
//! right-to-left line reads from the right, and an Arabic letter
//! is keyed with the joins its neighbours give it. The text of each cell is
//! then the key the console asks the font helper for, which the helper
//! shapes once and draws across the cell's columns. The text wraps between
//! words. A word of wide characters, as Chinese and Japanese write without
//! spaces, breaks between any two of its characters, as those languages
//! break a line, and a word wider than the card is cut between its
//! clusters. Any other word that does not fit the rest of a line starts
//! the next one.
//!
//! The Braille card shows its sentence, then fills the rows left with
//! patterns drawn in braille cells, a curve, bars and a gradient, which
//! the card draws as it draws the sentence. Each braille cell comes from
//! where the console takes Braille from ([`braille_source`]): the font's
//! own glyph with `font`, vtium's own drawn dots with `sprites`, and with
//! `auto` the font's glyph where a face holds one and vtium's dots where
//! none does.
//!
//! A syllable that the grapheme rules cut into several clusters, as a
//! Kannada or Sinhala conjunct is cut, draws here as its clusters, each
//! from the helper: the card does not run the console's syllable finder.
//!
//! References:
//! - ADR-1201 D4, its note of 2026-11-29: the script cards.
//! - ADR-1004 D6, D7: the joined forms and mirrored characters of right-to-left text, and the keys the console asks for them.
//! - ADR-1006 D1: the cells a cluster with a spacing mark takes.
//! - ADR-1006 D8: the `cluster-width` rule, which the card follows as the console does.
//! - vtium-settings' key table, `glyph-source` and `glyph-source-braille`: where the console takes Braille from.
//! - crates/vtium/src/font.rs, `policy` and `frit_policy`: the configuration's keys over the font set's lines, over the built-in font's own policy.

use vtium_font::set::SetFace;
use vtium_font::sprite::{self, Range};
use vtium_font::{CLUSTER_SCALARS_MAX, Cell, Face, Source, Style};
use vtium_render::joined::{self, Span};
use vtium_script_samples::{After, Sentence};
use vtium_settings::keys::{GLYPH_SOURCE, GLYPH_SOURCE_BRAILLE};
use vtium_term::{Age, ClusterWidth, Glyph, Palette, Terminal, Width};

use super::draw::{INK, MARK, PAPER, origin, outline, over};
use super::{Origin, PICTURE_MAX, Picture};

/// What a card asks for: its sentences, what fills its rows after them,
/// the most pixels its picture takes, across and down, the console's
/// `cluster-width` rule, which sets the cells a cluster with a spacing
/// mark takes, and where the configuration has the console take Braille
/// from ([`braille_source`]), `None` where it leaves that to the font.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardAsk {
    pub sentences: &'static [Sentence],
    pub after: After,
    pub max: (u32, u32),
    pub cluster_width: ClusterWidth,
    pub braille: Option<Source>,
}

/// A source's name as the configuration and a font set write it.
fn source(text: &str) -> Option<Source> {
    match text.trim() {
        "font" => Some(Source::Font),
        "sprites" => Some(Source::Sprites),
        "auto" => Some(Source::Auto),
        _ => None,
    }
}

/// Where the vtium.conf `conf` has the console take Braille from, by its
/// top level: `glyph-source-braille`, else `glyph-source`; `None` where
/// neither names a source, which leaves it to the font set.
pub fn braille_source(conf: &str) -> Option<Source> {
    let named = |key: &str| {
        vtium_settings::setting(conf, key)
            .as_deref()
            .and_then(source)
    };
    named(GLYPH_SOURCE_BRAILLE.name).or_else(|| named(GLYPH_SOURCE.name))
}

/// Where the font set of `text` has the console take Braille from: its
/// last `glyph-source-braille=` line, else its last `glyph-source=` line;
/// `None` where neither names a source, which leaves it to the built-in
/// font's own policy.
pub fn frit_braille_source(text: &str) -> Option<Source> {
    let last = |key: &str| {
        text.split('\n').rev().find_map(|line| {
            let (k, v) = line.split('#').next()?.split_once('=')?;
            (k.trim() == key).then(|| source(v)).flatten()
        })
    };
    last(GLYPH_SOURCE_BRAILLE.name).or_else(|| last(GLYPH_SOURCE.name))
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

/// `text`'s lines of at most `cols` columns, each cluster measured by the
/// console's rule `rule`, broken between words; a word of wide characters
/// broken between any two of them, and a word wider than `cols` cut
/// between its clusters; as many lines as `rows` holds.
pub(super) fn wrap(text: &str, cols: usize, rows: usize, rule: ClusterWidth) -> Vec<String> {
    let width = |s: &str| -> usize {
        vtium_term::clusters(s, rule)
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
        let mut clusters = vtium_term::clusters(word, rule).peekable();
        let wide = vtium_term::clusters(word, rule).all(|(_, w)| w == 2);
        if used > 0 {
            // a word that breaks goes on after a space where its first
            // cluster still fits the line; any other starts the next line
            let first = clusters.peek().map_or(0, |&(_, w)| usize::from(w));
            if (wide || w > cols) && used.saturating_add(1).saturating_add(first) <= cols {
                line.push(' ');
                used = used.saturating_add(1);
            } else {
                lines.push(std::mem::take(&mut line));
                used = 0;
            }
        }
        for (cluster, cw) in clusters {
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

/// The whole columns and rows of `cell` that `max` pixels hold, and at
/// most [`PICTURE_MAX`]; none where not one cell fits.
fn grid(cell: Cell, max: (u32, u32)) -> Option<(usize, usize)> {
    let room = |side: u32, most: u32, of: u32| side.min(most).checked_div(of).unwrap_or(0);
    let cols = usize::try_from(room(max.0, PICTURE_MAX.0, cell.width)).ok()?;
    let rows = usize::try_from(room(max.1, PICTURE_MAX.1, cell.height)).ok()?;
    (cols > 0 && rows > 0).then_some((cols, rows))
}

/// `sentences` laid out in `cell` as a card shows them: as many whole
/// sentences, one after another, as the columns and rows that `max` pixels
/// hold take ([`crate::preview::cards::running`]), then `after`'s lines in
/// the rows the sentences leave, through vtium's terminal under the
/// console's `cluster-width` rule `rule`; an empty layout where not one
/// cell fits.
pub fn lay_out_card(
    sentences: &[Sentence],
    after: After,
    cell: Cell,
    max: (u32, u32),
    rule: ClusterWidth,
) -> Laid {
    let Some((cols, rows)) = grid(cell, max) else {
        return Laid::default();
    };
    let lines = crate::preview::cards::card_lines(sentences, after, (cols, rows), |t| {
        wrap(t, cols, usize::MAX, rule)
    });
    lay_out_lines(&lines, cols, rule)
}

/// `lines`, each at most `cols` columns, laid out through vtium's
/// terminal under the `cluster-width` rule `rule`, one line to a row; an
/// empty layout where there is no line.
fn lay_out_lines(lines: &[String], cols: usize, rule: ClusterWidth) -> Laid {
    if lines.is_empty() {
        return Laid::default();
    }
    let mut terminal = Terminal::new(cols, lines.len().max(1), 0);
    terminal.set_cluster_width(rule);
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
/// face holds is an empty grey box, as on the sample characters card. A
/// braille cell comes from `braille`: vtium's own dots with `sprites`,
/// and with `auto` where no face holds the character, drawn in the ink as
/// the console draws them; the faces' glyph otherwise.
pub fn draw_laid(
    faces: &[SetFace],
    own: usize,
    laid: &Laid,
    braille: Source,
) -> Result<Picture, String> {
    draw_card(faces, own, laid, braille, false)
}

/// The fitted sample uses only the font's own glyphs. Keep the original
/// cell positions so a missing letter never changes a cluster's placement.
pub(super) fn draw_card(
    faces: &[SetFace],
    own: usize,
    laid: &Laid,
    braille: Source,
    fitted: bool,
) -> Result<Picture, String> {
    let faces = if fitted {
        faces.get(..own).unwrap_or_default()
    } else {
        faces
    };
    let (foreground, paper) = if fitted {
        ([255; 3], [0; 3])
    } else {
        (INK, PAPER)
    };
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
        rgba: std::iter::repeat_n([paper[0], paper[1], paper[2], 255], {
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
        let from = origin(faces, own, first);
        let dots = Range::of(first) == Some(Range::Braille)
            && match braille {
                Source::Sprites => true,
                Source::Font => false,
                Source::Auto => from == Origin::Missing,
            };
        if dots {
            if let Some(glyph) =
                sprite::draw(first, span.0, span.1, sprite::light_line(cell.height))
            {
                paint(&mut picture, &glyph, (left, top), span, foreground);
            }
            continue;
        }
        let ink = match from {
            Origin::Font => foreground,
            _ if fitted => continue,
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
            paint(&mut picture, glyph, (left, top), span, ink);
        }
    }
    Ok(picture)
}

/// `glyph` laid over `picture` in `ink`, its top left at `(left, top)`,
/// as much of it as `span` pixels across and down hold.
fn paint(
    picture: &mut Picture,
    glyph: &vtium_font::Glyph,
    (left, top): (u32, u32),
    span: (u32, u32),
    ink: [u8; 3],
) {
    for y in 0..span.1.min(glyph.height()) {
        for x in 0..span.0.min(glyph.width()) {
            let (px, py) = (left.saturating_add(x), top.saturating_add(y));
            let back = picture.at(px, py).unwrap_or(PAPER);
            picture.put(px, py, over(glyph, x, y, ink, back));
        }
    }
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
            wrap("Be kind to old people.", 10, 5, ClusterWidth::Double),
            ["Be kind to", "old", "people."]
        );
        // a word wider than the card is cut between its clusters
        assert_eq!(
            wrap("abcdefghij", 4, 5, ClusterWidth::Double),
            ["abcd", "efgh", "ij"]
        );
        // and the lines stop at the card's rows
        assert_eq!(wrap("a b c d", 1, 2, ClusterWidth::Double), ["a", "b"]);
    }

    #[test]
    fn a_line_takes_the_cells_the_console_gives_it() {
        let laid = lay_out_card(
            &[sentence("Hi 我")],
            After::Nothing,
            CELL,
            (80, 32),
            ClusterWidth::Double,
        );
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
        let laid = lay_out_card(
            &[sentence("سلام")],
            After::Nothing,
            CELL,
            (80, 16),
            ClusterWidth::Double,
        );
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
        let laid = lay_out_card(
            &[sentence("हो")],
            After::Nothing,
            CELL,
            (80, 16),
            ClusterWidth::Double,
        );
        assert_eq!(laid.cells.len(), 1);
        assert_eq!(laid.cells[0].key, ['ह', 'ो']);
        assert_eq!(laid.cells[0].span, 2);
        let (codepoints, clusters) = asks(&[laid]);
        assert_eq!(codepoints, [0x939, 0x94b]);
        assert_eq!(clusters, [vec![0x939, 0x94b]]);
    }

    // under the console's rule `single`, a cluster with a spacing mark
    // takes the one cell of its first character, so the card wraps and
    // draws it there, as that console does
    #[test]
    fn a_mark_s_cluster_takes_one_cell_under_the_single_rule() {
        let single = ClusterWidth::Single;
        let laid = lay_out_card(&[sentence("हो")], After::Nothing, CELL, (80, 16), single);
        assert_eq!(laid.cells.len(), 1);
        assert_eq!(laid.cells[0].key, ['ह', 'ो']);
        assert_eq!(laid.cells[0].span, 1);
        assert_eq!((laid.cols, laid.rows), (1, 1));
        // three of them and two spaces fill five columns under single, and
        // take two lines under double
        assert_eq!(wrap("हो हो हो", 5, 5, single), ["हो हो हो"]);
        assert_eq!(
            wrap("हो हो हो", 5, 5, ClusterWidth::Double),
            ["हो हो", "हो"]
        );
    }

    #[test]
    fn no_cell_fits_no_layout() {
        assert_eq!(
            lay_out_card(
                &[sentence("abc")],
                After::Nothing,
                CELL,
                (7, 16),
                ClusterWidth::Double
            ),
            Laid::default()
        );
    }

    // a word of wide characters, which Chinese and Japanese write without
    // spaces, goes on after the words before it and breaks between any two
    // of its characters; a word of narrow ones that fits a line starts the
    // next line
    #[test]
    fn a_word_of_wide_characters_breaks_between_them() {
        assert_eq!(
            wrap("ab 我们应该", 7, 5, ClusterWidth::Double),
            ["ab 我们", "应该"]
        );
        assert_eq!(wrap("ab cdef", 5, 5, ClusterWidth::Double), ["ab", "cdef"]);
        // a narrow word wider than the card goes on after a space too
        assert_eq!(
            wrap("ab cdefgh", 5, 5, ClusterWidth::Double),
            ["ab cd", "efgh"]
        );
    }

    // the configuration's top level names where Braille comes from by
    // glyph-source-braille, else glyph-source; a look's section does not
    #[test]
    fn the_configuration_names_braille_s_source_at_its_top_level() {
        assert_eq!(braille_source(""), None);
        assert_eq!(braille_source("glyph-source = font\n"), Some(Source::Font));
        assert_eq!(
            braille_source("glyph-source = font\nglyph-source-braille = sprites\n"),
            Some(Source::Sprites)
        );
        assert_eq!(
            braille_source("glyph-source-braille = auto\nglyph-source = font\n"),
            Some(Source::Auto)
        );
        assert_eq!(braille_source("glyph-source-braille = dots\n"), None);
        assert_eq!(
            braille_source("[look a]\nglyph-source-braille = font\n"),
            None
        );
    }

    // a font set names it by its own lines, the last of each, the range's
    // own line over glyph-source=, as the console reads them
    #[test]
    fn a_font_set_names_braille_s_source_by_its_lines() {
        assert_eq!(frit_braille_source("source=builtin:unifont\n"), None);
        assert_eq!(
            frit_braille_source("glyph-source-braille=font\nglyph-source=sprites\n"),
            Some(Source::Font)
        );
        assert_eq!(
            frit_braille_source("glyph-source=auto # all six\nglyph-source=font\n"),
            Some(Source::Font)
        );
        assert_eq!(frit_braille_source("glyph-source-box=font\n"), None);
    }

    const fn sentence(text: &'static str) -> Sentence {
        Sentence {
            text,
            english: "",
            source: vtium_script_samples::Source::Vtium,
        }
    }

    /// The text of `laid`'s cells, row by row.
    fn rows(laid: &Laid) -> Vec<String> {
        let mut rows = vec![String::new(); usize::try_from(laid.rows).unwrap_or(0)];
        for c in &laid.cells {
            if let Some(row) = usize::try_from(c.row).ok().and_then(|r| rows.get_mut(r)) {
                row.extend(c.key.iter().filter(|&&k| k != joined::ZWJ));
            }
        }
        rows
    }

    // a card shows its sentences one after another while its rows hold
    // them, so a card with room shows more than one
    #[test]
    fn a_card_shows_its_sentences_one_after_another() {
        let sentences = [
            sentence("Be kind."),
            sentence("Hi there."),
            sentence("Yes."),
        ];
        // ten columns and three rows; a cell's text has no space, which
        // draws nothing
        let laid = lay_out_card(
            &sentences,
            After::Nothing,
            CELL,
            (80, 48),
            ClusterWidth::Double,
        );
        assert_eq!(rows(&laid), ["Bekind.", "Hithere.", "Yes."]);
        assert_eq!((laid.cols, laid.rows), (9, 3));
    }

    // a sentence that does not fit whole in the rows left is not drawn at
    // all, and the next one that fits still is
    #[test]
    fn a_sentence_that_does_not_fit_whole_is_not_drawn() {
        let sentences = [
            sentence("Be kind."),
            sentence("Be kind to old people."),
            sentence("Hi."),
        ];
        // ten columns and two rows: the second sentence would take three
        // more, so the third follows the first
        let laid = lay_out_card(
            &sentences,
            After::Nothing,
            CELL,
            (80, 32),
            ClusterWidth::Double,
        );
        assert_eq!(rows(&laid), ["Bekind.", "Hi."]);
        // where not one sentence fits whole, nothing is drawn
        let laid = lay_out_card(
            &sentences[1..2],
            After::Nothing,
            CELL,
            (80, 16),
            ClusterWidth::Double,
        );
        assert_eq!(laid, Laid::default());
    }

    // the Braille card's picture shows its sentence, then the patterns
    // drawn in braille cells, each cell asked of the font, in exactly the
    // rows the sentence leaves and across the card's whole width
    #[test]
    fn the_braille_card_shows_its_sentence_then_the_patterns() {
        let braille = vtium_script_samples::of("Braille");
        assert!(braille.is_some(), "no Braille sentence");
        let Some(braille) = braille else { return };
        // 22 columns and 8 rows, as at 100×30
        let laid = lay_out_card(
            braille.sentences,
            braille.after,
            CELL,
            (176, 128),
            ClusterWidth::Double,
        );
        let mut want = vec!["⠠⠃⠑⠅⠊⠝⠙⠞⠕⠕⠝⠑".to_owned(), "⠁⠝⠕⠞⠓⠑⠗⠲".to_owned()];
        want.extend(vtium_script_samples::patterns::patterns(22, 6));
        assert_eq!(rows(&laid), want);
        assert_eq!((laid.cols, laid.rows), (22, 8));
        // every pattern cell is a character of the Braille Patterns block
        // that the font helper is asked for
        let (codepoints, _) = asks(&[laid]);
        assert!(codepoints.contains(&0x2800));
        assert!(codepoints.contains(&0x28ff));
    }
}
