//! Save's review: what saving changes, read from the open document when
//! the review opens. It lists the lines of vtium.conf that differ from the
//! installed file as hunks with a few lines of context, or the whole file
//! after `[w]`; then the font sets, color schemes, active fonts and active
//! color schemes the save changes, or "fonts unchanged"; then the problems the check reports, those that stop
//! Save first; then when each part of the change takes effect. While a
//! problem stops Save, the action bar has no Save and the review says why.
//!
//! References:
//! - ADR-1403 D8, "Save: the review, then sudo once": the review's parts
//!   in their order, and Save greyed out while the check refuses the
//!   document.
//! - ADR-1403 D11, "The frame": the problems that stop Save first, then
//!   the warnings, as the Problems list orders them.
//! - ADR-1201 D5: vtium reads vtium.conf when it starts on a VT, and the
//!   step after the install offers to start and restart it there.
//! - ADR-1205 D4, its note of 2026-11-19: an activation or a deactivation
//!   takes effect at the next login, with no restart.

use vtium_config_core::batch;
use vtium_config_core::drafts::{FritEdit, says_no_route};
use vtium_config_core::ui::Shared;
use vtium_config_core::versions::diff;
use vtium_config_widgets::roles::Role;

use super::words;
use crate::sheets::problems::{Problem, gather};

/// The review, as it opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Review {
    /// The installed vtium.conf's text, empty where none is installed.
    installed: String,
    /// The document's vtium.conf.
    text: String,
    /// The count not saved.
    count: usize,
    /// The font sets the save changes, each with its line.
    font_sets: Vec<String>,
    /// The color schemes the save changes, each with its line.
    schemes: Vec<String>,
    /// The fonts the save activates or deactivates, each with its line.
    active: Vec<String>,
    /// The color schemes the save activates or deactivates, each with its
    /// line.
    active_schemes: Vec<String>,
    problems: Vec<Problem>,
    /// A line on what Save did before the review, such as taking in the
    /// installed file's change.
    note: Option<String>,
    /// Whether the whole file shows, rather than its changes.
    whole: bool,
    /// When each part of the change takes effect, a line each.
    when: Vec<String>,
}

impl Review {
    /// The review of the open document in `shared`, with `note` under its
    /// title.
    pub fn of(shared: &Shared, note: Option<String>) -> Review {
        let document = shared.document();
        let review = document.review();
        let files = |files: &[(String, FritEdit)]| -> Vec<String> {
            files
                .iter()
                .map(|(name, edit)| match edit {
                    FritEdit::Add => format!("        +{name}  (added)"),
                    FritEdit::Replace => format!("        ~{name}  (replaced)"),
                    FritEdit::Remove => format!("        -{name}  (removed)"),
                })
                .collect()
        };
        let font_sets = files(&review.font_sets);
        let schemes = files(&review.schemes);
        let activations = review.activations();
        let active = |files: &[&(std::path::PathBuf, batch::Change)]| -> Vec<String> {
            files
                .iter()
                .map(|(path, change)| match change {
                    batch::Change::Activate => format!("        +{}", path.display()),
                    batch::Change::Deactivate => format!("        -{}", path.display()),
                })
                .collect()
        };
        let active_schemes = active(&activations.schemes);
        let active = active(&activations.others);
        let mut problems = gather(shared);
        problems.sort_by_key(|p| !p.stops);
        let installed = document.installed().text.clone().unwrap_or_default();
        let parts = words::Parts {
            conf: !diff::diff(&installed, document.text()).is_empty(),
            font_sets: !font_sets.is_empty(),
            schemes: !schemes.is_empty(),
            batch: !active.is_empty() || !active_schemes.is_empty(),
            system: shared.installs.target.parent()
                == Some(vtium_config_core::places::default_configdir().as_path()),
            // root writes the files itself, with no sudo
            sudo: shared.installs.euid != 0,
        };
        Review {
            installed,
            text: document.text().to_owned(),
            count: document.count(),
            font_sets,
            schemes,
            active,
            active_schemes,
            problems,
            note,
            whole: false,
            when: words::takes_effect(parts),
        }
    }

    /// The review with `problems` in place of those the shared state
    /// holds, put in the order the review lists them.
    pub fn with_problems(mut self, mut problems: Vec<Problem>) -> Review {
        problems.sort_by_key(|p| !p.stops);
        self.problems = problems;
        self
    }

    /// Whether a problem the check reports stops Save.
    pub fn stops(&self) -> bool {
        self.problems.iter().any(|p| p.stops)
    }

    /// Whether every problem that stops Save is a missing complete route,
    /// which Save asks about rather than refusing.
    ///
    /// References:
    /// - ADR-1403 D8: "When the only problem is a missing complete route
    ///   (D3), the second Ctrl+S asks the question of D7 before it saves".
    pub fn no_route_only(&self) -> bool {
        let mut stopping = self.problems.iter().filter(|p| p.stops).peekable();
        stopping.peek().is_some() && stopping.all(|p| says_no_route(&p.line))
    }

    /// `[w]`: the whole file, or only its changes again.
    pub fn toggle_whole(&mut self) {
        self.whole = !self.whole;
    }

