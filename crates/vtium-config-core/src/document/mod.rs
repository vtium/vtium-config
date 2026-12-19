//! The configuration as the one open document of vtium-config's TUI. A
//! [`Document`] holds the draft's name, its vtium.conf text, its font set
//! changes, its color scheme changes, its changes to the active resources
//! and its base, the installed file it was made from. Every change to it passes
//! [`Documents::change`], which applies the change, writes the draft
//! through a [`Desk`] and records the change as one step of the undo
//! history ([`undo`]), which the desk keeps beside the draft ([`steps`]).
//! So the draft on disk always holds what the screen shows, quitting loses
//! nothing, and a command takes back the same steps as the TUI.
//!
//! The count of changes not saved counts the steps Ctrl+Z would take back
//! one at a time to reach the saved document, so "one change" means one
//! step everywhere it shows. The changes a document opens with, which no
//! undo step holds, count once for each line of what saving changes in
//! the person's words ([`told`]): a look counts once, and so do the
//! activations that follow from it. The count falls to nothing after a
//! save, and whenever saving would change nothing: a fresh install's draft,
//! which holds only the comment vtium-config starts a vtium.conf with,
//! counts as none, since the person made no change. Save's review lists
//! the changes in those words, and its Whole file every line, file and
//! font that saving writes ([`Review`]).
//!
//! References:
//! - ADR-1403 D11, "One flow for every change": the configuration is the one open document, every change edits it and writes the draft, and the top row counts the changes not saved.
//! - ADR-1403 D8, "The draft and the installed file": the draft, its base, its font set folder and its active resources.
//! - ADR-1205 D10, "Where palette files live": the color schemes of the person's own, which the document adds, replaces and removes as it does font sets.
//! - ADR-1206 D3, "The undo history lives in `shared`": every change passes one place, which records it as one step.
//! - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): the draft keeps its undo steps beside it, so the TUI and the commands take back the same steps.
//! - The UI spec's Fonts and looks, decision 9 (docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md): the top row counts the changes the person made, not the lines that differ.

pub mod command_step;
pub mod conf;
pub mod desk;
pub mod loaded;
pub mod steps;
pub mod told;
pub mod undo;
pub mod words;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use vtium_font_helper::outline::family_key;

pub use conf::ConfEdit;
pub use desk::{Desk, InMemory, OnDisk, Version};
pub use undo::{History, Step};

use crate::batch::{self, Changes};
use crate::drafts::FritEdit;
use crate::found::Kind;
use crate::schemes::SchemeChanges;
use crate::store::FritChanges;

/// The installed vtium.conf a draft was made from or saved as.
///
/// References:
/// - ADR-1403 D8, "When the installed file changed on disk": the draft keeps the base's text beside its hash, so Update can merge a change made on disk.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Base {
    /// The SHA-256 of the installed file, `None` when no file was
    /// installed.
    pub hash: Option<String>,
    /// The installed file's text, where the draft keeps it. A draft made
    /// before vtium-config kept the text has only the hash.
    pub text: Option<String>,
}

impl Base {
    /// The base of a draft made from `installed`, the installed file's
    /// text or `None` when there is none: its hash and its text.
    pub fn of(installed: Option<&str>) -> Base {
        Base {
            hash: installed.map(|t| crate::store::hash(t.as_bytes())),
            text: installed.map(str::to_owned),
        }
    }
}

/// What is installed now, which the document counts its changes against:
/// the installed vtium.conf, the installed font sets and the installed
/// color schemes of the person's own.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Installed {
    /// The installed vtium.conf's text, `None` when none is installed.
    pub text: Option<String>,
    /// Each font set installed in the font sets' directory, by its name,
    /// as its bytes.
    pub frits: BTreeMap<String, Vec<u8>>,
    /// Each color scheme installed in the administrator's palette folder,
    /// by its name, as its bytes ([`crate::schemes::installed`]).
    pub schemes: BTreeMap<String, Vec<u8>>,
}

impl Installed {
    /// Would Save leave every file and activation as it is? Comparing
    /// the lines directly avoids building a diff for each undo step.
    fn matches(&self, name: &str, content: &Content) -> bool {
        let text = self.text.as_deref().unwrap_or_default();
        if !content.active.is_empty()
            || !(content.text.lines().eq(text.lines())
                || (self.text.is_none() && content.text == crate::drafts::HEADER))
        {
            return false;
        }
        let (font_sets, schemes) = self.file_changes(name, content);
        font_sets.is_empty() && schemes.is_empty()
    }

    fn file_changes(
        &self,
        name: &str,
        content: &Content,
    ) -> (
        Vec<crate::drafts::FritChange>,
        Vec<crate::schemes::SchemeChange>,
    ) {
        let (font_sets, _) =
            crate::drafts::frit_changes(name, &content.font_sets, Path::new(""), |path: &Path| {
                let name = path.file_stem()?.to_str()?;
                self.frits.get(name).cloned()
            });
        let schemes = crate::schemes::changes(&content.schemes, Path::new(""), |path: &Path| {
            let name = path.file_name()?.to_str()?;
            let name = name.strip_suffix(vtium_settings::palette::SUFFIX)?;
            self.schemes.get(name).cloned()
        });
        (font_sets, schemes)
    }
}

