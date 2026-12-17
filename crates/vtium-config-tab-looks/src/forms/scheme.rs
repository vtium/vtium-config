//! What the Looks tab does with a color scheme beyond activating it:
//! `n` makes a scheme of the person's own from the colors of legacy,
//! vtium's default scheme, `c` copies the highlighted one, `e` edits one,
//! `F2` renames one and `r` removes one. Each act that changes the
//! document is one change, which Undo takes back and Save makes real.
//!
//! New, Copy and Rename first let the person type the name, with one
//! offered: for New and Copy one that no scheme has, for Rename the
//! scheme's own. The first character typed replaces the offered name
//! whole, and Enter keeps the name. A name a look cannot name, a built-in
//! scheme's, `custom` and a name some scheme has already are refused, and
//! the message line says why while the name stays typed and offered
//! again.
//! New and Copy make the scheme and activate its file in one change,
//! since vtium draws a palette file only while the batch holds it. Rename
//! adds the scheme under its new name with its activation, takes the old
//! one away, and moves each line of vtium.conf that named the old name to
//! the new one, in one change.
//!
//! Only a scheme of the person's own, a file in the administrator's
//! folder, is edited in place, renamed or removed. Edit on a built-in or
//! shipped scheme makes a copy first, as Copy does, and edits the copy.
//! Rename and Remove on one say why they cannot act. Remove asks once,
//! naming the looks that use the scheme, and the yes removes it and moves
//! the lines that named it back to vtium.conf's scheme, so the next Save
//! does not refuse a scheme that vtium.conf still names. On a scheme the
//! document already removes, Remove takes the mark back.
//!
//! Edit opens the editor ([`crate::schemes::editor`]), which sets the
//! scheme's colors, each kept color one change. Edit on a scheme the
//! document removes says why it does not open.
//!
//! References:
//! - ADR-1205 D10, "Where palette files live": a scheme of the person's own is `/etc/vtium/palettes/NAME.palette`, and its name follows the rule for a vtlook's.
//! - ADR-1205 D4, "The rule": a resource draws only while the batch holds it.
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet's notes on color schemes: New, Copy, Edit, Rename and Remove, and the editor.
//! - ADR-1206 D2: a question is a request, and its yes hands the tab the action it named.

use vtium_config_core::batch::Change as Batch;
use vtium_config_core::document::{Change, ConfEdit, Edit, SchemeEdit};
use vtium_config_core::names::Typed;
use vtium_config_core::ui::{Action, Change as UiChange, Command, Request, Shared};

use super::{pressed, say, words};
use crate::list::{self, Item, Scheme};
use crate::schemes::editor::{self, Editor};
use crate::schemes::{self, Kind};
use crate::{Looks, view};

/// The row of New.
pub const NEW: &str = "n.view.resources";
/// The row of Copy.
pub const COPY: &str = "c.view.resources";
/// The row of Edit.
pub const EDIT: &str = "e.view.resources";
/// The row of Rename.
pub const RENAME: &str = "f2.view.resources";
/// The row of Remove, and, carrying the scheme's place, the yes to its
/// question.
pub const REMOVE: &str = "r.view.resources";

/// The rows that act on a color scheme only, which the action bar leaves
/// out on a pointer theme.
pub const ROWS: [&str; 5] = [NEW, COPY, EDIT, RENAME, REMOVE];

/// The node of a name being typed.
const NODE_NAMING: &str = "looks.scheme-name";

/// What a typed name makes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Naming {
    /// A new scheme, from the colors of vtium's default scheme.
    New,
    /// A copy of `from`, which the editor opens on once it is made where
    /// `edit` says so.
    Copy { from: Scheme, edit: bool },
    /// The person's own scheme `old`, under a new name.
    Rename { old: String },
}

/// What is open over the list for a color scheme.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Form {
    /// A name being typed, for what `act` makes.
    Naming { act: Naming, text: Typed },
    /// The editor, on a scheme of the person's own.
    Editing(Editor),
}

impl Form {
    /// The node the form is on.
    pub fn node(&self) -> &'static str {
        match self {
            Form::Naming { .. } => NODE_NAMING,
            Form::Editing(ed) => ed.node(),
        }
    }
}