    /// Whether the whole file shows.
    pub fn whole(&self) -> bool {
        self.whole
    }

    /// The review's lines, each with its role.
    pub fn lines(&self) -> Vec<(String, Role)> {
        let mut parts = Vec::new();
        if !self.font_sets.is_empty() {
            parts.push(vtium_config_core::drafts::frit_count(self.font_sets.len()));
        }
        if !self.schemes.is_empty() {
            parts.push(vtium_config_core::schemes::count(self.schemes.len()));
        }
        if !self.active.is_empty() {
            parts.push(active_count(self.active.len()));
        }
        if !self.active_schemes.is_empty() {
            parts.push(active_schemes_count(self.active_schemes.len()));
        }
        let fonts = if parts.is_empty() {
            "fonts unchanged".to_owned()
        } else {
            parts.join(", ")
        };
        let mut out = vec![(
            format!(" {} · {fonts}", words::changes(self.count)),
            Role::Heading,
        )];
        if let Some(note) = &self.note {
            out.push((format!(" {note}"), Role::Warning));
        }
        out.push((String::new(), Role::Row));
        if self.whole {
            out.push((" The whole file:".to_owned(), Role::Heading));
            for line in diff::whole_file(&self.installed, &self.text) {
                out.push(super::diff_line(&line));
            }
        } else {
            let d = diff::diff(&self.installed, &self.text);
            if d.is_empty() {
                out.push((" vtium.conf is unchanged.".to_owned(), Role::Dim));
            }
            super::hunks(&d, &mut out);
        }
        if !self.font_sets.is_empty() {
            out.push((" Font sets it changes".to_owned(), Role::Heading));
            out.extend(self.font_sets.iter().map(|l| (l.clone(), Role::Row)));
        }
        if !self.schemes.is_empty() {
            out.push((" Color schemes it changes".to_owned(), Role::Heading));
            out.extend(self.schemes.iter().map(|l| (l.clone(), Role::Row)));
        }
        if !self.active.is_empty() {
            out.push((
                " Fonts it activates or deactivates".to_owned(),
                Role::Heading,
            ));
            out.extend(self.active.iter().map(|l| (l.clone(), Role::Row)));
        }
        if !self.active_schemes.is_empty() {
            out.push((
                " Color schemes it activates or deactivates".to_owned(),
                Role::Heading,
            ));
            out.extend(self.active_schemes.iter().map(|l| (l.clone(), Role::Row)));
        }
        out.push((String::new(), Role::Row));
        self.problem_lines(&mut out);
        out.push((String::new(), Role::Row));
        out.extend(self.when.iter().map(|l| (format!(" {l}"), Role::Row)));
        out
    }

    /// The problems: those that stop Save, then the warnings, each with
    /// its place.
    fn problem_lines(&self, out: &mut Vec<(String, Role)>) {
        let stop: Vec<&Problem> = self.problems.iter().filter(|p| p.stops).collect();
        let warn: Vec<&Problem> = self.problems.iter().filter(|p| !p.stops).collect();
        if stop.is_empty() && warn.is_empty() {
            out.push((" The check reports no problems.".to_owned(), Role::Dim));
            return;
        }
        let place_w = self
            .problems
            .iter()
            .map(|p| p.place.chars().count())
            .max()
            .unwrap_or(0)
            .min(PLACE_COLUMNS);
        let line = |p: &Problem| {
            let place = crate::sheets::cut(&p.place, PLACE_COLUMNS);
            format!("   {place:<place_w$}  {}", p.line)
        };
        if !stop.is_empty() {
            let head = if self.no_route_only() {
                "Save asks first: the configuration has no complete path.".to_owned()
            } else {
                match stop.len() {
                    1 => "1 problem stops Save: vtium check-config refuses the file until it is fixed.".to_owned(),
                    n => format!("{n} problems stop Save: vtium check-config refuses the file until they are fixed."),
                }
            };
            out.push((format!(" {head}"), Role::Problems));
            out.extend(stop.iter().map(|p| (line(p), Role::Problems)));
        }
        if !warn.is_empty() {
            let head = match warn.len() {
                1 => "1 warning (saving still works):".to_owned(),
                n => format!("{n} warnings (saving still works):"),
            };
            out.push((format!(" {head}"), Role::Warning));
            out.extend(warn.iter().map(|p| (line(p), Role::Row)));
        }
        // Alt+P opens the Problems list from a tab, and the review is a
        // sheet over the tab, so the way there starts with Esc
        out.push((
            " [Esc] goes back, and [Alt+P] there lists the problems to fix.".to_owned(),
            Role::Dim,
        ));
    }
}

/// The widest the place column grows before it is cut.
const PLACE_COLUMNS: usize = 28;

/// `n` changes to the active fonts.
fn active_count(n: usize) -> String {
    match n {
        1 => "1 change to the active fonts".to_owned(),
        n => format!("{n} changes to the active fonts"),
    }
}

/// `n` changes to the active color schemes.
fn active_schemes_count(n: usize) -> String {
    match n {
        1 => "1 change to the active color schemes".to_owned(),
        n => format!("{n} changes to the active color schemes"),
    }
}
