//! `look add` and `look set` with `--font FONT` give a look the font the
//! person names, through the pick the TUI's font picker makes
//! ([`crate::fontpick::Picker::pick`]), so both say the same words and
//! write the same draft. `set font-name` and `look set --frit` make the
//! same pick where their value names an installed font and no font set,
//! as the TUI does when it reads such a value in a draft.
//!
//! The command reads what the picker reads: the draft as a document, the
//! font files the scan finds, each described by the font helper or by
//! the description cache, the family names each file's name table holds,
//! the batch the system holds, the font sets' layers and kbd's folders.
//!
//! References:
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "From the command line" and "Font names": `--font` resolves the name as the picker does, and a name that matches no family prints the closest names and changes nothing.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 9: every action has a command, and both run the same code.

use std::path::PathBuf;

use crate::document::{Change, ConfEdit, Document, Edit, Made, OnDisk};
use crate::fontpick::{Family, Picker, Resolved, names, words};
use crate::fontuse::{Copies, table::with_machine};
use crate::found::{Fonts, Places};
use crate::outcome::Fail;
use crate::ui::shared::FontReads;

use super::{Args, Command};

/// The options a font pick accepts: the font, the size, and the
/// options of every change.
pub(super) const WITH_FONT: [&str; 4] = ["--font", "--size", "--dry-run", "--install"];

impl Command<'_, '_> {
    /// The pick for `look add --font` and `look set --font`: the font
    /// `typed` names for the look, as one change. A name that
    /// matches no installed font, or more than one, changes nothing and
    /// lists the fonts to pick from, exit 1: more than one each with its
    /// file, since the path of a font's file names that font.
    pub(super) fn look_font(
        &mut self,
        args: &Args,
        whose: Named<'_>,
        typed: &str,
    ) -> Result<(), Fail> {
        let document = OnDisk::open(self.session)?;
        let made = self.with_picker(&document, |picker| {
            let resolved = picker.resolve(typed);
            check_pick(picker, typed, &resolved)?;
            let family = one(&resolved, typed, &words::more_than_one(typed))?;
            whose
                .pick(picker, &family, args.value("--size"))
                .map_err(Fail::Check)
        })?;
        self.change_on(args, document, None, |_, _| Ok(Some(made)))
    }

    /// `set font-name VALUE`, `look set LOOK --frit VALUE` and `look add
    /// LOOK --frit VALUE`, where VALUE names no font set the console loads:
    /// where it names one installed font, the pick of that font for the
    /// top level or the look that `whose` names, as `look set --font`
    /// makes it, as one change, and
    /// `Ok(true)`. Where it names more than one, nothing changes and the
    /// fonts are listed, exit 1. `Ok(false)` where it names a font set or
    /// no installed font, for the command to set the value as it is.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "Font names": a name resolves as the picker resolves it, and vtium-config picks for the person only where the name matches a single family exactly.
    pub(super) fn font_name(
        &mut self,
        args: &Args,
        whose: Named<'_>,
        value: &str,
    ) -> Result<bool, Fail> {
        let document = OnDisk::open(self.session)?;
        let made = self.with_picker(&document, |picker| {
            let size = args.value("--size");
            let resolved = picker.named(value);
            if let Some(choice) = &resolved {
                check_pick(picker, value, choice)?;
            } else if value.starts_with('/') {
                names::Unanswered::of(picker.machine.fonts)
                    .file(std::path::Path::new(value))
                    .map_err(Fail::Check)?;
            }
            match resolved {
                Some(Resolved::One(family)) => whose
                    .pick(picker, &family, size)
                    .map(Some)
                    .map_err(Fail::Check),
                Some(several @ Resolved::Several(_)) => {
                    one(&several, value, &words::more_than_one_named(value)).map(|_| None)
                }
                Some(Resolved::Closest(_)) | None => Ok(None),
            }
        })?;
        let Some(made) = made else {
            return Ok(false);
        };
        self.change_on(args, document, None, |_, _| Ok(Some(made)))?;
        Ok(true)
    }

