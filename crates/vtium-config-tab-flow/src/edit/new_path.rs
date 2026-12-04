//! NEW PATH's own keys: `a` adds the path to the configuration, `p`
//! previews it on the console first, `e` takes a path out of the
//! configuration into NEW PATH to revise it, and Esc on a path being
//! revised takes it out of the configuration.
//!
//! The preview hands vtium the configuration with the path added, through
//! the root step, and vtium always goes back after it. Only `k` pressed on
//! the console during the preview adds the path, as `a` would; otherwise
//! the path stays in NEW PATH, so the person can change it.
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
//! - ADR-1401 D12, "A preview is a trial that always goes back".

use vtium_config_core::apply::preview::Previewed;
use vtium_config_core::document::{self, ConfEdit};
use vtium_config_core::ui::{Change, Command, Effect, Shared};

use super::plan::{self, Adding, Revising};
use super::words;
use crate::page::Model;
use crate::page::layout::{Obj, Slot};
use crate::paths::{self, Path};
use crate::{FlowTab, Level, say, say_more};

/// What `a` does with NEW PATH ([`FlowTab::addition`]).
struct Addition {
    /// The path's terminal's name.
    name: String,
    /// The edits that add the path, none where the configuration holds it.
    edits: Vec<ConfEdit>,
    /// What the message line says once the path is added.
    said: String,
    /// The box to highlight once it is added, `None` where the
    /// configuration holds the path already.
    want: Option<Obj>,
}

impl FlowTab {
    /// What `a` does with NEW PATH: the path's name, the edits that add it
    /// to the configuration, what the message line then says, and the box
    /// to highlight, `None` where the configuration holds the path
    /// already and the edits change nothing; or why the path cannot be
    /// added, in one sentence.
    fn addition(&self, model: &Model) -> Result<Addition, String> {
        let (flow, doc) = (&model.flow, &model.doc);
        let mut new = self.state.new.clone();
        if new.name.is_none() && !new.active && !new.none {
            new.name = Some(paths::new_name(flow, doc));
        }
        let name = new.name.clone().unwrap_or_default();
        let (edits, said, want) = match plan::check_add(flow, doc, &new)? {
            Adding::Same(there) => (plan::plan(flow, doc), words::same_path(&there), None),
            Adding::SameActive => (plan::plan(flow, doc), words::SAME_ACTIVE.to_owned(), None),
            Adding::SameNone => (plan::plan(flow, doc), words::SAME_NONE.to_owned(), None),
            Adding::New => {
                let (want, said) = if new.active {
                    (Obj::Roam(Slot::Terminal), words::ACTIVE_BACK.to_owned())
                } else if new.none {
                    (Obj::Nothing(Slot::Terminal), words::NONE_BACK.to_owned())
                } else {
                    (
                        Obj::Doc(name.clone(), Slot::Terminal),
                        words::path_added(&name),
                    )
                };
                let doc = plan::with(doc, new);
                // a path revised under a new name renames its head
                let edits = match &self.state.revising {
                    Some(Revising::Path(old)) => plan::plan_with_rename(flow, &doc, old, &name),
                    _ => plan::plan(flow, &doc),
                };
                (edits, said, Some(want))
            }
        };
        Ok(Addition {
            name,
            edits,
            said,
            want,
        })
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
        if let Some(w) = adding.want {
            self.state.at = Some(w);
        }
        out
    }

    /// `p` on a vtium console: asks vtium, through the root step, to try
    /// the configuration with NEW PATH added for 10 s and go back, as a
    /// preview. The path stays in NEW PATH until the preview ends
    /// ([`FlowTab::previewed`]). A path that `a` would not add is not
    /// previewed, and the message line says why, in `a`'s words; nor is a
    /// path the configuration holds already, which would change nothing.
    pub(crate) fn preview(&mut self, shared: &Shared, model: &Model) -> Vec<Command> {
        let adding = match self.addition(model) {
            Ok(a) => a,
            Err(why) => return say(why),
        };
        if adding.want.is_none() {
            return say(adding.said);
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
    /// otherwise it stays in NEW PATH. The message line says which, and F1
    /// opens what vtium-config heard, or why no preview ran.
    pub(crate) fn previewed(
        &mut self,
        shared: &Shared,
        model: &Model,
        done: &Result<Previewed, String>,
    ) -> Vec<Command> {
        match done {
            Ok(end) if end.kept() => {
                let said = self.addition(model).map(|a| a.said).unwrap_or_default();
                let mut out = self.add(shared, model);
                // a path `a` refused keeps `a`'s reason on the message line
                if out
                    .iter()
                    .any(|c| matches!(c, Command::Change(Change::Document(_))))
                {
                    out.extend(say_more(words::preview_kept(&said), end.sentence()));
                }
                out
            }
            Ok(end) => say_more(words::PREVIEW_NOT_KEPT, end.sentence()),
            Err(why) => say_more(words::PREVIEW_NOT_RUN, why.clone()),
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
