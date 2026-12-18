//! The Flow tab's editing, driven through its `Tab` methods on the screen
//! map's machine and on the large machine: a terminal's card and its list
//! box, NEW PATH's card, the part makers and pickers, a part's label, and
//! adding and revising a path. Each screen is drawn at 100×30 and 80×25,
//! in color and without, and kept as a snapshot. The commands a change
//! returns are applied as the shell applies them, and the vtium.conf they
//! write is compared with what today's Flow tab writes for the same keys.
//!
//! References:
//! - ADR-1403 D7, "Composing and adding a path", "Templates and the part
//!   makers", "Labels" and "Editing an added path, and Revise".
//! - ADR-1403 D8, "What the Flow view writes".
//! - ADR-1403 D11, "The list box".
//! - ADR-1206 D10: each screen at 100×30 and 80×25, readable without color.
#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test fails by panicking"
)]

mod common;

use common::*;
use ratatui_core::style::Modifier;
use vtium_config_core::apply::preview::Previewed;
use vtium_config_core::fixture;
use vtium_config_core::route;
use vtium_config_core::ui::{Action, Carries, Change, Command, Effect, Live, Request, Shared};
use vtium_config_tab_flow::edit::words as edit_words;
use vtium_config_tab_flow::page::layout::{Obj, Slot};
use vtium_config_tab_flow::parts::Stage;
use vtium_config_tab_flow::paths::Piece;
use vtium_config_tab_flow::{FlowTab, Level, words};
use vtium_config_widgets::contract;
use vtium_config_widgets::input::Key;
use vtium_config_widgets::tab::Tab;

