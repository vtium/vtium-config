//! The screens of a color scheme's forms. While a name is typed, the list
//! stays at the left, and the right shows what the name makes: the name
//! with the cursor after it, the scheme the colors come from or, for a
//! rename, the lines of vtium.conf that follow the new name, and the
//! colors in the preview's box. The editor fills the viewer, and
//! [`crate::schemes::screen`] draws it.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet's notes on color schemes: the naming pane and the editor.
//! - crates/AGENTS.md, "Strings on screen", rules 7 and 8: one line where a paragraph was, and every key in brackets.

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Position, Rect};
use ratatui_core::terminal::Frame;
use vtium_config_core::ui::Shared;
use vtium_config_widgets::canvas;
use vtium_config_widgets::roles::Role;

use super::scheme::{Form, Naming};
use super::words;
use crate::draw::{Panes, put};
use crate::list::{Item, Scheme};
use crate::resources;
use crate::{Looks, schemes, view};

/// The columns of a label on these screens.
const LABEL: usize = 13;

/// Draws `form` in `area`, the viewer.
pub fn draw(tab: &Looks, form: &Form, shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
    match form {
        Form::Naming { act, text } => {
            let cursor = naming(tab, shared, act, text.text(), frame.buffer_mut(), area);
            if let Some(at) = cursor {
                frame.set_cursor_position(at);
            }
        }
        Form::Editing(ed) => crate::schemes::screen::draw(ed, shared, frame, area, tab.color),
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
    // the keys' line wraps in the form's column, so it ends with its last
    // word (every-screen.md rule 16)
    let keys =
        vtium_config_widgets::canvas::wrap(words::NAMING_KEYS, usize::from(r.width), usize::MAX);
    for (dy, line) in (4u16..).zip(keys) {
        put(
            buf,
            r.x,
            name_y.saturating_add(dy),
            &line,
            Role::Dim.style(color).cell(),
            r,
        );
    }
    if let (Some(s), Some(rect)) = (from, panes.preview) {
        let used = shared.fonts.used();
        if let Some(d) = resources::detail(shared, &Item::Scheme(s), used) {
            view::scheme_box(&d, buf, rect, color);
        }
    }
    Some(Position::new(at, name_y))
}

/// F1's text on the editor: its title and every color in words. Nothing
/// while a name is typed, where F1 does nothing.
pub fn full_text(form: &Form, shared: &Shared) -> Option<String> {
    match form {
        Form::Editing(ed) => Some(crate::schemes::screen::full_text(ed, shared)),
        Form::Naming { .. } => None,
    }
}
