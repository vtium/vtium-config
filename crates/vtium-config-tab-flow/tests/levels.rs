//! The Flow tab and the shell agree on the level open: every level the
//! tab opens or closes reaches the shell as a request, so the shell looks
//! each key up in the rows of the node the tab is on. A stand-in for the
//! shell's stack of levels takes the tab's requests, and pops the level on
//! top on an Esc that leaves a level, as the shell does before the tab
//! hears of it. After every key, the top of that stack is the tab's node.
//!
//! References:
//! - ADR-1206 D3: a tab asks to open a level, the navigation module pushes
//!   it, and Esc pops it and tells the tab what closed.
//! - ADR-1403 D7 and the interface tree's Flow nodes: a part's detail and
//!   its choices, a label, a card's typed value and list box, and a
//!   maker's picker and its typed value.
#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test fails by panicking"
)]

mod common;

use common::*;
use vtium_config_core::fixture;
use vtium_config_core::ui::{Action, Command, Request, Shared};
use vtium_config_tab_flow::FlowTab;
use vtium_config_tab_flow::Level;
use vtium_config_tab_flow::page::layout::{Obj, Slot};
use vtium_config_tab_flow::parts::Stage;
use vtium_config_widgets::input::{Button, Key, Mouse};
use vtium_config_widgets::tab::Tab;

/// The shell's stack of the levels open over the Flow tab, as the
/// navigation module keeps it.
#[derive(Default)]
struct Shell {
    levels: Vec<&'static str>,
}

impl Shell {
    /// Hands the tab `action` as the shell does, takes the requests it
    /// returns, and checks that the shell's node is the tab's.
    fn act(&mut self, shared: &Shared, tab: &mut FlowTab, action: Action) {
        let row = action.row;
        if row.starts_with("esc.layer") {
            self.levels.pop();
        }
        for c in tab.update(shared, action) {
            match c {
                Command::Request(Request::Open(node)) => self.levels.push(node),
                Command::Request(Request::Close) => {
                    self.levels.pop();
                }
                _ => {}
            }
        }
        let shell = self.levels.last().copied().unwrap_or("flow");
        assert_eq!(
            shell,
            tab.node(),
            "after {row}, the shell has {:?} open and the tab is on {}",
            self.levels,
            tab.node()
        );
    }

