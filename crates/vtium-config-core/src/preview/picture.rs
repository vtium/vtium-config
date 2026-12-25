//! The picture of the console, asked of the font helper in steps (ADR-1201
//! D4), and what came of each step.
//!
//! [`Pictures::ask`] first asks the font helper for the font's character
//! cell at the change's size ([`Effect::Cell`]), since the cell decides the
//! grid the change gives on the display. [`Pictures::celled`] then asks
//! the loop for the picture: of vtium-config's own screen drawn at that
//! grid ([`Effect::ScreenPicture`]), or of the sample screen, which goes
//! in the request itself ([`Effect::Picture`]). The detailed specimen is
//! one step ([`Effect::Specimen`]), and so is a pointer theme's card
//! ([`super::pointers`], [`Effect::Pointers`]). Where this terminal shows no pictures,
//! the step asks for a line of text instead ([`Effect::Summary`]). One
//! picture is drawn at a time, the one asked for last is not asked for
//! again, and a picture that comes after the highlight moved on is not
//! shown. When a look's preview has no room for a picture, the helper
//! still measures the character cell so the tab can give the grid size.
//!
//! The steps return an [`Answer`]: the effects for the loop, the picture
//! to show at its place or the one to delete, and a message for the
//! message line, which the shell puts there unless Use's
//! countdown holds it. Nothing is asked while vtium-config still asks
//! this terminal what it is or runs the privileged step, and the shell
//! hands the pictures no answer while vtium-config is leaving.
//!
//! References:
//! - ADR-1201 D4: the picture of the console, in the font's cell at the change's size, on the display.
//! - ADR-1205 D8: the Effects tab's picture drawn through the effect, as the console's CPU path draws a frame.
//! - ADR-1206 D2: update hands a picture to the pictures, and the loop alone asks the font helper.

use super::kitty::Placement;
use vtium_font::Cell;

use super::{
    Covered, GRID_MAX, PREVIEW_SCREEN, Place, Preview, SchemeColors, Wanted, console, display,
    height_of, words,
};
use crate::specimen::pointers::Got;
use crate::specimen::{Outcome, Picture, Shot, Summary};
use crate::ui::{Effect, Message};

/// The picture or line asked for last, and the terminal it was asked for:
/// its grid, its character cell in pixels, and whether it shows pictures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    pub wanted: Wanted,
    pub grid: (usize, usize),
    pub cell_px: Option<(u32, u32)>,
    pub graphics: bool,
    /// The script cards asked for with the detailed specimen, and their
    /// places, so a card that comes, goes or moves asks again.
    pub cards: Vec<super::Card>,
    /// A font file's description may arrive after the first picture.
    /// Ask again when it adds characters to the sample.
    pub extra: String,
    /// A change to the drawing choices needs a fresh picture.
    pub drawing: vtium_settings::glyph::Drawing,
    /// The Looks list and a look's card show the same sample in different
    /// boxes. A move or a resize needs a new picture.
    pub place: Place,
}

/// What the line beside a picture says: the display, the size, the cell
/// and the grid it gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Caption {
    pub font: String,
    pub points: u32,
    pub display: (u32, u32),
    pub assumed: bool,
    pub cell: Cell,
    pub grid: (usize, usize),
    /// What became of the effect the picture is drawn through, once the
    /// picture has come, with the preview it answers, so the line never
    /// gives one item's outcome beside another's.
    pub outcome: Option<(Wanted, Outcome)>,
}

impl Caption {
    /// The line beside the picture.
    pub fn words(&self) -> Message {
        words::caption(
            &self.font,
            self.points,
            self.display,
            self.assumed,
            self.cell,
            self.grid,
        )
    }
}

/// Why no picture is on the screen for the preview asked for last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unpictured {
    /// The tab's place for it holds no pixel.
    NoRoom,
    /// Measuring the font or painting the picture failed, and the message
    /// line says why.
    Failed,
}

/// A picture to show: the cell it is shown from, row and column counted
/// from 1, and its pixels. The loop writes the cursor's move to that cell
/// and the picture's kitty graphics after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Show {
    pub at: (usize, usize),
    pub picture: Picture,
    pub placement: Placement,
}

