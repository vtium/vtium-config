//! A frit's specimen as the font helper draws it at one height: the
//! glyphs asked for, the faces they are drawn with, the specimen as a
//! picture, the picture of the console a shot asks for, and the summary
//! for a terminal that draws no pictures.
//!
//! References:
//! - ADR-1201 D4: the specimen and the picture of the console with a change applied.
//! - ADR-1200 D7: the built-in font draws every character the frit does not give.
//! - ADR-1202 D14: the superscripts and subscripts, and how the helper made each.

use std::sync::Arc;

use vtium_font::set::{Set, SetFace};
use vtium_font::sprite::Range;
use vtium_font::{Cell, Face, Script, Source, Style};

use crate::made::Made;
use crate::serve::FritText;

use super::card::{CardAsk, Laid, asks, draw_card, draw_laid, lay_out_card};
use super::draw::{View, lay_out, over};
use super::helper::{ask_card_glyphs, ask_cell, ask_glyphs, ask_made, with_helper};
use super::lines::{characters, detail_lines, lines, plain, script_characters, script_line};
use super::shot::{Shot, shown, shown_text};
#[cfg(doc)]
use super::{DETAIL, SCRIPT_LINE};
use super::{Helper, PICTURE_MAX, Picture};
// only the tests ask where each character of the specimen is drawn from
#[cfg(any(test, feature = "test-hooks"))]
use super::{Origin, draw::origin};

/// A frit's specimen as the helper drew it at one height: the glyphs it
/// sent at the frit's cell there, and what they are drawn with.
pub struct Sample {
    /// The specimen's lines.
    pub lines: Vec<&'static str>,
    /// Additional characters from the font file, outside the coverage count.
    pub(super) extra: String,
    /// The console cell at the size asked for, before any enlargement on the Fonts tab.
    pub cell: Cell,
    /// The height the faces are drawn at.
    pub(super) face_height: u32,
    /// The frit's glyphs, each set the helper sent.
    pub(super) sets: Vec<Arc<Set>>,
    /// Which lines and colors the picture uses.
    pub(super) view: View,
    /// The superscript and subscript glyphs of [`SCRIPT_LINE`]'s
    /// characters, each set the helper sent with its script.
    pub(super) scripts: Vec<(Script, Arc<Set>)>,
    /// How the helper made each of those glyphs (ADR-1202 D14), by its
    /// script and its codepoint.
    pub(super) made: Vec<(Script, u32, Made)>,
    /// The script cards' sentences, each laid out at the cell the faces
    /// draw, as the detailed specimen was asked for with them.
    pub(super) cards: Vec<Laid>,
    /// The frit's glyphs of the cards' cells, each set the helper sent.
    pub(super) card_sets: Vec<Arc<Set>>,
    /// Where the cards take Braille from, by the configuration's keys,
    /// else the frit's lines; `None` where neither names a source, which
    /// leaves it to the built-in font's own policy, as the console does.
    pub(super) card_braille: Option<Source>,
}

/// What a size gives, for a terminal that draws no pictures (ADR-1201 D4):
/// the cell, the grid it gives on a display, how many of the specimen's
/// characters the frit draws itself, and how it makes its superscripts and
/// subscripts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    pub cell: Cell,
    /// The columns and rows the cell gives on the display measured, where
    /// one was.
    pub grid: Option<(u32, u32)>,
    pub covered: usize,
    pub of: usize,
    /// How the helper made the superscripts and subscripts of
    /// [`SCRIPT_LINE`] (ADR-1202 D14), the way of the first that the frit
    /// draws itself: none when the frit draws none of them.
    pub script: Option<Made>,
}

/// `frit`'s cell at `height` pixels, as the helper at `helper` gives it,
/// and the height its faces are drawn at.
pub fn own_cell(helper: &Helper, frit: &FritText, height: u32) -> Result<(Cell, u32), String> {
    let frit = frit.clone();
    with_helper(helper, move |stdin, stdout| {
        ask_cell(stdin, stdout, &frit, height).map(|(cell, height, _)| (cell, height))
    })
}

