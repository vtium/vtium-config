//! Switching from a fixed size to automatic replaces the sample at the
//! display's height. The Effects tab says how it drew the effect.
//!
//! References:
//! - ADR-1201 D4, "Sizes, live on a vtium console": the automatic size, which the console works out on each display.
//! - ADR-1304 D2 and D3: a vtlook's color layer, one table, and its spatial layer, which the picture leaves out.
//! - ADR-1304 D11: vtium-config manages vtlooks.
#![cfg(feature = "fixture")]

use vtium_config_core::fixture::padnoir;
use vtium_config_core::preview::{
    Applied, Facts, Pictures, Place, Preview, SchemeColors, Source, words,
};
use vtium_config_core::specimen::{Outcome, Picture};
use vtium_config_core::ui::{Effect, Live, Shared};
use vtium_font::Cell;

/// The facts of a terminal of 100×30 cells of 10×20 pixels, on a machine
/// with one 1920×1080 display at 96 dpi.
fn facts() -> Facts {
    Facts {
        grid: (100, 30),
        cell_px: Some((10, 20)),
        dpi: 96,
        locale: String::new(),
        color: true,
        display: Some((1920, 1080)),
        text_area: None,
        head: None,
    }
}

/// The screen map's machine in a terminal that is not a vtium console and
/// shows pictures.
fn showing() -> Shared {
    let mut shared = padnoir::shared();
    shared.console.live = Live::NotVtium;
    shared.console.graphics = true;
    shared
}

#[test]
fn automatic_replaces_a_fixed_size_with_the_display_size() {
    let shared = showing();
    let facts = facts();
    let place = Place::new(1, 10, 98, 17);
    let mut pictures = Pictures::default();
    let eleven = Preview::of(
        &shared,
        &facts,
        Source::Size {
            dpi: 96,
            font: Some("proof"),
            points: 11,
            colors: SchemeColors::of(&vtium_term::Palette::default()),
            effect: Applied::Nothing,
        },
    );
    let asked = pictures.ask(&eleven, place);
    assert!(
        matches!(asked.effects.as_slice(), [Effect::Cell { .. }]),
        "{asked:?}"
    );
    let cell = Cell {
        width: 7,
        height: 15,
    };
    pictures.celled(&eleven, place, "proof", 15, Ok((cell, 15)));
    pictures.pictured(
        &eleven,
        place,
        Ok(Picture {
            width: 70,
            height: 30,
            rgba: vec![0; 70 * 30 * 4],
        }),
    );
    assert!(pictures.shown.is_some());
    let automatic = Preview::of(
        &shared,
        &facts,
        Source::Size {
            dpi: 96,
            font: Some("proof"),
            points: 0,
            colors: SchemeColors::of(&vtium_term::Palette::default()),
            effect: Applied::Nothing,
        },
    );
    let moved = pictures.ask(&automatic, place);
    assert!(
        matches!(moved.effects.as_slice(), [Effect::Cell { height: 27, .. }]),
        "{moved:?}"
    );
    let cell = Cell {
        width: 12,
        height: 24,
    };
    pictures.celled(&automatic, place, "proof", 27, Ok((cell, 24)));
    let line = automatic.line(&pictures).unwrap().line;
    assert!(
        line.contains("automatic") && line.contains("12×24"),
        "{line}"
    );
}

/// The picture of the sample screen through the vtlook `name`, asked for
/// and drawn by the font helper with the outcome `outcome`; the line
/// beside it then.
fn effect_line(shared: &Shared, pictures: &mut Pictures, name: &str, outcome: Outcome) -> String {
    let facts = facts();
    let place = Place::new(1, 10, 98, 17);
    let vtlook = shared.found.effects.vtlook(name).expect("the vtlook");
    let preview = Preview::of(
        shared,
        &facts,
        Source::Effect {
            font: Some("proof"),
            effect: Applied::Vtlook(vtlook),
        },
    );
    let asked = pictures.ask(&preview, place);
    let [Effect::Cell { font, height, .. }] = asked.effects.as_slice() else {
        panic!("the cell first: {asked:?}");
    };
    let cell = Cell {
        width: 7,
        height: 15,
    };
    let celled = pictures.celled(&preview, place, font, *height, Ok((cell, 15)));
    assert!(
        matches!(celled.effects.as_slice(), [Effect::Picture(_)]),
        "{celled:?}"
    );
    let picture = Picture {
        width: 70,
        height: 30,
        rgba: vec![0; 70 * 30 * 4],
    };
    pictures.filtered(&preview, place, picture, outcome);
    preview.line(pictures).expect("a line").line
}

#[test]
fn the_line_beside_an_effect_s_picture_says_what_became_of_the_effect() {
    let shared = showing();
    let mut pictures = Pictures::default();
    let failed = effect_line(
        &shared,
        &mut pictures,
        "sepia",
        Outcome::Failed("the table is too large".to_owned()),
    );
    assert_eq!(
        failed,
        words::effect_failed("vtlook", "the table is too large").line
    );
    let mut pictures = Pictures::default();
    let names = ["curvature".to_owned(), "glow".to_owned()];
    let left_out = Outcome::LeftOut {
        left_out: names.to_vec(),
        no_gpu: true,
    };
    let no_gpu = effect_line(&shared, &mut pictures, "sepia", left_out);
    assert_eq!(no_gpu, words::effect_left_out("sepia", &names, true).line);
    let left_out = Outcome::LeftOut {
        left_out: names[..1].to_vec(),
        no_gpu: false,
    };
    let mut pictures = Pictures::default();
    let declared = effect_line(&shared, &mut pictures, "sepia", left_out);
    assert_eq!(
        declared,
        words::effect_left_out("sepia", &names[..1], false).line
    );
    // a vtlook drawn whole reads the plain line
    let applied = effect_line(&shared, &mut pictures, "amber", Outcome::Applied);
    assert_eq!(applied, words::effect_vtlook("amber"));
}
