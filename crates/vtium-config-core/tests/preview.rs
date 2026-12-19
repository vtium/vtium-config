//! The previews of the Fonts, Looks and Effects tabs on the screen map's
//! machine and the large one, at 100×30 and at 80×25: the steps of a
//! picture and the cells it takes in the place a tab gives it, the fonts
//! the font helper refuses, the line in place of a picture, the effects a
//! picture is drawn through, and the lines a vtium console draws as its own
//! preview.
#![cfg(feature = "fixture")]

use vtium_config_core::fixture::{large, padnoir};
use vtium_config_core::preview::console::{self, Shown};
use vtium_config_core::preview::{
    Applied, Covered, Facts, Machine, Pictures, Place, Preview, Previewed, SchemeColors, Shows,
    Source, Unpictured, readable,
};
use vtium_config_core::specimen::{Filter, Picture, Shot};
use vtium_config_core::ui::{Effect, Live, Shared};
use vtium_config_widgets::canvas;
use vtium_font::Cell;

/// The two sizes every preview is checked at: the size vtium-config is
/// designed for and its minimum.
const SIZES: [(usize, usize); 2] = [(100, 30), (80, 25)];

/// This terminal's character cell in pixels in the tests.
const CELL_PX: (u32, u32) = (10, 20);

/// The display the tests' pictures are counted on.
const DISPLAY: (u32, u32) = (1920, 1080);

/// The facts of a terminal of `grid` on a machine with one 1920×1080
/// display at 96 dpi.
fn facts(grid: (usize, usize)) -> Facts {
    Facts {
        grid,
        cell_px: Some(CELL_PX),
        dpi: 96,
        locale: String::new(),
        color: true,
        display: Some(DISPLAY),
        text_area: None,
        head: None,
    }
}

/// The fixture `shared` in a terminal that is not a vtium console and
/// shows pictures.
/// The colors of the built-in scheme `name`, as the Looks tab hands a
/// look's colors to its preview.
fn scheme(name: &str) -> SchemeColors {
    SchemeColors::of(&vtium_term::Palette::named(name).expect("a built-in scheme"))
}

fn showing(mut shared: Shared) -> Shared {
    shared.console.live = Live::NotVtium;
    shared.console.graphics = true;
    shared
}

/// A place in the viewer of a terminal of `grid`, as a tab gives it: under
/// a list of eight rows, from the left edge, down to the row above the
/// message line.
fn place((cols, rows): (usize, usize)) -> Place {
    let side = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
    Place::new(1, 10, side(cols - 2), side(rows - 13))
}

/// The one effect of `effects`.
fn only(effects: Vec<Effect>) -> Effect {
    let [one] = <[Effect; 1]>::try_from(effects).expect("one effect");
    one
}

/// A picture of `width` by `height` pixels.
fn picture(width: u32, height: u32) -> Picture {
    Picture {
        width,
        height,
        rgba: vec![0; usize::try_from(width * height * 4).unwrap_or(0)],
    }
}

/// The picture of vtium-config's screen in `font` at the document's 12 pt
/// takes the font's cell, the grid that cell gives on the display, the
/// pixels the place holds, and, once it comes, the cells it covers from
/// the place's top left. These are the cells today's tui/shot.rs takes for
/// the same request and the same place.
#[test]
fn a_picture_of_a_font_set_takes_the_cells_of_today_s_tui() {
    for (shared, font) in [(padnoir::shared(), "proof"), (large::shared(), "set-00")] {
        let shared = showing(shared);
        for grid in SIZES {
            let facts = facts(grid);
            let place = place(grid);
            let preview = Preview::of(
                &shared,
                &facts,
                Source::Font {
                    font: Some(font),
                    detail: false,
                },
            );
            let mut pictures = Pictures::default();
            // 12 pt at 96 dpi is 16 pixels high
            let asked = pictures.ask(&preview, place);
            assert_eq!(
                asked.effects,
                vec![Effect::Cell {
                    draft: None,
                    font: font.to_owned(),
                    height: 16
                }],
                "{grid:?}"
            );
            assert!(
                pictures.ask(&preview, place).effects.is_empty(),
                "asked once"
            );
            let cell = Cell {
                width: 8,
                height: 16,
            };
            let celled = pictures.celled(&preview, place, font, 16, Ok((cell, 16)));
            let Effect::ScreenPicture(shot) = only(celled.effects) else {
                panic!("a picture of the screen");
            };
            let (pw, ph) = place.area();
            let max = (
                (u32::try_from(pw).unwrap_or(0) * CELL_PX.0).min(1024),
                (u32::try_from(ph).unwrap_or(0) * CELL_PX.1).min(768),
            );
            assert_eq!(
                shot,
                Shot {
                    drawing: Default::default(),
                    draft: None,
                    font: font.to_owned(),
                    height: 16,
                    cell,
                    face_height: 16,
                    display: DISPLAY,
                    grid: (240, 67),
                    screen: Vec::new(),
                    palette: vtium_config_core::specimen::SchemeColors::of(
                        &vtium_term::Palette::default()
                    ),
                    color: true,
                    max,
                    filter: None,
                },
                "{grid:?}"
            );
            let line = preview.line(&pictures).expect("a caption").line;
            assert!(
                line.contains("8×16 px") && line.contains("240×67"),
                "{line}"
            );
            let shown = pictures.pictured(&preview, place, Ok(picture(305, 201)));
            let show = shown.show.expect("shown");
            assert!(!String::from_utf8_lossy(&show.bytes()).contains(",c="));
            assert_eq!(show.at, (11, 2), "from the place's top left, from 1");
            assert_eq!(
                pictures.shown,
                Some(Covered {
                    row: 10,
                    col: 1,
                    cols: 31,
                    rows: 11
                }),
                "{grid:?}"
            );
        }
    }
}

