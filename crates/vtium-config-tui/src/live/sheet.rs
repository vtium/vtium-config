//! The live console's two sheets over the viewer: the trial's countdown,
//! which stays small so the preview stays in sight, and the question
//! before a system font is installed, which shows the exact command
//! before it runs. The view draws them after the open tab and before an
//! open menu. Each line is cut to the sheet's width, and the command runs
//! on over as many lines as it needs.
//!
//! The countdown's sheet is as wide as its longer line, at the viewer's
//! right edge above the message row, so its two lines stay whole from
//! 80×25 up and the rest of the screen stays in sight. Its width is
//! counted at the countdown's first second, so the sheet keeps its place
//! while the seconds count down. Before the countdown starts, the same
//! sheet says that vtium-config asks the console to try the font, in
//! lines no longer than the countdown's.
//!
//! References:
//! - ADR-1201 D4, "The live trial, on a key": the countdown.
//! - ADR-1205 D5: the question before a font of the person's own is
//!   installed shows the exact command first.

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
    if let Some(t) = &app.live().trial {
        // the countdown starts once the console's answer shows the trial
        // runs, and until then the sheet says vtium-config asks
        let line = if t.answered {
            words::countdown(&t.what, t.left)
        } else {
            words::asking(&t.what)
        };
        let more = line.more.unwrap_or_default();
        let w = countdown_width(&t.what, within.width);
        let inner = usize::from(w.saturating_sub(4)).max(1);
        let mut lines = wrapped(&line.line, inner, Role::Heading);
        lines.extend(wrapped(&more, inner, Role::Dim));
        // at the viewer's right edge, above the message row, so the
        // preview stays in sight
        let h = rows(&lines).min(within.height);
        let area = Rect::new(
            within.right().saturating_sub(w),
            within.bottom().saturating_sub(h),
            w,
            h,
        );
        show(buf, area, words::TRIAL_TITLE, &lines, color);
        return;
    }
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

/// The width of the countdown's sheet for a trial of `what`, at most
/// `most`: its longer line and the borders, with the line counted at the
/// countdown's first second, so the sheet keeps its width while the
/// seconds count down.
fn countdown_width(what: &str, most: u16) -> u16 {
    let first = words::countdown(what, super::trial::TICKS);
    let longest = first
        .line
        .chars()
        .count()
        .max(first.more.unwrap_or_default().chars().count());
    u16::try_from(longest.saturating_add(4))
        .unwrap_or(u16::MAX)
        .min(most)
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

    /// A trial of a long name is as wide as its first second's line, and
    /// no wider than the viewer.
    #[test]
    fn the_countdown_s_width_is_its_first_second_s() {
        // "Trying My-Look-For-The-Big-Displays (cullet-mono) on this
        // console: 10 s left." is 77 characters, and the borders take 4
        let what = "My-Look-For-The-Big-Displays (cullet-mono)";
        assert_eq!(countdown_width(what, 100), 81);
        assert_eq!(countdown_width(what, 80), 80);
        // a short name takes the width of the line under it, "[k] keeps
        // it for this session; any other key, or the end, puts it back.",
        // 71 characters
        assert_eq!(countdown_width("big (proof)", 100), 75);
    }
}
