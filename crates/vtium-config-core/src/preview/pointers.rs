//! The preview card of a pointer theme: what the Looks tab asks for while
//! a pointer theme is highlighted, the one step that asks the font helper
//! for the picture of its pointers ([`Effect::Pointers`]), and the line
//! beside the picture.
//!
//! The pointers are drawn at the console's pointer size: for a cursor
//! theme, the `pointer-size` vtium.conf sets, and otherwise, as for an SVG
//! pointer file, the height of a character cell at the document's font
//! size. Where this terminal shows no pictures, nothing is asked of the
//! font helper, and the tab names the theme's pointers in words in the
//! box instead.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet: the highlighted pointer theme's preview card, and its words where no picture shows.
//! - ADR-1309 D4 and D6: an SVG file's pointers drawn a character cell tall, and a cursor theme's at the size nearest `pointer-size`.
//! - ADR-1206 D2: update hands a picture to the pictures, and the loop alone asks the font helper.

use std::path::{Path, PathBuf};

use super::{Answer, Pictures, Place, Preview, Show, Source, Unpictured, document_points, words};
use crate::specimen::pointers::{Card, SIZES};
use crate::ui::{Effect, Message, Shared};

/// The pointer theme's card asked for: the theme's path and the size its
/// pointers are drawn at, in pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pointers {
    pub theme: PathBuf,
    pub size: u32,
    cell_px: Option<(u32, u32)>,
}

/// The console's pointer size for the theme at `theme`, in pixels, at
/// `dpi` dots per inch: the document's `pointer-size` for a cursor
/// theme's folder where it sets one, and otherwise the height of a
/// character cell at the document's font size, which is the height an SVG
/// pointer file is drawn at. It is held to the sizes a pointer can take.
pub fn size(shared: &Shared, dpi: u32, theme: &Path) -> u32 {
    let set = crate::found::pointers::is_folder(theme)
        .then(|| vtium_settings::setting(shared.document().text(), "pointer-size"))
        .flatten()
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|s| SIZES.contains(s));
    set.unwrap_or_else(|| crate::specimen::pixel_height(document_points(shared), dpi))
        .clamp(*SIZES.start(), *SIZES.end())
}

impl Preview<'_> {
    /// The pointer theme's card the tab previews now, where it previews
    /// one and the grid is not too small.
    pub fn pointers(&self) -> Option<Pointers> {
        let Source::Pointers { theme } = self.source else {
            return None;
        };
        (!self.too_small()).then(|| Pointers {
            theme: theme.to_owned(),
            size: size(self.shared, self.facts.dpi, theme),
            cell_px: self.facts.cell_px,
        })
    }

    /// The line beside a pointer theme's card: where this terminal shows
    /// no pictures, that the box names the pointers; where the picture has
    /// no room or failed, that it shows none; else the size and the
    /// shapes, and once the picture has come, those the theme has no
    /// picture of.
    pub(super) fn pointers_line(&self, pictures: &Pictures) -> Option<Message> {
        let want = self.pointers()?;
        if !self.shared.console.graphics {
            return Some(plain(words::POINTERS_IN_WORDS));
        }
        if pictures
            .pointers
            .as_ref()
            .is_some_and(|(theme, _)| *theme == want)
        {
            match pictures.unpictured {
                Some(Unpictured::NoRoom) => return Some(plain(words::POINTERS_NO_ROOM)),
                Some(Unpictured::Failed) => return Some(plain(words::POINTERS_NOT_DRAWN)),
                None => {}
            }
        }
        let shapes = pictures
            .pointer_shapes
            .as_ref()
            .filter(|(asked, _)| *asked == want)
            .map(|(_, shapes)| shapes.as_slice());
        Some(words::pointers_caption(want.size, shapes))
    }
}

fn plain(text: &str) -> Message {
    Message {
        line: text.to_owned(),
        more: None,
    }
}

impl Pictures {
    /// Asks for the card of the pointer theme the tab previews, `want`,
    /// where it is not the one asked for last and no picture is being
    /// drawn. Where this terminal shows no pictures, the picture on the
    /// screen is deleted and nothing is asked, since the tab names the
    /// pointers in words.
    pub(super) fn ask_pointers(
        &mut self,
        preview: &Preview<'_>,
        place: Place,
        want: Pointers,
    ) -> Answer {
        if self.drawing
            || self
                .pointers
                .as_ref()
                .is_some_and(|(theme, at)| *theme == want && *at == place)
        {
            return Answer::default();
        }
        self.asked = None;
        self.caption = None;
        self.unpictured = None;
        self.pointers = Some((want.clone(), place));
        if !preview.shared.console.graphics {
            return self.drop_picture();
        }
        let max = place.max(preview.facts.cell_px);
        if max.0 == 0 || max.1 == 0 {
            self.unpictured = Some(Unpictured::NoRoom);
            return self.drop_picture();
        }
        self.drawing = true;
        Answer::effect(Effect::Pointers {
            theme: want.theme,
            size: want.size,
            max,
        })
    }

    /// The card of the pointer theme `theme` at `size` has come: it
    /// replaces the picture on the screen in `place`,
    /// where it is still the one wanted, and what came of each shape is
    /// kept for the line beside it.
    pub fn pointered(
        &mut self,
        preview: &Preview<'_>,
        place: Place,
        theme: PathBuf,
        size: u32,
        result: Result<Card, String>,
    ) -> Answer {
        self.drawing = false;
        let mut out = self.drop_picture();
        let came = Pointers {
            theme,
            size,
            cell_px: preview.facts.cell_px,
        };
        // a card of a theme no longer highlighted is not shown: the next
        // is asked for
        if self
            .pointers
            .as_ref()
            .is_none_or(|(theme, at)| *theme != came || *at != place)
            || preview.pointers().as_ref() != Some(&came)
        {
            return out;
        }
        match result {
            Ok(card) => {
                let (show, covered) = Show::fitted(place, card.picture, preview.facts.cell_px);
                self.shown = Some(covered);
                self.pointer_shapes = Some((came, card.shapes));
                out.show = Some(show);
            }
            Err(why) => {
                self.unpictured = Some(Unpictured::Failed);
                out.say = Some(words::no_pointer_picture(why));
            }
        }
        out
    }
}
