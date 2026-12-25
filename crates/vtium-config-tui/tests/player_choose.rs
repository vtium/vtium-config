//! The player's steps that read the TUI's state as they go: `Choose`,
//! `Choose … For` and `Erase`. Each macro plays against two tabs of this
//! file's own. Looks lists the looks, offers `[n] New`, and opens a
//! look's card. The card's Font set opens a list box that scrolls, its
//! Size opens a list of lines marked ● and ○ that scrolls, and its Wrap and Join show their
//! choices marked ● and ○: Right and Left move Wrap's ●, and move a
//! cursor among Join's choices, where Enter sets the one under it. Its
//! Display opens a list box that shows a grey row under each choice, the
//! device the choice names, which the highlight never sits on. Fonts
//! is a second tab, so a label can be both a tab's
//! name and a line of the viewer. Each test plays at 100×30 and at the
//! 80×25 minimum.
//!
//! References:
//! - ADR-1516 D3: the three steps and how the player resolves each one.
//! - ADR-1208 D3: the label finder that `Click` uses and that these steps
//!   use too.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use std::borrow::Cow;

use ratatui_core::layout::{Position, Rect};
use ratatui_core::style::{Modifier, Style};
use ratatui_core::terminal::Frame;
use vtium_config_core::ui::{Action, Carries, Command, Request, Shared};
use vtium_config_macro::parse;
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{App, Size};
use vtium_config_tui::player::debug::Debug;
use vtium_config_tui::player::label::{self, Screen};
use vtium_config_tui::player::{Options, Outcome, Pace, Player};
use vtium_config_tui::port::{Next, Source};
use vtium_config_widgets::input;
use vtium_config_widgets::tab::{Searchable, Tab, TabSearch};

use common::{Machine, SIZES};

/// The style of a row: reverse video where it is highlighted.
fn style(highlighted: bool) -> Style {
    if highlighted {
        Style::default().add_modifier(Modifier::REVERSED)
    } else {
        Style::default()
    }
}

/// Writes `text` at row `y` of `area`, in reverse video when `lit`.
fn row(frame: &mut Frame<'_>, area: Rect, y: usize, text: &str, lit: bool) {
    let y = area.y + u16::try_from(y).expect("a row");
    if y < area.bottom() {
        frame
            .buffer_mut()
            .set_stringn(area.x, y, text, usize::from(area.width), style(lit));
    }
}

/// The font sets Font set offers, more than its list box shows at once.
const FONT_SETS: [&str; 6] = [
    "same as every look: none",
    "terminus",
    "cullet-mono",
    "proof",
    "tiny5",
    "unifont",
];

/// The rows Font set's list box shows at once.
const SHOWN: usize = 3;

/// The sizes Size offers, as lines of the viewer, more than it shows at
/// once.
const SIZES_PT: [&str; 8] = [
    "8 pt", "10 pt", "11 pt", "16 pt", "20 pt", "24 pt", "32 pt", "48 pt",
];

/// The lines of sizes the viewer shows at once, the highlight among them.
const SIZES_SHOWN: usize = 4;

/// The choices of Wrap, a line that shows them marked ● and ○, where
/// Right and Left move ● itself.
const WRAP: [&str; 3] = ["none", "word", "char"];

/// The choices of Display, each with a row under it in its list box.
const DISPLAYS: [&str; 3] = ["laptop", "desk", "card0"];

/// The row Display's list box shows under each choice: the device it
/// names, whose first word is the name of another choice.
const UNDER: [&str; 3] = ["card0 eDP-1", "card1 HDMI-A-1", "card2 DP-1"];

/// The choices of Join, a line that shows them marked ● and ○ with a
/// cursor among them, underlined, which Right and Left move and Enter
/// sets.
const JOIN: [&str; 3] = ["above", "below", "beside"];

