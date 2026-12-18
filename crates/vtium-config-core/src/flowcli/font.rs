//! `look set NAME --font FONT [--size PT]`: gives a look the font the
//! person names, through the pick the TUI's font picker makes
//! ([`crate::fontpick::Picker::pick`]), so both say the same words and
//! write the same draft.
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

use crate::discover::Described;
use crate::document::OnDisk;
use crate::fontpick::{Family, Picker, Resolved, names, words};
use crate::fontuse::{Copies, table::with_machine};
use crate::found::{Fonts, Places};
use crate::outcome::Fail;
use crate::ui::shared::FontReads;

use super::{Args, Command};

/// The options `look set --font` takes besides `--font`: the size, and the
/// options of every change.
pub(super) const WITH_FONT: [&str; 4] = ["--font", "--size", "--dry-run", "--install"];

impl Command<'_, '_> {
    /// `look set LOOK --font TYPED [--size PT]`: the pick of the font
    /// `typed` names for the look `look`, as one change. A name that
    /// matches no installed font, or more than one, changes nothing and
    /// lists the fonts to pick from, exit 1: more than one each with its
    /// file, since the path of a font's file names that font.
    pub(super) fn look_font(&mut self, args: &Args, look: &str, typed: &str) -> Result<(), Fail> {
        let paths = self.session.paths;
        let document = OnDisk::open(self.session)?;
        let targets = paths.targets();
        let places = Places::system(
            Some(document.text()),
            crate::batch::rule_user(&targets, &paths.sudo),
            &targets,
        );
        let reads = FontReads::read(paths, rustix::process::geteuid().as_raw());
        let mut fonts = crate::found::font_files(&places);
        describe(&mut fonts, &paths.helper);
        let files = names::named_files(&fonts, &names::name_table_families);
        let frits = paths.frits.as_deref().ok();
        let console =
            crate::using::console_head_in(document.text(), crate::using::named_head().as_deref());
        let made = with_machine(&reads, &fonts, &Copies::default(), |machine| {
            let picker = Picker {
                document: &document,
                frits,
                machine,
                files: &files,
                console: console.as_deref(),
            };
            match picker.resolve(typed) {
                Resolved::One(family) => picker
                    .pick(look, &family, args.value("--size"))
                    .map_err(Fail::Check),
                Resolved::Several(families) => Err(Fail::Check(listed(
                    &words::more_than_one(typed),
                    &families,
                    true,
                ))),
                Resolved::Closest(families) => {
                    let none = words::no_font_named(typed);
                    Err(Fail::Check(if families.is_empty() {
                        none
                    } else {
                        listed(&format!("{none}\n{}", words::CLOSEST), &families, false)
                    }))
                }
            }
        })?;
        self.change_on(args, document, None, |_, _| Ok(Some(made)))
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
/// helper's, which the cache then keeps. A file the font helper gives no
/// answer for stands for its family by its file's name.
fn describe(fonts: &mut Fonts, helper: &crate::specimen::Helper) {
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
        let said = crate::discover::describe(helper, &ask);
        for ((path, stamp), described) in sorted.unknown.into_iter().zip(said) {
            if matches!(described, Described::Unknown(_)) {
                continue;
            }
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
}
