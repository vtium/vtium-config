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
    let installed = tab.installed(&shared);
    let family = installed
        .families
        .iter()
        .find(|f| !f.files.is_empty() && !f.kbd)
        .unwrap()
        .name
        .clone();
    type_in(&mut tab, &shared, "char.typing.search", &family);
    let drawn = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    assert!(drawn.contains(&family), "{drawn}");
    let made = act(&mut tab, &shared, "enter.typing.search.list");
    assert_eq!(tab.node(), "looks.look");
    let said: Vec<&str> = made
        .iter()
        .filter_map(|c| match c {
            Command::Change(UiChange::Say(m)) => Some(m.line.as_str()),
            _ => None,
        })
        .collect();
    assert!(said.iter().any(|s| s.contains(&family)), "{look}: {made:?}");
    assert_eq!(
        one_change(&made).name,
        vtium_config_core::fontpick::words::font_of_look(&look, &family)
    );
}

#[test]
fn a_home_font_asks_first_and_one_undo_takes_back_the_pick_and_install() {
    use vtium_config_core::{fixture, fontpick, ui::Request};

    let mut shared = fixture::padnoir::shared();
    let folder = std::path::Path::new("/nonexistent/vtium-fixture/system-fonts");
    let mut reads = shared.fonts.reads().unwrap().clone();
    reads.system_fonts = Some(folder.to_owned());
    shared.read_fonts(reads);
    let before = shared.document().content().clone();
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 80, 25, true);
    go_to(&mut tab, &shared, a_look);
    act(&mut tab, &shared, "enter.view.looks");
    common::card_line(&mut tab, &shared, Line::Font);
    act(&mut tab, &shared, "enter.layer.look");
    type_in(&mut tab, &shared, "char.typing.search", "Mine");
    let asked = act(&mut tab, &shared, "enter.typing.search.list");
    let [Command::Request(Request::Ask { question, then })] = asked.as_slice() else {
        panic!("{asked:?}");
    };
    assert_eq!(
        *question,
        fontpick::words::install_for_everyone("Mine", &[])
    );
    let made = tab.update(&shared, then.clone());
    common::apply(&mut shared, &made);
    assert_eq!(tab.node(), "looks.look");
    let after = shared.document().content();
    assert_eq!(
        after.active.install_of(fixture::found::OWN_FONT.as_ref()),
        Some(folder.join("Mine-Regular.ttf").as_path())
    );
    assert_ne!(after.text, before.text);
    shared.undo();
    assert_eq!(shared.document().content(), &before);
}