/// A look's card, while one is open.
struct Card {
    /// The highlighted line: Name, Font set, Size, Wrap, Join or Display.
    at: usize,
    name: String,
    /// The name being typed, while it is.
    typing: Option<String>,
    font_set: usize,
    size: usize,
    wrap: usize,
    join: usize,
    /// The cursor among Join's choices.
    join_cursor: usize,
    display: usize,
    /// The list open under Font set (0), Size (1) or Display (2), and its
    /// highlight.
    list: Option<(usize, usize)>,
}

/// The Looks tab of these tests.
struct Looks {
    looks: Vec<String>,
    at: usize,
    card: Option<Card>,
}

impl Looks {
    fn new() -> Looks {
        Looks {
            looks: vec!["console".to_owned(), "big".to_owned(), "Fonts".to_owned()],
            at: 0,
            card: None,
        }
    }

    fn open(&mut self, name: String, typing: Option<String>) -> Vec<Command> {
        self.card = Some(Card {
            at: 0,
            name,
            typing: typing.clone(),
            font_set: 1,
            size: 3,
            wrap: 1,
            join: 0,
            join_cursor: 0,
            display: 0,
            list: None,
        });
        let mut out = vec![Command::Request(Request::Open("looks.look"))];
        if typing.is_some() {
            out.push(Command::Request(Request::Open("looks.look.typing")));
        }
        out
    }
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
        let Some(card) = &self.card else {
            for (i, look) in self.looks.iter().enumerate() {
                row(frame, area, i, &format!("  {look:<20}"), i == self.at);
            }
            return;
        };
        if let Some((1, at)) = card.list {
            let top = at.saturating_sub(SIZES_SHOWN - 1);
            for (i, n) in (top..top + SIZES_SHOWN).enumerate() {
                let mark = if n == card.size { '●' } else { '○' };
                let text = format!("  {mark} {:<20}", SIZES_PT[n]);
                row(frame, area, i, &text, n == at);
            }
            return;
        }
        let name = match &card.typing {
            Some(t) => format!("{t}_"),
            None => card.name.clone(),
        };
        let wrap: Vec<String> = WRAP
            .iter()
            .enumerate()
            .map(|(i, w)| format!("{} {w}", if i == card.wrap { '●' } else { '○' }))
            .collect();
        let join: Vec<String> = JOIN
            .iter()
            .enumerate()
            .map(|(i, j)| format!("{} {j}", if i == card.join { '●' } else { '○' }))
            .collect();
        let lines = [
            format!("  Name      {name}"),
            format!("  Font set  {}", FONT_SETS[card.font_set]),
            format!("  Size      {}", SIZES_PT[card.size]),
            format!("  Wrap      {}", wrap.join("   ")),
            format!("  Join      {}", join.join("   ")),
            format!("  Display   {}", DISPLAYS[card.display]),
        ];
        let lit = card.list.is_none() && card.typing.is_none();
        for (i, line) in lines.iter().enumerate() {
            row(frame, area, i, &format!("{line:<40}"), lit && i == card.at);
        }
        // the console's cursor on the `_` after the name being typed, as
        // the Settings tab puts it on the `_` after a value being typed
        if let Some(t) = &card.typing {
            let x = area.x + 12 + u16::try_from(t.chars().count()).expect("a column");
            frame.set_cursor_position(Position::new(x, area.y));
        }
        // Join's cursor, underlined, from its mark to the end of its words
        let x = area.x
            + 12
            + u16::try_from(
                JOIN.iter()
                    .take(card.join_cursor)
                    .map(|j| j.chars().count() + 5)
                    .sum::<usize>(),
            )
            .expect("a column");
        let width = u16::try_from(JOIN[card.join_cursor].chars().count() + 2).expect("a width");
        frame.buffer_mut().set_style(
            Rect::new(x, area.y + 4, width, 1),
            Style::default().add_modifier(Modifier::UNDERLINED),
        );
        // Font set's list box, a box over the lines below Font set that
        // shows three of its rows, the highlight among them
        if let Some((0, at)) = card.list {
            let top = at.saturating_sub(SHOWN - 1);
            let x = area.x + 11;
            let y = area.y + 2;
            let width: u16 = 30;
            let edge = "─".repeat(usize::from(width) - 2);
            let buf = frame.buffer_mut();
            buf.set_string(x, y, format!("┌{edge}┐"), Style::default());
            for (i, n) in (top..top + SHOWN).enumerate() {
                let yi = y + 1 + u16::try_from(i).expect("a row");
                let mark = if n == card.font_set { '●' } else { '○' };
                let text = format!("│ {mark} {:<w$}│", FONT_SETS[n], w = usize::from(width) - 5);
                buf.set_string(x, yi, text, Style::default());
                if n == at {
                    buf.set_style(Rect::new(x + 1, yi, width - 2, 1), style(true));
                }
            }
            let bottom = y + 1 + u16::try_from(SHOWN).expect("a row");
            buf.set_string(x, bottom, format!("└{edge}┘"), Style::default());
        }
        // Display's list box, under Display: each choice, and under it a
        // row indented past the choice's mark
        if let Some((2, at)) = card.list {
            let x = area.x + 11;
            let y = area.y + 6;
            let width: u16 = 26;
            let w = usize::from(width) - 5;
            let edge = "─".repeat(usize::from(width) - 2);
            let buf = frame.buffer_mut();
            buf.set_string(x, y, format!("┌{edge}┐"), Style::default());
            for (n, (name, under)) in DISPLAYS.iter().zip(UNDER).enumerate() {
                let yi = y + 1 + 2 * u16::try_from(n).expect("a row");
                let mark = if n == card.display { '●' } else { '○' };
                buf.set_string(x, yi, format!("│ {mark} {name:<w$}│"), Style::default());
                buf.set_string(x, yi + 1, format!("│   {under:<w$}│"), Style::default());
                if n == at {
                    buf.set_style(Rect::new(x + 1, yi, width - 2, 1), style(true));
                }
            }
            let bottom = y + 1 + 2 * u16::try_from(DISPLAYS.len()).expect("a row");
            buf.set_string(x, bottom, format!("└{edge}┘"), Style::default());
        }
    }

    fn update(&mut self, _shared: &Shared, action: Action) -> Vec<Command> {
        let len = self.looks.len();
        let Some(card) = &mut self.card else {
            return match action.row {
                "down.view" => {
                    self.at = (self.at + 1).min(len - 1);
                    Vec::new()
                }
                "up.view" => {
                    self.at = self.at.saturating_sub(1);
                    Vec::new()
                }
                "enter.view.looks" => self.open(self.looks[self.at].clone(), None),
                "n.view.looks" => self.open("new-look".to_owned(), Some("new-look".to_owned())),
                _ => Vec::new(),
            };
        };
        match action.row {
            "backspace.typing" => {
                if let Some(t) = &mut card.typing {
                    t.pop();
                }
                Vec::new()
            }
            "char.typing" => {
                if let (Some(t), Carries::Key(input::Key::Char(c))) =
                    (&mut card.typing, &action.carries)
                {
                    t.push(*c);
                }
                Vec::new()
            }
            "enter.typing" => {
                card.name = card.typing.take().unwrap_or_default();
                vec![Command::Request(Request::Close)]
            }
            "down.layer.look" => {
                card.at = (card.at + 1).min(5);
                Vec::new()
            }
            "up.layer.look" => {
                card.at = card.at.saturating_sub(1);
                Vec::new()
            }
            "right.layer.look" if card.at == 3 => {
                card.wrap = (card.wrap + 1).min(WRAP.len() - 1);
                Vec::new()
            }
            "left.layer.look" if card.at == 3 => {
                card.wrap = card.wrap.saturating_sub(1);
                Vec::new()
            }
            "right.layer.look" if card.at == 4 => {
                card.join_cursor = (card.join_cursor + 1).min(JOIN.len() - 1);
                Vec::new()
            }
            "left.layer.look" if card.at == 4 => {
                card.join_cursor = card.join_cursor.saturating_sub(1);
                Vec::new()
            }
            "enter.layer.look" if card.at == 4 => {
                card.join = card.join_cursor;
                Vec::new()
            }
            "enter.layer.look" => match card.at {
                1 => {
                    card.list = Some((0, card.font_set));
                    vec![Command::Request(Request::Open("looks.look.list"))]
                }
                2 => {
                    card.list = Some((1, card.size));
                    vec![Command::Request(Request::Open("looks.look.list"))]
                }
                5 => {
                    card.list = Some((2, card.display));
                    vec![Command::Request(Request::Open("looks.look.list"))]
                }
                _ => Vec::new(),
            },
            "down.layer.list" | "up.layer.list" => {
                if let Some((which, at)) = &mut card.list {
                    let last = match *which {
                        0 => FONT_SETS.len(),
                        1 => SIZES_PT.len(),
                        _ => DISPLAYS.len(),
                    } - 1;
                    *at = if action.row == "down.layer.list" {
                        (*at + 1).min(last)
                    } else {
                        at.saturating_sub(1)
                    };
                }
                Vec::new()
            }
            "enter.layer.list" => {
                match card.list.take() {
                    Some((0, at)) => card.font_set = at,
                    Some((1, at)) => card.size = at,
                    Some((_, at)) => card.display = at,
                    None => {}
                }
                vec![Command::Request(Request::Close)]
            }
            "esc.layer.look" => {
                self.card = None;
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    fn searchable(&self) -> Option<&dyn TabSearch> {
        Some(self)
    }
}

impl TabSearch for Looks {
    fn search_node(&self) -> &'static str {
        "looks"
    }
}

impl Searchable for Looks {
    fn fields(&self) -> &'static [&'static str] {
        vtium_config_widgets::contract::search(self.search_node())
    }

    fn count(&self) -> usize {
        self.looks.len()
    }

    fn text(&self, item: usize, _field: usize) -> Option<Cow<'_, str>> {
        self.looks.get(item).map(|l| Cow::Borrowed(l.as_str()))
    }
}

