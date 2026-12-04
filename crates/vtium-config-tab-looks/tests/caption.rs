//! The line beside the Looks tab's preview, as the shell keeps it from
//! the preview: the tab draws it on the row under the preview's box, on a
//! look and on a font set, and F1 opens its full text after the card or
//! the facts, at 100×30 and 80×25 on the screen map's machine and the
//! large one. Where this terminal shows no pictures, the line is the font
//! helper's summary of the look's font set at its size, whose full text
//! says how the font makes its superscripts and subscripts.
//!
//! References:
//! - ADR-1201 D4: the line beside the picture of the console.
//! - ADR-1202 D14: the caption of the line of superscripts and subscripts.

mod common;

use common::{SIZES, go_to, machines, rows_of, screen};
use vtium_config_core::preview::Facts;
use vtium_config_core::specimen::Summary;
use vtium_config_core::ui::{Effect, Live, Shared};
use vtium_config_tab_looks::Looks;
use vtium_config_tab_looks::list::Item;
use vtium_config_tab_looks::words;
use vtium_config_widgets::tab::Tab;
use vtium_font::Cell;
use vtium_font_helper::made::Made;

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
                (|i: &Item| matches!(i, Item::Look(n) if vtium_config_tab_looks::list::builtin(n).is_none()))
                    as fn(&Item) -> bool,
                |i: &Item| matches!(i, Item::FontSet(_)),
            ] {
                let mut shared = build();
                let mut tab = Looks::new(true);
                screen(&tab, &shared, w, h, true);
                go_to(&mut tab, &shared, pick);
                let rows = rows_of(&screen(&tab, &shared, w, h, true));
                if pick(&Item::Look(String::new())) {
                    assert_eq!(under_box(&rows), words::SIZE_APPLIES);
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

/// Runs the shell's steps for the tab's preview on a terminal of 100×30
/// that shows no pictures: the summary asked for, the font helper's
/// `summary` of the font set at the look's size, and the line beside the
/// preview that follows.
fn summarized(tab: &Looks, shared: &mut Shared, summary: Summary) {
    let facts = Facts::of(&shared.machine, (100, 30), None, true, None);
    let mut pictures = std::mem::take(&mut shared.pictures);
    let previewed = tab.preview(shared).expect("a preview");
    let preview = previewed.on(shared, &facts);
    let place = previewed.place.expect("room for the preview");
    let answer = pictures.ask(&preview, place);
    let Some(Effect::Summary { font, height }) = answer.effects.first() else {
        panic!("the preview asks for the summary: {answer:?}");
    };
    pictures.summarized(font.clone(), *height, Ok(summary));
    pictures.line = preview.line(&pictures);
    shared.pictures = pictures;
}

// ADR-1202 D14: where this terminal shows no pictures, the line under
// the Looks tab's preview of a look is the font helper's summary of its
// font set at the look's size, and F1 opens its full text after the
// card, which says how the font makes its superscripts and subscripts; a
// font set that draws none says nothing of them
// covers: sgr.script
#[test]
fn the_looks_tab_s_caption_says_how_the_font_makes_superscripts() {
    let says = "Superscripts and subscripts are this font's own characters, scaled to two thirds of their size.";
    for script in [Some(Made::Scaled), None] {
        let mut shared = vtium_config_core::fixture::padnoir::shared();
        shared.console.live = Live::NotVtium;
        shared.console.graphics = false;
        let mut tab = Looks::new(true);
        screen(&tab, &shared, 100, 30, true);
        go_to(
            &mut tab,
            &shared,
            |i| matches!(i, Item::Look(n) if vtium_config_tab_looks::list::builtin(n).is_none()),
        );
        screen(&tab, &shared, 100, 30, true);
        let summary = Summary {
            cell: Cell {
                width: 10,
                height: 22,
            },
            grid: Some((192, 49)),
            covered: 40,
            of: 51,
            script: script.clone(),
        };
        summarized(&tab, &mut shared, summary);
        let rows = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
        assert!(
            rows.contains("This terminal shows no pictures: 10×22 px"),
            "{rows}"
        );
        let text = tab.full_text(&shared).expect("F1's text");
        let covers = text.find("40 of the 51").expect("what the font covers");
        match script {
            Some(_) => {
                let at = text.find(says).unwrap_or_else(|| panic!("{text}"));
                assert!(covers < at, "{text}");
            }
            None => assert!(!text.contains("Superscripts"), "{text}"),
        }
    }
}
