//! The live console's sheet over the viewer: the question before a system
//! font is installed, which shows the exact command before it runs. The
//! view draws it after the open tab and before an open menu. Each line is
//! cut to the sheet's width, and the command runs on over as many lines as
//! it needs. Use's question needs no sheet: it takes the message row, so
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

/// Draws the sheet that `app` has open, if any, inside `viewer`, above its
/// last row, which holds the message or the question.
pub fn draw(app: &App, buf: &mut Buffer, viewer: Rect, color: bool) {
    let within = Rect {
        height: viewer.height.saturating_sub(1),
        ..viewer
    };
    let w = within.width.saturating_sub(4).min(WIDEST);
    // inside the borders, a cell in from each side
    let inner = usize::from(w.saturating_sub(4)).max(1);
    let asking = app
        .nav()
        .question()
        .is_some_and(|q| q.then.row == super::INSTALL_FONT);
    if let (true, Some(readied)) = (asking, &app.live().font) {
        let mut lines = Vec::new();
        // the copies fill what the viewer leaves beside the sheet's other
        // lines, and the rest are counted
        let room = usize::from(within.height).saturating_sub(6).max(1);
        let shown = if readied.fonts.len() > room {
            room.saturating_sub(1)
        } else {
            room
        };
        for ready in readied.fonts.iter().take(shown) {
            lines.extend(wrapped(&words::system_font_copy(ready), inner, Role::Row));
        }
        let more = readied.fonts.len().saturating_sub(shown);
        if more > 0 {
            lines.extend(wrapped(&words::system_font_more(more), inner, Role::Row));
        }
        lines.push((String::new(), Role::Row));
        let copies = readied
            .fonts
            .iter()
            .filter(|r| r.placement != vtium_config_core::apply::Placement::Identical)
            .count();
        lines.extend(wrapped(&words::system_font_save(copies), inner, Role::Dim));
        let area = sheet::centered(within, w, rows(&lines).min(within.height));
        show(buf, area, words::SYSTEM_FONT_TITLE, &lines, color);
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
