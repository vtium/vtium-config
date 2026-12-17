//! The color scheme editor's screen, over the viewer: the title with the
//! scheme's mark, the sixteen colors in two columns, 0 to 7 at the left
//! and 8 to 15 at the right, then the foreground beside the background
//! and the cursor beside the selection. Each color shows its label, its
//! swatch and its value as `#rrggbb`. The text is the same without
//! color: under `NO_COLOR` or on a monochrome console the swatch is a
//! plain block, and on a terminal of sixteen colors it shows its color
//! only roughly, so the value beside it is what tells the colors apart
//! there. A line under the colors says
//! what the console draws for a highlighted color the scheme leaves
//! unset. The list box opens under the title, beside the highlighted
//! color's label, and a color being typed shows in its place, with the
//! cursor after it. F1's text
//! gives every color in words.
//!
//! The grid fits the 80×25 minimum: its widest row is under 70 columns,
//! and its rows end above the action bar.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet's notes on color schemes: the editor's colors, each with its swatch.
//! - ADR-1206 D10: 80×25, `NO_COLOR` and a monochrome console.
//! - crates/AGENTS.md, "Strings on screen", rule 7: one line where a paragraph was.

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Position, Rect};
use ratatui_core::style::{Color as Cell, Style};
use ratatui_core::terminal::Frame;
use vtium_config_core::ui::Shared;
use vtium_config_widgets::canvas;
use vtium_config_widgets::list_box::Places;
use vtium_config_widgets::roles::Role;
use vtium_config_widgets::tab::Choices;
use vtium_term::Palette;

use super::editor::{self, Editor, OTHERS, Open, Pick, Picks, ROWS, SWATCH, Slot};
use super::words;
use crate::draw::put;
use crate::{resources, view};

/// The columns of a color's label: the widest, ` 9 bright magenta`, and a
/// blank.
const LABEL: usize = 18;

/// The columns of one color in the grid: its label, its swatch and its
/// value.
const CELL: usize = 30;

/// The columns between the two columns' left edges.
const STEP: u16 = 33;

/// The grid's first row, under the title, a blank row and the heading.
const GRID_AT: u16 = 3;

/// The row of the grid where the colors past the sixteen start, after a
/// blank row.
const OTHERS_AT: u16 = GRID_AT + 9;

/// The row of the line under the colors.
const NOTE_AT: u16 = OTHERS_AT + 3;

/// Where the color at `row` and `column` of the grid starts, in the
/// viewer `area`.
pub fn cell_at(area: Rect, row: usize, column: usize) -> Position {
    let r = view::inset(area);
    let x =
        r.x.saturating_add(1)
            .saturating_add(if column > 0 { STEP } else { 0 });
    let row = u16::try_from(row).unwrap_or(u16::MAX);
    let y = if row < 8 {
        r.y.saturating_add(GRID_AT).saturating_add(row)
    } else {
        r.y.saturating_add(OTHERS_AT)
            .saturating_add(row.saturating_sub(8))
    };
    Position::new(x, y)
}

/// The list box's place: under the title, so that the twenty choices fit
/// at 100×30 and scroll by only a few at 80×25, with its border one column
/// before the highlighted color's value, so the colors' labels stay in
/// sight at its left.
pub fn list_rect(ed: &Editor, choices: &Picks, area: Rect) -> Rect {
    let Some(list) = ed.list() else {
        return Rect::default();
    };
    let at = cell_at(area, ed.row, ed.column);
    let x =
        at.x.saturating_add(u16::try_from(LABEL).unwrap_or(0))
            .saturating_sub(1);
    list.place(choices, area, view::inset(area).y, x)
}

/// The list box's parts, while it is open, for clicks and the bar.
pub fn places(ed: &Editor, shared: &Shared, area: Rect) -> Option<Places> {
    let list = ed.list()?;
    let choices = editor::picks(ed, shared)?;
    Some(list.places(&choices, list_rect(ed, &choices, area)))
}

/// The style of a swatch of `rgb`.
fn swatch(rgb: vtium_term::Rgb) -> Style {
    Style::default().fg(Cell::Rgb(rgb.r, rgb.g, rgb.b))
}

