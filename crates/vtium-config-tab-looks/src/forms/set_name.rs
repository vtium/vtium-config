//! What the Looks tab does with a font set beyond making and removing
//! one: `c` copies the highlighted set, `e` edits it, and `F2` renames
//! it; and `c` and `F2` on a look copy and rename the look. Each act that
//! changes the document is one change, which Undo takes back and Save
//! makes real.
//!
//! Copy and Rename first let the person type the name, with one offered:
//! for Copy one that no font set or look has, for Rename the name the set
//! or the look has.
//! The first character typed replaces the offered name whole, and Enter
//! keeps the name and makes the change. A name the copy or the renamed
//! set cannot have is refused, and the message line says why while the
//! name stays typed and offered again. The change itself, and what the
//! message line says of it, come from [`vtium_config_core::fontset::change`]
//! and [`vtium_config_core::look`], which `vtium-config copy-frit`,
//! `rename-frit` and `look copy` run too. A look's copy opens the copy's
//! card. A look's rename is the change that the Name line of the look's
//! card makes ([`crate::card::rename`]), so each display group that named
//! the old name names the new one, and a built-in look keeps its name.
//!
//! Edit opens the form for a new font set filled in with the set's roles
//! ([`super::set_read`]), and the form's last row writes the changed set
//! in place. A set that ships with vtium sits in a category folder of the
//! font sets' directory and is never changed in place: Edit opens the
//! form on it under a copy's name, so the last row adds a copy, and
//! Rename says why it cannot act.
//!
//! References:
//! - ADR-1403 D11, its note of 2026-11-29: Edit, Copy and Rename on a font set, with the keys of a color scheme's.
//! - ADR-1403 D8, "Every font set change is kept at once": a font set change is a change of the document.
//! - ADR-1204 D9: the sets vtium ships sit in the category folders, and a name stays unique across them.
//! - The UI spec's Looks page, "How do I copy a look?": Enter makes the copy, with the name the person keeps, as one change.
//! - The UI spec's Looks page, "How do I rename a look?": F2 on a look, and the display groups that follow the new name.
//! - The UI spec's rules on every screen, rule 9: the TUI and the command run the same code and say the same words.

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Position, Rect};
use ratatui_core::terminal::Frame;
use vtium_config_core::document::Made;
use vtium_config_core::fontset::change::Sets;
use vtium_config_core::names::Typed;
use vtium_config_core::ui::{Action, Command, Shared};
use vtium_config_widgets::canvas;
use vtium_config_widgets::roles::Role;

use super::{pressed, say, set_read, words};
use crate::draw::{Panes, put};
use crate::{Card, CardOpen, Looks, Open, list, view};

/// The row of Copy on a font set.
pub const COPY: &str = "c.view.looks";
/// The row of Edit on a font set.
pub const EDIT: &str = "e.view.looks";
/// The row of Rename on a font set.
pub const RENAME: &str = "f2.view.looks";

/// The rows that act on a font set, which the action bar leaves out on a
/// line that is neither a font set nor a look. On a look, Copy and
/// Rename act on the look, and only Edit is left out.
pub const ROWS: [&str; 3] = [COPY, EDIT, RENAME];

/// The node of a font set's name being typed.
pub const NODE: &str = "looks.font-set-name";

/// The columns of a label on the naming pane.
const LABEL: usize = 13;

/// What a typed name makes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// A copy of the font set `from`.
    Copy { from: String },
    /// The person's own font set `old`, under a new name.
    Rename { old: String },
    /// A copy of the look `from`.
    CopyLook { from: String },
    /// The person's own look `old`, under a new name.
    RenameLook { old: String },
}

/// A font set's name being typed, for what `act` makes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Naming {
    pub act: Act,
    pub text: Typed,
}

/// Acts on `action` on the highlighted font set `name`, where the action
/// is one of [`ROWS`]; `None` for any other.
pub fn act(tab: &mut Looks, shared: &Shared, action: &Action, name: &str) -> Option<Vec<Command>> {
    Some(match action.row {
        COPY => copy(tab, shared, name),
        EDIT => edit(tab, shared, name),
        RENAME => rename(tab, shared, name),
        _ => return None,
    })
}

/// `c` on `name`: the name of its copy typed, with a free one offered.
fn copy(tab: &mut Looks, shared: &Shared, name: &str) -> Vec<Command> {
    let sets = Sets::of(shared);
    if sets.text(name).is_none() {
        return say(words::no_such_set(name));
    }
    tab.naming = Some(Naming {
        act: Act::Copy {
            from: name.to_owned(),
        },
        text: Typed::offer(sets.copy_name(name)),
    });
    say(words::type_copy(name))
}