/// The two machines each screen is drawn on.
fn machines() -> [(&'static str, Shared); 2] {
    [
        ("workstation", fixture::padnoir::shared()),
        ("large", fixture::large::shared()),
    ]
}

/// The machine `name`, fresh: the screen map's or the large one.
fn machine_named(name: &str) -> Shared {
    match name {
        "workstation" => fixture::padnoir::shared(),
        _ => fixture::large::shared(),
    }
}

/// A tab drawn once at `cols`×`rows`, its state settled.
fn tab_at(shared: &Shared, cols: u16, rows: u16) -> FlowTab {
    let mut tab = FlowTab::new(true);
    let _ = screen(shared, &tab, cols, rows, true);
    assert!(press(shared, &mut tab, "ctrl-f.view").is_empty());
    tab
}

/// Makes the document changes among `commands` as the shell does, puts
/// their message on the message line, and says how many changes it made.
fn apply(shared: &mut Shared, commands: &[Command]) -> usize {
    let mut made = 0;
    for c in commands {
        match c {
            Command::Change(Change::Document(d)) => {
                shared.change(d.clone()).expect("the change is made");
                made += 1;
            }
            Command::Change(Change::Say(m)) => shared.message = Some(m.clone()),
            _ => {}
        }
    }
    made
}

/// The name of the first box Find lists of the kind `fact` in `section`.
fn first(shared: &Shared, tab: &FlowTab, fact: &str, section: &str) -> String {
    let place = format!("Flow › {section}");
    tab.find_items(shared)
        .into_iter()
        .find(|i| i.fact == fact && i.place == place)
        .map(|i| i.name)
        .unwrap_or_else(|| panic!("a {fact} in {section}"))
}

/// Presses each row of `rows` in turn, the commands of each made as the
/// shell makes them.
fn keys(shared: &mut Shared, tab: &mut FlowTab, rows: &[&'static str]) {
    for row in rows {
        let out = tab.update(shared, Action::of(row));
        apply(shared, &out);
    }
}

/// Types `text` into the value being typed.
fn type_text(shared: &Shared, tab: &mut FlowTab, text: &str) {
    for c in text.chars() {
        tab.update(shared, Action::key("char.typing", Key::Char(c)));
    }
}

/// A tab on the card of the first terminal of a path in CONFIGURATION.
fn on_card(shared: &Shared, cols: u16, rows: u16) -> FlowTab {
    let mut t = tab_at(shared, cols, rows);
    let head = first(shared, &t, "terminal", "CONFIGURATION");
    assert!(go_to(shared, &mut t, &head, "CONFIGURATION"));
    let out = press(shared, &mut t, "enter.view.flow");
    assert_eq!(out, [Command::Request(Request::Open("flow.card"))]);
    t
}

/// A tab on the maker of the template before the first part of the kind
/// `fact` in PARTS.
fn on_maker(shared: &Shared, fact: &str, cols: u16, rows: u16) -> FlowTab {
    let mut t = tab_at(shared, cols, rows);
    let part = first(shared, &t, fact, "PARTS");
    assert!(go_to(shared, &mut t, &part, "PARTS"));
    press(shared, &mut t, "left.view.flow");
    let out = press(shared, &mut t, "enter.view.flow");
    assert_eq!(out, [Command::Request(Request::Open("flow.maker"))]);
    t
}

/// Moves the highlight to `want`, going right from the page's first box
/// in reading order.
fn go_obj(shared: &Shared, tab: &mut FlowTab, want: &Obj) {
    press(shared, tab, "home.view.flow");
    for _ in 0..2000 {
        if tab.state().at.as_ref() == Some(want) {
            return;
        }
        press(shared, tab, "right.view.flow");
    }
    panic!("no box {want:?}");
}

/// A tab on NEW PATH's card, after New terminal… from NEW PATH's empty
/// terminal place.
fn on_new_card(shared: &mut Shared, cols: u16, rows: u16) -> FlowTab {
    let mut t = tab_at(shared, cols, rows);
    go_obj(shared, &mut t, &Obj::New(Slot::Empty(Stage::Terminal)));
    keys(
        shared,
        &mut t,
        &["enter.view.flow", "enter.layer.flow-maker"],
    );
    assert_eq!(t.node(), "flow.new-card");
    t
}

/// Draws the screen at `cols`×`rows` in color and without, checks both,
/// and keeps the text as the snapshot `name-COLSxROWS`.
fn shot(shared: &Shared, tab: &mut FlowTab, name: &str, cols: u16, rows: u16) -> String {
    let buf = screen(shared, tab, cols, rows, true);
    check_rows(&buf, cols, rows);
    tab.set_color(false);
    let plain = screen(shared, tab, cols, rows, false);
    tab.set_color(true);
    check_no_color(&plain);
    assert!(
        has_modifier(&plain, Modifier::REVERSED) || has_modifier(&plain, Modifier::BOLD),
        "{name}: without color the highlight keeps an attribute"
    );
    assert_eq!(text_of(&buf), text_of(&plain), "{name}: color adds no text");
    snapshot(&format!("{name}-{cols}x{rows}"), &buf);
    text_of(&buf)
}

#[test]
fn a_terminal_s_card_shows_its_lines_and_what_it_draws() {
    for (name, shared) in machines() {
        for (cols, rows) in SIZES {
            let mut t = on_card(&shared, cols, rows);
            let text = shot(&shared, &mut t, &format!("card-{name}"), cols, rows);
            for must in [
                edit_words::TERMINAL,
                edit_words::NAME,
                edit_words::LOOK,
                edit_words::VTS,
                edit_words::CONSOLES,
                edit_words::LOGIN,
                edit_words::SWITCH,
                edit_words::SUBFLOW_TITLE,
                "[e]",
            ] {
                assert!(text.contains(must), "{name} {cols}x{rows}: {must}\n{text}");
            }
            // the Login line shows its two choices in place, and what it
            // means under the card
            for _ in 0..4 {
                press(&shared, &mut t, "down.layer.flow-card");
            }
            let text = shot(&shared, &mut t, &format!("card-login-{name}"), cols, rows);
            assert!(
                text.contains("● Default: /bin/login") && text.contains("○ Other…"),
                "{text}"
            );
            assert!(text.contains("Login: the program"), "{text}");
            // Right steps to Other…, where Enter types a command, and Esc
            // leaves the login as it was
            press(&shared, &mut t, "right.layer.flow-card");
            press(&shared, &mut t, "enter.layer.flow-card");
            assert_eq!(t.node(), "flow.card.typing", "{name}");
            press(&shared, &mut t, "esc.typing");
            press(&shared, &mut t, "left.layer.flow-card");
            for _ in 0..2 {
                press(&shared, &mut t, "down.layer.flow-card");
            }
            let text = shot(&shared, &mut t, &format!("card-switch-{name}"), cols, rows);
            assert!(text.contains("● off") && text.contains("○ on"), "{text}");
            assert!(full_text_of(&shared, &t).contains(edit_words::SWITCH));
        }
    }
}

/// F1's text for the tab.
fn full_text_of(shared: &Shared, t: &FlowTab) -> String {
    t.full_text(shared).expect("F1's text")
}

#[test]
fn a_display_group_can_set_replace_and_clear_its_dpi() {
    let mut shared = fixture::padnoir::shared();
    for (connector, measured) in [("DP-8", 142), ("HDMI-A-2", 69)] {
        shared
            .machine
            .densities
            .push(vtium_config_core::preview::DisplayDpi {
                connector: connector.into(),
                card: Some("pci-0000:01:00.0".into()),
                measured: Some(measured),
            });
    }
    let mut tab = on_card(&shared, 80, 25);
    let before = shared.document().text().to_owned();
    for _ in 0..7 {
        press(&shared, &mut tab, "down.layer.flow-card");
    }
    let inherited = full_text_of(&shared, &tab);
    assert!(inherited.contains("69"), "{inherited}");
    assert!(
        inherited.contains("DP-8 142 DPI") && inherited.contains("HDMI-A-2 69 DPI"),
        "{inherited}"
    );
    press(&shared, &mut tab, "enter.layer.flow-card");
    type_text(&shared, &mut tab, "19");
    keys(&mut shared, &mut tab, &["enter.typing"]);
    assert_eq!(shared.document().text(), before);
    assert_eq!(tab.node(), "flow.card.typing");

    for dpi in ["142", "96"] {
        type_text(&shared, &mut tab, dpi);
        let changes = press(&shared, &mut tab, "enter.typing");
        assert_eq!(apply(&mut shared, &changes), 1);
        let text = shared.document().text();
        assert!(text.contains(&format!("[display-group desk]\ndisplay-dpi = {dpi}\n")));
        assert!(full_text_of(&shared, &tab).contains(dpi));
        press(&shared, &mut tab, "enter.layer.flow-card");
    }

    keys(
        &mut shared,
        &mut tab,
        &["backspace.typing", "backspace.typing", "enter.typing"],
    );
    assert!(
        !shared
            .document()
            .text()
            .lines()
            .any(|s| s.starts_with("display-dpi"))
    );
    assert_eq!(full_text_of(&shared, &tab), inherited);
}

#[test]
fn a_card_s_name_is_typed_and_a_taken_name_is_refused() {
    for (name, mut shared) in machines() {
        for (cols, rows) in SIZES {
            let mut t = on_card(&shared, cols, rows);
            press(&shared, &mut t, "enter.layer.flow-card");
            assert_eq!(t.node(), "flow.card.typing");
            type_text(&shared, &mut t, "x");
            let text = shot(&shared, &mut t, &format!("card-typing-{name}"), cols, rows);
            assert!(text.contains("x_"), "{text}");
            // Esc keeps the name as it was and changes nothing
            assert_eq!(
                press(&shared, &mut t, "esc.typing"),
                [
                    Command::Request(Request::Close),
                    Command::Change(Change::Quiet)
                ]
            );
            assert_eq!(t.node(), "flow.card");
        }
        let mut t = on_card(&shared, 100, 30);
        let before = shared.document().text().to_owned();
        press(&shared, &mut t, "enter.layer.flow-card");
        for _ in 0..64 {
            press(&shared, &mut t, "backspace.typing");
        }
        type_text(&shared, &mut t, "roaming");
        let out = press(&shared, &mut t, "enter.typing");
        assert_eq!(
            apply(&mut shared, &out),
            0,
            "{name}: a refused name changes nothing"
        );
        assert_eq!(
            t.node(),
            "flow.card.typing",
            "{name}: the entry stays to be fixed"
        );
        assert_eq!(shared.document().text(), before);
    }
}

#[test]
fn a_card_s_list_box_keeps_its_pick_as_one_change() {
    for (name, mut shared) in machines() {
        for (cols, rows) in SIZES {
            let mut t = on_card(&shared, cols, rows);
            for _ in 0..3 {
                press(&shared, &mut t, "down.layer.flow-card");
            }
            press(&shared, &mut t, "enter.layer.flow-card");
            assert_eq!(t.node(), "flow.card.list", "{name}");
            press(&shared, &mut t, "down.layer.list");
            press(&shared, &mut t, "down.layer.list");
            let text = shot(&shared, &mut t, &format!("card-list-{name}"), cols, rows);
            assert!(text.contains("│") && text.contains("6"), "{text}");
            // Esc closes the list box and changes nothing
            assert!(press(&shared, &mut t, "esc.layer.list").is_empty());
            assert_eq!(t.node(), "flow.card");
        }
        let mut t = on_card(&shared, 100, 30);
        let head = first(&shared, &t, "terminal", "CONFIGURATION");
        for _ in 0..3 {
            press(&shared, &mut t, "down.layer.flow-card");
        }
        press(&shared, &mut t, "enter.layer.flow-card");
        press(&shared, &mut t, "down.layer.list");
        press(&shared, &mut t, "down.layer.list");
        let before = shared.document().text().to_owned();
        let out = press(&shared, &mut t, "enter.layer.list");
        // the pick is a change the shell makes: until it does, the
        // document is as it was
        assert_eq!(shared.document().text(), before, "{name}");
        assert_eq!(apply(&mut shared, &out), 1, "{name}: one change");
        assert_eq!(t.node(), "flow.card");
        let after = shared.document().text().to_owned();
        let section = after
            .split(&format!("[display-group {head}]"))
            .nth(1)
            .and_then(|s| s.split("\n[").next())
            .expect("the head's section");
        assert!(section.contains("consoles = 3"), "{name}: {section}");
        // the card shows the value the document now holds
        let text = text_of(&screen(&shared, &t, 100, 30, true));
        assert!(text.contains("Consoles                       3"), "{text}");
    }
}

#[test]
fn a_card_s_list_box_offers_search_on_the_bar_and_in_the_foot_only_where_it_scrolls() {
    let mut seen = (false, false);
    let many = [("many inputs", large_with_others(40))];
    for (name, mut shared) in machines().into_iter().chain(many) {
        for (cols, rows) in SIZES {
            for (new, down) in [false, true]
                .into_iter()
                .flat_map(|n| (0..12).map(move |d| (n, d)))
            {
                let mut t = if new {
                    on_new_card(&mut shared, cols, rows)
                } else {
                    on_card(&shared, cols, rows)
                };
                for _ in 0..down {
                    press(&shared, &mut t, "down.layer.flow-card");
                }
                press(&shared, &mut t, "enter.layer.flow-card");
                if t.node() != "flow.card.list" {
                    continue;
                }
                let buf = screen(&shared, &t, cols, rows, true);
                let viewer = rows_of(&buf);
                let foot = viewer
                    .get(..viewer.len().saturating_sub(1))
                    .is_some_and(|v| {
                        v.iter()
                            .any(|r| r.contains(vtium_config_widgets::words::FOOT_SEARCH))
                    });
                // Ctrl+F opens the search on every list box, so the bar
                // offers it on each, and the foot only where the box
                // scrolls
                let bar = t.bar(&shared).iter().any(|r| r.id == "ctrl-f.layer.list");
                assert!(
                    bar,
                    "{name} at {cols}×{rows}, line {down}: the bar offers Ctrl+F"
                );
                if foot {
                    seen.0 = true;
                } else {
                    seen.1 = true;
                }
            }
        }
    }
    assert_eq!(
        seen,
        (true, true),
        "a list box that scrolls and one that does not"
    );
}

#[test]
fn an_added_card_keeps_its_vts_for_revise() {
    let mut shared = fixture::padnoir::shared();
    let mut t = on_card(&shared, 100, 30);
    press(&shared, &mut t, "down.layer.flow-card");
    press(&shared, &mut t, "down.layer.flow-card");
    let before = shared.document().text().to_owned();
    let out = press(&shared, &mut t, "enter.layer.flow-card");
    assert_eq!(apply(&mut shared, &out), 0);
    assert_eq!(t.node(), "flow.card");
    assert!(
        shared
            .message
            .as_ref()
            .is_some_and(|m| m.line.contains("[e]"))
    );
    assert_eq!(shared.document().text(), before);
    // e on the card revises its path
    let out = press(&shared, &mut t, "e.layer.flow-card");
    assert_eq!(out.first(), Some(&Command::Request(Request::Close)));
    assert_eq!(t.level(), &Level::Page);
    assert_eq!(t.state().new.name.as_deref(), Some("desk"));
}

#[test]
fn the_part_makers_list_their_choices_and_open_a_picker() {
    for (name, shared) in machines() {
        for (cols, rows) in SIZES {
            let mut t = on_maker(&shared, "display", cols, rows);
            let text = shot(
                &shared,
                &mut t,
                &format!("maker-display-{name}"),
                cols,
                rows,
            );
            for must in [
                edit_words::maker_heading(Stage::Display).0,
                route::words::ANY_DISPLAY,
                edit_words::OR_CHOOSE_BY,
                edit_words::GRAPHICS_CARD,
            ] {
                assert!(text.contains(must), "{must}\n{text}");
            }
            // This monitor lists each EDID with its display
            press(&shared, &mut t, "down.layer.flow-maker");
            press(&shared, &mut t, "enter.layer.flow-maker");
            assert_eq!(t.node(), "flow.maker.picker");
            let text = shot(&shared, &mut t, &format!("picker-{name}"), cols, rows);
            assert!(
                text.contains(edit_words::picker_about("edid")) && text.contains("edid:"),
                "{text}"
            );
            assert!(full_text_of(&shared, &t).contains("edid:"));
            press(&shared, &mut t, "end.layer.list");
            press(&shared, &mut t, "enter.layer.list");
            assert_eq!(t.node(), "flow.maker.picker.typing");
            type_text(&shared, &mut t, "AAA:");
            let text = shot(
                &shared,
                &mut t,
                &format!("picker-typing-{name}"),
                cols,
                rows,
            );
            assert!(text.contains("AAA:_"), "{text}");
            press(&shared, &mut t, "esc.typing");
            assert_eq!(t.node(), "flow.maker.picker");
            press(&shared, &mut t, "esc.layer.list");
            assert_eq!(t.node(), "flow.maker");
            let mut t = on_maker(&shared, "input", cols, rows);
            let text = shot(&shared, &mut t, &format!("maker-input-{name}"), cols, rows);
            for must in [
                edit_words::maker_heading(Stage::Input).0,
                words::NO_INPUT,
                edit_words::OR_CHOOSE_BY,
                edit_words::UDEV_PROPERTY,
                edit_words::ADVANCED,
            ] {
                assert!(text.contains(must), "{must}\n{text}");
            }
            for _ in 0..4 {
                press(&shared, &mut t, "down.layer.flow-maker");
            }
            press(&shared, &mut t, "enter.layer.flow-maker");
            let text = shot(&shared, &mut t, &format!("picker-usb-{name}"), cols, rows);
            assert!(
                text.contains(edit_words::picker_about("path")) && text.contains("path:"),
                "{text}"
            );
        }
    }
}

/// The filter picker asks the person to pick a value, so it opens as the
/// list box under the maker's choice that filters, with the rest of the
/// maker in sight around it: the heading and the choices above stay, the
/// box's top border is on the row under the choice, and each value and
/// each device under it is a row inside the box. Esc closes the box and
/// leaves the maker on the same choice, and Enter on a value picks it and
/// makes its part.
///
/// References:
/// - ADR-1405 D4: the filter picker opens as the list box over the part
///   maker.
#[test]
fn the_filter_picker_opens_as_the_list_box_over_the_maker() {
    let shared = fixture::padnoir::shared();
    for (cols, rows) in SIZES {
        let mut t = on_maker(&shared, "input", cols, rows);
        screen(&shared, &t, cols, rows, false);
        for _ in 0..4 {
            press(&shared, &mut t, "down.layer.flow-maker");
        }
        press(&shared, &mut t, "enter.layer.flow-maker");
        assert_eq!(t.node(), "flow.maker.picker");
        let text = text_of(&screen(&shared, &t, cols, rows, false));
        // the maker stays in sight around the box
        for must in [
            edit_words::maker_heading(Stage::Input).0,
            words::NO_INPUT,
            route::words::ANY_KEYBOARD_TITLE,
        ] {
            assert!(text.contains(must), "{cols}x{rows}: {must}\n{text}");
        }
        let lines: Vec<&str> = text.lines().collect();
        let usb = lines
            .iter()
            .position(|l| l.contains(edit_words::USB_PORT))
            .unwrap_or_else(|| panic!("no USB port row\n{text}"));
        assert!(
            lines[usb + 1].contains('┌'),
            "{cols}x{rows}: the box opens under the choice\n{text}"
        );
        let value = lines
            .iter()
            .position(|l| l.contains("path:pci-0000:15:00.0-usb-0"))
            .unwrap_or_else(|| panic!("no value\n{text}"));
        assert_eq!(value, usb + 2, "{text}");
        for row in [value, value + 1] {
            assert_eq!(
                lines[row].matches('│').count(),
                2,
                "{cols}x{rows}: row {row} is inside the box\n{text}"
            );
        }
        assert!(lines[value + 1].contains("keyboard"), "{text}");
        assert!(
            lines
                .iter()
                .any(|l| l.contains(edit_words::OTHER) && l.contains('│')),
            "{text}"
        );
        // Esc closes the box and leaves the maker on USB port
        press(&shared, &mut t, "esc.layer.list");
        assert_eq!(t.node(), "flow.maker");
        match t.level() {
            Level::Maker(m) => assert_eq!(m.line, 4),
            other => panic!("{other:?}"),
        }
        let text = text_of(&screen(&shared, &t, cols, rows, false));
        assert!(!text.contains('┌'), "{text}");
        // Enter on the first value makes its part
        press(&shared, &mut t, "enter.layer.flow-maker");
        screen(&shared, &t, cols, rows, false);
        press(&shared, &mut t, "enter.layer.list");
        assert_eq!(t.level(), &Level::Page);
        assert!(
            t.state()
                .parts
                .iter()
                .any(|p| p.piece == Piece::Input("path:pci-0000:15:00.0-usb-0".into())),
            "{:?}",
            t.state().parts
        );
    }
}

/// The rows of a picker's value and of the devices under it, from the
/// value's row, as `(value row, device rows)`, each as the list box shows
/// it between its borders. A device's row is indented past its value's.
fn value_block(text: &str, value: &str) -> (String, Vec<String>) {
    let inside = |r: &str| -> String { r.split('│').nth(1).unwrap_or("").to_owned() };
    let rows: Vec<&str> = text.lines().collect();
    let at = rows
        .iter()
        .position(|r| inside(r).contains(value))
        .unwrap_or_else(|| panic!("{value}\n{text}"));
    let devices = rows[at + 1..]
        .iter()
        .map(|r| inside(r))
        .take_while(|r| r.starts_with("     ") && !r.trim().is_empty())
        .collect();
    (inside(rows[at]), devices)
}

/// Each device a picker's value matches shows on a row of its own,
/// indented under the value, and the value's row names no device; Enter
/// still picks the value, and a click on a device's row reaches its value.
///
/// References:
/// - ADR-1403 D7, "One list for every set of items", its note of
///   2026-12-03: the maintainer's decision 264.
#[test]
fn a_picker_shows_each_device_of_a_value_on_a_row_of_its_own() {
    // the workstation's monitors: one display under each EDID
    let shared = fixture::padnoir::shared();
    let mut t = on_maker(&shared, "display", 100, 30);
    press(&shared, &mut t, "down.layer.flow-maker");
    press(&shared, &mut t, "enter.layer.flow-maker");
    assert_eq!(t.node(), "flow.maker.picker");
    let text = text_of(&screen(&shared, &t, 100, 30, false));
    for (value, display) in [("edid:AAA:", "DP-8"), ("edid:BBB:", "HDMI-A-2")] {
        let (row, devices) = value_block(&text, value);
        assert!(!row.contains(display), "{row}\n{text}");
        assert_eq!(devices.len(), 1, "{text}");
        assert_eq!(devices[0].trim(), display, "{text}");
    }
    // Enter on the first value makes the part of its display
    press(&shared, &mut t, "enter.layer.list");
    assert_eq!(t.level(), &Level::Page);
    // the large machine's hub: many keyboards under one USB port
    let shared = fixture::large::shared();
    let mut t = on_maker(&shared, "input", 100, 30);
    for _ in 0..4 {
        press(&shared, &mut t, "down.layer.flow-maker");
    }
    press(&shared, &mut t, "enter.layer.flow-maker");
    let text = text_of(&screen(&shared, &t, 100, 30, false));
    let (row, devices) = value_block(&text, "path:");
    assert!(!row.contains("Keyboard"), "{row}\n{text}");
    assert!(devices.len() > 2, "{text}");
    for d in &devices {
        assert!(d.contains("Keyboard") && !d.contains(", "), "{d}\n{text}");
    }
    // from Other…, a click on a device's row highlights its value
    let shared = fixture::padnoir::shared();
    let mut t = on_maker(&shared, "input", 100, 30);
    for _ in 0..4 {
        press(&shared, &mut t, "down.layer.flow-maker");
    }
    press(&shared, &mut t, "enter.layer.flow-maker");
    screen(&shared, &t, 100, 30, false);
    press(&shared, &mut t, "end.layer.list");
    let buf = screen(&shared, &t, 100, 30, false);
    let (x, y) = find(&buf, "│     keyboard").expect("a device's row");
    click(&shared, &mut t, "click.layer", x + 6, y);
    match t.level() {
        Level::Maker(m) => assert_eq!(m.picker.as_ref().map(|p| p.line()), Some(0)),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_choice_makes_a_part_and_a_typed_value_is_checked() {
    let mut shared = fixture::padnoir::shared();
    let mut t = on_maker(&shared, "input", 100, 30);
    // All keyboards is a part PARTS holds already: the highlight goes to it
    keys(
        &mut shared,
        &mut t,
        &["down.layer.flow-maker", "enter.layer.flow-maker"],
    );
    assert_eq!(t.level(), &Level::Page);
    assert_eq!(
        t.state().at,
        Some(Obj::Pal(Slot::Input(
            vtium_config_tab_flow::paths::ANY_KEYBOARD.to_owned()
        )))
    );
    // a model typed after Other… makes a part of its own, and a bad one
    // is refused in one line and stays to be fixed
    let mut t = on_maker(&shared, "input", 100, 30);
    for _ in 0..6 {
        press(&shared, &mut t, "down.layer.flow-maker");
    }
    keys(
        &mut shared,
        &mut t,
        &[
            "enter.layer.flow-maker",
            "end.layer.list",
            "enter.layer.list",
        ],
    );
    type_text(&shared, &mut t, "nonsense");
    let out = press(&shared, &mut t, "enter.typing");
    assert!(
        matches!(&out[..], [Command::Change(Change::Say(m))] if m.line.contains("model is not valid")),
        "{out:?}"
    );
    assert_eq!(t.node(), "flow.maker.picker.typing");
    for _ in 0..8 {
        press(&shared, &mut t, "backspace.typing");
    }
    type_text(&shared, &mut t, "1234:abcd");
    let out = press(&shared, &mut t, "enter.typing");
    apply(&mut shared, &out);
    assert_eq!(t.level(), &Level::Page);
    assert!(
        t.state()
            .parts
            .iter()
            .any(|p| p.piece == Piece::Input("id:1234:abcd".into()))
    );
    assert!(
        shared
            .message
            .as_ref()
            .is_some_and(|m| m.line.contains("[Space]"))
    );
}

#[test]
fn new_path_s_card_names_the_terminal_and_sets_its_vts() {
    for name in ["workstation", "large"] {
        for (cols, rows) in SIZES {
            let mut shared = machine_named(name);
            let mut t = on_new_card(&mut shared, cols, rows);
            let text = shot(&shared, &mut t, &format!("new-card-{name}"), cols, rows);
            for must in [
                edit_words::NEW_TERMINAL,
                edit_words::NAME,
                edit_words::VTS,
                "display-group-",
                "[Space]",
            ] {
                assert!(text.contains(must), "{must}\n{text}");
            }
            // the VTs open the list box, and a pick changes NEW PATH alone
            let before = shared.document().text().to_owned();
            keys(
                &mut shared,
                &mut t,
                &[
                    "down.layer.flow-card",
                    "down.layer.flow-card",
                    "enter.layer.flow-card",
                    "down.layer.list",
                    "down.layer.list",
                    "enter.layer.list",
                ],
            );
            assert_eq!(shared.document().text(), before);
            assert_eq!(t.state().new.setting("vt"), "2");
        }
    }
}

#[test]
fn a_part_s_label_is_typed_and_set_as_one_change() {
    for (name, mut shared) in machines() {
        for (cols, rows) in SIZES {
            let mut t = tab_at(&shared, cols, rows);
            let part = first(&shared, &t, "display", "PARTS");
            assert!(go_to(&shared, &mut t, &part, "PARTS"));
            press(&shared, &mut t, "enter.view.flow");
            press(&shared, &mut t, "enter.layer.flow-detail");
            assert_eq!(t.node(), "flow.detail.typing");
            type_text(&shared, &mut t, "Big screen");
            let text = shot(&shared, &mut t, &format!("label-typing-{name}"), cols, rows);
            assert!(
                text.contains("Big screen_") && text.contains(edit_words::LABEL_HINT),
                "{text}"
            );
            assert_eq!(
                press(&shared, &mut t, "esc.typing"),
                [
                    Command::Request(Request::Close),
                    Command::Change(Change::Quiet)
                ]
            );
            assert_eq!(t.node(), "flow.detail");
        }
        let mut t = tab_at(&shared, 100, 30);
        let part = first(&shared, &t, "display", "PARTS");
        assert!(go_to(&shared, &mut t, &part, "PARTS"));
        keys(
            &mut shared,
            &mut t,
            &["enter.view.flow", "enter.layer.flow-detail"],
        );
        type_text(&shared, &mut t, "Big screen");
        let out = press(&shared, &mut t, "enter.typing");
        assert_eq!(apply(&mut shared, &out), 1, "{name}");
        assert_eq!(t.node(), "flow.detail");
        assert!(
            shared.document().text().contains("= Big screen\n"),
            "{name}"
        );
        for (cols, rows) in SIZES {
            let text = shot(&shared, &mut t, &format!("label-set-{name}"), cols, rows);
            assert!(
                text.contains(&route::words::label_set("Big screen")),
                "{text}"
            );
        }
        // a label that starts with # is refused
        press(&shared, &mut t, "enter.layer.flow-detail");
        for _ in 0..12 {
            press(&shared, &mut t, "backspace.typing");
        }
        type_text(&shared, &mut t, "#x");
        let out = press(&shared, &mut t, "enter.typing");
        assert_eq!(apply(&mut shared, &out), 0);
        assert_eq!(t.node(), "flow.detail.typing");
        // a control character never reaches the label, so a new line
        // writes no section of its own
        for _ in 0..2 {
            press(&shared, &mut t, "backspace.typing");
        }
        type_text(&shared, &mut t, "Left\n[display-group x]\r\u{7f}");
        let out = press(&shared, &mut t, "enter.typing");
        apply(&mut shared, &out);
        let text = shared.document().text().to_owned();
        assert!(
            !text.lines().any(|l| l.starts_with("[display-group x]"))
                && !text.contains(['\r', '\u{7f}']),
            "{name}: {text}"
        );
    }
}

#[test]
fn revise_takes_a_path_into_new_path_and_a_puts_it_back_unchanged() {
    for (name, mut shared) in machines() {
        for (cols, rows) in SIZES {
            let mut t = tab_at(&shared, cols, rows);
            let head = first(&shared, &t, "terminal", "CONFIGURATION");
            assert!(go_to(&shared, &mut t, &head, "CONFIGURATION"));
            let out = press(&shared, &mut t, "e.view.flow");
            apply(&mut shared, &out);
            assert_eq!(t.state().new.name.as_deref(), Some(head.as_str()));
            let text = shot(&shared, &mut t, &format!("revise-{name}"), cols, rows);
            assert!(text.contains(&edit_words::path_revised(&head)), "{text}");
            // e again while NEW PATH holds the path says so and changes
            // nothing
            let before = (t.state().new.clone(), t.state().revising.clone());
            let out = press(&shared, &mut t, "e.view.flow");
            assert!(
                matches!(&out[..], [Command::Change(Change::Say(_))]),
                "{out:?}"
            );
            assert_eq!((t.state().new.clone(), t.state().revising.clone()), before);
        }
        let before = shared.document().text().to_owned();
        let mut t = tab_at(&shared, 100, 30);
        let head = first(&shared, &t, "terminal", "CONFIGURATION");
        assert!(go_to(&shared, &mut t, &head, "CONFIGURATION"));
        keys(&mut shared, &mut t, &["e.view.flow"]);
        let out = press(&shared, &mut t, "a.view.flow");
        assert_eq!(
            apply(&mut shared, &out),
            0,
            "{name}: adding it back changes nothing"
        );
        assert_eq!(shared.document().text(), before, "{name}");
        assert!(t.state().new.is_empty());
        assert_eq!(t.state().at, Some(Obj::Doc(head.clone(), Slot::Terminal)));
    }
}

#[test]
fn esc_on_a_revised_path_takes_it_out_as_one_change() {
    let mut shared = fixture::padnoir::shared();
    let mut t = tab_at(&shared, 100, 30);
    assert!(go_to(&shared, &mut t, "panel", "CONFIGURATION"));
    keys(&mut shared, &mut t, &["e.view.flow"]);
    let out = press(&shared, &mut t, "esc.view.flow");
    assert_eq!(apply(&mut shared, &out), 1);
    let text = shared.document().text();
    assert!(
        !text.contains("[display-group panel]") && !text.contains("-> panel"),
        "{text}"
    );
    assert!(t.state().new.is_empty() && t.state().revising.is_none());
    assert!(
        shared
            .message
            .as_ref()
            .is_some_and(|m| m.line == edit_words::REVISED_DROPPED)
    );
}

/// The configuration the comparisons with today's Flow tab start from,
/// on the screen map's devices: DP-8 in `desk` on VT 1, and `panel` on VT
/// 3 with an input of its own, so HDMI-A-2 is free to place.
const START: &str = "version = 1\n[display-group desk]\nvt = 1\n[display-group panel]\nvt = 3\n[rules]\ndisplay edid:AAA:0x0001:LARGE00001 -> desk\ninput path:pci-0:3.3 -> panel\ninput class:keyboard -> roaming\n";

/// The screen map's devices with [`START`] open.
fn start() -> Shared {
    machine("workstation", START, fixture::padnoir::present())
}

// What today's Flow tab writes for each comparison's keys, from
// vtium-config's tui::paths on the same configuration and devices.

/// NEW PATH: a new terminal on VT 2, HDMI-A-2 and the keyboard by its
/// USB port, then `a`. The port picker reads the keyboard's path
/// `pci-0000:15:00.0-usb-0:3.3` as a USB interface on the port
/// `pci-0000:15:00.0-usb-0`, today as in the rebuilt tab.
const ADDED: &str = "version = 1\n[display-group desk]\nvt = 1\n[display-group panel]\nvt = 3\n[display-group display-group-1]\nvt = 2\n\n[rules]\ndisplay edid:AAA:0x0001:LARGE00001 -> desk\ndisplay edid:BBB:0x0002:SMALL00001 -> display-group-1\ninput path:pci-0:3.3 -> panel\ninput path:pci-0000:15:00.0-usb-0 -> display-group-1\ninput class:keyboard -> roaming\n";

/// `panel` revised: its input taken out, HDMI-A-2 picked, then `a`.
const REVISED: &str = "version = 1\n[display-group desk]\nvt = 1\n[display-group panel]\nvt = 3\n[rules]\ndisplay edid:AAA:0x0001:LARGE00001 -> desk\ndisplay edid:BBB:0x0002:SMALL00001 -> panel\ninput class:keyboard -> roaming\n";

/// `desk`'s card: Consoles set to 3 in its list box.
const CONSOLES: &str = "version = 1\n[display-group desk]\nconsoles = 3\nvt = 1\n[display-group panel]\nvt = 3\n[rules]\ndisplay edid:AAA:0x0001:LARGE00001 -> desk\ninput path:pci-0:3.3 -> panel\ninput class:keyboard -> roaming\n";

/// DP-8's detail: the label Big screen.
const LABEL: &str = "version = 1\n[display-group desk]\nvt = 1\n[display-group panel]\nvt = 3\n[rules]\ndisplay edid:AAA:0x0001:LARGE00001 -> desk\ninput path:pci-0:3.3 -> panel\ninput class:keyboard -> roaming\n\n# The person's own names for displays and inputs. vtium shows a\n# display's label when vtium-config identifies the displays.\n[labels]\ndisplay edid:AAA:0x0001:LARGE00001 = Big screen\n";

/// NEW PATH as [`ADDED`] adds it: a new terminal on VT 2, HDMI-A-2 and
/// the keyboard by its USB port.
fn build_added(shared: &mut Shared, t: &mut FlowTab) {
    // the terminal first, through the terminal maker, with VT 2 on its card
    go_obj(shared, t, &Obj::New(Slot::Empty(Stage::Terminal)));
    keys(shared, t, &["enter.view.flow", "enter.layer.flow-maker"]);
    assert_eq!(t.node(), "flow.new-card");
    keys(
        shared,
        t,
        &[
            "down.layer.flow-card",
            "down.layer.flow-card",
            "enter.layer.flow-card",
            "down.layer.list",
            "down.layer.list",
            "enter.layer.list",
            "esc.layer",
        ],
    );
    assert_eq!(t.level(), &Level::Page);
    // HDMI-A-2 by Space, and the keyboard through the input maker's USB
    // port picker
    assert!(go_to(shared, t, "HDMI-A-2", "PARTS"));
    keys(shared, t, &["space.view.flow"]);
    go_obj(shared, t, &Obj::New(Slot::Empty(Stage::Input)));
    keys(shared, t, &["enter.view.flow"]);
    for _ in 0..4 {
        keys(shared, t, &["down.layer.flow-maker"]);
    }
    keys(shared, t, &["enter.layer.flow-maker", "enter.layer.list"]);
    assert_eq!(t.level(), &Level::Page);
}

#[test]
fn a_path_added_through_new_path_writes_what_today_s_flow_tab_writes() {
    let mut shared = start();
    let mut t = tab_at(&shared, 100, 30);
    build_added(&mut shared, &mut t);
    let before = shared.document().text().to_owned();
    let out = press(&shared, &mut t, "a.view.flow");
    assert_eq!(
        shared.document().text(),
        before,
        "the shell makes the change"
    );
    assert_eq!(apply(&mut shared, &out), 1, "{out:?}");
    assert_eq!(shared.document().text(), ADDED);
    assert!(t.state().new.is_empty());
    assert_eq!(
        t.state().at,
        Some(Obj::Doc("display-group-1".into(), Slot::Terminal))
    );
    // Undo takes the whole path back as one step
    shared.undo();
    assert_eq!(shared.document().text(), START);
}

/// How the preview `p` asked for ended, as the loop hands it to the tab.
fn previewed(shared: &Shared, t: &mut FlowTab, done: Result<Previewed, String>) -> Vec<Command> {
    t.update(
        shared,
        Action {
            row: "p.view.flow",
            carries: Carries::Previewed(done),
        },
    )
}

/// The line and the longer text the last message of `commands` says.
fn said(commands: &[Command]) -> (String, Option<String>) {
    commands
        .iter()
        .rev()
        .find_map(|c| match c {
            Command::Change(Change::Say(m)) => Some((m.line.clone(), m.more.clone())),
            _ => None,
        })
        .expect("a message")
}

/// Delete asks once, and its yes names the route by its display group, so
/// a change made while the question waits never removes another route. A
/// yes for a route that is gone by then says so and changes nothing.
#[test]
fn delete_s_yes_removes_the_route_it_named() {
    let mut shared = machine("workstation", ADDED, fixture::padnoir::present());
    let mut t = tab_at(&shared, 100, 30);
    let ask = |shared: &Shared, t: &mut FlowTab, name: &str| -> Action {
        let _ = screen(shared, t, 100, 30, true);
        assert!(go_to(shared, t, name, "CONFIGURATION"), "{name}");
        let out = press(shared, t, "delete.view.flow");
        match out.as_slice() {
            [Command::Request(Request::Ask { then, .. })] => then.clone(),
            _ => panic!("{name}: {out:?}"),
        }
    };
    let panel = ask(&shared, &mut t, "panel");
    let desk = ask(&shared, &mut t, "desk");
    let out = t.update(&shared, desk);
    assert_eq!(apply(&mut shared, &out), 1, "{out:?}");
    // the routes after desk moved up, and the yes still names panel
    let out = t.update(&shared, panel.clone());
    assert_eq!(apply(&mut shared, &out), 1, "{out:?}");
    let text = shared.document().text().to_owned();
    assert!(
        !text.contains("[display-group panel]") && text.contains("[display-group display-group-1]"),
        "{text}"
    );
    let out = t.update(&shared, panel);
    assert_eq!(apply(&mut shared, &out), 0, "{out:?}");
    assert_eq!(said(&out).0, route::words::no_route("panel"));
    assert_eq!(shared.document().text(), text);
}

/// On a vtium console, NEW PATH's status names `p` once the path is
/// complete, and `p` asks the loop to preview the configuration with the
/// path added, as `a` would write it, and changes nothing yet. The path
/// stays in NEW PATH when the console answers `error reverted` and when
/// no preview runs, and the message line says which. Where the console
/// answers `ok`, because `k` was pressed there, the path is added as `a`
/// adds it, as one change. In another terminal the status does not name
/// `p`, and `p` says that a preview needs a vtium console.
///
/// References:
/// - ADR-1403 D7, "A complete path can be previewed first".
/// - ADR-1401 D12, "A preview is a trial that always goes back".
#[test]
fn p_previews_new_path_and_only_k_on_the_console_adds_it() {
    let mut shared = start();
    shared.console.live = Live::On;
    let mut t = tab_at(&shared, 100, 30);
    build_added(&mut shared, &mut t);
    let status = words::with_preview(route::words::PATH_COMPLETE);
    let shown = text_of(&screen(&shared, &t, 100, 30, false));
    assert!(shown.contains(&status), "{shown}");
    let out = press(&shared, &mut t, "p.view.flow");
    let asked: Vec<&str> = out
        .iter()
        .filter_map(|c| match c {
            Command::Effect(Effect::Preview { text }) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(asked, [ADDED], "{out:?}");
    assert_eq!(said(&out).0, edit_words::PREVIEWING);
    assert_eq!(apply(&mut shared, &out), 0, "{out:?}");
    assert_eq!(shared.document().text(), START);
    // another key on the console, or none: the path stays in NEW PATH
    let reverted = Previewed::Reverted(2);
    let out = previewed(&shared, &mut t, Ok(reverted.clone()));
    assert_eq!(apply(&mut shared, &out), 0, "{out:?}");
    assert_eq!(
        said(&out),
        (
            route::words::TRIAL_NOT_KEPT.to_owned(),
            Some(reverted.sentence())
        )
    );
    assert!(!t.state().new.is_empty());
    // no preview ran: the path stays, and F1 says why
    let why = "sudo said no".to_owned();
    let out = previewed(&shared, &mut t, Err(why.clone()));
    assert_eq!(apply(&mut shared, &out), 0, "{out:?}");
    assert_eq!(
        said(&out),
        (route::words::TRIAL_NOT_RUN.to_owned(), Some(why))
    );
    assert!(!t.state().new.is_empty());
    assert_eq!(shared.document().text(), START);
    // k on the console: the path is added as `a` adds it
    let kept = Previewed::Kept(2);
    let out = previewed(&shared, &mut t, Ok(kept.clone()));
    assert_eq!(apply(&mut shared, &out), 1, "{out:?}");
    assert_eq!(shared.document().text(), ADDED);
    assert!(t.state().new.is_empty());
    assert_eq!(
        said(&out),
        (route::words::TRIAL_KEPT.to_owned(), Some(kept.sentence()))
    );
    // in another terminal, `p` asks for no preview
    let mut shared = start();
    shared.console.live = Live::NotVtium;
    let mut t = tab_at(&shared, 100, 30);
    build_added(&mut shared, &mut t);
    let shown = text_of(&screen(&shared, &t, 100, 30, false));
    assert!(!shown.contains(&status), "{shown}");
    assert!(shown.contains(route::words::PATH_COMPLETE), "{shown}");
    let out = press(&shared, &mut t, "p.view.flow");
    assert_eq!(out.len(), 1, "{out:?}");
    assert_eq!(said(&out).0, words::PREVIEW_NOT_HERE);
}

/// A live trial installs nothing, and the console draws only installed
/// font sets and color schemes. So `p` on a route whose draft adds a font
/// set or a color scheme the system lacks offers Save first, in the words
/// `route use` says, and asks the loop for no preview.
///
/// References:
/// - The UI spec's rules on every screen, rule 4: the Flow tab's live trial of a route is a Use, and Use offers Save first for what only the changes not saved hold.
#[test]
fn p_on_a_route_whose_draft_adds_a_font_set_or_a_scheme_offers_save_first() {
    use vtium_config_core::document::{Change as DocChange, Edit, FontSetEdit, SchemeEdit};
    let edits = [
        (
            Edit::FontSet {
                frit: "draftset".to_owned(),
                edit: FontSetEdit::Keep("source=builtin:unifont\n".to_owned()),
            },
            route::words::trial_after_save_font_set("draftset"),
        ),
        (
            Edit::Scheme {
                scheme: "mine".to_owned(),
                edit: SchemeEdit::Keep("background = #102030\nforeground = #f0f0f0\n".to_owned()),
            },
            route::words::trial_after_save_scheme("mine"),
        ),
    ];
    for (edit, offer) in edits {
        let mut shared = start();
        shared.console.live = Live::On;
        let done = shared.change(DocChange::new("drafted", Edit::All(vec![edit])));
        assert!(done.is_ok(), "{done:?}");
        let mut t = tab_at(&shared, 100, 30);
        build_added(&mut shared, &mut t);
        let out = press(&shared, &mut t, "p.view.flow");
        assert!(
            !out.iter()
                .any(|c| matches!(c, Command::Effect(Effect::Preview { .. }))),
            "{out:?}"
        );
        assert_eq!(said(&out), (offer.line, offer.more));
        assert_eq!(apply(&mut shared, &out), 0, "{out:?}");
        assert!(!t.state().new.is_empty(), "the route stays in NEW ROUTE");
    }
}

#[test]
fn a_revised_path_writes_what_today_s_flow_tab_writes() {
    let mut shared = start();
    let mut t = tab_at(&shared, 100, 30);
    assert!(go_to(&shared, &mut t, "panel", "CONFIGURATION"));
    keys(&mut shared, &mut t, &["e.view.flow", "enter.view.flow"]);
    assert_eq!(t.node(), "flow.new-card");
    // the card's last line is the path's input, which Enter takes out
    keys(
        &mut shared,
        &mut t,
        &["end.layer.flow-card", "enter.layer.flow-card", "esc.layer"],
    );
    assert!(t.state().new.inputs.is_empty());
    assert!(go_to(&shared, &mut t, "HDMI-A-2", "PARTS"));
    keys(&mut shared, &mut t, &["space.view.flow"]);
    let out = press(&shared, &mut t, "a.view.flow");
    assert_eq!(apply(&mut shared, &out), 1, "{out:?}");
    assert_eq!(shared.document().text(), REVISED);
}

#[test]
fn a_card_s_change_and_a_label_write_what_today_s_flow_tab_writes() {
    let mut shared = start();
    let mut t = tab_at(&shared, 100, 30);
    assert!(go_to(&shared, &mut t, "desk", "CONFIGURATION"));
    keys(
        &mut shared,
        &mut t,
        &[
            "enter.view.flow",
            "down.layer.flow-card",
            "down.layer.flow-card",
            "down.layer.flow-card",
            "enter.layer.flow-card",
            "down.layer.list",
            "down.layer.list",
            "enter.layer.list",
        ],
    );
    assert_eq!(shared.document().text(), CONSOLES);
    let mut shared = start();
    let mut t = tab_at(&shared, 100, 30);
    assert!(go_to(&shared, &mut t, "DP-8", "PARTS"));
    keys(
        &mut shared,
        &mut t,
        &["enter.view.flow", "enter.layer.flow-detail"],
    );
    type_text(&shared, &mut t, "Big screen");
    keys(&mut shared, &mut t, &["enter.typing"]);
    assert_eq!(shared.document().text(), LABEL);
}

/// A head with a key the Flow tab does not write and a comment, which a
/// rename keeps.
const KEPT: &str = "version = 1\n[display-group desk]\nvt = 1\nsmooth-scroll = on\n# desk by the window\n[display-group panel]\nvt = 3\n[rules]\ndisplay edid:AAA:0x0001:LARGE00001 -> desk\ninput path:pci-0:3.3 -> panel\ninput class:keyboard -> roaming\n";

/// [`KEPT`] with `desk` renamed `work`: the section's heading and the
/// rule that sends to it change, and nothing else.
const KEPT_RENAMED: &str = "version = 1\n[display-group work]\nvt = 1\nsmooth-scroll = on\n# desk by the window\n[display-group panel]\nvt = 3\n[rules]\ndisplay edid:AAA:0x0001:LARGE00001 -> work\ninput path:pci-0:3.3 -> panel\ninput class:keyboard -> roaming\n";

/// The name line opens on the terminal's name, and the first character
/// typed replaces it whole, so no step erases it. A name another terminal
/// has is refused, and the line stays open with it offered, so the next
/// name typed replaces it too (every screen rule 8).
#[test]
fn a_name_typed_on_a_terminal_s_card_replaces_its_name_whole() {
    let mut shared = machine("workstation", KEPT, fixture::padnoir::present());
    let mut t = tab_at(&shared, 100, 30);
    assert!(go_to(&shared, &mut t, "desk", "CONFIGURATION"));
    keys(
        &mut shared,
        &mut t,
        &["enter.view.flow", "enter.layer.flow-card"],
    );
    assert_eq!(t.node(), "flow.card.typing");
    type_text(&shared, &mut t, "panel");
    let out = press(&shared, &mut t, "enter.typing");
    assert_eq!(apply(&mut shared, &out), 0, "{out:?}");
    assert_eq!(t.node(), "flow.card.typing");
    type_text(&shared, &mut t, "work");
    let out = press(&shared, &mut t, "enter.typing");
    // the message line says what changed: the old name and the new one
    assert_eq!(said(&out).0, edit_words::renamed("desk", "work"));
    assert_eq!(apply(&mut shared, &out), 1, "{out:?}");
    assert_eq!(shared.document().text(), KEPT_RENAMED);
}

#[test]
fn renaming_a_terminal_keeps_its_head_s_other_keys_and_comments() {
    // on its card in CONFIGURATION
    let mut shared = machine("workstation", KEPT, fixture::padnoir::present());
    let mut t = tab_at(&shared, 100, 30);
    assert!(go_to(&shared, &mut t, "desk", "CONFIGURATION"));
    keys(
        &mut shared,
        &mut t,
        &["enter.view.flow", "enter.layer.flow-card"],
    );
    assert_eq!(t.node(), "flow.card.typing");
    for _ in 0..64 {
        press(&shared, &mut t, "backspace.typing");
    }
    type_text(&shared, &mut t, "work");
    let out = press(&shared, &mut t, "enter.typing");
    assert_eq!(apply(&mut shared, &out), 1, "{out:?}");
    assert_eq!(shared.document().text(), KEPT_RENAMED);
    shared.undo();
    assert_eq!(shared.document().text(), KEPT);
    // revised in NEW PATH, renamed on its card there, and added back
    let mut shared = machine("workstation", KEPT, fixture::padnoir::present());
    let mut t = tab_at(&shared, 100, 30);
    assert!(go_to(&shared, &mut t, "desk", "CONFIGURATION"));
    keys(
        &mut shared,
        &mut t,
        &["e.view.flow", "enter.view.flow", "enter.layer.flow-card"],
    );
    assert_eq!(t.node(), "flow.card.typing");
    for _ in 0..64 {
        press(&shared, &mut t, "backspace.typing");
    }
    type_text(&shared, &mut t, "work");
    keys(&mut shared, &mut t, &["enter.typing", "esc.layer"]);
    assert_eq!(t.state().new.name.as_deref(), Some("work"));
    let out = press(&shared, &mut t, "a.view.flow");
    assert_eq!(apply(&mut shared, &out), 1, "{out:?}");
    assert_eq!(shared.document().text(), KEPT_RENAMED);
}

/// Two rules that send one keyboard to two terminals that share a VT:
/// vtium sends it to `desk` by the first, and the second, which the first
/// shadows, takes nothing.
const SHADOWED: &str = "version = 1\n[display-group desk]\nvt = 1\n[display-group panel]\nvt = 1\n[rules]\ndisplay edid:AAA:0x0001:LARGE00001 -> desk\ninput path:pci-0:3.3 -> desk\ninput path:pci-0:3.3 -> panel\ninput class:keyboard -> roaming\n";

#[test]
fn an_edit_leaves_a_shadowed_rule_as_written() {
    let mut shared = machine("workstation", SHADOWED, fixture::padnoir::present());
    let mut t = tab_at(&shared, 100, 30);
    assert!(go_to(&shared, &mut t, "DP-8", "PARTS"));
    keys(
        &mut shared,
        &mut t,
        &["enter.view.flow", "enter.layer.flow-detail"],
    );
    type_text(&shared, &mut t, "Big screen");
    keys(&mut shared, &mut t, &["enter.typing"]);
    let text = shared.document().text();
    let rules = |text: &str| -> Vec<String> {
        text.lines()
            .skip_while(|l| *l != "[rules]")
            .skip(1)
            .take_while(|l| !l.is_empty() && !l.starts_with('['))
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(rules(text), rules(SHADOWED), "{text}");
    assert!(text.starts_with(SHADOWED), "{text}");
    assert!(
        text.contains("display edid:AAA:0x0001:LARGE00001 = Big screen\n"),
        "{text}"
    );
}

/// A tab on the node `node` of the editing, on the machine `shared`.
fn on_node(shared: &mut Shared, node: &str) -> FlowTab {
    let mut t = match node {
        "flow.card" | "flow.card.list" | "flow.card.typing" => on_card(shared, 100, 30),
        "flow.new-card" => on_new_card(shared, 100, 30),
        _ if node.starts_with("flow.maker") => on_maker(shared, "display", 100, 30),
        _ => {
            let mut t = tab_at(shared, 100, 30);
            let part = first(shared, &t, "display", "PARTS");
            assert!(go_to(shared, &mut t, &part, "PARTS"));
            press(shared, &mut t, "enter.view.flow");
            t
        }
    };
    let rows: &[&'static str] = match node {
        "flow.card.list" => &["down.layer.flow-card", "enter.layer.flow-card"],
        "flow.card.typing" => &["enter.layer.flow-card"],
        "flow.maker.picker" => &["down.layer.flow-maker", "enter.layer.flow-maker"],
        "flow.maker.picker.typing" => &[
            "down.layer.flow-maker",
            "enter.layer.flow-maker",
            "end.layer.list",
            "enter.layer.list",
        ],
        "flow.detail.typing" => &["enter.layer.flow-detail"],
        _ => &[],
    };
    keys(shared, &mut t, rows);
    assert_eq!(t.node(), node);
    t
}

/// Whether the row `row` is one the shell answers, which reaches the tab
/// as nothing it acts on: quitting, the tabs, Undo and Redo, F1, Find,
/// the action bar's More and the key line, and the keys that do nothing
/// while a value is typed.
fn shell_row(row: &str) -> bool {
    let verb = row.split('.').next().unwrap_or("");
    matches!(
        verb,
        "q" | "tab"
            | "shift-tab"
            | "ctrl-c"
            | "ctrl-z"
            | "ctrl-y"
            | "f1"
            | "period"
            | "key-line"
            | "action"
    ) || (row.ends_with(".typing") && matches!(verb, "click" | "wheel"))
        // Ctrl+F and `?` are the shell's, but in a list box, which opens
        // its own search
        || (verb == "ctrl-f" && row != "ctrl-f.layer.list")
}

#[test]
fn every_row_of_each_editing_node_does_what_the_key_table_says() {
    for node in [
        "flow.card",
        "flow.card.list",
        "flow.card.typing",
        "flow.new-card",
        "flow.maker",
        "flow.maker.picker",
        "flow.maker.picker.typing",
        "flow.detail.typing",
    ] {
        let rows: Vec<&'static str> = contract::node(node)
            .expect("the node")
            .rows()
            .map(|r| r.id)
            .collect();
        assert!(!rows.is_empty(), "{node}");
        for name in ["workstation", "large"] {
            // Each key gets a fresh tab. The test checks the commands
            // without applying them, so the machine stays the same.
            let mut shared = machine_named(name);
            let before = shared.document().text().to_owned();
            for row in &rows {
                let mut t = on_node(&mut shared, node);
                let out = t.update(&shared, Action::of(row));
                if shell_row(row) {
                    assert!(out.is_empty(), "{name} {node}: {row} returned {out:?}");
                    assert_eq!(t.node(), node, "{name} {node}: {row}");
                }
                // only Enter keeps a change, and none of these rows' own
                // action changes the document without a command
                assert_eq!(shared.document().text(), before, "{name} {node}: {row}");
                let esc = row.starts_with("esc");
                if esc {
                    assert_ne!(t.node(), node, "{name} {node}: {row} leaves it");
                }
            }
        }
    }
}
