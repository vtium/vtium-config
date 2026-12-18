//! A look's font, picked by its name: the font's state, the font a typed
//! name resolves to, and the one change that gives a look the font.
//!
//! The person names a font, and vtium-config fills each layer below it in
//! the person's place, as one change that one undo step takes back:
//!
//! - The font set: a set that draws what a set made for the font would
//!   draw, or else one made for the font ([`set`]).
//! - The active fonts: the font's Regular, Bold, Italic and Bold Italic,
//!   as the family has them, and the files of the set's layers, and
//!   nothing else ([`names::pick_files`]).
//! - The activations that a pick made in this draft for the look's old
//!   font leave with that font, unless another font set the configuration
//!   uses draws the file. The draft records which activations a pick
//!   made, beside it, so the person's own activations stay. So does a
//!   font set that a pick made for the old font, once nothing uses it.
//! - A built-in look is copied under a name of the person's own first,
//!   once in a draft, and the change goes into the copy. Where the
//!   console's display group drew the built-in look, it gets the copy in
//!   the same change, so the font reaches the console
//!   ([`crate::look::copy_for`]).
//!
//! The TUI's font picker and `vtium-config look set --font` run this same
//! code ([`Picker::pick`]), so both say the same words and write the same
//! draft.
//!
//! References:
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "What vtium-config does behind the task": the font set, the active fonts and the state of each font.
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, decisions 3, 4, 5 and 10: reuse or make a set, the four faces, the old font's activations leaving, and a built-in look copied on its first change.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 9: every action has a command, and both run the same code.

pub mod names;
pub mod own;
pub mod set;
pub mod shared;
pub mod state;
pub mod words;

use std::path::{Path, PathBuf};

use crate::batch::Change as Batch;
use crate::document::{ConfEdit, Document, Edit, FontSetEdit, Made};
use crate::fontset::change::Sets;
use crate::fontuse::{Machine, State, Used, copy_of, judge};
use crate::outline::family_key;

pub use names::{Family, NamedFile, Resolved, resolve};
pub use state::{FontState, font_state, state_of};

/// Where a `font-name` is: the top level of vtium.conf, which each look
/// that names no font of its own draws, or the look of this name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose<'a> {
    Top,
    Look(&'a str),
}

/// What a pick reads: the open document, the font sets' directory, the
/// machine the font states are judged on, and the installed fonts by
/// their names.
pub struct Picker<'a> {
    pub document: &'a Document,
    /// The font sets' directory, `None` where there is none.
    pub frits: Option<&'a Path>,
    pub machine: &'a Machine<'a>,
    /// Every installed font file, with the family names it carries.
    pub files: &'a [NamedFile],
    /// The console's display group, which gets the copy of a built-in
    /// look it draws ([`crate::look::copy_for`]); `None` where no display
    /// group is known to be the console's.
    pub console: Option<&'a str>,
}

