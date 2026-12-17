//! A font set's copy, rename and edit, as the Looks tab's `c`, `F2` and
//! the form's last row make them, and as `vtium-config copy-frit`,
//! `rename-frit` and `edit-frit` make them through the same code. Each is
//! one change of the document, and each says the same sentence once it
//! is made.
//!
//! A copy writes the set's text under the new name. A rename writes it
//! under the new name, takes the old one away, and moves each `font-name`
//! line of vtium.conf that named the old name to the new one, in one
//! change. An edit writes the changed text in place of a font set of the
//! person's own. A name a font set cannot have, a built-in font's, and a
//! name some font set has already are refused, and so is a text vtium's
//! reader refuses. A set that ships with vtium sits in a category folder
//! of the font sets' directory and is never renamed or changed in place.
//!
//! References:
//! - ADR-1403 D11, its note of 2026-11-29: Edit, Copy and Rename on a font set.
//! - ADR-1403 D8, "Every font set change is kept at once": a font set change is a change of the document.
//! - ADR-1204 D9: the sets vtium ships sit in the category folders, and a name stays unique across them.
//! - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): every action has a command, and both run the same code.

use std::collections::BTreeSet;
use std::path::Path;

use super::words;
use crate::document::{Change, ConfEdit, Document, Edit, FontSetEdit, Made};
use crate::ui::Shared;

/// The font sets a document sees: those installed in the font sets'
/// directory `frits` and those the document adds, changes or removes.
#[derive(Clone, Copy, Debug)]
pub struct Sets<'a> {
    document: &'a Document,
    frits: Option<&'a Path>,
}

