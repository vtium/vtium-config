//! The sections of vtium.conf's top-level keys, as the tab shows them, and
//! the left pane that lists them. The sections, their groups and the order
//! of their keys come from vtium-settings' `SECTIONS`, the table that the
//! example vtium.conf and docs/config.md also follow, so the three never
//! disagree on where a key belongs. The tab lists only the keys a
//! configuration file sets at its top level: a key that only the command
//! line takes, or that only a look's or a head's section sets, is left
//! out, and so is a group or a section left with no key.
//!
//! Every key the tab shows sits once in one flat list, in the sections'
//! order, so a key has one number everywhere: in the search's matches, in
//! Find's items and in the tab's highlight. A section's keys are a run of
//! that list.
//!
//! Changed settings follows the sections in the left pane, below a
//! divider, as the number after the last section's. Its keys are the
//! changed ones of the flat list, in the list's order.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Settings bullet: the sections
//!   at the left, and the highlighted section's keys at the right.
//! - ADR-1201 D3, the Settings bullet: the sections, then their groups of
//!   keys.
//! - ADR-1403 D11, "The tabs' layouts", the Settings bullet's note of
//!   2026-11-28: Changed settings, the settings part of the changes not
//!   saved.

use std::ops::Range;

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use vtium_config_core::commands::value_text;
use vtium_config_core::document::Document;
use vtium_config_widgets::canvas;
use vtium_config_widgets::roles::Role;
use vtium_settings::keys::{self, Key, Kind, Scope};

use crate::words;

/// One section: its title, what it covers, its groups' titles, and the
/// run of the flat list that holds its keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub title: &'static str,
    pub about: &'static str,
    pub groups: Vec<&'static str>,
    pub keys: Range<usize>,
}

/// One key of the flat list: the key, its section and its group, each by
/// its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub key: &'static Key,
    pub section: usize,
    pub group: usize,
}

/// The sections and every key they show, built once from the key table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub sections: Vec<Section>,
    pub entries: Vec<Entry>,
}

impl Table {
    /// The sections in the key table's order, each with the groups and
    /// keys a configuration file sets at its top level.
    pub fn new() -> Table {
        let mut sections = Vec::new();
        let mut entries = Vec::new();
        for s in &keys::SECTIONS {
            let first = entries.len();
            let mut groups = Vec::new();
            for g in s.groups {
                let shown: Vec<&'static Key> = g
                    .keys
                    .iter()
                    .copied()
                    .filter(|k| k.scope == Scope::Anywhere)
                    .collect();
                if shown.is_empty() {
                    continue;
                }
                let group = groups.len();
                groups.push(g.title);
                entries.extend(shown.into_iter().map(|key| Entry {
                    key,
                    section: sections.len(),
                    group,
                }));
            }
            if entries.len() > first {
                sections.push(Section {
                    title: s.title,
                    about: s.about,
                    groups,
                    keys: first..entries.len(),
                });
            }
        }
        Table { sections, entries }
    }

    /// The key numbered `at` in the flat list.
    pub fn entry(&self, at: usize) -> Option<&Entry> {
        self.entries.get(at)
    }

    /// The section numbered `at`.
    pub fn section(&self, at: usize) -> Option<&Section> {
        self.sections.get(at)
    }

    /// The number Changed settings has in the list of sections: the one
    /// after the last section, below the divider.
    pub fn changed_section(&self) -> usize {
        self.sections.len()
    }

    /// The title the left pane shows for the section numbered `at`, or for
    /// Changed settings.
    pub fn title(&self, at: usize) -> Option<&'static str> {
        match self.section(at) {
            Some(s) => Some(s.title),
            None => (at == self.changed_section()).then_some(words::CHANGED_SETTINGS),
        }
    }
}

impl Default for Table {
    fn default() -> Table {
        Table::new()
    }
}

/// A key's value in the open configuration, as the keys' pane shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value {
    /// The value as `vtium config get` prints it, or `none` for a key
    /// binding that binds no key.
    pub text: String,
    /// Whether the configuration leaves the key at vtium's default.
    pub default: bool,
    /// Whether the configuration gives the key another value than the
    /// installed file gives it, a change not saved.
    pub changed: bool,
}

