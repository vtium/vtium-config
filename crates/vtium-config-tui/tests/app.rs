//! The shell's tests: the App driven with two stand-in tabs over the
//! screen map's machine and the large machine, at 100×30 and at 80×25. A
//! key or a click goes in, and the test reads the state, the screen and
//! the effects that come out. Each row of ADR-1403 D11's key table that
//! the shell owns has a test here, named by the row.
//!
//! The screens are kept as snapshots under `tests/snapshots/`, each with
//! a grid of the attributes every cell keeps without color.
//! `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-tui --test app`
//! writes them again.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use common::{Machine, SIZES, alt, click, draw, keys, locate, plain, press, text};
use vtium_config_core::ui::{Action, Carries, Effect, Op};
use vtium_config_tui::app::update::{Route, route};
use vtium_config_tui::app::{Event, words as words_app};
use vtium_config_tui::menus::words;
use vtium_config_tui::nav::menus::Which;
use vtium_config_widgets::frame::Mode;
use vtium_config_widgets::keys::{Code, Key};

const MAP: (u16, u16) = (100, 30);

fn count(app: &vtium_config_tui::app::App) -> usize {
    app.shared().document().count()
}

fn message(app: &vtium_config_tui::app::App) -> Option<String> {
    app.shared().message.as_ref().map(|m| m.line.clone())
}

fn last(log: &common::Log) -> Option<Action> {
    log.borrow().last().cloned()
}

/// What the open document counts against, as the loop reads it again.
fn installed(app: &vtium_config_tui::app::App) -> vtium_config_core::document::Installed {
    app.shared().document().installed().clone()
}

/// The undo steps the desk keeps beside the open draft.
fn steps(app: &vtium_config_tui::app::App) -> Option<vtium_config_core::document::History> {
    let documents = &app.shared().documents;
    documents
        .desk()
        .steps(documents.document().name())
        .expect("the steps read")
}

/// `[q]` on the quit question, which has the loop read the installed files
/// again, then the loop's answer, `read`: what Quit and discard does then.
fn discard(
    app: &mut vtium_config_tui::app::App,
    read: Result<vtium_config_core::document::Installed, String>,
) -> Vec<Effect> {
    assert_eq!(
        press(app, Key::char('q')),
        [Effect::Desk(Op::Prepare)],
        "Quit and discard reads the installed files again"
    );
    app.event(Event::Save(vtium_config_tui::save::Came::Read(read)))
}

// The top row's Alt letters, F10 and the menus.

#[test]
fn alt_f_view_opens_the_file_menu_in_either_case() {
    for key in [alt('f'), alt('F')] {
        let (mut app, ..) = common::app(Machine::Map, MAP);
        press(&mut app, key);
        assert_eq!(app.node(), "any.menu.file");
        assert_eq!(app.nav().menu().map(|m| m.which), Some(Which::File));
    }
}

#[test]
fn alt_a_view_opens_the_actions_menu_with_the_tab_s_own_items_after_its_own() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    keys(&mut app, &["Alt-L", "Alt-A"]);
    assert_eq!(app.node(), "any.menu.actions");
    let screen = text(&app);
    for item in [
        words::READ_DEVICES_AGAIN,
        "Install as a system font… · on a font of your own",
        "Picture of the console",
    ] {
        assert!(screen.contains(item), "{item:?} is missing:\n{screen}");
    }
}

#[test]
fn alt_tab_view_goes_to_the_tab_of_its_letter_in_either_case() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, alt('l'));
    assert_eq!(app.nav().tab(), 1);
    press(&mut app, alt('N'));
    assert_eq!(app.nav().tab(), 0);
}

/// A tab's Alt letter works on a level as on a tab, with no Esc first,
/// and the tab keeps the level open, so going back finds it.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 11.
#[test]
fn alt_tab_layer_goes_to_the_tab_and_the_level_stays_open_in_its_tab() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, plain(Code::Enter));
    assert_eq!(app.node(), "fonts.font");
    press(&mut app, alt('l'));
    assert_eq!(app.nav().tab(), 1, "the Alt letter acts on a level");
    assert_eq!(app.node(), "looks");
    press(&mut app, alt('n'));
    assert_eq!(app.node(), "fonts.font", "the Fonts tab kept its level");
}

/// File, Actions and the Problems list open over a level from the top
/// row's Alt letters and clicks, and the level stays under them.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 11.
#[test]
fn the_top_row_s_menus_and_counts_open_over_a_level() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, plain(Code::Enter));
    press(&mut app, alt('f'));
    assert_eq!(app.node(), "any.menu.file");
    keys(&mut app, &["Esc"]);
    assert_eq!(app.node(), "fonts.font");
    press(&mut app, alt('a'));
    assert_eq!(app.node(), "any.menu.actions");
    keys(&mut app, &["Esc"]);
    let (x, y) = locate(&app, "File");
    click(&mut app, x, y);
    assert_eq!(app.node(), "any.menu.file");
    keys(&mut app, &["Esc"]);
    let (x, y) = locate(&app, "not saved");
    click(&mut app, x, y);
    assert_eq!(app.node(), "any.changes");
    keys(&mut app, &["Esc"]);
    assert_eq!(app.node(), "fonts.font");
}

/// Under a kept filter, a click on the top row does what the tab's own
/// click does, as a key does there: a tab's name goes to that tab, a
/// menu's name opens its menu, and a count opens its list.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 11.
#[test]
fn the_top_row_s_clicks_act_under_a_kept_filter() {
    let filtered = || {
        let (mut app, ..) = common::app(Machine::Map, MAP);
        press(&mut app, Key::char('?'));
        for c in "Mono".chars() {
            press(&mut app, Key::char(c));
        }
        press(&mut app, plain(Code::Enter));
        assert_eq!(app.node(), "any.filter");
        app
    };
    let mut app = filtered();
    let (x, y) = locate(&app, "Looks");
    click(&mut app, x, y);
    assert_eq!(app.nav().tab(), 1, "a click on a tab's name");
    let mut app = filtered();
    let (x, y) = locate(&app, "File");
    click(&mut app, x, y);
    assert_eq!(app.node(), "any.menu.file", "a click on a menu's name");
    let mut app = filtered();
    let (x, y) = locate(&app, "not saved");
    click(&mut app, x, y);
    assert_eq!(app.node(), "any.changes", "a click on a count");
}