/// What a document holds at one moment, which each step of the undo
/// history keeps before and after its change.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Content {
    /// vtium.conf's text.
    pub text: String,
    /// The font sets the draft adds, replaces and removes, as its folder
    /// `NAME.frits/` keeps them.
    pub font_sets: FritChanges,
    /// The color schemes of the person's own that the draft adds,
    /// replaces and removes, as its folder `NAME.palettes/` keeps them.
    pub schemes: SchemeChanges,
    /// The draft's changes to the active resources, the active fonts among
    /// them, as `NAME.batch` keeps them.
    pub active: Changes,
    /// `NAME.picked` records the changes a font pick can take back. It
    /// lists the target of each activation and the source of each install.
    /// A pick can activate a file the person already asked to install,
    /// so changing the font then undoes only the activation.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, decision 5: the activations a pick made leave with the look's old font, and the person's own and the installed ones stay.
    pub picked: std::collections::BTreeSet<PathBuf>,
    /// The installed file the draft was made from or saved as.
    pub base: Base,
}

/// A change to one font set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FontSetEdit {
    /// The document adds or replaces the font set, with this text.
    Keep(String),
    /// The document removes the installed font set.
    Remove,
    /// The document no longer changes the font set.
    Forget,
}

/// A change to one color scheme of the person's own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SchemeEdit {
    /// The document adds or replaces the scheme, with this text.
    Keep(String),
    /// The document removes the installed scheme.
    Remove,
    /// The document no longer changes the scheme.
    Forget,
}

/// What one change does to the document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    /// Makes these edits to vtium.conf, in order, through the operations
    /// that the `vtium config` commands call.
    Conf(Vec<ConfEdit>),
    /// Puts this text in place of vtium.conf's: Edit as text, a version
    /// from History, or Update's merge.
    Text(String),
    /// Changes the font set `frit`.
    FontSet { frit: String, edit: FontSetEdit },
    /// Changes the color scheme `scheme` of the person's own. A new
    /// scheme draws only once it is active, so New and Copy make this
    /// change with an [`Edit::Active`] for the scheme's file in one
    /// [`Edit::All`].
    Scheme { scheme: String, edit: SchemeEdit },
    /// Makes `change` the document's change to the resource at `path`, or
    /// takes its change back with `None`. The tab that asks has already
    /// found that the change changes something: an activation of a
    /// resource that is active is no change. The path leaves
    /// [`Content::picked`], since the change is no longer the one a pick
    /// made.
    Active {
        path: PathBuf,
        change: Option<batch::Change>,
    },
    /// Records the paths a font pick activates or installs ([`Content::picked`]).
    Picked(Vec<PathBuf>),
    /// Makes the document install the font of the person's own at
    /// `source` as a system font at `target`, or takes that install back
    /// with `None`. Save copies the font with the draft's other files, so
    /// an [`Edit::Active`] for `target` in the same [`Edit::All`] installs
    /// and activates the font as one change.
    Install {
        source: PathBuf,
        target: Option<PathBuf>,
    },
    /// Drops every font set change, every color scheme change and every
    /// change to the active resources, as Revert to saved does.
    Drop,
    /// Records this installed file as the base, as Update, Overwrite and
    /// Revert do on the screen for a file changed on disk.
    Base(Base),
    /// Puts this draft in place of everything the document holds: its
    /// vtium.conf, its font set and color scheme changes, its changes to
    /// the active resources and its base. Save's review and Quit and
    /// discard take in a draft so where a command changed any of them.
    Draft(Box<Content>),
    /// Makes these edits in order, as one change.
    All(Vec<Edit>),
}

impl Edit {
    /// Whether the edit changes keys of vtium.conf, whose change the words
    /// of Save's review can name: an edit of vtium.conf through the
    /// commands' operations, alone or with changes to the resources. A
    /// text put in place of vtium.conf, a draft taken in, a base, and a
    /// drop of every change keep their own names, such as Revert to saved.
    fn names_keys(&self) -> bool {
        match self {
            Edit::Conf(_) => true,
            Edit::All(edits) => {
                edits.iter().any(|e| matches!(e, Edit::Conf(_)))
                    && edits.iter().all(|e| {
                        !matches!(
                            e,
                            Edit::Text(_) | Edit::Draft(_) | Edit::Base(_) | Edit::Drop
                        )
                    })
            }
            _ => false,
        }
    }
}

/// The family the font set `set` draws its text in, where a `font:`
/// source of the set names one: the set as `content` holds it, or else as
/// `installed` holds it. Save's review and a step's name name a look's
/// font by it.
fn set_font(content: &Content, installed: &Installed, set: &str) -> Option<String> {
    let text = match content.font_sets.kept.get(set) {
        Some(text) => text.clone(),
        None => String::from_utf8_lossy(installed.frits.get(set)?).into_owned(),
    };
    crate::fontset::parts(&text)
        .blocks
        .iter()
        .find_map(|block| match block {
            crate::fontset::Block::Source { spelling, .. } => {
                spelling.strip_prefix("font:").map(|f| f.trim().to_owned())
            }
            crate::fontset::Block::Layer(_) => None,
        })
}

/// One change to the document: what it does, and its name, which the
/// message line and the File menu show, as `font-size = 11 in My-Look`.
/// A change to the keys of vtium.conf is named in the words of Save's
/// review once it is made ([`told::step_name`]), so the name it is made
/// with stands where those words do not name it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub name: String,
    pub edit: Edit,
}

