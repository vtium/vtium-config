//! For fonts that cover Latin, the terminal sample stands alone.
//! Selecting a writing system in either grouping order changes the
//! sample to that script. A font that covers only other scripts
//! shows a card for each of them after the sample characters. At 80×25
//! the region holds the sample characters card and the count of the
//! scripts left out, and at 100×30 as many cards as fit. Each card's
//! picture goes inside its card, and the sample characters' picture
//! inside the first card. Where this terminal shows no pictures, a card
//! shows its sentence as text.
//!
//! The screen map's DejaVu Sans Mono covers Latin, Greek and Cyrillic, as
//! the font helper describes it; a test that needs other scripts describes
//! the font again as covering those alone, as Noto Serif Ethiopic or a
//! CJK font would cover them.
//!
//! References:
//! - ADR-1201 D4, its note of 2026-11-29: the script cards.
//! - The UI spec's rules on every screen, rule 20 (docs/design-notes/vtium-config/ui-spec/every-screen.md): a screen shows what the person needs to decide.

mod common;

use std::path::PathBuf;

use common::screen;
use vtium_config_core::discover::Described;
use vtium_config_core::fixture;
use vtium_config_core::preview::{Card, Place};
use vtium_config_core::ui::{Action, Live, Shared};
use vtium_config_tab_fonts::{Fonts, words};
use vtium_config_widgets::tab::Tab;

const DEJAVU: &str = "/usr/share/fonts/TTF/DejaVuSansMono.ttf";

