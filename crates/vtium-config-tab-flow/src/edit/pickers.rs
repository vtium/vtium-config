//! The filter picker: a part maker's choice that matches by one key, such
//! as USB port or This monitor, lists every value the connected devices
//! give for that key, each with the devices it matches now on rows of
//! their own under it, and Other… last, where the person types a value.
//! The picker asks the person to pick one value, so it opens as the list
//! box under the maker's choice, with the rest of the maker in sight. The
//! highlight moves from value to value, Enter picks the value, and a
//! click on a device's row acts on its value. vtium-config checks a typed
//! value as vtium.conf's parser checks a rule's match.
//!
//! References:
//! - ADR-1403 D7, "Templates and the part makers": the picker, its
//!   heading and its line, Other…, and the check of a typed value.
//! - ADR-1403 D7, "One list for every set of items", its note of
//!   2026-12-03: each device a value matches shows on a row of its own,
//!   indented under the value, and Enter still picks the value.
//! - ADR-1405 D4: the picker opens as the list box over the part maker,
//!   with the list box's keys.

use std::borrow::Cow;

use vtium_config_core::flow::{Flow, Kind};
use vtium_config_widgets::list_box::ListBox;
use vtium_config_widgets::tab::Choices;
use vtium_config_widgets::tab::open_list;

use super::words;
use crate::parts::Stage;
use crate::paths;

/// The picker's node, whose list box offers no search.
pub const NODE: &str = "flow.maker.picker";

/// An open picker: the match key it lists the values of, the maker's
/// label for it, its list box, and the value being typed after Other…,
/// while it is. The list box keeps its highlight while a value is typed,
/// so Esc there goes back to it on Other….
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picker {
    pub key: &'static str,
    pub label: &'static str,
    pub list: ListBox,
    pub typing: Option<String>,
}

impl Picker {
    /// The picker of `key`, named `label`, on the values `picks`, with the
    /// highlight on the first.
    pub fn open(key: &'static str, label: &'static str, picks: &[Pick]) -> Picker {
        Picker {
            key,
            label,
            list: open_list(NODE, &Picks(picks)),
            typing: None,
        }
    }

    /// The line under the highlight.
    pub fn line(&self) -> usize {
        self.list.highlight()
    }
}

/// One line of a picker: a value with the devices it matches, or Other…,
/// where the person types a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    Value { sel: String, devices: Vec<String> },
    Typed,
}

/// The kind of device a part of `stage` is.
pub const fn kind_of(stage: Stage) -> Kind {
    match stage {
        Stage::Display => Kind::Display,
        _ => Kind::Input,
    }
}

/// The picker of the key `key` for parts of `stage`: every value the
/// connected devices give for that key, each with the devices it matches,
/// in the order they first come, then Other…. A USB port is a path
/// without its interface, and a name is written with `?` for each space,
/// since a rule's match holds no space.
pub fn values(flow: &Flow, stage: Stage, key: &str) -> Vec<Pick> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let prefix = format!("{key}:");
    for d in flow.devices(kind_of(stage)).iter().filter(|d| d.found) {
        let values: Vec<String> = if key == "name" {
            vec![format!("name:{}", d.name.replace(' ', "?"))]
        } else {
            d.keys
                .iter()
                .filter(|k| k.starts_with(&prefix))
                .map(|k| {
                    if key == "path" {
                        paths::port_of(k)
                    } else {
                        k.clone()
                    }
                })
                .collect()
        };
        for v in values {
            match out.iter_mut().find(|(s, _)| *s == v) {
                Some((_, names)) if !names.contains(&d.name) => names.push(d.name.clone()),
                Some(_) => {}
                None => out.push((v, vec![d.name.clone()])),
            }
        }
    }
    out.into_iter()
        .map(|(sel, devices)| Pick::Value { sel, devices })
        .chain(std::iter::once(Pick::Typed))
        .collect()
}

/// The match a value typed into the picker of `key` stands for: the value
/// as typed when it names a key of its own, else the value under `key`.
pub fn keyed(key: &str, typed: &str) -> String {
    let bare = typed.trim();
    let has_key = vtium_settings::Token::KEYS
        .iter()
        .any(|k| bare.strip_prefix(k).is_some_and(|r| r.starts_with(':')));
    if has_key || bare.is_empty() || bare == "*" {
        bare.to_owned()
    } else {
        format!("{key}:{bare}")
    }
}

/// Checks a match the person typed for a part of `stage`, as vtium.conf's
/// parser checks a rule's match, and gives it back with single spaces, or
/// says in one sentence what is wrong with it, for the picker of `key`.
pub fn check_typed(stage: Stage, key: &str, typed: &str) -> Result<String, String> {
    let sel = typed.split_whitespace().collect::<Vec<_>>().join(" ");
    if sel.is_empty() {
        return Err(words::TYPED_EMPTY.to_owned());
    }
    if sel.contains('#') || sel.contains("->") {
        return Err(words::typed_bad_mark(&sel));
    }
    let kind = match kind_of(stage) {
        Kind::Display => "display",
        Kind::Input => "input",
    };
    let text = format!("version = 1\n[display-group t]\n[rules]\n{kind} {sel} -> t\n"); // not on screen: vtium.conf that the reader checks the typed value in
    let read = vtium_settings::reading(text.as_bytes());
    // the parser's sentence names a rule, and the person typed a value of
    // the picker's kind, so the refusal names that
    if read.errors.errors.is_empty() {
        Ok(sel)
    } else {
        Err(words::typed_refused(key).to_owned())
    }
}

/// The picker's lines as the list box shows them: each value with the
/// devices it matches on rows under it, and Other… last. Keeping a line
/// gives its place.
pub struct Picks<'a>(pub &'a [Pick]);

impl Choices<usize> for Picks<'_> {
    fn count(&self) -> usize {
        self.0.len()
    }

    fn text(&self, choice: usize) -> Cow<'_, str> {
        match self.0.get(choice) {
            Some(Pick::Value { sel, .. }) => Cow::Borrowed(sel),
            Some(Pick::Typed) => Cow::Borrowed(words::OTHER),
            None => Cow::Borrowed(""),
        }
    }

    fn current(&self) -> Option<usize> {
        None
    }

    fn keep(&self, choice: usize) -> usize {
        choice
    }

    fn under(&self, choice: usize) -> Vec<Cow<'_, str>> {
        match self.0.get(choice) {
            Some(Pick::Value { devices, .. }) => {
                devices.iter().map(|d| Cow::Borrowed(d.as_str())).collect()
            }
            _ => Vec::new(),
        }
    }
}