/// Draws the editor in `area`, the viewer.
pub fn draw(ed: &Editor, shared: &Shared, frame: &mut Frame<'_>, area: Rect, color: bool) {
    let buf = frame.buffer_mut();
    let r = view::inset(area);
    let mark = super::by_name(shared, &ed.name)
        .and_then(|s| super::mark(shared, &s))
        .unwrap_or("");
    view::title(buf, r, &words::title(&ed.name), mark, color);
    let warn = Role::Warning.style(color).cell();
    let p = match editor::colors(shared, &ed.name) {
        Some(Ok(p)) => p,
        Some(Err(why)) => {
            let text = crate::words::does_not_read_why(&why);
            put(buf, r.x, r.y.saturating_add(2), &text, warn, r);
            return;
        }
        None => {
            let text = words::scheme_gone(&ed.name);
            put(buf, r.x, r.y.saturating_add(2), &text, warn, r);
            return;
        }
    };
    let heading = Role::Heading.style(color).cell();
    put(
        buf,
        r.x.saturating_add(1),
        r.y.saturating_add(GRID_AT).saturating_sub(1),
        words::SIXTEEN,
        heading,
        r,
    );
    let mut cursor = None;
    for row in 0..ROWS {
        for column in 0..2 {
            let Some(slot) = super::editor::at(row, column) else {
                continue;
            };
            let lit = row == ed.row && column == ed.column;
            let typed = match (&ed.open, lit) {
                (Open::Typing(text), true) => Some(text.as_str()),
                _ => None,
            };
            let at = cell_at(area, row, column);
            let end = one(buf, at, slot, &p, lit, typed, r, color);
            if typed.is_some() {
                cursor = Some(Position::new(end, at.y));
            }
        }
    }
    let note = match ed.slot() {
        Slot::Cursor if ed.slot().of(&p).is_none() => Some(words::CURSOR_NOT_SET),
        Slot::Selection if ed.slot().of(&p).is_none() => Some(words::SELECTION_NOT_SET),
        _ => None,
    };
    if let Some(note) = note {
        put(
            buf,
            r.x.saturating_add(1),
            r.y.saturating_add(NOTE_AT),
            note,
            Role::Dim.style(color).cell(),
            r,
        );
    }
    if let (Some(list), Some(choices)) = (ed.list(), editor::picks(ed, shared)) {
        let rect = list_rect(ed, &choices, area);
        let drawn = list.draw(&choices, buf, rect, color);
        if color {
            swatches(buf, &choices, &drawn);
        }
    }
    if let Some(at) = cursor {
        frame.set_cursor_position(at);
    }
}

/// One color of the grid at `at`: its label, its swatch, in its color
/// where color is on, and its value, or the text being typed in its
/// place. The whole
/// cell is in reverse video while it is highlighted. Returns the column
/// after the value.
#[allow(clippy::too_many_arguments)]
fn one(
    buf: &mut Buffer,
    at: Position,
    slot: Slot,
    p: &Palette,
    lit: bool,
    typed: Option<&str>,
    r: Rect,
    color: bool,
) -> u16 {
    let plain = if lit {
        Role::RowHighlight.style(color).cell()
    } else {
        Role::Row.style(color).cell()
    };
    put(buf, at.x, at.y, &" ".repeat(CELL), plain, r);
    let x = put(
        buf,
        at.x,
        at.y,
        &format!("{:<LABEL$}", slot.label()),
        plain,
        r,
    );
    if let Some(text) = typed {
        return put(buf, x, at.y, text, plain, r);
    }
    match slot.of(p) {
        Some(rgb) => {
            let block = if color {
                plain.patch(swatch(rgb))
            } else {
                plain
            };
            let x = put(buf, x, at.y, "██", block, r);
            put(buf, x, at.y, &format!(" {}", resources::hex(rgb)), plain, r)
        }
        None => {
            let dim = if lit {
                plain
            } else {
                Role::Dim.style(color).cell()
            };
            put(buf, x, at.y, words::NOT_SET, dim, r)
        }
    }
}

/// Colors the swatch before each named choice the list box drew.
fn swatches(buf: &mut Buffer, choices: &Picks, drawn: &Places) {
    // the box draws a blank, the mark and a blank before a choice's text
    let skip = 3u16;
    let cells = u16::try_from(canvas::cells(SWATCH.trim_end())).unwrap_or(0);
    for (place, choice) in &drawn.rows {
        let Some(Pick::Named(_, rgb)) = choices.picks.get(*choice) else {
            continue;
        };
        for dx in 0..cells {
            let x = place.x.saturating_add(skip).saturating_add(dx);
            if x < place.right()
                && let Some(cell) = buf.cell_mut((x, place.y))
            {
                cell.set_fg(Cell::Rgb(rgb.r, rgb.g, rgb.b));
            }
        }
    }
}

/// F1's text on the editor: its title, then every color in words, and
/// the choices of the open list box.
pub fn full_text(ed: &Editor, shared: &Shared) -> String {
    let mut out = format!("{}\n\n", words::title(&ed.name));
    match editor::colors(shared, &ed.name) {
        Some(Ok(p)) => {
            out.push_str(&format!("{}\n", words::SIXTEEN));
            for n in 0u8..16 {
                out.push_str(&line(Slot::Color(n), &p));
            }
            out.push('\n');
            for slot in OTHERS.iter().flatten() {
                out.push_str(&line(*slot, &p));
            }
            if ed.list().is_some() {
                let choices = Picks::of(ed.slot(), &p);
                out.push('\n');
                for c in 0..choices.count() {
                    out.push_str(&format!("  {}\n", choices.text(c)));
                }
            }
        }
        Some(Err(why)) => out.push_str(&crate::words::does_not_read_why(&why)),
        None => out.push_str(&words::scheme_gone(&ed.name)),
    }
    out
}

/// One color of F1's text.
fn line(slot: Slot, p: &Palette) -> String {
    let value = slot
        .of(p)
        .map_or_else(|| words::NOT_SET.to_owned(), resources::hex);
    format!("{:<LABEL$}{value}\n", slot.label())
}