/// A second tab, whose name a look shares.
struct Fonts;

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
        row(frame, area, 0, "  terminus", true);
    }

    fn update(&mut self, _shared: &Shared, _action: Action) -> Vec<Command> {
        Vec::new()
    }
}

/// How one play went: its outcome, the keys from the start, and the
/// screen it ended on.
struct Run {
    outcome: Outcome,
    keys: String,
    app: App,
}

impl Run {
    fn report(&self) -> String {
        match &self.outcome {
            Outcome::Failed { report, .. } => report.clone(),
            other => panic!("the run did not fail: {other:?}"),
        }
    }
}

/// The TUI of these tests at `size`, on the Fonts and the Looks tab.
fn app((cols, rows): (u16, u16)) -> App {
    let tabs: Vec<BoxTab> = vec![Box::new(Fonts), Box::new(Looks::new())];
    App::new(tabs, Machine::Map.shared(), Size::grid(cols, rows), true)
}

/// Plays `text` on `app` from the screen it shows, as the port's loop
/// asks the player for each step once the TUI rests: how the run went,
/// and its keys.
fn play_on(app: &mut App, text: &str) -> (Outcome, String) {
    let m = parse(text).expect("the macro parses");
    let mut player =
        Player::new(&m, Options::new("t.vtmacro", Pace::Off)).expect("the macro is played");
    for n in 0.. {
        assert!(n < 10_000, "the macro does not end");
        match player.rested(app) {
            Next::Event(event) => {
                let _ = app.event(event);
            }
            Next::Pause(_) => {}
            Next::Idle | Next::Leave(_) => break,
        }
    }
    (player.outcome().clone(), player.path().to_string())
}

