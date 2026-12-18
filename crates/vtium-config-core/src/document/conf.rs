//! The edits that the TUI's tabs make to the document's vtium.conf. Each
//! edit is one of [`crate::ops`]'s operations, the ones the `vtium config`
//! commands call, so a change made on a screen and the same change made on
//! the command line give the same text. Each edit also names the command
//! that makes it, which the Flow view shows.
//!
//! The old TUI keeps its own copy of this type, vtium-config's
//! `tui/edit.rs`, until the binary switches to the rebuilt TUI.
//!
//! References:
//! - ADR-1403 D8, "The writers": one reading of vtium.conf and one set of operations for every writer.

use vtium_settings::Of;

use crate::ops::{self, RuleChange};
use crate::outcome::Fail;
use crate::shell::shell;

/// One edit to vtium.conf.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfEdit {
    /// Adds a rule, `KIND SELECTOR -> TARGET`, where a new rule goes.
    RuleAdd(String),
    /// Adds a rule before rule `before`, or after the last where `before`
    /// is one past it.
    RuleAddBefore {
        line: String,
        before: usize,
    },
    /// Changes rule `number`'s selector, its target, or both.
    RuleSet {
        number: usize,
        selector: Option<String>,
        target: Option<String>,
    },
    /// Moves rule `number` before rule `before`; one past the last rule
    /// moves it last.
    RuleMove {
        number: usize,
        before: usize,
    },
    RuleRm(usize),
    HeadAdd {
        name: String,
        look: Option<String>,
    },
    /// Sets a head's key, or leaves it at its default with `None`.
    HeadKey {
        name: String,
        key: &'static str,
        value: Option<String>,
    },
    HeadRename {
        name: String,
        new: String,
    },
    HeadRm(String),
    /// Adds a look with the keys of the key table it sets, each with its
    /// value, and its vtlook, left out with `None`.
    LookAdd {
        name: String,
        keys: Vec<(&'static str, String)>,
        vtlook: Option<String>,
    },
    LookKey {
        name: String,
        key: &'static str,
        value: Option<String>,
    },
    /// Sets a key of the built-in look `name`, or unsets it with `None`, in
    /// the copy of the person's own that a change to a built-in look goes
    /// into ([`crate::look::copy_for`]): the draft's copy where a change
    /// made one, or else a new copy, which this edit makes first.
    BuiltInLookKey {
        name: String,
        key: &'static str,
        value: Option<String>,
        /// The console's display group, which gets the copy where it
        /// draws the built-in look.
        console: Option<String>,
    },
    LookRename {
        name: String,
        new: String,
    },
    /// Deletes a look, setting the heads that use it to the default look.
    LookRm(String),
    /// Sets a top-level key, or leaves it at its default with `None`.
    Top {
        key: &'static str,
        value: Option<String>,
    },
    /// Writes the `[labels]` section with these lines, after `[rules]`, or
    /// removes it when there are none.
    Labels(Vec<String>),
}

/// The draft `text` with `changes` made in order. When a change edits the
/// sections and the draft has none, the compiled-in flow is written out
/// first, since the changes were worked out from the flow the view shows
/// ([`ops::with_flow`]).
pub fn apply_all(text: &str, changes: &[ConfEdit]) -> Result<String, Fail> {
    apply_all_on(text, changes, None)
}

/// What [`apply_all`] does, to the draft `text` made from the installed
/// file `base`, which tells the copy a change to a built-in look made in
/// this draft ([`ConfEdit::BuiltInLookKey`]). With no base, nothing is
/// installed, so each look of the draft is the draft's own.
pub fn apply_all_on(text: &str, changes: &[ConfEdit], base: Option<&str>) -> Result<String, Fail> {
    let sections = changes.iter().any(|c| !matches!(c, ConfEdit::Top { .. }));
    let start = if sections {
        ops::with_flow(text)
    } else {
        text.to_owned()
    };
    changes.iter().try_fold(start, |t, c| c.apply_on(&t, base))
}

impl ConfEdit {
    /// The draft `text` with the change made, through the operations the
    /// commands call.
    pub fn apply(&self, text: &str) -> Result<String, Fail> {
        self.apply_on(text, None)
    }

