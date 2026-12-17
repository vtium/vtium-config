//! A name being typed on a name line of the TUI, the check of a look's
//! name against the other looks, and the default name of a new font set,
//! which New in the Looks tab and `new-frit` without `--name` both give.
//!
//! A name line opens on a name vtium-config offers: the default name of
//! what New makes, such as new-look or display-group-1, the free name of
//! a copy, or the name a thing has when the person renames it. The person
//! keeps it with Enter, or types another. The first character typed
//! replaces the offered name whole, so no step erases it. Backspace
//! edits the offered name instead, one character at a time, as it edits
//! a name the person typed. Where Enter keeps a name another thing of
//! the same kind has, the line stays open with that name offered again,
//! so the next name the person types replaces it.
//!
//! A look's name line and Save read the looks of vtium.conf the same way,
//! through vtium-settings' reading of its sections, which is the reading
//! vtium's own check makes before Save saves.
//!
//! A new font set's default name is the first of new-font-set,
//! new-font-set-2 and on that no font set has: one the draft keeps, one
//! the installed font sets' directory or a category folder of the catalog
//! holds, unless the draft removes it, and one that ships with vtium.
//!
//! References:
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 8: New
//!   gives what it makes a default name, typing replaces it whole, and a
//!   name another thing of the same kind has is said and offered for a
//!   rename.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 9: the
//!   TUI and the command run the same code and write the same draft.

use crate::outcome::Fail;
use crate::places::Paths;
use crate::store::{FritChanges, Store};

/// A name being typed: its text, and whether the text is still the name
/// vtium-config offered, which the first character typed replaces.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Typed {
    text: String,
    offered: bool,
}

impl Typed {
    /// The name line opened on `name`, which vtium-config offers.
    pub fn offer(name: impl Into<String>) -> Typed {
        Typed {
            text: name.into(),
            offered: true,
        }
    }

    /// The text typed so far.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether the text is still the name vtium-config offered.
    pub fn offered(&self) -> bool {
        self.offered
    }

    /// The character `c` typed: in place of the offered name, or after
    /// the text the person typed.
    pub fn put(&mut self, c: char) {
        if std::mem::take(&mut self.offered) {
            self.text.clear();
        }
        self.text.push(c);
    }

    /// Backspace: the text's last character erased, and the text the
    /// person's own from then on.
    pub fn erase(&mut self) {
        self.offered = false;
        self.text.pop();
    }

    /// The text offered again, after Enter kept a name that another thing
    /// of the same kind has, so the next character typed replaces it.
    pub fn offer_again(&mut self) {
        self.offered = true;
    }
}

/// The name a copy of `from` starts from, before a number makes it one
/// that nothing of its kind has: `from-copy`.
pub fn copy_of(from: &str) -> String {
    format!("{from}-copy")
}

/// Whether a look of vtium.conf's `text` other than `own` is named
/// `name`.
pub fn another_look_has(text: &str, own: &str, name: &str) -> bool {
    name != own
        && vtium_settings::sections(text.as_bytes())
            .is_some_and(|r| r.parsed.config.looks.iter().any(|l| l.name == name))
}

/// `base`, or the first of `base-2`, `base-3` and on that `taken` does not
/// hold, each short enough to be a font set's name.
pub fn free_font_set(base: &str, taken: impl Fn(&str) -> bool) -> String {
    let base: String = base.chars().take(56).collect();
    std::iter::once(base.clone())
        .chain((2..).map(|n| format!("{base}-{n}")))
        .find(|n| !taken(n))
        .unwrap_or(base)
}

/// The name a new font set has from the moment New makes it: the first
/// of `new-font-set`, `new-font-set-2` and on that `taken` does not hold.
pub fn new_font_set(taken: impl Fn(&str) -> bool) -> String {
    free_font_set(crate::words::NEW_FONT_SET_NAME, taken)
}

/// [`new_font_set`] for `new-frit` without `--name`, in the current
/// draft, or in none when there is no current draft yet; or why the
/// font sets cannot be read.
pub fn new_font_set_in_draft(paths: &Paths) -> Result<String, String> {
    let frits = paths.frits.as_ref().map_err(Clone::clone)?;
    let changes = current_changes().map_err(|fail| fail.text().to_owned())?;
    let installed: std::collections::BTreeSet<String> = crate::switch::frit_files(frits)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    Ok(new_font_set(|name| {
        let listed = installed.contains(name) || changes.kept.contains_key(name);
        (listed && !changes.removed.contains(name))
            || crate::switch::category_file(frits, name).is_some()
    }))
}

/// The font set changes of the current draft, none when there is no
/// current draft yet.
fn current_changes() -> Result<FritChanges, Fail> {
    let store = Store::system()?;
    match store.settings()?.draft {
        Some(draft) if store.read_draft(&draft)?.is_some() => store.frit_changes(&draft),
        _ => Ok(FritChanges::default()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_character_typed_replaces_the_offered_name_whole() {
        let mut t = Typed::offer("new-look");
        for c in "big".chars() {
            t.put(c);
        }
        assert_eq!(t.text(), "big");
        assert!(!t.offered());
    }

    #[test]
    fn backspace_edits_the_offered_name_and_typing_then_adds_to_it() {
        let mut t = Typed::offer("new-look");
        t.erase();
        t.put('s');
        assert_eq!(t.text(), "new-loos");
    }

    #[test]
    fn a_name_offered_again_is_replaced_by_the_next_name_typed() {
        let mut t = Typed::offer("new-look");
        t.put('b');
        t.offer_again();
        t.put('c');
        assert_eq!(t.text(), "c");
    }

    #[test]
    fn another_look_has_a_name_only_when_a_look_other_than_its_own_has_it() {
        let text = "version = 1\n[look big]\nfont-name = mono\n[look new-look]\n";
        assert!(another_look_has(text, "new-look", "big"));
        assert!(!another_look_has(text, "big", "big"));
        assert!(!another_look_has(text, "new-look", "bigger"));
    }
}
