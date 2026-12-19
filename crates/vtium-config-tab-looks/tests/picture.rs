//! The Looks tab's preview as a picture drawn with the look: where this
//! terminal shows pictures, in a vtium console too, the preview's box
//! holds the sample screen drawn in the highlighted look's font set, at
//! its size, in its color scheme's colors and through its vtlook, centred
//! in its frame. The picture follows the
//! draft. Where this terminal shows no pictures, the preview keeps its
//! text, and its line says that pictures need kitty graphics.
//!
//! These run the shell's steps for the preview as the shell does, with
//! the shared pictures: ask, then the cell the font helper gives, then the
//! picture asked for.
//!
//! The open card draws the same sample in its own box. The line above it
//! names the cell and grid, and follows the size list's highlight.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet's note of 2026-12-02: the preview is a picture drawn with the look, with the look's own background.
//! - ADR-1201 D4, "Sizes, live on a vtium console": the preview follows the highlight in a look card's size list.

mod common;

use common::{act, apply, go_to, rows_of, screen};
use vtium_config_core::preview::{Facts, SchemeColors, kitty::Placement, words as preview_words};
use vtium_config_core::specimen::{Filter, Picture, Shot, Summary};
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

/// The change that sets `line` of the look [`LOOK`] to `value`.
fn pick(shared: &Shared, line: Line, value: Option<String>) -> Vec<vtium_config_core::ui::Command> {
    let look = vtium_config_tab_looks::list::look(shared.document().text(), LOOK);
    card::pick(shared, &look.unwrap_or_default(), line, value)
}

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
    let [Effect::Cell { font, height, .. }] = effects.as_slice() else {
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
    assert_eq!(shot.max, shot.display, "the whole sample before fitting");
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
    let show = shown.show.expect("the picture shows");
    let Placement::Pixels(x, y) = show.placement else {
        panic!("known 8×16 cells")
    };
    let (row, col) = place.at();
    let (w, h) = place.max(facts.cell_px);
    assert_eq!(
        u32::try_from(show.at.1 - col).unwrap() * 8 + x,
        (w - show.picture.width) / 2
    );
    assert_eq!(
        u32::try_from(show.at.0 - row).unwrap() * 16 + y,
        (h - show.picture.height) / 2
    );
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
/// set, in the colors of the look.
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
    let made = pick(&shared, Line::Palette, Some("solarized".to_owned()));
    apply(&mut shared, &made);
    let solarized = shot(&tab, &mut shared);
    assert_eq!(solarized.palette, scheme("solarized"));
    assert_ne!(solarized.palette.bg, scheme("legacy").bg);

    let made = pick(&shared, Line::Size, Some("14".to_owned()));
    apply(&mut shared, &made);
    let fourteen = shot(&tab, &mut shared);
    let height = vtium_config_core::specimen::pixel_height(14, shared.machine.dpi);
    assert_eq!((fourteen.font.as_str(), fourteen.height), ("proof", height));

    let builtin = vtium_font_helper::frit::RESERVED[0];
    let made = pick(&shared, Line::FontSet, Some(builtin.to_owned()));
    apply(&mut shared, &made);
    let set = shot(&tab, &mut shared);
    assert_eq!(set.font, builtin);
    assert_eq!(set.palette, scheme("solarized"), "the scheme stays");

    let made = pick(&shared, Line::Vtlook, Some("amber".to_owned()));
    apply(&mut shared, &made);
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

/// The sample size leaves the look at Automatic.
#[test]
fn an_automatic_size_draws_a_sample_without_setting_a_size() {
    let (tab, mut shared) = on_the_look(Live::On, true);
    let made = pick(&shared, Line::Size, Some("0".to_owned()));
    apply(&mut shared, &made);
    let before = shared.document().text().to_owned();
    shared.machine.display = Some((1920, 1080));
    shared.machine.dpi = 144;
    let sample = shot(&tab, &mut shared);
    assert_eq!(sample.font, "proof");
    assert_eq!(sample.height, 27, "the automatic height on this display");
    assert_eq!(shared.document().text(), before);
}

/// The line above the sample, or beside the open size list.
fn sizes_line(tab: &Looks, shared: &mut Shared, cell: Cell) -> String {
    let effects = ask(tab, shared);
    let [Effect::Cell { font, height, .. }] = effects.as_slice() else {
        panic!("the card asks for the font's cell: {effects:?}");
    };
    let facts = facts(shared);
    let mut pictures = std::mem::take(&mut shared.pictures);
    let previewed = tab.preview(shared).expect("a preview");
    let preview = previewed.on(shared, &facts);
    let place = previewed.place.expect("the card's place");
    let answer = pictures.celled(&preview, place, font, *height, Ok((cell, cell.height)));
    if place.area() == (0, 0) {
        assert!(answer.effects.is_empty(), "the size list covers the sample");
    } else {
        let [Effect::Picture(shot)] = answer.effects.as_slice() else {
            panic!("the card asks for its picture: {answer:?}");
        };
        let (width, height) = shot.max;
        pictures.pictured(
            &preview,
            place,
            Ok(Picture {
                width,
                height,
                rgba: vec![0; (width * height * 4) as usize],
            }),
        );
    }
    pictures.line = preview.line(&pictures);
    let line = pictures.line.as_ref().expect("the line").line.clone();
    shared.pictures = pictures;
    line
}

/// The points the tab's preview shows the look at.
fn points(tab: &Looks, shared: &Shared) -> u32 {
    match tab.preview(shared).expect("a preview").shows {
        vtium_config_core::preview::Shows::Size { points, .. } => points,
        other => panic!("{other:?}"),
    }
}

/// On a look's open card, in a vtium console that shows pictures and in
/// another terminal that does, the line under the card's lines names the
/// cell and the grid of the look's size; with the size list open, the
/// line follows the highlighted size and shows beside the list, which
/// covers the card's own line. The maintainer found on the VT tour page
/// of a look's sizes that the card named them nowhere.
#[test]
fn a_look_s_card_names_the_cell_and_grid_of_its_size_and_of_the_size_its_list_highlights() {
    for live in [Live::On, Live::NotVtium] {
        let (mut tab, mut shared) = on_the_look(live, true);
        act(&mut tab, &shared, "enter.view.looks");
        common::card_line(&mut tab, &shared, vtium_config_tab_looks::card::Line::Size);
        screen(&tab, &shared, 100, 30, true);
        assert_eq!(points(&tab, &shared), 11);
        let cell = Cell {
            width: 10,
            height: 22,
        };
        let line = sizes_line(&tab, &mut shared, cell);
        assert!(
            line.contains("at 11 pt") && line.contains("10×22 px character cells"),
            "{live:?}: {line}"
        );
        let rows = rows_of(&screen(&tab, &shared, 100, 30, true));
        let head: String = line.chars().take(40).collect();
        assert!(
            rows.iter().any(|r| r.trim_start().starts_with(&head)),
            "{live:?}: the card's line\n{}",
            rows.join("\n")
        );
        // the size list: the line follows its highlight, beside the list
        act(&mut tab, &shared, "enter.layer.look");
        act(&mut tab, &shared, "up.layer.list");
        let at = points(&tab, &shared);
        assert!(at > 0 && at != 11, "{live:?}: {at}");
        let line = sizes_line(
            &tab,
            &mut shared,
            Cell {
                width: 9,
                height: 20,
            },
        );
        assert!(line.contains(&format!("at {at} pt")), "{live:?}: {line}");
        let rows = rows_of(&screen(&tab, &shared, 100, 30, true));
        let first = line.split_whitespace().next().expect("a word");
        assert!(
            rows.iter()
                .any(|r| r.contains(&format!("│  {first}")) && r.contains("○ ")),
            "{live:?}: the line beside the list\n{}",
            rows.join("\n")
        );
    }
}

/// A picture asked for the Looks list's box that comes once the look's
/// card is open is discarded. The card needs a picture of its own size.
#[test]
fn a_picture_that_comes_after_the_card_opens_is_not_shown_over_it() {
    let (mut tab, mut shared) = on_the_look(Live::NotVtium, true);
    let effects = ask(&tab, &mut shared);
    let [Effect::Cell { font, height, .. }] = effects.as_slice() else {
        panic!("the list asks for the font's cell: {effects:?}");
    };
    let facts = facts(&shared);
    let mut pictures = std::mem::take(&mut shared.pictures);
    let previewed = tab.preview(&shared).expect("a preview");
    let preview = previewed.on(&shared, &facts);
    let place = previewed.place.expect("the box");
    let cell = Cell {
        width: 8,
        height: 16,
    };
    let answer = pictures.celled(&preview, place, font, *height, Ok((cell, 16)));
    let [Effect::Picture(shot)] = answer.effects.as_slice() else {
        panic!("the list asks for its picture: {answer:?}");
    };
    let (width, height) = shot.max;
    shared.pictures = pictures;
    // the card opens while the picture is drawn
    act(&mut tab, &shared, "enter.view.looks");
    let mut pictures = std::mem::take(&mut shared.pictures);
    let previewed = tab.preview(&shared).expect("the card's preview");
    let preview = previewed.on(&shared, &facts);
    let place = previewed.place.expect("the card's place");
    let asked = pictures.ask(&preview, place);
    assert!(asked.effects.is_empty(), "one step at a time: {asked:?}");
    let shown = pictures.pictured(
        &preview,
        place,
        Ok(Picture {
            width,
            height,
            rgba: vec![0; (width * height * 4) as usize],
        }),
    );
    assert!(
        shown.show.is_none(),
        "the list picture would cover the card"
    );
    let next = pictures.ask(&preview, place);
    assert!(
        matches!(next.effects.as_slice(), [Effect::Cell { .. }]),
        "the card asks for its cell: {next:?}"
    );
    shared.pictures = pictures;
}

/// Where this terminal shows no pictures, in a vtium console and in
/// another terminal, a look's open card asks for the font helper's summary
/// of its font set at its size, and its line names the cell and the grid
/// that summary gives, without the words about pictures that the list's
/// box carries.
#[test]
fn without_pictures_a_look_s_card_names_the_cell_and_grid_of_its_size() {
    for live in [Live::On, Live::NotVtium] {
        let (mut tab, mut shared) = on_the_look(live, false);
        act(&mut tab, &shared, "enter.view.looks");
        screen(&tab, &shared, 100, 30, true);
        let effects = ask(&tab, &mut shared);
        let [Effect::Summary { font, height }] = effects.as_slice() else {
            panic!("{live:?}: the card asks for the summary: {effects:?}");
        };
        let summary = Summary {
            cell: Cell {
                width: 10,
                height: 22,
            },
            grid: Some((192, 49)),
            covered: 40,
            of: 51,
            script: None,
        };
        let facts = facts(&shared);
        let mut pictures = std::mem::take(&mut shared.pictures);
        pictures.summarized(font.clone(), *height, Ok(summary));
        let previewed = tab.preview(&shared).expect("a preview");
        let preview = previewed.on(&shared, &facts);
        pictures.line = preview.line(&pictures);
        shared.pictures = pictures;
        let line = shared
            .pictures
            .line
            .as_ref()
            .expect("the line")
            .line
            .clone();
        assert_eq!(
            line, "proof at 11 pt: 10×22 px character cells, 192×49 characters.",
            "{live:?}"
        );
        let rows = rows_of(&screen(&tab, &shared, 100, 30, true));
        assert!(
            rows.iter().any(|r| r.trim() == line),
            "{live:?}\n{}",
            rows.join("\n")
        );
    }
}

#[test]
fn the_font_picker_shows_a_sample_even_when_the_look_uses_automatic_size() {
    let (mut tab, mut shared) = on_the_look(Live::NotVtium, true);
    let made = pick(&shared, Line::Size, Some("0".to_owned()));
    apply(&mut shared, &made);
    act(&mut tab, &shared, "enter.view.looks");
    common::card_line(&mut tab, &shared, Line::Font);
    act(&mut tab, &shared, "enter.layer.look");
    screen(&tab, &shared, 100, 30, true);
    shot(&tab, &mut shared);
}

/// The sample follows the pick before Save, even at Automatic size.
#[test]
fn the_open_card_draws_the_font_just_picked() {
    for live in [Live::On, Live::NotVtium] {
        let (mut tab, mut shared) = on_the_look(live, true);
        let made = pick(&shared, Line::Size, Some("0".to_owned()));
        apply(&mut shared, &made);
        act(&mut tab, &shared, "enter.view.looks");
        common::card_line(&mut tab, &shared, Line::Font);
        act(&mut tab, &shared, "enter.layer.look");
        let family = "Cullet Mono";
        common::type_in(&mut tab, &shared, "char.typing.search", family);
        let file = tab.preview(&shared).expect("picker").font.expect("file");
        assert!(file.ends_with("cullet-mono.otf"));
        let made = act(&mut tab, &shared, "enter.typing.search.list");
        apply(&mut shared, &made);
        let rows = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
        assert!(!rows.contains(words::SAMPLE_TITLE), "{rows}");
        let picked = shot(&tab, &mut shared);
        let sets = &shared.document().content().font_sets.kept;
        assert_eq!(
            picked.draft.as_deref(),
            sets.get(&picked.font).map(String::as_str)
        );
        assert!(
            picked
                .draft
                .as_deref()
                .is_some_and(|text| text.contains(&format!("source=font:{family}"))),
            "{:?}",
            picked.draft
        );
    }
}

#[test]
fn the_highlighted_look_uses_the_console_groups_density_before_its_own() {
    use vtium_config_core::document::{Change, Edit};
    let (tab, mut shared) = on_the_look(Live::On, true);
    shared.machine.head = Some("desk".into());
    shared.machine.dpi = 69;
    let text = shared
        .document()
        .text()
        .replace("font-size = 11", "font-size = 13\ndisplay-dpi = 142");
    for (group, pixels) in [("", 26), ("display-dpi = 96\n", 17)] {
        let draft = text.replace("look = big", &format!("{group}look = big"));
        shared
            .change(Change::new("Density", Edit::Text(draft)))
            .expect("a draft");
        shared.pictures = Default::default();
        let effects = ask(&tab, &mut shared);
        assert!(
            matches!(effects.as_slice(), [Effect::Cell { height, .. }] if *height == pixels),
            "{effects:?}"
        );
    }
}
