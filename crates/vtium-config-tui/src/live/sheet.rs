//! The live console's sheet over the viewer: the question before a system
//! font is installed, which shows the exact command before it runs. The
//! view lays it out before it draws the open tab, so the sheet starts
//! under the lines of a tab that ends above the viewer's foot, such as a
//! font's detail, and covers none of them. It draws the sheet after the
//! tab and before an open menu. Each line is cut to the sheet's width, and
//! the command runs on over as many lines as it needs. Use's question needs no sheet: it takes the message row, so
//! the console's whole screen stays in sight.
//!
//! References:
//! - ADR-1205 D5: the question before a font of the person's own is
//!   installed shows the exact command first.
//! - ADR-1201 D4, its note of 2026-11-29: Use asks on the message row.

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use vtium_config_widgets::menu::sheet;
use vtium_config_widgets::roles::Role;

use super::words;
use crate::app::App;

/// The widest the question before a system font is drawn.
const WIDEST: u16 = 94;

/// The sheet `app` has open, laid out for a viewer: its lines, each in its
/// role, and its width.
pub struct Open {
    lines: Vec<(String, Role)>,
    width: u16,
}

/// The sheet that `app` has open in `viewer`, if any: the question before
/// a system font is installed, once the machine has readied the fonts.
pub fn open(app: &App, viewer: Rect) -> Option<Open> {
    let within = above_message(viewer);
    let width = within.width.saturating_sub(4).min(WIDEST);
    // inside the borders, a cell in from each side
    let inner = usize::from(width.saturating_sub(4)).max(1);
    let asking = app
        .nav()
        .question()
        .is_some_and(|q| q.then.row == super::INSTALL_FONT);
    let readied = app.live().font.as_ref().filter(|_| asking)?;
    let copies = readied
        .fonts
        .iter()
        .filter(|r| r.placement != vtium_config_core::apply::Placement::Identical)
        .count();
    let save = wrapped(&words::system_font_save(copies), inner, Role::Dim);
    // the copies fill the rows the viewer leaves inside the borders, less
    // a blank and the last line, each copy by the lines it wraps to; the
    // copies with no room are counted on a line of their own
    let room = usize::from(within.height)
        .saturating_sub(3)
        .saturating_sub(save.len());
    let each: Vec<Vec<(String, Role)>> = readied
        .fonts
        .iter()
        .map(|ready| wrapped(&words::system_font_copy(ready), inner, Role::Row))
        .collect();
    let all: usize = each.iter().map(Vec::len).sum();
    let mut lines = Vec::new();
    let mut shown = 0usize;
    let budget = if all <= room {
        room
    } else {
        room.saturating_sub(1)
    };
    for copy in &each {
        if lines.len().saturating_add(copy.len()) > budget {
            break;
        }
        lines.extend(copy.iter().cloned());
        shown = shown.saturating_add(1);
    }
    let more = readied.fonts.len().saturating_sub(shown);
    if more > 0 {
        lines.extend(wrapped(&words::system_font_more(more), inner, Role::Row));
    }
    lines.push((String::new(), Role::Row));
    lines.extend(save);
    Some(Open { lines, width })
}

impl Open {
    /// Where the tab is drawn in `viewer` and where the sheet goes, for a
    /// tab whose lines take `taken` rows from the viewer's top, or fill it
    /// where `taken` is `None`. The sheet starts a blank row under the
    /// tab's lines, so it covers none of them. Where the viewer has no
    /// room for both, the sheet ends above the message row, and the tab is
    /// drawn in the rows above it and a blank, where it cuts its lines.
    /// Over a tab that fills the viewer, the sheet sits in its middle.
    pub fn place(&self, viewer: Rect, taken: Option<u16>) -> (Rect, Rect) {
        let within = above_message(viewer);
        let middle = sheet::centered(within, self.width, rows(&self.lines));
        let Some(taken) = taken else {
            return (viewer, middle);
        };
        let room = within
            .height
            .saturating_sub(middle.height)
            .saturating_sub(1);
        let tab = if taken <= room {
            viewer
        } else {
            Rect {
                height: room,
                ..viewer
            }
        };
        let y = within.y.saturating_add(taken.min(room)).saturating_add(1);
        (tab, Rect { y, ..middle })
    }

    /// Draws the sheet in `area`.
    pub fn draw(&self, buf: &mut Buffer, area: Rect, color: bool) {
        show(buf, area, words::SYSTEM_FONT_TITLE, &self.lines, color);
    }
}

/// `viewer` without its last row, which holds the message or the
/// question.
fn above_message(viewer: Rect) -> Rect {
    Rect {
        height: viewer.height.saturating_sub(1),
        ..viewer
    }
}

/// The height of a sheet holding `lines`, its borders included.
fn rows(lines: &[(String, Role)]) -> u16 {
    u16::try_from(lines.len())
        .unwrap_or(u16::MAX)
        .saturating_add(2)
}

/// `text` broken between words into lines of at most `width` characters,
/// each in `role`. A word longer than a line is cut where the line ends.
fn wrapped(text: &str, width: usize, role: Role) -> Vec<(String, Role)> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split(' ') {
        let fits = line.chars().count() + 1 + word.chars().count() <= width;
        if !line.is_empty() && !fits {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() || lines.is_empty() {
        lines.push(line);
    }
    lines.into_iter().map(|l| (l, role)).collect()
}

/// A sheet titled `title` in `area`, holding `lines`, each in its role.
fn show(buf: &mut Buffer, area: Rect, title: &str, lines: &[(String, Role)], color: bool) {
    let frame = sheet::layout(area, title, false);
    frame.draw(buf, color);
    let inner = frame.inner();
    for (i, (line, role)) in lines.iter().enumerate() {
        let Some(y) = u16::try_from(i).ok().and_then(|i| inner.y.checked_add(i)) else {
            break;
        };
        if y >= inner.bottom() {
            break;
        }
        buf.set_stringn(
            inner.x,
            y,
            line,
            usize::from(inner.width),
            role.style(color).cell(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sheet of four lines, six rows with its borders, sixty cells wide.
    fn four_lines() -> Open {
        Open {
            lines: vec![(String::new(), Role::Row); 4],
            width: 60,
        }
    }

    /// A viewer of 21 rows, the last the message row, leaves 20 above it.
    const VIEWER: Rect = Rect::new(0, 2, 80, 21);

    #[test]
    fn the_sheet_starts_a_blank_row_under_a_tab_s_lines_where_both_fit() {
        let (tab, sheet) = four_lines().place(VIEWER, Some(13));
        assert_eq!(tab, VIEWER);
        assert_eq!(sheet, Rect::new(10, 2 + 13 + 1, 60, 6));
    }

    #[test]
    fn a_tab_too_tall_for_both_is_drawn_above_the_sheet_at_the_viewer_s_foot() {
        let (tab, sheet) = four_lines().place(VIEWER, Some(14));
        // 20 rows above the message: 13 for the tab, a blank, 6 for the sheet
        assert_eq!(tab, Rect::new(0, 2, 80, 13));
        assert_eq!(sheet, Rect::new(10, 2 + 14, 60, 6));
        assert_eq!(sheet.bottom(), VIEWER.bottom() - 1);
    }

    #[test]
    fn over_a_tab_that_fills_the_viewer_the_sheet_sits_in_its_middle() {
        let (tab, sheet) = four_lines().place(VIEWER, None);
        assert_eq!(tab, VIEWER);
        assert_eq!(sheet, Rect::new(10, 2 + 7, 60, 6));
    }
}
