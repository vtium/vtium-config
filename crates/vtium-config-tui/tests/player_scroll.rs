//! A label scrolled out of sight: `Click` and `Choose` move the highlight
//! through the viewer's list a page at a time, as a person scrolls with
//! PgDn and PgUp, until a line of the viewer begins with the label, and
//! fail once neither end of the list brings it into sight. The macros
//! play against tabs of this file's own: Looks lists fonts and shows ten
//! of them at a time, the highlight always among them, and Fonts offers
//! `[Space] Install` on the action bar only where the highlighted font is
//! not installed. Each test plays at 100×30 and at the 80×25 minimum.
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
use vtium_config_tui::player::label::{self, Screen};
use vtium_config_tui::player::words;
use vtium_config_tui::player::{Options, Outcome, Pace, Player};
use vtium_config_tui::port::{Next, Source};
use vtium_config_widgets::contract::{self, Row};
use vtium_config_widgets::tab::Tab;

use common::{Machine, SIZES};

/// How many fonts the Looks list holds unless a test says otherwise.
const FONTS: usize = 40;

/// How many rows of the list show at once, and how far PgDn and PgUp move.
const SHOWN: usize = 10;

/// The font on the row `n`.
fn font(n: usize) -> String {
    format!("font-{n:02}")
}

/// A list of `len` fonts, [`SHOWN`] at a time, that scrolls so its
/// highlight stays in sight: Down and Up move the highlight a line, and,
/// where the list `pages`, PgDn and PgUp move it a page.
#[derive(Clone, Copy)]
struct List {
    len: usize,
    pages: bool,
    at: usize,
    top: usize,
}

impl List {
    fn new(len: usize, pages: bool) -> List {
        List {
            len,
            pages,
            at: 0,
            top: 0,
        }
    }

    /// Moves the highlight for the key of `row`.
    fn key(&mut self, row: &str) {
        let last = self.len - 1;
        match row {
            "down.view" => self.at = (self.at + 1).min(last),
            "up.view" => self.at = self.at.saturating_sub(1),
            "pgdn.view" if self.pages => self.at = (self.at + SHOWN).min(last),
            "pgup.view" if self.pages => self.at = self.at.saturating_sub(SHOWN),
            _ => {}
        }
        if self.at < self.top {
            self.top = self.at;
        }
        if self.at >= self.top + SHOWN {
            self.top = self.at + 1 - SHOWN;
        }
    }

    /// Draws the rows shown, the highlighted one in reverse video, and
    /// `under`, a line below them.
    fn draw(&self, frame: &mut Frame<'_>, area: Rect, under: &str) {
        let buf = frame.buffer_mut();
        let end = (self.top + SHOWN).min(self.len);
        for (i, n) in (self.top..end).enumerate() {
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
        let y = area.y + u16::try_from(SHOWN + 1).expect("a row");
        buf.set_stringn(area.x, y, under, usize::from(area.width), Style::default());
    }
}

/// A Looks tab over a [`List`] of fonts, whose Enter picks the
/// highlighted font.
struct Looks {
    list: List,
    picked: Option<usize>,
}

impl Tab<Shared, Action, Command> for Looks {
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
        let picked = self.picked.map_or_else(|| "none".to_owned(), font);
        self.list.draw(frame, area, &format!("Picked: {picked}"));
    }

    fn update(&mut self, _shared: &Shared, action: Action) -> Vec<Command> {
        if action.row == "enter.view.looks" {
            self.picked = Some(self.list.at);
        }
        self.list.key(action.row);
        Vec::new()
    }
}

/// The fonts from this one on are not installed.
const NOT_INSTALLED: usize = 30;

/// A Fonts tab over a [`List`] of fonts, whose action bar offers `[Space]
/// Install` only where the highlighted font is not installed yet, as the
/// real Fonts tab's Space follows the highlighted font. Space installs it.
struct Fonts {
    list: List,
    installed: Option<usize>,
}

/// The row of the key table that Space acts through on the Fonts tab.
const SPACE: &str = "space.view.fonts";

