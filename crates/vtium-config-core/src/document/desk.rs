//! The desk that a document's draft is written through. [`OnDisk`] is the
//! real one: vtium-config's store under the person's XDG directories,
//! where the draft, its font set folder, its color scheme folder, its
//! changes to the active resources and its base live. [`InMemory`] keeps everything in memory,
//! for the tests, for the TUI's fixtures, and for the scratch copy that a
//! macro plays on.
//!
//! References:
//! - ADR-1403 D8, "vtium-config's store: drafts and the library": the files a draft keeps.
//! - ADR-1208 D5: a macro plays on a scratch copy unless a live run is asked for and allowed.

use std::collections::BTreeMap;
use std::path::Path;

use super::{Base, Content, Document, History, Installed};
use crate::outcome::Fail;

pub mod words;

/// Where a document's draft is written, and where the configurations and
/// the installed versions are listed from.
pub trait Desk: std::fmt::Debug {
    /// Writes `content` as the draft `name`: its vtium.conf, its font set
    /// changes, its color scheme changes, its changes to the active
    /// resources and its base. A write that fails leaves the draft as it
    /// was, or says in its error that it could not.
    fn write(&mut self, name: &str, content: &Content) -> Result<(), String>;

    /// What the draft `name` holds, `None` when there is no such draft:
    /// for File › Open, and for a test that checks what a change wrote.
    fn read(&self, name: &str) -> Result<Option<Content>, String>;

    /// The configurations kept, by name, in the order of their names.
    fn configurations(&self) -> Result<Vec<String>, String>;

    /// The versions installed before, newest first.
    fn versions(&self) -> Result<Vec<Version>, String>;

    /// Renames the draft `from` to `to`, with everything kept beside it.
    /// It refuses a name another draft has and a draft that does not
    /// exist. A desk that cannot rename refuses every rename.
    fn rename(&mut self, from: &str, to: &str) -> Result<(), String> {
        let _ = (from, to);
        Err(words::NO_RENAME.to_owned())
    }

    /// Deletes the draft `name`, with everything kept beside it. Nothing
    /// installed changes. It refuses a draft that does not exist. A desk
    /// that cannot delete refuses every delete.
    fn remove(&mut self, name: &str) -> Result<(), String> {
        let _ = name;
        Err(words::NO_REMOVE.to_owned())
    }

    /// Records the draft `name` as the current one, which the command
    /// line and the next start act on, because the TUI opened it. A desk
    /// with no current draft records nothing.
    ///
    /// References:
    /// - ADR-1403 D8, "One draft is current": every edit from the TUI changes the current draft.
    fn set_current(&mut self, name: &str) -> Result<(), String> {
        let _ = name;
        Ok(())
    }

    /// Which font families to show across drafts.
    fn font_visibility(&self) -> crate::store::FontVisibility {
        Default::default()
    }

    /// Saves the preference for the next run. A desk in memory keeps
    /// the choice only for this run, in Documents.
    fn set_font_hidden(&mut self, name: &str, _hidden: bool) -> Result<(), String> {
        check_family(name)
    }

    /// The undo steps kept beside the draft `name`: `None` when it keeps
    /// none, and `Err` when they cannot be read. A desk that keeps no
    /// steps has none.
    ///
    /// References:
    /// - The UI spec's rules on every screen, rule 9: the draft keeps its undo steps beside it.
    fn steps(&self, name: &str) -> Result<Option<History>, String> {
        let _ = name;
        Ok(None)
    }

    /// Keeps `history` beside the draft `name` as its undo steps, or with
    /// `None` ends them. A desk that keeps no steps keeps nothing.
    fn keep_steps(&mut self, name: &str, history: Option<&History>) -> Result<(), String> {
        let _ = (name, history);
        Ok(())
    }
}

/// A version installed before, which the installed history keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    /// The configuration whose save replaced it.
    pub draft: String,
    /// Its number among that configuration's versions, from 1.
    pub number: u32,
    /// When it was replaced, in seconds since 1970.
    pub when: u64,
    /// Its vtium.conf.
    pub text: String,
}

/// A desk that keeps every draft in memory and writes nothing to disk. It
/// counts its writes, so a test sees each one at once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InMemory {
    drafts: BTreeMap<String, Content>,
    versions: Vec<Version>,
    writes: usize,
    /// Why every write fails, for a test of a draft that cannot be
    /// written.
    refuse: Option<String>,
    /// The draft last recorded as current.
    current: Option<String>,
    /// The undo steps kept beside each draft, by its name.
    steps: BTreeMap<String, History>,
}

impl InMemory {
    pub fn new() -> InMemory {
        InMemory::default()
    }

    /// This desk with the draft `name` holding `content`.
    #[must_use]
    pub fn with_draft(mut self, name: &str, content: Content) -> InMemory {
        self.drafts.insert(name.to_owned(), content);
        self
    }

    /// This desk with `version` in its installed history, which lists the
    /// versions in the order they were added, newest first.
    #[must_use]
    pub fn with_version(mut self, version: Version) -> InMemory {
        self.versions.push(version);
        self
    }

    /// How many writes the desk has taken.
    pub fn writes(&self) -> usize {
        self.writes
    }

    /// Makes every later write fail with `why`, or work again with `None`.
    pub fn refuse(&mut self, why: Option<String>) {
        self.refuse = why;
    }

    /// The draft last recorded as current, `None` before any.
    pub fn current(&self) -> Option<&str> {
        self.current.as_deref()
    }
}

