//! A font of your own: a file in the person's own font folders, which
//! vtium does not draw until it is installed for everyone, in the system
//! fonts folder. vtium draws only fonts that root installed.
//!
//! Space in Fonts queues a system copy with the activation. A pick from
//! the card queues it with the look. Both use the same destination and
//! check which files they would replace. An explicit install from a font's
//! detail or the Actions menu also offers to leave the font inactive.
//! Save copies the files with sudo, and Undo takes the change back.
//!
//! References:
//! - ADR-1205 D4: vtium takes a font only from a root-owned folder, so a font in the home folder is not drawn.
//! - ADR-1205 D5: installing a font of the person's as a system font, and the check first; its note of 2026-11-28: the install offers to activate the font, as one change with it.
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "When the font is not ready": a pick of a font in the home folder asks one question, and installs the font for everyone when the person saves.

use std::path::{Path, PathBuf};

use crate::document::{Change as DocumentChange, Document, Edit, Made};
use crate::fontuse::{State, judge};
use crate::found::fonts::FontFile;
use crate::ui::{Change, Command, Effect, Message, Op};

use super::{Family, Picker, words};

/// Whether `f` is a font of your own.
pub fn is_own(f: &FontFile) -> bool {
    f.resource.own
}

/// The font that the install as a system font acts on, where `f` is one
/// of your own, or why there is none.
pub fn target(f: Option<&FontFile>) -> Result<PathBuf, String> {
    match f {
        Some(f) if is_own(f) => Ok(f.path().to_path_buf()),
        Some(_) => Err(words::SYSTEM_FONT_NOT_YOURS.to_owned()),
        None => Err(words::NO_OWN_FONT.to_owned()),
    }
}

/// The commands that start the install of the fonts at `paths` as system
/// fonts, which the question names `name`: the message line says that
/// vtium-config checks the fonts, which can take seconds, and the desk
/// checks them and readies the question, which offers to activate them
/// too.
pub fn install(name: String, paths: Vec<PathBuf>) -> Vec<Command> {
    vec![
        Command::Change(Change::Say(Message {
            line: words::CHECKING_FONT.to_owned(),
            more: None,
        })),
        Command::Effect(Effect::Desk(Op::SystemFont { name, paths })),
    ]
}

/// What the Looks and Fonts tabs do when a person picks a font.
pub enum Picked {
    /// Show the question before adding any files to the draft.
    Ask(String),
    /// Apply the change or explain why the font cannot be used.
    Made(Result<Made, String>),
}

/// Both tabs ask the same question for a home font. Only a yes adds
/// the install to the draft. Without a system folder the picker can
/// still use installed fonts and explains why a home font cannot be used.
pub fn pick(
    picker: &Picker<'_>,
    look: &str,
    family: &Family,
    folder: Option<&Path>,
    confirmed: bool,
) -> Picked {
    if let Some(folder) = folder {
        if confirmed {
            return Picked::Made(pick_for_everyone(picker, look, family, None, folder));
        }
        if !in_home(picker, family).is_empty() {
            return Picked::Ask(question(picker, family, folder));
        }
    }
    Picked::Made(picker.pick(look, family, None))
}

/// The files of `family` that a pick takes and that are in the person's
/// home folder, which vtium draws only once they are installed for
/// everyone. None where the family is installed for everyone, or where
/// the draft already installs it.
pub fn in_home(picker: &Picker<'_>, family: &Family) -> Vec<PathBuf> {
    let changes = &picker.document.content().active;
    picker
        .pick_files(family)
        .into_iter()
        .filter(|p| {
            matches!(
                judge(p, changes, picker.machine),
                State::FailsTrust { own: true, .. }
            )
        })
        .collect()
}

/// The question a pick of `family` asks when the font is in the person's
/// home folder, whose install copies it into `folder`. Where that folder
/// holds another file of the name of one of the font's files, the
/// question says that the install replaces it. A file there with the same
/// bytes is no file to replace, since the font then stands as that system
/// copy and is not in the home folder.
pub fn question(picker: &Picker<'_>, family: &Family, folder: &Path) -> String {
    let replaces = replacements(&in_home(picker, family), folder);
    words::install_for_everyone(&family.name, &replaces)
}

/// The names of existing files that Save would replace. The font states
/// already treat identical copies as system fonts.
pub fn replacements(home: &[PathBuf], folder: &Path) -> Vec<String> {
    home.iter()
        .filter_map(|source| source.file_name())
        .filter(|name| std::fs::symlink_metadata(folder.join(name)).is_ok())
        .map(|name| name.to_string_lossy().into_owned())
        .collect()
}

/// Where Save can install a personal font under its own file name.
pub fn destination(source: &Path, folder: &Path) -> Result<PathBuf, String> {
    let name = source
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| crate::apply::valid_font_name(n))
        .ok_or_else(|| words::not_installable(&source.display().to_string()))?;
    Ok(folder.join(name))
}

/// The one change that gives the look `look` the font `family`, at
/// `size` points where one is given, as [`Picker::pick`] makes it, after
/// the person said yes to [`question`]: each file of the font in the home
/// folder is installed for everyone into `folder`, the system fonts
/// folder, and the pick activates the installed copies in their place. A
/// font with no file in the home folder is picked as [`Picker::pick`]
/// picks it. `Err` says why not: a file's name cannot be a system font's,
/// or the pick itself refuses.
pub fn pick_for_everyone(
    picker: &Picker<'_>,
    look: &str,
    family: &Family,
    size: Option<&str>,
    folder: &Path,
) -> Result<Made, String> {
    let home = in_home(picker, family);
    if home.is_empty() {
        return picker.pick(look, family, size);
    }
    let mut edits: Vec<Edit> = Vec::new();
    for source in &home {
        edits.push(Edit::Install {
            source: source.clone(),
            target: Some(destination(source, folder)?),
        });
    }
    edits.push(Edit::Picked(home));
    let document = picker.document;
    let installed = Edit::All(edits.clone());
    let content = document
        .content()
        .edited(&installed, document.installed())?;
    let after = Document::new(document.name(), content, document.installed().clone());
    let made = Picker {
        document: &after,
        frits: picker.frits,
        machine: picker.machine,
        files: picker.files,
        console: picker.console,
    }
    .pick(look, family, size)?;
    match made.change.edit {
        Edit::All(pick) => edits.extend(pick),
        one => edits.push(one),
    }
    Ok(Made {
        change: DocumentChange::new(made.change.name, Edit::All(edits)),
        said: made.said,
    })
}
