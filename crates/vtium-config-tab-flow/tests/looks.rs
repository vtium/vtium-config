//! Every place the Flow tab lets a terminal choose its look offers the
//! built-in looks `default`, `vt-console` and `builtin` beside the draft's
//! own looks: the Look template's maker, a terminal card's Look line, and
//! PARTS. A terminal that names a built-in look with no `[look NAME]`
//! section of its own names a look vtium has, so nothing marks it missing.
//!
//! References:
//! - ADR-1204 D16: the built-in looks load with the binary alone, and a
//!   section with one of their names adjusts the built-in look.
//! - ADR-1403 D7, "Templates and the part makers".

#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test fails by panicking"
)]

mod common;

use common::{SIZES, machine, press, screen, text_of};
use vtium_config_core::fixture;
use vtium_config_core::ui::{Change, Command, Message};
use vtium_config_tab_flow::edit::{card, makers, words as edit_words};
use vtium_config_tab_flow::page::Model;
use vtium_config_tab_flow::page::layout::{Obj, Slot};
use vtium_config_tab_flow::parts::Stage;
use vtium_config_tab_flow::paths::Piece;
use vtium_config_tab_flow::{FlowTab, words};
use vtium_config_widgets::tab::Tab;

/// A draft with a look of its own, `big`, a section that adjusts the
/// built-in look `vt-console`, and three terminals: `desk` draws `big`,
/// `panel` draws `builtin`, which has no section, and `side` draws
/// `vt-console`.
const TEXT: &str = "version = 1\n[look big]\nfont-name = proof\n[look vt-console]\nfont-size = 20\n[display-group desk]\nlook = big\n[display-group panel]\nlook = builtin\n[display-group side]\nlook = vt-console\n[rules]\ndisplay * -> desk\ninput class:keyboard -> desk\ninput path:pci-0:3.3 -> panel\ninput path:pci-0:9.9 -> side\n";

fn model() -> Model {
    let shared = machine("flow-looks", TEXT, fixture::padnoir::present());
    Model::of(&shared, None)
}

#[test]
fn the_look_maker_offers_the_built_in_looks_then_the_draft_s_own() {
    let model = model();
    let choices = makers::choices(Stage::Look, &makers::looks(&model));
    let labels: Vec<&str> = choices.iter().map(|c| c.label.as_str()).collect();
    // `default` is the look a terminal draws when it names none, so the
    // default look's choice stands for it; a section named for a built-in
    // look adjusts that look and is not offered a second time
    assert_eq!(
        labels,
        [words::DEFAULT_LOOK_PART, "big", "vt-console", "builtin"],
        "{choices:?}"
    );
    let about: Vec<&str> = choices.iter().map(|c| c.about.as_str()).collect();
    assert_eq!(
        about,
        [
            words::DEFAULT_LOOK_DETAIL,
            words::LOOK,
            words::BUILT_IN_LOOK,
            words::BUILT_IN_LOOK
        ]
    );
    assert_eq!(
        choices[2].make,
        makers::Make::Part(Piece::Look(Some("vt-console".to_owned())))
    );
    assert_eq!(
        choices[3].make,
        makers::Make::Part(Piece::Look(Some("builtin".to_owned())))
    );
}

#[test]
fn a_card_s_look_line_offers_the_built_in_looks_and_marks_none_missing() {
    let model = model();
    let path = |name: &str| {
        model
            .doc
            .paths
            .iter()
            .find(|p| p.name.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("the path to {name}"))
    };
    let panel = card::choices(&model, path("panel"), &card::Line::Look);
    assert_eq!(
        panel.words,
        [edit_words::DEFAULT_LOOK, "big", "vt-console", "builtin"],
        "{panel:?}"
    );
    assert_eq!(panel.values, ["", "big", "vt-console", "builtin"]);
    assert_eq!(panel.current, Some(3), "panel draws builtin");
    let side = card::choices(&model, path("side"), &card::Line::Look);
    assert_eq!(side.words, panel.words);
    assert_eq!(side.current, Some(2), "side draws vt-console");
}

#[test]
fn a_terminal_on_a_built_in_look_is_drawn_with_it_and_its_look_is_a_part() {
    let model = model();
    for look in ["builtin", "vt-console"] {
        assert!(
            model
                .fresh
                .iter()
                .any(|p| p.piece == Piece::Look(Some(look.to_owned()))),
            "PARTS offers the look {look} a terminal draws: {:?}",
            model.fresh
        );
    }
    let shared = machine("flow-looks", TEXT, fixture::padnoir::present());
    for (cols, rows) in SIZES {
        let tab = FlowTab::new(true);
        let _ = screen(&shared, &tab, cols, rows, true);
        let text = text_of(&screen(&shared, &tab, cols, rows, true));
        assert!(
            text.contains(&words::look_words("builtin")),
            "{cols}×{rows}:\n{text}"
        );
        for missing in [
            words::missing_look("builtin"),
            words::missing_look("vt-console"),
        ] {
            assert!(!text.contains(&missing), "{cols}×{rows}:\n{text}");
        }
    }
}

