//! The first card compares terminal characters or shows the selected
//! font property. A writing system can add a sentence beside it. The
//! terminal sample can show several sentence cards when Latin is absent.
//!
//! Which scripts get a card comes from the font helper's description of
//! the font's first face, which the fonts found already hold, so moving
//! the highlight reads no font file. Each card is a bordered box with the
//! script's name as its title. Its picture, the sentence drawn in the
//! font, comes with the sample characters' picture from the same ask of
//! the font helper, so a font's cards are drawn once each time the
//! highlight lands on it. The Braille card's picture draws each braille
//! cell from where the open document has the console take Braille, its
//! `glyph-source-braille`: the font's glyph, or vtium's own dots. Where
//! the cards do not all fit, the last card's bottom border says how many
//! more scripts the font covers. Where this terminal shows no pictures, a
//! card shows its sentences as text, as many whole sentences as its rows
//! hold.
//!
//! References:
//! - ADR-1201 D4, its note of 2026-11-29: the script cards, their order, the count of those left out, and the text where no picture shows.
//! - ADR-1206 D10: designed for 100×30, and still usable at 80×25, where the region holds the sample characters card and the count.

use std::path::Path;

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::widgets::Widget;
use ratatui_widgets::block::Block;
use ratatui_widgets::borders::Borders;
use vtium_config_core::found::fonts::Filter;
use vtium_config_core::preview::{Card, Place, cards};
use vtium_config_core::ui::Shared;
use vtium_config_widgets::canvas;
use vtium_config_widgets::roles::Role;
use vtium_script_samples::Sample;

use crate::words;

/// The narrowest the sample characters card gets beside script cards, in
/// columns with its border.
pub const EVERYDAY_MIN: u16 = 30;

/// A script card's width, in columns with its border.
pub const CARD_WIDTH: u16 = 24;

/// Where the region's cards go: the sample characters card, each script
/// card that fits with its sentence, and how many more scripts the font
/// covers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cards {
    pub everyday: Rect,
    pub cards: Vec<(Rect, &'static Sample)>,
    pub more: usize,
}

/// Where no branch names a property, prefer a distinctive symbol
/// group or an additional script. The built-in face is a bitmap.
pub(super) fn specialty(shared: &Shared, font: &str) -> (Option<Filter>, Option<Filter>) {
    let Some(file) = shared.found.fonts.file(Path::new(font)) else {
        return (None, Some(Filter::Bitmap));
    };
    let groups = Filter::groups(file);
    let writing = groups
        .iter()
        .copied()
        .find(|g| matches!(g,Filter::Script(name) if *name != "Latin") || *g == Filter::Other);
    let feature = groups
        .iter()
        .copied()
        .find(|g| matches!(g, Filter::Group(_) | Filter::Legacy))
        .or_else(|| groups.first().copied());
    (writing, feature.or(Some(Filter::Other)))
}

/// The sentences of the scripts the font at `font`, a file's path, covers
/// beyond the everyday ones, in its first face's order; none for a font
/// the font helper has not described, and for a font set or a built-in
/// font, which the description does not cover.
pub fn samples(shared: &Shared, font: &str) -> Vec<&'static Sample> {
    shared
        .found
        .fonts
        .file(Path::new(font))
        .and_then(|f| f.faces().first())
        .map(|face| cards::samples(&face.scripts))
        .unwrap_or_default()
}