// A 12-pixel bitmap at 27 pixels draws twice as large. The helper
// still needs its original strike, but the layout needs the drawn cell.
#[test]
fn a_bitmap_sample_has_room_for_the_whole_scaled_glyph() {
    let shared = showing(padnoir::shared());
    let facts = facts((100, 30));
    let place = place(facts.grid);
    let preview = Preview::of(
        &shared,
        &facts,
        Source::Size {
            dpi: 96,
            font: Some("proof"),
            points: 20,
            colors: scheme("solarized"),
            effect: Applied::Nothing,
        },
    );
    let mut pictures = Pictures::default();
    pictures.ask(&preview, place);
    let strike = Cell {
        width: 6,
        height: 12,
    };
    let answer = pictures.celled(&preview, place, "proof", 27, Ok((strike, 27)));
    let Effect::Picture(mut shot) = only(answer.effects) else {
        panic!("a sample")
    };
    assert_eq!(shot.cell, strike);
    assert_eq!(shot.grid, (85, 32));
    assert_eq!(pictures.caption.expect("the scaled grid").grid, (160, 45));
    shot.screen.clear();
    assert_eq!(vtium_config_core::specimen::shown(&shot), Ok((12, 24)));
}

/// The Looks tab's picture of a size lays the sample screen out at the
/// size's cell on its nominal 1024×768 screen, and its caption still
/// counts the real display's grid. The sample uses the look's colors.
///
/// References:
/// - ADR-1403 D11, "The tabs' layouts", the Looks bullet's note of 2026-12-02: a picture drawn with the look, on the look's own background.
#[test]
fn a_size_s_picture_lays_the_sample_screen_out_at_its_cell() {
    let shared = showing(padnoir::shared());
    for grid in SIZES {
        let facts = facts(grid);
        let place = place(grid);
        let preview = Preview::of(
            &shared,
            &facts,
            Source::Size {
                dpi: 96,
                font: Some("proof"),
                points: 11,
                colors: scheme("solarized"),
                effect: Applied::Nothing,
            },
        );
        let mut pictures = Pictures::default();
        // 11 pt at 96 dpi is 15 pixels high
        let asked = pictures.ask(&preview, place);
        assert_eq!(
            only(asked.effects),
            Effect::Cell {
                draft: None,
                font: "proof".into(),
                height: 15
            }
        );
        let cell = Cell {
            width: 7,
            height: 15,
        };
        let celled = pictures.celled(&preview, place, "proof", 15, Ok((cell, 15)));
        let Effect::Picture(shot) = only(celled.effects) else {
            panic!("a picture of the sample screen");
        };
        assert_eq!(shot.display, (1024, 768));
        assert_eq!(shot.grid, (146, 51));
        assert_eq!(shot.screen.len(), 51);
        let text = |row: &canvas::Row| row.iter().map(|s| s.text.as_str()).collect::<String>();
        assert!(shot.screen.iter().all(|r| text(r).chars().count() == 146));
        assert!(text(&shot.screen[0]).starts_with("user@desk:~/notes$ ls -l"));
        assert_eq!(shot.palette, scheme("solarized"), "the look's colors");
        assert_eq!(shot.max, shot.display);
        let caption = pictures.caption.as_ref().expect("a caption");
        assert_eq!(caption.grid, (274, 72), "the real display's grid");

        // Opening a look moves its preview. A late picture from the list
        // would cover the controls on the card.
        let card = Place::new(2, 16, 76, 6);
        assert!(pictures.ask(&preview, card).effects.is_empty());
        let late = pictures.pictured(&preview, card, Ok(picture(shot.max.0, shot.max.1)));
        assert!(late.show.is_none());
        let request = pictures.ask(&preview, card).effects;
        assert!(matches!(request.as_slice(), [Effect::Cell { .. }]));
        pictures.celled(&preview, card, "proof", 15, Ok((cell, 15)));
        let shown = pictures.pictured(&preview, card, Ok(picture(760, 120)));
        let shown = shown.show.expect("card preview");
        assert_eq!(shown.at, card.at());
        assert!(!String::from_utf8_lossy(&shown.bytes()).contains(",c="));
        let back = pictures.ask(&preview, place);
        assert!(back.delete, "closing the card clears its preview");
        assert_eq!(back.effects, request);
    }
}