/// Acts on `action` on the highlighted color scheme `s`, at `at` in the
/// list, where the action is one of [`ROWS`]; `None` for any other.
pub fn act(
    tab: &mut Looks,
    shared: &Shared,
    action: &Action,
    s: &Scheme,
    at: usize,
) -> Option<Vec<Command>> {
    Some(match action.row {
        NEW => naming(tab, shared, Naming::New),
        COPY => copy(tab, shared, s, false),
        EDIT => edit(tab, shared, s),
        RENAME => rename(tab, shared, s),
        REMOVE => remove(shared, s, at),
        _ => return None,
    })
}

/// Opens the typing of a name for `act`, with the name offered.
fn naming(tab: &mut Looks, shared: &Shared, act: Naming) -> Vec<Command> {
    let (text, line) = match &act {
        Naming::New => (
            schemes::free(shared, words::NEW_SCHEME_NAME),
            words::TYPE_NEW_SCHEME.to_owned(),
        ),
        Naming::Copy { from, edit } => {
            let name = schemes::name(shared, from);
            let line = if *edit {
                words::edit_copies(&name, schemes::kind(shared, from) == Kind::BuiltIn)
            } else {
                words::type_copy(&name)
            };
            (
                schemes::free(shared, &vtium_config_core::names::copy_of(&name)),
                line,
            )
        }
        Naming::Rename { old } => (old.clone(), words::type_rename(old)),
    };
    tab.scheme = Some(Form::Naming {
        act,
        text: Typed::offer(text),
    });
    say(line)
}

/// `c` on `s`: the name of its copy typed, or why it cannot be copied.
fn copy(tab: &mut Looks, shared: &Shared, s: &Scheme, edit: bool) -> Vec<Command> {
    match schemes::colors(shared, s) {
        Some(Ok(_)) => naming(
            tab,
            shared,
            Naming::Copy {
                from: s.clone(),
                edit,
            },
        ),
        _ => say(words::cannot_copy(&schemes::name(shared, s))),
    }
}

/// `e` on `s`: the editor on a scheme of the person's own, and on any
/// other the name of a copy typed first.
fn edit(tab: &mut Looks, shared: &Shared, s: &Scheme) -> Vec<Command> {
    match schemes::kind(shared, s) {
        Kind::Own => {
            let name = schemes::name(shared, s);
            if schemes::removed(shared, &name) {
                return say(crate::schemes::words::cannot_edit_removed(&name));
            }
            tab.scheme = Some(Form::Editing(Editor::new(name)));
            Vec::new()
        }
        Kind::BuiltIn | Kind::Shipped => copy(tab, shared, s, true),
    }
}

/// `F2` on `s`: its new name typed, or why it cannot be renamed.
fn rename(tab: &mut Looks, shared: &Shared, s: &Scheme) -> Vec<Command> {
    let name = schemes::name(shared, s);
    match schemes::kind(shared, s) {
        Kind::Own if schemes::removed(shared, &name) => say(words::cannot_rename_removed(&name)),
        Kind::Own => naming(tab, shared, Naming::Rename { old: name }),
        kind => say(words::cannot_rename(&name, kind == Kind::BuiltIn)),
    }
}

/// The keys of a name being typed, or of the editor.
pub fn update(tab: &mut Looks, shared: &Shared, action: &Action) -> Vec<Command> {
    let area = tab.seen.get();
    let Some(form) = tab.scheme.as_mut() else {
        return Vec::new();
    };
    let text = match form {
        Form::Naming { text, .. } => text,
        Form::Editing(ed) => {
            let (out, close) = editor::update(ed, shared, action, area);
            if close {
                back_to(tab, shared);
            }
            return out;
        }
    };
    match action.row {
        "enter.typing" => return keep(tab, shared),
        "esc.typing" => tab.scheme = None,
        "backspace.typing" => text.erase(),
        "char.typing" | "q.typing" => {
            if let Some(ch) = pressed(action).and_then(|k| k.typed()) {
                text.put(ch);
            }
        }
        _ => {}
    }
    Vec::new()
}

/// Closes the editor, with its scheme highlighted where the list still
/// has it.
fn back_to(tab: &mut Looks, shared: &Shared) {
    if let Some(Form::Editing(Editor { name, .. })) = tab.scheme.take()
        && let Some(at) = list::items(shared)
            .iter()
            .position(|i| matches!(i, Item::Scheme(s) if schemes::name(shared, s) == name))
    {
        tab.highlight.set(at);
    }
    tab.offset = view::settled_offset(tab, shared, tab.seen.get());
}