impl Change {
    pub fn new(name: impl Into<String>, edit: Edit) -> Change {
        Change {
            name: name.into(),
            edit,
        }
    }
}

/// A change an action makes, with the sentence said of it once it is
/// made: the TUI puts it on the message line, and the command that runs
/// the same action prints it.
///
/// References:
/// - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): the TUI and the command write the same draft and say the same words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    pub change: Change,
    pub said: String,
}

/// What saving the document changes, as Save's review lists it: the lines
/// of vtium.conf that differ from the installed file, then the font sets,
/// the color schemes and the active resources the document changes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Review {
    /// The lines of vtium.conf that differ, a line changed in place
    /// counted once.
    pub lines: Vec<crate::draft::Change>,
    /// Each font set the save adds, replaces or removes, in the order of
    /// their names.
    pub font_sets: Vec<(String, FritEdit)>,
    /// Each color scheme of the person's own that the save adds, replaces
    /// or removes, in the order of their names.
    pub schemes: Vec<(String, FritEdit)>,
    /// Each resource the save activates or deactivates, in the order the
    /// changes were made.
    pub active: Vec<(PathBuf, batch::Change)>,
    /// Each font of the person's own the save installs as a system font,
    /// with the path it installs the font at, in the order they were made.
    pub installs: Vec<(PathBuf, PathBuf)>,
}

impl Review {
    /// The resources the save activates or deactivates, grouped by their
    /// kind in the order of [`Kind::ALL`], each group in the order the
    /// changes were made. A kind the save does not change has no group.
    /// The kind is told by the path alone ([`crate::batch::named`]), so a
    /// screen draws the groups without reading a file.
    pub fn activations(&self) -> Vec<Activations<'_>> {
        Kind::ALL
            .into_iter()
            .map(|kind| Activations {
                kind,
                changes: self
                    .active
                    .iter()
                    .filter(|(path, _)| crate::batch::named(path) == kind)
                    .collect(),
            })
            .filter(|group| !group.changes.is_empty())
            .collect()
    }

    /// How many lines, files and fonts saving writes, as the review lists
    /// them.
    pub fn count(&self) -> usize {
        self.lines
            .len()
            .saturating_add(self.font_sets.len())
            .saturating_add(self.schemes.len())
            .saturating_add(self.active.len())
            .saturating_add(self.installs.len())
    }
}

/// One group of what [`Review::activations`] gives: the activations and
/// deactivations of one kind of resource.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Activations<'a> {
    pub kind: Kind,
    pub changes: Vec<&'a (PathBuf, batch::Change)>,
}

/// The open configuration: the draft's name, what it holds, and what is
/// installed now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    name: String,
    content: Content,
    installed: Installed,
    /// Whether saving would change anything, worked out again after each
    /// change, so the top row reads it without comparing the files on
    /// every frame.
    differs: bool,
    /// How many Undo steps the document is from the saved one, which the
    /// undo history keeps ([`History::away`]).
    away: usize,
}

impl Document {
    /// The draft `name`, holding `content`, against `installed`.
    pub fn new(name: impl Into<String>, content: Content, installed: Installed) -> Document {
        let mut document = Document {
            name: name.into(),
            content,
            installed,
            differs: false,
            away: 0,
        };
        document.differs = document.differs();
        document.away = History::opened(document.changes_named()).away();
        document
    }

    /// The draft's name, which the top row shows as the document's.
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn content(&self) -> &Content {
        &self.content
    }

    /// vtium.conf's text.
    pub fn text(&self) -> &str {
        &self.content.text
    }

    pub fn installed(&self) -> &Installed {
        &self.installed
    }

    /// The count not saved, which the top row shows beside ● and the quit
    /// question names: the Undo steps between the document and the saved
    /// one, at least one while saving would change anything, and none
    /// while it would change nothing.
    pub fn count(&self) -> usize {
        if self.differs { self.away.max(1) } else { 0 }
    }

    /// Whether the document holds a change that is not saved, which ●
    /// marks.
    pub fn changed(&self) -> bool {
        self.differs
    }

    /// Whether saving would change anything. A draft that holds only the
    /// comment vtium-config starts a vtium.conf with, while none is
    /// installed, changes nothing the person made, so it counts as no
    /// change.
    fn differs(&self) -> bool {
        !self.installed.matches(&self.name, &self.content)
    }

    fn recount(&mut self, history: &mut History) {
        history.recount(|content| self.installed.matches(&self.name, content));
        self.away = history.away();
    }

    /// What saving the document changes against the installed file.
    ///
    /// References:
    /// - ADR-1403 D8, "A draft's font set changes": a font set with the installed text is no change, and a removal of a font set that is not installed removes nothing. A color scheme counts the same way.
    pub fn review(&self) -> Review {
        let installed = self.installed.text.as_deref().unwrap_or_default();
        let (font_sets, schemes) = self.installed.file_changes(&self.name, &self.content);
        Review {
            lines: crate::draft::changes(installed, &self.content.text),
            font_sets: font_sets
                .iter()
                .map(|c| (c.name.clone(), c.edit()))
                .collect(),
            schemes: schemes.iter().map(|c| (c.name.clone(), c.edit())).collect(),
            active: self
                .content
                .active
                .iter()
                .map(|(p, c)| (p.to_path_buf(), c))
                .collect(),
            installs: self
                .content
                .active
                .installs()
                .map(|(s, t)| (s.to_path_buf(), t.to_path_buf()))
                .collect(),
        }
    }