impl Desk for InMemory {
    fn write(&mut self, name: &str, content: &Content) -> Result<(), String> {
        if let Some(why) = &self.refuse {
            return Err(why.clone());
        }
        crate::store::named(name).map_err(|f| f.text().to_owned())?;
        self.drafts.insert(name.to_owned(), content.clone());
        self.writes = self.writes.saturating_add(1);
        Ok(())
    }

    fn read(&self, name: &str) -> Result<Option<Content>, String> {
        Ok(self.drafts.get(name).cloned())
    }

    fn configurations(&self) -> Result<Vec<String>, String> {
        Ok(self.drafts.keys().cloned().collect())
    }

    fn versions(&self) -> Result<Vec<Version>, String> {
        Ok(self.versions.clone())
    }

    fn rename(&mut self, from: &str, to: &str) -> Result<(), String> {
        crate::store::named(to).map_err(|f| f.text().to_owned())?;
        if self.drafts.contains_key(to) {
            return Err(words::taken(to));
        }
        let content = self
            .drafts
            .remove(from)
            .ok_or_else(|| words::no_such(from))?;
        self.drafts.insert(to.to_owned(), content);
        if let Some(steps) = self.steps.remove(from) {
            self.steps.insert(to.to_owned(), steps);
        }
        Ok(())
    }

    fn remove(&mut self, name: &str) -> Result<(), String> {
        self.steps.remove(name);
        self.drafts
            .remove(name)
            .map(|_| ())
            .ok_or_else(|| words::no_such(name))
    }

    fn set_current(&mut self, name: &str) -> Result<(), String> {
        self.current = Some(name.to_owned());
        Ok(())
    }

    fn steps(&self, name: &str) -> Result<Option<History>, String> {
        Ok(self.steps.get(name).cloned())
    }

    fn keep_steps(&mut self, name: &str, history: Option<&History>) -> Result<(), String> {
        match history {
            Some(h) => self.steps.insert(name.to_owned(), h.clone()),
            None => self.steps.remove(name),
        };
        Ok(())
    }
}

/// The real desk: vtium-config's store, and the vtium.conf whose
/// installed history History lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnDisk {
    store: crate::store::Store,
    target: std::path::PathBuf,
}

impl OnDisk {
    /// The desk over `store`, whose History lists the versions that saves
    /// to `target` replaced, the vtium.conf this run saves to
    /// ([`crate::drafts::Session::installed_path`]). A save to another
    /// configuration directory keeps a history of its own, which stays out
    /// of this one.
    pub fn new(store: crate::store::Store, target: std::path::PathBuf) -> OnDisk {
        OnDisk { store, target }
    }

    /// Opens the current draft as a document, making one from the
    /// installed file when there is none: its text, its font set folder,
    /// its color scheme folder, its changes to the active resources, and
    /// its base with the text the store keeps of it, so a draft whose
    /// installed file changed on disk opens with the text Update merges
    /// from. Also what is installed now: vtium.conf, the font sets of the
    /// font sets' directory and the color schemes of the palette folder.
    ///
    /// References:
    /// - ADR-1403 D8, "When the installed file changed on disk": the draft keeps the base's text beside its hash, so Update can merge a change made on disk.
    pub fn open(session: &crate::drafts::Session<'_>) -> Result<Document, Fail> {
        let (name, text) = session.current()?;
        let store = &session.store;
        let now = OnDisk::installed(session)?;
        let installed = now.text.clone();
        let base = match store.base(&name)? {
            Some(hash) => {
                let same = hash
                    == installed
                        .as_deref()
                        .map(|t| crate::store::hash(t.as_bytes()));
                Base {
                    text: if same {
                        installed.clone()
                    } else {
                        store.base_text(&name)?
                    },
                    hash,
                }
            }
            None => Base::of(installed.as_deref()),
        };
        let content = Content {
            text,
            font_sets: store.frit_changes(&name)?,
            schemes: store.scheme_changes(&name)?,
            active: store.batch_changes(&name)?,
            picked: store.picked(&name)?,
            base,
        };
        Ok(Document::new(name, content, now))
    }

    /// What is installed now under `session`'s paths: vtium.conf, the
    /// font sets of the font sets' directory and the color schemes of the
    /// palette folder. It only reads, and never makes a draft or changes
    /// which one is current, so Save can read it again while any
    /// configuration is open.
    pub fn installed(session: &crate::drafts::Session<'_>) -> Result<Installed, Fail> {
        let frits = match &session.paths.frits {
            Ok(dir) => installed_frits(dir),
            Err(_) => BTreeMap::new(),
        };
        Ok(Installed {
            text: session.installed()?,
            frits,
            // a configuration directory that names no palette folder does
            // not exist, so nothing is installed there
            schemes: session
                .schemes_dir()
                .map(|dir| crate::schemes::installed(&dir))
                .unwrap_or_default(),
        })
    }
}

/// Each font set in the font sets' directory `dir` and its category
/// folders, by its name, as its bytes, when it is no larger than the
/// largest font set the glyph helper reads. A built-in font's name is no
/// font set.
pub(crate) fn installed_frits(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    use std::io::Read;
    let max = u64::try_from(crate::frit::FRIT_BYTES_MAX).unwrap_or(0);
    let mut out = BTreeMap::new();
    for (name, path) in crate::switch::frit_files(dir) {
        if crate::frit::RESERVED.contains(&name.as_str()) {
            continue;
        }
        let mut bytes = Vec::new();
        let read = std::fs::File::open(&path)
            .and_then(|f| f.take(max.saturating_add(1)).read_to_end(&mut bytes));
        if read.is_ok() && bytes.len() <= crate::frit::FRIT_BYTES_MAX {
            out.insert(name, bytes);
        }
    }
    out
}

