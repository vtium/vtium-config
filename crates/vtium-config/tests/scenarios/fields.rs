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
//!   starts a color being typed.
//!
//! References:
//! - ADR-1518 D2, "One field": the line found by its label inside the
//!   viewer, and the text after the label as its value.
//! - ADR-1518 D4: the fields file that debug mode writes beside each
//!   step's screen.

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
        // a section of the pane at the left reads as before
        reads(&screen, "Colors", "22");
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
        reads(&screen, looks::LINE_FONT_SET, "proof");
        reads(&screen, "Size", "11 pt");
    }
}

#[test]
fn a_font_s_state_reads_without_the_mark_before_it() {
    for size in SIZES {
        let screen = played("Alt+N\nChoose \"JetBrains Mono\"\n", size);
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
