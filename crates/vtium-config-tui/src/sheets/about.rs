//! F1's help, as a sheet over the screen. F1 opens, first, the rest of
//! the message on the viewer's last row where the message has more to
//! it, since the message is the newest thing on the screen; then the full
//! text behind the highlighted line where the open sheet or tab cut it to
//! one line; otherwise the list of every key of the screen the person is
//! on, then the keys that work everywhere. The list comes from the
//! compiled key table, so it is the same list the Help tab and the action
//! bar read. Up, Down, PgUp, PgDn, Home and End scroll it, and Esc closes
//! it.
//!
//! The sheet is opened for the width its box can have in the viewer, and
//! a line wider than that wraps between its words, under the line's own
//! indent, so the sheet shows every word of the text whole. A key's line
//! wraps what the key does under the column where that starts.
//!
//! References:
//! - ADR-1403 D11, "F1, help for what is highlighted": the three things
//!   F1 opens, in that order, and where it does nothing.
//! - ADR-1206 D3, "The navigation module owns F1's help and Find": F1
//!   asks the message line first, then the open tab, then the tables.

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use vtium_config_core::help::card;
use vtium_config_widgets::canvas::{self, cells};
use vtium_config_widgets::contract;
use vtium_config_widgets::keys::{Code, Key};
use vtium_config_widgets::roles::Role;

use super::{Act, words};

/// The keys that work everywhere, by their rows, in the order F1's list
/// gives them after the screen's own.
const EVERYWHERE: &[&str] = &[
    "f10.view",
    "alt-f.view",
    "alt-a.view",
    "ctrl-s.view",
    "ctrl-z.view",
    "ctrl-y.view",
    "f1.view",
    "alt-p.view",
    "tab.view",
    "shift-tab.view",
    "q.view",
];

/// The heading of the keys that work everywhere.
const EVERYWHERE_HEADING: &str = "Everywhere";

/// F1's sheet: its title, its lines, and the first line in view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct About {
    pub title: String,
    lines: Vec<(String, Role)>,
    top: usize,
}

impl About {
    /// The sheet of `text` under `title`, `width` columns inside its box:
    /// each line of the text, wrapped where it is wider.
    pub fn text(title: impl Into<String>, text: &str, width: usize) -> About {
        About {
            title: title.into(),
            lines: text
                .lines()
                .flat_map(|l| wrapped(l, width))
                .map(|l| (l, Role::Row))
                .collect(),
            top: 0,
        }
    }

    /// The list of every key of the screen called `screen`, as the Help
    /// tab's topic for it lays `lines` out, each in its role.
    pub fn topic(screen: &str, lines: Vec<(String, Role)>) -> About {
        About {
            title: words::keys_of(screen),
            lines,
            top: 0,
        }
    }

    /// The list of every key of the node `node`, which the screen called
    /// `screen` is, then the keys that work everywhere, where no tab gives
    /// a topic for the screen, `width` columns inside its box. `means`
    /// gives what a key does where the screen says it in words of its own,
    /// by the key's row, and the key table's words stand elsewhere.
    pub fn keys(
        screen: &str,
        node: &str,
        width: usize,
        means: &dyn Fn(&str) -> Option<String>,
    ) -> About {
        let mut lines = Vec::new();
        let own: Vec<_> = contract::labelled(node)
            .into_iter()
            .filter(|r| !EVERYWHERE.contains(&r.id) && r.bar_key != "Ctrl+C")
            .collect();
        let key_lines = |row: &contract::Row| {
            let own = means(row.id);
            let said = own.as_deref().unwrap_or(row.means);
            let mut lines = key_line(row.bar_key, row.label, said, width);
            lines.extend(commands_of(row, width));
            lines.into_iter().map(|l| (l, Role::Row))
        };
        for row in &own {
            lines.extend(key_lines(row));
        }
        lines.push((String::new(), Role::Row));
        lines.push((EVERYWHERE_HEADING.to_owned(), Role::Heading));
        for row in EVERYWHERE.iter().filter_map(|id| contract::row(id)) {
            lines.extend(key_lines(row));
        }
        About {
            title: words::keys_of(screen),
            lines,
            top: 0,
        }
    }

    /// How many lines the sheet holds.
    pub fn lines(&self) -> usize {
        self.lines.len()
    }

    /// Acts on `key`, which chose the row `id` of `any.about`.
    pub fn key(&mut self, key: &Key, id: &str) -> Act {
        match id {
            "esc.layer.about" => Act::Close,
            "scroll.layer.about" => {
                let last = self.lines.len().saturating_sub(1);
                self.top = match key.code {
                    Code::Up => self.top.saturating_sub(1),
                    Code::Down => self.top.saturating_add(1).min(last),
                    Code::PageUp => self.top.saturating_sub(PAGE),
                    Code::PageDown => self.top.saturating_add(PAGE).min(last),
                    Code::Home => 0,
                    Code::End => last,
                    _ => self.top,
                };
                Act::Stay
            }
            // F1 does nothing over its own help
            "f1.layer.about" => Act::Stay,
            _ => Act::Pass,
        }
    }

    /// The sheet's box in `viewer`: wide enough for the cells of its
    /// longest line, within the viewer less a column at each side.
    pub fn area(&self, viewer: Rect) -> Rect {
        let longest = self
            .lines
            .iter()
            .map(|(l, _)| cells(l))
            .chain(std::iter::once(cells(&self.title).saturating_add(6)))
            .max()
            .unwrap_or(0);
        let width = u16::try_from(longest.saturating_add(4))
            .unwrap_or(u16::MAX)
            .min(viewer.width.saturating_sub(2));
        super::top_box(viewer, width, self.lines.len())
    }