/// Asks the helper at `helper` for `frit`'s cell at `height` pixels and
/// then for the glyphs of `locale`'s specimen at that cell.
pub fn sample(
    helper: &Helper,
    frit: &FritText,
    height: u32,
    locale: &str,
) -> Result<Sample, String> {
    sample_of(
        helper,
        frit,
        height,
        (lines(locale), View::Plain),
        (String::new(), Vec::new()),
    )
}

/// The detailed specimen of `frit` at `height` pixels, [`DETAIL`] and the
/// locale's line where it has one, then [`SCRIPT_LINE`], as the helper at
/// `helper` draws it. The `preview` command marks gaps in this sample. The same helper
/// draws the glyphs of each script card of `cards`, its sentences laid out
/// at the frit's cell, which [`Sample::cards`] draws.
///
/// References:
/// - ADR-1201 D4, D9: the detailed specimen, which the Fonts view and `preview` show.
/// - ADR-1202 D14: the superscripts and subscripts, and how the helper made each.
/// - ADR-1201 D4, its note of 2026-11-29: the script cards after the specimen.
pub fn detail(
    helper: &Helper,
    frit: &FritText,
    height: u32,
    locale: &str,
    cards: Vec<CardAsk>,
) -> Result<Sample, String> {
    sample_of(
        helper,
        frit,
        height,
        (detail_lines(locale), View::Marked),
        (String::new(), cards),
    )
}

/// The Fonts tab measures the console grid at `height`. The same helper
/// renders the sample at a size that leaves room for several lines of text
/// and the groups of letters and digits a person compares.
pub fn font_sample(
    helper: &Helper,
    frit: &FritText,
    height: u32,
    locale: &str,
    max: (u32, u32),
    text: (String, Vec<CardAsk>),
) -> Result<Sample, String> {
    sample_of(
        helper,
        frit,
        height,
        (detail_lines(locale), View::Fonts(max)),
        text,
    )
}

