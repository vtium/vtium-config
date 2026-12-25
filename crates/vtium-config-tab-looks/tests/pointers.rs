//! The card of a highlighted pointer theme: the box under its facts where
//! the picture of its pointers goes, the step that asks the font helper
//! for that picture, and the line under the box, at 100×30 and 80×25 on
//! the screen map's machine and the large one. Where this terminal shows
//! no pictures, the box names the theme's pointers in words, with color
//! and without.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet: the highlighted pointer theme's preview card.

mod common;

use common::{SIZES, go_to, machines, rows_of, screen};
use vtium_config_core::preview::{Facts, Previewed, Show, kitty::Placement, pointers};
use vtium_config_core::specimen::Picture;
use vtium_config_core::specimen::pointers::{Card, Got, SHAPES};
use vtium_config_core::ui::{Effect, Live, Shared};
use vtium_config_tab_looks::Looks;
use vtium_config_tab_looks::list::Item;
use vtium_config_tab_looks::words;
use vtium_config_widgets::tab::Tab;
use vtium_term::PointerShape;

/// The row under the preview's box, past the rule.
fn under_box(rows: &[String]) -> String {
    let at = rows
        .iter()
        .rposition(|r| r.contains("└─"))
        .unwrap_or_else(|| panic!("the preview's box:\n{}", rows.join("\n")));
    rows.get(at + 1)
        .and_then(|r| r.rsplit_once('│'))
        .map_or_else(String::new, |(_, c)| c.trim().to_owned())
}

/// The tab on the first pointer theme of `shared`, drawn at `w`×`h`, and
/// its preview.
fn on_pointer<'a>(tab: &mut Looks, shared: &'a Shared, w: u16, h: u16) -> Previewed<'a> {
    screen(tab, shared, w, h, true);
    go_to(tab, shared, |i| matches!(i, Item::Pointer(_)));
    screen(tab, shared, w, h, true);
    tab.preview(shared).expect("a pointer theme's preview")
}

/// The highlighted pointer theme's card asks the font helper for its
/// pointers at the console's pointer size, in the box under its facts;
/// the card that comes shows at the box's top left, and the line under
/// the box names the shapes and the one vtium draws its own picture for.
#[test]
fn a_pointer_theme_s_card_asks_for_its_pointers_and_shows_them_under_its_facts() {
    for (machine, build) in machines() {
        for (w, h) in SIZES {
            let mut shared = build();
            shared.console.live = Live::NotVtium;
            shared.console.graphics = true;
            let mut tab = Looks::new(true);
            let mut pictures = std::mem::take(&mut shared.pictures);
            let previewed = on_pointer(&mut tab, &shared, w, h);
            let theme = shared
                .found
                .pointers
                .first()
                .expect("a pointer theme")
                .path
                .clone();
            let size = pointers::size(&shared, shared.machine.dpi, &theme);
            let facts = Facts::of(
                &shared.machine,
                (usize::from(w), usize::from(h)),
                None,
                true,
                None,
            );
            let place = previewed.place.expect("room for the card");
            let preview = previewed.on(&shared, &facts);
            let asked = pictures.ask(&preview, place);
            assert_eq!(
                asked.effects,
                [Effect::Pointers {
                    theme: theme.clone(),
                    size,
                    max: place.max(None),
                }],
                "{machine} at {w}×{h}"
            );
            // asked once: the same card is not asked for again
            assert!(pictures.ask(&preview, place).effects.is_empty());
            let picture = Picture {
                width: 40,
                height: 20,
                rgba: vec![0; 40 * 20 * 4],
            };
            let shapes: Vec<(PointerShape, Got)> = SHAPES
                .iter()
                .map(|&(s, _)| {
                    (
                        s,
                        if s == PointerShape::Pointer {
                            Got::Missing
                        } else {
                            Got::Drawn
                        },
                    )
                })
                .collect();
            // the caption the card shows under the picture of these shapes
            let want = vtium_config_core::preview::words::pointers_caption(Some(&shapes)).line;
            let came = pictures.pointered(
                &preview,
                place,
                theme.clone(),
                size,
                Ok(Card {
                    picture: picture.clone(),
                    shapes,
                }),
            );
            assert_eq!(
                came.show,
                Some(Show {
                    at: place.at(),
                    placement: Placement::Frame(place.width, place.height),
                    picture
                }),
                "{machine} at {w}×{h}"
            );
            let mut smaller = place;
            smaller.width -= 1;
            assert!(
                !pictures.ask(&preview, smaller).effects.is_empty(),
                "resize the card"
            );
            pictures.line = preview.line(&pictures);
            shared.pictures = pictures;
            let rows = rows_of(&screen(&tab, &shared, w, h, true));
            let text = rows.join("\n");
            assert!(
                text.contains(&words::pointers_title(size)),
                "{machine} at {w}×{h}:\n{text}"
            );
            let line = under_box(&rows);
            assert!(
                want.starts_with(line.trim_end_matches('…')) && line.len() > 30,
                "{machine} at {w}×{h}: {line:?}"
            );
        }
    }
}

