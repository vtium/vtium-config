//! Save's review: what saving changes, read from the open document when
//! the review opens. It lists the lines of vtium.conf that differ from the
//! installed file as hunks with a few lines of context, or the whole file
//! after `[w]`; then the font sets and color schemes the save changes, and
//! the active resources it changes, each kind under its own heading, or
//! "fonts unchanged"; then the problems the check reports, those it
//! refuses the file for first; then when each part of the change takes
//! effect. A font that a font set names and this machine lacks comes
//! before all of these, with what Enter, `[f]` and Esc do about it: save
//! anyway, go to the font set, or cancel. Where the check refuses the file, the review says what the
//! person can do: fix the problems, come back later, since the draft
//! already keeps every change, or save anyway, and what saving anyway
//! means for the console. Save stays on the action bar.
//!
//! References:
//! - ADR-1403 D8, "Save: the review, then sudo once": the review's parts
//!   in their order, and its note of 2026-11-28: Save anyway, and the
//!   words that say what the person can do.
//! - ADR-1403 D11, "The frame": the problems that stop Save first, then
//!   the warnings, as the Problems list orders them.
//! - ADR-1403 D11, its note of 2026-12-03: a font set's missing font is named before Save installs, with Save anyway, Go to the font set and Cancel.
//! - ADR-1201 D5: the step after the install offers to start vtium on
//!   the VTs the heads name.
//! - ADR-1406 D9: each running vtium reloads the saved files, the batch
//!   included, and the step offers a restart only where a change waits
//!   for one.

use vtium_config_core::batch;
use vtium_config_core::drafts::{FritEdit, says_no_route};
use vtium_config_core::effect::{Offer, Parts};
use vtium_config_core::fixes::{Fix, Kind as FixKind, missing_font};
use vtium_config_core::found::Kind;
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
    /// The resources the save activates or deactivates, each kind with its
    /// lines, in the order of [`Kind::ALL`].
    active: Vec<(Kind, Vec<String>)>,
    problems: Vec<Problem>,
    /// Whether the whole file shows, rather than its changes.
    whole: bool,
    /// When each part of the change takes effect, a line each.
    when: Vec<String>,
    /// Whether the save writes the system's vtium.conf, which the vtium on
    /// each VT reads.
    system: bool,
}

/// When each part of the change takes effect, a line each: first each
/// changed key that vtium reads only when it starts, such as
/// allow-window-ops, then what the install does for the rest, as `parts`
/// says.
///
/// References:
/// - ADR-1406 D3: the keys that a reload leaves for a restart.
/// - docs/design-notes/vtium-config/ui-spec/looks.md, "How do I let
///   programs resize the console's grid?": Save's review says when a
///   setting takes effect.
fn when(installed: &str, text: &str, parts: Parts) -> Vec<String> {
    let mut out: Vec<String> = vtium_config_core::vts::restart_keys(installed, text)
        .iter()
        .map(|key| words::at_start(key))
        .collect();
    out.extend(vtium_config_core::effect::words::takes_effect(parts));
    out
}

impl Review {
    /// The review of the open document in `shared`.
    pub fn of(shared: &Shared) -> Review {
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
        let active: Vec<(Kind, Vec<String>)> = review
            .activations()
            .into_iter()
            .map(|group| {
                let lines = group.changes.iter().map(|(path, change)| match change {
                    batch::Change::Activate => format!("        +{}", path.display()),
                    batch::Change::Deactivate => format!("        -{}", path.display()),
                });
                (group.kind, lines.collect())
            })
            .collect();
        let mut problems = gather(shared);
        problems.sort_by_key(|p| !refuses(p));
        let installed = document.installed().text.clone().unwrap_or_default();
        let installed_text = installed.clone();
        let parts = Parts {
            conf: !diff::diff(&installed, document.text()).is_empty(),
            font_sets: !font_sets.is_empty(),
            schemes: !schemes.is_empty(),
            batch: !active.is_empty(),
            system: system(shared),
            // root writes the files itself, with no sudo
            sudo: shared.installs.euid != 0,
            offer: Offer::BeforeSaving,
        };
        Review {
            installed,
            text: document.text().to_owned(),
            count: document.count(),
            font_sets,
            schemes,
            active,
            problems,
            whole: false,
            when: when(&installed_text, document.text(), parts),
            system: parts.system,
        }
    }