impl Value {
    /// The mark beside the value: `changed`, `default`, or none for a
    /// value the installed file already gives.
    pub fn mark(&self) -> Option<&'static str> {
        if self.changed {
            Some(words::CHANGED)
        } else if self.default {
            Some(words::DEFAULT)
        } else {
            None
        }
    }

    /// The value and its mark on one line, as Find's fact and the full
    /// help write them.
    pub fn line(&self) -> String {
        match self.mark() {
            Some(mark) => format!("{}, {mark}", self.text),
            None => self.text.clone(),
        }
    }
}

/// The value `document` gives `key`, read from its vtium.conf as
/// `vtium config get` reads it, and compared with the installed file's.
pub fn value(key: &'static Key, document: &Document) -> Value {
    let (text, set) = value_text(key, Some(document.text()));
    let (installed, _) = value_text(key, document.installed().text.as_deref());
    // the values, not whether each file writes the key's line: a key the
    // loaded file left out and the configuration sets to its default has
    // the value it had
    let changed = text != installed;
    Value {
        text: shown_text(key, text, set),
        default: !set,
        changed,
    }
}

/// The value `key` had in the configuration as it was loaded, the
/// installed file, as the keys' pane shows a value.
pub fn was(key: &'static Key, document: &Document) -> String {
    let (text, set) = value_text(key, document.installed().text.as_deref());
    shown_text(key, text, set)
}

/// A value as the keys' pane shows it: `none` for a key binding set to
/// bind no key, and the value itself otherwise.
fn shown_text(key: &'static Key, text: String, set: bool) -> String {
    if set && text.is_empty() && key.kind == Kind::KeyBinding {
        words::NO_KEY.to_owned()
    } else {
        text
    }
}

/// The keys whose value `document` changes from the configuration as it
/// was loaded, the installed file, by their numbers in the flat list and
/// in its order: what Changed settings lists. The list compares each
/// key's value now with its value in the loaded file, not with vtium's
/// default, so a key the loaded file set to another value than the default
/// is not listed until the document changes it.
///
/// References:
/// - ADR-1403 D11, "The tabs' layouts", the Settings bullet: Changed
///   settings is the settings part of the changes not saved.
pub fn changed(table: &Table, document: &Document) -> Vec<usize> {
    (0..table.entries.len())
        .filter(|&at| {
            table
                .entry(at)
                .is_some_and(|e| value(e.key, document).changed)
        })
        .collect()
}

/// How the left pane marks the highlighted section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// The sections have the focus: the row in reverse video.
    Focus,
    /// The keys have the focus: the section's row in bold, so it stays
    /// marked as the keys' section without color too.
    Open,
}

/// One entry of the left pane: the section's number, or Changed
/// settings', and the count it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    pub section: usize,
    pub count: usize,
}

/// The rows of the left pane for the entries `shown`: each entry, with the
/// divider before Changed settings, numbered `changed`, where a section
/// stands above it. `None` is the divider.
pub fn rows_of(shown: &[Shown], changed: usize) -> Vec<Option<Shown>> {
    let mut out = Vec::with_capacity(shown.len().saturating_add(1));
    for s in shown {
        if s.section == changed && !out.is_empty() {
            out.push(None);
        }
        out.push(Some(*s));
    }
    out
}

/// The rows the left pane's sections start on, below the title and a
/// blank row.
pub const FIRST_ROW: u16 = 2;

/// What the left pane shows: `rows` from `offset`, each section with its
/// count and the divider as a rule, the highlighted one marked as
/// `highlight` says, and `title` after `Settings` while the search
/// filters, as `matching *bright`.
pub struct Pane<'a> {
    pub table: &'a Table,
    pub rows: &'a [Option<Shown>],
    pub highlight: Option<(usize, Mark)>,
    pub offset: usize,
    pub title: Option<&'a str>,
}