/// A sheet over the tabs and a value being typed take no Alt letter of
/// the top row: the sheet lies over every tab, and a value is typed.
#[test]
fn alt_tab_does_nothing_on_a_sheet_or_in_the_search_row() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    let (x, y) = locate(&app, "not saved");
    click(&mut app, x, y);
    assert_eq!(app.node(), "any.changes");
    press(&mut app, alt('l'));
    assert_eq!(app.node(), "any.changes");
    assert_eq!(app.nav().tab(), 0);
    keys(&mut app, &["Esc", "?"]);
    assert_eq!(app.node(), "any.search");
    press(&mut app, alt('l'));
    assert_eq!(app.nav().tab(), 0);
}

#[test]
fn f10_view_opens_the_menu_bar_on_file_and_f10_layer_menu_closes_it() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, plain(Code::F(10)));
    assert_eq!(app.node(), "any.menu.file");
    press(&mut app, plain(Code::F(10)));
    assert_eq!(app.node(), "fonts");
}

/// Esc on a list that a menu opened closes the menu with it, so nothing
/// stays open after the step that needed it; Left closes the list alone.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 12.
#[test]
fn esc_layer_menu_closes_the_submenu_and_the_menu_together() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    for sub in ["o", "h"] {
        keys(&mut app, &["Alt-F", sub]);
        assert!(app.node().starts_with("any.menu.file."), "{}", app.node());
        press(&mut app, Key::ESCAPE);
        assert_eq!(app.node(), "fonts", "Esc on the list of {sub}");
    }
    keys(&mut app, &["Alt-F", "o"]);
    press(&mut app, plain(Code::Left));
    assert_eq!(app.node(), "any.menu.file");
}

/// A key that acts on a line the search found closes the search, so the
/// tab lists every item again; the Fonts tab's own test keeps the
/// highlight on that line once the search closes. A key that only moves
/// keeps the filter.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 12.
#[test]
fn a_key_that_acts_on_a_line_the_search_found_closes_the_search() {
    let (mut app, fonts, _) = common::app(Machine::Map, MAP);
    press(&mut app, Key::char('?'));
    for c in "Unifont".chars() {
        press(&mut app, Key::char(c));
    }
    press(&mut app, plain(Code::Enter));
    assert_eq!(app.node(), "any.filter");
    press(&mut app, plain(Code::Down));
    assert_eq!(app.node(), "any.filter", "a move keeps the filter");
    press(&mut app, Key::char(' '));
    assert_eq!(last(&fonts).map(|a| a.row), Some("space.view.fonts"));
    assert_eq!(app.node(), "fonts", "Space closes the filter");
    assert!(app.nav().search().is_none());
}

/// Only a key that the tab says acted on the highlighted line closes the
/// kept filter: Enter, and a letter that acts there. A key that changes
/// only what the tab shows, as `p` does, and a letter the tab ignores
/// keep the filter, although each reaches the tab.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 12.
#[test]
fn only_a_key_that_acts_on_the_line_closes_the_kept_filter() {
    for (key, row, closes) in [
        (plain(Code::Enter), "enter.view.fonts", true),
        (Key::char('n'), "n.view.fonts", true),
        (Key::char('p'), "p.view.fonts", false),
        (Key::char('r'), "r.view.fonts", false),
    ] {
        let (mut app, fonts, _) = common::app(Machine::Map, MAP);
        press(&mut app, Key::char('?'));
        for c in "Unifont".chars() {
            press(&mut app, Key::char(c));
        }
        press(&mut app, plain(Code::Enter));
        assert_eq!(app.node(), "any.filter");
        press(&mut app, key);
        assert_eq!(last(&fonts).map(|a| a.row), Some(row));
        assert_eq!(app.nav().search().is_none(), closes, "{row}");
    }
}

/// A click on a line the search found: the first highlights the line and
/// keeps the kept filter, and a click on the highlighted line acts on it,
/// as Enter does, and closes the filter.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 12.
#[test]
fn a_click_that_acts_on_the_line_closes_the_kept_filter_and_a_first_click_keeps_it() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, Key::char('?'));
    for c in "Mono".chars() {
        press(&mut app, Key::char(c));
    }
    press(&mut app, plain(Code::Enter));
    assert_eq!(app.node(), "any.filter");
    let (x, y) = locate(&app, "Cullet Mono");
    click(&mut app, x, y);
    assert_eq!(app.node(), "any.filter", "the first click highlights");
    assert!(app.nav().search().is_some());
    click(&mut app, x, y);
    assert!(app.nav().search().is_none(), "the second click acts");
}

/// Ctrl+R opens History from a tab, a level and a sheet, with the newest
/// snapshot highlighted, and File's menu shows the key beside History.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/gaps.md, installing and
///   putting back 1.
#[test]
fn ctrl_r_view_opens_history_from_every_screen() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    for (before, at) in [
        (&[][..], "fonts"),
        (&["Enter"][..], "fonts.font"),
        (&["Esc", "Alt-P"][..], "any.problems"),
    ] {
        keys(&mut app, before);
        assert_eq!(app.node(), at);
        press(&mut app, Key::ctrl('r'));
        assert_eq!(app.node(), "any.menu.file.history", "Ctrl+R on {at}");
        let screen = text(&app);
        assert!(
            screen.contains("History") && screen.contains("Ctrl+R ›"),
            "{screen}"
        );
        let sub = app.nav().menu().and_then(|m| m.sub);
        assert_eq!(
            sub.and_then(|s| s.highlight),
            Some(0),
            "the newest snapshot"
        );
        press(&mut app, Key::ESCAPE);
        assert_eq!(app.node(), at, "Esc goes back to {at}");
    }
}

#[test]
fn updown_layer_menu_moves_past_separators_and_greyed_items() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    // the screen map's document has a step neither to undo nor to redo,
    // so New is the first item that acts
    press(&mut app, alt('f'));
    let at = |app: &vtium_config_tui::app::App| app.nav().menu().and_then(|m| m.highlight);
    assert_eq!(at(&app), Some(0), "New");
    press(&mut app, plain(Code::Down));
    assert_eq!(at(&app), Some(1), "Open");
    press(&mut app, plain(Code::Down));
    assert_eq!(at(&app), Some(6), "Save…, past the greyed Undo and Redo");
    press(&mut app, plain(Code::Down));
    assert_eq!(at(&app), Some(7), "File › Show changes");
    press(&mut app, plain(Code::Down));
    assert_eq!(at(&app), Some(8), "Problems");
    press(&mut app, plain(Code::Down));
    assert_eq!(at(&app), Some(9), "File › Edit as text…");
    press(&mut app, plain(Code::Down));
    assert_eq!(at(&app), Some(11), "Revert to saved, past the separator");
    press(&mut app, plain(Code::Down));
    assert_eq!(at(&app), Some(12), "History");
    press(&mut app, plain(Code::Down));
    assert_eq!(at(&app), Some(14), "Quit");
    press(&mut app, plain(Code::Down));
    assert_eq!(at(&app), Some(0), "round to New");
    press(&mut app, plain(Code::Up));
    assert_eq!(at(&app), Some(14));
}

