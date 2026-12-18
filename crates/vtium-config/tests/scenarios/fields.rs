//! The player's field read (ADR-1518 D2, "One field") on the six tabs as
//! the binary builds them, at 100×30 and at the 80×25 minimum, on the
//! screen map's machine. Each test plays a macro to a screen and reads
//! fields there as the fields file beside a step reads them:
//!
//! - a screen of two panes, where a field stands in each pane, beside the
//!   pane line the view draws between them: the Settings tab's keys, and
//!   the Looks list with the look's card beside it, and `Choose … For`
//!   on a key of the Settings tab, which finds its line as the read does;
//! - a value drawn after a mark of the view, which the read leaves out:
//!   the `✗` before a font's state, and the swatch `██` before a color of
//!   the color scheme editor, where a row holds two colors, each a field;
//! - a value being typed, read without the `_` that stands for the
//!   cursor, and a value that is only a symbol, such as the `#` that
//!   starts a color being typed;
//! - only fields: a list's line, a heading, a card's or a pane's title
//!   and a chain such as `proof → big → All displays` read as none, and
//!   the look's and the font set's users read as the field Used by;
//! - the titles of a part maker, of the list of other inputs, and of the
//!   Effects and Fonts facts and details, whose words run one space
//!   apart, and the lists a tab draws there, its choices, its inputs and
//!   the colors and pointers a preview's box or a scheme's detail shows,
//!   read as none.
//!
//! References:
//! - ADR-1518 D2, "One field": the line found by its label inside the
//!   viewer, and the text after the label as its value.
//! - ADR-1518 D4: the fields file that debug mode writes beside each
//!   step's screen.
//! - The UI spec's every-screen.md, rule 14: a field is a label and its
//!   value, and the field read takes only fields.

use vtium_config_tab_effects::words as effects;
use vtium_config_tab_flow::edit::words as card;
use vtium_config_tab_flow::parts::Stage;
use vtium_config_tab_flow::words as flow;
use vtium_config_tab_fonts::words as fonts;
use vtium_config_tab_looks::schemes::words as schemes;
use vtium_config_tab_looks::words as looks;
use vtium_config_tui::player::label::{self, Screen};
use vtium_config_tui::player::{Options, Outcome, Pace, Player};
use vtium_config_tui::port::{Next, Source};

use crate::sim::{Machine, Sim, Term};

/// The sizes each test plays at.
const SIZES: [(u16, u16); 2] = [(100, 30), (80, 25)];

/// The screen once `text` has played on the screen map's machine at
/// `size`.
fn played(text: &str, (cols, rows): (u16, u16)) -> Screen {
    let mut sim = Sim::start(Term::Vtium, Machine::Map, cols, rows);
    let m = vtium_config_macro::parse(text).expect("the macro parses");
    let mut player = Player::new(&m, Options::new("fields", Pace::Off)).expect("the macro plays");
    player.start(&mut sim.app).expect("the macro starts");
    for n in 0.. {
        assert!(n < 10_000, "the macro does not end");
        match player.rested(&sim.app) {
            Next::Event(_) if *player.outcome() != Outcome::Playing => break,
            Next::Event(event) => {
                let _ = sim.hand(event);
            }
            Next::Pause(_) => {}
            Next::Idle | Next::Leave(_) => break,
        }
    }
    assert_eq!(
        player.outcome(),
        &Outcome::Passed,
        "at {cols}×{rows}, keys from the start: {}",
        player.path()
    );
    Screen::of(&sim.app)
}

/// Asserts that `screen` reads `label` as `value`, both by itself and in
/// the list of fields the fields file holds.
fn reads(screen: &Screen, label: &str, value: &str) {
    let rows = screen.rows().join("\n");
    assert_eq!(
        label::field(screen, label).as_deref(),
        Ok(value),
        "{label}\n{rows}"
    );
    let fields = label::fields(screen);
    assert!(
        fields.contains(&(label.to_owned(), value.to_owned())),
        "{label} = {value} in {fields:?}\n{rows}"
    );
}

#[test]
fn the_settings_tab_reads_a_key_in_the_pane_beside_the_sections() {
    for size in SIZES {
        let screen = played("Alt+S\n", size);
        reads(&screen, "font-name", "unset");
        reads(&screen, "font-size", "12");
        reads(&screen, "font-frits", "/etc/vtium/fonts");
    }
}

