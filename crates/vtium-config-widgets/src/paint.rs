//! Shared drawing operations and the console styles for widgets.
//! The application frame passes the styles of its own elements to the
//! same painter. It can lay out a row before it knows whether to use color.
//!
//! References:
//! - ADR-1206 D4: the named styles and their monochrome attributes.

pub(crate) mod words;

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::text::Span;

use crate::canvas::printable;
use crate::color::{Color, Style};

pub(crate) const MENU: Style = Style::PLAIN;
pub(crate) const MENU_HIGHLIGHT: Style = MENU.reversed();
pub(crate) const MENU_GREYED: Style = Style::text(Color::Grey);
pub(crate) const LETTER: Style = Style {
    bold: true,
    underline: true,
    ..Style::PLAIN
};
pub(crate) const ROW: Style = Style::PLAIN;
pub(crate) const ROW_HIGHLIGHT: Style = ROW.reversed();
pub(crate) const DIM: Style = Style::text(Color::Grey);
pub(crate) const SEARCH: Style = Style::PLAIN;
pub(crate) const SEARCH_HELP: Style = Style::text(Color::Grey);
pub(crate) const HEADING: Style = Style {
    bold: true,
    ..Style::text(Color::BrightWhite)
};

/// A span at a fixed position with its style already resolved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Run {
    pub x: u16,
    y: u16,
    pub text: String,
    style: Style,
}

impl Run {
    pub(crate) fn new(x: u16, y: u16, text: impl Into<String>, style: Style) -> Run {
        Run {
            x,
            y,
            text: text.into(),
            style,
        }
    }

    /// The cells the run takes.
    pub(crate) fn width(&self) -> u16 {
        width(&self.text)
    }

    /// The run's place on its row.
    pub(crate) fn rect(&self) -> Rect {
        Rect::new(self.x, self.y, self.width(), 1)
    }
}

/// `text` at `x` in the style `base`, with the first character that matches
/// `letter`, in either case, bold and underlined.
pub(crate) fn lettered(x: u16, y: u16, text: &str, letter: char, base: Style) -> Vec<Run> {
    let at = text
        .char_indices()
        .find(|(_, c)| c.to_lowercase().eq(letter.to_lowercase()));
    let Some((i, c)) = at else {
        return vec![Run::new(x, y, text, base)];
    };
    let (before, rest) = text.split_at(i);
    let after = rest.get(c.len_utf8()..).unwrap_or("");
    let lx = x.saturating_add(width(before));
    let ax = lx.saturating_add(width(c.encode_utf8(&mut [0; 4])));
    let mut out = Vec::new();
    if !before.is_empty() {
        out.push(Run::new(x, y, before, base));
    }
    out.push(Run::new(lx, y, c.to_string(), overlay(base, LETTER)));
    if !after.is_empty() {
        out.push(Run::new(ax, y, after, base));
    }
    out
}

/// Keep the base attributes and take the top style's colors where supplied.
pub(crate) fn overlay(base: Style, top: Style) -> Style {
    Style {
        fg: top.fg.or(base.fg),
        bg: top.bg.or(base.bg),
        bold: base.bold || top.bold,
        underline: base.underline || top.underline,
        reverse: base.reverse || top.reverse,
        ..base
    }
}

/// Writes each run into `buf`, cut at the buffer's edge, so a run never
/// reaches past the screen.
pub(crate) fn paint(buf: &mut Buffer, runs: &[Run], color: bool) {
    let area = buf.area;
    for run in runs {
        if run.y < area.y || run.y >= area.bottom() || run.x < area.x || run.x >= area.right() {
            continue;
        }
        buf.set_stringn(
            run.x,
            run.y,
            &run.text,
            usize::from(area.right().saturating_sub(run.x)),
            run.style.with_color(color).cell(),
        );
    }
}

/// Blanks every cell of `area` that lies in `buf`, as ratatui-widgets'
/// `Clear` does under a popup, so nothing of what was drawn before shows
/// through.
pub(crate) fn clear(buf: &mut Buffer, area: Rect) {
    let area = area.intersection(buf.area);
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if let Some(cell) = buf.cell_mut((x, y)) {
                cell.reset();
            }
        }
    }
}

/// Blanks each row that the box `area` sits on, from the screen's left
/// edge to its right, so that no part of a word or a column's label
/// beneath the box shows beside it.
///
/// References:
/// - The UI spec's every-screen.md, rule 17: a box over a screen covers each line it
///   sits on from edge to edge.
pub(crate) fn cover(buf: &mut Buffer, area: Rect) {
    let rows = Rect::new(buf.area.x, area.y, buf.area.width, area.height);
    clear(buf, rows);
}

/// The cells `text` takes, as ratatui measures it when it fills the
/// buffer, so a place covers the cells its text was written to.
pub(crate) fn width(text: &str) -> u16 {
    u16::try_from(Span::raw(printable(text)).width()).unwrap_or(u16::MAX)
}

/// `text` with its control characters shown as `?`, in at most `n`
/// cells, cut at its end with `…`.
pub(crate) fn cut(text: &str, n: u16) -> String {
    let text = printable(text);
    if width(&text) <= n {
        return text;
    }
    let mut out = String::new();
    let mut used = 0u16;
    for c in text.chars() {
        let w = width(c.encode_utf8(&mut [0; 4]));
        if used.saturating_add(w).saturating_add(1) > n {
            break;
        }
        out.push(c);
        used = used.saturating_add(w);
    }
    if n > 0 {
        out.push('…');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_text_is_cut_with_an_ellipsis_in_its_cells() {
        assert_eq!(cut("padnoir", 10), "padnoir");
        assert_eq!(cut("padnoir", 5), "padn…");
        assert_eq!(width(&cut("名前の長い設定", 6)), 5);
        assert_eq!(cut("a\u{7}b", 5), "a?b");
        assert_eq!(cut("abc", 0), "");
    }

    #[test]
    fn a_letter_lies_over_a_highlight_and_keeps_both() {
        let runs = lettered(0, 0, "File", 'f', MENU_HIGHLIGHT);
        let s = runs
            .first()
            .map(|r| r.style.with_color(false))
            .unwrap_or(Style::PLAIN);
        assert!(s.reverse && s.bold && s.underline);
        let s = overlay(MENU_HIGHLIGHT, MENU_GREYED);
        assert_eq!(s.fg, MENU_GREYED.fg);
        assert!(s.reverse);
        assert_eq!(s.with_color(false).fg, None);
    }

    #[test]
    fn painting_never_reaches_past_the_buffer() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 4, 1));
        paint(
            &mut buf,
            &[
                Run::new(2, 0, "abcdef", Style::PLAIN),
                Run::new(9, 0, "x", Style::PLAIN),
                Run::new(0, 3, "y", Style::PLAIN),
            ],
            true,
        );
        let row: String = (0..4)
            .map(|x| buf.cell((x, 0)).map_or("", |c| c.symbol()).to_owned())
            .collect();
        assert_eq!(row, "  ab");
    }
}