#[test]
fn leftright_layer_menu_opens_a_submenu_or_the_menu_beside() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, alt('f'));
    press(&mut app, plain(Code::Down));
    press(&mut app, plain(Code::Right));
    assert_eq!(
        app.node(),
        "any.menu.file.open",
        "Right opens Open's submenu"
    );
    press(&mut app, plain(Code::Left));
    assert_eq!(app.node(), "any.menu.file", "Left closes it");
    // Save…, History, then Quit
    press(&mut app, plain(Code::Down));
    press(&mut app, plain(Code::Down));
    press(&mut app, plain(Code::Down));
    press(&mut app, plain(Code::Right));
    assert_eq!(
        app.node(),
        "any.menu.actions",
        "Right on Quit moves to Actions"
    );
    press(&mut app, plain(Code::Left));
    assert_eq!(app.node(), "any.menu.file");
}

#[test]
fn letters_layer_menu_file_choose_their_items_and_a_greyed_one_does_nothing() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    keys(&mut app, &["Alt-F", "u"]);
    assert_eq!(
        app.node(),
        "any.menu.file",
        "Undo is greyed with nothing to undo, so u does nothing"
    );
    assert_eq!(message(&app), None);
    assert!(press(&mut app, Key::char('q')).is_empty(), "q chooses Quit");
    assert_eq!(app.node(), "any.question.quit", "which asks first");
}

#[test]
fn letters_layer_menu_actions_choose_their_items_and_a_greyed_one_does_nothing() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    // this terminal has not answered yet, and the font is a system font
    keys(&mut app, &["Alt-A", "t", "i"]);
    assert_eq!(app.node(), "any.menu.actions");
    assert_eq!(app.leaving(), None);
    assert_eq!(
        press(&mut app, Key::char('r')),
        [Effect::Desk(vtium_config_core::ui::Op::Devices)]
    );
    assert_eq!(app.node(), "fonts");
}

#[test]
fn enter_layer_menu_chooses_the_highlighted_item() {
    let (mut app, fonts, _) = common::app(Machine::Map, MAP);
    press(&mut app, Key::char(' '));
    assert_eq!(last(&fonts).map(|a| a.row), Some("space.view.fonts"));
    let before = count(&app);
    press(&mut app, alt('f'));
    press(&mut app, plain(Code::Down));
    press(&mut app, plain(Code::Down));
    assert_eq!(app.nav().menu().and_then(|m| m.highlight), Some(3), "Undo");
    press(&mut app, plain(Code::Enter));
    assert_eq!(app.node(), "fonts");
    assert_eq!(count(&app), before - 1);
}

#[test]
fn enter_layer_menu_history_opens_the_sheet_of_the_version_chosen() {
    for machine in Machine::BOTH {
        let (mut app, ..) = common::app(machine, MAP);
        keys(&mut app, &["Alt-F", "h"]);
        assert_eq!(app.node(), "any.menu.file.history");
        let screen = text(&app);
        // the first entry names the newest snapshot, with its time on the
        // hour beside it, and none is greyed
        let newest = format!("│ {}  2026-", vtium_config_tui::history::words::NEWEST);
        assert!(screen.contains(&newest), "{screen}");
        assert!(!screen.contains(":00 · not built"), "{screen}");
        press(&mut app, plain(Code::Enter));
        assert_eq!(app.node(), "any.history.version", "{}", machine.name());
    }
}

#[test]
fn click_menu_view_opens_the_menu_clicked() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    let (x, y) = locate(&app, "Actions");
    click(&mut app, x, y);
    assert_eq!(app.node(), "any.menu.actions");
    let (x, y) = locate(&app, "File");
    click(&mut app, x, y);
    assert_eq!(
        app.node(),
        "any.menu.file",
        "a click on the other menu opens it"
    );
}

#[test]
fn click_item_layer_menu_chooses_the_item_and_click_outside_closes() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, Key::char(' '));
    press(&mut app, alt('f'));
    let (x, y) = locate(&app, "Undo: mark 1");
    click(&mut app, x, y);
    assert_eq!(app.node(), "fonts");
    assert_eq!(
        message(&app).as_deref(),
        Some("Undone: mark 1. [Ctrl+Y] redoes it.")
    );
    press(&mut app, alt('f'));
    click(&mut app, 90, 20);
    assert_eq!(app.node(), "fonts");
}

#[test]
fn click_tab_view_goes_to_the_tab() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    let (x, y) = locate(&app, "Looks");
    click(&mut app, x + 2, y);
    assert_eq!(app.nav().tab(), 1);
}

/// A click on a tab's name goes to that tab from a level too, which
/// stays open in its own tab.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 11.
#[test]
fn click_tab_layer_goes_to_the_tab_from_a_level() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, plain(Code::Enter));
    assert_eq!(app.node(), "fonts.font");
    let (x, y) = locate(&app, "Looks");
    click(&mut app, x + 2, y);
    assert_eq!(app.nav().tab(), 1);
    let (x, y) = locate(&app, "Fonts");
    click(&mut app, x + 2, y);
    assert_eq!(app.node(), "fonts.font");
}

#[test]
fn click_row_view_reaches_the_tab_with_the_screen_cell_clicked() {
    let (mut app, fonts, _) = common::app(Machine::Map, MAP);
    click(&mut app, 5, 4);
    let action = last(&fonts).expect("the tab is handed the click");
    assert_eq!(action.row, "click-row.view");
    // the tab lays the click out against the viewer it was drawn in, so
    // it gets the cell of the screen
    assert_eq!(action.carries, common::viewer_click(5, 4));
}

#[test]
fn click_button_any_does_what_the_button_s_key_does() {
    let (mut app, fonts, _) = common::app(Machine::Map, MAP);
    let (x, y) = locate(&app, "[Space] Activate");
    click(&mut app, x + 9, y);
    assert_eq!(last(&fonts).map(|a| a.row), Some("space.view.fonts"));
    let (x, y) = locate(&app, "[.] More");
    click(&mut app, x, y);
    assert_eq!(app.nav().menu().map(|m| m.which), Some(Which::More));
    let (x, y) = locate(&app, "Activate needed fonts");
    click(&mut app, x, y);
    assert_eq!(last(&fonts).map(|a| a.row), Some("shift-a.view.fonts"));
    let (x, y) = locate(&app, "[q] Quit");
    assert!(click(&mut app, x + 4, y).is_empty());
    assert_eq!(app.node(), "any.question.quit", "the button asks as q does");
}