#[test]
fn choose_for_reaches_a_key_in_the_pane_beside_the_sections() {
    // Enter moves the highlight from the sections to the keys, where
    // Choose … For moves it on to the key and sets the value
    for size in SIZES {
        let screen = played(
            "Alt+S\nEnter\nChoose \"off\" For \"font-ligatures\"\n",
            size,
        );
        reads(&screen, "font-ligatures", "off");
    }
}

#[test]
fn the_looks_list_reads_the_card_beside_it() {
    for size in SIZES {
        let screen = played("Alt+L\n", size);
        reads(&screen, looks::LINE_FONT, "JetBrains Mono");
        reads(&screen, "Size", "11 pt");
    }
}

#[test]
fn a_font_s_state_reads_without_the_mark_before_it() {
    for size in SIZES {
        let screen = played(
            "Alt+N\nChoose 'File types' For \"Show\"\nChoose \"JetBrains Mono\"\n",
            size,
        );
        reads(&screen, "State", "missing");
    }
}

/// The macro that opens the color scheme editor on a copy of legacy.
const EDITOR: &str = "Alt+L\nClick \"legacy\"\nc\nEnter\ne\n";

#[test]
fn the_color_editor_reads_each_color_of_a_row_without_its_swatch() {
    for size in SIZES {
        let screen = played(EDITOR, size);
        reads(&screen, "1 red", "#cd0000");
        reads(&screen, "9 bright red", "#ff0000");
        reads(&screen, "Background", "#000000");
        reads(&screen, "Selection", schemes::NOT_SET);
    }
}

#[test]
fn a_color_being_typed_reads_as_the_symbol_typed() {
    for size in SIZES {
        let screen = played(&format!("{EDITOR}Type \"#\"\n"), size);
        reads(&screen, "0 black", "#");
        reads(&screen, "8 bright black", "#7f7f7f");
    }
}

#[test]
fn a_flow_card_s_name_being_typed_reads_without_the_cursor() {
    for size in SIZES {
        let screen = played(
            "Alt+O\nChoose \"panel\"\nChoose \"Name\"\nErase\nType \"left\"\n",
            size,
        );
        reads(&screen, "Name", "left");
    }
}

/// Asserts that `screen` shows no field labelled `label`, by itself or in
/// the list of fields the fields file holds.
fn no_field(screen: &Screen, label: &str) {
    let rows = screen.rows().join("\n");
    assert!(label::field(screen, label).is_err(), "{label}\n{rows}");
    let fields = label::fields(screen);
    assert!(
        fields.iter().all(|(l, _)| l != label),
        "{label} in {fields:?}\n{rows}"
    );
}

#[test]
fn a_list_s_lines_are_no_fields() {
    for size in SIZES {
        // the Looks list names each look, with its state in a column of
        // its own and its size and font on the line under it, and the
        // card beside it holds the fields
        let screen = played("Alt+L\n", size);
        for name in ["default", "vt-console", "big"] {
            no_field(&screen, name);
        }
        reads(&screen, looks::LINE_FONT, "JetBrains Mono");
        // the Fonts list and its line of filters
        let screen = played("Alt+N\n", size);
        assert_eq!(label::fields(&screen), Vec::new(), "{:?}", screen.rows());
        // the Effects list and its line of filters
        let screen = played("Alt+E\n", size);
        assert_eq!(label::fields(&screen), Vec::new(), "{:?}", screen.rows());
        // the Settings tab's sections, beside its keys
        let screen = played("Alt+S\n", size);
        for section in ["Fonts and text", "Colors", "Key bindings"] {
            no_field(&screen, section);
        }
        reads(&screen, "font-name", "unset");
    }
}

#[test]
fn a_heading_a_title_and_a_chain_are_no_fields() {
    for size in SIZES {
        // the Flow tab's page draws routes, under headings such as
        // CONFIGURATION and NEW ROUTE
        let screen = played("Alt+O\n", size);
        assert_eq!(label::fields(&screen), Vec::new(), "{:?}", screen.rows());
        // a display group's card: its title, and the chain under the
        // heading of what it draws
        let screen = played("Alt+O\nChoose \"desk\"\n", size);
        reads(&screen, "Name", "desk");
        for (label, _) in label::fields(&screen) {
            assert!(
                !label.contains(card::TERMINAL) && !label.contains("proof"),
                "{label} at {size:?}: {:?}",
                screen.rows()
            );
        }
        // a display's card in a route: its title
        let screen = played("Alt+O\nChoose \"All displays\"\n", size);
        no_field(&screen, flow::DISPLAY);
        reads(&screen, flow::MATCHED_BY, "*");
        // a look's card: its title
        let screen = played("Alt+L\nChoose \"big\"\n", size);
        no_field(&screen, "big");
        no_field(&screen, looks::FONTS_BY_ROLE);
        reads(&screen, "Name", "big");
        // the Settings tab's pane of keys: its title
        let screen = played("Alt+S\n", size);
        no_field(&screen, "Fonts and text");
    }
}

