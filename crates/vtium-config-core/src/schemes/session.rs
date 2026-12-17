//! A draft's scheme changes against what is installed, for an install:
//! the changes it makes, the problems that stop it, and the changes an
//! install leaves nothing to do for; and the scheme files a change of the
//! draft moves, for a dry run.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::{SchemeChange, SchemeChanges};
use crate::drafts::Session;
use crate::outcome::Fail;

/// A scheme file as a change of the draft's schemes moves it: its path in
/// the palette folder, and its text before and after the change, `None`
/// where there is no file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemeFile {
    pub path: PathBuf,
    pub old: Option<String>,
    pub new: Option<String>,
}

impl Session<'_> {
    /// The palette folder an install of this session writes schemes into
    /// ([`super::folder`]).
    pub fn schemes_dir(&self) -> PathBuf {
        super::folder(&self.paths.targets())
    }

    /// The draft `name`'s scheme changes against the schemes installed in
    /// the palette folder, as [`super::changes`] counts them.
    pub fn scheme_changes(&self, name: &str) -> Result<Vec<SchemeChange>, Fail> {
        let folder = self.store.scheme_changes(name)?;
        Ok(self.against_installed(&folder))
    }

    /// The scheme changes `folder` makes against the schemes installed in
    /// the palette folder, as [`super::changes`] counts them.
    fn against_installed(&self, folder: &SchemeChanges) -> Vec<SchemeChange> {
        if folder.kept.is_empty() && folder.removed.is_empty() {
            return Vec::new();
        }
        super::changes(folder, &self.schemes_dir(), |path| std::fs::read(path).ok())
    }

    /// Each scheme file whose text the draft's scheme changes `before`
    /// and `after` leave different, in the order of the schemes' names: a
    /// file is the text a change gives it, the installed text where no
    /// change names it, and nothing where a change removes it. A dry run
    /// shows these beside its difference to vtium.conf.
    pub fn scheme_files_moved(
        &self,
        before: &SchemeChanges,
        after: &SchemeChanges,
    ) -> Vec<SchemeFile> {
        let before = self.against_installed(before);
        let after = self.against_installed(after);
        let dir = self.schemes_dir();
        let names: BTreeSet<&str> = before
            .iter()
            .chain(&after)
            .map(|c| c.name.as_str())
            .collect();
        let text = |changes: &[SchemeChange], path: &Path, name: &str| match changes
            .iter()
            .find(|c| c.name == name)
        {
            Some(change) => change.new.clone(),
            None => std::fs::read(path)
                .ok()
                .map(|bytes| String::from_utf8_lossy(&bytes).into_owned()),
        };
        names
            .into_iter()
            .filter_map(|name| {
                let path = super::file(&dir, name);
                let old = text(&before, &path, name);
                let new = text(&after, &path, name);
                (old != new).then_some(SchemeFile { path, old, new })
            })
            .collect()
    }

    /// What stops an install of the draft `name`, whose vtium.conf is
    /// `text`, for its schemes: each entry of its folder that is no scheme
    /// change, each scheme it adds or replaces that vtium's strict reader
    /// refuses, and each scheme it removes that `text` still names.
    pub fn scheme_problems(&self, name: &str, text: &str) -> Result<Vec<String>, Fail> {
        let folder = self.store.scheme_changes(name)?;
        let mut problems = folder.problems;
        for change in self.scheme_changes(name)? {
            let refused = match &change.new {
                Some(new) => super::refusal(&change.name, new.as_bytes()),
                None => super::naming(&change.name, text)
                    .map(|by| super::words::named(&change.name, &by)),
            };
            problems.extend(refused);
        }
        Ok(problems)
    }

    /// Takes out of the draft `name`'s folder each scheme change that the
    /// system now matches, as after an install: what is left is what an
    /// install still has to do.
    pub fn settle_schemes(&self, name: &str) -> Result<(), Fail> {
        let folder = self.store.scheme_changes(name)?;
        let dir = self.schemes_dir();
        for (scheme, text) in &folder.kept {
            if std::fs::read(super::file(&dir, scheme)).ok().as_deref() == Some(text.as_bytes()) {
                self.store.forget_scheme(name, scheme)?;
            }
        }
        for scheme in &folder.removed {
            if !super::file(&dir, scheme).exists() {
                self.store.forget_scheme(name, scheme)?;
            }
        }
        Ok(())
    }
}