#[test]
fn click_facts_view_on_the_count_not_saved_opens_show_changes() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    let (x, y) = locate(&app, "not saved");
    click(&mut app, x, y);
    assert_eq!(app.node(), "any.changes");
}

// Undo and redo.

#[test]
fn ctrl_z_view_undoes_the_last_change_and_says_so_and_ctrl_y_view_redoes_it() {
    for machine in Machine::BOTH {
        let (mut app, ..) = common::app(machine, MAP);
        let start = count(&app);
        press(&mut app, Key::char(' '));
        assert_eq!(count(&app), start + 1);
        press(&mut app, Key::ctrl('z'));
        assert_eq!(count(&app), start);
        assert_eq!(
            message(&app).as_deref(),
            Some("Undone: mark 1. [Ctrl+Y] redoes it.")
        );
        press(&mut app, Key::ctrl('z'));
        assert_eq!(
            message(&app).as_deref(),
            Some(vtium_config_core::document::words::NOTHING_TO_UNDO)
        );
        press(&mut app, Key::ctrl('y'));
        assert_eq!(count(&app), start + 1);
        assert_eq!(
            message(&app).as_deref(),
            Some("Redone: mark 1. [Ctrl+Z] undoes it.")
        );
        press(&mut app, Key::ctrl('y'));
        assert_eq!(
            message(&app).as_deref(),
            Some(vtium_config_core::document::words::NOTHING_TO_REDO)
        );
    }
}

#[test]
fn ctrl_z_layer_and_ctrl_y_layer_act_and_what_is_open_stays_open() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    let start = count(&app);
    press(&mut app, Key::char(' '));
    press(&mut app, plain(Code::Enter));
    assert_eq!(app.node(), "fonts.font");
    press(&mut app, Key::ctrl('z'));
    assert_eq!(count(&app), start);
    assert_eq!(app.node(), "fonts.font");
    press(&mut app, Key::ctrl('y'));
    assert_eq!(count(&app), start + 1);
    assert_eq!(app.node(), "fonts.font");
}

#[test]
fn ctrl_z_typing_and_ctrl_y_typing_do_nothing_in_the_search_row() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, Key::char(' '));
    let before = count(&app);
    press(&mut app, Key::char('?'));
    assert_eq!(app.node(), "any.search");
    press(&mut app, Key::ctrl('z'));
    press(&mut app, Key::ctrl('y'));
    assert_eq!(count(&app), before);
    assert_eq!(app.node(), "any.search");
}

#[test]
fn ctrl_z_layer_menu_and_ctrl_y_layer_menu_do_nothing_in_a_menu() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, Key::char(' '));
    let before = count(&app);
    press(&mut app, alt('f'));
    press(&mut app, Key::ctrl('z'));
    assert_eq!(count(&app), before, "Ctrl+Z undid in a menu");
    assert_eq!(app.node(), "any.menu.file");
    press(&mut app, alt('f'));
    keys(&mut app, &["Esc"]);
    press(&mut app, Key::ctrl('z'));
    press(&mut app, alt('f'));
    press(&mut app, Key::ctrl('y'));
    assert_eq!(count(&app), before - 1, "Ctrl+Y redid in a menu");
}

#[test]
fn ctrl_z_and_ctrl_y_in_save_s_screens_are_the_shell_s_and_do_nothing() {
    for id in [
        "ctrl-z.layer.save",
        "ctrl-y.layer.save",
        "ctrl-z.typing",
        "ctrl-y.typing",
        "ctrl-z.layer.menu",
        "ctrl-y.layer.menu",
    ] {
        assert_eq!(route(id), Route::Nothing, "{id}");
    }
    assert_eq!(route("ctrl-z.view"), Route::Undo);
    assert_eq!(route("ctrl-z.layer"), Route::Undo);
    assert_eq!(route("ctrl-y.view"), Route::Redo);
    assert_eq!(route("ctrl-y.layer"), Route::Redo);
}

#[test]
fn the_file_menu_names_the_step_undo_and_redo_take_and_greys_them_with_none() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, alt('f'));
    let screen = text(&app);
    assert!(screen.contains("Undo · nothing to undo"), "{screen}");
    assert!(screen.contains("Redo · nothing to redo"), "{screen}");
    keys(&mut app, &["Esc", "Space", "Alt-F"]);
    let screen = text(&app);
    assert!(screen.contains("Undo: mark 1"), "{screen}");
    keys(&mut app, &["u", "Alt-F"]);
    let screen = text(&app);
    assert!(screen.contains("Redo: mark 1"), "{screen}");
    assert!(screen.contains("Undo · nothing to undo"), "{screen}");
}

/// The File menu keeps each item in its place as Undo and Redo enable:
/// the box keeps its width, and each item its row and its column of
/// shortcuts, however long the step that Undo or Redo names, so no item
/// moves under the person's eye. A step too long for the box is cut.
#[test]
fn the_file_menu_keeps_each_item_in_its_place_as_undo_and_redo_enable() {
    use vtium_config_core::document::{Change, Edit};
    // where each of these items sits in the open menu: its row, and the
    // columns of the box's two borders on that row
    let rows = |app: &vtium_config_tui::app::App| -> Vec<(usize, Option<(usize, usize)>)> {
        let screen = common::rows(&draw(app));
        [
            "Undo",
            "Redo",
            "Save…",
            words::SHOW_CHANGES,
            "History",
            "Quit",
        ]
        .iter()
        .map(|item| {
            let Some(y) = screen.iter().position(|r| r.contains(&format!("│ {item}"))) else {
                panic!("no {item}:\n{}", screen.join("\n"));
            };
            let row: Vec<char> = screen
                .get(y)
                .map(|r| r.chars().collect())
                .unwrap_or_default();
            let left = row.iter().position(|&c| c == '│');
            let right = row.iter().rposition(|&c| c == '│');
            (y, left.zip(right))
        })
        .collect()
    };
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, alt('f'));
    let none = rows(&app);
    // a change whose name is longer than any item of the menu
    let mut shared = Machine::Map.shared();
    let noted = format!("{}\n# a note\n", shared.document().text());
    shared
        .change(Change::new(
            "The look default-2 uses Cascadia Code NF at 14 pt. Display group console uses default-2.",
            Edit::Text(noted),
        ))
        .expect("changed");
    let (mut app, ..) = common::app_on(shared, MAP, true);
    press(&mut app, alt('f'));
    let undo = rows(&app);
    keys(&mut app, &["Esc", "Ctrl-Z", "Alt-F"]);
    let redo = rows(&app);
    assert_eq!(none, undo, "Undo with a step:\n{}", text(&app));
    assert_eq!(none, redo, "Redo with a step:\n{}", text(&app));
}

