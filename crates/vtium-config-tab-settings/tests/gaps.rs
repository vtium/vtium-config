//! Behaviours of the old TUI's Settings view that the rebuilt Settings
//! tab keeps and that no other test checked: each of vtium's own key
//! bindings that the configuration leaves alone shows its built-in
//! binding marked as the default, and the highlighted key stays in view at
//! the end of a section longer than its pane, also after the screen
//! shrinks.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts": the Settings tab's sections and their keys.
//! - ADR-1206 D10, "Designed for 100×30, usable at 80×25": each screen at both sizes.

mod common;

use common::{act, repeat, rows_of, screen};
use vtium_config_core::commands::value_text;
use vtium_config_core::ui::Shared;
use vtium_config_tab_settings::sections;
use vtium_config_tab_settings::{Settings, words};

/// Goes from the list of sections to the key numbered `at`.
fn go_to(tab: &mut Settings, shared: &Shared, at: usize) {
    screen(tab, shared, 100, 30, true);
    let entry = tab.table().entries[at];
    let first = tab.table().sections[entry.section].keys.start;
    repeat(tab, shared, "down.view", entry.section);
    act(tab, shared, "enter.view.settings");
    repeat(tab, shared, "down.layer.settings-section", at - first);
    screen(tab, shared, 100, 30, true);
}

/// The row of the keys' pane that lists `name`, in `rows`.
fn pane_row<'a>(rows: &'a [String], name: &str) -> Option<&'a String> {
    let start = format!("│   {name} ");
    rows.iter().find(|r| r.contains(&start))
}

/// Every key binding of vtium's own, on a configuration that sets none,
/// shows the binding vtium has built in, and is marked as the default on
/// its row.
#[test]
fn each_key_binding_left_alone_shows_its_built_in_binding_marked_default() {
    let shared = common::fresh();
    let tab = Settings::new(true);
    let bindings: Vec<usize> = tab
        .table()
        .entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.key.name.starts_with("key-"))
        .map(|(at, _)| at)
        .collect();
    let in_table = vtium_settings::keys::KEYS
        .iter()
        .filter(|k| k.name.starts_with("key-"))
        .count();
    assert!(!bindings.is_empty());
    assert_eq!(bindings.len(), in_table, "the tab shows every key binding");
    for at in bindings {
        let mut tab = Settings::new(true);
        go_to(&mut tab, &shared, at);
        let key = tab.key().expect("a key is highlighted");
        let value = sections::value(key, shared.document());
        let built_in = value_text(key, None).0;
        assert_eq!(value.text, built_in, "{}", key.name);
        assert_eq!(value.mark(), Some(words::DEFAULT), "{}", key.name);
        let rows = rows_of(&screen(&tab, &shared, 100, 30, true));
        let row = pane_row(&rows, key.name)
            .unwrap_or_else(|| panic!("{} is not in the pane:\n{}", key.name, rows.join("\n")));
        assert!(
            row.contains(words::DEFAULT),
            "{}: {row:?} carries no mark",
            key.name
        );
    }
}

/// The last key of the section with the most keys is in view when the
/// highlight reaches it, at 100×30 and again once the screen shrinks to
/// 80×25; going back to the section's first key brings that one into view
/// at the smaller size.
#[test]
fn the_highlighted_key_stays_in_view_at_a_section_s_end_and_after_the_screen_shrinks() {
    for (machine, build) in common::machines() {
        let shared = build();
        let mut tab = Settings::new(true);
        let longest = tab
            .table()
            .sections
            .iter()
            .max_by_key(|s| s.keys.len())
            .expect("a section")
            .keys
            .clone();
        assert!(
            longest.len() > 16,
            "{machine}: a section longer than the pane"
        );
        go_to(&mut tab, &shared, longest.end - 1);
        let last = tab.key().expect("the last key").name;
        for (w, h) in [(100, 30), (80, 25)] {
            let rows = rows_of(&screen(&tab, &shared, w, h, true));
            assert!(
                pane_row(&rows, last).is_some(),
                "{machine} {w}×{h}: {last} is not in view:\n{}",
                rows.join("\n")
            );
        }
        repeat(
            &mut tab,
            &shared,
            "up.layer.settings-section",
            longest.len() - 1,
        );
        let first = tab.key().expect("the first key").name;
        let rows = rows_of(&screen(&tab, &shared, 80, 25, true));
        assert!(
            pane_row(&rows, first).is_some(),
            "{machine} 80×25: {first} is not in view:\n{}",
            rows.join("\n")
        );
    }
}