#[test]
fn the_card_of_a_terminal_on_a_built_in_look_names_the_look_and_its_font() {
    let shared = machine("flow-looks", TEXT, fixture::padnoir::present());
    for (cols, rows) in SIZES {
        let mut tab = FlowTab::new(true);
        let _ = screen(&shared, &tab, cols, rows, true);
        assert!(press(&shared, &mut tab, "ctrl-f.view").is_empty());
        let items = tab.find_items(&shared);
        let panel = items
            .iter()
            .find(|i| i.fact == "terminal" && i.name == "panel")
            .expect("the terminal panel");
        assert!(common::go_to(
            &shared,
            &mut tab,
            &panel.name,
            "CONFIGURATION"
        ));
        press(&shared, &mut tab, "enter.view.flow");
        assert_eq!(tab.node(), "flow.card");
        let text = text_of(&screen(&shared, &tab, cols, rows, true));
        assert!(
            !text.contains(&edit_words::missing_look("builtin")),
            "{cols}×{rows}:\n{text}"
        );
        // the subflow's chain starts with the font the look draws:
        // `builtin` names the built-in font, which the top level's
        // font-name does not change
        assert!(
            text.contains("builtin \u{2192} builtin \u{2192} "),
            "{cols}×{rows}:\n{text}"
        );
        assert!(
            !text.contains("same as every look"),
            "{cols}×{rows}:\n{text}"
        );
    }
}

/// A terminal on the default look, where neither a look nor vtium.conf
/// names a font, draws the default look's first font: the subflow's chain
/// names that font, as the Looks tab names it, and does not leave the
/// person to decode where a font set comes from.
#[test]
fn the_chain_of_a_terminal_whose_font_nothing_names_starts_with_the_default_font() {
    const PLAIN: &str = "version = 1\n[display-group desk]\n[rules]\ndisplay * -> desk\ninput class:keyboard -> desk\n";
    let shared = machine("flow-plain", PLAIN, fixture::padnoir::present());
    let default = vtium_settings::looks::BuiltinLook::Default
        .chain(option_env!("VTIUM_DEFAULT_FONT") == Some("terminus"))
        .first()
        .map(|link| link.font.name())
        .expect("the default look's first font");
    for (cols, rows) in SIZES {
        let mut tab = FlowTab::new(true);
        let _ = screen(&shared, &tab, cols, rows, true);
        assert!(press(&shared, &mut tab, "ctrl-f.view").is_empty());
        let items = tab.find_items(&shared);
        let desk = items
            .iter()
            .find(|i| i.fact == "terminal" && i.name == "desk")
            .expect("the terminal desk");
        assert!(common::go_to(
            &shared,
            &mut tab,
            &desk.name,
            "CONFIGURATION"
        ));
        press(&shared, &mut tab, "enter.view.flow");
        assert_eq!(tab.node(), "flow.card");
        let text = text_of(&screen(&shared, &tab, cols, rows, true));
        assert!(
            text.contains(&format!("{default} \u{2192} {}", edit_words::DEFAULT_LOOK)),
            "{cols}×{rows}:\n{text}"
        );
        assert!(
            !text.contains("same as every look"),
            "{cols}×{rows}:\n{text}"
        );
    }
}

#[test]
fn enter_on_a_built_in_look_s_part_says_vtium_carries_it() {
    let shared = machine("flow-looks", TEXT, fixture::padnoir::present());
    let mut tab = FlowTab::new(true);
    let _ = screen(&shared, &tab, 100, 30, true);
    let want = Obj::Pal(Slot::Look(Some("builtin".to_owned())));
    press(&shared, &mut tab, "home.view.flow");
    for _ in 0..200 {
        if tab.state().at.as_ref() == Some(&want) {
            break;
        }
        press(&shared, &mut tab, "right.view.flow");
    }
    assert_eq!(tab.state().at.as_ref(), Some(&want));
    let out = press(&shared, &mut tab, "enter.view.flow");
    assert_eq!(
        out,
        [Command::Change(Change::Say(Message {
            line: words::built_in_look_about("builtin"),
            more: None,
        }))],
    );
}