/// A font set that does not read, one that is not text, and a font that
/// is not installed get no picture, and moving onto one deletes the
/// picture on the screen. The built-in font and the font sets that read
/// are drawn.
#[test]
fn the_fonts_the_font_helper_refuses_get_no_picture() {
    let shared = showing(padnoir::shared());
    for name in ["broken", "latin1", "missing", "/no/such/file.ttf"] {
        assert!(!readable(&shared, name), "{name}");
    }
    for name in ["proof", "minspec-16", "tiny5", "vtium-builtin"] {
        assert!(readable(&shared, name), "{name}");
    }
    let facts = facts((100, 30));
    let place = place((100, 30));
    let mut pictures = Pictures::default();
    let proof = Preview::of(
        &shared,
        &facts,
        Source::Font {
            font: Some("proof"),
            detail: false,
        },
    );
    pictures.ask(&proof, place);
    let cell = Cell {
        width: 8,
        height: 16,
    };
    pictures.celled(&proof, place, "proof", 16, Ok((cell, 16)));
    pictures.pictured(&proof, place, Ok(picture(80, 32)));
    assert!(pictures.shown.is_some());
    let broken = Preview::of(
        &shared,
        &facts,
        Source::Font {
            font: Some("broken"),
            detail: false,
        },
    );
    assert_eq!(broken.wanted(), None);
    let moved = pictures.ask(&broken, place);
    assert!(moved.effects.is_empty() && moved.delete, "{moved:?}");
    assert_eq!(pictures.shown, None);
}

/// A picture that comes after the highlight moved on is not shown, and a
/// cell for a font no longer highlighted asks for nothing.
#[test]
fn a_picture_that_comes_after_the_highlight_moved_is_not_shown() {
    let shared = showing(padnoir::shared());
    let facts = facts((80, 25));
    let place = place((80, 25));
    let source = |font| Source::Font {
        font: Some(font),
        detail: false,
    };
    let proof = Preview::of(&shared, &facts, source("proof"));
    let mut pictures = Pictures::default();
    pictures.ask(&proof, place);
    let tiny = Preview::of(&shared, &facts, source("tiny5"));
    let cell = Cell {
        width: 8,
        height: 16,
    };
    let late = pictures.celled(&tiny, place, "proof", 16, Ok((cell, 16)));
    assert!(late.effects.is_empty());
    assert!(!pictures.drawing, "the next is asked for");
    let shown = pictures.pictured(&tiny, place, Ok(picture(80, 32)));
    assert_eq!(shown.show, None);
    assert_eq!(pictures.shown, None);
}

