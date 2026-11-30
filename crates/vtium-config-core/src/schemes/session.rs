//! A draft's scheme changes against what is installed, for an install:
//! the changes it makes, the problems that stop it, and the changes an
//! install leaves nothing to do for.

use std::path::PathBuf;

use super::SchemeChange;
use crate::drafts::Session;
use crate::outcome::Fail;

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
        if folder.kept.is_empty() && folder.removed.is_empty() {
            return Ok(Vec::new());
        }
        Ok(super::changes(&folder, &self.schemes_dir(), |path| {
            std::fs::read(path).ok()
        }))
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
