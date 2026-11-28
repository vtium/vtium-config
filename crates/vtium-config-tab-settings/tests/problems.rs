//! A setting whose value vtium cannot take, as the check found it: its
//! row's mark says `problem`, the foot says the check's words while the
//! key is highlighted, and the tab answers the key's fix, which the action
//! bar offers as `[f] Fix`. A line inside a section, and a check that has
//! not judged the configuration as it stands, mark no row.
//!
//! References:
//! - ADR-1403 D11, "Problems and their fixes": a setting's row that shows
//!   a problem offers `[f] Fix`, the problem's fix from the one table.

mod common;

use std::path::PathBuf;

use common::{act, offered, rows_of, screen};
use vtium_config_core::document::{Change, Edit};
use vtium_config_core::drafts::{Checked, Verdict};
use vtium_config_core::fixes::{Fix, Kind};
use vtium_config_core::fixture;
use vtium_config_core::ui::{Action, Shared};
use vtium_config_tab_settings::Settings;
use vtium_config_widgets::tab::Tab;

/// The check's words for a font size vtium cannot take.
const HUGE: &str = "`font-size` cannot be \"huge\". Change it to a whole number from 6 to 72.";

/// The screen map's machine with `font-size = huge` as its
/// configuration's first line, and the check's answer that names the
/// line: the first, or where `in_a_look`, the last, a look's own
/// `font-size` in a section added at the end.
fn machine(in_a_look: bool) -> Shared {
    let mut shared = fixture::padnoir::shared();
    let text = shared.document().text().to_owned();
    let mut text = format!("font-size = huge\n{text}");
    if in_a_look {
        text.push_str("\n[look huge]\nfont-size = huge\n");
    }
    let done = shared.change(Change::new("font-size", Edit::Text(text)));
    assert!(done.is_ok(), "{done:?}");
    let line = if in_a_look {
        shared.document().text().lines().count()
    } else {
        1
    };
    let shown = PathBuf::from(format!("{}/workstation.conf", fixture::DRAFTS));
    let checked = Checked {
        verdict: Verdict::Failed,
        problems: vec![format!("{}:{line}: {HUGE}", shown.display())],
        notes: Vec::new(),
    };
    shared.checked(checked, shown);
    shared
}

/// The tab on the key `name`, as Find's Enter puts it there, drawn.
fn on_key(shared: &Shared, name: &str) -> Settings {
    let mut tab = Settings::new(true);
    screen(&tab, shared, 100, 30, true);
    let item = tab
        .find_items(shared)
        .into_iter()
        .find(|i| i.name == name)
        .expect("the key is found");
    tab.update(shared, Action::item("enter.typing.find", item.index));
    screen(&tab, shared, 100, 30, true);
    tab
}

fn offers_fix(tab: &Settings, shared: &Shared) -> bool {
    offered(tab, shared)
        .iter()
        .any(|r| r.id == "f.layer.settings-section")
}

#[test]
fn a_key_whose_value_vtium_cannot_take_is_marked_says_why_and_offers_its_fix() {
    let shared = machine(false);
    let mut tab = on_key(&shared, "font-size");
    assert_eq!(tab.node(), "settings.section");
    assert_eq!(
        tab.fix(&shared),
        Some(Fix::with(Kind::BadSetting, "font-size"))
    );
    assert!(offers_fix(&tab, &shared));
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true));
    let row = rows
        .iter()
        .find(|r| r.contains(" font-size "))
        .expect("the key's row");
    assert!(row.contains("problem"), "{row}");
    assert!(
        rows.iter()
            .any(|r| r.contains("`font-size` cannot be \"huge\"")),
        "the foot says the check's words:\n{}",
        rows.join("\n")
    );
    // the next key shows no problem, and offers no fix
    act(&mut tab, &shared, "down.layer.settings-section");
    assert_ne!(tab.key().map(|k| k.name), Some("font-size"));
    assert_eq!(tab.fix(&shared), None);
    assert!(!offers_fix(&tab, &shared));
}

#[test]
fn a_bad_value_inside_a_section_marks_no_top_level_row() {
    let shared = machine(true);
    let tab = on_key(&shared, "font-size");
    assert_eq!(tab.fix(&shared), None);
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true));
    assert!(
        !rows.iter().any(|r| r.contains("problem")),
        "{}",
        rows.join("\n")
    );
}

#[test]
fn a_check_of_an_earlier_state_of_the_configuration_marks_no_row() {
    let mut shared = machine(false);
    let text = format!("{}# a change after the check\n", shared.document().text());
    let done = shared.change(Change::new("a comment", Edit::Text(text)));
    assert!(done.is_ok(), "{done:?}");
    let tab = on_key(&shared, "font-size");
    assert_eq!(tab.fix(&shared), None);
}
