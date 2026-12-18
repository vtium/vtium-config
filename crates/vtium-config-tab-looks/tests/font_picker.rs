//! The Looks tab of the fonts and looks page: the font sets wait in a
//! closed section at the end of the list, which the highlight opens; a
//! look's card shows the font set behind More details; and the card's
//! Font line opens the font picker, whose Enter gives the look the font
//! as one change.
//!
//! References:
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "How do I switch my console to a font I name?" and "The screens".
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rules 13 and 20.

#![expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test fails by panicking"
)]

mod common;

use common::{act, go_to, machines, one_change, rows_of, screen, type_in};
use vtium_config_core::ui::{Change as UiChange, Command};
use vtium_config_tab_looks::Looks;
use vtium_config_tab_looks::card::Line;
use vtium_config_tab_looks::list::{self, Item};
use vtium_config_tab_looks::words;
use vtium_config_widgets::tab::Tab;

/// The first look of the configuration's own.
fn a_look(i: &Item) -> bool {
    matches!(i, Item::Look(n) if list::builtin(n).is_none())
}

// The list ends its looks with the closed section's line, and shows no
// font set until the highlight reaches that line, which opens it. Enter
// on the line closes it again.
#[test]
fn the_font_sets_wait_in_a_closed_section_that_the_highlight_opens() {
    for (machine, build) in machines() {
        let shared = build();
        let mut tab = Looks::new(true);
        screen(&tab, &shared, 100, 30, true);
        assert!(!tab.parts(), "{machine}");
        let set = list::items(&shared)
            .into_iter()
            .find_map(|i| match i {
                Item::FontSet(n) => Some(n),
                _ => None,
            })
            .unwrap();
        // the last look, then Down onto the section's line
        let items = list::items(&shared);
        let at = items.iter().position(|i| *i == Item::Section).unwrap();
        go_to(&mut tab, &shared, |i| Some(i) == items.get(at - 1));
        assert!(!tab.parts(), "{machine}");
        act(&mut tab, &shared, "down.view");
        assert_eq!(tab.highlighted(&shared), Some(Item::Section), "{machine}");
        assert!(tab.parts(), "{machine}: the highlight opens the section");
        act(&mut tab, &shared, "down.view");
        assert_eq!(
            tab.highlighted(&shared),
            Some(Item::FontSet(set.clone())),
            "{machine}"
        );
        let drawn = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
        assert!(drawn.contains(&format!("   {set}")), "{machine}:\n{drawn}");
        act(&mut tab, &shared, "up.view");
        act(&mut tab, &shared, "enter.view.looks");
        assert!(!tab.parts(), "{machine}: Enter closes the section");
    }
}

// A look's card shows its font, and More details opens the font set, the
// pointer theme and the smallest cell under it.
#[test]
fn more_details_opens_the_font_set_on_a_look_s_card() {
    for (machine, build) in machines() {
        let shared = build();
        let mut tab = Looks::new(true);
        screen(&tab, &shared, 100, 30, true);
        go_to(&mut tab, &shared, a_look);
        act(&mut tab, &shared, "enter.view.looks");
        let drawn = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
        assert!(drawn.contains(words::MORE_DETAILS), "{machine}:\n{drawn}");
        assert!(!drawn.contains(words::LINE_FONT_SET), "{machine}:\n{drawn}");
        common::card_line(&mut tab, &shared, Line::FontSet);
        assert_eq!(tab.card().unwrap().line(), Some(Line::FontSet));
        let drawn = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
        assert!(drawn.contains(words::LINE_FONT_SET), "{machine}:\n{drawn}");
        assert!(drawn.contains(words::FONTS_BY_ROLE), "{machine}:\n{drawn}");
    }
}

// Enter on the card's Font line opens the font picker, typing narrows its
// fonts to those whose names match, Esc goes back to the card unchanged,
// and Enter gives the look the highlighted font as one change, with the
// message line naming it.
#[test]
fn the_font_line_opens_the_picker_and_enter_gives_the_look_the_font() {
    let shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    go_to(&mut tab, &shared, a_look);
    let Some(Item::Look(look)) = tab.highlighted(&shared) else {
        panic!("a look is highlighted");
    };
    act(&mut tab, &shared, "enter.view.looks");
    act(&mut tab, &shared, "down.layer.look");
    act(&mut tab, &shared, "enter.layer.look");
    assert_eq!(tab.node(), "any.search.list");
    assert!(act(&mut tab, &shared, "esc.typing.search.list").is_empty());
    assert_eq!(tab.node(), "looks.look");
    act(&mut tab, &shared, "enter.layer.look");
    let family = "Cullet Mono";
    type_in(&mut tab, &shared, "char.typing.search", family);
    let drawn = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    assert!(drawn.contains(family), "{drawn}");
    let made = act(&mut tab, &shared, "enter.typing.search.list");
    assert_eq!(tab.node(), "looks.look");
    let said: Vec<&str> = made
        .iter()
        .filter_map(|c| match c {
            Command::Change(UiChange::Say(m)) => Some(m.line.as_str()),
            _ => None,
        })
        .collect();
    assert!(said.iter().any(|s| s.contains(family)), "{look}: {made:?}");
    assert_eq!(
        one_change(&made).name,
        vtium_config_core::fontpick::words::font_of_look(&look, family)
    );
}