    /// Presses each row of `rows` in turn.
    fn keys(&mut self, shared: &Shared, tab: &mut FlowTab, rows: &[&'static str]) {
        for row in rows {
            self.act(shared, tab, Action::of(row));
        }
    }

    /// Types `text`, each `q` as the row a `q` has while a value is typed.
    fn type_text(&mut self, shared: &Shared, tab: &mut FlowTab, text: &str) {
        for c in text.chars() {
            let row = if c == 'q' { "q.typing" } else { "char.typing" };
            self.act(shared, tab, Action::key(row, Key::Char(c)));
        }
    }
}

/// A tab drawn once at 100×30, on the page.
fn tab(shared: &Shared) -> FlowTab {
    let mut t = FlowTab::new(true);
    let _ = screen(shared, &t, 100, 30, true);
    assert!(press(shared, &mut t, "question.view.flow").is_empty());
    t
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

/// Moves the highlight to `want`, going right from the page's first box.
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

#[test]
fn a_part_s_detail_its_choices_and_its_label_reach_the_shell() {
    for shared in [fixture::padnoir::shared(), fixture::large::shared()] {
        let mut t = tab(&shared);
        let mut shell = Shell::default();
        let part = first(&shared, &t, "display", "PARTS");
        assert!(go_to(&shared, &mut t, &part, "PARTS"));
        shell.keys(&shared, &mut t, &["enter.view.flow"]);
        assert_eq!(t.node(), "flow.detail");
        // Down to the choices and Up back to the label line
        shell.keys(&shared, &mut t, &["down.layer.flow-detail"]);
        assert_eq!(t.node(), "flow.detail.choices");
        shell.keys(&shared, &mut t, &["down.layer.flow-choices"]);
        shell.keys(&shared, &mut t, &["home.layer.flow-choices"]);
        assert_eq!(t.node(), "flow.detail");
        // the label is typed, a q in it, and Esc drops it
        shell.keys(&shared, &mut t, &["enter.layer.flow-detail"]);
        assert_eq!(t.node(), "flow.detail.typing");
        shell.type_text(&shared, &mut t, "quiet");
        let Level::Label { typed, .. } = t.level() else {
            panic!("the label is typed: {:?}", t.level());
        };
        assert!(typed.ends_with("quiet"), "q goes into the label: {typed:?}");
        shell.keys(&shared, &mut t, &["esc.typing"]);
        assert_eq!(t.node(), "flow.detail");
        // Esc from the choices goes back to the page, past the label line
        shell.keys(&shared, &mut t, &["end.layer.flow-detail", "esc.layer"]);
        assert_eq!(t.node(), "flow");
        // Enter on a choice picks it and closes the detail
        shell.keys(
            &shared,
            &mut t,
            &[
                "enter.view.flow",
                "down.layer.flow-detail",
                "enter.layer.flow-choices",
            ],
        );
        assert_eq!(t.node(), "flow");
        // Esc on the label line goes back to the page
        shell.keys(
            &shared,
            &mut t,
            &["enter.view.flow", "esc.layer.flow-detail"],
        );
        assert_eq!(t.node(), "flow");
    }
}

#[test]
fn a_card_s_typed_value_and_list_box_reach_the_shell() {
    for shared in [fixture::padnoir::shared(), fixture::large::shared()] {
        let mut t = tab(&shared);
        let mut shell = Shell::default();
        let head = first(&shared, &t, "terminal", "CONFIGURATION");
        assert!(go_to(&shared, &mut t, &head, "CONFIGURATION"));
        shell.keys(&shared, &mut t, &["enter.view.flow"]);
        assert_eq!(t.node(), "flow.card");
        // the name is typed, and Esc drops it
        shell.keys(&shared, &mut t, &["enter.layer.flow-card"]);
        assert_eq!(t.node(), "flow.card.typing");
        shell.type_text(&shared, &mut t, "q");
        shell.keys(&shared, &mut t, &["esc.typing"]);
        assert_eq!(t.node(), "flow.card");
        // a list box opens under a line, and Esc closes it alone
        shell.keys(
            &shared,
            &mut t,
            &[
                "down.layer.flow-card",
                "down.layer.flow-card",
                "down.layer.flow-card",
                "enter.layer.flow-card",
            ],
        );
        assert_eq!(t.node(), "flow.card.list");
        // a click outside the list box does nothing, as a click does
        // while something is open
        let click = Action::key(
            "click.layer",
            Key::Mouse(Mouse {
                button: Button::Press(0),
                col: 0,
                row: 2,
            }),
        );
        shell.act(&shared, &mut t, click);
        assert_eq!(t.node(), "flow.card.list");
        shell.keys(&shared, &mut t, &["down.layer.list", "esc.layer.list"]);
        assert_eq!(t.node(), "flow.card");
        // a pick in the list box closes it too
        shell.keys(
            &shared,
            &mut t,
            &[
                "enter.layer.flow-card",
                "down.layer.list",
                "enter.layer.list",
            ],
        );
        assert_eq!(t.node(), "flow.card");
        shell.keys(&shared, &mut t, &["esc.layer.flow-card"]);
        assert_eq!(t.node(), "flow");
    }
}

#[test]
fn a_maker_s_picker_and_its_typed_value_reach_the_shell() {
    for shared in [fixture::padnoir::shared(), fixture::large::shared()] {
        let mut t = tab(&shared);
        let mut shell = Shell::default();
        let part = first(&shared, &t, "display", "PARTS");
        assert!(go_to(&shared, &mut t, &part, "PARTS"));
        press(&shared, &mut t, "left.view.flow");
        shell.keys(&shared, &mut t, &["enter.view.flow"]);
        assert_eq!(t.node(), "flow.maker");
        shell.keys(
            &shared,
            &mut t,
            &["down.layer.flow-maker", "enter.layer.flow-maker"],
        );
        assert_eq!(t.node(), "flow.maker.picker");
        // Other… opens the typed value, and Esc goes back to the picker
        shell.keys(&shared, &mut t, &["end.layer.list", "enter.layer.list"]);
        assert_eq!(t.node(), "flow.maker.picker.typing");
        shell.type_text(&shared, &mut t, "q");
        shell.keys(&shared, &mut t, &["esc.typing"]);
        assert_eq!(t.node(), "flow.maker.picker");
        // Esc on the picker goes back to the maker, and Esc again to the page
        shell.keys(&shared, &mut t, &["esc.layer.list"]);
        assert_eq!(t.node(), "flow.maker");
        shell.keys(&shared, &mut t, &["esc.layer"]);
        assert_eq!(t.node(), "flow");
        // New terminal… from NEW PATH's empty place goes on to its card
        go_obj(&shared, &mut t, &Obj::New(Slot::Empty(Stage::Terminal)));
        shell.keys(
            &shared,
            &mut t,
            &["enter.view.flow", "enter.layer.flow-maker"],
        );
        assert_eq!(t.node(), "flow.new-card");
        shell.keys(&shared, &mut t, &["esc.layer"]);
        assert_eq!(t.node(), "flow");
    }
}