#[test]
fn a_look_and_a_font_set_name_their_users_in_a_field() {
    for size in SIZES {
        let screen = played("Alt+L\n", size);
        reads(&screen, looks::USED_BY, "desk");
        let screen = played("Alt+L\nChoose \"big\"\n", size);
        reads(&screen, looks::USED_BY, "desk");
        let screen = played("Alt+L\nClick \"proof\"\n", size);
        reads(&screen, looks::USED_BY, "big");
        no_field(&screen, &looks::font_set_title("proof"));
    }
}

#[test]
fn a_title_and_a_list_on_the_screens_beside_the_cards_are_no_fields() {
    // each screen as a macro, and the words that begin its title or a
    // line of its list
    let screens: [(&str, &[&str]); 9] = [
        // the list of other inputs, and a part maker's choices
        (
            "Alt+O\nEnd\nClick \"1 other input\"\nEnter\n",
            &[flow::OTHERS_TITLE, "Power Button"],
        ),
        (
            "Alt+O\nEnd\nClick \"1 other input\"\nUp\nEnter\n",
            &[
                card::maker_heading(Stage::Input).0,
                flow::NO_INPUT,
                card::OR_CHOOSE_BY,
            ],
        ),
        // the Effects facts beside the list, and a vtlook's and a color
        // map's detail
        ("Alt+E\nDown\n", &[effects::NO_FILTER]),
        ("Alt+E\nDown\nEnter\n", &[effects::VTLOOK]),
        ("Alt+E\nChoose \"sepia.cube\"\n", &[effects::COLOR_MAP]),
        // a font file's detail
        (
            "Alt+N\nChoose 'File types' For \"Show\"\nChoose \"Symbols and glyphs\"\nRight\nClick \"Noto Color Emoji\"\nRight\nDown\nEnter\n",
            &["NotoColorEmoji.ttf"],
        ),
        // the pointers' box and the colors' box under the facts beside
        // the Looks list, and a color scheme's detail
        ("Alt+L\nEnd\n", &["arrow", "text"]),
        ("Alt+L\nClick \"legacy\"\n", &["0", "4"]),
        ("Alt+L\nChoose \"legacy\"\n", &["0", "4", "8", "12"]),
    ];
    for size in SIZES {
        for (keys, words) in screens {
            let screen = played(keys, size);
            let fields = label::fields(&screen);
            for (label, _) in &fields {
                assert!(
                    !words.iter().any(|w| label::begins(label, w)),
                    "{label} at {size:?} after {keys:?} in {fields:?}\n{}",
                    screen.rows().join("\n")
                );
            }
        }
    }
}

#[test]
fn each_label_of_the_facts_beside_a_list_stands_two_spaces_from_its_value() {
    // 80 columns as the rest of the file, and rows enough that the facts,
    // which wrap in their column, show "used by" above the pane's foot:
    // reaching a line below the edge is every screen rule 13's, not this
    // test's
    for size in [(100, 30), (80, 40)] {
        // a font file's facts beside the Fonts list, whose longest
        // labels are "used by" and "repeats"
        let screen = played(
            "Alt+N\nChoose 'File types' For \"Show\"\nChoose \"Symbols and glyphs\"\nRight\nClick \"Noto Color Emoji\"\nRight\nDown\n",
            size,
        );
        reads(&screen, fonts::USED_BY, &fonts::users(&[], usize::MAX));
        assert!(
            label::field(&screen, fonts::DUPLICATE).is_ok_and(|v| v.starts_with("a package")),
            "{:?}",
            label::fields(&screen)
        );
        // a shader's facts beside the Effects list
        let screen = played("Alt+E\nClick \"glow.vtshad…\"\n", size);
        reads(&screen, effects::USED_BY, effects::NO_LOOK);
        reads(&screen, effects::LICENSE, "MIT");
        reads(&screen, effects::DIALECT, "vtium's own format");
    }
}