#[test]
fn the_bar_offers_undo_and_redo_only_while_there_is_a_step() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    // Undo and Redo sit on the bar or behind More, by the width
    let keys_on = |app: &vtium_config_tui::app::App| -> Vec<String> {
        vtium_config_tui::view::layout(app)
            .bar
            .buttons
            .iter()
            .map(|b| format!("[{}] {}", b.key, b.label))
            .collect()
    };
    let has = |app: &vtium_config_tui::app::App, b: &str| keys_on(app).iter().any(|k| k == b);
    assert!(!has(&app, "[Ctrl+Z] Undo"), "{:?}", keys_on(&app));
    assert!(!has(&app, "[Ctrl+Y] Redo"), "{:?}", keys_on(&app));
    press(&mut app, Key::char(' '));
    assert!(has(&app, "[Ctrl+Z] Undo"), "{:?}", keys_on(&app));
    assert!(!has(&app, "[Ctrl+Y] Redo"), "{:?}", keys_on(&app));
    press(&mut app, Key::ctrl('z'));
    assert!(has(&app, "[Ctrl+Y] Redo"), "{:?}", keys_on(&app));
    assert!(!has(&app, "[Ctrl+Z] Undo"), "{:?}", keys_on(&app));
}

// Quitting.

/// q asks while changes are not saved, and the question's Quit and
/// discard drops them, so the draft is the installed file again, its undo
/// steps end and leaving says nothing. Ctrl+C stops at once, the farewell
/// counts the changes the draft keeps, and the draft keeps their steps.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rules 7 and
///   10: Quit and discard drops every change not saved, and Ctrl+C keeps
///   them in the draft.
#[test]
fn q_view_asks_quit_and_discard_drops_the_changes_and_ctrl_c_keeps_them() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    assert!(press(&mut app, Key::char('q')).is_empty(), "q asks first");
    assert_eq!(app.node(), "any.question.quit");
    assert!(text(&app).contains(&words_app::quit_question(1)));
    assert!(
        text(&app).contains("[q] Quit and discard"),
        "{}",
        text(&app)
    );
    let read = Ok(installed(&app));
    assert_eq!(discard(&mut app, read), [Effect::Exit(0)]);
    assert_eq!(steps(&app), None, "a quit by q ends the undo steps");
    assert_eq!(app.shared().document().count(), 0, "nothing waits");
    assert_eq!(
        app.shared().document().text(),
        app.shared()
            .document()
            .installed()
            .text
            .as_deref()
            .unwrap_or_default(),
        "the draft is the installed file again"
    );
    assert_eq!(app.farewell(), None);
    assert!(
        press(&mut app, Key::char('q')).is_empty(),
        "nothing after leaving"
    );
    let (mut app, ..) = common::app(Machine::Map, MAP);
    keys(&mut app, &["Space", "Space", "q"]);
    assert_eq!(press(&mut app, Key::ctrl('c')), [Effect::Exit(130)]);
    // the draft opened with one change no step holds, and the two Spaces
    // are two steps
    assert_eq!(
        steps(&app).map(|h| h.steps().len()),
        Some(2),
        "Ctrl+C keeps the undo steps beside the draft"
    );
    assert_eq!(
        app.farewell().as_deref(),
        Some(words_app::farewell("workstation", 3).as_str())
    );
}

#[test]
fn a_document_with_nothing_unsaved_leaves_without_a_line() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    // the stand-in Fonts tab's n puts the installed file's text back
    keys(&mut app, &["n"]);
    assert_eq!(count(&app), 0);
    assert_eq!(press(&mut app, Key::char('q')), [Effect::Exit(0)]);
    assert_eq!(app.farewell(), None);
}

#[test]
fn q_layer_quits_from_a_level_too() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, plain(Code::Enter));
    assert_eq!(app.node(), "fonts.font");
    assert!(press(&mut app, Key::char('q')).is_empty(), "q asks first");
    let read = Ok(installed(&app));
    assert_eq!(discard(&mut app, read), [Effect::Exit(0)]);
}

#[test]
fn q_typing_types_the_letter_and_ctrl_c_any_still_quits() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    keys(&mut app, &["?", "q"]);
    assert_eq!(app.leaving(), None);
    assert_eq!(
        app.nav().search().map(|s| s.entry().to_owned()).as_deref(),
        Some("q")
    );
    assert_eq!(press(&mut app, Key::ctrl('c')), [Effect::Exit(130)]);
}

#[test]
fn file_quit_asks_as_q_does() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, alt('f'));
    let (x, y) = locate(&app, "Quit ");
    assert!(click(&mut app, x, y).is_empty(), "File › Quit asks first");
    assert_eq!(app.node(), "any.question.quit");
    let read = Ok(installed(&app));
    assert_eq!(discard(&mut app, read), [Effect::Exit(0)]);
}

// With unsaved changes, q asks first; Esc stays, q discards them and
// quits, and s saves, then quits once the save went through. With
// nothing unsaved, q quits at once.
//
// References:
// - ADR-1403 D11, its note of 2026-11-29 under "Quitting, Ctrl-C and the signals": the quit question and its three answers.
#[test]
fn q_with_unsaved_changes_asks_and_q_with_none_quits_at_once() {
    use vtium_config_tui::save::{Came, Saved};
    // Esc stays
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, Key::char('q'));
    assert!(press(&mut app, plain(Code::Escape)).is_empty());
    assert_eq!(app.node(), "fonts");
    assert_eq!(app.leaving(), None);
    // s saves, then quits
    assert!(press(&mut app, Key::char('q')).is_empty());
    assert_eq!(press(&mut app, Key::char('s')), [Effect::Desk(Op::Prepare)]);
    let installed = app.shared().document().installed().clone();
    app.event(Event::Save(Came::Read(Ok(installed))));
    assert_eq!(app.node(), "any.save");
    press(&mut app, Key::ctrl('s'));
    let document = app.shared().document();
    let installed =
        vtium_config_tui::player::scratch::would_install(document.installed(), document.content());
    // a save with nothing more to say shows no last screen, so
    // vtium-config quits once it has gone through
    let quit = app.event(Event::Save(Came::Saved(Ok(Saved::done(
        installed,
        String::new(),
    )))));
    assert_eq!(quit, [Effect::Exit(0)]);
    // s, then Esc on Save's review: vtium-config stays
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, Key::char('q'));
    press(&mut app, Key::char('s'));
    let installed = app.shared().document().installed().clone();
    app.event(Event::Save(Came::Read(Ok(installed))));
    assert!(press(&mut app, plain(Code::Escape)).is_empty());
    assert_eq!(app.leaving(), None, "leaving Save stays");
    // nothing unsaved: the stand-in's n puts the installed text back
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, Key::char('n'));
    assert_eq!(app.shared().document().count(), 0);
    assert_eq!(press(&mut app, Key::char('q')), [Effect::Exit(0)]);
}