/// Where this terminal shows no pictures, nothing is asked of the font
/// helper, and the box names each of the theme's five pointers and where
/// the console shows it, with color and without.
#[test]
fn where_no_picture_shows_the_card_names_the_pointers_in_words() {
    for (machine, build) in machines() {
        for (w, h) in SIZES {
            for color in [true, false] {
                let mut shared = build();
                shared.console.live = Live::NotVtium;
                shared.console.graphics = false;
                let mut tab = Looks::new(color);
                let mut pictures = std::mem::take(&mut shared.pictures);
                let previewed = on_pointer(&mut tab, &shared, w, h);
                let facts = Facts::of(
                    &shared.machine,
                    (usize::from(w), usize::from(h)),
                    None,
                    color,
                    None,
                );
                let place = previewed.place.expect("room for the card");
                let preview = previewed.on(&shared, &facts);
                assert!(pictures.ask(&preview, place).effects.is_empty());
                pictures.line = preview.line(&pictures);
                shared.pictures = pictures;
                let rows = rows_of(&screen(&tab, &shared, w, h, color));
                let text = rows.join("\n");
                for (_, word) in SHAPES {
                    assert!(
                        rows.iter().any(|r| r.contains(&format!("│ {word:<8}"))),
                        "{machine} at {w}×{h}, {word}:\n{text}"
                    );
                }
                assert!(
                    text.contains(words::POINTER_SHAPES[2]),
                    "{machine} at {w}×{h}:\n{text}"
                );
                let line = under_box(&rows);
                assert!(
                    vtium_config_core::preview::words::POINTERS_IN_WORDS
                        .starts_with(line.trim_end_matches('…'))
                        && line.len() > 30,
                    "{machine} at {w}×{h}: {line:?}"
                );
            }
        }
    }
}

/// The same notice covers fonts and pointers. A terminal that shows
/// pointers in words still has all it needs.
#[test]
fn pointer_cards_give_the_reason_once_only_where_pictures_show() {
    for (_, build) in machines() {
        for (w, h) in SIZES {
            for graphics in [true, false] {
                let mut shared = build();
                shared.console.live = Live::NotVtium;
                shared.console.graphics = graphics;
                let mut tab = Looks::new(true);
                let mut pictures = std::mem::take(&mut shared.pictures);
                let previewed = on_pointer(&mut tab, &shared, w, h);
                let facts = Facts::of(
                    &shared.machine,
                    (usize::from(w), usize::from(h)),
                    None,
                    true,
                    None,
                );
                let place = previewed.place.expect("room for the card");
                let preview = previewed.on(&shared, &facts);
                let why = vtium_config_core::words::NEWER_VTIUM;
                pictures.unavailable(why.into());
                let first = pictures.ask(&preview, place);
                assert_eq!(first.say.as_deref(), graphics.then_some(why));
                assert!(first.effects.is_empty());
                let caption = preview.line(&pictures).expect("a caption");
                if graphics {
                    assert_eq!(caption, vtium_config_core::preview::words::unavailable(why));
                } else {
                    assert_eq!(
                        caption.line,
                        vtium_config_core::preview::words::POINTERS_IN_WORDS
                    );
                }
                pictures.hide();
                let second = pictures.ask(&preview, place);
                assert!(second.say.is_none() && second.effects.is_empty());
                if graphics {
                    pictures.line = preview.line(&pictures);
                    shared.pictures = pictures;
                    let rows = rows_of(&screen(&tab, &shared, w, h, true));
                    assert_eq!(under_box(&rows), caption.line);
                }
            }
        }
    }
}
