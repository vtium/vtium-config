//! The line beside the Fonts tab's preview, as the shell keeps it from
//! the preview: the tab draws it in the facts pane after the facts and a
//! blank row, wrapped to the pane, and F1 opens its full text after the
//! facts, at 100×30 and 80×25 on the screen map's machine and the large
//! one. Where this terminal shows no pictures, the line is the font
//! helper's summary of the font, whose full text says how the font makes
//! its superscripts and subscripts. While the sample characters card
//! shows the detailed specimen, what grey and a box mean follow the line.
//!
//! References:
//! - ADR-1201 D4: the line beside the picture of the console.
//! - ADR-1202 D14: the caption of the line of superscripts and subscripts.

mod common;

use common::{SIZES, machines, rows_of, screen};
use vtium_config_core::preview::Facts;
use vtium_config_core::specimen::Summary;
use vtium_config_core::ui::{Action, Effect, Live, Shared};
use vtium_config_tab_fonts::Fonts;
use vtium_config_widgets::tab::Tab;
use vtium_font::Cell;
use vtium_font_helper::made::Made;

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
            let mut tab = Fonts::by_file_type(true);
            screen(&tab, &shared, w, h, true);
            let font = tab
                .find_items(&shared)
                .into_iter()
                .find(|i| i.name.ends_with(".ttf") && !i.name.starts_with("Mine"))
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
            assert!(text.contains("folder   /usr/"), "{text}");
            assert!(text.ends_with(MORE), "{machine} at {w}×{h}: {text}");
        }
    }
}

/// The facts pane's text from the row that starts with `first` on, to
/// the pane's end, read as one run of words.
fn pane_from(rows: &[String], first: &str) -> String {
    let pane: Vec<&str> = rows
        .iter()
        .map(|r| r.rsplit_once('│').map_or("", |(_, p)| p).trim())
        .collect();
    let at = pane
        .iter()
        .position(|p| p.starts_with(first))
        .unwrap_or(pane.len());
    pane.iter()
        .skip(at)
        .take_while(|p| !p.starts_with('─'))
        .flat_map(|p| p.split_whitespace())
        .collect::<Vec<_>>()
        .join(" ")
}

/// While the sample characters card shows the detailed specimen, which
/// draws a character of the built-in font in grey and a missing one as a
/// box, the facts pane says what grey and a box mean after the line
/// beside it, as F1's full text does; where this terminal shows no
/// pictures, nothing is grey, and it says nothing of them.
///
/// References:
/// - ADR-1201 D4: the detailed specimen shows which characters the font has.
#[test]
fn the_sample_characters_card_says_what_grey_and_a_box_mean() {
    use vtium_config_core::preview::words::DETAIL_MARKS;
    for (machine, build) in machines() {
        for (w, h) in SIZES {
            for graphics in [true, false] {
                let mut shared = build();
                shared.console.graphics = graphics;
                shared.console.live = Live::NotVtium;
                let mut tab = Fonts::by_file_type(true);
                screen(&tab, &shared, w, h, true);
                let font = tab
                    .find_items(&shared)
                    .into_iter()
                    .find(|i| i.name.ends_with(".ttf") && !i.name.starts_with("Mine"))
                    .expect("a .ttf");
                go_to(&mut tab, &shared, &font.name);
                screen(&tab, &shared, w, h, true);
                let grid = (usize::from(w), usize::from(h));
                let facts = Facts::of(&shared.machine, grid, Some((8, 16)), true, None);
                let mut pictures = std::mem::take(&mut shared.pictures);
                let previewed = tab.preview(&shared).expect("a preview");
                let preview = previewed.on(&shared, &facts);
                let place = previewed.place.expect("room for the preview");
                pictures.ask(&preview, place);
                pictures.line = preview.line(&pictures);
                shared.pictures = pictures;
                let line = shared.pictures.line.clone().expect("a line").line;
                let rows = rows_of(&screen(&tab, &shared, w, h, true));
                let start: String = line.chars().take(12).collect();
                let text = pane_from(&rows, &start);
                let what = format!("{machine} at {w}×{h}, pictures {graphics}");
                // a word wider than the pane breaks across rows, so the
                // text is compared without its spaces
                let words = |t: &str| t.split_whitespace().collect::<String>();
                let text = words(&text);
                assert!(text.starts_with(&words(&line)), "{what}: {text}");
                if graphics {
                    // the marks follow as far as the pane's rows reach: at
                    // 80×25 the facts, wrapped in the pane, leave too few
                    let whole = words(&format!("{line} {DETAIL_MARKS}"));
                    if w >= 100 {
                        assert_eq!(text, whole, "{what}");
                    } else {
                        assert!(whole.starts_with(&text), "{what}: {text}");
                    }
                } else {
                    assert!(!text.contains("grey"), "{what}: {text}");
                }
            }
        }
    }
}

/// Runs the shell's steps for the tab's preview on a terminal of 100×30
/// that shows no pictures: the summary asked for, the font helper's
/// `summary` of the font, and the line beside the preview that follows.
fn summarized(tab: &Fonts, shared: &mut Shared, summary: Summary) {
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

// ADR-1202 D14: where this terminal shows no pictures, the line beside
// the Fonts tab's preview is the font helper's summary of the font at
// its size, and F1 opens its full text, which says how the font makes
// its superscripts and subscripts after what it covers; a font that draws
// none says nothing of them
// covers: sgr.script
#[test]
fn the_fonts_tab_s_caption_says_how_the_font_makes_superscripts() {
    let says = "Superscripts and subscripts come from this font's 8-pixel size, a smaller size in the same font file.";
    for script in [
        Some(Made::Height {
            height: 8,
            multiple: 1,
        }),
        None,
    ] {
        let mut shared = vtium_config_core::fixture::padnoir::shared();
        shared.console.live = Live::NotVtium;
        shared.console.graphics = false;
        let mut tab = Fonts::by_file_type(true);
        go_to(&mut tab, &shared, "DejaVuSansMono.ttf");
        screen(&tab, &shared, 100, 30, true);
        let summary = Summary {
            cell: Cell {
                width: 8,
                height: 16,
            },
            grid: Some((240, 67)),
            covered: 40,
            of: 51,
            script: script.clone(),
        };
        summarized(&tab, &mut shared, summary);
        // the facts pane, its rows joined as the words run on
        let pane: Vec<String> = rows_of(&screen(&tab, &shared, 100, 30, true))
            .iter()
            .map(|r| r.rsplit_once('│').map_or("", |(_, p)| p).trim().to_owned())
            .collect();
        // the pane says what the font can show, and keeps the character
        // cell and the grid behind F1
        let joined = pane.join(" ");
        assert!(
            joined.contains("This terminal shows no pictures. The font can show 40 of the 51"),
            "{}",
            pane.join("\n")
        );
        assert!(!joined.contains("8×16"), "{}", pane.join("\n"));
        let text = tab.full_text(&shared).expect("F1's text");
        assert!(text.contains("8×16 pixels, 240×67 characters"), "{text}");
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