/// The detailed specimen is asked for in one step, at most the pixels its
/// place holds, and a failed picture says why on the message line.
#[test]
fn the_detailed_specimen_is_one_step_and_a_failure_says_why() {
    let shared = showing(padnoir::shared());
    for grid in SIZES {
        let facts = facts(grid);
        let place = place(grid);
        let preview = Preview::of(
            &shared,
            &facts,
            Source::Font {
                font: Some("proof"),
                detail: true,
            },
        );
        let mut pictures = Pictures::default();
        let asked = pictures.ask(&preview, place);
        assert_eq!(
            only(asked.effects),
            Effect::Specimen {
                font: "proof".into(),
                height: 16,
                max: place.max(Some(CELL_PX)),
                display: DISPLAY,
                extra: String::new(),
                cards: Vec::new(),
            }
        );
        let failed = pictures.detailed(
            &preview,
            place,
            ("proof".into(), 16),
            Err("gone".into()),
            Vec::new(),
        );
        assert_eq!(
            failed.say.as_deref(),
            Some(vtium_config_core::preview::words::no_picture("gone").as_str())
        );
        assert_eq!(pictures.unpictured, Some(Unpictured::Failed));
    }
}

/// The script cards are asked for with the detailed specimen, each at
/// most the pixels its place holds; each card's picture comes with the
/// specimen's and shows in its card as an image of its own, and what
/// deletes the specimen's picture deletes them too. A card that comes,
/// goes or moves asks again.
///
/// References:
/// - ADR-1201 D4, its note of 2026-11-29: the script cards.
#[test]
fn the_script_cards_come_with_the_detailed_specimen_each_in_its_card() {
    use vtium_config_core::preview::{Card, kitty};
    let shared = showing(padnoir::shared());
    let facts = facts((100, 30));
    let place = Place::new(1, 19, 35, 8);
    const AMHARIC: [vtium_script_samples::Sentence; 1] = [vtium_script_samples::Sentence {
        text: "እህቶቼ",
        english: "My sisters",
        source: vtium_script_samples::Source::Vtium,
    }];
    let cards = [Card {
        script: "Ethiopic",
        sentences: &AMHARIC,
        after: vtium_script_samples::After::Nothing,
        place: Place::new(38, 19, 22, 8),
    }];
    let preview = Preview::of(
        &shared,
        &facts,
        Source::Font {
            font: Some("proof"),
            detail: true,
        },
    )
    .with_cards(&cards);
    let mut pictures = Pictures::default();
    let asked = pictures.ask(&preview, place);
    assert_eq!(
        only(asked.effects),
        Effect::Specimen {
            font: "proof".into(),
            height: 16,
            max: place.max(Some(CELL_PX)),
            display: DISPLAY,
            extra: String::new(),
            cards: vec![vtium_config_core::specimen::CardAsk {
                sentences: &AMHARIC,
                after: vtium_script_samples::After::Nothing,
                max: (220, 160),
                cluster_width: vtium_term::ClusterWidth::Double,
                braille: None,
            }],
        }
    );
    let summary = vtium_config_core::specimen::Summary {
        cell: Cell {
            width: 8,
            height: 16,
        },
        grid: None,
        covered: 1,
        of: 1,
        script: None,
    };
    let shown = pictures.detailed(
        &preview,
        place,
        ("proof".into(), 16),
        Ok((picture(80, 32), summary)),
        vec![Ok(picture(40, 16))],
    );
    let sample = shown.show.expect("the specimen");
    assert_eq!((sample.picture.width, sample.picture.height), (320, 128));
    assert_eq!(sample.at, (20, 3));
    assert!(String::from_utf8_lossy(&sample.bytes()).contains(",X=5,Y=16,"));
    assert_eq!(shown.cards.len(), 1);
    let card = &shown.cards[0];
    // Five copies would fit across. Four keep the enlargement even.
    assert_eq!((card.picture.width, card.picture.height), (160, 64));
    assert_eq!(card.at, (22, 42));
    assert!(
        String::from_utf8_lossy(&shown.cards[0].bytes_as(kitty::card_id(0)))
            .contains(&format!("i={}", kitty::IMAGE_ID + 1))
    );
    assert_eq!(pictures.cards_shown.len(), 1);
    assert_eq!(
        (pictures.cards_shown[0].col, pictures.cards_shown[0].cols),
        (38, 22)
    );
    // the same preview with its card moved asks again
    let moved = [Card {
        place: Place::new(40, 19, 22, 8),
        ..cards[0]
    }];
    let again = pictures.ask(&preview.with_cards(&moved), place);
    assert_eq!(again.effects.len(), 1);
    // the next picture, or a sheet over the tab, deletes the specimen and
    // its card
    let hidden = pictures.hide();
    assert!(hidden.delete);
    assert_eq!(hidden.delete_cards, 1);
    assert!(pictures.cards_shown.is_empty());
}