/// Why the typed name `name` cannot name a new scheme, `None` where it
/// can.
fn refusal(shared: &Shared, name: &str) -> Option<String> {
    if let Err(why) = vtium_config_core::schemes::name(name) {
        return Some(why);
    }
    schemes::taken(shared, name).then(|| words::scheme_taken(name))
}

/// Enter on the typed name: the change that makes the scheme, copies it
/// or renames it, with the form closed and the scheme highlighted; or
/// why not, with the name still typed and offered again.
fn keep(tab: &mut Looks, shared: &Shared) -> Vec<Command> {
    let Some(Form::Naming { act, text }) = tab.scheme.clone() else {
        return Vec::new();
    };
    let name = text.text().trim().to_owned();
    if let Naming::Rename { old } = &act
        && *old == name
    {
        tab.scheme = None;
        return Vec::new();
    }
    if let Some(why) = refusal(shared, &name) {
        if let Some(Form::Naming { text, .. }) = tab.scheme.as_mut() {
            text.offer_again();
        }
        return say(why);
    }
    let made = match &act {
        Naming::New => new_text(&name).map(|text| {
            let edit = vtium_config_core::schemes::created(
                &name,
                &text,
                shared.found.palettes.own_folder(),
            );
            (words::scheme_made(&name), edit)
        }),
        Naming::Copy { from, .. } => copy_text(shared, from, &name).map(|text| {
            let edit = vtium_config_core::schemes::created(
                &name,
                &text,
                shared.found.palettes.own_folder(),
            );
            (
                words::scheme_copied(&schemes::name(shared, from), &name),
                edit,
            )
        }),
        Naming::Rename { old } => match renamed(shared, old, &name) {
            Ok(edit) => Some((words::scheme_renamed(old, &name), edit)),
            Err(why) => return say(why),
        },
    };
    let Some((change, edit)) = made else {
        return Vec::new();
    };
    let old = match &act {
        Naming::Rename { old } => Some(old.as_str()),
        _ => None,
    };
    tab.highlight.set(place_after(shared, &name, old));
    tab.scheme = match act {
        Naming::Copy { edit: true, .. } => Some(Form::Editing(Editor::new(name))),
        _ => None,
    };
    vec![Command::Change(UiChange::Document(Change::new(
        change, edit,
    )))]
}

/// The text of the new scheme `name`: the colors of vtium's default
/// scheme.
fn new_text(name: &str) -> Option<String> {
    let from = schemes::default_scheme();
    let palette = vtium_term::Palette::named(from)?;
    Some(vtium_config_core::schemes::text(
        &words::made_from(name, from),
        &palette,
    ))
}

/// The text of the copy `name` of `from`: a scheme of the person's own
/// copied as its text is, comments and all, and any other written from
/// its colors.
fn copy_text(shared: &Shared, from: &Scheme, name: &str) -> Option<String> {
    let source = schemes::name(shared, from);
    if schemes::kind(shared, from) == Kind::Own
        && let Some(text) = schemes::own_text(shared, &source)
    {
        return Some(text);
    }
    let palette = schemes::colors(shared, from)?.ok()?;
    Some(vtium_config_core::schemes::text(
        &words::made_from(name, &source),
        &palette,
    ))
}

/// The edits that take the person's own scheme `name` away: its removal,
/// or for a scheme only the document adds, its addition taken back, and
/// its activation undone where the batch or the document holds it.
fn taken_away(shared: &Shared, name: &str) -> Vec<Edit> {
    let installed = shared.document().installed().schemes.contains_key(name);
    let edit = if installed {
        SchemeEdit::Remove
    } else {
        SchemeEdit::Forget
    };
    let path = schemes::file(shared, name);
    let mut out = vec![Edit::Scheme {
        scheme: name.to_owned(),
        edit,
    }];
    let drafted = shared.document().content().active.get(&path);
    let active = shared
        .found
        .palettes
        .file_named(name)
        .is_some_and(|f| crate::card::active(shared, &f.resource));
    match drafted {
        Some(Batch::Activate) => out.push(Edit::Active { path, change: None }),
        None if active => out.push(Edit::Active {
            path,
            change: Some(Batch::Deactivate),
        }),
        _ => {}
    }
    out
}