    /// The name of each change not saved that the document holds, where
    /// saving would change anything: each line of what saving changes in
    /// the person's words ([`Document::told`]), so a look that a command
    /// made counts once, however many lines of vtium.conf it writes, and
    /// the activations that follow count as one. A document that opens
    /// with changes not saved, which a command or a stopped run left in
    /// the draft with no undo step, counts and names them this way, since
    /// no step of this run made them.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 1:
    ///   vtium-config opens with the changes a command or a stopped run
    ///   left in the draft, and the top row counts them.
    /// - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md,
    ///   decision 9: the top row counts the changes the person made, not
    ///   the lines that differ.
    pub fn changes_named(&self) -> Vec<String> {
        if !self.differs {
            return Vec::new();
        }
        self.told().lines()
    }

    /// What saving the document changes against the installed file, in
    /// the person's words, as Save's review lists it: a sentence for each
    /// change to vtium.conf, then the lines that count the activations and
    /// the files Save installs ([`told`]). A look's font is named by the
    /// family its font set draws the text in, where a `font:` source of
    /// the set names one.
    pub fn told(&self) -> told::Told {
        let installed = self.installed.text.as_deref().unwrap_or_default();
        let font_of = |set: &str| set_font(&self.content, &self.installed, set);
        told::told(installed, &self.content.text, &self.review(), &font_of)
    }

    /// Puts `content` in place and counts its unsaved steps.
    fn set(&mut self, content: Content, history: &mut History) {
        self.content = content;
        self.differs = self.differs();
        self.recount(history);
    }
}

/// The most lines of vtium.conf that the name of a command's step names
/// one by one ([`Content::changes_from`]).
const NAMED_LINES_MAX: usize = 3;

/// The name of each line of `lines`, the lines of vtium.conf that differ
/// in `text` from a text before it, with the section of `text` it sits
/// in: as the question before quitting names a line not saved.
fn line_names(text: &str, lines: &[crate::draft::Change]) -> Vec<String> {
    let all: Vec<&str> = text.lines().collect();
    let section = |line: usize| {
        all.get(..line.saturating_sub(1).min(all.len()))
            .unwrap_or_default()
            .iter()
            .rev()
            .find_map(|l| {
                let l = l.trim();
                l.strip_prefix('[')
                    .and_then(|l| l.strip_suffix(']'))
                    .map(str::to_owned)
            })
    };
    lines
        .iter()
        .filter_map(|change| {
            let at = section(change.line);
            Some(match (&change.new, &change.old, at) {
                (Some(new), _, Some(at)) => words::line_set(new.trim(), &at),
                (Some(new), _, None) => words::line_set_top(new.trim()),
                (None, Some(old), Some(at)) => words::line_removed(old.trim(), &at),
                (None, Some(old), None) => words::line_removed_top(old.trim()),
                (None, None, _) => return None,
            })
        })
        .collect()
}

impl Content {
    /// Whether this content and `other` hold the same draft: the same
    /// vtium.conf, font set changes, color scheme changes, changes to the
    /// active resources and base. The base's text is not compared: the
    /// store keeps it only while its hash is the base's, and the hash is.
    pub fn holds_same(&self, other: &Content) -> bool {
        self.text == other.text
            && self.font_sets == other.font_sets
            && self.schemes == other.schemes
            && self.active == other.active
            && self.base.hash == other.base.hash
    }