/// The script cards are asked for with where the open document has the
/// console take Braille from, its top level's `glyph-source-braille`, so
/// the Braille card draws as the console will; a change to the key asks
/// again.
///
/// References:
/// - vtium-settings' key table, `glyph-source-braille`: where the console takes Braille from.
#[test]
fn the_script_cards_are_asked_for_with_where_the_document_takes_braille_from() {
    use vtium_config_core::document::{Change, Edit};
    use vtium_config_core::preview::Card;
    const DOTS: [vtium_script_samples::Sentence; 1] = [vtium_script_samples::Sentence {
        text: "\u{28ff}",
        english: "",
        source: vtium_script_samples::Source::Vtium,
    }];
    let cards = [Card {
        script: "Braille",
        sentences: &DOTS,
        after: vtium_script_samples::After::BraillePatterns,
        place: Place::new(38, 19, 22, 8),
    }];
    let place = Place::new(1, 19, 35, 8);
    let facts = facts((100, 30));
    let braille_asked = |shared: &Shared, pictures: &mut Pictures| {
        let preview = Preview::of(
            shared,
            &facts,
            Source::Font {
                font: Some("proof"),
                detail: true,
            },
        )
        .with_cards(&cards);
        let effects = pictures.ask(&preview, place).effects;
        pictures.unanswered();
        effects.into_iter().find_map(|e| match e {
            Effect::Specimen { cards, .. } => {
                Some(cards.iter().map(|c| c.braille).collect::<Vec<_>>())
            }
            _ => None,
        })
    };
    let mut shared = showing(padnoir::shared());
    let mut pictures = Pictures::default();
    assert_eq!(braille_asked(&shared, &mut pictures), Some(vec![None]));
    let text = format!("glyph-source-braille = font\n{}", shared.document().text());
    shared
        .change(Change::new("glyph-source-braille = font", Edit::Text(text)))
        .expect("made");
    assert_eq!(
        braille_asked(&shared, &mut pictures),
        Some(vec![Some(vtium_font::Source::Font)])
    );
}

/// Where this terminal shows no pictures, a font is described in a line,
/// and an effect, which has no description, asks for nothing.
#[test]
fn a_terminal_with_no_pictures_gets_a_line() {
    let mut shared = showing(padnoir::shared());
    shared.console.graphics = false;
    let facts = facts((80, 25));
    let place = place((80, 25));
    let preview = Preview::of(
        &shared,
        &facts,
        Source::Font {
            font: Some("proof"),
            detail: false,
        },
    );
    let mut pictures = Pictures::default();
    let asked = pictures.ask(&preview, place);
    assert_eq!(
        only(asked.effects),
        Effect::Summary {
            font: "proof".into(),
            height: 16
        }
    );
    pictures.summarized("proof".into(), 16, Err("too small".into()));
    let line = preview.line(&pictures).expect("a line").line;
    assert_eq!(
        line,
        vtium_config_core::preview::words::no_pictures(Some(&Err("too small".into()))).line
    );
    let effect = Preview::of(
        &shared,
        &facts,
        Source::Effect {
            font: Some("proof"),
            effect: Applied::Nothing,
        },
    );
    let mut pictures = Pictures::default();
    assert!(pictures.ask(&effect, place).effects.is_empty());
}

