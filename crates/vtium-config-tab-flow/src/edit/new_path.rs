//! NEW PATH's own keys: `a` adds the path to the configuration, `p`
//! previews it on the console first, `e` takes a path out of the
//! configuration into NEW PATH to revise it, and Esc on a path being
//! revised takes it out of the configuration. Delete on a path of
//! CONFIGURATION asks once, then removes it.
//!
//! The preview, the live trial of a route, hands vtium the configuration
//! with the path added, through the root step, as `vtium-config route use`
//! does. Only `k` pressed on the console during the live trial keeps the
//! route running in the person's session until they log out, and adds the
//! path to the draft, as `a` would, as a change that is not saved;
//! otherwise vtium goes back, and the path stays in NEW PATH, so the
//! person can change it. A draft that installs a font set, a color scheme
//! or a font is not tried, since a live trial installs nothing: the
//! message line offers Save first.
//!
//! Revise changes no document. NEW PATH holds the path, and CONFIGURATION
//! leaves it out while the draft still has it, so `a` on a path that came
//! back unchanged writes nothing, and the draft's text stays byte for
//! byte as it was. Esc then writes the configuration without the path, as
//! one change.
//!
//! References:
//! - ADR-1403 D7, "Composing and adding a path": what `a` checks and
//!   refuses.
//! - ADR-1403 D7, "Editing an added path, and Revise": `e`, Esc on a path
//!   being revised, and Revise coming back unchanged.
//! - ADR-1403 D7, "A complete path can be previewed first": `p`, and `k`
//!   on the console that keeps the path.
//! - ADR-1401 D12, "A preview is a trial that always goes back", and its dated note of 2026-12-16: `k` keeps the change as the spec's rules 4 and 5 say.
//! - The UI spec's rules on every screen, rule 4 (docs/design-notes/vtium-config/ui-spec/every-screen.md): the Flow tab's live trial of a route is a Use, and Use offers Save first for what only the changes not saved hold.
//! - The UI spec's Displays and keyboards, "How do I remove a route?"
//!   (docs/design-notes/vtium-config/ui-spec/heads-and-rules.md): Delete
//!   asks once and names the parts that lose their terminal, and the
//!   removal is one change, as `vtium-config route rm` makes it.

use vtium_config_core::apply::preview::Previewed;
use vtium_config_core::document;
use vtium_config_core::ui::{Change, Command, Effect, Shared};

use vtium_config_core::route::{self, Added, Addition};
use vtium_config_core::ui::{Action, Request};

use super::plan::{self, Revising};
use super::words;
use crate::page::Model;
use crate::page::layout::{Obj, Slot};
use crate::paths::Path;
use crate::{FlowTab, Level, say, say_more};

impl FlowTab {
    /// What `a` does with NEW PATH, through the code `vtium-config route
    /// add` runs, or why the path cannot be added, in one sentence.
    fn addition(&self, model: &Model) -> Result<Addition, String> {
        route::add(
            &model.flow,
            &model.doc,
            &self.state.new,
            self.state.revising.as_ref(),
        )
    }

    /// The box to highlight once `added` is in the configuration.
    fn added_box(added: &Added) -> Obj {
        match added {
            Added::Group(name) => Obj::Doc(name.clone(), Slot::Terminal),
            Added::Active => Obj::Roam(Slot::Terminal),
            Added::Nothing => Obj::Nothing(Slot::Terminal),
        }
    }

    /// `a`: adds NEW PATH to the configuration, as one change, and
    /// highlights the path's terminal there. A path the configuration
    /// holds already changes nothing, and a path that cannot be added
    /// stays in NEW PATH with the reason in one line.
    pub(crate) fn add(&mut self, shared: &Shared, model: &Model) -> Vec<Command> {
        let adding = match self.addition(model) {
            Ok(a) => a,
            Err(why) => return say(why),
        };
        let out = match super::changed(
            shared,
            words::adding(&adding.name),
            adding.edits,
            adding.said,
        ) {
            Ok(out) => out,
            Err(refused) => return refused,
        };
        self.state.new = Path::default();
        self.state.revising = None;
        if let Some(added) = &adding.added {
            self.state.at = Some(Self::added_box(added));
        }
        out
    }

    /// `p` on a vtium console: asks vtium, through the root step, to try
    /// the configuration with NEW PATH added, as a live trial that `k` on
    /// the console keeps for the person's session. The path stays in NEW
    /// PATH until the live trial ends ([`FlowTab::previewed`]). A path that
    /// `a` would not add is not tried, and the message line says why, in
    /// `a`'s words; nor is a path the configuration holds already, which
    /// would change nothing. A draft that needs Save first, for a font
    /// set, a color scheme or a font that only its changes install, is not
    /// tried either, and the message line offers Save first
    /// ([`route::guard`]).
    pub(crate) fn preview(&mut self, shared: &Shared, model: &Model) -> Vec<Command> {
        let adding = match self.addition(model) {
            Ok(a) => a,
            Err(why) => return say(why),
        };
        if adding.added.is_none() {
            return say(adding.said);
        }
        if let Some(offer) = route::guard::save_first(shared) {
            return vec![Command::Change(Change::Say(offer))];
        }
        let text = match document::conf::apply_all(shared.document().text(), &adding.edits) {
            Ok(text) => text,
            Err(f) => return say(f.text()),
        };
        let mut out = say(words::PREVIEWING);
        out.push(Command::Effect(Effect::Preview { text }));
        out
    }