/// The screen map's shared state, with DejaVu Sans Mono described as
/// covering the scripts `only`, in place of its own.
fn covering(only: &[&'static str]) -> Shared {
    let mut shared = fixture::padnoir::shared();
    let Some(Described::Font(mut d)) = shared
        .found
        .fonts
        .file(std::path::Path::new(DEJAVU))
        .and_then(|f| f.described.clone())
    else {
        panic!("DejaVu Sans Mono is not described");
    };
    for face in &mut d.faces {
        face.scripts = only.to_vec();
    }
    shared
        .found
        .fonts
        .describe(vec![(PathBuf::from(DEJAVU), Described::Font(d))]);
    shared
}

/// A Fonts tab drawn at `w`×`h` on `shared`, with DejaVu Sans Mono
/// highlighted, and the screen's rows.
fn on_dejavu(shared: &Shared, w: u16, h: u16) -> (Fonts, Vec<String>) {
    let mut tab = Fonts::by_file_type(true);
    screen(&tab, shared, w, h, true);
    let Some(at) = tab
        .find_items(shared)
        .into_iter()
        .find(|i| i.name == "DejaVuSansMono.ttf")
        .map(|i| i.index)
    else {
        panic!("no DejaVu Sans Mono");
    };
    assert!(
        tab.update(shared, Action::item("enter.typing.find", at))
            .is_empty()
    );
    let buf = screen(&tab, shared, w, h, true);
    (tab, common::rows_of(&buf))
}

fn titles(rows: &[String]) -> Vec<String> {
    rows.iter()
        .flat_map(|r| r.split('┌').skip(1))
        .filter_map(|r| r.split('─').next())
        .map(|t| t.trim().to_owned())
        .filter(|t| !t.is_empty())
        .collect()
}

#[test]
fn a_font_of_ethiopic_alone_shows_the_ethiopic_card() {
    let shared = covering(&["Ethiopic"]);
    let (tab, rows) = on_dejavu(&shared, 100, 30);
    assert_eq!(titles(&rows), [words::SAMPLE, "Ethiopic"], "{rows:#?}");
    let Some(amharic) = vtium_script_samples::of("Ethiopic") else {
        panic!("no Ethiopic sentence");
    };
    // the card's picture goes inside its border, beside the sample
    // characters' picture, which keeps the first card
    assert_eq!(
        tab.cards(&shared),
        [Card {
            script: "Ethiopic",
            sentences: amharic.sentences,
            after: amharic.after,
            place: Place::new(38, 19, 22, 8),
        }]
    );
    let place = tab.preview(&shared).and_then(|p| p.place);
    assert_eq!(place, Some(Place::new(1, 19, 35, 8)));
}

#[test]
fn a_font_that_covers_latin_shows_the_sample_characters_alone_whatever_else_it_covers() {
    let shared = covering(&["Latin", "Greek", "Hebrew", "Ethiopic"]);
    for (w, h) in [(80, 25), (100, 30), (160, 40)] {
        let (tab, rows) = on_dejavu(&shared, w, h);
        assert_eq!(titles(&rows), [words::SAMPLE], "{w}×{h}: {rows:#?}");
        assert!(tab.cards(&shared).is_empty(), "{w}×{h}");
        assert!(!rows.iter().any(|r| r.contains("more script")), "{rows:#?}");
    }
}

#[test]
fn a_font_of_latin_greek_and_cyrillic_shows_the_sample_characters_alone() {
    let shared = fixture::padnoir::shared();
    for (w, h) in common::SIZES {
        let (tab, rows) = on_dejavu(&shared, w, h);
        assert_eq!(titles(&rows), [words::SAMPLE], "{rows:#?}");
        assert!(tab.cards(&shared).is_empty());
        assert!(!rows.iter().any(|r| r.contains("more script")), "{rows:#?}");
    }
}

#[test]
fn at_80x25_the_sample_characters_card_and_the_count() {
    let shared = covering(&["Ethiopic", "Han"]);
    let (tab, rows) = on_dejavu(&shared, 80, 25);
    assert_eq!(titles(&rows), [words::SAMPLE], "{rows:#?}");
    assert!(tab.cards(&shared).is_empty());
    let more = words::more_scripts(2);
    assert!(
        rows.iter().any(|r| r.starts_with('└') && r.contains(&more)),
        "{rows:#?}"
    );
}

#[test]
fn at_100x30_as_many_cards_as_fit_and_the_count_of_the_rest() {
    let shared = covering(&["Ethiopic", "Han", "Hangul"]);
    let (tab, rows) = on_dejavu(&shared, 100, 30);
    assert_eq!(titles(&rows), [words::SAMPLE, "Ethiopic"], "{rows:#?}");
    assert_eq!(tab.cards(&shared).len(), 1);
    let more = words::more_scripts(2);
    assert!(rows.iter().any(|r| r.contains(&more)), "{rows:#?}");
    // a wider screen lines up more
    let (tab, rows) = on_dejavu(&shared, 160, 40);
    assert_eq!(
        titles(&rows),
        [words::SAMPLE, "Ethiopic", "Han", "Hangul"],
        "{rows:#?}"
    );
    assert_eq!(tab.cards(&shared).len(), 3);
    assert!(!rows.iter().any(|r| r.contains("more script")), "{rows:#?}");
}

#[test]
fn the_picture_of_the_console_takes_the_whole_region() {
    let shared = covering(&["Ethiopic"]);
    let (mut tab, _) = on_dejavu(&shared, 100, 30);
    assert!(common::act(&mut tab, &shared, "p.view.fonts").is_empty());
    let rows = common::rows_of(&screen(&tab, &shared, 100, 30, true));
    assert_eq!(titles(&rows), [words::PICTURE], "{rows:#?}");
    assert!(tab.cards(&shared).is_empty());
}

#[test]
fn where_no_picture_shows_a_card_shows_its_sentence_as_text() {
    let mut shared = covering(&["Hebrew"]);
    shared.console.live = Live::NotVtium;
    shared.console.graphics = false;
    let (_, rows) = on_dejavu(&shared, 100, 30);
    assert_eq!(titles(&rows), [words::SAMPLE, "Hebrew"], "{rows:#?}");
    let Some(hebrew) = vtium_script_samples::of("Hebrew") else {
        panic!("no Hebrew sentence");
    };
    let first = hebrew
        .sentences
        .first()
        .and_then(|s| s.text.split(' ').next())
        .unwrap_or_default();
    assert!(rows.iter().any(|r| r.contains(first)), "{rows:#?}");
}

/// The card's text, its rows inside the border joined by spaces, for the
/// card that starts at column `x` of `rows` below the top row `top`.
fn card_text(rows: &[String], top: usize, x: usize) -> String {
    rows.iter()
        .skip(top.saturating_add(1))
        .map(|r| {
            r.chars()
                .skip(x.saturating_add(1))
                .take_while(|&c| c != '│')
                .collect::<String>()
        })
        .take_while(|r| !r.starts_with('─'))
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

// where no picture shows, a card shows its sentences one after another,
// more than one when its rows hold them, and each one whole
#[test]
fn where_no_picture_shows_a_card_fills_with_whole_sentences() {
    let mut shared = covering(&["Hebrew"]);
    shared.console.live = Live::NotVtium;
    shared.console.graphics = false;
    let (_, rows) = on_dejavu(&shared, 100, 30);
    let Some(hebrew) = vtium_script_samples::of("Hebrew") else {
        panic!("no Hebrew sentence");
    };
    let top = rows
        .iter()
        .position(|r| r.contains("┌ Hebrew "))
        .unwrap_or_default();
    let x = rows
        .get(top)
        .and_then(|r| r.split("┌ Hebrew ").next())
        .map_or(0, |left| left.chars().count());
    let text = card_text(&rows, top, x);
    // the sentences the card shows, in order, each whole
    let shown = hebrew
        .sentences
        .iter()
        .filter(|s| text.contains(s.text))
        .map(|s| s.text)
        .collect::<Vec<_>>();
    assert!(shown.len() > 1, "{text:?} {rows:#?}");
    assert_eq!(text, shown.join(" "), "{rows:#?}");
    // and not all of them, at 100×30
    assert!(shown.len() < hebrew.sentences.len(), "{text:?}");
}

// where no picture shows, the Braille card shows its sentence, then the
// patterns drawn in braille cells in exactly the rows the sentence leaves
#[test]
fn where_no_picture_shows_the_braille_card_shows_its_sentence_and_patterns() {
    let mut shared = covering(&["Braille"]);
    shared.console.live = Live::NotVtium;
    shared.console.graphics = false;
    let (_, rows) = on_dejavu(&shared, 100, 30);
    assert_eq!(titles(&rows), [words::SAMPLE, "Braille"], "{rows:#?}");
    let top = rows
        .iter()
        .position(|r| r.contains("┌ Braille "))
        .unwrap_or_default();
    let x = rows
        .get(top)
        .and_then(|r| r.split("┌ Braille ").next())
        .map_or(0, |left| left.chars().count());
    // the card's rows inside its border, down to its bottom border
    let inside: Vec<String> = rows
        .iter()
        .skip(top.saturating_add(1))
        .map(|r| {
            r.chars()
                .skip(x.saturating_add(1))
                .take_while(|&c| c != '│')
                .collect::<String>()
        })
        .take_while(|r| !r.starts_with('─'))
        .collect();
    // 22 columns and 8 rows inside the border at 100×30: the sentence in
    // two lines, and six rows of patterns
    let mut want = vec!["⠠⠃⠑ ⠅⠊⠝⠙ ⠞⠕ ⠕⠝⠑".to_owned(), "⠁⠝⠕⠞⠓⠑⠗⠲".to_owned()];
    want.extend(vtium_script_samples::patterns::patterns(22, 6));
    let got: Vec<&str> = inside.iter().map(|r| r.trim_end()).collect();
    assert_eq!(got, want, "{rows:#?}");
}

#[test]
fn greek_in_either_order_previews_the_same_letters_and_switches_to_terminal_text() {
    use common::{act, repeat};
    use vtium_config_core::preview::{Facts, Pictures};
    use vtium_config_core::ui::Effect;
    use vtium_config_tab_fonts::list::Sel;
    let mut shared = covering(&["Latin", "Greek", "Cyrillic"]);
    shared.console.live = Live::On;
    shared.console.graphics = true;
    let facts = Facts {
        grid: (100, 30),
        cell_px: Some((10, 20)),
        display: Some((1920, 1080)),
        dpi: 96,
        locale: String::new(),
        color: true,
        text_area: None,
        head: None,
    };
    let sample = |tab: &Fonts| {
        let shown = tab.preview(&shared).expect("a preview");
        let answer =
            Pictures::default().ask(&shown.on(&shared, &facts), shown.place.expect("room"));
        let [Effect::Specimen { extra, .. }] = answer.effects.as_slice() else {
            panic!("expected a font sample")
        };
        extra.clone()
    };
    let mut samples = Vec::new();
    for (mode, path) in [
        (2, ["Outline", "Europe", "Greek"]),
        (3, ["Europe", "Greek", "Outline"]),
    ] {
        let mut tab = Fonts::new(true);
        screen(&tab, &shared, 100, 30, true);
        repeat(&mut tab, &shared, "enter.view.fonts", mode);
        for heading in path {
            for _ in 0..40 {
                act(&mut tab, &shared, "down.view");
                if matches!(tab.sel(), Sel::Group(g) if g.heading() == heading) {
                    break;
                }
            }
            assert!(
                matches!(tab.sel(), Sel::Group(g) if g.heading() == heading),
                "{heading}"
            );
            if heading == "Europe" {
                let rows = common::rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
                assert!(
                    rows.contains(if mode == 2 {
                        "Europe (2)"
                    } else {
                        "Europe (3)"
                    }) && rows.contains("Cyrillic, Greek"),
                    "{rows}"
                );
            }
            act(&mut tab, &shared, "right.view.fonts");
        }
        act(&mut tab, &shared, "down.view");
        let matched = sample(&tab);
        assert!(matched.contains('Ω') && matched.contains('ς'), "{matched}");
        act(&mut tab, &shared, "s.view.fonts.sample");
        assert!(!sample(&tab).contains('Ω'));
        act(&mut tab, &shared, "enter.view.fonts");
        act(&mut tab, &shared, "s.layer.font-card");
        assert_eq!(sample(&tab), matched);
        samples.push(matched);
        act(&mut tab, &shared, "esc.view.fonts");
        for heading in path.into_iter().rev() {
            act(&mut tab, &shared, "left.view.fonts");
            assert!(
                matches!(tab.sel(), Sel::Group(g) if g.heading() == heading),
                "{heading}"
            );
        }
    }
    assert_eq!(samples.first(), samples.last());
}

#[test]
fn hiding_the_last_family_skips_headings_that_disappear_with_it() {
    use common::act;
    use vtium_config_core::ui::{Change, Command};
    use vtium_config_tab_fonts::list::Sel;
    let mut shared = covering(&["Han"]);
    let mut tab = Fonts::new(true);
    screen(&tab, &shared, 100, 30, false);
    act(&mut tab, &shared, "enter.view.fonts");
    for heading in ["East Asia", "CJK"] {
        for _ in 0..12 {
            act(&mut tab, &shared, "down.view");
            if matches!(tab.sel(), Sel::Group(g) if g.heading() == heading) {
                break;
            }
        }
        assert!(matches!(tab.sel(), Sel::Group(g) if g.heading() == heading));
        act(&mut tab, &shared, "enter.view.fonts");
    }
    act(&mut tab, &shared, "down.view");
    let commands = act(&mut tab, &shared, "h.view.fonts");
    let [Command::Change(Change::FontHidden { name, hidden: true })] = commands.as_slice() else {
        panic!("expected Hide")
    };
    shared.documents.set_font_hidden(name, true).unwrap();
    screen(&tab, &shared, 100, 30, false);
    assert!(
        matches!(tab.sel(), Sel::Group(g) if g.heading() == "Europe"),
        "{:?}",
        tab.sel()
    );
}