/// `lines` of `frit` at `height` pixels, as the helper at `helper` draws
/// them, [`SCRIPT_LINE`] after them in the marked view: its cell,
/// then the glyphs of the lines' characters at that cell, then the
/// superscript and subscript glyphs of [`SCRIPT_LINE`]'s characters and how
/// the helper made each, which the summary names, then the glyphs of the
/// cells of `cards`' sentences, laid out at the cell the faces draw. One
/// helper answers all of it, so a font's cards cost no start of a helper
/// of their own.
///
/// References:
/// - ADR-1202 D14: how the helper made each superscript and subscript.
fn sample_of(
    helper: &Helper,
    frit: &FritText,
    height: u32,
    (lines, view): (Vec<&'static str>, View),
    (extra, cards): (String, Vec<CardAsk>),
) -> Result<Sample, String> {
    let mut requested = lines.clone();
    if matches!(view, View::Fonts(_)) {
        requested.extend(vtium_script_samples::terminal());
        requested.extend(extra.lines());
    }
    let codepoints = characters(&requested).into_iter().map(u32::from).collect();
    let card_braille = cards
        .first()
        .and_then(|c| c.braille)
        .or_else(|| vtium_settings::glyph::Drawing::from_frit(&frit.text).source(Range::Braille));
    let frit = frit.clone();
    let (sets, scripts, made, cell, face_height, (laid, card_sets)) =
        with_helper(helper, move |stdin, stdout| {
            let (cell, face_height, bitmap) = ask_cell(stdin, stdout, &frit, height)?;
            let actual = drawn_cell(cell, face_height);
            let (reported, cell, face_height) = if let View::Fonts(max) = view {
                // An outline gets a fresh raster at the larger size. A bitmap
                // keeps its strike and SetFace repeats each pixel.
                let scale = super::sample_scale(actual, max);
                let target = actual.height.saturating_mul(scale);
                if bitmap {
                    (actual, cell, target)
                } else if scale > 1 {
                    let (strike, size, _) = ask_cell(stdin, stdout, &frit, target)?;
                    (actual, strike, size)
                } else {
                    (actual, cell, face_height)
                }
            } else {
                (cell, cell, face_height)
            };
            let sets = ask_glyphs(stdin, stdout, &frit, cell, Style::default(), codepoints)?;
            // the console asks for a script glyph at the cell it draws, a
            // bitmap frit's own cell at the whole multiple the faces draw it
            // at, where a smaller multiple can give it (ADR-1202 D3)
            let drawn = drawn_cell(cell, face_height);
            let (mut scripts, mut made) = (Vec::new(), Vec::new());
            for script in [Script::Super, Script::Sub] {
                let want = script_characters(script)
                    .into_iter()
                    .map(u32::from)
                    .collect();
                let (sets, how) = ask_made(stdin, stdout, &frit, (drawn, script), want)?;
                scripts.extend(sets.into_iter().map(|set| (script, set)));
                made.extend(how.into_iter().map(|(c, how)| (script, c, how)));
            }
            let laid: Vec<Laid> = cards
                .iter()
                .map(|c| lay_out_card(c.sentences, c.after, drawn, c.max, c.cluster_width))
                .collect();
            let card_sets = if laid.iter().any(|l| !l.cells.is_empty()) {
                // the cards of one ask are laid out under one console's
                // rule, so the helper places every cluster by it
                let rule = cards.first().map(|c| c.cluster_width).unwrap_or_default();
                let wanted = (asks(&laid), rule);
                ask_card_glyphs(stdin, stdout, &frit, cell, wanted)?
            } else {
                Vec::new()
            };
            Ok((
                sets,
                scripts,
                made,
                reported,
                face_height,
                (laid, card_sets),
            ))
        })?;
    Ok(Sample {
        lines,
        extra,
        cell,
        face_height,
        sets,
        view,
        scripts,
        made,
        cards: laid,
        card_sets,
        card_braille,
    })
}

/// The cell that `cell` is drawn at by a face of `height` pixels: `cell`
/// at the whole multiple [`SetFace::new`] scales it by, the largest whose
/// height is not over `height`, at least 1 and with no side past
/// [`vtium_font::CELL_SIDE_MAX`]. The helper's cell answer for a bitmap
/// font set is the font's own cell and the height asked for, so this is
/// the cell the console draws that set in at that height.
pub fn drawn_cell(cell: Cell, height: u32) -> Cell {
    let fit = vtium_font::CELL_SIDE_MAX
        .checked_div(cell.width.max(cell.height))
        .unwrap_or(1);
    let k = height
        .checked_div(cell.height)
        .unwrap_or(1)
        .clamp(1, fit.max(1));
    Cell {
        width: cell.width.saturating_mul(k),
        height: cell.height.saturating_mul(k),
    }
}

/// The picture `shot` asks for, its glyphs drawn by the helper at
/// `helper`.
pub fn screen(helper: &Helper, frit: &FritText, shot: &Shot) -> Result<Picture, String> {
    use std::collections::{BTreeMap, BTreeSet};
    let mut styles = BTreeMap::new();
    for span in shot.screen.iter().flatten() {
        let style = (span.style.bold, span.style.italic);
        for c in shown_text(span)
            .chars()
            .filter(|c| *c != ' ' && !c.is_control())
        {
            styles
                .entry(style)
                .or_insert_with(BTreeSet::new)
                .insert(u32::from(c));
        }
    }
    let set = frit.clone();
    let cell = shot.cell;
    let sets = with_helper(helper, move |stdin, stdout| {
        let mut sets = Vec::new();
        // A regular strike can synthesize another style. Try the helper's
        // own styled strikes first, then regular, then the built-in face.
        for ((bold, italic), points) in styles.into_iter().rev() {
            sets.extend(ask_glyphs(
                stdin,
                stdout,
                &set,
                cell,
                Style { bold, italic },
                points.into_iter().collect(),
            )?);
        }
        Ok(sets)
    })?;
    let sample = Sample {
        lines: Vec::new(),
        extra: String::new(),
        cell,
        face_height: shot.face_height,
        sets,
        view: View::Plain,
        scripts: Vec::new(),
        made: Vec::new(),
        cards: Vec::new(),
        card_sets: Vec::new(),
        card_braille: None,
    };
    sample.screen(&frit.text, shot)
}

/// The specimen of `frit` at `height` pixels in `locale`, drawn by the
/// helper at `helper`, as many whole lines and columns of it as fit in
/// `max` pixels across and down, and at most [`PICTURE_MAX`].
pub fn draw(
    helper: &Helper,
    frit: &FritText,
    height: u32,
    max: (u32, u32),
    locale: &str,
) -> Result<Picture, String> {
    let max = (max.0.min(PICTURE_MAX.0), max.1.min(PICTURE_MAX.1));
    if height > max.1 || height == 0 {
        return Err(crate::words::TOO_LARGE_FOR_PREVIEW.to_owned());
    }
    sample(helper, frit, height, locale)?.picture(max)
}

/// The helper returns a strike for each requested style. Present them as
/// one face so the console's Font chooses sprites and missing glyphs here too.
struct ScreenFace<'a> {
    faces: &'a [SetFace],
    cell: Cell,
    builtin: Option<&'a vtium_font::set::own::OwnFace>,
    style: Style,
    policy: vtium_font::SpritePolicy,
}