impl<'a> Sets<'a> {
    /// The font sets of `document`, whose installed sets lie in `frits`.
    pub fn new(document: &'a Document, frits: Option<&'a Path>) -> Sets<'a> {
        Sets { document, frits }
    }

    /// The font sets of the TUI's open document.
    pub fn of(shared: &'a Shared) -> Sets<'a> {
        Sets::new(shared.document(), super::frits_dir(shared))
    }

    /// The font set `name`'s text, as the document holds it: the
    /// document's own where it adds or changes the set, else the installed
    /// set unless the document removes it.
    pub fn text(&self, name: &str) -> Option<&'a [u8]> {
        let sets = &self.document.content().font_sets;
        match sets.kept.get(name) {
            Some(text) => Some(text.as_bytes()),
            None if sets.removed.contains(name) => None,
            None => self.document.installed().frits.get(name).map(Vec::as_slice),
        }
    }

    /// The font sets the document sees, by name, in order: the installed
    /// ones and those the document adds.
    pub fn names(&self) -> Vec<String> {
        let mut names: BTreeSet<String> = self.document.installed().frits.keys().cloned().collect();
        names.extend(self.document.content().font_sets.kept.keys().cloned());
        names.into_iter().collect()
    }

    /// Whether the font set `name` ships with vtium: a set in a category
    /// folder of the font sets' directory.
    pub fn ships(&self, name: &str) -> bool {
        self.frits
            .is_some_and(|dir| crate::switch::category_file(dir, name).is_some())
    }

    /// Whether the document removes the font set `name` at the next save.
    pub fn removed(&self, name: &str) -> bool {
        self.document.content().font_sets.removed.contains(name)
    }

    /// Why `name` cannot name a font set the document adds, `None` where
    /// it can: a font set of that name is in the list already, or one
    /// that ships with vtium holds it, which vtium-config never replaces.
    pub fn taken(&self, name: &str) -> Option<String> {
        let listed = self.names().iter().any(|n| n == name) && !self.removed(name);
        (listed || self.ships(name)).then(|| words::set_taken(name))
    }

    /// `base`, or the first of `base-2`, `base-3` and so on that no font
    /// set has, each short enough to be a font set's name.
    pub fn free(&self, base: &str) -> String {
        let base: String = base.chars().take(56).collect();
        std::iter::once(base.clone())
            .chain((2..).map(|n| format!("{base}-{n}")))
            .find(|n| self.taken(n).is_none())
            .unwrap_or(base)
    }

    /// The name vtium-config offers for a copy of the font set `from`.
    pub fn copy_name(&self, from: &str) -> String {
        self.free(&crate::names::copy_of(from))
    }

    /// Why the font set `name` with the text `text` cannot go into the
    /// document, `None` where it can: the name is one a font set cannot
    /// have, the installed set of that name is not text, or vtium's reader
    /// refuses the text.
    pub fn unreadable(&self, name: &str, text: &str) -> Option<String> {
        if bad_name(name) {
            return Some(words::BAD_NAME.to_owned());
        }
        if self
            .document
            .installed()
            .frits
            .get(name)
            .is_some_and(|b| std::str::from_utf8(b).is_err())
        {
            return Some(words::replaces_binary(name));
        }
        let file = Path::new(name).with_extension("vtfrit");
        vtium_font_helper::frit::Frit::parse(text.as_bytes(), &file, name)
            .err()
            .map(|e| words::does_not_read(&e.why))
    }

    /// Why a font set the document adds cannot take the name `name`,
    /// `None` where it can.
    fn new_name(&self, name: &str) -> Option<String> {
        if bad_name(name) {
            return Some(words::BAD_NAME.to_owned());
        }
        self.taken(name)
    }

    /// The text of the font set `name`, or why it cannot be read.
    fn read(&self, name: &str) -> Result<&'a str, String> {
        self.text(name)
            .and_then(|b| std::str::from_utf8(b).ok())
            .ok_or_else(|| words::no_such_set(name))
    }

    /// The lines of vtium.conf that name the font set `name`: whether the
    /// top level's `font-name` does, and each look whose own `font-name`
    /// does.
    pub fn named_by(&self, name: &str) -> (bool, Vec<String>) {
        let text = self.document.text();
        let key = vtium_settings::keys::FONT_NAME.name;
        let top = vtium_settings::setting(text, key).is_some_and(|v| v == name);
        let looks = crate::look::looks(text)
            .into_iter()
            .filter(|l| l.font_set.as_deref() == Some(name))
            .map(|l| l.name)
            .collect();
        (top, looks)
    }

    /// The copy of the font set `from` as the font set `name`, as one
    /// change; or why not.
    pub fn copy(&self, from: &str, name: &str) -> Result<Made, String> {
        let text = self.read(from)?;
        if let Some(why) = self.new_name(name) {
            return Err(why);
        }
        Ok(Made {
            change: Change::new(
                words::set_copied(from, name),
                Edit::FontSet {
                    frit: name.to_owned(),
                    edit: FontSetEdit::Keep(super::renamed(text, name)),
                },
            ),
            said: words::copied(from, name),
        })
    }

    /// The font set `old` of the person's own under the name `new`, with
    /// each line of vtium.conf that named it, as one change; `None` where
    /// `new` is the name it has; or why not.
    pub fn rename(&self, old: &str, new: &str) -> Result<Option<Made>, String> {
        if self.ships(old) {
            return Err(words::cannot_rename_shipped_set(old));
        }
        if self.removed(old) {
            return Err(words::cannot_rename_removed_set(old));
        }
        let text = self.read(old)?;
        if old == new {
            return Ok(None);
        }
        if let Some(why) = self.new_name(new) {
            return Err(why);
        }
        let installed = self.document.installed().frits.contains_key(old);
        let mut edits = vec![
            Edit::FontSet {
                frit: new.to_owned(),
                edit: FontSetEdit::Keep(super::renamed(text, new)),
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
        let (top, looks) = self.named_by(old);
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
        Ok(Some(Made {
            change: Change::new(words::set_renamed(old, new), Edit::All(edits)),
            said: words::renamed(old, new),
        }))
    }

    /// The font set `name` of the person's own with the changed text
    /// `text` in place of its own, as one change; or why not.
    pub fn edit(&self, name: &str, text: &str) -> Result<Made, String> {
        if self.removed(name) {
            return Err(words::cannot_edit_removed_set(name));
        }
        self.read(name)?;
        if self.ships(name) {
            return Err(words::cannot_edit_shipped_set(name));
        }
        if let Some(why) = self.unreadable(name, text) {
            return Err(why);
        }
        Ok(Made {
            change: Change::new(
                words::edited(name),
                Edit::FontSet {
                    frit: name.to_owned(),
                    edit: FontSetEdit::Keep(text.to_owned()),
                },
            ),
            said: words::changed(name),
        })
    }
}

/// Whether `name` is one a font set cannot have: it breaks the rule of a
/// font set's name, or a built-in font has it.
fn bad_name(name: &str) -> bool {
    !vtium_font_helper::frit::valid_name(name) || vtium_font_helper::frit::RESERVED.contains(&name)
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;
    use crate::document::{Content, Installed};

    fn document() -> Document {
        let mut installed = Installed::default();
        installed
            .frits
            .insert("mono".to_owned(), b"name=mono\nsource=font:Mono\n".to_vec());
        let content = Content {
            text: "version = 1\nfont-name = mono\n[look big]\nfont-name = mono\n".to_owned(),
            ..Content::default()
        };
        Document::new("d", content, installed)
    }

    #[test]
    fn a_copy_writes_the_set_under_its_new_name() {
        let doc = document();
        let made = Sets::new(&doc, None).copy("mono", "mine").unwrap();
        assert_eq!(made.said, words::copied("mono", "mine"));
        assert!(matches!(&made.change.edit,
            Edit::FontSet { frit, edit: FontSetEdit::Keep(t) } if frit == "mine" && t.contains("name=mine")));
    }

    #[test]
    fn a_copy_refuses_a_taken_or_bad_name_and_a_set_it_cannot_read() {
        let doc = document();
        let sets = Sets::new(&doc, None);
        assert_eq!(
            sets.copy("mono", "mono").unwrap_err(),
            words::set_taken("mono")
        );
        assert_eq!(sets.copy("mono", "a b").unwrap_err(), words::BAD_NAME);
        assert_eq!(
            sets.copy("none", "x").unwrap_err(),
            words::no_such_set("none")
        );
    }

    #[test]
    fn a_rename_moves_each_line_that_named_the_set() {
        let doc = document();
        let made = Sets::new(&doc, None)
            .rename("mono", "mine")
            .unwrap()
            .unwrap();
        let after = doc
            .content()
            .edited(&made.change.edit, doc.installed())
            .unwrap();
        assert!(after.text.contains("font-name = mine"));
        assert!(!after.text.contains("font-name = mono"));
        assert!(after.font_sets.kept.contains_key("mine"));
        assert!(after.font_sets.removed.contains("mono"));
        assert!(
            Sets::new(&doc, None)
                .rename("mono", "mono")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn an_edit_writes_the_text_in_place_and_refuses_one_that_does_not_read() {
        let doc = document();
        let sets = Sets::new(&doc, None);
        let made = sets.edit("mono", "name=mono\nsource=font:Other\n").unwrap();
        assert_eq!(made.said, words::changed("mono"));
        assert!(sets.edit("mono", "name=mono\nsize=x\n").is_err());
        assert_eq!(
            sets.edit("none", "name=none\n").unwrap_err(),
            words::no_such_set("none")
        );
    }
}