/// `c` on the look `name`: the name of its copy typed, with one offered
/// that no look has. Enter makes the copy.
pub fn copy_look(tab: &mut Looks, shared: &Shared, name: &str) -> Vec<Command> {
    let text = shared.document().text();
    if list::look(text, name).is_none() {
        return Vec::new();
    }
    tab.naming = Some(Naming {
        act: Act::CopyLook {
            from: name.to_owned(),
        },
        text: Typed::offer(vtium_config_core::look::copy_name(text, name)),
    });
    say(words::type_copy(name))
}

/// `F2` on the look `name`: its new name typed, with the name it has
/// offered; or why a built-in look keeps its name. Enter renames it.
pub fn rename_look(tab: &mut Looks, shared: &Shared, name: &str) -> Vec<Command> {
    let Some(look) = list::look(shared.document().text(), name) else {
        return Vec::new();
    };
    if look.builtin.is_some() {
        return say(crate::words::cannot_rename_built_in(name));
    }
    tab.naming = Some(Naming {
        act: Act::RenameLook {
            old: name.to_owned(),
        },
        text: Typed::offer(name),
    });
    say(words::type_look_rename(name))
}

/// `e` on `name`: the form on the font set, in place for one of the
/// person's own, under a copy's name for one that ships with vtium.
fn edit(tab: &mut Looks, shared: &Shared, name: &str) -> Vec<Command> {
    if Sets::of(shared).removed(name) {
        return say(words::cannot_edit_removed_set(name));
    }
    let Some(form) = set_read::form_on(shared, name) else {
        return say(words::no_such_set(name));
    };
    let copies = form.editing.is_none();
    tab.form = Some(form);
    if copies {
        say(words::edit_copies_set(name))
    } else {
        Vec::new()
    }
}

/// `F2` on `name`: its new name typed, or why it cannot be renamed.
fn rename(tab: &mut Looks, shared: &Shared, name: &str) -> Vec<Command> {
    let sets = Sets::of(shared);
    if sets.ships(name) {
        return say(words::cannot_rename_shipped_set(name));
    }
    if sets.removed(name) {
        return say(vtium_config_core::fontset::words::cannot_rename_removed_set(name));
    }
    tab.naming = Some(Naming {
        act: Act::Rename {
            old: name.to_owned(),
        },
        text: Typed::offer(name),
    });
    say(words::type_rename(name))
}

/// The keys of a name being typed.
pub fn update(tab: &mut Looks, shared: &Shared, action: &Action) -> Vec<Command> {
    let Some(naming) = tab.naming.as_mut() else {
        return Vec::new();
    };
    match action.row {
        "enter.typing" => return keep(tab, shared),
        "esc.typing" => tab.naming = None,
        "backspace.typing" => naming.text.erase(),
        "char.typing" | "q.typing" => {
            if let Some(ch) = pressed(action).and_then(|k| k.typed()) {
                naming.text.put(ch);
            }
        }
        _ => {}
    }
    Vec::new()
}

/// The lines of vtium.conf that name the font set `name`: whether the top
/// level's `font-name` does, and each look whose own `font-name` does.
pub fn named_by(shared: &Shared, name: &str) -> (bool, Vec<String>) {
    Sets::of(shared).named_by(name)
}

/// What Enter on the typed name `name` makes for `act`: the change and
/// what the message line says of it, `None` for a rename to the name the
/// set has; or why not.
fn made(shared: &Shared, act: &Act, name: &str) -> Result<Option<Made>, String> {
    let sets = Sets::of(shared);
    match act {
        Act::Copy { from } => sets.copy(from, name).map(Some),
        Act::Rename { old } => sets.rename(old, name),
        Act::CopyLook { from } => {
            vtium_config_core::look::copy(shared.document().text(), from, name).map(Some)
        }
        // a look's rename is the card's change, which keep makes itself
        Act::RenameLook { .. } => Ok(None),
    }
}

/// Enter on the look `old`'s new name, `name`: the change that the Name
/// line of the look's card makes, with the naming closed and the look
/// highlighted where it stands; or why not, with the name still typed and
/// offered again. Enter with nothing typed keeps the name the look has.
fn keep_look_name(tab: &mut Looks, shared: &Shared, old: &str, name: &str) -> Vec<Command> {
    let name = if name.is_empty() { old } else { name };
    match crate::card::rename(shared, old, name) {
        Ok(out) => {
            tab.naming = None;
            out
        }
        Err(why) => {
            if let Some(naming) = tab.naming.as_mut() {
                naming.text.offer_again();
            }
            say(why)
        }
    }
}