impl OnDisk {
    /// Writes the draft's files that differ from `content`, one after
    /// another: vtium.conf, `NAME.batch`, `NAME.picked`, each font set change in
    /// `NAME.frits/`, each color scheme change in `NAME.palettes/`, and
    /// the base. Each file is written whole, but a failure part way leaves
    /// the files before it written, which [`Desk::write`] puts back.
    fn write_files(&self, name: &str, content: &Content) -> Result<(), String> {
        let store = &self.store;
        let fail = |f: Fail| f.text().to_owned();
        store.write_draft(name, &content.text).map_err(fail)?;
        store
            .set_batch_changes(name, &content.active)
            .map_err(fail)?;
        store.set_picked(name, &content.picked).map_err(fail)?;
        let now = store.frit_changes(name).map_err(fail)?;
        let sets = &content.font_sets;
        for frit in now.kept.keys().chain(&now.removed) {
            if !sets.kept.contains_key(frit) && !sets.removed.contains(frit) {
                store.forget_frit(name, frit).map_err(fail)?;
            }
        }
        for (frit, text) in &sets.kept {
            if now.kept.get(frit) != Some(text) {
                store.keep_frit(name, frit, text).map_err(fail)?;
            }
        }
        for frit in &sets.removed {
            if !now.removed.contains(frit) {
                store.keep_removal(name, frit).map_err(fail)?;
            }
        }
        store
            .set_scheme_changes(name, &content.schemes)
            .map_err(fail)?;
        if store.base(name).map_err(fail)? != Some(content.base.hash.clone()) {
            let text = content
                .base
                .text
                .as_deref()
                .filter(|t| Some(crate::store::hash(t.as_bytes())) == content.base.hash);
            match (&content.base.hash, text) {
                (None, _) => store.set_base(name, None).map_err(fail)?,
                (Some(_), Some(text)) => {
                    store.set_base(name, Some(text.as_bytes())).map_err(fail)?
                }
                (Some(_), None) => return Err(words::BASE_WITHOUT_TEXT.to_owned()),
            }
        }
        Ok(())
    }
}

/// A family name must fit on one settings line and read back unchanged.
fn check_family(name: &str) -> Result<(), String> {
    if name.is_empty() || name.trim() != name || name.contains(['\n', '\r']) {
        return Err(words::BAD_FAMILY.to_owned());
    }
    Ok(())
}

impl Desk for OnDisk {
    fn font_visibility(&self) -> crate::store::FontVisibility {
        self.store.settings().map(|s| s.fonts).unwrap_or_default()
    }

    fn set_font_hidden(&mut self, name: &str, hidden: bool) -> Result<(), String> {
        check_family(name)?;
        self.store
            .set_font_hidden(name, hidden)
            .map_err(|f| f.text().to_owned())
    }

    /// Writes the draft's files that differ from `content`, so the draft
    /// holds `content` or, when a write fails, what it held before. The
    /// draft is several files, and a failure part way, such as a full
    /// disk, would leave some of them new and the rest old. So the desk
    /// reads what the draft holds first, and after a failure writes that
    /// back, or deletes a draft that did not exist before. The error says
    /// why the write failed; where putting the draft back fails too, it
    /// also says that the draft on disk may differ from the screen.
    ///
    /// References:
    /// - ADR-1403 D11, "One flow for every change": the draft on disk holds what the screen shows.
    fn write(&mut self, name: &str, content: &Content) -> Result<(), String> {
        let before = self.read(name);
        let Err(why) = self.write_files(name, content) else {
            return Ok(());
        };
        let back = match before {
            Ok(Some(before)) => self.write_files(name, &before),
            Ok(None) => self
                .store
                .remove_draft(name)
                .map_err(|f| f.text().to_owned()),
            Err(unread) => Err(unread),
        };
        Err(match back {
            Ok(()) => why,
            Err(_) => words::cut_short(name, &why),
        })
    }

    /// The draft's files as the store holds them, the base's text with
    /// them where the store keeps it.
    fn read(&self, name: &str) -> Result<Option<Content>, String> {
        let store = &self.store;
        let fail = |f: Fail| f.text().to_owned();
        let Some(text) = store.read_draft(name).map_err(fail)? else {
            return Ok(None);
        };
        Ok(Some(Content {
            text,
            font_sets: store.frit_changes(name).map_err(fail)?,
            schemes: store.scheme_changes(name).map_err(fail)?,
            active: store.batch_changes(name).map_err(fail)?,
            picked: store.picked(name).map_err(fail)?,
            base: Base {
                hash: store.base(name).map_err(fail)?.flatten(),
                text: store.base_text(name).map_err(fail)?,
            },
        }))
    }

    fn configurations(&self) -> Result<Vec<String>, String> {
        self.store.drafts().map_err(|f| f.text().to_owned())
    }

    fn versions(&self) -> Result<Vec<Version>, String> {
        let mut out = Vec::new();
        let kept = self.store.history_of(&self.target);
        for kept in kept.map_err(|f| f.text().to_owned())? {
            let text = crate::places::read_conf(&kept.path)?.unwrap_or_default();
            out.push(Version {
                draft: kept.draft,
                number: kept.number,
                when: kept.when,
                text,
            });
        }
        Ok(out)
    }