    /// The name of each change from `before` to this content, for a step
    /// that a command made without naming it: each line of vtium.conf that
    /// differs, with its section, then each font set, color scheme and
    /// resource that the draft changes in another way than before, in the
    /// words the question before quitting names a change with. A blank
    /// line or a comment is no change a person reads a name for. `None`
    /// where a section's first line differs, or more than three other
    /// lines do: the change is then better named by the command that made
    /// it ([`words::command_change`]).
    pub fn changes_from(&self, before: &Content) -> Option<Vec<String>> {
        let lines: Vec<crate::draft::Change> = crate::draft::changes(&before.text, &self.text)
            .into_iter()
            .filter(|change| {
                let line = change.new.as_deref().or(change.old.as_deref());
                let line = line.unwrap_or_default().trim();
                !line.is_empty() && !line.starts_with('#')
            })
            .collect();
        let section = |line: &Option<String>| {
            line.as_deref()
                .is_some_and(|l| l.trim().starts_with('[') && l.trim().ends_with(']'))
        };
        if lines.len() > NAMED_LINES_MAX || lines.iter().any(|c| section(&c.new) || section(&c.old))
        {
            return None;
        }
        let mut out = line_names(&self.text, &lines);
        let kinds = [
            (
                (&before.font_sets.kept, &before.font_sets.removed),
                (&self.font_sets.kept, &self.font_sets.removed),
                words::font_set_changed as fn(&str, &str) -> String,
            ),
            (
                (&before.schemes.kept, &before.schemes.removed),
                (&self.schemes.kept, &self.schemes.removed),
                words::scheme_changed,
            ),
        ];
        for ((was_kept, was_removed), (kept, removed), named) in kinds {
            let names: std::collections::BTreeSet<&String> = was_kept
                .keys()
                .chain(was_removed)
                .chain(kept.keys())
                .chain(removed)
                .collect();
            for name in names {
                let was = (was_kept.get(name), was_removed.contains(name));
                let now = (kept.get(name), removed.contains(name));
                if was == now {
                    continue;
                }
                let edit = match now {
                    (Some(_), _) if was.0.is_some() => crate::drafts::FritEdit::Replace,
                    (Some(_), _) => crate::drafts::FritEdit::Add,
                    (None, true) => crate::drafts::FritEdit::Remove,
                    (None, false) => {
                        let undone = if was.1 {
                            crate::drafts::FritEdit::Remove
                        } else {
                            crate::drafts::FritEdit::Add
                        };
                        out.push(words::taken_back(&named(undone.word(), name)));
                        continue;
                    }
                };
                out.push(named(edit.word(), name));
            }
        }
        let paths: Vec<&Path> = before
            .active
            .iter()
            .chain(self.active.iter())
            .map(|(p, _)| p)
            .collect();
        let mut seen = std::collections::BTreeSet::new();
        for path in paths {
            if !seen.insert(path) {
                continue;
            }
            let shown = path.display().to_string();
            match (before.active.get(path), self.active.get(path)) {
                (was, now) if was == now => {}
                (_, Some(now)) => out.push(words::resource_changed(now.word(), &shown)),
                (Some(was), None) => {
                    out.push(words::taken_back(&words::resource_changed(
                        was.word(),
                        &shown,
                    )));
                }
                (None, None) => {}
            }
        }
        Some(out)
    }

    /// This content with `edit` made, or why the edit cannot be made.
    /// `installed` says which font sets and color schemes a removal can
    /// remove.
    pub fn edited(&self, edit: &Edit, installed: &Installed) -> Result<Content, String> {
        let mut out = self.clone();
        out.edit(edit, installed)?;
        Ok(out)
    }

    fn edit(&mut self, edit: &Edit, installed: &Installed) -> Result<(), String> {
        match edit {
            Edit::Conf(edits) => {
                let text = conf::apply_all_on(&self.text, edits, self.base.text.as_deref())
                    .map_err(|f| f.text().to_owned())?;
                self.text = loaded::restore(text, edits, installed.text.as_deref());
            }
            Edit::Text(text) => self.text.clone_from(text),
            Edit::FontSet { frit, edit } => {
                font_set_name(frit)?;
                let sets = &mut self.font_sets;
                match edit {
                    FontSetEdit::Keep(text) => {
                        sets.removed.remove(frit);
                        sets.kept.insert(frit.clone(), text.clone());
                    }
                    FontSetEdit::Remove => {
                        if !installed.frits.contains_key(frit) && !sets.kept.contains_key(frit) {
                            return Err(words::nothing_to_remove(frit));
                        }
                        sets.kept.remove(frit);
                        sets.removed.insert(frit.clone());
                    }
                    FontSetEdit::Forget => {
                        sets.kept.remove(frit);
                        sets.removed.remove(frit);
                    }
                }
            }
            Edit::Scheme { scheme, edit } => {
                crate::schemes::name(scheme)?;
                let schemes = &mut self.schemes;
                match edit {
                    SchemeEdit::Keep(text) => {
                        schemes.removed.remove(scheme);
                        schemes.kept.insert(scheme.clone(), text.clone());
                    }
                    SchemeEdit::Remove => {
                        if !installed.schemes.contains_key(scheme)
                            && !schemes.kept.contains_key(scheme)
                        {
                            return Err(crate::schemes::words::nothing_to_remove(scheme));
                        }
                        schemes.kept.remove(scheme);
                        schemes.removed.insert(scheme.clone());
                    }
                    SchemeEdit::Forget => {
                        schemes.kept.remove(scheme);
                        schemes.removed.remove(scheme);
                    }
                }
            }
            Edit::Active { path, change } => {
                self.active.set(path.clone(), *change);
                self.picked.remove(path);
            }
            Edit::Picked(paths) => self.picked.extend(paths.iter().cloned()),
            Edit::Install { source, target } => {
                if let Some(path) = target
                    && self
                        .active
                        .installs()
                        .any(|(s, t)| t == path && s != source)
                {
                    return Err(words::copy_conflict(path));
                }
                self.picked.remove(source);
                self.active.set_install(source.clone(), target.clone());
            }
            Edit::Drop => {
                self.font_sets.kept.clear();
                self.font_sets.removed.clear();
                self.schemes.kept.clear();
                self.schemes.removed.clear();
                self.active = Changes::default();
                self.picked.clear();
            }
            Edit::Base(base) => self.base.clone_from(base),
            Edit::Draft(draft) => self.clone_from(draft),
            Edit::All(edits) => {
                for e in edits {
                    self.edit(e, installed)?;
                }
            }
        }
        Ok(())
    }
}

/// `frit` when a font set can have that name and no built-in font has it,
/// as the store refuses any other.
fn font_set_name(frit: &str) -> Result<(), String> {
    if crate::frit::RESERVED.contains(&frit) {
        return Err(words::built_in(frit));
    }
    if !crate::frit::valid_name(frit) {
        return Err(words::bad_name(frit));
    }
    Ok(())
}

