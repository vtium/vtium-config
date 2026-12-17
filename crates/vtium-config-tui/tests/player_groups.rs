//! A line inside closed groups: `Click` and `Choose` go to the outermost
//! group over the line, move down from each group to the next one under
//! it, open each closed one with Right on their way, and then move down to
//! the line. The macros play against a Fonts tab of this file's own, a
//! tree whose first level, Bitmap and Outline, is open, and whose classes
//! are closed until Right opens them. Both first-level groups hold a class
//! named `Symbols and glyphs`, as the real Fonts tab's tree does. Each test
//! plays at 100×30 and at the 80×25 minimum.
//!
//! References:
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 13: a
//!   line inside a closed group opens the group.
//! - ADR-1208 D3: a click acts through the keys a person would press.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use std::collections::BTreeSet;

use ratatui_core::layout::Rect;
use ratatui_core::style::{Modifier, Style};
use ratatui_core::terminal::Frame;
use vtium_config_core::found::words as found;
use vtium_config_core::ui::{Action, Command, Shared};
use vtium_config_macro::parse;
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{App, Size};
use vtium_config_tui::player::label::{self, Screen};
use vtium_config_tui::player::words;
use vtium_config_tui::player::{Options, Outcome, Pace, Player};
use vtium_config_tui::port::{Next, Source};
use vtium_config_widgets::tab::{Group, Tab};

use common::{Machine, SIZES};

/// The class both first-level groups hold.
const SYMBOLS: &str = found::SYMBOLS;

/// One entry of the tree, in the list's order: a group, or a line that a
/// group holds.
struct Entry {
    name: String,
    depth: usize,
    group: bool,
}

/// A Fonts tab over a tree of [`Entry`]s, which shows `shown` rows at a
/// time and scrolls so its highlight stays in sight. Down and Up move the
/// highlight a row, Right opens the highlighted group, and Enter picks the
/// highlighted line, which the line Picked under the tree shows.
struct Fonts {
    tree: Vec<Entry>,
    /// The groups that are open, by their place in the tree.
    open: BTreeSet<usize>,
    shown: usize,
    at: usize,
    top: usize,
    picked: Option<String>,
}

impl Fonts {
    /// A tree whose Bitmap holds the classes [`found::OPENTYPE_BITMAP`],
    /// [`SYMBOLS`] with the lines `bitmap`, and `more` classes after them,
    /// and whose Outline holds `Monospace` and [`SYMBOLS`] with the lines
    /// `outline`. Bitmap and Outline are open.
    fn new(bitmap: &[&str], outline: &[&str], more: usize, shown: usize) -> Fonts {
        let mut tree = Vec::new();
        let mut add = |name: &str, depth, group| {
            tree.push(Entry {
                name: name.to_owned(),
                depth,
                group,
            });
        };
        add("Bitmap", 0, true);
        add(found::OPENTYPE_BITMAP, 1, true);
        add("Terminus", 2, false);
        add(SYMBOLS, 1, true);
        for line in bitmap {
            add(line, 2, false);
        }
        for n in 0..more {
            add(&format!("Class {n:02}"), 1, true);
            add(&format!("font {n:02}"), 2, false);
        }
        add("Outline", 0, true);
        add("Monospace", 1, true);
        add("DejaVu Sans Mono", 2, false);
        add(SYMBOLS, 1, true);
        for line in outline {
            add(line, 2, false);
        }
        let open = tree
            .iter()
            .enumerate()
            .filter(|(_, e)| e.depth == 0)
            .map(|(i, _)| i)
            .collect();
        Fonts {
            tree,
            open,
            shown,
            at: 0,
            top: 0,
            picked: None,
        }
    }

    /// The groups over the entry `e`, nearest last.
    fn over(&self, e: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut depth = self.tree[e].depth;
        for p in (0..e).rev() {
            if self.tree[p].depth < depth {
                out.push(p);
                depth = self.tree[p].depth;
            }
        }
        out.reverse();
        out
    }