    /// The review with `problems` in place of those the shared state
    /// holds, put in the order the review lists them.
    pub fn with_problems(mut self, mut problems: Vec<Problem>) -> Review {
        problems.sort_by_key(|p| !refuses(p));
        self.problems = problems;
        self
    }

    /// Whether `vtium check-config` refuses the file, so that Save asks
    /// before it saves anyway.
    pub fn refused(&self) -> bool {
        self.problems.iter().any(refuses)
    }

    /// The problems the check refuses the file for, in the review's order.
    pub fn refusing(&self) -> Vec<&Problem> {
        self.problems.iter().filter(|p| refuses(p)).collect()
    }

    /// Whether the check refuses the file only because it wires no
    /// complete route, which Save anyway's words name.
    ///
    /// References:
    /// - ADR-1403 D3: a valid configuration wires at least one complete
    ///   route.
    pub fn no_route_only(&self) -> bool {
        let refusing = self.refusing();
        !refusing.is_empty() && refusing.iter().all(|p| says_no_route(&p.line))
    }

    /// The first and the last line of [`Review::lines`] that say what the
    /// check refuses the file for and what the person can do about it,
    /// where the check refuses it: Save scrolls them into view when it
    /// asks whether to save anyway.
    pub fn refused_lines(&self) -> Option<(usize, usize)> {
        self.lines_marked().1
    }

    /// The fix of the first font set that names a font this machine
    /// lacks, among the problems the check finds and does not refuse the
    /// file for: `[f]` plays it, which opens the set's form on the role
    /// that names the font. `None` where no set lacks a font.
    ///
    /// References:
    /// - ADR-1403 D11, its note of 2026-12-03: Save names a set's missing font before it installs, with Save anyway, Go to the font set and Cancel.
    pub fn lacking(&self) -> Option<&Fix> {
        self.lacks().first().map(|p| &p.fix)
    }

    /// The problems that say a font set names a font this machine lacks,
    /// which the review lists first, and which Save does not refuse.
    fn lacks(&self) -> Vec<&Problem> {
        self.problems
            .iter()
            .filter(|p| p.fix.kind == FixKind::FontMissing && !refuses(p))
            .collect()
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
        self.lines_marked().0
    }

    /// The review's lines, and the first and the last of what it says
    /// about the problems the check refuses the file for.
    fn lines_marked(&self) -> (Lines, Option<(usize, usize)>) {
        let mut parts = Vec::new();
        if !self.font_sets.is_empty() {
            parts.push(vtium_config_core::drafts::frit_count(self.font_sets.len()));
        }
        if !self.schemes.is_empty() {
            parts.push(vtium_config_core::schemes::count(self.schemes.len()));
        }
        if let Some(part) = active_count(&self.active) {
            parts.push(part);
        }
        let fonts = if parts.is_empty() {
            words::FONTS_UNCHANGED.to_owned()
        } else {
            parts.join(", ")
        };
        let mut out = vec![(
            format!(" {} · {fonts}", words::changes(self.count)),
            Role::Heading,
        )];
        // with nothing changed, Save still installs, and says so first
        if self.count == 0 {
            out.push((format!(" {}", words::SAME_AGAIN), Role::Row));
        }
        // a font set that lacks a font is said first, before the changes,
        // so it is read before Save installs the set
        let lacks = self.lacks();
        if !lacks.is_empty() {
            out.push((String::new(), Role::Row));
            out.push((format!(" {}", words::lacks(lacks.len())), Role::Warning));
            // the font and its set, short enough for one line at 80
            // columns; the Problems list holds the check's whole text
            out.extend(lacks.iter().map(|p| {
                let font = missing_font(&p.line).unwrap_or(&p.line);
                let set = p.fix.item.as_deref().unwrap_or_default();
                (
                    format!("   {}", words::lacks_font(font, set)),
                    Role::Warning,
                )
            }));
            out.push((format!(" {}", words::LACKS_CHOICES), Role::Row));
            out.push((format!(" {}", words::LACKS_MEANS), Role::Dim));
        }
        out.push((String::new(), Role::Row));
        if self.whole {
            out.push((format!(" {}", words::WHOLE_FILE), Role::Heading));
            for line in diff::whole_file(&self.installed, &self.text) {
                out.push(super::diff_line(&line));
            }
        } else {
            let d = diff::diff(&self.installed, &self.text);
            if d.is_empty() {
                out.push((format!(" {}", words::CONF_UNCHANGED), Role::Dim));
            }
            super::hunks(&d, &mut out);
        }
        if !self.font_sets.is_empty() {
            out.push((format!(" {}", words::FONT_SETS_CHANGED), Role::Heading));
            out.extend(self.font_sets.iter().map(|l| (l.clone(), Role::Row)));
        }
        if !self.schemes.is_empty() {
            out.push((format!(" {}", words::SCHEMES_CHANGED), Role::Heading));
            out.extend(self.schemes.iter().map(|l| (l.clone(), Role::Row)));
        }
        for (kind, lines) in &self.active {
            out.push((active_heading(*kind), Role::Heading));
            out.extend(lines.iter().map(|l| (l.clone(), Role::Row)));
        }
        out.push((String::new(), Role::Row));
        let refused = self.problem_lines(&mut out);
        out.push((String::new(), Role::Row));
        out.extend(self.when.iter().map(|l| (format!(" {l}"), Role::Row)));
        (out, refused)
    }

