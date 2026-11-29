//! Add to a font set, on `a`, driven through the tab's `Tab` methods on
//! the screen map's machine: the question on an active style asks which
//! font set and then which role, offering only the roles the font fits
//! and always the text font, and its last pick hands the Looks tab the
//! font; Esc closes it unchanged; it refuses a whole group and a font
//! that is not active; and a proportional font says so in its facts. Each
//! screen is drawn at 100×30 and at 80×25.
//!
//! References:
//! - ADR-1403 D11, its note of 2026-11-29: Add to a font set and its question.
//! - ADR-1205 D2: a family or a single style, never a whole class.
//! - ADR-1205 D6, its note of 2026-11-29: the roles a font fits, and a proportional text font.

mod common;

use std::path::PathBuf;

use common::{DEJAVU, SIZES, act, check_rows, rows_of, screen};
use vtium_config_core::fixture;
use vtium_config_core::fontset::{SetRole, ToFontSet};
use vtium_config_core::ui::{Action, Carries, Change, Command, Request, Shared};
use vtium_config_tab_fonts::list::Sel;
use vtium_config_tab_fonts::states::Item;
use vtium_config_tab_fonts::{Fonts, add, words};
use vtium_config_widgets::tab::Tab;

/// The screen map's Terminus strike, which nothing activates.
const TERMINUS: &str = "/usr/share/fonts/misc/ter-u16n.otb";

/// The message line `commands` say, where they say one.
fn said(commands: &[Command]) -> Option<String> {
    commands.iter().find_map(|c| match c {
        Command::Change(Change::Say(m)) => Some(m.line.clone()),
        _ => None,
    })
}

/// The tab drawn at 100×30, with the font file at `path` highlighted, as
/// Find highlights it.
fn on_file(shared: &Shared, path: &str) -> Fonts {
    let mut tab = Fonts::new(true);
    screen(&tab, shared, 100, 30, true);
    let i = shared
        .found
        .fonts
        .files()
        .iter()
        .position(|f| f.path() == std::path::Path::new(path))
        .unwrap_or_else(|| panic!("no font file {path}"));
    let at = tab
        .known(shared)
        .position(Item::File(i))
        .unwrap_or_else(|| panic!("{path} is not listed"));
    let made = tab.update(shared, Action::item("enter.typing.find", at));
    assert!(made.is_empty(), "{made:?}");
    screen(&tab, shared, 100, 30, true);
    assert_eq!(tab.sel(), Sel::Item(Item::File(i)));
    tab
}

/// The first three words of `text`, which a narrow pane keeps on one
/// line when it wraps the rest.
fn start(text: &str) -> String {
    text.split_whitespace()
        .take(3)
        .collect::<Vec<_>>()
        .join(" ")
}

/// The font the Looks tab is handed in `commands`.
fn handed(commands: &[Command]) -> ToFontSet {
    match commands {
        [Command::Request(Request::Hand { tab, action })] => {
            assert_eq!(*tab, "looks");
            match &action.carries {
                Carries::FontSet(to) => (**to).clone(),
                other => panic!("the action carries {other:?}"),
            }
        }
        _ => panic!("not one hand-over: {commands:?}"),
    }
}

