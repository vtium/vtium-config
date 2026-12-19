//! The lists of a Flow card, driven through the TUI with the six tabs:
//! Enter on a card's Look shows the draft's looks as a list box under the
//! line, on an added path's card and on NEW PATH's, and a kept pick is one
//! change on the first and changes NEW PATH alone on the second. NEW
//! PATH's card lists its displays and inputs one to a line, and Enter on
//! its VTs shows the VTs as a list box.
//!
//! References:
//! - ADR-1403 D7, "One list for every set of items": a card's displays,
//!   devices and VTs, and the looks to choose from, as a list.
//! - ADR-1403 D11, "The list box": the list box under a card's line, a
//!   kept pick as one change, and Esc closing it unchanged.

use vtium_config_tab_flow::edit::words as card_words;
use vtium_config_tab_flow::words as flow_words;

use crate::explore::press_of;
use crate::sim::{Machine, Sim, Term};

/// The sizes each check runs at.
const SIZES: [(u16, u16); 2] = [(100, 30), (80, 25)];

/// Presses the keys `keys`, by the alphabet's names.
fn keys(sim: &mut Sim, keys: &[&str]) -> Vec<String> {
    keys.iter()
        .flat_map(|k| sim.press(press_of(k)).effects)
        .collect()
}

/// The screen's rows from the first that starts, after its indent, with
/// `label`.
fn row_of(sim: &Sim, label: &str) -> Option<String> {
    sim.screen()
        .into_iter()
        .find(|r| r.trim_start().starts_with(label))
}

/// The rows of the list box open under the card's line `label`: the rows
/// below the line that the box's border starts.
fn list_rows(sim: &Sim, label: &str) -> Vec<String> {
    let screen = sim.screen();
    let at = screen
        .iter()
        .position(|r| r.trim_start().starts_with(label))
        .expect("the line");
    screen
        .into_iter()
        .skip(at.saturating_add(1))
        .take_while(|r| r.contains('│') || r.contains('└') || r.contains('┌'))
        .collect()
}

#[test]
fn enter_on_an_added_path_s_look_shows_the_looks_as_a_list_box_and_keeps_a_pick_as_one_change() {
    for (cols, rows) in SIZES {
        // the card of panel, which names no look
        let mut sim = Sim::reach((Term::Vtium, Machine::Map, cols, rows), &["Down", "Enter"]);
        assert_eq!(sim.app.node(), "flow.card", "{cols}×{rows}");
        keys(&mut sim, &["Down", "Enter"]);
        assert_eq!(
            sim.app.node(),
            "flow.card.list",
            "{cols}×{rows}\n{}",
            sim.screen().join("\n")
        );
        let list = list_rows(&sim, card_words::LOOK).join("\n");
        for look in [card_words::DEFAULT_LOOK, "big"] {
            assert!(list.contains(look), "{cols}×{rows}: {look} in\n{list}");
        }
        // Esc closes the list box and changes nothing
        assert!(keys(&mut sim, &["Esc"]).is_empty(), "{cols}×{rows}");
        assert_eq!(sim.app.node(), "flow.card");
        // the pick of big is one change, and the line shows it
        let before = sim.app.shared().document().count();
        keys(&mut sim, &["Enter", "Down"]);
        let did = keys(&mut sim, &["Enter"]);
        assert_eq!(did, ["change"], "{cols}×{rows}");
        assert_eq!(sim.app.node(), "flow.card");
        assert_eq!(sim.app.shared().document().count(), before + 1);
        let line = row_of(&sim, card_words::LOOK).expect("the Look line");
        assert!(line.contains("big"), "{cols}×{rows}: {line}");
        let text = sim.app.shared().document().text().to_owned();
        let panel = text
            .split("[display-group panel]")
            .nth(1)
            .and_then(|s| s.split("\n[").next())
            .expect("panel's section");
        assert!(panel.contains("look = big"), "{cols}×{rows}: {panel}");
    }
}

#[test]
fn enter_on_new_path_s_look_shows_the_looks_as_a_list_box_and_a_pick_changes_new_path_alone() {
    for (cols, rows) in SIZES {
        // NEW PATH holds desk, revised, whose look is big
        let mut sim = Sim::reach(
            (Term::Vtium, Machine::Map, cols, rows),
            &["Alt-O", "e", "Enter"],
        );
        assert_eq!(sim.app.node(), "flow.new-card", "{cols}×{rows}");
        keys(&mut sim, &["Down", "Enter"]);
        assert_eq!(sim.app.node(), "flow.card.list", "{cols}×{rows}");
        let list = list_rows(&sim, card_words::LOOK).join("\n");
        for look in [card_words::DEFAULT_LOOK, "big"] {
            assert!(list.contains(look), "{cols}×{rows}: {look} in\n{list}");
        }
        // the highlight starts on big, and the default look is above it
        let before = sim.app.shared().document().content().clone();
        keys(&mut sim, &["Up"]);
        assert!(keys(&mut sim, &["Enter"]).is_empty(), "{cols}×{rows}");
        assert_eq!(sim.app.node(), "flow.new-card");
        assert_eq!(*sim.app.shared().document().content(), before);
        let line = row_of(&sim, card_words::LOOK).expect("the Look line");
        assert!(
            line.contains(card_words::DEFAULT_LOOK),
            "{cols}×{rows}: {line}"
        );
    }
}

#[test]
fn new_path_s_card_lists_its_displays_and_inputs_one_to_a_line_and_shows_its_vts_as_a_list_box() {
    for (cols, rows) in SIZES {
        // NEW PATH holds gpu0, revised, with its four displays and its
        // inputs
        let mut sim = Sim::reach(
            (Term::Vtium, Machine::Large, cols, rows),
            &["Alt-O", "e", "Enter"],
        );
        assert_eq!(sim.app.node(), "flow.new-card", "{cols}×{rows}");
        let screen = sim.screen();
        let parts = |label: &str| {
            screen
                .iter()
                .filter(|r| r.trim_start().starts_with(&format!("{label} ")))
                .count()
        };
        // the lines that fit show one part each: at least the displays,
        // since they come first
        assert!(
            parts(card_words::DISPLAY) >= 2,
            "{cols}×{rows}\n{}",
            screen.join("\n")
        );
        // the VTs line opens the list box of the VTs
        keys(&mut sim, &["Down", "Down", "Enter"]);
        assert_eq!(sim.app.node(), "flow.card.list", "{cols}×{rows}");
        let list = list_rows(&sim, card_words::VTS).join("\n");
        for vt in [
            vtium_config_core::route::words::EVERY_VT.to_owned(),
            flow_words::vt_words(&[1]),
            flow_words::vt_words(&[2]),
        ] {
            assert!(list.contains(&vt), "{cols}×{rows}: {vt} in\n{list}");
        }
        // a pick of VT 1 changes NEW PATH alone, and the heading names it
        let before = sim.app.shared().document().content().clone();
        assert!(keys(&mut sim, &["Down", "Enter"]).is_empty());
        assert_eq!(sim.app.node(), "flow.new-card");
        assert_eq!(*sim.app.shared().document().content(), before);
        let line = row_of(&sim, card_words::VTS).expect("the VTs line");
        assert!(
            line.contains(&flow_words::vt_words(&[1])),
            "{cols}×{rows}: {line}"
        );
    }
}