/// Plays `text` on the Looks tab at `size`.
fn play(text: &str, size: (u16, u16)) -> Run {
    let mut app = app(size);
    let (outcome, keys) = play_on(&mut app, text);
    Run { outcome, keys, app }
}

/// A macro to play, and the fields the screen then shows: each field's
/// label and its value.
type Part<'a> = (&'a str, &'a [(&'a str, &'a str)]);

/// Plays `parts` at each size one after another on one TUI, each from
/// the screen the one before it ended on. Checks that every step passed,
/// and that once each part has played, each of its fields shows its
/// value. Gives the keys from the start, which are the same at each
/// size.
fn passes_through(parts: &[Part<'_>]) -> String {
    let mut keys = Vec::new();
    for size in SIZES {
        let mut app = app(size);
        let mut pressed: Vec<String> = Vec::new();
        for (text, fields) in parts {
            let (outcome, part_keys) = play_on(&mut app, text);
            pressed.extend(part_keys.split_whitespace().map(str::to_owned));
            assert_eq!(
                outcome,
                Outcome::Passed,
                "{}x{}: keys from the start: {}",
                size.0,
                size.1,
                pressed.join(" ")
            );
            let screen = Screen::of(&app);
            for (field, value) in *fields {
                assert_eq!(
                    label::field(&screen, field).as_deref(),
                    Ok(*value),
                    "{}x{}: {field} after {text:?}:\n{}",
                    size.0,
                    size.1,
                    screen.rows().join("\n")
                );
            }
        }
        keys.push(pressed.join(" "));
    }
    keys.dedup();
    assert_eq!(keys.len(), 1, "{keys:?}");
    keys.remove(0)
}

/// Plays `text` at each size, checks that every step passed, and gives
/// the keys from the start, which are the same at each size.
fn passes(text: &str) -> String {
    passes_through(&[(text, &[])])
}

/// The first line of the report of a run that fails at each size, and
/// its keys from the start.
fn fails(text: &str) -> (String, String) {
    let mut out = Vec::new();
    for size in SIZES {
        let run = play(text, size);
        let report = run.report();
        let mut lines = report.lines();
        let first = lines.next().unwrap_or_default().to_owned();
        let keys = lines.next().unwrap_or_default().to_owned();
        out.push((first, keys));
    }
    out.dedup();
    assert_eq!(out.len(), 1, "{out:?}");
    out.remove(0)
}

#[test]
fn choose_highlights_a_line_and_presses_enter() {
    let keys = passes_through(&[(
        "Alt+L\nChoose \"big\"\nExpect At looks.look\n",
        &[("Name", "big")],
    )]);
    assert_eq!(keys, "Alt+L Down Enter");
}

#[test]
fn choose_presses_a_button_by_its_key() {
    let keys = passes("Alt+L\nChoose \"New\"\nExpect At looks.look.typing\n");
    assert_eq!(keys, "Alt+L n");
}

#[test]
fn choose_passes_over_a_tab_s_name_where_click_goes_to_the_tab() {
    // The look Fonts shares its name with the Fonts tab.
    let keys = passes_through(&[(
        "Alt+L\nChoose \"Fonts\"\nExpect At looks.look\n",
        &[("Name", "Fonts")],
    )]);
    assert_eq!(keys, "Alt+L Down Down Enter");
    let keys = passes("Alt+L\nClick \"Fonts\"\nExpect At fonts\n");
    assert_eq!(keys, "Alt+L Alt+n");
}

#[test]
fn choose_picks_a_row_marked_with_a_choice_s_mark_by_its_label() {
    // Font set's list box: its rows begin with ● or ○ inside its box, and
    // proof is below the rows shown, so the highlight moves down to it
    let keys = passes_through(&[(
        "Alt+L\nChoose \"big\"\nDown\nEnter\nExpect At looks.look.list\nChoose \"proof\"\nExpect At looks.look\n",
        &[("Font set", "proof")],
    )]);
    assert_eq!(keys, "Alt+L Down Enter Down Enter Down Down Enter");
    // ● marks the font set chosen, so the row of terminus begins with it
    let keys = passes_through(&[(
        "Alt+L\nChoose \"big\"\nDown\nEnter\nChoose \"same as every look: none\"\nChoose \"Font set\"\nChoose \"terminus\"\n",
        &[("Font set", "terminus")],
    )]);
    assert_eq!(
        keys,
        "Alt+L Down Enter Down Enter Up Enter Enter Down Enter"
    );
    // Size's choices are lines of the viewer marked ● and ○
    let keys = passes_through(&[(
        "Alt+L\nChoose \"big\"\nChoose \"Size\"\nChoose \"10 pt\"\n",
        &[("Size", "10 pt")],
    )]);
    assert_eq!(keys, "Alt+L Down Enter Down Down Enter Up Up Enter");
}

#[test]
fn choose_fails_on_a_label_an_open_list_box_does_not_offer() {
    let (first, keys) = fails("Alt+L\nChoose \"big\"\nDown\nEnter\nChoose \"huge\"\n");
    assert_eq!(
        first,
        format!(
            "t.vtmacro:5: Choose \"huge\": {}",
            vtium_config_tui::player::words::no_choice("huge")
        )
    );
    assert!(
        keys.starts_with("Keys from the start: Alt+L Down Enter Down Enter Down"),
        "{keys}"
    );
}

#[test]
fn choose_fails_on_a_label_the_screen_does_not_show() {
    // the Looks list does not page, so PgDn moves nothing and the Down
    // after it moves the highlight; the highlight moves down the three
    // looks and back up, each end found by a key that moved nothing
    let (first, keys) = fails("Alt+L\nChoose \"huge\"\n");
    assert_eq!(
        first,
        format!(
            "t.vtmacro:2: Choose \"huge\": {}",
            vtium_config_tui::player::words::nowhere_to_choose("huge")
        )
    );
    assert_eq!(
        keys,
        "Keys from the start: Alt+L PageDown Down Down Down Up Up Up"
    );
}

#[test]
fn choose_for_picks_in_a_list_box_and_scrolls_it_both_ways() {
    // terminus is chosen; unifont is below the three rows shown, and the
    // highlight moves down until it is in sight
    let keys = passes_through(&[(
        "Alt+L\nChoose \"big\"\nChoose \"unifont\" For \"Font set\"\nExpect At looks.look\n",
        &[("Font set", "unifont")],
    )]);
    assert_eq!(
        keys,
        "Alt+L Down Enter Down Enter Down Down Down Down Enter"
    );
    // from unifont, none is above the rows shown: the highlight moves
    // down to the end of the list, and then up until none is in sight
    let keys = passes_through(&[(
        "Alt+L\nChoose \"big\"\nChoose \"unifont\" For \"Font set\"\nChoose \"same as every look: none\" For \"Font set\"\n",
        &[("Font set", "same as every look: none")],
    )]);
    assert!(keys.ends_with("Enter Down Up Up Up Up Up Enter"), "{keys}");
}

#[test]
fn choose_picks_a_choice_of_a_list_box_never_a_row_under_another_choice() {
    // laptop's list box row has card0 eDP-1 under it, which begins with
    // the name of the choice card0: the highlight moves past it, from
    // choice to choice, to card0
    let keys = passes_through(&[(
        "Alt+L\nChoose \"big\"\nChoose \"card0\" For \"Display\"\nExpect At looks.look\n",
        &[("Display", "card0")],
    )]);
    assert_eq!(
        keys,
        "Alt+L Down Enter Down Down Down Down Down Enter Down Down Enter"
    );
    // Choose among the rows of the list box once it is open
    let keys = passes_through(&[(
        "Alt+L\nChoose \"big\"\nChoose \"Display\"\nChoose \"card0\"\n",
        &[("Display", "card0")],
    )]);
    assert_eq!(
        keys,
        "Alt+L Down Enter Down Down Down Down Down Enter Down Down Enter"
    );
}

#[test]
fn choose_for_steps_a_line_of_choices_right_or_left() {
    // the third Choose finds none chosen already and presses nothing
    let keys = passes_through(&[
        (
            "Alt+L\nChoose \"big\"\nChoose \"char\" For \"Wrap\"\n",
            &[("Wrap", "char")],
        ),
        ("Choose \"none\" For \"Wrap\"\n", &[("Wrap", "none")]),
        ("Choose \"none\" For \"Wrap\"\n", &[("Wrap", "none")]),
    ]);
    assert_eq!(keys, "Alt+L Down Enter Down Down Down Right Left Left");
}

#[test]
fn choose_for_moves_a_line_s_cursor_and_enter_sets_the_choice_under_it() {
    let keys = passes_through(&[
        (
            "Alt+L\nChoose \"big\"\nChoose \"beside\" For \"Join\"\n",
            &[("Join", "beside")],
        ),
        ("Choose \"below\" For \"Join\"\n", &[("Join", "below")]),
    ]);
    assert_eq!(
        keys,
        "Alt+L Down Enter Down Down Down Down Right Right Enter Left Enter"
    );
}

#[test]
fn choose_for_picks_among_lines_where_enter_opens_no_list_box() {
    let keys = passes_through(&[(
        "Alt+L\nChoose \"big\"\nChoose \"10 pt\" For \"Size\"\nExpect At looks.look\n",
        &[("Size", "10 pt")],
    )]);
    assert_eq!(keys, "Alt+L Down Enter Down Down Enter Up Up Enter");
}

#[test]
fn choose_for_scrolls_lines_that_enter_opens_to_a_value_out_of_sight() {
    let keys = passes_through(&[(
        "Alt+L\nChoose \"big\"\nChoose \"48 pt\" For \"Size\"\nExpect At looks.look\n",
        &[("Size", "48 pt")],
    )]);
    assert_eq!(
        keys,
        "Alt+L Down Enter Down Down Enter PageDown Down Down Down Down Enter"
    );
}

#[test]
fn choose_for_fails_on_a_value_the_field_does_not_offer() {
    let (first, keys) = fails("Alt+L\nChoose \"big\"\nChoose \"bold\" For \"Wrap\"\n");
    assert_eq!(
        first,
        format!(
            "t.vtmacro:3: Choose \"bold\" For \"Wrap\": {}",
            vtium_config_tui::player::words::no_such_choice("bold", "Wrap")
        )
    );
    assert_eq!(keys, "Keys from the start: Alt+L Down Enter Down Down Down");
    // a list box searched to both of its ends
    let (first, _) = fails("Alt+L\nChoose \"big\"\nChoose \"huge\" For \"Font set\"\n");
    assert_eq!(
        first,
        format!(
            "t.vtmacro:3: Choose \"huge\" For \"Font set\": {}",
            vtium_config_tui::player::words::no_such_choice("huge", "Font set")
        )
    );
    // a field no line begins with, from either end of the card
    let (first, _) = fails("Alt+L\nChoose \"big\"\nChoose \"8 pt\" For \"Height\"\n");
    assert_eq!(
        first,
        format!(
            "t.vtmacro:3: Choose \"8 pt\" For \"Height\": {}",
            vtium_config_tui::player::words::nowhere_to_set("Height")
        )
    );
}

#[test]
fn erase_empties_the_text_being_typed() {
    // the name being typed reads without the cursor `_` drawn after it
    let keys = passes_through(&[
        ("Alt+L\nChoose \"New\"\n", &[("Name", "new-look")]),
        ("Erase\nExpect At looks.look.typing\n", &[("Name", "")]),
        ("Type \"big2\"\nEnter\n", &[("Name", "big2")]),
    ]);
    // eight characters, and the Backspace that changed nothing
    let backspaces = "Backspace ".repeat(9);
    assert_eq!(keys, format!("Alt+L n {backspaces}b i g 2 Enter"));
}

#[test]
fn a_name_that_ends_in_an_underscore_keeps_it() {
    // The cursor is the `_` the console's cursor stands on, so the `_`
    // typed before it is the name's, while it is typed and once it is kept.
    passes_through(&[
        (
            "Alt+L\nChoose \"New\"\nErase\nType \"big_\"\n",
            &[("Name", "big_")],
        ),
        ("Enter\nExpect At looks.look\n", &[("Name", "big_")]),
    ]);
}

/// Plays `text` on `app` as [`play_on`] does, with debug mode writing
/// to `dir`: how the run went.
fn play_debug(app: &mut App, text: &str, dir: &std::path::Path) -> Outcome {
    let m = parse(text).expect("the macro parses");
    let mut options = Options::new("t.vtmacro", Pace::Off);
    options.debug = Some(Debug::create(dir).expect("the folder"));
    let mut player = Player::new(&m, options).expect("the macro is played");
    for n in 0.. {
        assert!(n < 10_000, "the macro does not end");
        match player.rested(app) {
            Next::Event(event) => {
                let _ = app.event(event);
            }
            Next::Pause(_) => {}
            Next::Idle | Next::Leave(_) => break,
        }
    }
    player.outcome().clone()
}

#[test]
fn the_fields_file_holds_the_line_being_typed_even_while_it_is_empty() {
    for size in SIZES {
        let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("player-choose-typed-{}x{}", size.0, size.1));
        let _ = std::fs::remove_dir_all(&dir);
        let mut app = app(size);
        let outcome = play_debug(&mut app, "Alt+L\nChoose \"New\"\nErase\n", &dir);
        assert_eq!(outcome, Outcome::Passed);
        // the step file of line 3, Erase, and the read in process agree
        let file = std::fs::read_to_string(dir.join("step-0003.fields")).expect("the fields file");
        assert!(file.lines().any(|l| l == "Name\t"), "{file:?}");
        let fields = label::fields(&Screen::of(&app));
        assert!(
            fields.contains(&("Name".to_owned(), String::new())),
            "{fields:?}"
        );
        let (outcome, _) = play_on(&mut app, "Type \"big2\"\n");
        assert_eq!(outcome, Outcome::Passed);
        let fields = label::fields(&Screen::of(&app));
        assert!(
            fields.contains(&("Name".to_owned(), "big2".to_owned())),
            "{fields:?}"
        );
    }
}

