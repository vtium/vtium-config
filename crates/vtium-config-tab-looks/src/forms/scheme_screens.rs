//! The screens of a color scheme's forms. While a name is typed, the list
//! stays at the left, and the right shows what the name makes: the name
//! with the cursor after it, the scheme the colors come from or, for a
//! rename, the lines of vtium.conf that follow the new name, and the
//! colors in the preview's box. The editor's placeholder fills the viewer
//! with the scheme's colors, read-only: the 16 colors in two columns, then
//! the foreground, the background, the cursor and the selection, each with
//! its swatch.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet's note on color schemes: the editor's placeholder shows the colors with their swatches.
//! - crates/AGENTS.md, "Strings on screen", rules 7 and 8: one line where a paragraph was, and every key in brackets.

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Position, Rect};
use ratatui_core::style::{Color as Cell, Style};
use ratatui_core::terminal::Frame;
use vtium_config_core::ui::Shared;
use vtium_config_widgets::canvas;
use vtium_config_widgets::roles::Role;
use vtium_term::{Palette, Rgb, Special};

use super::scheme::{Form, Naming};
use super::words;
use crate::draw::{Panes, put};
use crate::list::{Item, Scheme};
use crate::resources::{self, Row};
use crate::{Looks, schemes, view};

/// The columns of a label on these screens.
const LABEL: usize = 13;

/// Draws `form` in `area`, the viewer.
pub fn draw(tab: &Looks, form: &Form, shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
    match form {
        Form::Naming { act, text } => {
            let cursor = naming(tab, shared, act, text, frame.buffer_mut(), area);
            if let Some(at) = cursor {
                frame.set_cursor_position(at);
            }
        }
        Form::Editing { name } => editing(shared, name, frame.buffer_mut(), area, tab.color),
    }
}

/// The scheme whose colors `act` starts from.
fn source(shared: &Shared, act: &Naming) -> Option<Scheme> {
    match act {
        Naming::New => Some(Scheme::BuiltIn(schemes::default_scheme())),
        Naming::Copy { from, .. } => Some(from.clone()),
        Naming::Rename { old } => schemes::by_name(shared, old),
    }
}

/// The list with the naming pane at its right. Returns where the cursor
/// goes.
fn naming(
    tab: &Looks,
    shared: &Shared,
    act: &Naming,
    text: &str,
    buf: &mut Buffer,
    area: Rect,
) -> Option<Position> {
    let color = tab.color;
    view::list_screen(tab, shared, buf, area);
    let panes = Panes::of(area);
    let right = Rect::new(
        panes.card.x,
        area.y,
        area.right().saturating_sub(panes.card.x),
        area.height,
    );
    let plain = Role::Row.style(color).cell();
    for y in right.top()..right.bottom() {
        put(
            buf,
            right.x,
            y,
            &" ".repeat(usize::from(right.width)),
            plain,
            right,
        );
    }
    let r = panes.card;
    let from = source(shared, act);
    let from_name = from
        .as_ref()
        .map(|s| schemes::name(shared, s))
        .unwrap_or_default();
    let title = match act {
        Naming::New => words::NEW_SCHEME_TITLE.to_owned(),
        Naming::Copy { .. } => words::copy_title(&from_name),
        Naming::Rename { old } => words::rename_title(old),
    };
    view::title(buf, r, &title, "", color);
    let name_y = r.y.saturating_add(2);
    let lit = Role::RowHighlight.style(color).cell();
    put(buf, r.x, name_y, &" ".repeat(usize::from(r.width)), lit, r);
    let line = format!("{:<LABEL$}{text}", words::NAME_LABEL);
    put(buf, r.x, name_y, &line, lit, r);
    let at =
        r.x.saturating_add(u16::try_from(canvas::cells(&line)).unwrap_or(u16::MAX))
            .min(r.right().saturating_sub(1));
    if let Naming::Rename { old } = act {
        let (top, looks) = schemes::naming(shared, old);
        let mut by: Vec<String> = Vec::new();
        if top {
            by.push(crate::words::user(None));
        }
        by.extend(looks);
        put(
            buf,
            r.x,
            name_y.saturating_add(1),
            &format!(
                "{:<LABEL$}{}",
                words::FOLLOW_LABEL,
                crate::words::looks(&by)
            ),
            plain,
            r,
        );
    } else {
        put(
            buf,
            r.x,
            name_y.saturating_add(1),
            &format!("{:<LABEL$}{from_name}", words::FROM_LABEL),
            plain,
            r,
        );
    }
    put(
        buf,
        r.x,
        name_y.saturating_add(4),
        words::NAMING_KEYS,
        Role::Dim.style(color).cell(),
        r,
    );
    if let (Some(s), Some(rect)) = (from, panes.preview) {
        let used = tab.used(shared);
        if let Some(d) = resources::detail(shared, &Item::Scheme(s), &used) {
            view::scheme_box(&d, buf, rect, color);
        }
    }
    Some(Position::new(at, name_y))
}