    /// Renames the draft with its font set folder, its color scheme folder,
    /// its changes to the active resources and its base, as `vtium config draft rename` does,
    /// and keeps it current when it was.
    fn rename(&mut self, from: &str, to: &str) -> Result<(), String> {
        let store = &self.store;
        let fail = |f: Fail| f.text().to_owned();
        crate::store::named(to).map_err(fail)?;
        if store.read_draft(to).map_err(fail)?.is_some() {
            return Err(words::taken(to));
        }
        if store.read_draft(from).map_err(fail)?.is_none() {
            return Err(words::no_such(from));
        }
        store.rename_draft(from, to).map_err(fail)
    }

    /// The steps the store keeps in `NAME.undo` beside the draft.
    fn steps(&self, name: &str) -> Result<Option<History>, String> {
        let text = self
            .store
            .read_steps(name)
            .map_err(|f| f.text().to_owned())?;
        text.map(|t| super::steps::parse(&t)).transpose()
    }

    /// Writes `history` into `NAME.undo` beside the draft, or with `None`
    /// removes the file.
    fn keep_steps(&mut self, name: &str, history: Option<&History>) -> Result<(), String> {
        let text = history.map(|h| super::steps::text(h, name));
        self.store
            .write_steps(name, text.as_deref())
            .map_err(|f| f.text().to_owned())
    }

    /// Deletes the draft with everything beside it, as `vtium config draft
    /// rm` does, and leaves no draft current when it was. Nothing under
    /// /etc changes.
    fn remove(&mut self, name: &str) -> Result<(), String> {
        let store = &self.store;
        let fail = |f: Fail| f.text().to_owned();
        if store.read_draft(name).map_err(fail)?.is_none() {
            return Err(words::no_such(name));
        }
        store.remove_draft(name).map_err(fail)?;
        if store.settings().map_err(fail)?.draft.as_deref() == Some(name) {
            store.set_current(None).map_err(fail)?;
        }
        Ok(())
    }

    /// Names the draft in the settings' `draft` line, as `vtium config
    /// draft switch` does.
    fn set_current(&mut self, name: &str) -> Result<(), String> {
        self.store
            .set_current(Some(name))
            .map_err(|f| f.text().to_owned())
    }
}

/// Renaming and deleting the configurations kept, which File › Open ›'s
/// Manage configurations… does. They live here, beside the desk they go
/// through.
///
/// References:
/// - ADR-1403 D11, "Managing configurations": Rename refuses a name in use, and the open configuration cannot be deleted.
impl super::Documents {
    /// Renames the configuration `from` to `to` on the desk. When `from`
    /// is the open one, the open document takes the new name, and a
    /// configuration opened before keeps its undo history under the new
    /// name. It refuses a name another configuration has, open or kept.
    pub fn rename(&mut self, from: &str, to: &str) -> Result<(), String> {
        if from == to {
            return Ok(());
        }
        if to == self.open.name || self.kept.contains_key(to) {
            return Err(words::taken(to));
        }
        let open = from == self.open.name;
        if open && self.desk.read(from)?.is_none() {
            // the open document's draft is not written yet, as after
            // New… from what is saved, so only its name changes
            crate::store::named(to).map_err(|f| f.text().to_owned())?;
            if self.desk.read(to)?.is_some() {
                return Err(words::taken(to));
            }
        } else {
            self.desk.rename(from, to)?;
        }
        if open {
            to.clone_into(&mut self.open.name);
        } else if let Some(kept) = self.kept.remove(from) {
            self.kept.insert(to.to_owned(), kept);
        }
        Ok(())
    }