/// Ctrl+C stops vtium-config at once on a question too, as everywhere,
/// and the question's action never runs.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 10:
///   Ctrl+C stops at once, wherever the person is, a question included.
#[test]
fn ctrl_c_stops_at_once_on_a_question_too() {
    let (mut app, _, looks) = common::app(Machine::Map, MAP);
    keys(&mut app, &["Alt-L", "n"]);
    assert_eq!(app.node(), "any.question.confirm");
    assert!(text(&app).contains("Make a new look?"));
    assert_eq!(press(&mut app, Key::ctrl('c')), [Effect::Exit(130)]);
    assert_eq!(looks.borrow().len(), 1, "the tab heard only n");
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, Key::char('q'));
    assert_eq!(app.node(), "any.question.quit");
    assert_eq!(press(&mut app, Key::ctrl('c')), [Effect::Exit(130)]);
    assert_eq!(app.shared().document().count(), 1, "the draft keeps it");
}

/// At 80×25, the box over the quit question has room for 18 of its rows,
/// fewer than the 41 changes not saved. It names the first 17 changes,
/// each on its own line, and its last row counts the 24 it leaves out,
/// which Save's review lists.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 7: the
///   question names each change on its own line.
#[test]
fn the_quit_question_counts_the_changes_it_has_no_room_to_name() {
    let (mut app, ..) = common::app(Machine::Map, (80, 25));
    for _ in 0..40 {
        press(&mut app, Key::char(' '));
    }
    assert_eq!(count(&app), 41);
    press(&mut app, Key::char('q'));
    assert_eq!(app.node(), "any.question.quit");
    let screen = text(&app);
    let inside: Vec<&str> = screen
        .lines()
        .skip_while(|l| !l.starts_with("┌ Not saved"))
        .skip(1)
        .take_while(|l| !l.starts_with('└'))
        .map(|l| l.trim_matches(|c: char| c == '│' || c == ' '))
        .collect();
    // the change the draft opened with is named in the person's words
    let mut want = vec!["The look big uses JetBrains Mono at 11 pt.".to_owned()];
    want.extend((1..=16).map(|i| format!("mark {i}")));
    want.push(vtium_config_tui::words::more_changes(24));
    assert_eq!(inside, want, "{screen}");
}

#[test]
fn a_signal_quits_with_its_status() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    let effects = app.event(vtium_config_tui::app::Event::Signal(15));
    assert_eq!(effects, [Effect::Exit(143)]);
}

/// The key Ctrl+C and the signal SIGINT stop vtium-config alike, so both
/// exit with SIGINT's status, 130, on a tab and at a question. A macro's
/// run keeps its own statuses, so there the key exits 0 and the macro's
/// outcome decides the status.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 10:
///   vtium-config treats the key and the signal alike.
/// - ADR-1208 D4: a macro's run exits 0, 1 or 2.
#[test]
fn ctrl_c_exits_with_sigint_s_status_outside_a_macro_s_run() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    assert_eq!(
        app.event(Event::Signal(2)),
        [Effect::Exit(130)],
        "SIGINT's status"
    );
    let (mut app, ..) = common::app(Machine::Map, MAP);
    assert_eq!(press(&mut app, Key::ctrl('c')), [Effect::Exit(130)]);
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, Key::char('q'));
    assert_eq!(app.node(), "any.question.quit");
    assert_eq!(press(&mut app, Key::ctrl('c')), [Effect::Exit(130)]);
    for mode in [Mode::Live, Mode::ScratchCopy] {
        let (mut app, ..) = common::app(Machine::Map, MAP);
        app.set_macro_mode(Some(mode));
        assert_eq!(
            press(&mut app, Key::ctrl('c')),
            [Effect::Exit(0)],
            "{mode:?}"
        );
    }
}

// The rows that are the same everywhere.

#[test]
fn tab_shift_tab_and_the_digits_go_to_the_tabs_on_a_tab_and_not_from_a_level() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, plain(Code::Tab));
    assert_eq!(app.nav().tab(), 1);
    press(&mut app, plain(Code::Tab));
    assert_eq!(app.nav().tab(), 0, "round to the first");
    keys(&mut app, &["Shift-Tab"]);
    assert_eq!(app.nav().tab(), 1);
    keys(&mut app, &["1"]);
    assert_eq!(app.nav().tab(), 0);
    keys(&mut app, &["6"]);
    assert_eq!(app.nav().tab(), 0, "no sixth tab here");
    keys(&mut app, &["Enter", "Tab"]);
    assert_eq!(app.nav().tab(), 0);
    assert_eq!(app.node(), "fonts.font");
}

#[test]
fn esc_on_a_level_closes_it_and_tells_the_tab_and_each_tab_keeps_its_own() {
    let (mut app, fonts, _) = common::app(Machine::Map, MAP);
    keys(&mut app, &["Enter", "Alt-L"]);
    assert_eq!(app.nav().tab(), 1, "an Alt letter acts on a level too");
    keys(&mut app, &["Alt-N"]);
    assert_eq!(app.node(), "fonts.font", "the Fonts tab keeps its level");
    keys(&mut app, &["Esc"]);
    assert_eq!(app.node(), "fonts");
    assert_eq!(last(&fonts).map(|a| a.row), Some("esc.layer"));
    keys(&mut app, &["Alt-L", "Enter", "Alt-N"]);
    assert_eq!(app.node(), "fonts");
    keys(&mut app, &["Alt-L"]);
    assert_eq!(app.node(), "looks.look", "the Looks tab keeps its level");
}