/// The style of a swatch of `rgb`: its color, or plain without color.
fn swatch_style(rgb: Rgb, color: bool) -> Style {
    if color {
        Style::default().fg(Cell::Rgb(rgb.r, rgb.g, rgb.b))
    } else {
        Role::Row.style(false).cell()
    }
}

/// One labelled color at `x`, `y`: its swatch and value, or that the
/// scheme leaves it unset.
fn one(buf: &mut Buffer, x: u16, y: u16, label: &str, rgb: Option<Rgb>, r: Rect, color: bool) {
    let plain = Role::Row.style(color).cell();
    let at = put(buf, x, y, &format!("{label:<LABEL$}"), plain, r);
    match rgb {
        Some(rgb) => {
            let at = put(buf, at, y, "██", swatch_style(rgb, color), r);
            put(buf, at, y, &format!(" {}", resources::hex(rgb)), plain, r);
        }
        None => {
            put(buf, at, y, words::NOT_SET, Role::Dim.style(color).cell(), r);
        }
    }
}

/// The colors past the sixteen that the placeholder shows, by label.
fn others(p: &Palette) -> [(&'static str, Option<Rgb>); 4] {
    [
        (words::FOREGROUND, Some(p.fg())),
        (words::BACKGROUND, Some(p.bg())),
        (words::CURSOR, p.cursor()),
        (words::SELECTION, p.special(Special::SelectionBg)),
    ]
}

/// The editor's placeholder on the scheme `name`, over the viewer.
fn editing(shared: &Shared, name: &str, buf: &mut Buffer, area: Rect, color: bool) {
    let r = view::inset(area);
    view::title(buf, r, &words::edit_title(name), "", color);
    let colors = schemes::by_name(shared, name).and_then(|s| schemes::colors(shared, &s));
    let p = match colors {
        Some(Ok(p)) => p,
        Some(Err(why)) => {
            let text = crate::words::does_not_read_why(&why);
            put(
                buf,
                r.x,
                r.y.saturating_add(2),
                &text,
                Role::Warning.style(color).cell(),
                r,
            );
            return;
        }
        None => {
            let text = words::scheme_gone(name);
            put(
                buf,
                r.x,
                r.y.saturating_add(2),
                &text,
                Role::Warning.style(color).cell(),
                r,
            );
            return;
        }
    };
    let x = r.x.saturating_add(2);
    put(
        buf,
        x,
        r.y.saturating_add(2),
        words::EDIT_PLANNED,
        Role::Dim.style(color).cell(),
        r,
    );
    let mut y = r.y.saturating_add(4);
    put(
        buf,
        x,
        y,
        words::SIXTEEN,
        Role::Heading.style(color).cell(),
        r,
    );
    for n in 0u8..8 {
        y = y.saturating_add(1);
        let pair = Row::Swatches(vec![
            (n, p.color(n)),
            (n.saturating_add(8), p.color(n.saturating_add(8))),
        ]);
        view::detail_row(&pair, buf, x, y, r, color);
    }
    y = y.saturating_add(1);
    for (label, rgb) in others(&p) {
        y = y.saturating_add(1);
        one(buf, x, y, label, rgb, r, color);
    }
}

/// F1's text on the editor's placeholder: its title and every color in
/// words. Nothing while a name is typed, where F1 does nothing.
pub fn full_text(form: &Form, shared: &Shared) -> Option<String> {
    let Form::Editing { name } = form else {
        return None;
    };
    let mut out = format!("{}\n\n{}\n", words::edit_title(name), words::EDIT_PLANNED);
    let colors = schemes::by_name(shared, name).and_then(|s| schemes::colors(shared, &s));
    match colors {
        Some(Ok(p)) => {
            out.push_str(&format!("\n{}\n", words::SIXTEEN));
            for row in resources::swatch_rows(&p, 4) {
                out.push_str(&format!("  {}\n", row.words().trim_end()));
            }
            for (label, rgb) in others(&p) {
                let value = rgb.map_or_else(|| words::NOT_SET.to_owned(), resources::hex);
                out.push_str(&format!("{label:<LABEL$}{value}\n"));
            }
        }
        Some(Err(why)) => out.push_str(&crate::words::does_not_read_why(&why)),
        None => out.push_str(&words::scheme_gone(name)),
    }
    Some(out)
}
