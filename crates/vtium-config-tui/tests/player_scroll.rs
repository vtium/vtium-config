//! A label scrolled out of sight: `Click` and `Choose` move the highlight
//! through the viewer's list, as a person scrolls with Down and Up, until
//! the label is on the screen, and fail once neither end of the list
//! brings it into sight. The macros play against a tab of this file's
//! own, which lists forty fonts and shows ten of them at a time, the
//! highlight always among them. Each test plays at 100×30 and at the
//! 80×25 minimum.
//!
//! References:
//! - ADR-1208 D3: a click acts through the keys a person would press.
//! - ADR-1516 D3: `Choose` resolves its label through the finder that
//!   `Click` uses.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use ratatui_core::layout::Rect;
use ratatui_core::style::{Modifier, Style};
use ratatui_core::terminal::Frame;
use vtium_config_core::ui::{Action, Command, Shared};
use vtium_config_macro::parse;
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{App, Size};
use vtium_config_tui::player::{Options, Outcome, Pace, Player};
use vtium_config_tui::port::{Next, Source};
use vtium_config_widgets::tab::Tab;

use common::{Machine, SIZES};

/// How many fonts the list holds.
const FONTS: usize = 40;

/// How many rows of the list show at once.
const SHOWN: usize = 10;

/// The font on the row `n`.
fn font(n: usize) -> String {
    format!("font-{n:02}")
}

/// A Looks tab that lists [`FONTS`] fonts, [`SHOWN`] at a time, and
/// scrolls the list so its highlight stays in sight. Enter picks the
/// highlighted font.
#[derive(Default)]
struct Long {
    at: usize,
    top: usize,
    picked: Option<usize>,
}

impl Tab<Shared, Action, Command> for Long {
    fn name(&self) -> &'static str {
        "Looks"
    }

    fn letter(&self) -> char {
        'l'
    }

    fn node(&self) -> &'static str {
        "looks"
    }

    fn draw(&self, _shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
        let buf = frame.buffer_mut();
        for (i, n) in (self.top..self.top + SHOWN).enumerate() {
            let y = area.y + u16::try_from(i).expect("a row");
            let style = if n == self.at {
                Style::default().add_modifier(Modifier::REVERSED)
            } else {
                Style::default()
            };
            buf.set_stringn(
                area.x,
                y,
                format!("  {:<20}", font(n)),
                usize::from(area.width),
                style,
            );
        }
        let picked = self.picked.map_or_else(|| "none".to_owned(), font);
        let y = area.y + u16::try_from(SHOWN + 1).expect("a row");
        buf.set_stringn(
            area.x,
            y,
            format!("Picked: {picked}"),
            usize::from(area.width),
            Style::default(),
        );
    }

    fn update(&mut self, _shared: &Shared, action: Action) -> Vec<Command> {
        match action.row {
            "down.view" => self.at = (self.at + 1).min(FONTS - 1),
            "up.view" => self.at = self.at.saturating_sub(1),
            "enter.view.looks" => self.picked = Some(self.at),
            _ => {}
        }
        if self.at < self.top {
            self.top = self.at;
        }
        if self.at >= self.top + SHOWN {
            self.top = self.at + 1 - SHOWN;
        }
        Vec::new()
    }
}

/// How one play went: its outcome and the keys from the start.
struct Run {
    outcome: Outcome,
    keys: String,
}

/// Plays `text` on the Looks tab at `size`, as the port's loop asks the
/// player for each step once the TUI rests.
fn play(text: &str, (cols, rows): (u16, u16)) -> Run {
    let tabs: Vec<BoxTab> = vec![Box::new(Long::default())];
    let mut app = App::new(tabs, Machine::Map.shared(), Size::grid(cols, rows), true);
    let m = parse(text).expect("the macro parses");
    let mut player =
        Player::new(&m, Options::new("t.vtmacro", Pace::Off)).expect("the macro is played");
    for n in 0.. {
        assert!(n < 10_000, "the macro does not end");
        match player.rested(&app) {
            Next::Event(event) => {
                let _ = app.event(event);
            }
            Next::Pause(_) => {}
            Next::Idle | Next::Leave(_) => break,
        }
    }
    Run {
        outcome: player.outcome().clone(),
        keys: player.path().to_string(),
    }
}

/// Plays `text` at each size, checks that every step passed, and gives
/// the keys from the start, which are the same at each size.
fn passes(text: &str) -> String {
    let mut keys = Vec::new();
    for size in SIZES {
        let run = play(text, size);
        assert_eq!(
            run.outcome,
            Outcome::Passed,
            "{}x{}: keys from the start: {}",
            size.0,
            size.1,
            run.keys
        );
        keys.push(run.keys);
    }
    keys.dedup();
    assert_eq!(keys.len(), 1, "{keys:?}");
    keys.remove(0)
}

/// `n` presses of `key`, each followed by a space.
fn times(key: &str, n: usize) -> String {
    format!("{key} ").repeat(n)
}

#[test]
fn click_scrolls_down_to_a_label_below_the_rows_shown() {
    // font-25 comes into sight on the last row once the highlight is on it
    let keys = passes("Alt+L\nClick \"font-25\"\nEnter\nExpect \"Picked: font-25\"\n");
    assert_eq!(keys, format!("Alt+L {}Enter", times("Down", 25)));
}

#[test]
fn click_scrolls_to_the_end_and_back_up_to_a_label_above_the_rows_shown() {
    // from font-30, the highlight goes down to the end of the list, where
    // one Down moves nothing, then up until font-02 is in sight, on the
    // highlighted row
    let keys =
        passes("Alt+L\nClick \"font-30\"\nClick \"font-02\"\nEnter\nExpect \"Picked: font-02\"\n");
    assert_eq!(
        keys,
        format!(
            "Alt+L {}{}{}Enter",
            times("Down", 30),
            times("Down", 10),
            times("Up", 37)
        )
    );
}

#[test]
fn choose_scrolls_to_a_line_below_the_rows_shown_and_presses_enter() {
    let keys = passes("Alt+L\nChoose \"font-12\"\nExpect \"Picked: font-12\"\n");
    assert_eq!(keys, format!("Alt+L {}Enter", times("Down", 12)));
}

#[test]
fn a_label_neither_end_of_the_list_brings_into_sight_fails_the_click() {
    let mut out = Vec::new();
    for size in SIZES {
        let run = play("Alt+L\nClick \"font-99\"\n", size);
        let Outcome::Failed { report, .. } = run.outcome else {
            panic!("the click did not fail: {:?}", run.outcome);
        };
        out.push(
            report
                .lines()
                .take(2)
                .map(str::to_owned)
                .collect::<Vec<_>>(),
        );
    }
    out.dedup();
    assert_eq!(out.len(), 1, "{out:?}");
    assert_eq!(
        out[0][0],
        format!(
            "t.vtmacro:2: Click \"font-99\": {}",
            vtium_config_tui::player::words::nowhere_to_click("font-99")
        )
    );
    // down to the end of the list, the Down that moved nothing, then up
    // to its start and the Up that moved nothing
    assert_eq!(
        out[0][1],
        format!(
            "Keys from the start: Alt+L {}{}",
            times("Down", 40),
            times("Up", 40).trim_end()
        )
    );
}
