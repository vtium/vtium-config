//! The Looks tab's preview as a picture drawn with the look: where this
//! terminal shows pictures, in a vtium console too, the preview's box
//! holds the sample screen drawn in the highlighted look's font set, at
//! its size, in its color scheme's colors and through its vtlook, filling
//! the box on the scheme's own background. The picture follows the
//! draft. Where this terminal shows no pictures, the preview keeps its
//! text, and its line says that pictures need kitty graphics.
//!
//! These run the shell's steps for the preview as the shell does, with
//! the shared pictures: ask, then the cell the font helper gives, then the
//! picture asked for.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet's note of 2026-12-02: the preview is a picture drawn with the look, with the look's own background.

mod common;

use common::{apply, go_to, rows_of, screen};
use vtium_config_core::preview::{Facts, SchemeColors, words as preview_words};
use vtium_config_core::specimen::{Filter, Picture, Shot};
use vtium_config_core::ui::{Effect, Live, Shared};
use vtium_config_tab_looks::card::{self, Line};
use vtium_config_tab_looks::list::Item;
use vtium_config_tab_looks::{Looks, words};
use vtium_config_widgets::tab::Tab;
use vtium_font::Cell;
use vtium_term::Palette;

/// The look of the screen map's machine, which leaves its color scheme
/// and its vtlook to vtium.conf.
const LOOK: &str = "big";

/// A terminal of 100×30 cells of 8×16 pixels.
fn facts(shared: &Shared) -> Facts {
    Facts::of(&shared.machine, (100, 30), Some((8, 16)), true, None)
}

/// The screen map's machine, in a terminal that is a vtium console when
/// `live` says so and shows pictures where `graphics` holds, with the
/// tab on the look drawn at 100×30.
fn on_the_look(live: Live, graphics: bool) -> (Looks, Shared) {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    shared.console.live = live;
    shared.console.graphics = graphics;
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    go_to(
        &mut tab,
        &shared,
        |i| matches!(i, Item::Look(n) if n == LOOK),
    );
    screen(&tab, &shared, 100, 30, true);
    (tab, shared)
}

/// What the shell asks first for the tab's preview: the effects of
/// [`vtium_config_core::preview::Pictures::ask`], kept in the shared
/// pictures, with the line beside the preview set as the shell sets it.
fn ask(tab: &Looks, shared: &mut Shared) -> Vec<Effect> {
    let facts = facts(shared);
    let mut pictures = std::mem::take(&mut shared.pictures);
    let previewed = tab.preview(shared).expect("a preview");
    let preview = previewed.on(shared, &facts);
    let place = previewed.place.expect("room for the preview");
    let answer = pictures.ask(&preview, place);
    pictures.line = preview.line(&pictures);
    shared.pictures = pictures;
    answer.effects
}

/// The picture the shell asks for once the font helper gives the cell
/// [`ask`] asked for, 8×16 at the face's height: the shot of the sample
/// screen. Panics where the preview asks for no picture.
fn shot(tab: &Looks, shared: &mut Shared) -> Shot {
    let effects = ask(tab, shared);
    let [Effect::Cell { font, height }] = effects.as_slice() else {
        panic!("the preview asks for the font's cell: {effects:?}");
    };
    let facts = facts(shared);
    let mut pictures = std::mem::take(&mut shared.pictures);
    let previewed = tab.preview(shared).expect("a preview");
    let preview = previewed.on(shared, &facts);
    let place = previewed.place.expect("room for the preview");
    let cell = Cell {
        width: 8,
        height: 16,
    };
    let answer = pictures.celled(&preview, place, font, *height, Ok((cell, 16)));
    let [Effect::Picture(shot)] = answer.effects.as_slice() else {
        panic!("the cell asks for the picture of the sample: {answer:?}");
    };
    assert_eq!(shot.max, place.max(facts.cell_px), "the box's pixels");
    // the picture comes, so the next change asks for the next
    let (width, height) = shot.max;
    let shown = pictures.pictured(
        &preview,
        place,
        Ok(Picture {
            width,
            height,
            rgba: vec![0; (width * height * 4) as usize],
        }),
    );
    let at = shown.show.expect("the picture shows").at;
    assert_eq!(at, place.at(), "from the box's top left");
    shared.pictures = pictures;
    shot.clone()
}

/// The built-in scheme `name`'s colors.
fn scheme(name: &str) -> SchemeColors {
    SchemeColors::of(&Palette::named(name).expect("a built-in scheme"))
}