impl Face for ScreenFace<'_> {
    fn cell(&self) -> Cell {
        self.cell
    }
    fn size_step(&self) -> u32 {
        self.cell.height
    }
    fn has_glyph(&self, c: char) -> bool {
        self.faces.iter().any(|f| f.has_style(c, self.style))
            || self.builtin.is_some_and(|f| f.has_glyph(c))
    }
    fn sprite_policy(&self) -> vtium_font::SpritePolicy {
        self.policy
    }
    fn draw(&self, cluster: &[char], style: Style) -> Option<vtium_font::Glyph> {
        self.draw_cells(cluster, style, 1)
    }
    fn draw_cells(&self, cluster: &[char], style: Style, cells: u32) -> Option<vtium_font::Glyph> {
        self.faces
            .iter()
            .find_map(|f| f.draw_cells(cluster, style, cells))
            .or_else(|| self.builtin?.draw_cells(cluster, style, cells))
    }
}

impl Sample {
    /// The faces the specimen is drawn with: the frit's, then the built-in
    /// font, which draws every character the frit does not give, as the
    /// console draws it (ADR-1200 D7).
    fn faces(&self) -> Vec<SetFace> {
        self.with_builtin(self.frit_faces())
    }

    /// `faces`, then the built-in font, which draws every character the
    /// frit does not give, as the console draws it.
    ///
    /// References:
    /// - ADR-1200 D7: the built-in font draws what the frit lacks.
    fn with_builtin(&self, mut faces: Vec<SetFace>) -> Vec<SetFace> {
        let cell = faces.first().map_or(
            Cell {
                width: (self.face_height / 2).max(8),
                height: self.face_height,
            },
            Face::cell,
        );
        if let Some(face) = vtium_font::set::own::face(cell) {
            faces.push(face.set_face().clone());
        }
        faces
    }

    /// The pictures of the script cards this specimen was asked for with,
    /// in their order: each card's sentences in the frit, as many whole
    /// sentences as the card holds, drawn as the console draws them
    /// ([`super::lay_out_card`]), or why it has no picture. Braille comes
    /// from where the configuration or the frit says, else from where the
    /// built-in font's own policy says, as the console's font takes it
    /// when neither names a source.
    ///
    /// References:
    /// - crates/vtium/src/head.rs, `font_at`: the configuration's keys over the frit's lines, over the face's own policy.
    pub fn cards(&self) -> Vec<Result<Picture, String>> {
        let own: Vec<SetFace> = self
            .card_sets
            .iter()
            .filter_map(|s| SetFace::new(Arc::clone(s), self.face_height))
            .collect();
        let count = own.len();
        let faces = self.with_builtin(own);
        let braille = self.card_braille.unwrap_or_else(|| {
            faces.get(count).map_or(Source::Sprites, |f| {
                f.sprite_policy().source(Range::Braille)
            })
        });
        self.cards
            .iter()
            .map(|laid| match self.view {
                // A font file's sample shows its own coverage, even when
                // the console draws this group from another source.
                View::Fonts(_) => draw_card(&faces, count, laid, Source::Font, true),
                _ => draw_laid(&faces, count, laid, braille),
            })
            .collect()
    }

