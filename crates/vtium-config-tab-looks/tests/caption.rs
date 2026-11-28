//! The line beside the Looks tab's preview, as the shell keeps it from
//! the preview: the tab draws it on the row under the preview's box, on a
//! look and on a font set, and F1 opens its full text after the card or
//! the facts, at 100×30 and 80×25 on the screen map's machine and the
//! large one.
//!
//! References:
//! - ADR-1201 D4: the line beside the picture of the console.

mod common;

use common::{SIZES, go_to, machines, rows_of, screen};
use vtium_config_tab_looks::Looks;
use vtium_config_tab_looks::list::Item;
use vtium_config_widgets::tab::Tab;

/// The line beside the preview, as the shell keeps it, on the row under
/// the preview's box, as the catalog's Looks screens draw it, cut to the
/// row with `…`, on a look and on a font set; F1 opens its full text
/// after the card or the facts. With no line, a look's row says when a
/// size applies.
///
/// References:
/// - ADR-1201 D4: the line beside the picture of the console.
#[test]
fn the_line_beside_the_preview_stands_under_its_box_and_f1_opens_it_whole() {
    const LINE: &str = "The console draws this in its current font; a size takes effect when vtium starts again, as the long line of a narrow screen says.";
    const MORE: &str = "The whole caption, with the size and the display.";
    let under_box = |rows: &[String]| -> String {
        let at = rows
            .iter()
            .rposition(|r| r.contains("└─"))
            .expect("the preview's box");
        rows.get(at + 1)
            .and_then(|r| r.rsplit_once('│'))
            .map_or_else(String::new, |(_, c)| c.trim().to_owned())
    };
    for (machine, build) in machines() {
        for (w, h) in SIZES {
            for pick in [
                (|i: &Item| matches!(i, Item::Look(_))) as fn(&Item) -> bool,
                |i: &Item| matches!(i, Item::FontSet(_)),
            ] {
                let mut shared = build();
                let mut tab = Looks::new(true);
                screen(&tab, &shared, w, h, true);
                go_to(&mut tab, &shared, pick);
                let rows = rows_of(&screen(&tab, &shared, w, h, true));
                if pick(&Item::Look(String::new())) {
                    assert_eq!(under_box(&rows), "A size applies when vtium starts again.");
                }
                shared.pictures.line = Some(vtium_config_core::ui::Message {
                    line: LINE.to_owned(),
                    more: Some(MORE.to_owned()),
                });
                let rows = rows_of(&screen(&tab, &shared, w, h, true));
                let caption = under_box(&rows);
                let shown = caption.trim_end_matches('…');
                assert!(
                    caption.ends_with('…') && LINE.starts_with(shown) && shown.len() > 40,
                    "{machine} at {w}×{h}: {caption:?}\n{}",
                    rows.join("\n")
                );
                let text = tab.full_text(&shared).expect("F1's text");
                assert!(text.ends_with(MORE), "{machine} at {w}×{h}: {text}");
            }
        }
    }
}