impl Show {
    /// Reserve the frame and centre the sample in it. Move by whole cells
    /// first and leave the last few pixels to the graphics command.
    pub(super) fn fitted(
        place: Place,
        picture: Picture,
        cell_px: Option<(u32, u32)>,
    ) -> (Self, Covered) {
        let (cols, rows) = place.area();
        let covered = Covered {
            row: usize::from(place.y),
            col: usize::from(place.x),
            cols,
            rows,
        };
        let (mut row, mut col) = place.at();
        let (picture, placement) = if let Some((cw, ch)) = cell_px {
            let picture = picture.fit_sample(place.max(cell_px));
            let x = (u32::from(place.width) * cw - picture.width) / 2;
            let y = (u32::from(place.height) * ch - picture.height) / 2;
            col += (x / cw) as usize;
            row += (y / ch) as usize;
            (picture, Placement::Pixels(x % cw, y % ch))
        } else {
            (picture, Placement::Frame(place.width, place.height))
        };
        (
            Self {
                at: (row, col),
                picture,
                placement,
            },
            covered,
        )
    }

    /// The console picture keeps one display pixel per source pixel.
    fn actual(place: Place, picture: Picture, cell_px: Option<(u32, u32)>) -> (Self, Covered) {
        let covered = place.covered((picture.width, picture.height), cell_px);
        (
            Self {
                at: place.at(),
                picture,
                placement: Placement::Pixels(0, 0),
            },
            covered,
        )
    }

    /// The bytes that show the picture as the preview's image: the
    /// cursor's move to its cell, then its kitty graphics, which leave the
    /// cursor there.
    pub fn bytes(&self) -> Vec<u8> {
        self.bytes_as(super::kitty::IMAGE_ID)
    }

    /// The bytes that show the picture as the image `id`, as [`Show::bytes`]
    /// writes them.
    pub fn bytes_as(&self, id: u32) -> Vec<u8> {
        let (row, col) = self.at;
        let p = &self.picture;
        let mut out = format!("\x1b[{row};{col}H").into_bytes();
        out.extend(super::kitty::show(
            id,
            p.width,
            p.height,
            &p.rgba,
            self.placement,
        ));
        out
    }
}

/// What a step gives back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answer {
    /// The effects for the loop.
    pub effects: Vec<Effect>,
    /// The picture on the screen is to be deleted.
    pub delete: bool,
    /// The picture to show in its place.
    pub show: Option<Show>,
    /// How many script cards' pictures are on the screen to be deleted,
    /// the images [`super::kitty::card_id`] numbers from 0.
    pub delete_cards: usize,
    /// The script cards' pictures to show, each in its card, numbered as
    /// [`super::kitty::card_id`] numbers them.
    pub cards: Vec<Show>,
    /// A message for the message line, unless Use's countdown
    /// holds it.
    pub say: Option<String>,
}

impl Answer {
    /// The answer that asks the loop for `effect`.
    pub(super) fn effect(effect: Effect) -> Answer {
        Answer {
            effects: vec![effect],
            ..Answer::default()
        }
    }
}

/// The pictures: what was asked last, whether one is being drawn, the one
/// on the screen, and what the font helper said of the font, for the line
/// beside the preview.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pictures {
    /// Why the greeting failed. Keep it across tabs and Save.
    pub unavailable: Option<String>,
    /// The first visible preview gives the full reason on the message row.
    pub announced: bool,
    /// The picture or line asked for last.
    pub asked: Option<Asked>,
    /// A picture is being drawn, so the next is asked for once it comes.
    pub drawing: bool,
    /// The cells under the picture on the screen, while one shows.
    pub shown: Option<Covered>,
    /// The cells under each script card's picture on the screen, in the
    /// cards' order, while the detailed specimen shows.
    pub cards_shown: Vec<Covered>,
    /// The line beside the picture asked for last.
    pub caption: Option<Caption>,
    /// Why no picture shows for the one asked for last, if none does.
    pub unpictured: Option<Unpictured>,
    /// The font helper's summary of the detailed specimen last drawn: the
    /// font, the pixel height and the summary.
    pub specimen: Option<(String, u32, Summary)>,
    /// The font helper's summary of a font at a height, for a terminal
    /// that shows no pictures, or why the size cannot be used.
    pub summary: Option<(String, u32, Result<Summary, String>)>,
    /// The pointer theme's card asked for last, in place of a picture of
    /// the console.
    pub pointers: Option<(super::Pointers, Place)>,
    /// What came of each shape of the pointer theme's card last drawn,
    /// with the card it answers.
    pub pointer_shapes: Option<(super::Pointers, Vec<(vtium_term::PointerShape, Got)>)>,
    /// The line beside the open tab's preview as it stands, with the full
    /// text behind it, which the tab draws beside its picture. The shell
    /// sets it from [`Preview::line`] after each step, and keeps it while
    /// a sheet, a menu or a question covers the tab.
    pub line: Option<Message>,
}