/// What a change did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Done {
    /// The change made the document what it already was, so it wrote
    /// nothing and is no step of the history.
    Same,
    /// The change is made, written and recorded.
    Made,
}

/// The documents open while vtium-config runs, or while a command acts on
/// the current draft: the open one, its undo history, the histories of
/// the others opened before it, and the desk that every draft is written
/// through. Each history is the one the desk keeps beside its draft, and
/// each change, Undo and Redo writes it there again.
///
/// References:
/// - ADR-1403 D11, "Undo and redo": each document under File › Open keeps its own history, and New and Open switch between documents without a step of their own.
/// - The UI spec's rules on every screen, rule 9: the draft keeps its undo steps beside it.
#[derive(Debug)]
pub struct Documents {
    open: Document,
    history: History,
    /// Why the steps the desk kept beside the open draft are not
    /// replayed, where it kept steps that the draft no longer matches or
    /// that cannot be read. A change made then starts new steps.
    stale: Option<String>,
    /// What the desk held as the open draft when this run last read or
    /// wrote it, `None` where it held no draft or could not be read.
    seen: Option<Content>,
    /// The history of each document opened before, by its name, with what
    /// the desk held as its draft when it was last open here, which
    /// [`Documents::take_up`] reads the draft back against once it opens
    /// again.
    kept: BTreeMap<String, (History, Option<Content>)>,
    pub(crate) font_visibility: crate::store::FontVisibility,
    desk: Box<dyn Desk>,
    /// New each time the open document changes in any way, or another
    /// document opens ([`crate::stamp`]).
    stamp: crate::stamp::Stamp,
}

impl Documents {
    /// `open`, written through `desk`, with the history the desk keeps
    /// beside its draft.
    pub fn new(mut open: Document, desk: Box<dyn Desk>) -> Documents {
        let (mut history, stale) = kept_history(desk.as_ref(), &open);
        open.recount(&mut history);
        Documents {
            history,
            stale,
            seen: desk.read(open.name()).ok().flatten(),
            open,
            kept: BTreeMap::new(),
            font_visibility: desk.font_visibility(),
            desk,
            stamp: crate::stamp::next(),
        }
    }

    /// Writes the open document's history beside its draft, as the desk
    /// keeps it. The draft is written already, and a history that cannot
    /// be written leaves the steps kept before, which then no longer
    /// match the draft and are not replayed, so a failure here loses no
    /// change and is not reported.
    fn keep_history(&mut self) {
        let _ = self.desk.keep_steps(&self.open.name, Some(&self.history));
        self.stale = None;
    }

    /// Takes up what another run did to the open draft since this run
    /// last read or wrote it, before a change, Undo or Redo writes the
    /// draft: the TUI and a command in another terminal, or two commands,
    /// write the same draft and the same steps. The desk's draft is read
    /// back first. Where another run changed it, the steps that run kept
    /// beside the draft hold its change as their newest step, and this run
    /// takes them up and opens the draft as that run left it, so an undo
    /// takes back that change first and nothing is lost. Where the draft
    /// changed outside vtium-config, so no steps hold the change, it
    /// returns what the draft holds, and the caller writes nothing that
    /// would lose it.
    ///
    /// References:
    /// - The UI spec's rules on every screen, rule 9: the TUI takes back a change a command made, and a command one the TUI made.
    fn take_up(&mut self) -> Option<Content> {
        let Ok(Some(now)) = self.desk.read(&self.open.name) else {
            // no draft to lose, or one the write reports on
            return None;
        };
        if self.seen.as_ref().is_some_and(|seen| seen.holds_same(&now)) {
            return None;
        }
        match self.desk.steps(&self.open.name) {
            Ok(Some(history)) if !history.steps().is_empty() && history.matches(&now) => {
                self.history = history;
                self.stale = None;
                self.open.set(now.clone(), &mut self.history);
                self.seen = Some(now);
                self.stamp = crate::stamp::next();
                None
            }
            _ => Some(now),
        }
    }

    /// Reads the open draft again, between changes, so a run left open
    /// sees what another run did to it since this run last read or wrote
    /// it. Where that run kept its change as its newest undo step, the
    /// document takes the steps up and opens the draft as that run left
    /// it, as before a change ([`Documents::stamp`] then moves). Where the
    /// draft changed outside vtium-config, so no step holds the change,
    /// it returns what the draft holds, for the caller to take in as a
    /// change of its own. `None` where nothing changed, or the draft holds
    /// what the document does.
    ///
    /// References:
    /// - The UI spec's rules on every screen, rule 9: the TUI and a command change the same draft, and each sees what the other did.
    pub fn read_again(&mut self) -> Option<Content> {
        let now = self.take_up()?;
        if now.holds_same(&self.open.content) {
            self.seen = Some(now);
            return None;
        }
        Some(now)
    }

    /// Ends the open draft's undo steps, so neither the TUI nor a command
    /// takes them back again: a quit by q ends them, as it ends the run
    /// they were made in. The history of this run starts again from the
    /// document as it is.
    pub fn end_steps(&mut self) {
        let _ = self.desk.keep_steps(&self.open.name, None);
        self.history = History::opened(self.open.changes_named());
        self.open.away = self.history.away();
        self.stale = None;
    }