    /// Runs `f` with the picker that the TUI's font picker is, over
    /// `document`: the font files the scan finds, each described by the
    /// font helper or by the description cache, with the family names
    /// each file's name table holds, and the machine they are judged on.
    fn with_picker<R>(
        &self,
        document: &Document,
        f: impl FnOnce(&Picker<'_>) -> Result<R, Fail>,
    ) -> Result<R, Fail> {
        let paths = self.session.paths;
        let targets = paths.targets();
        let places = Places::system(
            Some(document.text()),
            crate::batch::rule_user(&targets, &paths.sudo),
            &targets,
        );
        let reads = FontReads::read(paths, rustix::process::geteuid().as_raw());
        let mut fonts = crate::found::font_files(&places);
        describe(&mut fonts, &paths.helper).map_err(Fail::Check)?;
        let files = names::named_files(&fonts, &names::name_table_families);
        let frits = paths.frits.as_deref().ok();
        let console =
            crate::using::console_head_in(document.text(), crate::using::named_head().as_deref());
        with_machine(&reads, &fonts, &Copies::default(), |machine| {
            f(&Picker {
                document,
                frits,
                machine,
                files: &files,
                console: console.as_deref(),
            })
        })
    }
}

/// An exact name still needs a face. A filename alone cannot settle it.
fn check_pick(picker: &Picker<'_>, typed: &str, resolved: &Resolved) -> Result<(), Fail> {
    let fonts = picker.machine.fonts;
    let missing = names::Unanswered::of(fonts);
    missing
        .file(std::path::Path::new(typed))
        .map_err(Fail::Check)?;
    match resolved {
        Resolved::One(family) if family.kbd => Ok(()),
        Resolved::One(family) => {
            let described = family
                .files
                .iter()
                .any(|p| fonts.file(p).is_some_and(|f| !f.faces().is_empty()));
            missing
                .family(typed, described, &family.keys)
                .map_err(Fail::Check)
        }
        _ => missing.family(typed, false, &[]).map_err(Fail::Check),
    }
}

/// Whose `font-name` a command gives a value: the top level's, a look's,
/// or the look that `look add` adds.
#[derive(Clone, Copy)]
pub(super) enum Named<'a> {
    Top,
    Look(&'a str),
    NewLook(&'a str),
}

impl Named<'_> {
    fn pick(
        self,
        picker: &Picker<'_>,
        family: &Family,
        size: Option<&str>,
    ) -> Result<Made, String> {
        match self {
            Named::Top => picker.pick_top(family, size),
            Named::Look(look) => picker.pick(look, family, size),
            Named::NewLook(look) => new_look(picker, look, family, size),
        }
    }
}

/// The one change that adds the look `look` and gives it the font
/// `family`, at `size` points where one is given: the look's section,
/// then the pick of the font for it, as [`Picker::pick`] makes it on the
/// document with the look added.
fn new_look(
    picker: &Picker<'_>,
    look: &str,
    family: &Family,
    size: Option<&str>,
) -> Result<Made, String> {
    if let Some(why) = crate::look::taken(picker.document.text(), look) {
        return Err(why);
    }
    let add = Edit::Conf(vec![ConfEdit::LookAdd {
        name: look.to_owned(),
        keys: Vec::new(),
        vtlook: None,
    }]);
    let document = picker.document;
    let content = document.content().edited(&add, document.installed())?;
    let after = Document::new(document.name(), content, document.installed().clone());
    let made = Picker {
        document: &after,
        ..*picker
    }
    .pick(look, family, size)?;
    let mut edits = vec![add];
    match made.change.edit {
        Edit::All(pick) => edits.extend(pick),
        one => edits.push(one),
    }
    Ok(Made {
        change: Change::new(made.change.name, Edit::All(edits)),
        said: made.said,
    })
}

/// The one family `resolved` gives for the name `typed`; or the refusal,
/// exit 1, that lists the fonts to pick from: more than one after the line
/// `several`, each with its file, since the path of a font's file names
/// that font, or the closest where none has the name.
fn one(resolved: &Resolved, typed: &str, several: &str) -> Result<Family, Fail> {
    match resolved {
        Resolved::One(family) => Ok(family.clone()),
        Resolved::Several(families) => Err(Fail::Check(listed(several, families, true))),
        Resolved::Closest(families) => {
            let none = words::no_font_named(typed);
            Err(Fail::Check(if families.is_empty() {
                none
            } else {
                listed(&format!("{none}\n{}", words::CLOSEST), families, false)
            }))
        }
    }
}

/// `lead`, then each family of `families` on a line of its own, `by_file`
/// with the path of its first file after its name.
fn listed(lead: &str, families: &[Family], by_file: bool) -> String {
    let mut out = lead.to_owned();
    for family in families {
        out.push_str("\n  ");
        out.push_str(&family.name);
        if let (true, Some(file)) = (by_file, family.files.first()) {
            out.push_str("  ");
            out.push_str(&file.display().to_string());
        }
    }
    out
}

/// What each font file of `fonts` is: the description cache's answer
/// where it holds one for the file as it is now, and else the font
/// helper's, which the cache then keeps. An unknown family stops the pick.
fn describe(fonts: &mut Fonts, helper: &crate::specimen::Helper) -> Result<(), String> {
    let paths: Vec<PathBuf> = fonts
        .files()
        .iter()
        .map(|f| f.path().to_path_buf())
        .collect();
    let mut cache = crate::found::cache::system_file().map(crate::found::cache::Cache::open);
    let sorted = match cache.as_mut() {
        Some(cache) => cache.sort(&paths),
        None => crate::found::cache::Sorted {
            known: Vec::new(),
            unknown: paths.into_iter().map(|p| (p, None)).collect(),
        },
    };
    let mut answers = sorted.known;
    let ask: Vec<PathBuf> = sorted.unknown.iter().map(|(p, _)| p.clone()).collect();
    if !ask.is_empty() {
        let said = crate::discover::walk_descriptions(helper, &ask)?;
        for ((path, stamp), described) in sorted.unknown.into_iter().zip(said) {
            if let Some(cache) = cache.as_mut() {
                cache.put(&path, stamp, &described);
            }
            answers.push((path, described));
        }
        if let Some(cache) = cache.as_mut() {
            let _ = cache.save();
        }
    }
    fonts.describe(answers);
    Ok(())
}