impl Pictures {
    /// No preview can ask the font helper again in this session.
    pub fn unavailable(&mut self, why: String) {
        self.unavailable = Some(why);
        self.pointers = None;
        self.pointer_shapes = None;
        self.unpictured = None;
        self.drawing = false;
        self.asked = None;
        self.caption = None;
        self.specimen = None;
        self.summary = None;
    }

    /// A scan and a preview can learn of the same mismatch in either order.
    pub fn announcement(&mut self) -> Option<String> {
        let why = self.unavailable.as_ref()?;
        if std::mem::replace(&mut self.announced, true) {
            None
        } else {
            Some(why.clone())
        }
    }

    /// The key for the actual console size while the Fonts tab shows its sample.
    pub fn marks(&self) -> Option<&'static str> {
        let detailed = self
            .asked
            .as_ref()
            .is_some_and(|a| a.wanted.detail && a.graphics);
        (detailed && self.unpictured.is_none()).then_some(words::DETAIL_MARKS)
    }

    /// Deletes the picture on the screen, if one shows.
    pub(super) fn drop_picture(&mut self) -> Answer {
        Answer {
            delete: self.shown.take().is_some(),
            delete_cards: std::mem::take(&mut self.cards_shown).len(),
            ..Answer::default()
        }
    }

    /// Deletes the picture on the screen, if one shows, and forgets what
    /// was asked, because nothing previews in the place now: a sheet, a
    /// menu or a question covers the tab, or the open tab previews
    /// nothing. The next [`Pictures::ask`] asks again. A picture still
    /// being drawn is not shown when it comes, since nothing is asked.
    pub fn hide(&mut self) -> Answer {
        self.asked = None;
        self.pointers = None;
        self.caption = None;
        self.unpictured = None;
        self.drop_picture()
    }

    /// This machine has no font helper to answer the step asked last, so
    /// no picture comes: the next preview can be asked for, and nothing
    /// is said, since no picture can show here.
    pub fn unanswered(&mut self) {
        self.drawing = false;
    }

    /// Asks for the preview of what the tab shows now, in `place`, where it
    /// is not the one asked for last: the font's character cell, toward a
    /// picture, where this terminal shows pictures, and a line of text
    /// where it does not. With nothing to preview, or where the console
    /// draws the preview as its own text, the picture on the screen is
    /// deleted.
    pub fn ask(&mut self, preview: &Preview<'_>, place: Place) -> Answer {
        let shared = preview.shared;
        if shared.console.live == crate::ui::Live::Asking || shared.installs.running {
            return Answer::default();
        }
        if self.unavailable.is_some() && preview.needs_helper() {
            let say = self.announcement();
            return Answer {
                say,
                ..self.drop_picture()
            };
        }
        if let Some(want) = preview.pointers() {
            return self.ask_pointers(preview, place, want);
        }
        // a pointer theme's card on the screen goes once anything else is
        // previewed
        let after_pointers = self.pointers.take().is_some();
        if preview.in_console() {
            self.asked = None;
            self.caption = None;
            return self.drop_picture();
        }
        let console = &shared.console;
        let max = place.max(preview.facts.cell_px);
        let room = max.0 > 0 && max.1 > 0;
        let asked = preview.wanted().map(|wanted| Asked {
            cards: if wanted.detail {
                preview.cards.to_vec()
            } else {
                Vec::new()
            },
            extra: if wanted.detail && console.graphics {
                let face = shared
                    .found
                    .fonts
                    .file(std::path::Path::new(&wanted.font))
                    .and_then(|file| file.faces().first());
                crate::specimen::sample_text(wanted.article, face)
            } else {
                String::new()
            },
            wanted,
            grid: preview.facts.grid,
            cell_px: preview.facts.cell_px,
            graphics: console.graphics,
            drawing: vtium_settings::glyph::Drawing::from_conf(shared.document().text()),
            place,
        });
        let moved = self
            .asked
            .as_ref()
            .is_some_and(|a| a.place != place || a.cell_px != preview.facts.cell_px);
        if moved && self.drawing {
            return self.hide();
        }
        if asked == self.asked || self.drawing {
            return if after_pointers && !self.drawing {
                self.drop_picture()
            } else {
                Answer::default()
            };
        }
        self.asked = asked.clone();
        self.unpictured = None;
        let Some(asked) = asked else {
            self.caption = None;
            return self.drop_picture();
        };
        let height = height_of(preview.facts, &asked.wanted);
        let font = asked.wanted.font;
        if !console.graphics {
            // an effect has no written description: its line says that
            // this terminal shows no pictures
            if matches!(preview.source, super::Source::Effect { .. }) {
                self.caption = None;
                return self.drop_picture();
            }
            self.drawing = true;
            return Answer::effect(Effect::Summary { font, height });
        }
        if !room {
            self.unpictured = Some(Unpictured::NoRoom);
            // a look's size asks for its cell all the same, for the line
            // that names the cell and the grid
            if matches!(preview.source, super::Source::Size { .. }) {
                self.drawing = true;
                return Answer {
                    effects: vec![Effect::Cell {
                        font,
                        draft: asked.wanted.draft,
                        height,
                    }],
                    ..self.drop_picture()
                };
            }
            self.caption = None;
            return self.drop_picture();
        }
        self.drawing = true;
        let effect = if asked.wanted.detail {
            self.caption = None;
            let cards = asked
                .cards
                .iter()
                .map(|c| crate::specimen::CardAsk {
                    sentences: c.sentences,
                    after: c.after,
                    max: c.place.max(preview.facts.cell_px),
                    cluster_width: shared.cluster_width(),
                    braille: asked.drawing.source(vtium_font::sprite::Range::Braille),
                })
                .collect();
            Effect::Specimen {
                font,
                height,
                max,
                display: display(preview.facts).0,
                extra: asked.extra,
                cards,
            }
        } else {
            Effect::Cell {
                font,
                draft: asked.wanted.draft,
                height,
            }
        };
        // Clear the old box before the tab draws controls in its place.
        let mut out = if moved {
            self.drop_picture()
        } else {
            Answer::default()
        };
        out.effects.push(effect);
        out
    }

    /// The font's character cell has come, `cell` with the height its
    /// faces draw at: the picture at the grid it gives, where it is still
    /// the one wanted.
    pub fn celled(
        &mut self,
        preview: &Preview<'_>,
        place: Place,
        font: &str,
        height: u32,
        cell: Result<(Cell, u32), String>,
    ) -> Answer {
        let Some(asked) = self.asked.clone() else {
            self.drawing = false;
            return Answer::default();
        };
        let wanted = asked.wanted;
        // a cell for a change no longer highlighted: the next is asked for
        if asked.place != place
            || wanted.font != font
            || height_of(preview.facts, &wanted) != height
            || preview.wanted().as_ref() != Some(&wanted)
        {
            self.drawing = false;
            return Answer::default();
        }
        match cell {
            Ok(cell) => self.picture_of(preview, place, wanted, asked.drawing, height, cell),
            Err(why) => {
                self.drawing = false;
                self.caption = None;
                self.unpictured = Some(Unpictured::Failed);
                Answer {
                    say: Some(words::no_picture(why)),
                    ..self.drop_picture()
                }
            }
        }
    }

    /// The picture of vtium-config's screen, or of the sample screen,
    /// laid out at the grid `cell` gives on the display, in the wanted
    /// font at `height` pixels.
    fn picture_of(
        &mut self,
        preview: &Preview<'_>,
        place: Place,
        wanted: Wanted,
        drawing: vtium_settings::glyph::Drawing,
        height: u32,
        (strike, face_height): (Cell, u32),
    ) -> Answer {
        // The helper needs the original strike. The grid and the caption
        // use the whole multiple the face draws.
        let cell = crate::specimen::drawn_cell(strike, face_height);
        let (shown_on, assumed) = display(preview.facts);
        let across =
            |px: u32, side: u32| usize::try_from(px.checked_div(side).unwrap_or(0)).unwrap_or(0);
        let grid = (
            across(shown_on.0, cell.width).min(GRID_MAX.0),
            across(shown_on.1, cell.height).min(GRID_MAX.1),
        );
        self.caption = Some(Caption {
            font: wanted.font.clone(),
            points: wanted.points,
            display: shown_on,
            assumed,
            cell,
            grid,
            outcome: None,
        });
        // a place that holds no picture keeps the line alone
        let max = place.max(preview.facts.cell_px);
        if max.0 == 0 || max.1 == 0 {
            self.drawing = false;
            self.unpictured = Some(Unpictured::NoRoom);
            return self.drop_picture();
        }
        // the Looks and Effects tabs draw a nominal screen of sample
        // content at the change's cell, and the caption still counts the
        // real display's grid; elsewhere the loop draws vtium-config's own
        // screen at the grid
        let sample = preview.sample();
        let (shown_on, grid, screen) = if sample {
            let shown = (
                across(PREVIEW_SCREEN.0, cell.width).min(GRID_MAX.0),
                across(PREVIEW_SCREEN.1, cell.height).min(GRID_MAX.1),
            );
            (
                PREVIEW_SCREEN,
                shown,
                console::sample_screen(shown, wanted.article),
            )
        } else {
            (shown_on, grid, Vec::new())
        };
        let shot = Shot {
            drawing,
            font: wanted.font,
            draft: wanted.draft,
            height,
            cell: strike,
            face_height,
            display: shown_on,
            grid,
            screen,
            // a look's own colors, else the palette the document names
            palette: wanted.colors.unwrap_or_else(|| {
                let named = vtium_settings::setting(preview.shared.document().text(), "palette")
                    .and_then(|name| vtium_term::Palette::named(&name));
                SchemeColors::of(&named.unwrap_or_default())
            }),
            color: preview.facts.color,
            // Keep the whole sample until it is ready for display. Only a
            // picture at actual size needs cropping to the visible cells.
            max: if sample { PREVIEW_SCREEN } else { max },
            filter: wanted.filter,
        };
        Answer::effect(if sample {
            Effect::Picture(shot)
        } else {
            Effect::ScreenPicture(shot)
        })
    }

    /// A picture still wanted replaces the one on the screen in `place`.
    pub fn pictured(
        &mut self,
        preview: &Preview<'_>,
        place: Place,
        result: Result<Picture, String>,
    ) -> Answer {
        self.drawing = false;
        let mut out = self.drop_picture();
        let current = self.asked.as_ref().is_some_and(|a| {
            a.place == place
                && a.cell_px == preview.facts.cell_px
                && preview.wanted().as_ref() == Some(&a.wanted)
        });
        if !current {
            return out;
        }
        match result {
            Ok(picture) => {
                let (show, covered) =
                    if matches!(preview.source, super::Source::Font { detail: false, .. }) {
                        Show::actual(place, picture, preview.facts.cell_px)
                    } else {
                        Show::fitted(place, picture, preview.facts.cell_px)
                    };
                self.shown = Some(covered);
                out.show = Some(show);
            }
            Err(why) => {
                self.caption = None;
                self.unpictured = Some(Unpictured::Failed);
                out.say = Some(words::no_picture(why));
            }
        }
        out
    }

    /// The picture drawn through an effect has come, with what became of
    /// the effect, which the line beside the picture says. It is shown as
    /// any picture is.
    pub fn filtered(
        &mut self,
        preview: &Preview<'_>,
        place: Place,
        picture: Picture,
        outcome: Outcome,
    ) -> Answer {
        // the outcome is kept only for the preview it answers: a picture
        // that comes after the highlight moved on says nothing
        let current = self
            .asked
            .as_ref()
            .map(|a| a.wanted.clone())
            .filter(|w| preview.wanted().as_ref() == Some(w));
        if let (Some(wanted), Some(caption)) = (current, self.caption.as_mut()) {
            caption.outcome = Some((wanted, outcome));
        }
        self.pictured(preview, place, Ok(picture))
    }

    /// Keep the summary beside the specimen. Fit each script picture to
    /// its own card if the same specimen and cards are still open.
    pub fn detailed(
        &mut self,
        preview: &Preview<'_>,
        place: Place,
        (font, height): (String, u32),
        result: Result<(Picture, Summary), String>,
        cards: Vec<Result<Picture, String>>,
    ) -> Answer {
        let mut out = match result {
            Ok((picture, summary)) => {
                self.specimen = Some((font, height, summary));
                self.pictured(preview, place, Ok(picture))
            }
            Err(why) => return self.pictured(preview, place, Err(why)),
        };
        let asked = self.asked.as_ref().map_or(&[][..], |a| &a.cards[..]);
        if out.show.is_none() || asked != preview.cards {
            return out;
        }
        for (card, picture) in preview.cards.iter().zip(cards) {
            let Ok(picture) = picture else { continue };
            let (show, covered) = Show::fitted(card.place, picture, preview.facts.cell_px);
            self.cards_shown.push(covered);
            out.cards.push(show);
        }
        out
    }

    /// The font helper's summary of `font` at `height` has come, for a
    /// terminal that shows no pictures: it is kept for the line in place
    /// of the picture.
    pub fn summarized(&mut self, font: String, height: u32, result: Result<Summary, String>) {
        self.drawing = false;
        self.summary = Some((font, height, result));
    }
}