    /// What [`ConfEdit::apply`] does, to the draft `text` made from the
    /// installed file `base`, as [`apply_all_on`] reads it.
    pub fn apply_on(&self, text: &str, base: Option<&str>) -> Result<String, Fail> {
        match self {
            ConfEdit::RuleAdd(line) => ops::rule_add(text, line, None),
            ConfEdit::RuleAddBefore { line, before } => ops::rule_add(text, line, Some(*before)),
            ConfEdit::RuleSet {
                number,
                selector,
                target,
            } => ops::rule_set(
                text,
                *number,
                &RuleChange::Parts {
                    selector: selector.clone(),
                    target: target.clone(),
                },
            ),
            ConfEdit::RuleMove { number, before } => {
                let last = vtium_settings::rule_lines(text).len().saturating_add(1);
                let to = if *before >= last {
                    ops::To::Last
                } else {
                    ops::To::Before(*before)
                };
                ops::rule_move(text, *number, to)
            }
            ConfEdit::RuleRm(n) => ops::rule_rm(text, *n),
            ConfEdit::HeadAdd { name, look } => ops::head_add(text, name, look.as_deref()),
            ConfEdit::HeadKey { name, key, value } => {
                ops::head_keys(text, name, &[(key, value.as_deref())])
            }
            ConfEdit::HeadRename { name, new } => ops::rename(text, Of::Head(name), new),
            ConfEdit::HeadRm(name) => ops::head_rm(text, name),
            ConfEdit::LookAdd { name, keys, vtlook } => {
                let keys: Vec<(&str, Option<&str>)> = keys
                    .iter()
                    .map(|(k, v)| (*k, Some(v.as_str())))
                    .chain([("vtlook", vtlook.as_deref())])
                    .collect();
                ops::look_add(text, name, &keys)
            }
            ConfEdit::LookKey { name, key, value } => {
                ops::section_keys(text, Of::Look(name), &[(key, value.as_deref())])
            }
            ConfEdit::BuiltInLookKey {
                name,
                key,
                value,
                console,
            } => {
                let (copy, edits) = crate::look::copy_for(text, base, name, console.as_deref())
                    .map_err(Fail::Check)?
                    .map_or_else(|| (name.clone(), Vec::new()), |c| (c.name, c.edits));
                let text = edits.iter().try_fold(text.to_owned(), |t, e| e.apply(&t))?;
                ops::section_keys(&text, Of::Look(&copy), &[(key, value.as_deref())])
            }
            ConfEdit::LookRename { name, new } => ops::rename(text, Of::Look(name), new),
            ConfEdit::LookRm(name) => ops::look_rm(text, name, true),
            ConfEdit::Top {
                key,
                value: Some(v),
            } => ops::set_top(text, key, v),
            ConfEdit::Top { key, value: None } => ops::unset_top(text, key),
            ConfEdit::Labels(lines) => Ok(ops::labels(text, lines)),
        }
    }

    /// The `vtium config` command that makes the same change (ADR-1403
    /// D8): its words, joined by spaces.
    pub fn command(&self) -> String {
        let mut words: Vec<String> = Vec::new();
        let mut say = |w: &[&str]| words.extend(w.iter().map(|w| (*w).to_owned()));
        say(&["vtium", "config"]);
        // no command of `vtium config` sets a vtlook yet
        let mut after = None;
        match self {
            ConfEdit::RuleAdd(line) => say(&["rule", "add", &shell(line)]),
            ConfEdit::RuleAddBefore { line, before } => {
                say(&["rule", "add", &shell(line), "--before", &before.to_string()]);
            }
            ConfEdit::RuleSet {
                number,
                selector,
                target,
            } => {
                say(&["rule", "set", &number.to_string()]);
                if let Some(s) = selector {
                    say(&["--selector", &shell(s)]);
                }
                if let Some(t) = target {
                    say(&["--target", &shell(t)]);
                }
            }
            ConfEdit::RuleMove { number, before } => {
                say(&[
                    "rule",
                    "move",
                    &number.to_string(),
                    "--before",
                    &before.to_string(),
                ]);
            }
            ConfEdit::RuleRm(n) => say(&["rule", "rm", &n.to_string()]),
            ConfEdit::HeadAdd {
                name,
                look: Some(l),
            } => say(&["display-group", "add", &shell(name), "--look", &shell(l)]),
            ConfEdit::HeadAdd { name, look: None } => say(&["display-group", "add", &shell(name)]),
            ConfEdit::HeadKey { name, key, value } => say(&[
                "display-group",
                "set",
                &shell(name),
                &format!("--{key}"),
                &shell(value.as_deref().unwrap_or_default()),
            ]),
            ConfEdit::HeadRename { name, new } => {
                say(&["display-group", "set", &shell(name), "--name", &shell(new)]);
            }
            ConfEdit::HeadRm(name) => say(&["display-group", "rm", &shell(name)]),
            ConfEdit::LookAdd { name, keys, vtlook } => {
                say(&["look", "add", &shell(name)]);
                for (key, option) in ops::LOOK_KEYS {
                    if let Some((_, v)) = keys.iter().find(|(k, _)| *k == key) {
                        say(&[option, &shell(v)]);
                    }
                }
                after = vtlook
                    .as_deref()
                    .map(|v| super::words::wrote_vtlook(v, name));
            }
            ConfEdit::LookKey { name, key, value }
            | ConfEdit::BuiltInLookKey {
                name, key, value, ..
            } => {
                let option = ops::look_option(key).unwrap_or(key);
                say(&[
                    "look",
                    "set",
                    &shell(name),
                    option,
                    &shell(value.as_deref().unwrap_or_default()),
                ]);
            }
            ConfEdit::LookRename { name, new } => {
                say(&["look", "set", &shell(name), "--name", &shell(new)]);
            }
            ConfEdit::LookRm(name) => say(&["look", "rm", &shell(name), "--force"]),
            ConfEdit::Top {
                key,
                value: Some(v),
            } => say(&["set", key, &shell(v)]),
            ConfEdit::Top { key, value: None } => say(&["set", "--unset", key]),
            // no command of `vtium config` writes labels yet
            ConfEdit::Labels(_) => return super::words::WROTE_LABELS.to_owned(),
        }
        let mut out = words.join(" ");
        if let Some(after) = after {
            out.push('\n');
            out.push_str(&after);
        }
        out
    }
}