    /// Draws the lines in view into `area`, inside the sheet's box.
    pub fn draw(&self, buf: &mut Buffer, area: Rect, color: bool) {
        let width = usize::from(area.width);
        for (y, (line, role)) in self
            .lines
            .iter()
            .skip(self.top)
            .take(usize::from(area.height))
            .enumerate()
        {
            let y = u16::try_from(y).unwrap_or(u16::MAX);
            super::put(buf, area, 0, y, &super::cut(line, width), *role, color);
        }
    }
}

/// The step of PgUp and PgDn in the help.
const PAGE: usize = 10;

/// The columns before what a key does on its line of F1's list: the key
/// in brackets and its name, each in its column.
const MEANS_AT: usize = 28;

/// One key of F1's list, `width` columns wide: the key in brackets, its
/// name, and what it does, wrapped under its column.
fn key_line(key: &str, label: &str, means: &str, width: usize) -> Vec<String> {
    let key = format!("[{key}]");
    let mut label = label.to_owned();
    if let Some(first) = label.get(..1) {
        label = format!("{}{}", first.to_uppercase(), label.get(1..).unwrap_or(""));
    }
    let head = format!("{key:<10} {label:<16} ");
    // a key and name wider than their columns push what the key does on
    let at = cells(&head).max(MEANS_AT);
    let room = width.saturating_sub(at).max(1);
    canvas::wrap(means, room, usize::MAX)
        .into_iter()
        .enumerate()
        .map(|(i, part)| {
            let lead = if i == 0 { head.clone() } else { " ".repeat(at) };
            format!("{lead:<at$}{part}")
        })
        .collect()
}

/// The lines under a key's meaning on F1's list that name each command
/// of the command line `row` names, wrapped under the column of what the
/// key does, as the Help tab gives them.
///
/// References:
/// - ADR-1407 D1: F1's list shows the command's summary under the row's
///   own `means`, and adds `On the command line: vtium-config install`.
fn commands_of(row: &contract::Row, width: usize) -> Vec<String> {
    let nodes = row.commands.iter().filter_map(|id| contract::command(id));
    let room = width.saturating_sub(MEANS_AT).max(1);
    card::command_lines(nodes)
        .iter()
        .flat_map(|text| canvas::wrap(text, room, usize::MAX))
        .map(|part| format!("{:MEANS_AT$}{part}", ""))
        .collect()
}

/// `line` as the lines of a sheet `width` columns wide: itself where it
/// fits, else wrapped between its words, each part after the line's own
/// indent.
fn wrapped(line: &str, width: usize) -> Vec<String> {
    if cells(line) <= width {
        return vec![line.to_owned()];
    }
    let text = line.trim_start_matches(' ');
    let indent = line.len().saturating_sub(text.len());
    let room = width.saturating_sub(indent).max(1);
    canvas::wrap(text, room, usize::MAX)
        .into_iter()
        .map(|part| format!("{:indent$}{part}", ""))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_is_as_wide_as_the_cells_of_its_longest_line() {
        let viewer = Rect::new(0, 2, 100, 26);
        let wide = About::text("Wide", "中文字典中文字典中文字典", 94);
        let plain = About::text("Wide", "abcdefghijkl", 94);
        // twelve characters of two cells each, and the border's four
        assert_eq!(wide.area(viewer).width, 28);
        assert_eq!(plain.area(viewer).width, 16);
    }

    /// F1 over a sheet names the command that does what a key does,
    /// under the key's meaning: the command's summary, then the line that
    /// names it, as the Help tab does. Save, which works everywhere, names
    /// install on every sheet.
    ///
    /// References:
    /// - ADR-1407 D1: F1's list of keys shows the command's summary under
    ///   the row's own `means`, and adds `On the command line:
    ///   vtium-config install`.
    #[test]
    fn a_key_that_a_command_matches_names_the_command_under_its_meaning() {
        let about = About::keys(words::MANAGE_TITLE, "any.menu.file.manage", 94, &|_| None);
        let lines: Vec<&str> = about.lines.iter().map(|(l, _)| l.as_str()).collect();
        let at = |needle: &str| lines.iter().position(|l| l.contains(needle));
        let delete = at("[Del]");
        let summary = at("Delete a draft.");
        let named = at("On the command line: vtium-config draft rm");
        assert!(delete.is_some(), "{lines:#?}");
        assert!(delete < summary && summary < named, "{lines:#?}");
        assert_eq!(
            named.and_then(|n| lines.get(n)).map(|l| l.trim_start()),
            Some("On the command line: vtium-config draft rm")
        );
        // [Ctrl+S] installs, under the keys that work everywhere
        let install = "On the command line: vtium-config install";
        let everywhere = at(EVERYWHERE_HEADING);
        assert!(everywhere.is_some(), "{lines:#?}");
        assert!(at(install) > everywhere, "{lines:#?}");
        // a key no command matches names none
        let after_esc = at("[Esc]").and_then(|e| lines.get(e + 1));
        assert!(
            after_esc.is_some_and(|l| !l.contains("On the command line")),
            "{lines:#?}"
        );
    }

    #[test]
    fn the_keys_of_a_screen_come_before_the_keys_that_work_everywhere() {
        let about = About::keys("Fonts", "fonts", 94, &|_| None);
        let at = |needle: &str| {
            about
                .lines
                .iter()
                .position(|(l, _)| l.contains(needle))
                .unwrap_or(usize::MAX)
        };
        let everywhere = at(EVERYWHERE_HEADING);
        assert!(everywhere < about.lines.len());
        // Ctrl+F searches the Fonts list, so it is a key of the screen
        assert!(at("[Ctrl+F]") < everywhere);
        assert!(at("[Alt+P]") > everywhere);
        assert!(about.lines.iter().take(everywhere).count() > 2);
    }
}
