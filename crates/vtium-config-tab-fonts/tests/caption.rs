//! The line beside the Fonts tab's preview, as the shell keeps it from
//! the preview: the tab draws it in the facts pane after the facts and a
//! blank row, wrapped to the pane, and F1 opens its full text after the
//! facts, at 100×30 and 80×25 on the screen map's machine and the large
//! one.
//!
//! References:
//! - ADR-1201 D4: the line beside the picture of the console.

mod common;

use common::{SIZES, machines, rows_of, screen};
use vtium_config_core::ui::{Action, Shared};
use vtium_config_tab_fonts::Fonts;
use vtium_config_widgets::tab::Tab;

/// Highlights the font whose file name is `name`, through Find.
fn go_to(tab: &mut Fonts, shared: &Shared, name: &str) {
    screen(tab, shared, 100, 30, true);
    let Some(at) = tab
        .find_items(shared)
        .into_iter()
        .find(|i| i.name == name)
        .map(|i| i.index)
    else {
        panic!("no font {name}");
    };
    assert!(
        tab.update(shared, Action::item("enter.typing.find", at))
            .is_empty()
    );
}

/// The line beside the preview, as the shell keeps it, on the facts pane
/// after the facts and a blank row, wrapped to the pane, as the catalog's
/// Fonts screens draw it; F1 opens its full text after the facts.
///
/// References:
/// - ADR-1201 D4: the line beside the picture of the console.
#[test]
fn the_line_beside_the_preview_follows_the_facts_and_f1_opens_it_whole() {
    const LINE: &str = "Caption at 11 pt: 9×20 px character cells, 213×54 characters; it can display 40 of the 51 characters.";
    const MORE: &str = "The whole caption, with what grey and a box mean.";
    for (machine, build) in machines() {
        for (w, h) in SIZES {
            let mut shared = build();
            let mut tab = Fonts::new(true);
            screen(&tab, &shared, w, h, true);
            let font = tab
                .find_items(&shared)
                .into_iter()
                .find(|i| i.name.ends_with(".ttf"))
                .expect("a .ttf");
            go_to(&mut tab, &shared, &font.name);
            screen(&tab, &shared, w, h, true);
            shared.pictures.line = Some(vtium_config_core::ui::Message {
                line: LINE.to_owned(),
                more: Some(MORE.to_owned()),
            });
            let rows = rows_of(&screen(&tab, &shared, w, h, true));
            // the facts pane: each row after the rule
            let pane: Vec<&str> = rows
                .iter()
                .map(|r| r.rsplit_once('│').map_or("", |(_, p)| p).trim())
                .collect();
            let first = pane
                .iter()
                .position(|p| p.starts_with("Caption at 11 pt"))
                .unwrap_or_else(|| {
                    panic!(
                        "{machine} at {w}×{h}: no caption in the facts\n{}",
                        rows.join("\n")
                    )
                });
            assert!(
                pane.get(first - 1).is_some_and(|p| p.is_empty()),
                "{machine} at {w}×{h}: a blank row before the caption"
            );
            assert!(
                pane.get(first - 2).is_some_and(|p| !p.is_empty()),
                "{machine} at {w}×{h}: the caption follows the facts"
            );
            // the caption's words, row by row in the pane, are the line's
            let words: Vec<&str> = pane
                .iter()
                .skip(first)
                .take_while(|p| !p.is_empty())
                .flat_map(|p| p.split_whitespace())
                .collect();
            assert_eq!(
                words,
                LINE.split_whitespace().collect::<Vec<_>>(),
                "{machine} at {w}×{h}"
            );
            let text = tab.full_text(&shared).expect("F1's text");
            assert!(text.contains("folder  /usr/"), "{text}");
            assert!(text.ends_with(MORE), "{machine} at {w}×{h}: {text}");
        }
    }
}
