//! `activate --needed`: Activate needed fonts on the command line. It finds,
//! in the current draft, every font the configuration uses that is
//! installed and trusted but not active, as the TUI's Activate needed fonts
//! finds them, and `activate` then activates them in the draft through
//! the same path as `activate PATH...`.
//!
//! The walk of the fonts in use reads what the TUI's walk reads: the
//! draft as a document, the font files the scan finds, the batch the
//! system holds, the font sets' layers and kbd's folders. A font that a
//! font set names by its family is any file with a face of that family,
//! as the font helper describes the file, so the command asks the font
//! helper to describe the files once the walk meets a family. A file
//! without an answer cannot stand for a family by its name.
//!
//! References:
//! - ADR-1205 D4, "Fonts a configuration uses but has not activated": Activate needed fonts as one change through the normal activation path, and fonts turned off on purpose staying off.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated": the fonts turned off on purpose and those that cannot be activated, each listed apart.

use std::path::PathBuf;

use crate::document::{Document, OnDisk};
use crate::drafts::Session;
use crate::fontuse::{Activated, Copies, Off, State, Used, table::with_machine};
use crate::found::{Fonts, Places};
use crate::outcome::Fail;
use crate::ui::shared::FontReads;

use super::words;

/// What `activate --needed` read of the machine, which the walk reads
/// again after the change, and the fonts it finds.
pub(crate) struct Needed {
    fonts: Fonts,
    reads: FontReads,
    /// The fonts the draft uses, as the draft stood before the change.
    pub used: Used,
    /// What Activate needed fonts does with them.
    pub done: Activated,
}

impl Needed {
    /// The fonts the current draft of `session` uses, and what Activate
    /// needed fonts does with them.
    pub(crate) fn find(session: &Session<'_>) -> Result<Needed, Fail> {
        let paths = session.paths;
        let document = OnDisk::open(session)?;
        let targets = paths.targets();
        let places = Places::system(
            Some(document.text()),
            super::rule_user(&targets, &paths.sudo),
            &targets,
        );
        let reads = FontReads::read(paths, rustix::process::geteuid().as_raw());
        let mut needed = Needed {
            fonts: crate::found::font_files(&places),
            reads,
            used: Used::default(),
            done: Activated::default(),
        };
        let mut family = false;
        needed.used = with_machine(
            &needed.reads,
            &needed.fonts,
            &Copies::default(),
            |machine| {
                Used::with_sources(&document, machine, &mut |name, _| {
                    family |= name.starts_with("font:")
                })
            },
        );
        if family {
            needed.describe(&paths.helper)?;
            let missing = crate::fontpick::names::Unanswered::of(&needed.fonts);
            let mut settled = Ok(());
            needed.used = with_machine(
                &needed.reads,
                &needed.fonts,
                &Copies::default(),
                |machine| {
                    Used::with_sources(&document, machine, &mut |name, files| {
                        if settled.is_ok() {
                            settled = match name.strip_prefix("font:") {
                                Some(family) => missing.family(family, !files.is_empty(), &[]),
                                None => files.iter().try_for_each(|p| missing.file(p)),
                            };
                        }
                    })
                },
            );
            settled.map_err(Fail::Check)?;
        }
        needed.done = Activated::of(&needed.used);
        Ok(needed)
    }

    /// An active file can also supply the family. Ask about it before
    /// accepting a match so that no file stands in by its name.
    fn describe(&mut self, helper: &crate::specimen::Helper) -> Result<(), Fail> {
        let ask: Vec<PathBuf> = self
            .fonts
            .files()
            .iter()
            .map(|f| f.path().to_path_buf())
            .collect();
        let answers = crate::discover::walk_descriptions(helper, &ask).map_err(Fail::Check)?;
        self.fonts.describe(ask.into_iter().zip(answers).collect());
        Ok(())
    }

    /// The fonts `document` uses, each with its state, against what this
    /// command read of the machine.
    pub(crate) fn walk(&self, document: &Document) -> Used {
        self.reads.walk(document, &self.fonts)
    }

    /// The lines after the fonts it activates: each font turned off on
    /// purpose, which stays off, with where it is turned off; then each
    /// font it cannot activate, with why. Each line has the columns of
    /// `activate`'s lines, tab-separated, and a last column that says why.
    pub(super) fn apart(&self) -> Vec<String> {
        let fonts = self.used.fonts.iter().filter(|f| !f.optional_absent());
        let off = fonts.clone().filter_map(|font| match &font.state {
            State::TurnedOff(by) => Some(
                [
                    words::STAYS_OFF,
                    "font",
                    &shown(font),
                    &words::turned_off_in(&off_words(by)),
                ]
                .join("\t"),
            ),
            _ => None,
        });
        let cannot = fonts.filter_map(|font| {
            let why = font.state.reason()?;
            Some([words::CANNOT_ACTIVATE, "font", &shown(font), why].join("\t"))
        });
        off.chain(cannot).collect()
    }
}

/// A font as the lines show it: its file's path, or how the font set
/// names it where no file is installed.
fn shown(font: &crate::fontuse::Font) -> String {
    font.path
        .as_deref()
        .map_or_else(|| font.named.clone(), |p| p.display().to_string())
}

/// Where a font is turned off on purpose, as the line names it.
fn off_words(by: &Off) -> String {
    match by {
        Off::BatchFile => "batch.conf".to_owned(),
        Off::List(list) => list.display().to_string(),
        Off::Document => words::THE_DRAFT.to_owned(),
    }
}
