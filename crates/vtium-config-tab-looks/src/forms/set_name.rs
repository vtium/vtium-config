//! What the Looks tab does with a font set beyond making and removing
//! one: `c` copies the highlighted set, `e` edits it, and `F2` renames
//! it. Each act that changes the document is one change, which Undo takes
//! back and Save makes real.
//!
//! Copy and Rename first let the person type the name, with one offered:
//! for Copy one that no font set has, for Rename the set's own. The first
//! character typed replaces the offered name whole, and Enter keeps the
//! name. A name a font set cannot have, a built-in font's, and a name
//! some font set has already are refused, and the message line says why
//! while the name stays typed and offered again.
//! Copy writes the set's text under the new name. Rename writes it under
//! the new name, takes the old one away, and moves each `font-name` line
//! of vtium.conf that named the old name to the new one, in one change.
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

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Position, Rect};
use ratatui_core::terminal::Frame;
use vtium_config_core::document::{Change, ConfEdit, Edit, FontSetEdit};
use vtium_config_core::fontset;
use vtium_config_core::names::Typed;
use vtium_config_core::ui::{Action, Change as UiChange, Command, Shared};
use vtium_config_widgets::canvas;
use vtium_config_widgets::roles::Role;

use super::{pressed, say, set_read, words};
use crate::draw::{Panes, put};
use crate::{Looks, list, view};

/// The row of Copy on a font set.
pub const COPY: &str = "c.view.looks";
/// The row of Edit on a font set.
pub const EDIT: &str = "e.view.looks";
/// The row of Rename on a font set.
pub const RENAME: &str = "f2.view.looks";

/// The rows that act on a font set only, which the action bar leaves out
/// on a look.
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
}

/// A font set's name being typed, for what `act` makes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Naming {
    pub act: Act,
    pub text: Typed,
}

/// Why `name` cannot name a font set the document adds, `None` where it
/// can: a font set of that name is in the list already, or one that ships
/// with vtium holds it, which vtium-config never replaces.
pub fn taken(shared: &Shared, name: &str) -> Option<String> {
    let sets = &shared.document().content().font_sets;
    let listed = list::font_sets(shared).iter().any(|n| n == name) && !sets.removed.contains(name);
    (listed || fontset::ships(shared, name)).then(|| words::set_taken(name))
}