/// The cards of `samples` laid out in `region`: as many script cards of
/// [`CARD_WIDTH`] as leave the sample characters card [`EVERYDAY_MIN`]
/// columns, and the sample characters card in the rest.
pub fn lay_out(region: Rect, samples: &[&'static Sample]) -> Cards {
    let fit =
        usize::from(region.width.saturating_sub(EVERYDAY_MIN) / CARD_WIDTH).min(samples.len());
    let taken = u16::try_from(fit)
        .unwrap_or(u16::MAX)
        .saturating_mul(CARD_WIDTH);
    let everyday = Rect {
        width: region.width.saturating_sub(taken),
        ..region
    };
    let cards = samples
        .iter()
        .take(fit)
        .zip(0u16..)
        .map(|(sample, n)| {
            let x = everyday
                .right()
                .saturating_add(n.saturating_mul(CARD_WIDTH));
            (Rect::new(x, region.y, CARD_WIDTH, region.height), *sample)
        })
        .collect();
    Cards {
        everyday,
        cards,
        more: samples.len().saturating_sub(fit),
    }
}

/// The inside of `rect`'s border.
pub fn inner(rect: Rect) -> Rect {
    Rect::new(
        rect.x.saturating_add(1),
        rect.y.saturating_add(1),
        rect.width.saturating_sub(2),
        rect.height.saturating_sub(2),
    )
}

/// The script cards of `laid` as the pictures place them, each picture
/// inside its card's border.
pub fn placed(laid: &Cards) -> Vec<Card> {
    laid.cards
        .iter()
        .map(|(rect, sample)| {
            let inner = inner(*rect);
            Card {
                script: sample.script,
                sentences: sample.sentences,
                after: sample.after,
                place: Place::new(inner.x, inner.y, inner.width, inner.height),
            }
        })
        .collect()
}

/// Draws `laid`'s boxes into `buf`: the sample characters card titled
/// `title`, then each script card titled with its script's name, with its
/// sentences as text where `text`, since no picture will show: one after
/// another, as many whole sentences as the card's rows hold, and on the
/// Braille card the patterns in the rows its sentence leaves. The last
/// card's bottom border counts the scripts left out.
pub fn draw(laid: &Cards, title: &str, text: bool, buf: &mut Buffer, color: bool) {
    let border = Role::Row.style(color).cell();
    let boxed = |rect: Rect, title: &str, buf: &mut Buffer| {
        Block::new()
            .borders(Borders::ALL)
            .border_style(border)
            .title(format!(" {title} "))
            .render(rect, buf);
    };
    boxed(laid.everyday, title, buf);
    for (rect, sample) in &laid.cards {
        boxed(*rect, sample.script, buf);
        if text {
            let inside = inner(*rect);
            let (cols, rows) = (usize::from(inside.width), usize::from(inside.height));
            let lines = cards::card_lines(sample.sentences, sample.after, (cols, rows), |t| {
                canvas::wrap(t, cols, usize::MAX)
            });
            for (line, y) in lines.iter().zip(inside.y..inside.bottom()) {
                buf.set_stringn(
                    inside.x,
                    y,
                    canvas::printable(line),
                    usize::from(inside.width),
                    Role::Row.style(color).cell(),
                );
            }
        }
    }
    if laid.more > 0 {
        let last = laid.cards.last().map_or(laid.everyday, |(r, _)| *r);
        let label = format!(" {} ", words::more_scripts(laid.more));
        let width = u16::try_from(canvas::width(&label)).unwrap_or(u16::MAX);
        if width.saturating_add(2) <= last.width && last.height > 0 {
            buf.set_stringn(
                last.right().saturating_sub(width).saturating_sub(1),
                last.bottom().saturating_sub(1),
                label,
                usize::from(width),
                border,
            );
        }
    }
}

#[cfg(test)]
#[expect(clippy::indexing_slicing, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    fn samples(names: &[&str]) -> Vec<&'static Sample> {
        names
            .iter()
            .filter_map(|n| vtium_script_samples::of(n))
            .collect()
    }

    // at 100×30 the region is 61 columns: the sample characters card and
    // one script card, and a count of the rest
    #[test]
    fn at_100_columns_one_script_card_fits_beside_the_sample_characters() {
        let laid = lay_out(
            Rect::new(0, 18, 61, 10),
            &samples(&["Ethiopic", "Han", "Hangul"]),
        );
        assert_eq!(laid.everyday, Rect::new(0, 18, 37, 10));
        assert_eq!(laid.cards.len(), 1);
        assert_eq!(laid.cards[0].0, Rect::new(37, 18, 24, 10));
        assert_eq!(laid.cards[0].1.script, "Ethiopic");
        assert_eq!(laid.more, 2);
    }

    // at 80×25 the region is 49 columns: the sample characters card
    // alone, and the count
    #[test]
    fn at_80_columns_the_sample_characters_card_and_the_count() {
        let laid = lay_out(Rect::new(0, 15, 49, 8), &samples(&["Ethiopic"]));
        assert_eq!(laid.everyday, Rect::new(0, 15, 49, 8));
        assert!(laid.cards.is_empty());
        assert_eq!(laid.more, 1);
    }

    // a wide screen lines up as many cards as fit
    #[test]
    fn a_wide_region_lines_up_as_many_cards_as_fit() {
        let laid = lay_out(
            Rect::new(0, 0, 117, 13),
            &samples(&["Arabic", "Hebrew", "Han", "Hangul", "Thai"]),
        );
        assert_eq!(laid.cards.len(), 3);
        assert_eq!(laid.everyday.width, 117 - 3 * CARD_WIDTH);
        assert_eq!(laid.more, 2);
        let right = laid.cards.last().map(|(r, _)| r.right());
        assert_eq!(right, Some(117));
    }

    #[test]
    fn a_font_of_the_everyday_scripts_alone_gets_one_card() {
        let laid = lay_out(Rect::new(0, 0, 117, 13), &[]);
        assert_eq!(laid.everyday, Rect::new(0, 0, 117, 13));
        assert!(laid.cards.is_empty());
        assert_eq!(laid.more, 0);
    }
}