impl Tab<Shared, Action, Command> for Fonts {
    fn name(&self) -> &'static str {
        "Fonts"
    }

    fn letter(&self) -> char {
        'n'
    }

    fn node(&self) -> &'static str {
        "fonts"
    }

    fn draw(&self, _shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
        let installed = self.installed.map_or_else(|| "none".to_owned(), font);
        self.list
            .draw(frame, area, &format!("Installed now: {installed}"));
    }

    fn update(&mut self, _shared: &Shared, action: Action) -> Vec<Command> {
        if action.row == SPACE && self.list.at >= NOT_INSTALLED {
            self.installed = Some(self.list.at);
        }
        self.list.key(action.row);
        Vec::new()
    }

    fn bar(&self, _shared: &Shared) -> Vec<&'static Row> {
        let install = self.list.at >= NOT_INSTALLED;
        contract::buttons(self.node())
            .into_iter()
            .filter(|r| r.id != SPACE || install)
            .collect()
    }

    fn bar_labels(&self, _shared: &Shared) -> Vec<(&'static str, String)> {
        vec![(SPACE, "Install".to_owned())]
    }
}

/// How one play went: its outcome, the keys from the start, and the TUI
/// as the run left it.
struct Run {
    outcome: Outcome,
    keys: String,
    app: App,
}

/// Plays `text` on `tab` at `size`, as the port's loop asks the player for
/// each step once the TUI rests.
fn play(tab: BoxTab, text: &str, (cols, rows): (u16, u16)) -> Run {
    let mut app = App::new(
        vec![tab],
        Machine::Map.shared(),
        Size::grid(cols, rows),
        true,
    );
    let m = parse(text).expect("the macro parses");
    let mut player =
        Player::new(&m, Options::new("t.vtmacro", Pace::Off)).expect("the macro is played");
    for n in 0.. {
        assert!(n < 100_000, "the macro does not end");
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
        app,
    }
}

/// A Looks tab over `len` fonts, which `pages` where it says.
fn looks(len: usize, pages: bool) -> BoxTab {
    Box::new(Looks {
        list: List::new(len, pages),
        picked: None,
    })
}

/// Plays `text` on the Looks tab `tab` makes at each size, checks that
/// every step passed and that the line Picked then shows `picked`, and
/// gives the keys from the start, which are the same at each size.
fn passes(tab: fn() -> BoxTab, text: &str, picked: &str) -> String {
    let mut keys = Vec::new();
    for size in SIZES {
        let run = play(tab(), text, size);
        assert_eq!(
            run.outcome,
            Outcome::Passed,
            "{}x{}: keys from the start: {}",
            size.0,
            size.1,
            run.keys
        );
        let screen = Screen::of(&run.app);
        assert_eq!(
            label::field(&screen, "Picked").as_deref(),
            Ok(picked),
            "{}x{}:\n{}",
            size.0,
            size.1,
            screen.rows().join("\n")
        );
        keys.push(run.keys);
    }
    keys.dedup();
    assert_eq!(keys.len(), 1, "{keys:?}");
    keys.remove(0)
}

/// The first two lines of the report of a run of `text` on the tab `tab`
/// makes, which fails at each size alike, and the TUI the last run left.
fn fails(tab: fn() -> BoxTab, text: &str) -> (Vec<String>, App) {
    let mut out = Vec::new();
    let mut last = None;
    for size in SIZES {
        let run = play(tab(), text, size);
        let Outcome::Failed { report, .. } = &run.outcome else {
            panic!("the run did not fail: {:?}", run.outcome);
        };
        out.push(
            report
                .lines()
                .take(2)
                .map(str::to_owned)
                .collect::<Vec<_>>(),
        );
        last = Some(run.app);
    }
    out.dedup();
    assert_eq!(out.len(), 1, "{out:?}");
    (out.remove(0), last.expect("a run"))
}

/// `n` presses of `key`, each followed by a space.
fn times(key: &str, n: usize) -> String {
    format!("{key} ").repeat(n)
}

#[test]
fn click_pages_down_to_a_label_below_the_rows_shown_then_moves_onto_it() {
    // font-25 comes into sight once the highlight is on font-30, after
    // three pages, and the highlight then moves up onto it
    let keys = passes(
        || looks(FONTS, true),
        "Alt+L\nClick \"font-25\"\nEnter\n",
        "font-25",
    );
    assert_eq!(
        keys,
        format!("Alt+L {}{}Enter", times("PageDown", 3), times("Up", 5))
    );
}