/// An effect vtium can use is drawn through with the document's active
/// color maps only; one it cannot use leaves the picture plain, and the
/// line says why.
#[test]
fn an_effect_is_drawn_through_with_the_active_color_maps() {
    let shared = showing(padnoir::shared());
    let facts = facts((100, 30));
    let effects = &shared.found.effects;
    let sepia = effects.vtlook("sepia").expect("sepia");
    let preview = |effect| {
        Preview::of(
            &shared,
            &facts,
            Source::Effect {
                font: Some("proof"),
                effect,
            },
        )
    };
    let filtered = preview(Applied::Vtlook(sepia))
        .wanted()
        .and_then(|w| w.filter)
        .expect("drawn through sepia");
    assert!(matches!(&filtered.filter, Filter::Vtlook { name, .. } if name == "sepia"));
    let names: Vec<String> = filtered
        .active
        .iter()
        .filter_map(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .collect();
    assert!(names.contains(&"sepia.cube".to_owned()), "{names:?}");
    assert!(!names.contains(&"warm.cube".to_owned()), "{names:?}");
    let pictures = Pictures::default();
    let green = effects.vtlook("green").expect("green");
    let broken = preview(Applied::Vtlook(green));
    assert_eq!(broken.wanted().and_then(|w| w.filter), None);
    let said = broken.line(&pictures).expect("a line");
    assert_eq!(
        said.line,
        vtium_config_core::preview::words::effect_vtlook_broken("").line
    );
    assert!(said.more.is_some_and(|m| m.contains("glow")));
    let warm = effects
        .maps
        .iter()
        .find(|r| r.name() == "warm.cube")
        .expect("warm");
    let line = preview(Applied::Map(warm))
        .line(&pictures)
        .expect("a line")
        .line;
    assert!(
        line.contains(vtium_config_core::preview::words::MAP_INACTIVE),
        "{line}"
    );
}

/// In a vtium console that vtium-config can switch, the console draws the
/// preview as its own lines from the top left of the tab's place, as many
/// as the place holds, each cut at its right edge, and nothing is asked of
/// the font helper. Another terminal gets no lines, and neither does a
/// font file, which the console cannot draw its own text in.
#[test]
fn a_vtium_console_draws_its_own_preview_lines_in_the_place() {
    for (shared, font) in [(padnoir::shared(), "proof"), (large::shared(), "set-00")] {
        let mut shared = showing(shared);
        for grid in SIZES {
            let facts = facts(grid);
            let place = place(grid);
            let source = Source::Size {
                dpi: 96,
                font: Some(font),
                points: 11,
                colors: scheme("legacy"),
                effect: Applied::Nothing,
            };
            // a console that shows pictures draws the look's picture
            shared.console.live = Live::On;
            assert!(shared.console.graphics);
            let pictured = Preview::of(&shared, &facts, source);
            assert!(console::lines(&pictured, Shown::Sample).is_empty());
            let asked = Pictures::default().ask(&pictured, place);
            assert!(
                matches!(asked.effects.as_slice(), [Effect::Cell { .. }]),
                "{asked:?}"
            );
            // one that shows none draws the sample in its own font
            shared.console.graphics = false;
            shared.console.live = Live::NotVtium;
            assert!(
                console::lines(&Preview::of(&shared, &facts, source), Shown::Sample).is_empty()
            );
            shared.console.live = Live::On;
            let preview = Preview::of(&shared, &facts, source);
            let lines = console::lines(&preview, Shown::Sample);
            assert_eq!(lines, console::sample_rows());
            let placed = console::placed(lines, place);
            let held = usize::from(place.height).min(console::sample_rows().len());
            assert_eq!(placed.len(), held, "{grid:?}");
            for (n, p) in placed.iter().enumerate() {
                assert_eq!(usize::from(p.row), usize::from(place.y) + n, "{grid:?}");
                assert_eq!(p.col, place.x);
                let text: String = p.line.iter().map(|s| s.text.as_str()).collect();
                assert!(canvas::cells(&text) <= usize::from(place.width), "{text}");
            }
            let first: String = placed[0].line.iter().map(|s| s.text.as_str()).collect();
            assert!(first.starts_with("user@desk"), "{first}");
            let mut pictures = Pictures::default();
            assert!(pictures.ask(&preview, place).effects.is_empty());
            let file = Preview::of(
                &shared,
                &facts,
                Source::Font {
                    font: Some("/usr/share/fonts/TTF/DejaVuSansMono.ttf"),
                    detail: false,
                },
            );
            assert!(console::lines(&file, Shown::Detail).is_empty());
            shared.console.graphics = true;
        }
    }
}

#[test]
fn the_console_previews_the_built_in_font_in_its_own_face() {
    let mut shared = showing(padnoir::shared());
    shared.console.live = Live::On;
    let facts = facts((100, 30));
    for detail in [true, false] {
        let preview = Preview::of(
            &shared,
            &facts,
            Source::Font {
                font: Some("vtium-builtin"),
                detail,
            },
        );
        assert!(console::lines(&preview, Shown::Detail).is_empty());
        let asked = Pictures::default().ask(&preview, place(facts.grid));
        assert!(matches!(
            (detail, only(asked.effects)),
            (true, Effect::Specimen { .. }) | (false, Effect::Cell { .. })
        ));
    }
}

/// The detailed specimen's lines, which the console draws in place of the
/// sample screen with `p`, come one to a row.
#[test]
fn a_vtium_console_draws_the_detailed_specimen_s_lines() {
    let mut shared = padnoir::shared();
    shared.console.live = Live::On;
    let facts = facts((80, 25));
    let preview = Preview::of(
        &shared,
        &facts,
        Source::Font {
            font: Some("proof"),
            detail: true,
        },
    );
    let lines = console::lines(&preview, Shown::Detail);
    let want = vtium_config_core::specimen::detail_lines("");
    assert_eq!(lines.len(), want.len());
    assert_eq!(lines[0][0].text, want[0]);
}

#[test]
fn what_a_tab_previews_reads_as_the_source_the_previews_take() {
    let shared = padnoir::shared();
    let effect = shared.found.effects.vtlooks.first().expect("a vtlook");
    let looks = |shows| Previewed {
        article: Default::default(),
        font: Some("proof".to_owned()),
        shows,
        in_document: Some("proof".to_owned()),
        place: Some(Place::new(1, 2, 30, 8)),
    };
    let read = |p: &Previewed<'_>| format!("{:?}", p.source());
    assert_eq!(
        read(&looks(Shows::Font { detail: true })),
        format!(
            "{:?}",
            Source::Font {
                font: Some("proof"),
                detail: true
            }
        )
    );
    assert_eq!(
        read(&looks(Shows::Size {
            dpi: 96,
            points: 14,
            colors: scheme("vga"),
            effect: Applied::Vtlook(effect)
        })),
        format!(
            "{:?}",
            Source::Size {
                dpi: 96,
                font: Some("proof"),
                points: 14,
                colors: scheme("vga"),
                effect: Applied::Vtlook(effect)
            }
        )
    );
    assert_eq!(
        read(&looks(Shows::Effect(Applied::Vtlook(effect)))),
        format!(
            "{:?}",
            Source::Effect {
                font: Some("proof"),
                effect: Applied::Vtlook(effect)
            }
        )
    );
    let facts = facts((100, 30));
    let size = looks(Shows::Size {
        dpi: 96,
        points: 14,
        colors: scheme("vga"),
        effect: Applied::Nothing,
    });
    let preview = size.on(&shared, &facts);
    assert_eq!(preview.in_document, Some("proof"));
    assert_eq!(preview.font(), Some("proof"));
}

#[test]
fn the_facts_join_the_terminal_to_what_the_machine_says() {
    let machine = Machine {
        densities: Vec::new(),
        dpi: 120,
        locale: "de_DE.UTF-8".to_owned(),
        display: Some(DISPLAY),
        head: Some("seat0-hdmi".to_owned()),
    };
    let facts = Facts::of(&machine, (80, 25), Some(CELL_PX), false, None);
    assert_eq!(
        facts,
        Facts {
            grid: (80, 25),
            cell_px: Some(CELL_PX),
            dpi: 120,
            locale: "de_DE.UTF-8".to_owned(),
            color: false,
            display: Some(DISPLAY),
            text_area: None,
            head: Some("seat0-hdmi".to_owned()),
        }
    );
    assert_eq!(Machine::default().dpi, 96, "where no display says");
}

/// A script card is asked for under the console's `cluster-width` rule,
/// the one the installed vtium.conf sets, so the card measures and draws
/// a cluster with a spacing mark in the cells the console gives it.
///
/// References:
/// - ADR-1006 D8: the `cluster-width` rule.
#[test]
fn a_script_card_is_asked_for_under_the_console_s_cluster_width_rule() {
    use vtium_config_core::document::{Document, Documents, InMemory, Installed};
    use vtium_config_core::preview::Card;
    let fixture = padnoir::shared();
    let open = fixture.document();
    let installed = Installed {
        text: Some(format!("cluster-width = single\n{}", padnoir::INSTALLED)),
        ..open.installed().clone()
    };
    let document = Document::new(open.name(), open.content().clone(), installed);
    let mut shared = Shared::new(
        Documents::new(document, Box::new(InMemory::new())),
        fixture.present.clone(),
    );
    shared.found = fixture.found.clone();
    let shared = showing(shared);
    const HINDI: [vtium_script_samples::Sentence; 1] = [vtium_script_samples::Sentence {
        text: "हो",
        english: "",
        source: vtium_script_samples::Source::Vtium,
    }];
    let cards = [Card {
        script: "Devanagari",
        sentences: &HINDI,
        after: vtium_script_samples::After::Nothing,
        place: Place::new(38, 19, 22, 8),
    }];
    let facts = facts((100, 30));
    let preview = Preview::of(
        &shared,
        &facts,
        Source::Font {
            font: Some("proof"),
            detail: true,
        },
    )
    .with_cards(&cards);
    let asked = Pictures::default().ask(&preview, Place::new(1, 19, 35, 8));
    let Effect::Specimen { cards, .. } = only(asked.effects) else {
        panic!("the detailed specimen is asked for");
    };
    let rules: Vec<_> = cards.iter().map(|c| c.cluster_width).collect();
    assert_eq!(rules, [vtium_term::ClusterWidth::Single]);
}

/// The caption gives the grid at the configured size.
#[test]
fn the_fonts_caption_distinguishes_the_fitted_sample_from_the_console_grid() {
    let shared = showing(padnoir::shared());
    let facts = facts((160, 40));
    let place = Place::new(1, 20, 92, 10);
    let preview = Preview::of(
        &shared,
        &facts,
        Source::Font {
            font: Some("proof"),
            detail: true,
        },
    );
    let mut pictures = Pictures::default();
    pictures.ask(&preview, place);
    let summary = vtium_config_core::specimen::Summary {
        cell: Cell {
            width: 6,
            height: 12,
        },
        grid: Some((320, 90)),
        covered: 279,
        of: 323,
        script: None,
    };
    pictures.detailed(
        &preview,
        place,
        ("proof".into(), 16),
        Ok((picture(918, 180), summary)),
        Vec::new(),
    );
    let caption = preview.line(&pictures).expect("the caption");
    assert!(caption.line.contains("Sample fitted"), "{}", caption.line);
    assert!(caption.line.contains("320×90"), "{}", caption.line);
    assert!(caption.line.contains("6×12"), "{}", caption.line);
    assert!(caption.line.chars().count() <= 80);
}

#[test]
fn automatic_density_uses_only_the_displays_in_that_group() {
    use vtium_config_core::document::{Change, Edit};
    use vtium_config_core::preview::{DisplayDpi, dpi};
    let mut shared = padnoir::shared();
    for (connector, value) in [("DP-8", 142), ("HDMI-A-2", 69)] {
        shared.machine.densities.push(DisplayDpi {
            connector: connector.into(),
            card: Some("pci-0000:01:00.0".into()),
            measured: Some(value),
        });
    }
    assert_eq!(dpi(&shared, Some("desk"), "big"), 69);
    for (conf, group) in [
        ("version = 1\n[look big]\nfont-size = 13\n", "console"),
        (
            "version = 1\n[display-group a]\nvt = 3\n[display-group b]\nvt = 5\n[rules]\ndisplay * -> a\ndisplay * -> b\n",
            "b",
        ),
    ] {
        let mut routed = padnoir::shared();
        routed.machine = shared.machine.clone();
        routed
            .change(Change::new("Route", Edit::Text(conf.into())))
            .expect("a route");
        assert_eq!(dpi(&routed, Some(group), "big"), 69, "{group}");
    }
    let split = shared.document().text().replace(
        "display * -> desk",
        "display connector:*/HDMI-A-2 -> panel\ndisplay * -> desk",
    );
    shared
        .change(Change::new("Separate outputs", Edit::Text(split)))
        .expect("valid groups");
    assert_eq!(dpi(&shared, Some("desk"), "big"), 142);
    assert_eq!(dpi(&shared, Some("panel"), "big"), 69);
}

#[test]
fn samples_share_the_display_groups_density() {
    use vtium_config_core::document::{Change, Edit};
    let mut shared = showing(padnoir::shared());
    shared.machine.head = Some("desk".into());
    let facts = facts((100, 30));
    for (group, expected) in [("", 20), ("display-dpi = 144\n", 24)] {
        let text = padnoir::DRAFT
            .replace("font-size = 11", "font-size = 11\ndisplay-dpi = 120")
            .replace("look = big", &format!("{group}look = big"));
        shared
            .change(Change::new("Density", Edit::Text(text)))
            .expect("a draft");
        let font = Some("proof");
        for source in [
            Source::Font { font, detail: true },
            Source::Effect {
                font,
                effect: Applied::Nothing,
            },
            Source::Pointers {
                theme: std::path::Path::new("pointers.svg"),
            },
        ] {
            let preview = Preview::of(&shared, &facts, source);
            let ask = Pictures::default().ask(&preview, place(facts.grid));
            let height = match only(ask.effects) {
                Effect::Cell { height, .. }
                | Effect::Specimen { height, .. }
                | Effect::Pointers { size: height, .. } => height,
                other => panic!("{other:?}"),
            };
            assert_eq!(height, expected, "{source:?}");
        }
    }
}
