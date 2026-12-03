//! The filter picker: a part maker's choice that matches by one key, such
//! as USB port or This monitor, lists every value the connected devices
//! give for that key, each with the devices it matches now on rows of
//! their own under it, and Other… last, where the person types a value.
//! The highlight moves from value to value, and Enter picks the value.
//! vtium-config checks a typed value as vtium.conf's parser checks a
//! rule's match.
//!
//! References:
//! - ADR-1403 D7, "Templates and the part makers": the picker, its
//!   heading and its line, Other…, and the check of a typed value.
//! - ADR-1403 D7, "One list for every set of items", its note of
//!   2026-12-03: each device a value matches shows on a row of its own,
//!   indented under the value, and Enter still picks the value.

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use vtium_config_core::flow::{Flow, Kind};
use vtium_config_widgets::canvas::{cells, fit};
use vtium_config_widgets::roles::Role;

use super::words;
use crate::page::draw::Sheet;
use crate::parts::Stage;
use crate::paths;

/// An open picker: the match key it lists the values of, the line under
/// the cursor, and the value being typed after Other…, while it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picker {
    pub key: &'static str,
    pub label: &'static str,
    pub line: usize,
    pub typing: Option<String>,
}

/// One line of a picker: a value with the devices it matches, or Other…,
/// where the person types a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    Value { sel: String, devices: Vec<String> },
    Typed,
}

/// The kind of device a part of `stage` is.
pub const fn kind_of(stage: Stage) -> Kind {
    match stage {
        Stage::Display => Kind::Display,
        _ => Kind::Input,
    }
}

/// The picker of the key `key` for parts of `stage`: every value the
/// connected devices give for that key, each with the devices it matches,
/// in the order they first come, then Other…. A USB port is a path
/// without its interface, and a name is written with `?` for each space,
/// since a rule's match holds no space.
pub fn values(flow: &Flow, stage: Stage, key: &str) -> Vec<Pick> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let prefix = format!("{key}:");
    for d in flow.devices(kind_of(stage)).iter().filter(|d| d.found) {
        let values: Vec<String> = if key == "name" {
            vec![format!("name:{}", d.name.replace(' ', "?"))]
        } else {
            d.keys
                .iter()
                .filter(|k| k.starts_with(&prefix))
                .map(|k| {
                    if key == "path" {
                        paths::port_of(k)
                    } else {
                        k.clone()
                    }
                })
                .collect()
        };
        for v in values {
            match out.iter_mut().find(|(s, _)| *s == v) {
                Some((_, names)) if !names.contains(&d.name) => names.push(d.name.clone()),
                Some(_) => {}
                None => out.push((v, vec![d.name.clone()])),
            }
        }
    }
    out.into_iter()
        .map(|(sel, devices)| Pick::Value { sel, devices })
        .chain(std::iter::once(Pick::Typed))
        .collect()
}

/// The match a value typed into the picker of `key` stands for: the value
/// as typed when it names a key of its own, else the value under `key`.
pub fn keyed(key: &str, typed: &str) -> String {
    let bare = typed.trim();
    let has_key = vtium_settings::Token::KEYS
        .iter()
        .any(|k| bare.strip_prefix(k).is_some_and(|r| r.starts_with(':')));
    if has_key || bare.is_empty() || bare == "*" {
        bare.to_owned()
    } else {
        format!("{key}:{bare}")
    }
}

/// Checks a match the person typed for a part of `stage`, as vtium.conf's
/// parser checks a rule's match, and gives it back with single spaces, or
/// says in one sentence what is wrong with it, for the picker of `key`.
pub fn check_typed(stage: Stage, key: &str, typed: &str) -> Result<String, String> {
    let sel = typed.split_whitespace().collect::<Vec<_>>().join(" ");
    if sel.is_empty() {
        return Err(words::TYPED_EMPTY.to_owned());
    }
    if sel.contains('#') || sel.contains("->") {
        return Err(words::typed_bad_mark(&sel));
    }
    let kind = match kind_of(stage) {
        Kind::Display => "display",
        Kind::Input => "input",
    };
    let text = format!("version = 1\n[head t]\n[rules]\n{kind} {sel} -> t\n"); // not on screen: vtium.conf that the reader checks the typed value in
    let read = vtium_settings::reading(text.as_bytes());
    // the parser's sentence names a rule, and the person typed a value of
    // the picker's kind, so the refusal names that
    if read.errors.errors.is_empty() {
        Ok(sel)
    } else {
        Err(words::typed_refused(key).to_owned())
    }
}

/// The rows above the picker's first value: the breadcrumb, a blank row
/// and the heading.
pub const TOP: usize = 3;