/// `base`, or the first of `base-2`, `base-3` and so on that no font set
/// has, each short enough to be a font set's name.
pub fn free(shared: &Shared, base: &str) -> String {
    let base: String = base.chars().take(56).collect();
    std::iter::once(base.clone())
        .chain((2..).map(|n| format!("{base}-{n}")))
        .find(|n| taken(shared, n).is_none())
        .unwrap_or(base)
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

/// Whether the document removes the font set `name` at the next save.
fn removed(shared: &Shared, name: &str) -> bool {
    shared.document().content().font_sets.removed.contains(name)
}

/// `c` on `name`: the name of its copy typed, with a free one offered.
fn copy(tab: &mut Looks, shared: &Shared, name: &str) -> Vec<Command> {
    if crate::sizes::font_set_text(shared, name).is_none() {
        return say(words::no_such_set(name));
    }
    tab.naming = Some(Naming {
        act: Act::Copy {
            from: name.to_owned(),
        },
        text: Typed::offer(free(shared, &words::copy_name(name))),
    });
    say(words::type_copy(name))
}

/// `e` on `name`: the form on the font set, in place for one of the
/// person's own, under a copy's name for one that ships with vtium.
fn edit(tab: &mut Looks, shared: &Shared, name: &str) -> Vec<Command> {
    if removed(shared, name) {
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
    if fontset::ships(shared, name) {
        return say(words::cannot_rename_shipped_set(name));
    }
    if removed(shared, name) {
        return say(words::cannot_rename_removed(name));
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

/// Why the typed name `name` cannot name the copy or the renamed set,
/// `None` where it can.
fn refusal(shared: &Shared, name: &str) -> Option<String> {
    if !vtium_font_helper::frit::valid_name(name)
        || vtium_font_helper::frit::RESERVED.contains(&name)
    {
        return Some(words::BAD_NAME.to_owned());
    }
    taken(shared, name)
}

/// The lines of vtium.conf that name the font set `name`: whether the top
/// level's `font-name` does, and each look whose own `font-name` does.
pub fn named_by(shared: &Shared, name: &str) -> (bool, Vec<String>) {
    let text = shared.document().text();
    let key = vtium_settings::keys::FONT_NAME.name;
    let top = vtium_settings::setting(text, key).is_some_and(|v| v == name);
    let looks = list::looks(text)
        .into_iter()
        .filter(|l| l.font_set.as_deref() == Some(name))
        .map(|l| l.name)
        .collect();
    (top, looks)
}

/// The one change that renames the font set `old` to `new`: its text
/// under the new name, the old one taken away, and each line of
/// vtium.conf that named it moved to the new name.
fn renamed(shared: &Shared, old: &str, new: &str, text: &str) -> Edit {
    let installed = shared.document().installed().frits.contains_key(old);
    let mut edits = vec![
        Edit::FontSet {
            frit: new.to_owned(),
            edit: FontSetEdit::Keep(fontset::renamed(text, new)),
        },
        Edit::FontSet {
            frit: old.to_owned(),
            edit: if installed {
                FontSetEdit::Remove
            } else {
                FontSetEdit::Forget
            },
        },
    ];
    let (top, looks) = named_by(shared, old);
    let key = vtium_settings::keys::FONT_NAME.name;
    let mut conf: Vec<ConfEdit> = looks
        .into_iter()
        .map(|name| ConfEdit::LookKey {
            name,
            key,
            value: Some(new.to_owned()),
        })
        .collect();
    if top {
        conf.push(ConfEdit::Top {
            key,
            value: Some(new.to_owned()),
        });
    }
    if !conf.is_empty() {
        edits.push(Edit::Conf(conf));
    }
    Edit::All(edits)
}

/// Enter on the typed name: the change that copies or renames the set,
/// with the naming closed and the set highlighted; or why not, with the
/// name still typed and offered again.
fn keep(tab: &mut Looks, shared: &Shared) -> Vec<Command> {
    let Some(Naming { act, text }) = tab.naming.clone() else {
        return Vec::new();
    };
    let name = text.text().trim().to_owned();
    let from = match &act {
        Act::Copy { from } => from,
        Act::Rename { old } if *old == name => {
            tab.naming = None;
            return Vec::new();
        }
        Act::Rename { old } => old,
    };
    if let Some(why) = refusal(shared, &name) {
        if let Some(naming) = tab.naming.as_mut() {
            naming.text.offer_again();
        }
        return say(why);
    }
    let Some(set) = crate::sizes::font_set_text(shared, from)
        .and_then(|b| std::str::from_utf8(b).ok())
        .map(str::to_owned)
    else {
        return say(words::no_such_set(from));
    };
    let (step, edit) = match &act {
        Act::Copy { from } => (
            words::set_copied(from, &name),
            Edit::FontSet {
                frit: name.clone(),
                edit: FontSetEdit::Keep(fontset::renamed(&set, &name)),
            },
        ),
        Act::Rename { old } => (
            words::set_renamed(old, &name),
            renamed(shared, old, &name, &set),
        ),
    };
    tab.naming = None;
    tab.highlight.set(place_after(shared, &name, &act));
    tab.placed = Some(false);
    vec![Command::Change(UiChange::Document(Change::new(step, edit)))]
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
        Act::Copy { from } => words::copy_title(from),
        Act::Rename { old } => words::rename_title(old),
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
        Act::Copy { from } => format!("{:<LABEL$}{from}", words::SET_FROM_LABEL),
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