/// In a vtium console that shows pictures, and in another terminal that
/// does, the preview under the look's card is the place of a picture
/// titled for the look, with none of the console's own text in it, and
/// the shell asks for a picture of the sample screen in the look's font
/// set, filling the box on the look's scheme's background, not the grey
/// paper of the Fonts tab's specimen.
#[test]
fn where_pictures_show_the_look_s_preview_is_a_picture_drawn_with_the_look() {
    for live in [Live::On, Live::NotVtium] {
        let (tab, mut shared) = on_the_look(live, true);
        let rows = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
        assert!(rows.contains(words::LOOK_PICTURE_TITLE), "{live:?}\n{rows}");
        assert!(!rows.contains(words::SAMPLE_TITLE), "{live:?}\n{rows}");
        assert!(!rows.contains("user@desk"), "{live:?}\n{rows}");
        let shot = shot(&tab, &mut shared);
        assert_eq!(shot.font, "proof", "{live:?}: the look's font set");
        assert!(shot.fill, "{live:?}: the picture fills the box");
        // the screen map's machine names no scheme, so the look is drawn
        // in vtium's default, legacy
        assert_eq!(shot.palette, scheme("legacy"), "{live:?}");
        assert_eq!(shot.filter, None, "{live:?}: No filter");
        assert!(
            shot.screen
                .first()
                .is_some_and(|r| r.iter().any(|s| s.text.contains("user@desk"))),
            "{live:?}: the sample screen"
        );
    }
}

/// The picture follows the draft: a change to the look's color scheme,
/// size, font set or vtlook asks for a new picture drawn with it, as the
/// Fonts tab's picture follows its font.
#[test]
fn the_picture_follows_the_look_s_draft() {
    let (tab, mut shared) = on_the_look(Live::On, true);
    shot(&tab, &mut shared);
    apply(
        &mut shared,
        &card::pick(LOOK, Line::Palette, Some("solarized".to_owned())),
    );
    let solarized = shot(&tab, &mut shared);
    assert_eq!(solarized.palette, scheme("solarized"));
    assert_ne!(solarized.palette.bg, scheme("legacy").bg);

    apply(
        &mut shared,
        &card::pick(LOOK, Line::Size, Some("14".to_owned())),
    );
    let fourteen = shot(&tab, &mut shared);
    let height = vtium_config_core::specimen::pixel_height(14, shared.machine.dpi);
    assert_eq!((fourteen.font.as_str(), fourteen.height), ("proof", height));

    let builtin = vtium_font_helper::frit::RESERVED[0];
    apply(
        &mut shared,
        &card::pick(LOOK, Line::FontSet, Some(builtin.to_owned())),
    );
    let set = shot(&tab, &mut shared);
    assert_eq!(set.font, builtin);
    assert_eq!(set.palette, scheme("solarized"), "the scheme stays");

    apply(
        &mut shared,
        &card::pick(LOOK, Line::Vtlook, Some("amber".to_owned())),
    );
    let amber = shot(&tab, &mut shared);
    assert!(
        matches!(&amber.filter, Some(f) if matches!(&f.filter, Filter::Vtlook { name, .. } if name == "amber")),
        "{:?}",
        amber.filter
    );
}

/// On a font set, the preview is the font set's picture, titled for the
/// font set, drawn in vtium.conf's colors.
#[test]
fn a_font_set_s_preview_is_a_picture_drawn_with_the_font_set() {
    let (mut tab, mut shared) = on_the_look(Live::On, true);
    go_to(
        &mut tab,
        &shared,
        |i| matches!(i, Item::FontSet(n) if n == "proof"),
    );
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    assert!(rows.contains(words::SET_PICTURE_TITLE), "{rows}");
    assert!(!rows.contains("user@desk"), "{rows}");
    let shot = shot(&tab, &mut shared);
    assert_eq!(shot.font, "proof");
    assert!(shot.fill);
    assert_eq!(shot.palette, scheme("legacy"));
}

/// In a vtium console that shows no pictures, the preview keeps the
/// console's own text, the sample screen in its current font, asks the
/// font helper for nothing, and its line says that pictures need a
/// terminal with kitty graphics, with the whole reason behind F1.
#[test]
fn a_vtium_console_that_shows_no_pictures_keeps_its_own_text_and_says_why() {
    let (tab, mut shared) = on_the_look(Live::On, false);
    assert!(ask(&tab, &mut shared).is_empty());
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    assert!(rows.contains(words::SAMPLE_TITLE), "{rows}");
    assert!(rows.contains("user@desk"), "{rows}");
    assert!(!rows.contains(words::LOOK_PICTURE_TITLE), "{rows}");
    let line = shared
        .pictures
        .line
        .clone()
        .expect("a line beside the preview");
    assert_eq!(line.line, preview_words::LOOK_NO_PICTURES);
    assert!(rows.contains(preview_words::LOOK_NO_PICTURES), "{rows}");
    let text = tab.full_text(&shared).expect("F1's text");
    assert!(text.contains("kitty graphics"), "{text}");
}

/// A look at an automatic size has no picture, so a vtium console that
/// shows pictures draws the sample as its own text there, and its line
/// says when a size applies.
#[test]
fn an_automatic_size_keeps_the_console_s_own_text() {
    let (tab, mut shared) = on_the_look(Live::On, true);
    apply(
        &mut shared,
        &card::pick(LOOK, Line::Size, Some("0".to_owned())),
    );
    assert!(ask(&tab, &mut shared).is_empty());
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    assert!(rows.contains(words::SAMPLE_TITLE), "{rows}");
    assert!(rows.contains("user@desk"), "{rows}");
    let line = shared
        .pictures
        .line
        .clone()
        .expect("a line beside the preview");
    assert_eq!(line.line, preview_words::CONSOLE_SIZE_CAPTION);
}