impl Pane<'_> {
    /// Draws the pane in `rect`.
    pub fn draw(&self, buf: &mut Buffer, rect: Rect, color: bool) {
        let width = usize::from(rect.width);
        let heading = Role::Heading.style(color).cell();
        let dim = Role::Dim.style(color).cell();
        let row = Role::Row.style(color).cell();
        let used = put(
            buf,
            rect.x.saturating_add(1),
            rect.y,
            words::SETTINGS,
            heading,
            rect,
        );
        if let Some(title) = self.title {
            put(buf, used.saturating_add(1), rect.y, title, dim, rect);
        }
        let name_cells = name_room(width);
        let line_cells = width.saturating_sub(1);
        for (i, shown) in self.rows.iter().skip(self.offset).enumerate() {
            let Ok(dy) = u16::try_from(i) else { break };
            let y = rect.y.saturating_add(FIRST_ROW).saturating_add(dy);
            if y >= rect.bottom() {
                break;
            }
            let Some(s) = shown else {
                // the divider, from under the names to the count's end
                let rule = format!("  {}", "─".repeat(line_cells.saturating_sub(3)));
                put(buf, rect.x.saturating_add(1), y, &rule, dim, rect);
                continue;
            };
            let Some(title) = self.table.title(s.section) else {
                continue;
            };
            let name = canvas::fit(title, name_cells);
            let line = format!("  {name:<name_cells$}{:>3} ", s.count);
            let line = canvas::fit(&line, line_cells);
            let style = match self.highlight {
                Some((h, Mark::Focus)) if h == s.section => Role::RowHighlight.style(color).cell(),
                Some((h, Mark::Open)) if h == s.section => heading,
                _ => row,
            };
            let line = format!("{line:<line_cells$}");
            put(buf, rect.x.saturating_add(1), y, &line, style, rect);
        }
    }
}

/// How many cells a section's name has in a left pane `width` cells wide:
/// a row reads `  NAME  COUNT `, two blanks before the name, the count's
/// three columns and a blank after it, inside the pane's margin.
pub const fn name_room(width: usize) -> usize {
    width.saturating_sub(8)
}

/// How many rows of sections the left pane in `rect` shows at once.
pub fn rows(rect: Rect) -> usize {
    usize::from(rect.height.saturating_sub(FIRST_ROW))
}

/// Writes `text` at `x`, `y` in `style`, no further than `rect`'s right
/// edge, and returns the column after it.
pub fn put(
    buf: &mut Buffer,
    x: u16,
    y: u16,
    text: &str,
    style: ratatui_core::style::Style,
    rect: Rect,
) -> u16 {
    if y >= rect.bottom() || x >= rect.right() {
        return x;
    }
    let room = usize::from(rect.right().saturating_sub(x));
    buf.set_stringn(x, y, canvas::printable(text), room, style)
        .0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every key a configuration file sets at its top level is in one
    /// section, once, so no key is out of reach.
    #[test]
    fn every_top_level_key_is_in_one_section_once() {
        let table = Table::new();
        let shown: Vec<&str> = table.entries.iter().map(|e| e.key.name).collect();
        let takes: Vec<&str> = keys::KEYS
            .iter()
            .filter(|k| k.scope == Scope::Anywhere)
            .map(|k| k.name)
            .collect();
        for name in &takes {
            assert_eq!(
                shown.iter().filter(|n| *n == name).count(),
                1,
                "{name} is not in exactly one section"
            );
        }
        assert_eq!(shown.len(), takes.len());
    }

    #[test]
    fn each_section_s_keys_are_a_run_of_the_flat_list() {
        let table = Table::new();
        let mut next = 0;
        for (n, s) in table.sections.iter().enumerate() {
            assert_eq!(s.keys.start, next, "{}", s.title);
            assert!(!s.keys.is_empty(), "{} has no key", s.title);
            let run = table.entries.get(s.keys.clone()).unwrap_or_default();
            assert!(run.iter().all(|e| e.section == n));
            next = s.keys.end;
        }
        assert_eq!(next, table.entries.len());
        assert_eq!(
            table.sections.first().map(|s| s.title),
            Some("Fonts and text")
        );
    }
}