#[test]
fn a_question_s_yes_hands_the_tab_its_action_and_no_changes_nothing() {
    let (mut app, _, looks) = common::app(Machine::Map, MAP);
    keys(&mut app, &["Alt-L", "n", "x", "q", "Tab"]);
    assert_eq!(app.node(), "any.question.confirm", "another key leaves it");
    assert_eq!(app.leaving(), None, "q waits for the answer");
    keys(&mut app, &["Esc"]);
    assert_eq!(app.node(), "looks");
    keys(&mut app, &["n", "y"]);
    assert_eq!(
        last(&looks).map(|a| a.carries),
        Some(Carries::Item(1)),
        "the yes hands the tab the question's action"
    );
    assert_eq!(message(&app).as_deref(), Some("Made the look new-1."));
}

#[test]
fn question_mark_opens_the_search_where_the_node_names_fields_and_find_elsewhere() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, Key::char('?'));
    assert_eq!(app.node(), "any.search");
    keys(&mut app, &["c", "u", "l"]);
    assert_eq!(
        app.nav().search().map(|s| s.matches().to_vec()),
        Some(vec![1])
    );
    assert!(text(&app).contains("? cul_"), "{}", text(&app));
    keys(&mut app, &["Esc"]);
    assert_eq!(app.node(), "fonts");
    // `?` does what Ctrl+F does, which opens Find where the screen in
    // front offers no search of its own
    keys(&mut app, &["Enter", "?"]);
    assert_eq!(
        app.node(),
        "any.find",
        "a font's detail names no fields to search"
    );
    keys(&mut app, &["Esc", "Esc", "Alt-L", "?"]);
    assert_eq!(
        app.node(),
        "any.find",
        "the stand-in Looks offers no search"
    );
}

#[test]
fn fonts_keeps_secondary_actions_in_more_even_on_a_wide_terminal() {
    for size in [(80, 25), (160, 40)] {
        let (mut app, fonts, _) = common::app(Machine::Map, size);
        let screen = text(&app);
        let bar = screen.lines().last().unwrap();
        for button in [
            "[Space] Activate",
            "[Ctrl+S] Save",
            "[.] More",
            "[F10] Menu",
            "[q] Quit",
        ] {
            assert!(bar.contains(button), "{bar}");
        }
        if size.0 == 160 {
            assert!(
                bar.contains(vtium_config_widgets::words::FOOT_SEARCH)
                    && bar.contains("[Enter] Open"),
                "{bar}"
            );
        }
        press(&mut app, Key::char('.'));
        assert_eq!(app.nav().menu().map(|m| m.which), Some(Which::More));
        let screen = text(&app);
        for item in [
            "Activate needed fonts",
            "Preview",
            "Add to set",
            "Read fonts",
            "Help",
        ] {
            assert!(!bar.contains(item) && screen.contains(item), "{screen}");
        }
        let (x, y) = locate(&app, "Preview");
        click(&mut app, x, y);
        assert_eq!(last(&fonts).map(|a| a.row), Some("p.view.fonts"));
        assert_eq!(app.nav().menu(), None, "the item closed More");
    }
}

#[test]
fn ctrl_s_view_hands_the_loop_the_read_that_save_s_review_starts_from() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    assert_eq!(
        keys(&mut app, &["Ctrl-S"]),
        vec![vtium_config_core::ui::Effect::Desk(
            vtium_config_core::ui::Op::Prepare
        )]
    );
}

#[test]
fn every_item_of_the_file_menu_acts() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    press(&mut app, alt('f'));
    let screen = text(&app);
    for item in [
        "Save…",
        words::SHOW_CHANGES,
        words::EDIT_AS_TEXT,
        words::REVERT_TO_SAVED,
    ] {
        assert!(
            !screen.contains(&format!("{item} · ")),
            "{item:?} acts:\n{screen}"
        );
    }
}

#[test]
fn below_the_minimum_size_the_screen_says_so_and_q_quits() {
    let (mut app, ..) = common::app(Machine::Map, (60, 20));
    assert_eq!(app.node(), "any.too-small");
    assert!(text(&app).starts_with(&vtium_config_tui::words::too_small(80, 25, 60, 20)));
    keys(&mut app, &["Tab"]);
    assert_eq!(app.nav().tab(), 0);
    // one change is not saved, so q asks first, on the row below
    assert!(press(&mut app, Key::char('q')).is_empty());
    let screen = text(&app);
    for part in [
        words_app::quit_question(1).as_str(),
        "[s] Save now",
        "[Esc] Go back",
        "[q] Quit and discard",
    ] {
        assert!(screen.contains(part), "{part:?}:\n{screen}");
    }
    // a machine that cannot read the installed files again drops the
    // changes against the file read at start, and still quits
    assert_eq!(
        discard(&mut app, Err("no machine".to_owned())),
        [Effect::Exit(0)]
    );
    assert_eq!(count(&app), 0);
}

#[test]
fn a_tab_s_effects_go_to_the_loop_and_its_requests_to_the_navigation_module() {
    let (mut app, ..) = common::app(Machine::Map, MAP);
    assert!(press(&mut app, plain(Code::Enter)).is_empty());
    assert_eq!(app.nav().levels(0), ["fonts.font"]);
}

// The screens.

/// Draws the screen that `setup` reaches, on both machines at both sizes,
/// checks that each row is the screen's width, that no mark is carried by
/// color alone, and that `musts` show at both sizes, and compares the four
/// screens with the snapshot `name`.
fn screens(name: &str, setup: &dyn Fn(&mut vtium_config_tui::app::App), musts: &[&str]) {
    let mut out = String::new();
    for machine in Machine::BOTH {
        for size in SIZES {
            let (mut app, ..) = common::app(machine, size);
            setup(&mut app);
            let color = draw(&app);
            let (mut mono, ..) = common::app_mono(machine, size);
            setup(&mut mono);
            let mono = draw(&mono);
            let what = format!("{name} on {} at {}×{}", machine.name(), size.0, size.1);
            common::rows_fit(&color, &what);
            common::marks_survive_without_color(&color, &mono, &what);
            let screen = common::rows(&color).join("\n");
            for must in musts {
                assert!(
                    screen.contains(must),
                    "{what}: {must:?} is missing:\n{screen}"
                );
            }
            out.push_str(&format!("== {what}\n"));
            out.push_str(&common::snapshot_text(&color));
        }
    }
    common::snapshot(name, &out);
}