#[test]
fn erase_empties_a_search_entry_and_leaves_its_row_open() {
    // A Backspace on an empty entry would close the search row, so Erase
    // presses one for each character and no more.
    let keys = passes("Alt+L\n?\nType \"bi\"\nErase\nExpect At any.search\n");
    assert_eq!(keys, "Alt+L ? b i Backspace Backspace");
    // The Fonts tab offers no search of its own, so Ctrl+F opens Find.
    let keys = passes("Alt+N\nCtrl+F\nType \"cons\"\nErase\nExpect At any.find\n");
    assert_eq!(
        keys,
        "Alt+N Ctrl+F c o n s Backspace Backspace Backspace Backspace"
    );
}

#[test]
fn erase_fails_where_nothing_is_being_typed() {
    let (first, keys) = fails("Alt+L\nErase\n");
    assert_eq!(
        first,
        format!(
            "t.vtmacro:2: Erase: {}",
            vtium_config_tui::player::words::nothing_typed("looks")
        )
    );
    assert_eq!(keys, "Keys from the start: Alt+L");
}

#[test]
fn the_run_ends_on_the_screen_the_steps_reached() {
    let run = play(
        "Alt+L\nChoose \"big\"\nChoose \"tiny5\" For \"Font set\"\n",
        (100, 30),
    );
    assert_eq!(run.outcome, Outcome::Passed, "{}", run.keys);
    assert_eq!(run.app.node(), "looks.look");
}