    /// A number that is new each time the open document changes, by a
    /// change, Undo, Redo, a save or a refresh, or another document opens,
    /// so a reader that keeps what it worked out from the document knows
    /// when to work it out again.
    pub fn stamp(&self) -> crate::stamp::Stamp {
        self.stamp
    }

    /// The open document.
    pub fn document(&self) -> &Document {
        &self.open
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    /// The saved choices, before reservations take effect.
    pub fn hidden_font_keys(&self) -> &BTreeSet<String> {
        &self.font_visibility.hidden
    }

    /// Hide and Show take effect once the settings file is written.
    /// Neither changes the draft or its undo history.
    pub fn set_font_hidden(&mut self, name: &str, hidden: bool) -> Result<(), String> {
        self.desk.set_font_hidden(name, hidden)?;
        if hidden {
            self.font_visibility.hidden.insert(family_key(name));
        } else {
            self.font_visibility.hidden.remove(&family_key(name));
        }
        Ok(())
    }

    pub fn desk(&self) -> &dyn Desk {
        self.desk.as_ref()
    }

    /// Makes `change` on the open document. This is the one place a
    /// change to the document passes: it makes the change on a copy,
    /// writes the copy as the draft, and only then puts the copy in place
    /// and records the change as one step. So a change the desk cannot
    /// write leaves the document as it was, and the draft on disk always
    /// holds what the screen shows: a desk whose write fails puts the
    /// draft back as it was, or its error says it could not. A change
    /// that changes nothing writes nothing and is no step. The change is
    /// made on the draft as another run left it, the TUI's or a command's,
    /// with the steps that run kept beside it, as Undo and Redo are. Where
    /// the draft changed outside vtium-config, a change that writes what
    /// the draft holds now loses nothing, as Save's taking in of the draft,
    /// and every other change is refused.
    pub fn change(&mut self, change: Change) -> Result<Done, String> {
        let outside = self.take_up();
        let before = self.open.content.clone();
        let after = before.edited(&change.edit, &self.open.installed)?;
        if after == before {
            return Ok(Done::Same);
        }
        if outside.is_some_and(|now| !now.holds_same(&after)) {
            return Err(words::STEPS_UNMATCHED.to_owned());
        }
        self.desk.write(&self.open.name, &after)?;
        self.seen = Some(after.clone());
        let name = change
            .edit
            .names_keys()
            .then(|| {
                let font_of = |set: &str| set_font(&after, &self.open.installed, set);
                told::step_name(&before.text, &after.text, &font_of)
            })
            .flatten()
            .unwrap_or(change.name);
        self.history.record(Step {
            name,
            before,
            after: after.clone(),
        });
        self.open.set(after, &mut self.history);
        self.keep_history();
        self.stamp = crate::stamp::next();
        Ok(Done::Made)
    }

    /// Takes the last step back, writing the draft and its history as
    /// every change does, and returns the step's name; `None` with nothing
    /// to undo. Where the desk kept steps that the draft no longer
    /// matches, `Err` says so, and the draft stays as it is.
    pub fn undo(&mut self) -> Result<Option<String>, String> {
        if self.take_up().is_some() {
            return Err(words::STEPS_UNMATCHED.to_owned());
        }
        let Some(step) = self.history.to_undo() else {
            return self.stale.clone().map_or(Ok(None), Err);
        };
        let (name, content) = (step.name.clone(), step.before.clone());
        self.desk.write(&self.open.name, &content)?;
        self.seen = Some(content.clone());
        self.history.back();
        self.open.set(content, &mut self.history);
        self.keep_history();
        self.stamp = crate::stamp::next();
        Ok(Some(name))
    }

    /// Makes again the step the last undo took back, and returns its name;
    /// `None` with nothing to redo. Where the desk kept steps that the
    /// draft no longer matches, `Err` says so, as for [`Documents::undo`].
    pub fn redo(&mut self) -> Result<Option<String>, String> {
        if self.take_up().is_some() {
            return Err(words::STEPS_UNMATCHED.to_owned());
        }
        let Some(step) = self.history.to_redo() else {
            return self.stale.clone().map_or(Ok(None), Err);
        };
        let (name, content) = (step.name.clone(), step.after.clone());
        self.desk.write(&self.open.name, &content)?;
        self.seen = Some(content.clone());
        self.history.forward();
        self.open.set(content, &mut self.history);
        self.keep_history();
        self.stamp = crate::stamp::next();
        Ok(Some(name))
    }

    /// Records a save that installed the open document, after which
    /// `installed` is what the system holds. The history stays, and every
    /// step's base becomes the file the save installed, so undoing past
    /// the save makes an ordinary change, which the next save writes
    /// without the screen for a file changed on disk. The font set changes
    /// and the changes to the active resources that each step keeps are
    /// counted again against what the save installed. The history kept
    /// for each other configuration counts its steps' font sets, color
    /// schemes and active resources again in the same way, so an Undo
    /// after it opens again counts against the system as the save left
    /// it. Those steps keep their own base, the installed file their
    /// configuration was made from, which the save did not change.
    ///
    /// Save writes the history only when the draft matches the saved document or a command's changes to it. The command's steps remain unsaved.
    ///
    /// References:
    /// - ADR-1403 D11, "Undo and redo": undo goes on past a Save, and what it brings back is then a change not saved.
    /// - ADR-1206 D3, "The undo history lives in `shared`": a Save keeps the history and moves the base that every step keeps.
    pub fn saved(&mut self, installed: Installed) {
        let base = Base::of(installed.text.as_deref());
        let was = self.open.installed.clone();
        let saved = self.open.content.active.clone();
        for (history, _) in self.kept.values_mut() {
            history.rebase(|content| undo::rebase(content, &saved, &was, &installed));
        }
        let rebase = |content: &mut Content| {
            undo::rebase(content, &saved, &was, &installed);
            content.base.clone_from(&base);
        };
        self.history.rebase(rebase);
        self.history.saved_here();
        let mut content = self.open.content.clone();
        rebase(&mut content);
        // Save updates the base and removes the changes it installed. Anything else on disk can belong to a command that ran during Save.
        let mut keep = false;
        if let Ok(Some(now)) = self.desk.read(&self.open.name) {
            if now.holds_same(&content) || now.holds_same(&self.open.content) {
                self.seen = Some(now);
                keep = true;
            } else if let Ok(Some(mut steps)) = self.desk.steps(&self.open.name) {
                // A command that ran before the base changed recorded its steps against the previous installation.
                if !steps.matches(&now) {
                    steps.rebase(rebase);
                }
                if steps.matches(&now) && steps.saved_at(&content) {
                    self.history = steps;
                    self.seen = Some(now.clone());
                    content = now;
                    keep = true;
                }
            }
        }
        self.open.installed = installed;
        self.open.set(content, &mut self.history);
        // Leave an unrecognized draft and its steps for read_again. The next edit must still check them.
        if keep {
            self.keep_history();
        }
        self.stamp = crate::stamp::next();
    }

    /// Puts `installed`, what is installed now as read again, in place of
    /// what the open document counts its changes against, and works out
    /// again whether saving would change anything. The screen for a file
    /// changed on disk reads the installed file again, so after Update,
    /// Overwrite or Revert Save's review follows the file that screen
    /// showed. A refresh is no step of the history and writes nothing,
    /// since the draft does not change.
    ///
    /// References:
    /// - ADR-1403 D11, "One flow for every change": Save's review counts against what is installed now.
    /// - ADR-1403 D8, "When the installed file changed on disk": the review shows the installed file's own change, and Update merges it into the document.
    pub fn refresh(&mut self, installed: Installed) {
        self.open.installed = installed;
        self.open.differs = self.open.differs();
        self.open.recount(&mut self.history);
        self.stamp = crate::stamp::next();
    }

    /// Writes the draft of `document`, a configuration just made, then
    /// opens it as [`Documents::switch`] does, so File › Open lists it and
    /// switching away keeps it from the start, before its first change.
    /// `Err` says why the draft cannot be written, and the open document
    /// stays open.
    ///
    /// References:
    /// - ADR-1403 D11, "New…: what is saved, or vtium's defaults": New
    ///   makes the configuration and opens it, and the one open before
    ///   stays under File › Open.
    pub fn make(&mut self, document: Document) -> Result<(), String> {
        self.desk.write(document.name(), document.content())?;
        self.switch(document)
    }

    /// Opens `document` in place of the open one, keeping the open one's
    /// history under its name and taking up the history `document` had,
    /// if it was open before. Switching is no step of either history. The
    /// desk records `document` as the current draft first, so the command
    /// line and the next start act on the configuration open here; `Err`
    /// says why it cannot, and the open document stays open.
    ///
    /// References:
    /// - ADR-1403 D8, "One draft is current": every edit from the TUI changes the current draft.
    pub fn switch(&mut self, document: Document) -> Result<(), String> {
        self.desk.set_current(document.name())?;
        let old = std::mem::replace(&mut self.open, document);
        let (mut history, stale, seen) = match self.kept.remove(&self.open.name) {
            Some((history, seen)) => (history, None, seen),
            None => {
                let (history, stale) = kept_history(self.desk.as_ref(), &self.open);
                let seen = self.desk.read(&self.open.name).ok().flatten();
                (history, stale, seen)
            }
        };
        self.open.recount(&mut history);
        self.stale = stale;
        let old_history = std::mem::replace(&mut self.history, history);
        let old_seen = std::mem::replace(&mut self.seen, seen);
        self.kept.insert(old.name, (old_history, old_seen));
        self.stamp = crate::stamp::next();
        Ok(())
    }
}

/// The history that `desk` keeps beside the draft of `open`, where the
/// draft holds what its last step left; otherwise a history that holds
/// none of the changes `open` opened with as a step, and why the steps
/// kept are not replayed, where the desk kept any.
fn kept_history(desk: &dyn Desk, open: &Document) -> (History, Option<String>) {
    let opened = || History::opened(open.changes_named());
    match desk.steps(open.name()) {
        Ok(Some(history)) if history.steps().is_empty() => (opened(), None),
        Ok(Some(history)) if history.matches(open.content()) => (history, None),
        Ok(Some(_)) => (opened(), Some(words::STEPS_UNMATCHED.to_owned())),
        Ok(None) => (opened(), None),
        Err(why) => (opened(), Some(words::steps_unread(&why))),
    }
}