#[test]
fn click_pages_to_the_end_and_back_up_to_a_label_above_the_rows_shown() {
    // from font-30, PgDn reaches the end of the list, where one PgDn and
    // one Down move nothing, then PgUp pages up until font-02 is in sight
    let keys = passes(
        || looks(FONTS, true),
        "Alt+L\nClick \"font-30\"\nClick \"font-02\"\nEnter\n",
        "font-02",
    );
    assert_eq!(
        keys,
        format!(
            "Alt+L {}{}Down {}{}Enter",
            times("PageDown", 3),
            times("PageDown", 2),
            times("PageUp", 4),
            times("Down", 2)
        )
    );
}

#[test]
fn choose_pages_to_a_line_below_the_rows_shown_and_presses_enter() {
    let keys = passes(
        || looks(FONTS, true),
        "Alt+L\nChoose \"font-12\"\n",
        "font-12",
    );
    assert_eq!(
        keys,
        format!("Alt+L {}{}Enter", times("PageDown", 2), times("Up", 8))
    );
}

#[test]
fn a_list_that_does_not_page_scrolls_a_line_at_a_time() {
    // PgDn moves nothing and Down moves the highlight, so the list ends
    // nowhere near there and the rest of the scroll moves by lines
    let keys = passes(
        || looks(FONTS, false),
        "Alt+L\nClick \"font-25\"\nEnter\n",
        "font-25",
    );
    assert_eq!(keys, format!("Alt+L PageDown {}Enter", times("Down", 25)));
}

#[test]
fn a_label_above_the_rows_shown_in_a_long_list_is_found_within_the_key_bound() {
    // from font-300 of a thousand, the end of the list is 700 lines down
    // and font-05 is 300 lines up: more keys than a click may press, a
    // line at a time, and few a page at a time
    let keys = passes(
        || looks(1000, true),
        "Alt+L\nClick \"font-300\"\nClick \"font-05\"\nEnter\n",
        "font-05",
    );
    assert!(keys.ends_with("Down Down Down Down Down Enter"), "{keys}");
}

#[test]
fn a_label_neither_end_of_the_list_brings_into_sight_fails_the_click() {
    let (report, _) = fails(|| looks(FONTS, true), "Alt+L\nClick \"font-99\"\n");
    assert_eq!(
        report[0],
        format!(
            "t.vtmacro:2: Click \"font-99\": {}",
            words::nowhere_to_click("font-99")
        )
    );
    // down to the end of the list, the PgDn and the Down that moved
    // nothing there, then up to its start and the PgUp and the Up that
    // moved nothing there
    assert_eq!(
        report[1],
        format!(
            "Keys from the start: Alt+L {}Down {}Up",
            times("PageDown", 5),
            times("PageUp", 5)
        )
    );
}

#[test]
fn a_list_longer_than_the_key_bound_fails_with_the_bound_s_own_words() {
    // a page of ten for each of 500 keys reaches font-5000 of twenty
    // thousand, and the list has not ended
    let (report, _) = fails(|| looks(20_000, true), "Alt+L\nClick \"font-x\"\n");
    assert_eq!(
        report[0],
        format!(
            "t.vtmacro:2: Click \"font-x\": {}",
            words::scroll_gave_up("font-x", 500)
        )
    );
}

#[test]
fn a_button_the_action_bar_offers_only_on_other_lines_is_never_scrolled_to() {
    // Install is on the action bar only while a font from font-30 on is
    // highlighted; the highlight is on font-00, so the click fails and
    // installs nothing, where a scroll that read the action bar would
    // install font-30
    let tab = || -> BoxTab {
        Box::new(Fonts {
            list: List::new(FONTS, true),
            installed: None,
        })
    };
    let (report, app) = fails(tab, "Alt+N\nClick \"Install\"\n");
    assert_eq!(
        report[0],
        format!(
            "t.vtmacro:2: Click \"Install\": {}",
            words::nowhere_to_click("Install")
        )
    );
    assert!(
        common::text(&app).contains("Installed now: none"),
        "{}",
        common::text(&app)
    );
}