    /// Deletes the configuration `name` from the desk, with the undo
    /// history it kept. It refuses the open one, so a configuration is
    /// always open.
    pub fn remove(&mut self, name: &str) -> Result<(), String> {
        if name == self.open.name {
            return Err(words::open_now(name));
        }
        self.desk.remove(name)?;
        self.kept.remove(name);
        Ok(())
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;
    use crate::document::{Change, Documents, Edit, FontSetEdit};
    use crate::scratch::Scratch;
    use crate::store::FritChanges;

    const INSTALLED: &str = "version = 1\n[look My-Look]\nfont-size = 10\n";

    /// A machine under `dir`: vtium.conf installed with the font set mono,
    /// and an empty store.
    fn machine(dir: &Path) -> (crate::places::Paths, crate::store::Store) {
        let etc = dir.join("etc");
        let fonts = dir.join("fonts");
        std::fs::create_dir_all(&etc).unwrap();
        std::fs::create_dir_all(&fonts).unwrap();
        std::fs::write(etc.join("vtium.conf"), INSTALLED).unwrap();
        std::fs::write(fonts.join("mono.vtfrit"), "source=builtin:unifont\n").unwrap();
        let paths = crate::places::Paths {
            configdir: etc,
            frits: Ok(fonts),
            drafts: dir.join("bundles"),
            sudo: "sudo".into(),
            vtium: "vtium".into(),
            helper: crate::specimen::Helper::at(dir.join("no-helper")),
            sys: dir.join("sys"),
        };
        let store = crate::store::Store {
            config: dir.join("config"),
            state: dir.join("state"),
        };
        (paths, store)
    }

    #[test]
    fn hidden_fonts_follow_the_user_across_drafts() {
        let dir = Scratch::new("hidden-fonts");
        let (paths, store) = machine(&dir);
        let session = crate::drafts::Session {
            store: store.clone(),
            paths: &paths,
        };
        let open = || {
            Documents::new(
                OnDisk::open(&session).unwrap(),
                Box::new(OnDisk::new(store.clone(), session.installed_path())),
            )
        };
        store.write_draft("work", INSTALLED).unwrap();
        let settings = store.config.join(crate::store::SETTINGS);
        store.set_current(Some("work")).unwrap();
        assert!(
            std::fs::read_to_string(&settings)
                .unwrap()
                .contains("always-show-font = @shipped")
        );
        std::fs::write(&settings, "hidden-font = Old\n").unwrap();
        assert!(open().font_visibility.always_show.is_none());
        std::fs::write(&settings, "always-show-font =\n").unwrap();
        assert_eq!(open().font_visibility.always_show, Some(Default::default()));
        let kept = "# Preferences\nhistory = 6\nother = yes\nhidden-font = Old\nalways-show-font = Old\nalways-show-font = Other\n";
        std::fs::write(&settings, kept).unwrap();
        let shared = crate::ui::Shared::new(open(), Default::default());
        assert!(!shared.font_hidden("Old"));
        assert!(shared.font_reserved("other"));
        let mut docs = shared.documents;
        assert!(docs.hidden_font_keys().contains("old"));
        let stamp = docs.stamp();
        docs.set_font_hidden("Mono = Wide", true).unwrap();
        assert_eq!(docs.stamp(), stamp);
        assert!(docs.hidden_font_keys().contains("mono=wide"));
        store.set_current(Some("work")).unwrap();
        let mut docs = open();
        assert!(docs.hidden_font_keys().contains("mono=wide"));
        assert!(docs.set_font_hidden("Bad\ndraft = x", true).is_err());
        docs.set_font_hidden("Mono = Wide", false).unwrap();
        assert_eq!(
            std::fs::read_to_string(settings).unwrap(),
            format!("draft = work\n{kept}")
        );
        assert!(!open().hidden_font_keys().contains("mono=wide"));
    }

    // The record of the activations a pick made lives beside the draft, so
    // the next command, which opens the draft again, reads it; undo and
    // redo take it back and bring it again; Space on the path ends it; and
    // a rename takes it along.
    #[test]
    fn the_activations_a_pick_made_are_kept_beside_the_draft_across_commands() {
        let dir = Scratch::new("document-desk-picked");
        let (paths, store) = machine(&dir);
        let session = crate::drafts::Session {
            store: store.clone(),
            paths: &paths,
        };
        let desk = || OnDisk::new(store.clone(), paths.configdir.join("vtium.conf"));
        let open = || Documents::new(OnDisk::open(&session).unwrap(), Box::new(desk()));
        let font = std::path::PathBuf::from("/usr/share/fonts/Cascadia.ttf");
        let activate = |path: &std::path::Path| Edit::Active {
            path: path.to_path_buf(),
            change: Some(crate::batch::Change::Activate),
        };
        let mut first = open();
        let name = first.document().name().to_owned();
        first
            .change(Change::new(
                "pick".to_owned(),
                Edit::All(vec![activate(&font), Edit::Picked(vec![font.clone()])]),
            ))
            .unwrap();
        assert!(store.picked(&name).unwrap().contains(&font));
        assert!(
            !store
                .read_draft(&name)
                .unwrap()
                .unwrap_or_default()
                .contains("Cascadia"),
            "the record stays out of vtium.conf"
        );
        // the next command
        let mut second = open();
        assert!(second.document().content().picked.contains(&font));
        second.undo().unwrap();
        assert!(open().document().content().picked.is_empty());
        let mut third = open();
        third.redo().unwrap();
        assert!(open().document().content().picked.contains(&font));
        // Space on the path, here off and on again, ends the record
        let mut fourth = open();
        for change in [None, Some(crate::batch::Change::Activate)] {
            fourth
                .change(Change::new(
                    "space".to_owned(),
                    Edit::Active {
                        path: font.clone(),
                        change,
                    },
                ))
                .unwrap();
        }
        assert!(open().document().content().picked.is_empty());
        fourth.undo().unwrap();
        fourth.undo().unwrap();
        assert!(store.picked(&name).unwrap().contains(&font));
        store.rename_draft(&name, "renamed").unwrap();
        assert!(store.picked("renamed").unwrap().contains(&font));
        assert!(store.picked(&name).unwrap().is_empty());
        store.remove_draft("renamed").unwrap();
        assert!(!store.picked_path("renamed").unwrap().exists());
    }

    // The activate and deactivate commands, and an install that settles the
    // draft's changes, write NAME.batch straight; a path whose change they
    // change leaves the record, and the other paths stay in it.
    #[test]
    fn a_change_written_straight_to_the_batch_ends_that_path_s_record() {
        let dir = Scratch::new("document-desk-picked-batch");
        let (_, store) = machine(&dir);
        let (a, b) = (
            std::path::PathBuf::from("/f/a.ttf"),
            std::path::PathBuf::from("/f/b.ttf"),
        );
        let mut changes = crate::batch::Changes::default();
        changes.set(a.clone(), Some(crate::batch::Change::Activate));
        changes.set(b.clone(), Some(crate::batch::Change::Activate));
        store.write_draft("desk", "version = 1\n").unwrap();
        store.set_batch_changes("desk", &changes).unwrap();
        store
            .set_picked("desk", &[a.clone(), b.clone()].into_iter().collect())
            .unwrap();
        changes.set(a.clone(), None);
        store.set_batch_changes("desk", &changes).unwrap();
        assert_eq!(store.picked("desk").unwrap(), [b].into_iter().collect());
    }

    #[test]
    fn the_real_desk_opens_the_draft_and_writes_each_change_into_the_store() {
        let dir = Scratch::new("document-desk");
        let (paths, store) = machine(&dir);
        let session = crate::drafts::Session {
            store: store.clone(),
            paths: &paths,
        };
        let document = OnDisk::open(&session).unwrap();
        let name = document.name().to_owned();
        assert_eq!(document.text(), INSTALLED);
        assert_eq!(document.content().base, Base::of(Some(INSTALLED)));
        assert!(document.installed().frits.contains_key("mono"));
        let mut docs = Documents::new(
            document,
            Box::new(OnDisk::new(
                store.clone(),
                paths.configdir.join("vtium.conf"),
            )),
        );
        let terminus = std::path::PathBuf::from("/usr/share/fonts/Terminus.otb");
        for (n, edit) in [
            Edit::Text(format!("{INSTALLED}mouse\n")),
            Edit::FontSet {
                frit: "mine".to_owned(),
                edit: FontSetEdit::Keep("source=builtin:unifont\n".to_owned()),
            },
            Edit::FontSet {
                frit: "mono".to_owned(),
                edit: FontSetEdit::Remove,
            },
            Edit::Active {
                path: terminus.clone(),
                change: Some(crate::batch::Change::Activate),
            },
            Edit::Base(Base::of(None)),
        ]
        .into_iter()
        .enumerate()
        {
            docs.change(Change::new(format!("step {n}"), edit)).unwrap();
            let on_disk = docs.desk().read(&name).unwrap().unwrap();
            assert_eq!(&on_disk, docs.document().content(), "after step {n}");
        }
        assert_eq!(
            store.batch_changes(&name).unwrap().get(&terminus),
            Some(crate::batch::Change::Activate)
        );
        // undo writes the store back step by step: the base, the
        // activation, the removal, the font set added
        for n in (0..4).rev() {
            docs.undo().unwrap();
            let on_disk = docs.desk().read(&name).unwrap().unwrap();
            assert_eq!(&on_disk, docs.document().content(), "undone to step {n}");
        }
        let frits = store.frit_changes(&name).unwrap();
        assert!(
            frits.kept.is_empty() && frits.removed.is_empty(),
            "{frits:?}"
        );
        assert!(store.batch_changes(&name).unwrap().is_empty());
    }

    #[test]
    fn the_real_desk_refuses_a_base_it_knows_only_by_its_hash() {
        let dir = Scratch::new("document-desk-hash");
        let (paths, store) = machine(&dir);
        let session = crate::drafts::Session {
            store: store.clone(),
            paths: &paths,
        };
        let document = OnDisk::open(&session).unwrap();
        let before = document.content().clone();
        let mut docs = Documents::new(
            document,
            Box::new(OnDisk::new(store, paths.configdir.join("vtium.conf"))),
        );
        let hash_only = Base {
            hash: Some(crate::store::hash(b"another file\n")),
            text: None,
        };
        let refused = docs
            .change(Change::new("a base", Edit::Base(hash_only)))
            .unwrap_err();
        assert_eq!(refused, words::BASE_WITHOUT_TEXT);
        assert_eq!(docs.document().content(), &before);
    }

    #[test]
    fn a_write_cut_short_leaves_the_draft_on_disk_as_the_screen_shows_it() {
        let dir = Scratch::new("document-desk-cut-short");
        let (paths, store) = machine(&dir);
        let session = crate::drafts::Session {
            store: store.clone(),
            paths: &paths,
        };
        let document = OnDisk::open(&session).unwrap();
        let name = document.name().to_owned();
        let mut docs = Documents::new(
            document,
            Box::new(OnDisk::new(
                store.clone(),
                paths.configdir.join("vtium.conf"),
            )),
        );
        // a folder where the font set's file goes, so its write fails
        // after vtium.conf's went through
        let blocked = store.frits_path(&name).unwrap().join("mine.vtfrit");
        std::fs::create_dir_all(blocked.join("in-the-way")).unwrap();
        let before = docs.document().content().clone();
        let edit = Edit::All(vec![
            Edit::Text(format!("{INSTALLED}[look Other]\nfont-name = mine\n")),
            Edit::FontSet {
                frit: "mine".to_owned(),
                edit: FontSetEdit::Keep("source=builtin:unifont\n".to_owned()),
            },
        ]);
        let refused = docs.change(Change::new("a look's font set", edit));
        assert!(refused.is_err(), "{refused:?}");
        assert_eq!(docs.document().content(), &before, "the screen keeps it");
        let on_disk = docs.desk().read(&name).unwrap().unwrap();
        assert_eq!(on_disk.text, before.text, "the draft on disk keeps it");
        assert_eq!(on_disk.font_sets.kept, before.font_sets.kept);
        assert_eq!(on_disk.active, before.active);
        assert_eq!(on_disk.base, before.base);

        // a new draft that cannot be written whole is not left behind
        let fresh = store.frits_path("fresh").unwrap().join("mine.vtfrit");
        std::fs::create_dir_all(fresh.join("in-the-way")).unwrap();
        let mut sets = FritChanges::default();
        sets.kept
            .insert("mine".to_owned(), "source=builtin:unifont\n".to_owned());
        let content = Content {
            text: "# fresh\n".to_owned(),
            font_sets: sets,
            ..Content::default()
        };
        let mut desk = OnDisk::new(store.clone(), paths.configdir.join("vtium.conf"));
        assert!(desk.write("fresh", &content).is_err());
        assert_eq!(desk.read("fresh").unwrap(), None);
        assert_eq!(desk.configurations().unwrap(), [name]);
    }

    /// The documents over a desk in memory: north open with one change,
    /// and the drafts spare and kiosk kept.
    fn three() -> Documents {
        let content = |text: &str| Content {
            text: text.to_owned(),
            base: Base::of(Some(INSTALLED)),
            ..Content::default()
        };
        let desk = InMemory::new()
            .with_draft("north", content(INSTALLED))
            .with_draft("spare", content("# spare\n"))
            .with_draft("kiosk", content("# kiosk\n"));
        let installed = Installed {
            text: Some(INSTALLED.to_owned()),
            frits: BTreeMap::new(),
            schemes: Default::default(),
        };
        let open = Document::new("north", content(INSTALLED), installed);
        let mut docs = Documents::new(open, Box::new(desk));
        docs.change(Change::new(
            "a line",
            Edit::Text(format!("{INSTALLED}mouse\n")),
        ))
        .unwrap();
        docs
    }

    #[test]
    fn a_rename_moves_the_draft_and_its_history_and_refuses_a_name_in_use() {
        let mut docs = three();
        // spare gets a step of its own while it is open, then north again
        let spare = docs.desk().read("spare").unwrap().unwrap();
        let installed = docs.document().installed().clone();
        let north = docs.document().clone();
        docs.switch(Document::new("spare", spare.clone(), installed.clone()))
            .unwrap();
        docs.change(Change::new("spare's", Edit::Text("# spare 2\n".to_owned())))
            .unwrap();
        let spare = docs.document().content().clone();
        docs.switch(north).unwrap();

        docs.rename("spare", "travel").unwrap();
        let names = docs.desk().configurations().unwrap();
        assert_eq!(names, ["kiosk", "north", "travel"]);
        assert_eq!(docs.desk().read("travel").unwrap(), Some(spare.clone()));
        docs.switch(Document::new("travel", spare, installed))
            .unwrap();
        assert_eq!(
            docs.history().to_undo().map(|s| s.name.as_str()),
            Some("spare's")
        );

        // travel is open now, north was opened before, and kiosk is only
        // on the desk
        for (from, to) in [("kiosk", "travel"), ("kiosk", "north"), ("north", "kiosk")] {
            assert_eq!(
                docs.rename(from, to),
                Err(words::taken(to)),
                "{from} to {to}"
            );
        }
        docs.rename("kiosk", "kiosk").unwrap();
        assert_eq!(
            docs.rename("nosuch", "other"),
            Err(words::no_such("nosuch"))
        );
        assert_eq!(docs.desk().configurations().unwrap(), names);
    }

    #[test]
    fn a_rename_of_the_open_configuration_renames_the_document_too() {
        let mut docs = three();
        docs.rename("north", "desk").unwrap();
        assert_eq!(docs.document().name(), "desk");
        assert_eq!(
            docs.desk().configurations().unwrap(),
            ["desk", "kiosk", "spare"]
        );
        // the next change writes the draft under its new name, and the
        // history goes on
        docs.change(Change::new("another", Edit::Text("# desk\n".to_owned())))
            .unwrap();
        assert_eq!(docs.desk().read("desk").unwrap().unwrap().text, "# desk\n");
        assert_eq!(docs.desk().read("north").unwrap(), None);
        assert_eq!(docs.undo().unwrap().as_deref(), Some("another"));
        assert_eq!(docs.undo().unwrap().as_deref(), Some("a line"));
    }

    #[test]
    fn a_delete_removes_a_kept_configuration_and_never_the_open_one() {
        let mut docs = three();
        assert_eq!(docs.remove("north"), Err(words::open_now("north")));
        assert_eq!(docs.document().name(), "north");
        docs.remove("kiosk").unwrap();
        assert_eq!(docs.desk().configurations().unwrap(), ["north", "spare"]);
        assert_eq!(docs.desk().read("kiosk").unwrap(), None);
        assert_eq!(docs.remove("kiosk"), Err(words::no_such("kiosk")));
        assert_eq!(docs.document().count(), 1, "the open one keeps its change");
    }

    #[test]
    fn the_real_desk_renames_and_deletes_in_the_store_and_leaves_etc_alone() {
        let dir = Scratch::new("document-desk-rename");
        let (paths, store) = machine(&dir);
        let session = crate::drafts::Session {
            store: store.clone(),
            paths: &paths,
        };
        let document = OnDisk::open(&session).unwrap();
        let name = document.name().to_owned();
        store.set_current(Some(&name)).unwrap();
        let mut docs = Documents::new(
            document,
            Box::new(OnDisk::new(
                store.clone(),
                paths.configdir.join("vtium.conf"),
            )),
        );
        docs.change(Change::new(
            "a font set",
            Edit::FontSet {
                frit: "mine".to_owned(),
                edit: FontSetEdit::Keep("source=builtin:unifont\n".to_owned()),
            },
        ))
        .unwrap();
        let spare = Content {
            text: "# spare\n".to_owned(),
            ..Content::default()
        };
        let mut desk = OnDisk::new(store.clone(), paths.configdir.join("vtium.conf"));
        desk.write("spare", &spare).unwrap();

        assert_eq!(docs.rename(&name, "spare"), Err(words::taken("spare")));
        docs.rename(&name, "laptop").unwrap();
        assert_eq!(docs.document().name(), "laptop");
        assert_eq!(store.read_draft(&name).unwrap(), None);
        let moved = docs.desk().read("laptop").unwrap().unwrap();
        assert_eq!(&moved, docs.document().content(), "the font set moved too");
        assert_eq!(store.settings().unwrap().draft.as_deref(), Some("laptop"));

        assert_eq!(docs.remove("laptop"), Err(words::open_now("laptop")));
        store.set_current(Some("spare")).unwrap();
        docs.remove("spare").unwrap();
        assert_eq!(store.read_draft("spare").unwrap(), None);
        assert_eq!(
            store.settings().unwrap().draft,
            None,
            "it is no longer current"
        );
        assert_eq!(docs.remove("spare"), Err(words::no_such("spare")));
        assert_eq!(docs.desk().configurations().unwrap(), ["laptop"]);
        let etc = std::fs::read_to_string(paths.configdir.join("vtium.conf")).unwrap();
        assert_eq!(etc, INSTALLED, "/etc is untouched");
    }

    /// The steps a change writes beside the draft let another run, the
    /// TUI's or a command's, take the change back and make it again, in
    /// the words the change was named with. A draft changed outside
    /// vtium-config is not undone, and ending the steps leaves nothing to
    /// undo.
    #[test]
    fn another_run_takes_back_the_steps_kept_beside_the_draft() {
        let dir = Scratch::new("document-steps");
        let (paths, store) = machine(&dir);
        let session = crate::drafts::Session {
            store: store.clone(),
            paths: &paths,
        };
        let desk = || {
            Box::new(OnDisk::new(
                store.clone(),
                paths.configdir.join("vtium.conf"),
            ))
        };
        let open = || Documents::new(OnDisk::open(&session).unwrap(), desk());
        let mut first = open();
        let name = first.document().name().to_owned();
        let mouse = format!("{INSTALLED}mouse\n");
        first
            .change(Change::new(
                "mouse in vtium.conf",
                Edit::Text(mouse.clone()),
            ))
            .unwrap();
        drop(first);
        let mut second = open();
        assert_eq!(second.document().count(), 1);
        assert_eq!(
            second.undo().unwrap().as_deref(),
            Some("mouse in vtium.conf")
        );
        assert_eq!(store.read_draft(&name).unwrap().as_deref(), Some(INSTALLED));
        drop(second);
        let mut third = open();
        assert_eq!(
            third.redo().unwrap().as_deref(),
            Some("mouse in vtium.conf")
        );
        assert_eq!(store.read_draft(&name).unwrap(), Some(mouse.clone()));
        drop(third);
        // a draft an editor changed no longer holds what the last step left
        let by_hand = format!("{mouse}# by hand\n");
        store.write_draft(&name, &by_hand).unwrap();
        let mut fourth = open();
        assert_eq!(
            fourth.undo(),
            Err(crate::document::words::STEPS_UNMATCHED.to_owned())
        );
        assert_eq!(store.read_draft(&name).unwrap(), Some(by_hand));
        fourth.end_steps();
        drop(fourth);
        assert_eq!(open().undo(), Ok(None));
    }

    /// Two runs open on one draft, as the TUI and a command in another
    /// terminal are, each read the draft back before they write it. Where
    /// the other run changed the draft, a run takes up the steps that run
    /// kept beside it, so its undo takes back the other run's change
    /// first, and no change or step is lost. Where the draft changed
    /// outside vtium-config, a run writes nothing.
    #[test]
    fn a_run_takes_up_the_steps_another_run_made_on_the_same_draft() {
        let dir = Scratch::new("document-steps-two-runs");
        let (paths, store) = machine(&dir);
        let session = crate::drafts::Session {
            store: store.clone(),
            paths: &paths,
        };
        let open = || {
            Documents::new(
                OnDisk::open(&session).unwrap(),
                Box::new(OnDisk::new(
                    store.clone(),
                    paths.configdir.join("vtium.conf"),
                )),
            )
        };
        let mut tui = open();
        let name = tui.document().name().to_owned();
        let mouse = format!("{INSTALLED}mouse\n");
        let sized = format!("{mouse}font-size = 14\n");
        tui.change(Change::new("mouse", Edit::Text(mouse.clone())))
            .unwrap();
        let mut command = open();
        command
            .change(Change::new("font-size", Edit::Text(sized.clone())))
            .unwrap();
        // the TUI's undo takes back the command's step, the newest
        assert_eq!(tui.undo().unwrap().as_deref(), Some("font-size"));
        assert_eq!(store.read_draft(&name).unwrap(), Some(mouse.clone()));
        assert_eq!(tui.document().text(), mouse);
        assert_eq!(tui.undo().unwrap().as_deref(), Some("mouse"));
        assert_eq!(store.read_draft(&name).unwrap().as_deref(), Some(INSTALLED));
        // and the command takes up the TUI's undos in turn
        assert_eq!(command.redo().unwrap().as_deref(), Some("mouse"));
        assert_eq!(command.redo().unwrap().as_deref(), Some("font-size"));
        assert_eq!(store.read_draft(&name).unwrap(), Some(sized.clone()));
        assert_eq!(tui.undo().unwrap().as_deref(), Some("font-size"));
        assert_eq!(store.read_draft(&name).unwrap(), Some(mouse.clone()));
        // a draft an editor changed is neither changed nor undone
        let by_hand = format!("{mouse}# by hand\n");
        store.write_draft(&name, &by_hand).unwrap();
        let unmatched = crate::document::words::STEPS_UNMATCHED.to_owned();
        let edit = Edit::Text(format!("{mouse}cursor-blink = off\n"));
        assert_eq!(
            tui.change(Change::new("cursor", edit)),
            Err(unmatched.clone())
        );
        assert_eq!(tui.undo(), Err(unmatched.clone()));
        assert_eq!(command.redo(), Err(unmatched));
        assert_eq!(store.read_draft(&name).unwrap(), Some(by_hand));
    }
}
