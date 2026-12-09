//! `r` and the two questions on the way. `r` on a font set marks it for
//! removal at the next save, and `r` again takes the mark back, each as
//! one change; it refuses each removal that `remove-frit` refuses, such as
//! that of a set of vtium's catalog, in the command's words, which F1
//! opens where they are longer than the message line.
//! `r` on a look of the person's own asks first, naming the
//! terminals that then take the default look, and only the yes deletes
//! it; a built-in look is never deleted. Space on an active
//! color scheme or pointer theme that a look uses asks first too, naming
//! those looks, and only the yes deactivates it.
//!
//! A question's yes comes back to the tab as the action the question
//! named, carrying the item's place in the list, which a key press never
//! carries. The question holds the screen until it is answered, so the
//! list stays as it was while it is asked.
//!
//! References:
//! - ADR-1403 D8, "Every font set change is kept at once": `r` keeps a removal, takes back a font set only the document adds, and takes a removal back.
//! - ADR-1205 D4: deactivating what a look uses names those looks first.
//! - ADR-1206 D2: a question is a request, and its yes hands the tab the action it named.

use vtium_config_core::batch::Change as Batch;
use vtium_config_core::commands;
use vtium_config_core::document::{Change, ConfEdit, Edit, FontSetEdit};
use vtium_config_core::fontset;
use vtium_config_core::ui::{
    Action, Carries, Change as UiChange, Command, Message, Request, Shared,
};

use super::words;
use crate::list::{self, Item};

/// The row whose action, carrying the look's place, is the yes to the
/// question of deleting it.
pub const DELETE: &str = "r.view.looks";

/// The row whose action, carrying the resource's place, is the yes to the
/// question of deactivating it.
pub const DEACTIVATE: &str = "space.view.resources";

/// The item a question's yes names: the place it carries, where it is
/// one.
pub fn answered(action: &Action) -> Option<usize> {
    match action.carries {
        Carries::Item(at) => Some(at),
        _ => None,
    }
}

/// A change to the document under `name`.
fn change(name: String, edit: Edit) -> Command {
    Command::Change(UiChange::Document(Change::new(name, edit)))
}

/// A line on the message line.
fn say(line: String) -> Command {
    Command::Change(UiChange::Say(Message { line, more: None }))
}

/// A line on the message line, and the full text behind it, which F1
/// opens.
fn say_more(line: String, more: String) -> Command {
    Command::Change(UiChange::Say(Message {
        line,
        more: Some(more),
    }))
}

/// `r` on the look `name`, at `at` in the list: the question before it is
/// deleted. A built-in look is never deleted, and the message line says
/// so.
///
/// References:
/// - ADR-1204 D16, "The names are protected": vtium-config neither deletes nor renames a built-in look.
pub fn ask_delete(shared: &Shared, name: &str, at: usize) -> Vec<Command> {
    if list::builtin(name).is_some() {
        return vec![say(words::cannot_delete_built_in(name))];
    }
    let terminals = list::users(shared.document().text(), name);
    vec![Command::Request(Request::Ask {
        question: words::delete_question(name, &terminals),
        then: Action::item(DELETE, at),
    })]
}

/// The yes to the question of deleting the look at `at`: the change that
/// deletes it, which moves the terminals that draw it to the default
/// look.
pub fn delete(shared: &Shared, at: usize) -> Vec<Command> {
    match list::items(shared).into_iter().nth(at) {
        Some(Item::Look(name)) if list::builtin(&name).is_none() => vec![change(
            words::look_deleted(&name),
            Edit::Conf(vec![ConfEdit::LookRm(name)]),
        )],
        _ => Vec::new(),
    }
}

/// `r` on the font set `name`. A set the document removes gets its mark
/// taken back; an installed set is marked for removal; a set only the
/// document adds is taken back out. What `remove-frit` refuses, `r`
/// refuses in the same words, through the one function both ask: a font
/// built into vtium, and a set of vtium's catalog, which a category folder
/// of the font sets' directory holds and an install never removes. The
/// command's refusal of a catalog set names the set's file, so it is
/// longer than the message line: the line says that the set ships with
/// vtium, and F1 opens the command's words. A name neither installed nor
/// added cannot be removed either. Each refusal changes nothing, and the
/// message line says why. The message of a change goes before it, so a
/// change the document refuses replaces the message with the reason.
///
/// References:
/// - ADR-1403 D8, "Every font set change is kept at once": the changes vtium-config refuses.
pub fn font_set(shared: &Shared, name: &str) -> Vec<Command> {
    let document = shared.document();
    let sets = &document.content().font_sets;
    let edit = |edit| Edit::FontSet {
        frit: name.to_owned(),
        edit,
    };
    if sets.removed.contains(name) {
        return vec![
            say(words::removal_taken_back(name)),
            change(words::keep_name(name), edit(FontSetEdit::Forget)),
        ];
    }
    if let Some(why) = commands::removal_refusal(fontset::frits_dir(shared), name) {
        if fontset::ships(shared, name) {
            return vec![say_more(words::cannot_remove_shipped_set(name), why)];
        }
        return vec![say(why)];
    }
    if document.installed().frits.contains_key(name) {
        return vec![
            say(words::removal_marked(name)),
            change(words::remove_name(name), edit(FontSetEdit::Remove)),
        ];
    }
    if sets.kept.contains_key(name) {
        return vec![
            say(words::new_set_taken_back(name)),
            change(words::remove_name(name), edit(FontSetEdit::Forget)),
        ];
    }
    vec![say(words::cannot_remove(name))]
}

/// Space on `item`, at `at` in the list, where it is an active resource
/// vtium can use that a look uses: the question before it is
/// deactivated. `None` for any other item, which Space acts on at once.
pub fn ask_deactivate(shared: &Shared, item: &Item, at: usize) -> Option<Vec<Command>> {
    let t = crate::resources::target(shared, item)?;
    if t.refused.is_some() || !t.active || t.users.is_empty() {
        return None;
    }
    Some(vec![Command::Request(Request::Ask {
        question: words::deactivate_question(&item.name(shared), &t.users),
        then: Action::item(DEACTIVATE, at),
    })])
}

/// The yes to the question of deactivating the resource at `at`: the
/// change that deactivates it, or that takes back the document's own
/// activation of it.
pub fn deactivate(shared: &Shared, at: usize) -> Vec<Command> {
    let Some(item) = list::items(shared).into_iter().nth(at) else {
        return Vec::new();
    };
    let Some(t) = crate::resources::target(shared, &item) else {
        return Vec::new();
    };
    if !t.active {
        return Vec::new();
    }
    let change_to = match shared.document().content().active.get(&t.path) {
        Some(Batch::Activate) => None,
        _ => Some(Batch::Deactivate),
    };
    vec![change(
        crate::words::deactivated(&item.name(shared)),
        Edit::Active {
            path: t.path,
            change: change_to,
        },
    )]
}