    /// Where each character of the specimen is drawn from, each once, in
    /// order: the frit, the built-in font, or neither.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn origins(&self) -> Vec<(char, Origin)> {
        let faces = self.faces();
        let own = self.frit_faces().len();
        characters(&self.lines)
            .into_iter()
            .map(|c| (c, origin(&faces, own, c)))
            .collect()
    }

    /// The Fonts tab draws the characters the font supplies, sized
    /// for its pane. The command-line preview marks fallback characters
    /// in grey and gaps with boxes, and ends with superscripts and subscripts.
    ///
    /// References:
    /// - ADR-1201 D4: the tab and the command-line coverage test.
    /// - ADR-1202 D14: the helper draws the small digits.
    pub fn detailed(&self, max: (u32, u32)) -> Result<Picture, String> {
        let max = (max.0.min(PICTURE_MAX.0), max.1.min(PICTURE_MAX.1));
        if let View::Fonts(limit) = self.view {
            let faces = self.frit_faces();
            let max = (max.0.min(limit.0), max.1.min(limit.1));
            let lines = super::lines::for_fonts(&faces, &self.lines, &self.extra, max.0);
            return lay_out(
                &faces,
                (faces.len(), self.view),
                &lines,
                &self.script_faces(),
                max,
            );
        }
        let mut lines = plain(&self.lines);
        if self.view == View::Marked {
            lines.push(script_line());
        }
        let own = self.frit_faces().len();
        lay_out(
            &self.faces(),
            (own, View::Marked),
            &lines,
            &self.script_faces(),
            max,
        )
    }

    /// The faces of the frit's own superscript and subscript glyphs, each
    /// with its script.
    fn script_faces(&self) -> Vec<(Script, SetFace)> {
        self.scripts
            .iter()
            .filter_map(|(script, s)| {
                Some((*script, SetFace::new(Arc::clone(s), self.face_height)?))
            })
            .collect()
    }

    /// The faces of the frit's own glyphs.
    fn frit_faces(&self) -> Vec<SetFace> {
        self.sets
            .iter()
            .filter_map(|s| SetFace::new(Arc::clone(s), self.face_height))
            .collect()
    }

    /// The specimen as a picture, as many whole lines and columns of it as
    /// fit in `max` pixels, and at most [`PICTURE_MAX`].
    pub fn picture(&self, max: (u32, u32)) -> Result<Picture, String> {
        let max = (max.0.min(PICTURE_MAX.0), max.1.min(PICTURE_MAX.1));
        let own = self.frit_faces().len();
        lay_out(
            &self.faces(),
            (own, View::Plain),
            &plain(&self.lines),
            &[],
            max,
        )
    }

    /// The picture `shot` asks for: its screen laid out cell by cell in its
    /// cell on its display, each cell in its colors from the shot's
    /// palette, the rest of the display in the palette's background.
    /// Draw whole cells at console resolution. The preview fits the
    /// sample to the frame and shows a console picture at actual size.
    pub(super) fn screen(&self, text: &str, shot: &Shot) -> Result<Picture, String> {
        let (width, height) = shown(shot)?;
        let faces = self.frit_faces();
        let cell = drawn_cell(shot.cell, shot.face_height);
        let builtin = vtium_font::set::own::face(cell);
        let base = builtin
            .as_ref()
            .map_or(vtium_font::SpritePolicy::SPRITES, Face::sprite_policy);
        let set = vtium_settings::glyph::Drawing::from_frit(text).apply(base);
        let policy = shot.drawing.apply(set);
        let decorations = faces.first().map_or_else(
            || vtium_font::Decorations::for_height(cell.height),
            Face::decorations,
        );
        let underline = decorations.underline
            ..decorations
                .underline
                .saturating_add(decorations.underline_thickness);
        let rgb = |c: vtium_term::Rgb| [c.r, c.g, c.b];
        // the grid's last column and row, and the display past them, are
        // the background, as is a cell the screen has no text for
        let paper = rgb(shot.palette.bg);
        let mut picture = Picture {
            width,
            height,
            rgba: std::iter::repeat_n([paper[0], paper[1], paper[2], 255], {
                usize::try_from(u64::from(width).saturating_mul(u64::from(height))).unwrap_or(0)
            })
            .flatten()
            .collect(),
        };
        let (grid_w, grid_h) = (
            u32::try_from(shot.grid.0)
                .unwrap_or(0)
                .saturating_mul(cell.width)
                .min(width),
            u32::try_from(shot.grid.1)
                .unwrap_or(0)
                .saturating_mul(cell.height)
                .min(height),
        );
        let mut drawn: std::collections::BTreeMap<(char, bool, bool), Option<vtium_font::Glyph>> =
            std::collections::BTreeMap::new();
        for (row, line) in shot.screen.iter().take(shot.grid.1).enumerate() {
            let top = u32::try_from(row)
                .unwrap_or(u32::MAX)
                .saturating_mul(cell.height);
            if top >= grid_h {
                break;
            }
            let mut col = 0usize;
            'spans: for span in line {
                let style = span.style;
                let (fg, bg) = shot.palette.pair(style, shot.color);
                let (ink, back) = (rgb(fg), rgb(bg));
                for c in shown_text(span).chars() {
                    let wide = super::columns(c);
                    let (bold, italic) = (style.bold, style.italic);
                    let left = u32::try_from(col)
                        .unwrap_or(u32::MAX)
                        .saturating_mul(cell.width);
                    if col >= shot.grid.0 || left >= grid_w {
                        break 'spans;
                    }
                    let span = cell.width.saturating_mul(u32::from(wide));
                    let glyph = drawn.entry((c, bold, italic)).or_insert_with(|| {
                        if c == ' ' || c.is_control() {
                            return None;
                        }
                        let width = if wide == 2 {
                            vtium_font::Width::Wide
                        } else {
                            vtium_font::Width::Narrow
                        };
                        let style = Style { bold, italic };
                        let face = ScreenFace {
                            faces: &faces,
                            builtin: builtin.as_ref(),
                            cell,
                            style,
                            policy,
                        };
                        vtium_font::Font::new(face)
                            .with_missing(shot.drawing.missing)
                            .glyph(&[c], width, style)
                    });
                    for y in 0..cell.height {
                        for x in 0..span {
                            let (px, py) = (left.saturating_add(x), top.saturating_add(y));
                            if px >= grid_w || py >= grid_h {
                                continue;
                            }
                            let color = if style.underline && underline.contains(&y) {
                                ink
                            } else {
                                glyph.as_ref().map_or(back, |g| over(g, x, y, ink, back))
                            };
                            picture.put(px, py, color);
                        }
                    }
                    col = col.saturating_add(usize::from(wide));
                }
            }
        }
        Ok(picture)
    }

    /// The specimen as text for a terminal that draws no pictures: its
    /// cell, the grid it gives on a display of `display` pixels, how many
    /// of its characters the frit draws itself, and how the helper made the
    /// superscripts and subscripts of [`SCRIPT_LINE`] that the frit draws.
    pub fn summary(&self, display: Option<(u32, u32)>) -> Summary {
        let chars = characters(&self.lines);
        let own = self.frit_faces();
        let covered = chars
            .iter()
            .filter(|&&c| own.iter().any(|f| f.has_glyph(c)))
            .count();
        let grid = display.and_then(|(w, h)| {
            Some((
                w.checked_div(self.cell.width)?,
                h.checked_div(self.cell.height)?,
            ))
        });
        let script = script_line()
            .into_iter()
            .filter(|&(c, _)| own.iter().any(|f| f.has_glyph(c)))
            .find_map(|(c, s)| {
                self.made
                    .iter()
                    .find(|(at, code, _)| *at == s && *code == u32::from(c))
                    .map(|(_, _, how)| how.clone())
            });
        Summary {
            cell: self.cell,
            grid,
            covered,
            of: chars.len(),
            script,
        }
    }
}
