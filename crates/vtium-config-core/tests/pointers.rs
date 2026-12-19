//! A pointer theme's preview card on the screen map's machine and the
//! large one, at 100×30 and 80×25: the size its pointers are asked at, the
//! one step that asks the font helper for them, a card that comes after
//! the highlight moved on, the line beside the card, and the card going
//! once something else is previewed.
#![cfg(feature = "fixture")]

use std::path::Path;

use vtium_config_core::document::{Change, Edit};
use vtium_config_core::fixture::{large, padnoir};
use vtium_config_core::preview::{Facts, Pictures, Place, Preview, Source, pointers};
use vtium_config_core::specimen::Picture;
use vtium_config_core::specimen::pointers::{Card, Got, SHAPES};
use vtium_config_core::ui::{Effect, Live, Shared};
use vtium_term::PointerShape;

const SIZES: [(usize, usize); 2] = [(100, 30), (80, 25)];

const SVG: &str = "/usr/share/vtium/pointers.svg";
const FOLDER: &str = "/usr/share/icons/Adwaita";

fn facts(grid: (usize, usize)) -> Facts {
    Facts {
        grid,
        cell_px: Some((10, 20)),
        dpi: 96,
        locale: String::new(),
        color: true,
        display: Some((1920, 1080)),
        text_area: None,
        head: None,
    }
}

fn place((cols, rows): (usize, usize)) -> Place {
    let side = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
    Place::new(36, 11, side(cols - 38), side(rows - 15))
}

/// The fixture `shared` in a terminal that is not a vtium console, which
/// shows pictures where `graphics` holds, with `pointer-size = 24` set.
fn on(mut shared: Shared, graphics: bool) -> Shared {
    shared.console.live = Live::NotVtium;
    shared.console.graphics = graphics;
    let text = format!("pointer-size = 24\n{}", shared.document().text());
    shared
        .change(Change::new("pointer-size", Edit::Text(text)))
        .expect("the change");
    shared
}

fn card(missing: PointerShape) -> Card {
    Card {
        picture: Picture {
            width: 8,
            height: 8,
            rgba: vec![0; 8 * 8 * 4],
        },
        shapes: SHAPES
            .iter()
            .map(|&(s, _)| {
                (
                    s,
                    if s == missing {
                        Got::Missing
                    } else {
                        Got::Drawn
                    },
                )
            })
            .collect(),
    }
}

/// A cursor theme's pointers are asked at the `pointer-size` the document
/// sets, and an SVG file's a character cell tall, 16 pixels at 12 pt and
/// 96 dpi, which `pointer-size` does not change; each is asked once, in
/// the pixels the place holds.
#[test]
fn a_pointer_theme_s_card_is_asked_once_at_the_console_s_pointer_size() {
    for build in [padnoir::shared, large::shared] {
        let shared = on(build(), true);
        for grid in SIZES {
            let facts = facts(grid);
            for (theme, size) in [(FOLDER, 24), (SVG, 16)] {
                let theme = Path::new(theme);
                assert_eq!(pointers::size(&shared, 96, theme), size);
                let preview = Preview::of(&shared, &facts, Source::Pointers { theme });
                let mut pictures = Pictures::default();
                let asked = pictures.ask(&preview, place(grid));
                assert_eq!(
                    asked.effects,
                    [Effect::Pointers {
                        theme: theme.to_owned(),
                        size,
                        max: place(grid).max(Some((10, 20))),
                    }],
                    "{theme:?} at {grid:?}"
                );
                assert!(pictures.ask(&preview, place(grid)).effects.is_empty());
            }
        }
    }
}

/// A card that comes after the highlight moved to another theme is not
/// shown, and the other theme's card is asked for next; the card that is
/// still wanted shows, and the line beside it names the shape the theme
/// lacks, which vtium draws its own picture for.
#[test]
fn a_late_card_is_dropped_and_the_line_names_what_vtium_draws_itself() {
    for build in [padnoir::shared, large::shared] {
        let shared = on(build(), true);
        for grid in SIZES {
            let facts = facts(grid);
            let (svg, folder) = (Path::new(SVG), Path::new(FOLDER));
            let first = Preview::of(&shared, &facts, Source::Pointers { theme: svg });
            let next = Preview::of(&shared, &facts, Source::Pointers { theme: folder });
            let mut pictures = Pictures::default();
            pictures.ask(&first, place(grid));
            // still drawing the first card: nothing more is asked yet
            assert!(pictures.ask(&next, place(grid)).effects.is_empty());
            let late = pictures.pointered(
                &next,
                place(grid),
                svg.to_owned(),
                16,
                Ok(card(PointerShape::Wait)),
            );
            assert!(late.show.is_none(), "{grid:?}");
            assert!(matches!(
                pictures.ask(&next, place(grid)).effects.as_slice(),
                [Effect::Pointers { theme, size: 24, .. }] if theme == folder
            ));
            let came = pictures.pointered(
                &next,
                place(grid),
                folder.to_owned(),
                24,
                Ok(card(PointerShape::Wait)),
            );
            assert!(came.show.is_some(), "{grid:?}");
            let line = next.line(&pictures).expect("a line");
            // The same grid can cover a different number of pixels.
            let larger = Facts {
                cell_px: Some((12, 26)),
                ..facts.clone()
            };
            let changed = Preview::of(&shared, &larger, Source::Pointers { theme: folder });
            assert!(!pictures.ask(&changed, place(grid)).effects.is_empty());
            // the theme draws every shape but wait, which vtium draws itself
            let shapes = SHAPES.map(|(shape, _)| {
                let got = if shape == PointerShape::Wait {
                    Got::Missing
                } else {
                    Got::Drawn
                };
                (shape, got)
            });
            assert_eq!(
                line.line,
                vtium_config_core::preview::words::pointers_caption(24, Some(&shapes)).line
            );
        }
    }
}

/// Once a color scheme, which previews nothing, is highlighted after a
/// pointer theme, the card on the screen is deleted; and where this
/// terminal shows no pictures, nothing is asked of the font helper and
/// the line says the box names the pointers.
#[test]
fn the_card_goes_with_the_highlight_and_needs_no_font_helper_without_pictures() {
    for build in [padnoir::shared, large::shared] {
        for grid in SIZES {
            let shared = on(build(), true);
            let facts = facts(grid);
            let theme = Path::new(SVG);
            let preview = Preview::of(&shared, &facts, Source::Pointers { theme });
            let mut pictures = Pictures::default();
            pictures.ask(&preview, place(grid));
            let came = pictures.pointered(
                &preview,
                place(grid),
                theme.to_owned(),
                16,
                Ok(card(PointerShape::Text)),
            );
            assert!(came.show.is_some());
            let nothing = Preview::of(&shared, &facts, Source::Nothing);
            assert!(pictures.ask(&nothing, place(grid)).delete, "{grid:?}");

            let shared = on(build(), false);
            let preview = Preview::of(&shared, &facts, Source::Pointers { theme });
            let mut pictures = Pictures::default();
            assert!(pictures.ask(&preview, place(grid)).effects.is_empty());
            assert_eq!(
                preview.line(&pictures).map(|m| m.line).as_deref(),
                Some(vtium_config_core::preview::words::POINTERS_IN_WORDS)
            );
        }
    }
}