    /// The entries the tree shows: those whose groups are all open.
    fn rows(&self) -> Vec<usize> {
        (0..self.tree.len())
            .filter(|&e| self.over(e).iter().all(|g| self.open.contains(g)))
            .collect()
    }
}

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
        let rows = self.rows();
        let buf = frame.buffer_mut();
        let end = (self.top + self.shown).min(rows.len());
        for (i, &e) in rows[self.top..end].iter().enumerate() {
            let entry = &self.tree[e];
            let mark = match (entry.group, self.open.contains(&e)) {
                (false, _) => "  ",
                (true, true) => "▾ ",
                (true, false) => "▸ ",
            };
            let text = format!("{}{mark}{:<24}", "  ".repeat(entry.depth + 1), entry.name);
            let style = if self.top + i == self.at {
                Style::default().add_modifier(Modifier::REVERSED)
            } else {
                Style::default()
            };
            let y = area.y + u16::try_from(i).expect("a row");
            buf.set_stringn(area.x, y, text, usize::from(area.width), style);
        }
        let picked = self.picked.clone().unwrap_or_else(|| "none".to_owned());
        let y = area.y + u16::try_from(self.shown + 1).expect("a row");
        buf.set_stringn(
            area.x,
            y,
            format!("Picked  {picked}"),
            usize::from(area.width),
            Style::default(),
        );
    }

    fn update(&mut self, _shared: &Shared, action: Action) -> Vec<Command> {
        let rows = self.rows();
        let here = rows[self.at];
        match action.row.split('.').next().unwrap_or("") {
            "down" => self.at = (self.at + 1).min(rows.len() - 1),
            "up" => self.at = self.at.saturating_sub(1),
            "pgdn" => self.at = (self.at + self.shown).min(rows.len() - 1),
            "pgup" => self.at = self.at.saturating_sub(self.shown),
            "right" if self.tree[here].group => {
                self.open.insert(here);
            }
            "enter" if !self.tree[here].group => {
                self.picked = Some(self.tree[here].name.clone());
            }
            _ => {}
        }
        if self.at < self.top {
            self.top = self.at;
        }
        if self.at >= self.top + self.shown {
            self.top = self.at + 1 - self.shown;
        }
        Vec::new()
    }

    fn closed_over(&self, _shared: &Shared, name: &str) -> Vec<Vec<Group>> {
        let mut lines: Vec<Vec<Group>> = Vec::new();
        for e in (0..self.tree.len()).filter(|&e| self.tree[e].name == name) {
            let over: Vec<Group> = self
                .over(e)
                .into_iter()
                .map(|g| Group {
                    name: self.tree[g].name.clone(),
                    closed: !self.open.contains(&g),
                })
                .collect();
            if !lines.contains(&over) {
                lines.push(over);
            }
        }
        if lines.iter().flatten().any(|g| g.closed) {
            lines
        } else {
            Vec::new()
        }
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

/// The groups the tab of `app` holds open below the first level.
fn opened(app: &App) -> Vec<String> {
    let screen = Screen::of(app);
    screen
        .rows()
        .iter()
        .filter(|r| r.trim_start().starts_with('▾'))
        .map(|r| r.trim().trim_start_matches('▾').trim().to_owned())
        .filter(|r| r != "Bitmap" && r != "Outline")
        .collect()
}

/// Plays `text` on the tab `tab` makes at each size, checks that every
/// step passed, that the line Picked shows `picked` and that the tree
/// holds `open` open below its first level, and gives the keys from the
/// start, which are the same at each size.
fn passes(tab: fn() -> Fonts, text: &str, picked: &str, open: &[&str]) -> String {
    let mut keys = Vec::new();
    for size in SIZES {
        let run = play(Box::new(tab()), text, size);
        let screen = Screen::of(&run.app);
        assert_eq!(
            run.outcome,
            Outcome::Passed,
            "{}x{}: keys from the start: {}\n{}",
            size.0,
            size.1,
            run.keys,
            screen.rows().join("\n")
        );
        assert_eq!(
            label::field(&screen, "Picked").as_deref(),
            Ok(picked),
            "{}x{}:\n{}",
            size.0,
            size.1,
            screen.rows().join("\n")
        );
        assert_eq!(opened(&run.app), open, "{}x{}", size.0, size.1);
        keys.push(run.keys);
    }
    keys.dedup();
    assert_eq!(keys.len(), 1, "{keys:?}");
    keys.remove(0)
}

/// The first two lines of the report of a run of `text` on the tab `tab`
/// makes, which fails at each size alike, and the TUI the last run left.
fn fails(tab: fn() -> Fonts, text: &str) -> (Vec<String>, App) {
    let mut out = Vec::new();
    let mut last = None;
    for size in SIZES {
        let run = play(Box::new(tab()), text, size);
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

/// Bitmap's and Outline's symbol classes both show, each closed, and
/// only Outline's holds Noto Emoji.
fn both_shown() -> Fonts {
    Fonts::new(&["Twemoji Mozilla"], &["Noto Emoji"], 0, 16)
}

/// Bitmap holds eight classes more after its symbol class, so the eight
/// rows shown end above Outline.
fn bitmap_shown() -> Fonts {
    Fonts::new(&["Twemoji Mozilla"], &["Noto Emoji"], 8, 8)
}

#[test]
fn click_opens_the_group_under_its_own_parent_where_two_groups_share_a_name() {
    // from Bitmap, Down moves past Bitmap's classes to Outline, and on to
    // Outline's symbol class, which Right opens; Bitmap's stays closed
    let keys = passes(
        both_shown,
        "Alt+N\nClick \"Noto Emoji\"\nEnter\n",
        "Noto Emoji",
        &[SYMBOLS],
    );
    assert_eq!(keys, format!("Alt+N {}Right Down Enter", times("Down", 5)));
}

#[test]
fn choose_reaches_a_group_below_the_edge_past_one_of_the_same_name_on_screen() {
    // Outline comes into sight after two pages, the highlight moves up
    // onto it, and from there down to its own symbol class, which Right
    // opens; Bitmap's, on the screen from the start, stays closed
    let keys = passes(
        bitmap_shown,
        "Alt+N\nChoose \"Noto Emoji\"\n",
        "Noto Emoji",
        &[SYMBOLS],
    );
    assert_eq!(
        keys,
        format!(
            "Alt+N {}{}{}Right Down Enter",
            times("PageDown", 2),
            times("Up", 2),
            times("Down", 2)
        )
    );
}

#[test]
fn a_name_that_lines_in_two_closed_groups_begin_with_fails_as_twice() {
    let (report, app) = fails(
        || Fonts::new(&["Twemoji Mozilla"], &["Twemoji Mozilla"], 0, 16),
        "Alt+N\nClick \"Twemoji Mozilla\"\n",
    );
    let twice = words::twice(
        words::LIST,
        "Twemoji Mozilla",
        &[
            words::in_groups(&["Bitmap", SYMBOLS]),
            words::in_groups(&["Outline", SYMBOLS]),
        ],
    );
    assert!(report.iter().any(|l| l.contains(&twice)), "{report:?}");
    assert!(opened(&app).is_empty(), "no group opened");
}

/// Problems' sheet, open over the list, keeps the keys: the step looks
/// for its line on the sheet alone, and fails with its own label.
#[test]
fn a_step_opens_no_group_while_a_sheet_is_in_front_of_the_list() {
    let (report, app) = fails(both_shown, "Alt+N\nAlt+P\nClick \"Noto Emoji\"\n");
    let why = words::no_label("Noto Emoji");
    assert!(report.iter().any(|l| l.ends_with(&why)), "{report:?}");
    assert_eq!(app.node(), "any.problems");
    assert!(opened(&app).is_empty(), "no group opened");
}