#[test]
fn looks_offers_ready_text_fonts_and_leaves_activation_to_fonts() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    // A collection with text only in its second face cannot draw the
    // sample, which reads face zero.
    let path = std::path::PathBuf::from("/usr/share/fonts/TTF/DejaVuSansMono.ttf");
    let mut described = vtium_config_core::fixture::found::described(&path);
    if let vtium_config_core::discover::Described::Font(details) = &mut described {
        let mut icons = details.faces.first().unwrap().clone();
        icons.coverage.clear();
        details.faces.insert(0, icons);
    }
    shared.found.fonts.describe(vec![(path, described)]);
    shared.refresh_fonts();
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 80, 25, true);
    go_to(&mut tab, &shared, a_look);
    act(&mut tab, &shared, "enter.view.looks");
    common::card_line(&mut tab, &shared, Line::Font);
    act(&mut tab, &shared, "enter.layer.look");
    let drawn = rows_of(&screen(&tab, &shared, 80, 25, true)).join("\n");
    assert!(drawn.contains("Cullet Mono"), "{drawn}");
    assert!(
        !drawn.contains("DejaVu")
            && !drawn.contains("Mine")
            && !drawn.contains("Terminus")
            && !drawn.contains("Noto Color Emoji"),
        "{drawn}"
    );
    type_in(&mut tab, &shared, "char.typing.search", "Mine");
    let drawn = rows_of(&screen(&tab, &shared, 80, 25, true)).join("\n");
    assert!(drawn.contains(words::NO_READY_FONT), "{drawn}");
    assert!(!drawn.contains(words::SAMPLE_TITLE), "{drawn}");
    assert!(tab.preview(&shared).is_none());
    assert!(act(&mut tab, &shared, "enter.typing.search.list").is_empty());
}

#[test]
fn the_picker_keeps_the_search_as_the_font_helper_answers() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let fonts = std::mem::replace(
        &mut shared.found.fonts,
        vtium_config_core::fixture::found::padnoir_fonts(),
    );
    shared.refresh_fonts();
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 80, 25, true);
    go_to(&mut tab, &shared, a_look);
    act(&mut tab, &shared, "enter.view.looks");
    common::card_line(&mut tab, &shared, Line::Font);
    act(&mut tab, &shared, "enter.layer.look");
    type_in(&mut tab, &shared, "char.typing.search", "Cullet");
    let waiting = rows_of(&screen(&tab, &shared, 80, 25, true)).join("\n");

    shared.found.fonts = fonts;
    shared.refresh_fonts();
    let file = tab.preview(&shared).unwrap().font.unwrap();
    assert!(file.ends_with("/cullet-mono.otf"), "{file}");
    let drawn = rows_of(&screen(&tab, &shared, 80, 25, true)).join("\n");
    assert!(
        drawn.contains("Cullet Mono") && !drawn.contains("DejaVu"),
        "{drawn}"
    );
    assert!(waiting.contains(words::READING_FONTS), "{waiting}");
}

/// Only the plain variant is active. The sample and the font set must
/// use that variant even though the scan also found Mono.
#[test]
fn an_inactive_mono_variant_does_not_hide_the_active_family() {
    use vtium_config_core::discover::Described;
    use vtium_config_core::fixture;
    let mut shared = fixture::padnoir::shared();
    let plain = std::path::PathBuf::from("/usr/share/fonts/TTF/DejaVuSansMono.ttf");
    let inactive = std::path::PathBuf::from("/usr/share/fonts/misc/ter-u16n.otb");
    let variant = |name: &str| {
        let Described::Font(mut details) = fixture::found::described(&plain) else {
            panic!("the fixture holds an outline font");
        };
        details.faces.first_mut().unwrap().family = name.to_owned();
        Described::Font(details)
    };
    let family = "Monoid Nerd Font";
    shared.found.fonts.describe(vec![
        (plain.clone(), variant(family)),
        (inactive, variant("Monoid Nerd Font Mono")),
    ]);
    shared.refresh_fonts();
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    go_to(&mut tab, &shared, a_look);
    act(&mut tab, &shared, "enter.view.looks");
    common::card_line(&mut tab, &shared, Line::Font);
    act(&mut tab, &shared, "enter.layer.look");
    type_in(&mut tab, &shared, "char.typing.search", family);
    let sample = tab.preview(&shared).and_then(|p| p.font);
    assert_eq!(sample.as_deref(), plain.to_str());
    let made = act(&mut tab, &shared, "enter.typing.search.list");
    common::apply(&mut shared, &made);
    let sets = &shared.document().content().font_sets.kept;
    assert!(
        sets.values()
            .any(|text| text.lines().any(|l| l == "source=font:Monoid Nerd Font")),
        "{sets:?}"
    );
}