#[test]
fn the_question_asks_the_font_set_then_the_role_and_hands_the_font_over() {
    let shared = fixture::padnoir::shared();
    let mut tab = on_file(&shared, DEJAVU);
    let made = act(&mut tab, &shared, add::ROW);
    assert!(made.is_empty(), "{made:?}");
    assert_eq!(tab.node(), add::NODE);
    for (w, h) in SIZES {
        let buf = screen(&tab, &shared, w, h, true);
        check_rows(&buf, w, h);
        let rows = rows_of(&buf).join("\n");
        assert!(rows.contains(words::NEW_FONT_SET), "{w}×{h}:\n{rows}");
        assert!(
            rows.contains("proof"),
            "{w}×{h}: the font sets are listed:\n{rows}"
        );
        assert!(rows.contains(&start(words::ASK_SET)), "{w}×{h}:\n{rows}");
    }
    // New font set, the first choice
    let made = act(&mut tab, &shared, "enter.layer.list");
    assert!(made.is_empty(), "{made:?}");
    assert_eq!(tab.node(), add::NODE);
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    for role in [SetRole::Text, SetRole::Symbols, SetRole::Fallback] {
        assert!(rows.contains(words::role_name(role)), "{role:?}:\n{rows}");
    }
    for role in [SetRole::Emoji, SetRole::Scripts] {
        assert!(
            !rows.contains(words::role_name(role)),
            "{role:?} offered:\n{rows}"
        );
    }
    assert!(
        rows.contains(&start(&words::ask_role(words::NEW_FONT_SET))),
        "{rows}"
    );
    // the text font, the first role
    let made = act(&mut tab, &shared, "enter.layer.list");
    let to = handed(&made);
    assert_eq!(
        to,
        ToFontSet {
            set: None,
            role: SetRole::Text,
            path: PathBuf::from(DEJAVU),
        }
    );
    assert_eq!(tab.node(), "fonts");
}

#[test]
fn an_existing_font_set_and_another_role_go_over_too() {
    let shared = fixture::padnoir::shared();
    let mut tab = on_file(&shared, DEJAVU);
    act(&mut tab, &shared, add::ROW);
    screen(&tab, &shared, 100, 30, true);
    // the font sets after New font set, in the order of their names:
    // broken, latin1, minspec-16, proof
    for _ in 0..4 {
        act(&mut tab, &shared, "down.layer.list");
    }
    act(&mut tab, &shared, "enter.layer.list");
    screen(&tab, &shared, 100, 30, true);
    act(&mut tab, &shared, "end.layer.list");
    let made = act(&mut tab, &shared, "enter.layer.list");
    let to = handed(&made);
    assert_eq!(to.set.as_deref(), Some("proof"));
    assert_eq!(to.role, SetRole::Fallback);
}

#[test]
fn esc_closes_the_question_and_changes_nothing() {
    let shared = fixture::padnoir::shared();
    let mut tab = on_file(&shared, DEJAVU);
    act(&mut tab, &shared, add::ROW);
    screen(&tab, &shared, 100, 30, true);
    let made = act(&mut tab, &shared, "esc.layer.list");
    assert!(made.is_empty(), "{made:?}");
    assert_eq!(tab.node(), "fonts");
}

#[test]
fn a_whole_group_and_a_font_that_is_not_active_are_refused() {
    let shared = fixture::padnoir::shared();
    let mut tab = Fonts::new(true);
    screen(&tab, &shared, 100, 30, true);
    assert_eq!(tab.sel(), Sel::Filter);
    let made = act(&mut tab, &shared, add::ROW);
    assert_eq!(said(&made).as_deref(), Some(words::ADD_ON_GROUP));
    // the first node under the filter line: bitmap or outline
    act(&mut tab, &shared, "down.view");
    if matches!(tab.sel(), Sel::Activate) {
        act(&mut tab, &shared, "down.view");
    }
    assert!(matches!(tab.sel(), Sel::Node(_)), "{:?}", tab.sel());
    let made = act(&mut tab, &shared, add::ROW);
    assert_eq!(said(&made).as_deref(), Some(words::ADD_ON_GROUP));
    assert_eq!(tab.node(), "fonts");
    let mut tab = on_file(&shared, TERMINUS);
    let made = act(&mut tab, &shared, add::ROW);
    let line = said(&made).unwrap_or_default();
    assert_eq!(line, words::add_not_active("Terminus Regular"), "{line}");
    assert_eq!(tab.node(), "fonts");
}

#[test]
fn the_bar_offers_add_to_set_on_the_list() {
    let shared = fixture::padnoir::shared();
    let tab = on_file(&shared, DEJAVU);
    assert!(
        contract_rows(&tab, &shared).contains(&add::ROW),
        "{:?}",
        contract_rows(&tab, &shared)
    );
}

/// The ids of the rows the tab's bar offers.
fn contract_rows(tab: &Fonts, shared: &Shared) -> Vec<&'static str> {
    tab.bar(shared).iter().map(|r| r.id).collect()
}