impl Picker<'_> {
    /// The installed families, as the picker lists them.
    pub fn families(&self) -> Vec<Family> {
        names::families(self.files)
    }

    /// The family the typed name `typed` names, as [`names::resolve`]
    /// finds it, a kbd console font in kbd's folders first.
    pub fn resolve(&self, typed: &str) -> Resolved {
        let kbd = |name: &str| self.kbd(name);
        names::resolve(typed, &self.families(), &kbd)
    }

    /// The kbd console font `name` in kbd's folders, as the font helper
    /// finds one.
    fn kbd(&self, name: &str) -> Option<PathBuf> {
        use crate::sources::{FONT_SUFFIXES, find};
        find(name, self.machine.kbd_dirs, "consolefonts", &FONT_SUFFIXES)
    }

    /// The files of `family` that a pick activates.
    pub fn pick_files(&self, family: &Family) -> Vec<PathBuf> {
        if family.kbd {
            return family.files.clone();
        }
        names::pick_files(family, self.files)
    }

    /// The state of `family`, from the files a pick of it activates, with
    /// the document's changes to the active resources.
    pub fn state(&self, family: &Family) -> FontState {
        font_state(
            &self.pick_files(family),
            &self.document.content().active,
            self.machine,
        )
    }

    /// The files the source spelled `spelling` draws from, installed:
    /// every file of a family that a `font:` source names, a font file by
    /// its path, or a kbd console font by its name. A built-in font, and
    /// the console's own fonts, need no file, and give none. `None` for a
    /// source whose font is not installed.
    fn source_files(&self, spelling: &str) -> Option<Vec<PathBuf>> {
        let (kind, rest) = spelling.split_once(':')?;
        match kind {
            "font" => {
                let key = family_key(rest);
                let files: Vec<PathBuf> = self
                    .files
                    .iter()
                    .filter(|f| f.families.iter().any(|n| family_key(n) == key))
                    .map(|f| f.path.clone())
                    .collect();
                if files.is_empty() {
                    self.kbd(rest).map(|p| vec![p])
                } else {
                    Some(files)
                }
            }
            "file" | "bdf" | "hex" | "outline" => {
                let path = PathBuf::from(rest);
                (self.machine.fonts.file(&path).is_some() || path.exists()).then(|| vec![path])
            }
            "kbd" => self.kbd(rest).map(|p| vec![p]),
            _ => Some(Vec::new()),
        }
    }

    /// The files of the layer `name` that a set made for a font draws,
    /// where every font of the layer is installed; `None` where the layer
    /// is not in the layers' folder, does not read, or names a font that
    /// is not installed.
    fn layer_files(&self, name: &str) -> Option<Vec<PathBuf>> {
        let layers = self.machine.layers?;
        let text = crate::frit::read_layer(layers, name).ok()??;
        let mut files = Vec::new();
        for spelling in set::sources(&text) {
            files.extend(self.source_files(&spelling)?);
        }
        Some(files)
    }

    /// The one change that gives the look `look` the font `family`, at
    /// `size` points where one is given, with what the message row says
    /// once it is made; or why not: the configuration has no such look,
    /// the font is in the person's home folder, or no font set can name
    /// the font. See the module's comment for what the change holds.
    pub fn pick(&self, look: &str, family: &Family, size: Option<&str>) -> Result<Made, String> {
        self.pick_for(Whose::Look(look), family, size)
    }

    /// The one change that gives the top level of vtium.conf the font
    /// `family`, which each look that names no font of its own draws, at
    /// `size` points where one is given, as [`Picker::pick`] gives a look
    /// its font; or why not.
    pub fn pick_top(&self, family: &Family, size: Option<&str>) -> Result<Made, String> {
        self.pick_for(Whose::Top, family, size)
    }

    /// Whether the value `value` of a `font-name` names a font set that
    /// the console loads with the document's font set changes: a reserved
    /// name, a font set file by its path, a font set the document sees,
    /// one that ships with vtium and the document does not remove, or a
    /// kbd console font, which the console makes a font set of on the fly.
    pub fn names_a_set(&self, value: &str) -> bool {
        let sets = Sets::new(self.document, self.frits);
        value.starts_with('/')
            || crate::frit::RESERVED.contains(&value)
            || sets.text(value).is_some()
            || (sets.ships(value) && !sets.removed(value))
            || self.kbd(value).is_some()
    }

    /// What the value `value` of a `font-name` names, where it names no
    /// font set ([`Picker::names_a_set`]): the installed font of that
    /// name, the fonts of that name where it names more than one, or the
    /// closest. `None` where it names a font set.
    pub fn named(&self, value: &str) -> Option<Resolved> {
        (!self.names_a_set(value)).then(|| self.resolve(value))
    }

    /// Each `font-name` of the document that names no font set, by the
    /// look it is for, `None` for the top level's, with its value, in the
    /// file's order: the top level's, then each look's own.
    pub fn unpicked(&self) -> Vec<(Option<String>, String)> {
        let text = self.document.text();
        let top = vtium_settings::setting(text, vtium_settings::keys::FONT_NAME.name)
            .map(|value| (None, value));
        let looks = crate::look::looks(text)
            .into_iter()
            .filter(|l| l.section)
            .filter_map(|l| Some((Some(l.name), l.font_set?)));
        top.into_iter()
            .chain(looks)
            .filter(|(_, value)| !self.names_a_set(value))
            .collect()
    }

    /// The pick of the font that `value`, the `font-name` of the look
    /// `look`, or of the top level for `None`, names, where it names one
    /// installed font and no font set ([`Picker::named`]). `Some(Err)`
    /// says why not: the pick refuses, or more than one installed font has
    /// the name. `None` where the value names a font set or no installed
    /// font.
    pub fn pick_named(&self, look: Option<&str>, value: &str) -> Option<Result<Made, String>> {
        match self.named(value)? {
            Resolved::One(family) => Some(match look {
                Some(look) => self.pick(look, &family, None),
                None => self.pick_top(&family, None),
            }),
            Resolved::Several(families) => {
                let names: Vec<&str> = families.iter().map(|f| f.name.as_str()).collect();
                Some(Err(words::more_than_one_in_draft(value, &names.join(", "))))
            }
            Resolved::Closest(_) => None,
        }
    }

    /// [`Picker::pick`] and [`Picker::pick_top`], for the look or the top
    /// level that `whose` names.
    fn pick_for(
        &self,
        whose: Whose<'_>,
        family: &Family,
        size: Option<&str>,
    ) -> Result<Made, String> {
        let text = self.document.text();
        let changes = &self.document.content().active;
        let mut conf: Vec<ConfEdit> = Vec::new();
        let mut said: Vec<String> = Vec::new();
        // the look the change goes into, `None` for the top level
        let target: Option<String> = match whose {
            Whose::Look(look) => {
                if crate::look::look(text, look).is_none() {
                    return Err(crate::look::words::no_such_look(look));
                }
                let base = self.document.content().base.text.as_deref();
                match crate::look::copy_for(text, base, look, self.console)? {
                    Some(copy) => {
                        conf.extend(copy.edits);
                        said.push(words::built_in_copied(
                            look,
                            &copy.name,
                            copy.console.as_deref(),
                        ));
                        Some(copy.name)
                    }
                    None => Some(look.to_owned()),
                }
            }
            Whose::Top => None,
        };
        let picked = self.pick_files(family);
        let states: Vec<(PathBuf, State)> = picked
            .iter()
            .map(|p| (p.clone(), judge(p, changes, self.machine)))
            .collect();
        if states
            .iter()
            .all(|(_, s)| matches!(s, State::FailsTrust { own: true, .. }))
            && !states.is_empty()
        {
            return Err(words::in_home_folder(&family.name));
        }
        let sets = Sets::new(self.document, self.frits);
        let regular = picked
            .first()
            .ok_or_else(|| words::no_font_named(&family.name))?;
        let spelling =
            set::spelling(family, regular).ok_or_else(|| words::no_font_named(&family.name))?;
        // the set made for the font, with the layers whose fonts are all
        // installed, which a set that fits draws as well
        let mut draws: Vec<PathBuf> = picked.clone();
        let mut layers = Vec::new();
        for layer in set::layers_for(family) {
            if let Some(files) = self.layer_files(layer) {
                draws.extend(files);
                layers.push(layer);
            }
        }
        let name = sets.free(&set::slug(&family.name));
        let made = set::made_text(&name, family, &spelling, &layers);
        let mut edits: Vec<Edit> = Vec::new();
        let set_name = match set::fitting(&sets, family, &made) {
            Some(name) => name,
            None => {
                if let Some(why) = sets.unreadable(&name, &made) {
                    return Err(why);
                }
                edits.push(Edit::FontSet {
                    frit: name.clone(),
                    edit: FontSetEdit::Keep(made),
                });
                name
            }
        };
        // the files the look draws that vtium does not draw yet, each by
        // the system copy that stands for a font of the person's own
        let mut activate: Vec<PathBuf> = Vec::new();
        for path in &draws {
            if judge(path, changes, self.machine) != State::NotActive {
                continue;
            }
            let file = copy_of(path, changes, self.machine).unwrap_or_else(|| path.clone());
            if !activate.contains(&file) {
                activate.push(file);
            }
        }
        edits.extend(activate.iter().map(|path| Edit::Active {
            path: path.clone(),
            change: Some(Batch::Activate),
        }));
        if !activate.is_empty() {
            edits.push(Edit::Picked(activate.clone()));
        }
        let keys = std::iter::once((vtium_settings::keys::FONT_NAME.name, set_name.clone()))
            .chain(size.map(|s| (vtium_settings::keys::FONT_SIZE.name, s.to_owned())));
        for (key, value) in keys {
            conf.push(match &target {
                Some(look) => ConfEdit::LookKey {
                    name: look.clone(),
                    key,
                    value: Some(value),
                },
                None => ConfEdit::Top {
                    key,
                    value: Some(value),
                },
            });
        }
        edits.push(Edit::Conf(conf));
        // a copy of a built-in look draws no old font of its own
        if target.as_deref()
            == match whose {
                Whose::Look(look) => Some(look),
                Whose::Top => None,
            }
        {
            edits.extend(self.old_font_leaves(whose, &set_name, &draws, &activate));
        }
        let (said_first, change_name) = match &target {
            Some(look) => {
                let size = size
                    .map(str::to_owned)
                    .or_else(|| crate::look::look(text, look).and_then(|l| l.size));
                (
                    words::look_uses(look, &family.name, size.as_deref()),
                    words::font_of_look(look, &family.name),
                )
            }
            None => (
                words::looks_use(&family.name, size),
                words::font_of_looks(&family.name),
            ),
        };
        said.insert(0, said_first);
        Ok(Made {
            change: crate::document::Change::new(change_name, Edit::All(edits)),
            said: said.join(" "),
        })
    }

    /// The edits that take the old font of the look `look`, or of the top
    /// level, out of the draft, once it draws the font set `new` from the files
    /// `draws`, which `activate` activates: each activation that a pick
    /// made in this draft ([`crate::document::Content::picked`]) for a file
    /// of the old font set, which no other user of a font set of the
    /// configuration draws and the new font does not draw, goes back to
    /// the installed batch's own, and where the file is the system copy of
    /// a font of the person's own that the draft installs, the install
    /// leaves with it; and the old set, where a pick made it in this draft
    /// and no other line of vtium.conf names it, leaves the draft. An
    /// activation the person made with Space, and one the installed batch
    /// holds, stay.
    fn old_font_leaves(
        &self,
        whose: Whose<'_>,
        new: &str,
        draws: &[PathBuf],
        activate: &[PathBuf],
    ) -> Vec<Edit> {
        let text = self.document.text();
        let font_name = vtium_settings::keys::FONT_NAME.name;
        let old = match whose {
            Whose::Look(look) => crate::look::look(text, look).and_then(|l| l.font_set),
            Whose::Top => vtium_settings::setting(text, font_name),
        };
        let Some(old) = old else {
            return Vec::new();
        };
        // whether a user of a font draws it through this font-name: the
        // look itself, or for the top level, the top level and each look
        // that names no font of its own
        let through = |user: &crate::fontuse::User| match (whose, user.look.as_deref()) {
            (Whose::Look(look), Some(l)) => l == look,
            (Whose::Look(_), None) => false,
            (Whose::Top, None) => true,
            (Whose::Top, Some(l)) => {
                crate::look::look(text, l).is_some_and(|l| l.font_set.is_none())
            }
        };
        if old == new {
            return Vec::new();
        }
        let changes = &self.document.content().active;
        let picked = &self.document.content().picked;
        let used = Used::of(self.document, self.machine);
        let mut out: Vec<Edit> = Vec::new();
        for font in &used.fonts {
            let users = &font.users;
            let only_this =
                !users.is_empty() && users.iter().all(|u| through(u) && u.font_set == old);
            let Some(path) = font.copy.as_ref().or(font.path.as_ref()) else {
                continue;
            };
            if only_this
                && changes.get(path) == Some(Batch::Activate)
                && picked.contains(path)
                && !self.machine.view.batch().holds(path)
                && !draws.contains(path)
                && !activate.contains(path)
            {
                out.push(Edit::Active {
                    path: path.clone(),
                    change: None,
                });
                // a pick that installed a font of the person's own for
                // everyone activated the installed copy, and the install
                // leaves with that activation, so Save copies nothing
                if let Some((source, _)) = changes.installs().find(|(_, target)| *target == path) {
                    out.push(Edit::Install {
                        source: source.to_path_buf(),
                        target: None,
                    });
                }
            }
        }
        let sets = &self.document.content().font_sets;
        let (top, looks) = Sets::new(self.document, self.frits).named_by(&old);
        let only_here = match whose {
            Whose::Look(look) => !top && looks.iter().all(|l| l == look),
            Whose::Top => top && looks.is_empty(),
        };
        if let Some(old_text) = sets.kept.get(&old)
            && !self.document.installed().frits.contains_key(&old)
            && set::made_by_pick(&old, old_text)
            && only_here
        {
            out.push(Edit::FontSet {
                frit: old,
                edit: FontSetEdit::Forget,
            });
        }
        out
    }
}