/// The edits that move each line of vtium.conf naming the scheme `old`
/// to `new`, or with `None` back to vtium.conf's scheme.
fn moved(shared: &Shared, old: &str, new: Option<&str>) -> Vec<ConfEdit> {
    let (top, looks) = schemes::naming(shared, old);
    let key = vtium_settings::keys::PALETTE.name;
    let mut out: Vec<ConfEdit> = looks
        .into_iter()
        .map(|name| ConfEdit::LookKey {
            name,
            key,
            value: new.map(str::to_owned),
        })
        .collect();
    if top {
        out.push(ConfEdit::Top {
            key,
            value: new.map(str::to_owned),
        });
    }
    out
}

/// The one change that renames the person's own scheme `old` to `new`:
/// the scheme added under its new name and activated, the old one taken
/// away, and each line that named it moved; or why not.
fn renamed(shared: &Shared, old: &str, new: &str) -> Result<Edit, String> {
    let text = schemes::own_text(shared, old).ok_or_else(|| words::not_text(old))?;
    let mut edits = vec![vtium_config_core::schemes::created(
        new,
        &text,
        shared.found.palettes.own_folder(),
    )];
    edits.extend(taken_away(shared, old));
    let conf = moved(shared, old, Some(new));
    if !conf.is_empty() {
        edits.push(Edit::Conf(conf));
    }
    Ok(Edit::All(edits))
}

/// The place in the list that the scheme `name` takes once the document
/// adds it, among the schemes only the document adds, in the order of
/// their names; `old` is the scheme a rename takes away.
fn place_after(shared: &Shared, name: &str, old: Option<&str>) -> usize {
    let items = list::items(shared);
    let before = items
        .iter()
        .filter(|i| !matches!(i, Item::Scheme(Scheme::Added(_)) | Item::Pointer(_)))
        .count();
    let added = schemes::added(shared)
        .iter()
        .filter(|n| n.as_str() < name && Some(n.as_str()) != old)
        .count();
    before.saturating_add(added)
}

/// `r` on `s`, at `at` in the list: the question before a scheme of the
/// person's own is removed, the mark taken back where the document
/// removes it already, or why a built-in or shipped scheme cannot be.
/// The message of the mark taken back goes before its change, so a change
/// the document refuses replaces the message with the reason.
fn remove(shared: &Shared, s: &Scheme, at: usize) -> Vec<Command> {
    let name = schemes::name(shared, s);
    match schemes::kind(shared, s) {
        Kind::Own if schemes::removed(shared, &name) => {
            let path = schemes::file(shared, &name);
            let drafted = shared.document().content().active.get(&path);
            let mut edits = vec![Edit::Scheme {
                scheme: name.clone(),
                edit: SchemeEdit::Forget,
            }];
            if drafted == Some(Batch::Deactivate) {
                edits.push(Edit::Active { path, change: None });
            }
            let mut out = say(words::scheme_removal_taken_back(&name));
            out.push(Command::Change(UiChange::Document(Change::new(
                words::scheme_kept(&name),
                Edit::All(edits),
            ))));
            out
        }
        Kind::Own => vec![Command::Request(Request::Ask {
            question: words::remove_scheme_question(&name, &schemes::users(shared, &name)),
            then: Action::item(REMOVE, at),
        })],
        kind => say(words::cannot_remove_scheme(&name, kind == Kind::BuiltIn)),
    }
}

/// The yes to the question of removing the scheme at `at`: the one change
/// that removes it, undoes its activation, and moves each line that named
/// it back to vtium.conf's scheme. A scheme only the document adds leaves
/// the list, so the highlight moves to the scheme before it.
pub fn remove_yes(tab: &mut Looks, shared: &Shared, at: usize) -> Vec<Command> {
    let Some(Item::Scheme(s)) = list::items(shared).into_iter().nth(at) else {
        return Vec::new();
    };
    let name = schemes::name(shared, &s);
    if schemes::kind(shared, &s) != Kind::Own || schemes::removed(shared, &name) {
        return Vec::new();
    }
    let mut edits = taken_away(shared, &name);
    let conf = moved(shared, &name, None);
    if !conf.is_empty() {
        edits.push(Edit::Conf(conf));
    }
    if matches!(s, Scheme::Added(_)) && tab.highlight.get() == at {
        tab.highlight.set(at.saturating_sub(1));
    }
    vec![Command::Change(UiChange::Document(Change::new(
        words::scheme_removed(&name),
        Edit::All(edits),
    )))]
}
