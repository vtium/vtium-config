//! `n` among the looks: a new look goes into the document as one change
//! under a default name, and its card opens on that name being typed. The
//! first character typed replaces the default name whole. Enter on the
//! typed name renames the look as a second change, and Enter with nothing
//! typed, or Esc, keeps the default name. `c` names a look's copy before
//! it makes it ([`super::set_name`]).
//!
//! A new look takes the next free name of `new-look`, `new-look-2` and
//! on, and leaves its font set, size, color scheme and pointer theme to
//! vtium.conf. It starts on No filter: a look with no `vtlook` line draws
//! the vtlook vtium.conf's top level sets, so where the top level sets
//! one other than the built-in one, the new look names the built-in one.
//!
//! References:
//! - ADR-1304 D4, its note of 2026-11-19: a new look starts on No filter.
//! - ADR-1304 D5: the look's vtlook wins, then the top level's, then the built-in one.
//! - ADR-1206 D2: the look is one change, which the shell's one change function makes.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 8: New gives the look a default name, which typing replaces whole.

use vtium_config_core::document::{Change, ConfEdit, Edit};
use vtium_config_core::names::Typed;
use vtium_config_core::ui::{Change as UiChange, Command, Message, Shared};

use super::words;
use crate::{Card, CardOpen, Looks, Open};

/// The next free name for a new look.
pub fn free_name(shared: &Shared) -> String {
    vtium_config_core::look::free(shared.document().text(), words::NEW_LOOK_NAME)
}

/// The vtlook a new look names: the built-in one where vtium.conf's top
/// level sets another, so the look draws No filter, and none elsewhere.
fn vtlook(shared: &Shared) -> Option<String> {
    let default = vtium_settings::vtlook::DEFAULT;
    vtium_settings::setting(shared.document().text(), "vtlook")
        .filter(|v| v != default && !v.is_empty())
        .map(|_| default.to_owned())
}

/// `n` among the looks: the change that makes the look, and the card
/// open on its name being typed; or why the document refuses the look.
pub fn make(tab: &mut Looks, shared: &Shared) -> Vec<Command> {
    let name = free_name(shared);
    let edit = Edit::Conf(vec![ConfEdit::LookAdd {
        name: name.clone(),
        frit: None,
        size: None,
        vtlook: vtlook(shared),
    }]);
    let said = words::type_look_name(&name);
    let step = words::look_made(&name);
    open_typed(tab, shared, name, edit, said, step)
}

/// The change `edit`, named `step`, that makes the look `name`, with the
/// message `said` before it and the card open on the name being typed;
/// or why the document refuses it. The message goes before the change, so
/// a change the document refuses replaces it with the reason.
fn open_typed(
    tab: &mut Looks,
    shared: &Shared,
    name: String,
    edit: Edit,
    said: String,
    step: String,
) -> Vec<Command> {
    let document = shared.document();
    if let Err(why) = document.content().edited(&edit, document.installed()) {
        return super::say(why);
    }
    tab.open = Open::Card(Card {
        name: name.clone(),
        row: 0,
        open: CardOpen::Typing(Typed::offer(name)),
    });
    vec![
        Command::Change(UiChange::Say(Message {
            line: said,
            more: None,
        })),
        Command::Change(UiChange::Document(Change::new(step, edit))),
    ]
}
