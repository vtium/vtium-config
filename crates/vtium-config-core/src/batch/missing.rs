//! `activate --missing`: Activate missing on the command line. It finds,
//! in the current draft, every font the configuration uses that is
//! installed and trusted but not active, as the TUI's Activate missing
//! finds them, and `activate` then activates them in the draft through
//! the same path as `activate PATH...`.
//!
//! The walk of the fonts in use reads what the TUI's walk reads: the
//! draft as a document, the font files the scan finds, the batch the
//! system holds, the font sets' layers and kbd's folders. A font that a
//! font set names by its family is any file with a face of that family,
//! as the font helper describes the file, so the command asks the font
//! helper to describe the files that are not active once the walk meets
//! a family. A file the font helper gives no answer for stands for a
//! family by its name, as in the TUI before the font helper answers.
//!
//! References:
//! - ADR-1205 D4, "Fonts a configuration uses but has not activated": Activate missing as one change through the normal activation path, and fonts turned off on purpose staying off.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated": the fonts turned off on purpose and those that cannot be activated, each listed apart.

use std::path::{Path, PathBuf};

use crate::discover::Described;
use crate::document::{Document, OnDisk};
use crate::drafts::Session;
use crate::fontuse::{Activated, Off, State, Used};
use crate::found::{Fonts, Places};
use crate::outcome::Fail;
use crate::ui::shared::FontReads;

use super::words;

/// What `activate --missing` read of the machine, which the walk reads
/// again after the change, and the fonts it finds.
pub(super) struct Missing {
    fonts: Fonts,
    reads: FontReads,
    /// The fonts the draft uses, as the draft stood before the change.
    pub used: Used,
    /// What Activate missing does with them.
    pub done: Activated,
}

impl Missing {
    /// The fonts the current draft of `session` uses, and what Activate
    /// missing does with them.
    pub(super) fn find(session: &Session<'_>) -> Result<Missing, Fail> {
        let paths = session.paths;
        let document = OnDisk::open(session)?;
        let targets = paths.targets();
        let places = Places::system(
            Some(document.text()),
            super::rule_user(&targets, &paths.sudo),
            &targets,
        );
        let reads = FontReads::read(paths, rustix::process::geteuid().as_raw());
        let mut missing = Missing {
            fonts: crate::found::font_files(&places),
            reads,
            used: Used::default(),
            done: Activated::default(),
        };
        missing.used = missing.walk(&document);
        if missing
            .used
            .fonts
            .iter()
            .any(|f| f.named.starts_with("font:"))
        {
            missing.describe(&paths.helper);
            missing.used = missing.walk(&document);
        }
        missing.done = Activated::of(&missing.used);
        Ok(missing)
    }

    /// Asks the font helper `helper` what each font file is that the batch
    /// does not hold, so a family a font set names finds its files as the
    /// TUI finds them. An answer that did not come is left out, so the
    /// file stands for a family by its name.
    fn describe(&mut self, helper: &crate::specimen::Helper) {
        let batch = self.reads.view.batch();
        let ask: Vec<PathBuf> = self
            .fonts
            .files()
            .iter()
            .map(|f| f.path())
            .filter(|p| !batch.holds(p))
            .map(Path::to_path_buf)
            .collect();
        if ask.is_empty() {
            return;
        }
        let answers = crate::discover::describe(helper, &ask);
        self.fonts.describe(
            ask.into_iter()
                .zip(answers)
                .filter(|(_, d)| !matches!(d, Described::Unknown(_)))
                .collect(),
        );
    }

    /// The fonts `document` uses, each with its state, against what this
    /// command read of the machine.
    pub(super) fn walk(&self, document: &Document) -> Used {
        let euid = self.reads.euid;
        let judge = |path: &Path| super::trusted(path, euid);
        let machine = crate::fontuse::Machine {
            fonts: &self.fonts,
            view: &self.reads.view,
            layers: self.reads.layers.as_deref(),
            kbd_dirs: &self.reads.kbd_dirs,
            judge: &judge,
        };
        Used::of(document, &machine)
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