    /// The problems: those the check refuses the file for, with what the
    /// person can do about them, then the warnings, each with its place.
    /// Returns the first and the last line of the part on the problems the
    /// check refuses the file for, where there is one.
    fn problem_lines(&self, out: &mut Lines) -> Option<(usize, usize)> {
        let stop = self.refusing();
        // the fonts a font set lacks are listed at the top of the review
        let warn: Vec<&Problem> = self
            .problems
            .iter()
            .filter(|p| !refuses(p) && p.fix.kind != FixKind::FontMissing)
            .collect();
        let lacks = self.lacks().len();
        if stop.is_empty() && warn.is_empty() {
            if lacks == 0 {
                out.push((format!(" {}", words::NO_PROBLEMS), Role::Dim));
            }
            return None;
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
        let mut refused = None;
        if !stop.is_empty() {
            let first = out.len();
            out.push((format!(" {}", words::refused(stop.len())), Role::Problems));
            out.extend(stop.iter().map(|p| (line(p), Role::Problems)));
            let choices = words::choices(stop.len(), self.no_route_only(), self.system);
            out.extend(choices.into_iter().map(|l| (format!(" {l}"), Role::Row)));
            refused = Some((first, out.len().saturating_sub(1)));
        }
        if !warn.is_empty() {
            out.push((format!(" {}", words::warnings(warn.len())), Role::Warning));
            out.extend(warn.iter().map(|p| (line(p), Role::Row)));
            // Alt+P opens the Problems list from a tab, and the review is
            // a sheet over the tab, so the way there starts with Esc;
            // where the check refuses the file, the choices above say it
            if stop.is_empty() {
                out.push((format!(" {}", words::TO_FIX), Role::Dim));
            }
        }
        refused
    }
}

/// Whether the check refuses the file for `problem`. A missing complete
/// route is a problem the check refuses the file for, though it stops
/// nothing in the Problems list, since Save asks about it as about the
/// rest.
/// Whether Save writes the system's vtium.conf, which the vtium on each
/// VT reads, rather than one in a folder that `--configdir` names.
pub fn system(shared: &Shared) -> bool {
    shared.installs.target.parent()
        == Some(vtium_config_core::places::default_configdir().as_path())
}

fn refuses(problem: &Problem) -> bool {
    problem.stops || says_no_route(&problem.line)
}

/// The review's lines, each with its role.
type Lines = Vec<(String, Role)>;

/// The widest the place column grows before it is cut.
const PLACE_COLUMNS: usize = 28;

/// The first line's count of the changes to the active resources,
/// `active`: by the kind's name where they are all of one kind, as "2
/// changes to the active fonts", and else together, as "3 changes to what
/// is active", so that the line fits in 80 columns; the headings below
/// name each kind. `None` where there is none.
fn active_count(active: &[(Kind, Vec<String>)]) -> Option<String> {
    let n: usize = active.iter().map(|(_, lines)| lines.len()).sum();
    match active {
        [] => None,
        [(kind, _)] => Some(words::active_changes(n, Some(kind.plural()))),
        _ => Some(words::active_changes(n, None)),
    }
}

/// The heading over the resources of `kind` the save activates or
/// deactivates, as " Pointer themes it activates or deactivates".
fn active_heading(kind: Kind) -> String {
    let plural = kind.plural();
    let mut letters = plural.chars();
    let first = letters.next().map(|c| c.to_ascii_uppercase());
    let kinds = format!(
        "{}{}",
        first.map(String::from).unwrap_or_default(),
        letters.as_str()
    );
    format!(" {}", words::activates_heading(&kinds))
}
