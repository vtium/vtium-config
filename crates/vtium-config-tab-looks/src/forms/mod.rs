//! The forms and questions of the Looks tab's second half: `n` makes a
//! look ([`new_look`]), and `c` and `F2` let the person type the name of
//! its copy or its new name ([`set_name`]), or `n` opens the form for a
//! new font set ([`new_frit`]), and `r` marks a font set for removal or
//! asks before it deletes a look of the person's own ([`remove`]). Space on an active color scheme file or
//! pointer theme that a look uses asks before it deactivates it
//! ([`remove`] too). On a color scheme, `n`, `c`, `e`, `F2` and `r` make,
//! copy, edit, rename and remove one ([`scheme`]), on the screens of
//! [`scheme_screens`]. On a font set, `c`, `e` and `F2` copy, edit and
//! rename it ([`set_name`]); Edit opens the new font set's form filled in
//! from the set ([`set_read`]), which also takes the font the Fonts tab's
//! Add to a font set hands the tab. [`words`] holds what they say.
//!
//! [`update`] sees each action before the list's own keys do. It answers
//! every action while the new font set's form, a color scheme's form or
//! a font set's name is open, and the font another tab hands the tab. On
//! the list it answers `n`, `r`, `c` on a look, a font set's and a color scheme's keys, a
//! question's yes, and Space where Space must ask first. It leaves every
//! other action to the list.
//!
//! References:
//! - ADR-1206 D2: the tab's update returns commands, and the shell makes each change in one place.
//! - ADR-1403 D11, "The list box": a role's list opens under its line, as a card line's does.

pub mod new_frit;
pub mod new_look;
pub mod remove;
pub mod scheme;
pub mod scheme_screens;
pub mod set_name;
pub mod set_read;
pub mod words;

use ratatui_core::layout::Position;
use vtium_config_core::document::Made;
use vtium_config_core::ui::{Action, Carries, Change as UiChange, Command, Message, Shared};
use vtium_config_widgets::input::{self, Button};
use vtium_config_widgets::keys::{Code, Key, Mods};

use crate::list::Item;
use crate::{Looks, Open, view};

/// Acts on `action` where a form or a question owns it, and returns the
/// commands it makes; `None` where the list's own keys act on it.
pub fn update(tab: &mut Looks, shared: &Shared, action: &Action) -> Option<Vec<Command>> {
    if let Carries::FontSet(to) = &action.carries {
        return Some(set_read::take(tab, shared, to));
    }
    if tab.form.is_some() {
        return Some(new_frit::update(tab, shared, action));
    }
    if tab.scheme.is_some() {
        return Some(scheme::update(tab, shared, action));
    }
    if tab.naming.is_some() {
        return Some(set_name::update(tab, shared, action));
    }
    if let Some(at) = remove::answered(action) {
        if action.is(remove::DELETE) {
            return Some(remove::delete(shared, at));
        }
        if action.is(remove::DEACTIVATE) {
            return Some(remove::deactivate(shared, at));
        }
        if action.is(scheme::REMOVE) {
            return Some(scheme::remove_yes(tab, shared, at));
        }
    }
    if !matches!(tab.open, Open::Nothing) {
        return None;
    }
    let at = tab.highlight.get();
    let out = match (action.row, tab.highlighted(shared)?) {
        ("n.view.looks", Item::Look(_)) => new_look::make(tab, shared),
        ("n.view.looks", Item::FontSet(_)) => {
            tab.form = Some(new_frit::Form::new(shared));
            Vec::new()
        }
        ("r.view.looks", Item::Look(name)) => remove::ask_delete(shared, &name, at),
        (set_name::COPY, Item::Look(name)) => set_name::copy_look(tab, shared, &name),
        (set_name::RENAME, Item::Look(name)) => set_name::rename_look(tab, shared, &name),
        ("r.view.looks", Item::FontSet(name)) => remove::font_set(shared, &name),
        (row, Item::FontSet(name)) if set_name::ROWS.contains(&row) => {
            set_name::act(tab, shared, action, &name)?
        }
        (row, Item::Look(_)) if set_name::ROWS.contains(&row) => say(words::EDIT_ON_LOOK),
        ("space.view.resources", item) => remove::ask_deactivate(shared, &item, at)?,
        (row, Item::Scheme(s)) if scheme::ROWS.contains(&row) => {
            scheme::act(tab, shared, action, &s, at)?
        }
        (row, Item::Pointer(_)) if scheme::ROWS.contains(&row) => Vec::new(),
        _ => return None,
    };
    tab.offset = view::settled_offset(tab, shared, tab.seen.get());
    Some(out)
}

/// A change that vtium-config-core made, with the message line saying
/// what changed. The message goes before the change, so a change the
/// document refuses replaces the message with the reason.
pub fn made(made: Made) -> Vec<Command> {
    vec![
        Command::Change(UiChange::Say(Message {
            line: made.said,
            more: None,
        })),
        Command::Change(UiChange::Document(made.change)),
    ]
}

/// A line on the message line.
pub fn say(line: impl Into<String>) -> Vec<Command> {
    vec![Command::Change(UiChange::Say(Message {
        line: line.into(),
        more: None,
    }))]
}

/// The verb of a row's id, its first part, as `up` in `up.layer.list`.
pub fn verb(action: &Action) -> &str {
    action.row.split('.').next().unwrap_or("")
}

/// The key an action stands for: the key it carries, or the key its row
/// names, for an action the shell sends with nothing but its row.
pub fn pressed(action: &Action) -> Option<Key> {
    if let Carries::Key(k) = &action.carries {
        return key_of(k);
    }
    let code = match verb(action) {
        "up" => Code::Up,
        "down" => Code::Down,
        "home" => Code::Home,
        "end" => Code::End,
        "pgup" => Code::PageUp,
        "pgdn" => Code::PageDown,
        "enter" | "list" => Code::Enter,
        "esc" => Code::Escape,
        "backspace" => Code::Backspace,
        "ctrl-f" => Code::Char('?'),
        _ => return None,
    };
    Some(Key::plain(code))
}

/// The rebuilt TUI's key for the older decoder's, which an action
/// carries.
fn key_of(key: &input::Key) -> Option<Key> {
    let code = match key {
        input::Key::Up => Code::Up,
        input::Key::Down => Code::Down,
        input::Key::Left => Code::Left,
        input::Key::Right => Code::Right,
        input::Key::PageUp => Code::PageUp,
        input::Key::PageDown => Code::PageDown,
        input::Key::Home => Code::Home,
        input::Key::End => Code::End,
        input::Key::Enter => Code::Enter,
        input::Key::Tab => Code::Tab,
        input::Key::BackTab => return Some(Key::plain(Code::Tab).with(Mods::SHIFT)),
        input::Key::Backspace => Code::Backspace,
        input::Key::Interrupt => return Some(Key::ctrl('c')),
        input::Key::Escape => Code::Escape,
        input::Key::Char(c) => Code::Char(*c),
        input::Key::Ctrl(c) => return Some(Key::ctrl(*c)),
        input::Key::Mouse(_) => return None,
    };
    Some(Key::plain(code))
}

/// The cell a left click landed on, where the action carries one.
pub fn click(action: &Action) -> Option<Position> {
    match &action.carries {
        Carries::Key(input::Key::Mouse(m)) if m.button == Button::Press(0) => Some(Position::new(
            u16::try_from(m.col).unwrap_or(u16::MAX),
            u16::try_from(m.row).unwrap_or(u16::MAX),
        )),
        _ => None,
    }
}