    /// How the preview of NEW PATH ended, which the loop hands back: where
    /// `k` was pressed on the console, the path is added as `a` adds it;
    /// otherwise it stays in NEW PATH. The message line says which, in the
    /// words `vtium-config route use` says, and F1 opens what vtium-config
    /// heard, or why no preview ran.
    pub(crate) fn previewed(
        &mut self,
        shared: &Shared,
        model: &Model,
        done: &Result<Previewed, String>,
    ) -> Vec<Command> {
        match done {
            Ok(end) if end.kept() => {
                let mut out = self.add(shared, model);
                // a path `a` refused keeps `a`'s reason on the message line
                if out
                    .iter()
                    .any(|c| matches!(c, Command::Change(Change::Document(_))))
                {
                    out.extend(say_more(route::words::TRIAL_KEPT, end.sentence()));
                }
                out
            }
            Ok(end) => say_more(route::words::TRIAL_NOT_KEPT, end.sentence()),
            Err(why) => say_more(route::words::TRIAL_NOT_RUN, why.clone()),
        }
    }

    /// Delete on the page: asks whether to remove the route of the
    /// highlighted display group, naming its parts, which then lose their
    /// terminal. The question's yes comes back with the display group's
    /// name ([`FlowTab::remove`]). On a box that is no display group's
    /// route, says how to choose one.
    pub(crate) fn ask_remove(&mut self, model: &Model) -> Vec<Command> {
        let Some(Obj::Doc(name, _)) = &self.state.at else {
            return say(words::REMOVE_WHERE);
        };
        let Some(removal) = route::remove(&model.flow, &model.doc, name) else {
            return say(words::REMOVE_WHERE);
        };
        vec![Command::Request(Request::Ask {
            question: route::words::remove_question(name, &removal.lost),
            then: Action::named(super::REMOVE, name.clone()),
        })]
    }

    /// The yes to the question of Delete: the route of the display group
    /// `name` leaves the configuration, with its display group and its
    /// rules, as one change, through the code `vtium-config route rm`
    /// runs. Where no route has that name any more, as when the person
    /// changed the configuration while the question waited, says so and
    /// changes nothing.
    pub(crate) fn remove(&mut self, shared: &Shared, model: &Model, name: &str) -> Vec<Command> {
        let Some(removal) = route::remove(&model.flow, &model.doc, name) else {
            return say(route::words::no_route(name));
        };
        let said = route::words::path_removed(name, &removal.lost);
        match super::changed(shared, words::removing(name), removal.edits, said) {
            Ok(out) => {
                self.state.at = None;
                out
            }
            Err(refused) => refused,
        }
    }

    /// Esc on NEW PATH while it holds a path being revised: the path
    /// leaves the configuration, as one change, and NEW PATH is empty.
    pub(crate) fn drop_revised(&mut self, shared: &Shared, model: &Model) -> Vec<Command> {
        let edits = plan::plan(&model.flow, &model.doc);
        let out = match super::changed(
            shared,
            words::REMOVING.to_owned(),
            edits,
            words::REVISED_DROPPED.to_owned(),
        ) {
            Ok(out) => out,
            Err(refused) => return refused,
        };
        self.state.new = Path::default();
        self.state.revising = None;
        out
    }

    /// `e` on `obj`, a part of a path in CONFIGURATION, of the roaming
    /// inputs or of the path to Nowhere: the path goes into NEW PATH with
    /// its parts picked, CONFIGURATION leaves it out, the level open
    /// closes and NEW PATH's terminal is highlighted. While NEW PATH holds
    /// other parts, `e` says so and changes nothing.
    pub(crate) fn revise(&mut self, model: &Model, obj: &Obj) -> Vec<Command> {
        let (what, said) = match obj {
            Obj::Doc(name, _) => (Revising::Path(name.clone()), words::path_revised(name)),
            Obj::Roam(_) => (Revising::Active, words::ACTIVE_REVISED.to_owned()),
            Obj::Nothing(_) => (Revising::Nothing, words::NONE_REVISED.to_owned()),
            _ => return say(words::REVISE_WHERE),
        };
        if !self.state.new.is_empty() {
            return say(words::EDITOR_BUSY);
        }
        let Some((_, path)) = plan::revise(&model.full, &what) else {
            return say(words::REVISE_WHERE);
        };
        self.state.new = path;
        self.state.revising = Some(what);
        self.state.at = Some(Obj::New(Slot::Terminal));
        self.level = Level::Page;
        say(said)
    }
}