/// Enter on the typed name: the change that copies or renames the set, or
/// copies the look, with the naming closed and the set highlighted or
/// the look's copy open on its card, and the message line saying what
/// changed; or why not, with the name still typed and offered again.
fn keep(tab: &mut Looks, shared: &Shared) -> Vec<Command> {
    let Some(Naming { act, text }) = tab.naming.clone() else {
        return Vec::new();
    };
    let name = text.text().trim().to_owned();
    if let Act::RenameLook { old } = &act {
        return keep_look_name(tab, shared, old, &name);
    }
    let made = match made(shared, &act, &name) {
        Ok(Some(made)) => made,
        Ok(None) => {
            tab.naming = None;
            return Vec::new();
        }
        Err(why) => {
            if let Some(naming) = tab.naming.as_mut() {
                naming.text.offer_again();
            }
            return say(why);
        }
    };
    tab.naming = None;
    match &act {
        Act::CopyLook { .. } => {
            tab.open = Open::Card(Card {
                name: name.clone(),
                row: 0,
                open: CardOpen::Nothing,
            });
        }
        Act::Copy { .. } | Act::Rename { .. } => {
            tab.highlight.set(place_after(shared, &name, &act));
            tab.placed = Some(false);
        }
        Act::RenameLook { .. } => {}
    }
    super::made(made)
}

/// The place in the list the font set `name` takes once the document
/// adds it: after the looks, among the font sets in the order of their
/// names, without the set a rename takes away where it leaves the list.
fn place_after(shared: &Shared, name: &str, act: &Act) -> usize {
    let looks = list::items(shared)
        .iter()
        .filter(|i| matches!(i, list::Item::Look(_)))
        .count();
    let gone = match act {
        Act::Rename { old } if !shared.document().installed().frits.contains_key(old) => {
            Some(old.as_str())
        }
        _ => None,
    };
    let before = list::font_sets(shared)
        .iter()
        .filter(|n| n.as_str() < name && Some(n.as_str()) != gone)
        .count();
    looks.saturating_add(before)
}

/// Draws the list with the naming pane at its right in `area`, the
/// viewer: the name with the cursor after it, then the set it copies or,
/// for a rename, the lines of vtium.conf that follow the new name.
pub fn draw(tab: &Looks, naming: &Naming, shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
    let at = pane(tab, naming, shared, frame.buffer_mut(), area);
    frame.set_cursor_position(at);
}

/// The naming pane, drawn over the list's right in `area`; where the
/// cursor goes.
fn pane(tab: &Looks, naming: &Naming, shared: &Shared, buf: &mut Buffer, area: Rect) -> Position {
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
    let title = match &naming.act {
        Act::Copy { from } | Act::CopyLook { from } => words::copy_title(from),
        Act::Rename { old } | Act::RenameLook { old } => words::rename_title(old),
    };
    view::title(buf, r, &title, "", color);
    let name_y = r.y.saturating_add(2);
    let lit = Role::RowHighlight.style(color).cell();
    put(buf, r.x, name_y, &" ".repeat(usize::from(r.width)), lit, r);
    let line = format!("{:<LABEL$}{}", words::NAME_LABEL, naming.text.text());
    put(buf, r.x, name_y, &line, lit, r);
    let at =
        r.x.saturating_add(u16::try_from(canvas::cells(&line)).unwrap_or(u16::MAX))
            .min(r.right().saturating_sub(1));
    let second = match &naming.act {
        Act::Copy { from } | Act::CopyLook { from } => {
            format!("{:<LABEL$}{from}", words::SET_FROM_LABEL)
        }
        Act::Rename { old } => {
            let (top, looks) = named_by(shared, old);
            let mut by: Vec<String> = Vec::new();
            if top {
                by.push(crate::words::user(None));
            }
            by.extend(looks);
            format!(
                "{:<LABEL$}{}",
                words::FOLLOW_LABEL,
                crate::words::looks(&by)
            )
        }
        Act::RenameLook { old } => format!(
            "{:<LABEL$}{}",
            words::FOLLOW_LABEL,
            crate::words::display_groups(&list::users(shared.document().text(), old))
        ),
    };
    put(buf, r.x, name_y.saturating_add(1), &second, plain, r);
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
    Position::new(at, name_y)
}
