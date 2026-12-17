//! The list box as it is drawn: a box of light lines, a choice on each
//! row inside, `●` before the line's choice now and `○` before the rest,
//! and the highlighted row in reverse video. The rows a choice shows under
//! itself are grey and indented past its text. Where choices are hidden
//! above the rows shown, the top border says how many, as `↑ 12 more`,
//! and the foot says how many are below, as `↓ 3 more`. Where the box
//! scrolls, the foot ends with `[Ctrl+F] Search`, which a click opens. Without color the marks, the counts and the reverse video say
//! all of it. The rows the box sits on are blank from edge to edge, so no
//! part of a word or a label beneath the box shows beside it.
//!
//! References:
//! - The UI spec's every-screen.md, rule 17: a box over a screen covers
//!   each line it sits on from edge to edge.
//! - ADR-1206 D8: the list box draws in the place the tab gives it, and
//!   returns the places of its rows.
//! - ADR-1403 D11, "The list box": the foot's offer of the search where
//!   the line's choices are many; its note of 2026-12-02 names Ctrl+F.
//! - ADR-1206 D10: each mark a color would carry is a word or an
//!   attribute.

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;

use super::{AROUND, ListBox, Places, UNDER_INDENT};
use crate::canvas;
use crate::color::Style;
use crate::roles::Role;
use crate::tab::Choices;
use crate::words;

/// The foot's offer of the search, which a click on it opens.
const SEARCH: &str = words::FOOT_SEARCH;

/// Where the foot's `[Ctrl+F] Search` sits in a box drawn in `rect`: at the
/// right of the bottom border, before a rule cell and the corner. `None`
/// where the box is too narrow to hold it.
pub(super) fn search_place(rect: Rect) -> Option<Rect> {
    let width = u16::try_from(SEARCH.len()).ok()?;
    let inner = rect.width.saturating_sub(2);
    (width.saturating_add(1) < inner && rect.height >= 2).then(|| {
        Rect::new(
            rect.right().saturating_sub(width.saturating_add(2)),
            rect.bottom().saturating_sub(1),
            width,
            1,
        )
    })
}

/// The cells inside the border that the foot of a box with `count`
/// choices needs for the most it can count and its `[Ctrl+F] Search`.
pub(super) fn foot_cells(count: usize) -> usize {
    canvas::cells(&format!(" {} ", words::more_below(count)))
        .saturating_add(SEARCH.len())
        .saturating_add(2)
}

impl ListBox {
    /// Draws the box in `rect` and returns the place of each of its parts.
    /// `color` is whether the TUI draws color ([`crate::color::enabled`]).
    pub fn draw<C>(
        &self,
        choices: &dyn Choices<C>,
        buf: &mut Buffer,
        rect: Rect,
        color: bool,
    ) -> Places {
        let places = self.places(choices, rect);
        let lines = self.lines(choices, rect);
        let rect = rect.intersection(buf.area);
        if rect.width < 2 || rect.height < 2 {
            return places;
        }
        let row = Role::Row.style(color);
        let highlight = Role::RowHighlight.style(color);
        let grey = Role::Dim.style(color);
        let inner = usize::from(rect.width.saturating_sub(2));
        crate::frame::cover(buf, rect);
        for y in rect.top()..rect.bottom() {
            for x in rect.left()..rect.right() {
                if let Some(cell) = buf.cell_mut((x, y)) {
                    cell.set_style(row.cell());
                }
            }
        }
        let first = self.settled(choices, rect);
        let heads = lines.iter().filter(|l| l.under.is_none()).count();
        let below = self
            .showable(choices)
            .saturating_sub(first.saturating_add(heads));
        let above = (first > 0).then(|| words::more_above(first));
        let below = (below > 0).then(|| words::more_below(below));
        let top = border('┌', '┐', inner, above.as_deref(), None);
        put(buf, rect.x, rect.y, &top, row);
        let search = places.search.is_some().then_some(SEARCH);
        let bottom = border('└', '┘', inner, below.as_deref(), search);
        put(buf, rect.x, rect.bottom().saturating_sub(1), &bottom, row);
        for y in rect.top().saturating_add(1)..rect.bottom().saturating_sub(1) {
            put(buf, rect.x, y, "│", row);
            put(buf, rect.right().saturating_sub(1), y, "│", row);
        }
        let current = choices.current();
        for line in &lines {
            let (text, style) = match line.under {
                Some(u) => {
                    let under = choices.under(line.choice);
                    let text = under.get(u).map_or("", |t| t.as_ref());
                    let indent = " ".repeat(AROUND.saturating_sub(1).saturating_add(UNDER_INDENT));
                    let room = inner.saturating_sub(AROUND).saturating_sub(UNDER_INDENT);
                    (format!("{indent}{}", canvas::fit(text, room)), grey)
                }
                None => {
                    let mark = if current == Some(line.choice) {
                        '●'
                    } else {
                        '○'
                    };
                    let text =
                        canvas::fit(&choices.text(line.choice), inner.saturating_sub(AROUND));
                    let style = if line.choice == self.highlight {
                        highlight
                    } else {
                        row
                    };
                    (format!(" {mark} {text}"), style)
                }
            };
            let text = format!("{text:<inner$}");
            put(buf, line.rect.x, line.rect.y, &text, style);
        }
        places
    }
}

/// A border `inner` cells wide between its corners, with `left` near its
/// left end and `right` near its right end, each where it fits.
fn border(start: char, end: char, inner: usize, left: Option<&str>, right: Option<&str>) -> String {
    let piece = |t: &str| format!(" {t} ");
    let left = left.map(piece).filter(|l| canvas::cells(l) < inner);
    let right = right.filter(|r| canvas::cells(r).saturating_add(1) < inner);
    let used = left.as_deref().map_or(0, canvas::cells)
        + right.map_or(0, |r| canvas::cells(r).saturating_add(1));
    let left = if used > inner { None } else { left };
    let used = left.as_deref().map_or(0, canvas::cells)
        + right.map_or(0, |r| canvas::cells(r).saturating_add(1));
    let mut out = String::new();
    out.push(start);
    out.push_str(left.as_deref().unwrap_or(""));
    out.push_str(&"─".repeat(inner.saturating_sub(used)));
    if let Some(r) = right {
        out.push_str(r);
        out.push('─');
    }
    out.push(end);
    out
}

/// Writes `text` at `x`, `y` in `style`, at most to the buffer's right
/// edge.
fn put(buf: &mut Buffer, x: u16, y: u16, text: &str, style: Style) {
    let room = usize::from(buf.area.right().saturating_sub(x));
    buf.set_stringn(x, y, text, room, style.cell());
}