/// The rows a line of the picker takes: a value's own row and a row for
/// each device it matches, or Other…'s one row.
pub fn height(pick: &Pick) -> usize {
    match pick {
        Pick::Value { devices, .. } => devices.len().saturating_add(1),
        Pick::Typed => 1,
    }
}

/// The row below [`TOP`] where each line of `list` starts, counted over
/// the whole list.
pub fn starts(list: &[Pick]) -> Vec<usize> {
    let mut at = 0usize;
    list.iter()
        .map(|p| {
            let start = at;
            at = at.saturating_add(height(p));
            start
        })
        .collect()
}

/// The first row of the list the picker shows in a viewer `rows` rows
/// tall with the cursor on `line`: the window scrolls just enough to show
/// the cursor's value with its devices, and where they do not all fit,
/// the value at the window's top.
pub fn first_shown(list: &[Pick], line: usize, rows: usize) -> usize {
    let room = rows.saturating_sub(TOP).max(1);
    let start = starts(list).get(line).copied().unwrap_or(0);
    let end = start.saturating_add(list.get(line).map_or(1, height));
    end.saturating_sub(room).min(start)
}

/// The line of `list` whose rows hold the row `row` below [`TOP`] of a
/// viewer `rows` rows tall with the cursor on `line`, so a click on a
/// device's row reaches its value.
pub fn line_at(list: &[Pick], line: usize, rows: usize, row: usize) -> Option<usize> {
    let at = first_shown(list, line, rows).saturating_add(row);
    starts(list)
        .iter()
        .zip(list)
        .position(|(start, p)| at >= *start && at < start.saturating_add(height(p)))
}

/// Draws the picker `p` for parts of `stage` into `area`: the heading,
/// each value with the devices it matches on rows of their own under it,
/// and Other… last, or the value being typed there.
pub fn draw(flow: &Flow, stage: Stage, p: &Picker, buf: &mut Buffer, area: Rect, color: bool) {
    let list = values(flow, stage, p.key);
    let width = usize::from(area.width);
    let rows = usize::from(area.height);
    let mut s = Sheet::new(buf, area, color);
    s.crumb(stage.name());
    let x = s.put_bold(1, 2, &p.label.to_uppercase(), Role::Heading);
    let about = words::picker_about(p.key);
    s.put(
        x.saturating_add(3),
        2,
        &fit(about, width.saturating_sub(x).saturating_sub(4)),
        Role::Dim,
    );
    let words_w = list
        .iter()
        .map(|v| match v {
            Pick::Value { sel, .. } => cells(sel),
            Pick::Typed => cells(words::OTHER),
        })
        .max()
        .unwrap_or(0)
        .min(width / 2);
    let first = first_shown(&list, p.line, rows);
    let dx = 5usize.saturating_add(words_w).saturating_add(3);
    for (i, (v, start)) in list.iter().zip(starts(&list)).enumerate() {
        let cursor = i == p.line;
        let role = if cursor {
            Role::RowHighlight
        } else {
            Role::Row
        };
        let dim = if cursor {
            Role::RowHighlight
        } else {
            Role::Dim
        };
        let place = |row: usize| {
            row.checked_sub(first)
                .map(|r| TOP.saturating_add(r))
                .filter(|y| *y < rows)
        };
        match v {
            Pick::Value { sel, devices } => {
                if let Some(y) = place(start) {
                    if cursor {
                        s.highlight(y);
                    }
                    s.put(3, y, "○", dim);
                    s.put(5, y, &fit(sel, width.saturating_sub(6)), role);
                }
                // each device the value matches, on a row of its own
                // under the value
                for (j, name) in devices.iter().enumerate() {
                    if let Some(y) = place(start.saturating_add(1).saturating_add(j)) {
                        s.put(7, y, &fit(name, width.saturating_sub(8)), Role::Dim);
                    }
                }
            }
            Pick::Typed => {
                let Some(y) = place(start) else { continue };
                if cursor {
                    s.highlight(y);
                }
                s.put(3, y, "○", dim);
                s.put(5, y, &fit(words::OTHER, words_w), role);
                let (about, about_role) = match &p.typing {
                    Some(t) => (
                        super::entry(t, width.saturating_sub(words_w).saturating_sub(9)),
                        role,
                    ),
                    None => (words::TYPE_A_VALUE.to_owned(), dim),
                };
                s.put(
                    dx,
                    y,
                    &fit(&about, width.saturating_sub(dx).saturating_sub(1)),
                    about_role,
                );
            }
        }
    }
    if list.len() == 1 && rows > TOP.saturating_add(2) {
        s.put(3, TOP.saturating_add(2), words::NO_VALUES, Role::Dim);
    }
}