#[test]
fn the_frame_around_a_tab_at_both_sizes_with_both_fixtures() {
    screens(
        "shell-fonts",
        &|_| {},
        &["File", "Actions", "Fonts", "Looks", "[q] Quit"],
    );
}

#[test]
fn the_file_menu_after_a_change_at_both_sizes_with_both_fixtures() {
    screens(
        "shell-file-menu",
        &|app| {
            keys(app, &["Space", "Alt-F"]);
        },
        &[
            "Undo: mark 1",
            "Ctrl+Z",
            "Redo · nothing to redo",
            "Quit",
            "History",
        ],
    );
}

#[test]
fn the_file_menu_s_open_submenu_at_both_sizes_with_both_fixtures() {
    screens(
        "shell-file-open",
        &|app| {
            keys(app, &["Alt-F", "o"]);
        },
        &[words::MANAGE_CONFIGURATIONS],
    );
}

#[test]
fn the_file_menu_s_history_submenu_at_both_sizes_with_both_fixtures() {
    screens(
        "shell-file-history",
        &|app| {
            keys(app, &["Alt-F", "h"]);
        },
        &["History"],
    );
}

#[test]
fn the_actions_menu_on_looks_at_both_sizes_with_both_fixtures() {
    screens(
        "shell-actions-menu",
        &|app| {
            keys(app, &["Alt-L", "Alt-A"]);
        },
        &[
            vtium_config_tui::menus::words::READ_DEVICES_AGAIN,
            "Picture of the console",
        ],
    );
}

#[test]
fn the_message_after_undo_at_both_sizes_with_both_fixtures() {
    screens(
        "shell-undo-message",
        &|app| {
            keys(app, &["Space", "Ctrl-Z"]);
        },
        &["Undone: mark 1. [Ctrl+Y] redoes it."],
    );
}

#[test]
fn a_question_at_both_sizes_with_both_fixtures() {
    screens(
        "shell-question",
        &|app| {
            keys(app, &["Alt-L", "n"]);
        },
        &["Make a new look?", "[y] Yes", "[Esc] Cancel"],
    );
}

#[test]
fn more_s_menu_at_both_sizes_with_both_fixtures() {
    screens(
        "shell-more",
        &|app| {
            keys(app, &["Space", "."]);
        },
        &["[q] Quit"],
    );
}

#[test]
fn the_search_row_at_both_sizes_with_both_fixtures() {
    screens(
        "shell-search",
        &|app| {
            keys(app, &["?", "n", "o"]);
        },
        &["? no_"],
    );
}

// The loop and the terminal.

#[test]
fn the_loop_draws_after_each_turn_and_leaves_on_ctrl_c_with_the_farewell() {
    use vtium_config_tui::app::Size;
    use vtium_config_tui::live::machine::Nowhere;
    use vtium_config_tui::port::{Wake, drive_on};
    let (app, ..) = common::app(Machine::Map, MAP);
    let mut port = common::Script::new(
        Size::grid(100, 30),
        vec![
            vec![Wake::Bytes(b" ".to_vec())],
            vec![Wake::Bytes(b"q".to_vec())],
            // Ctrl+C at the question stops, and the draft keeps the changes
            vec![Wake::Bytes(b"\x03".to_vec())],
        ],
    );
    let left = drive_on(&mut port, &mut Nowhere, app).expect("the loop runs");
    assert_eq!(left.status, 130);
    assert_eq!(
        left.line.as_deref(),
        Some(words_app::farewell("workstation", 2).as_str())
    );
    let written = String::from_utf8_lossy(&port.written);
    assert!(written.contains("Terminus"), "the first frame is drawn");
    // ratatui writes only the cells that change, so the frame after Space
    // writes the count's new digit
    let first = written.find("Terminus").expect("the first frame");
    assert!(
        written.get(first..).is_some_and(|w| w.contains('2')),
        "{written:?}"
    );
}

#[test]
fn the_loop_leaves_when_the_terminal_hangs_up() {
    use vtium_config_tui::app::Size;
    use vtium_config_tui::live::machine::Nowhere;
    use vtium_config_tui::port::drive_on;
    let (app, ..) = common::app(Machine::Map, MAP);
    let mut port = common::Script::new(Size::grid(100, 30), Vec::new());
    assert_eq!(
        drive_on(&mut port, &mut Nowhere, app)
            .expect("the loop runs")
            .status,
        129
    );
}

#[test]
fn mouse_reporting_is_on_while_the_tui_runs_and_off_after_q() {
    let pty = common::Pty::open();
    let reader = pty.reader();
    let mut tty = pty.tty();
    let (app, ..) = common::app(Machine::Map, MAP);
    pty.type_keys(b"qq");
    let left = vtium_config_tui::port::drive_on(
        &mut tty,
        &mut vtium_config_tui::live::machine::Nowhere,
        app,
    )
    .expect("the loop runs");
    drop(tty);
    drop(pty);
    let bytes = reader.join().expect("the reader");
    assert_eq!(left.status, 0);
    let on = common::at(&bytes, vtium_config_tui::port::MOUSE_ON).expect("reporting on");
    let off = common::last_at(&bytes, vtium_config_tui::port::MOUSE_OFF).expect("reporting off");
    assert!(on < off, "on at start, off on leaving");
    assert!(
        bytes.ends_with(vtium_config_tui::port::LEAVE),
        "reporting stays off"
    );
}

#[test]
fn mouse_reporting_is_off_while_the_tui_steps_aside() {
    use vtium_config_tui::port::{MOUSE_OFF, MOUSE_ON, Port};
    let pty = common::Pty::open();
    let reader = pty.reader();
    let mut tty = pty.tty();
    let mut aside = pty.writer();
    tty.step_aside(&mut || std::io::Write::write_all(&mut aside, b"ASIDE"))
        .expect("the step aside");
    drop(tty);
    drop(aside);
    drop(pty);
    let bytes = reader.join().expect("the reader");
    let aside_at = common::at(&bytes, b"ASIDE").expect("the step aside wrote");
    let before = bytes.get(..aside_at).expect("before");
    let after = bytes.get(aside_at..).expect("after");
    let last_on = common::last_at(before, MOUSE_ON).expect("on at start");
    let last_off = common::last_at(before, MOUSE_OFF).expect("off for the step aside");
    assert!(
        last_on < last_off,
        "reporting is off while the TUI steps aside"
    );
    let back_on = common::at(after, MOUSE_ON).expect("on again after");
    let back_off = common::last_at(after, MOUSE_OFF).expect("off on leaving");
    assert!(back_on < back_off);
}
