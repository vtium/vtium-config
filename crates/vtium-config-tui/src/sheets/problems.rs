//! The Problems screen, which File › Problems, Alt+P or a click on the
//! top row's problems count opens over the whole viewer: every problem in
//! one sentence, wrapped to the screen and never cut at its edge, with
//! the key that fixes it at the end of its first line, such as `[f]
//! Activate the font`. The problems that stop Save come first, then the
//! warnings, and each group in the tabs' order: Fonts, Effects, Looks,
//! Flow, Settings, then the lines of vtium.conf that no tab owns. `[f]`,
//! Enter, or a click on a problem plays the problem's fix from the fixes
//! table of vtium-config-core: a macro that goes to the problem's place
//! and, where vtium-config can resolve the problem itself, makes the
//! change, as Activate needed fonts does for the fonts the configuration
//! uses that are not active. The key's label says which the fix does. A
//! problem in a file vtium-config does not edit has no place to go to, so
//! its key shows the whole problem, as F1 does.
//! The place of a problem, as its tab and item or its line of vtium.conf,
//! and the rest of what the check says wait behind F1. With no problem,
//! the screen reads "No problems found."
//!
//! F1 says what is wrong, then what to do. Where the check's line gives
//! no advice, F1 adds it: a font that a font set names
//! and this machine lacks is to be made available on this machine, by the
//! package that installs it where vtium's catalog names the font.
//!
//! The list reads two things the shared state holds: what the check found
//! in the open document as it stands, and the fonts the document uses. A
//! font that fails the trust rule gets a warning line of its own with the
//! reason behind F1. A font that is missing gets none here, since the check
//! names each missing font itself. The list leaves out the check's lines
//! that the walk of the fonts in use answers: a font the document activates,
//! which the check calls not active until Save, a font that only a layer
//! names and that is not installed, which the set draws without, and a
//! font that is not active, which the walk's own line counts.
//! Until the check has judged the document as it stands, the list says so
//! in place of "No problems".
//!
//! References:
//! - ADR-1403 D11, "The frame" and "The menus": the screen, its place in
//!   the File menu, and its order.
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "The screens": a problem is one sentence in the person's words and the key that fixes it; its place and the check's own words wait.
//! - ADR-1403 D11, "Problems and their fixes": `[f]` and Enter play the problem's fix,
//!   which goes to the place and makes the change where it can, and each
//!   problem says what to do, a missing font with its package.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated":
//!   the fix of those fonts is Activate needed fonts.
//! - ADR-1403 D11, "Fonts that cannot be activated": a font that fails
//!   the trust rule gets a warning line with its reason, and Enter goes to
//!   the Fonts tab.
//! - ADR-1205 D4, "Fonts a configuration uses but has not activated": the
//!   batch the fonts are judged by holds the document's changes.

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use vtium_config_core::fixes::{Fix, Kind, missing_font};
use vtium_config_core::fontuse::State;
use vtium_config_core::fontuse::checked::answered;
use vtium_config_core::packages;
use vtium_config_core::ui::shared::Finding;
use vtium_config_core::ui::{Action, Shared};
use vtium_config_widgets::canvas::cells;
use vtium_config_widgets::keys::{Code, Key};
use vtium_config_widgets::roles::Role;

use super::{Act, bar_row, put, window, words};
use vtium_config_widgets::canvas;

/// The sheet's title.
pub const TITLE: &str = "Problems";

/// The row of Enter and a click on a problem, which plays its fix.
pub const GO: &str = "enter.layer.problems";

/// The row of `[f] Fix`, which plays the highlighted problem's fix.
pub const FIX: &str = "f.layer.problems";

/// The tabs' nodes in the order the list sorts each group by.
const TAB_ORDER: &[&str] = &["fonts", "effects", "looks", "flow", "settings", "help"];

/// One problem the check finds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// Whether the problem stops Save, rather than only warning.
    pub stops: bool,
    /// Where it is, as the list's first column shows it, such as
    /// `Looks › My-Look › Scripts` or `vtium.conf line 32`.
    pub place: String,
    /// The problem, in one line.
    pub line: String,
    /// The rest of what the check says, which F1 opens, where there is
    /// more than the line.
    pub more: Option<String>,
    /// Where the problem is, which sorts it among the tabs.
    pub goes: Goes,
    /// What `[f]` and Enter play: the problem's row of the fixes table,
    /// with the item its macro needs.
    pub fix: Fix,
    /// The label of `[f]` at the end of the problem's line: what the fix
    /// does.
    pub key: String,
}

/// Where a problem is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Goes {
    /// To the tab of this node, and to its item there by the tab's own
    /// index where the problem names one.
    Item {
        tab: &'static str,
        item: Option<usize>,
    },
    /// On this line of vtium.conf.
    Line(usize),
    /// Nowhere vtium-config edits, such as a line of a file the
    /// configuration does not hold: F1 opens the whole text.
    Nowhere,
}

impl Problem {
    /// The tab the problem sorts under, after every tab where it has none.
    fn order(&self) -> usize {
        match &self.goes {
            Goes::Item { tab, .. } => TAB_ORDER
                .iter()
                .position(|t| t == tab)
                .unwrap_or(TAB_ORDER.len()),
            Goes::Line(_) | Goes::Nowhere => TAB_ORDER.len(),
        }
    }
}

/// The line of `n` fonts the configuration uses that are not active, whose
/// fix is Activate needed fonts.
pub fn inactive_fonts(n: usize) -> Problem {
    Problem {
        stops: false,
        place: "Fonts".to_owned(),
        line: words::inactive_line(n),
        more: Some(words::inactive_advice(n)),
        goes: Goes::Item {
            tab: "fonts",
            item: None,
        },
        fix: Fix::new(Kind::FontsNotActive),
        key: Kind::activate_label(n).to_owned(),
    }
}

/// A font that fails the trust rule, by its name, with the check it
/// failed; `own` for a font in the person's own folders.
fn untrusted(name: &str, check: &str, own: bool) -> Problem {
    let kind = if own {
        Kind::FontOwnFolder
    } else {
        Kind::FontFailsTrust
    };
    Problem {
        stops: false,
        place: "Fonts".to_owned(),
        line: if own {
            words::own_font(name)
        } else {
            words::fails_trust(name)
        },
        more: Some(if own {
            words::own_font_advice(check)
        } else {
            words::fails_trust_advice(check)
        }),
        goes: Goes::Item {
            tab: "fonts",
            item: None,
        },
        fix: Fix::with(kind, name),
        key: kind.label().to_owned(),
    }
}

/// The check's `finding` as the list shows it: in the draft's vtium.conf
/// by its line, in Flow where no complete route is wired, and in a font
/// set's own file by that file's name.
fn checked(finding: Finding) -> Problem {
    let name = |path: &str| {
        std::path::Path::new(path)
            .file_name()
            .map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned())
    };
    let (place, goes) = match (&finding.file, finding.line) {
        (None, _) if finding.route => (
            "Flow".to_owned(),
            Goes::Item {
                tab: "flow",
                item: None,
            },
        ),
        (None, Some(n)) => (words::conf_line(n), Goes::Line(n)),
        (None, None) => ("vtium.conf".to_owned(), Goes::Line(1)),
        (Some(file), line) => {
            let place = match line {
                Some(n) => words::file_line(&name(file), n),
                None => name(file),
            };
            let goes = if file.ends_with(".vtfrit") {
                Goes::Item {
                    tab: "looks",
                    item: None,
                }
            } else {
                Goes::Nowhere
            };
            (place, goes)
        }
    };
    let fix = Fix::of_finding(&finding);
    // the check's line on a missing font says what is missing; what
    // resolves it, with the package where vtium knows it, follows
    let advice = (fix.kind == Kind::FontMissing)
        .then(|| missing_font(&finding.text).map(packages::advice))
        .flatten();
    let more = match (finding.more, advice) {
        (Some(more), Some(advice)) => Some(format!("{more} {advice}")),
        (more, advice) => more.or(advice),
    };
    Problem {
        stops: finding.stops,
        key: fix.kind.label().to_owned(),
        fix,
        place,
        line: finding.text,
        more,
        goes,
    }
}

/// The problems of the open document that the shared state holds: what
/// the check found in the document as it stands, less the lines on fonts
/// that the walk of the fonts in use answers, then the line of fonts the
/// document uses that are not active, and each font that fails the trust
/// rule. The check judges fonts against the batch the system holds, so
/// it calls a font the document activates not active until Save, and it
/// warns of a font that only a layer names and that is not installed;
/// neither is a problem of the configuration's. A problem the check
/// finds in several places, as a font set's missing font on each line
/// that names the set, is one problem, at its first place and the count
/// of the others (`merged`).
pub fn gather(shared: &Shared) -> Vec<Problem> {
    let used = shared.fonts.used();
    let mut out: Vec<Problem> = shared
        .findings()
        .unwrap_or_default()
        .into_iter()
        .filter(|f| !answered(used, &f.text) && !counted_inactive(used, &f.text))
        .map(checked)
        .collect();
    let n = used.to_activate().len();
    if n > 0 {
        out.push(inactive_fonts(n));
    }
    for font in &used.fonts {
        if let State::FailsTrust { check, own } = &font.state {
            out.push(untrusted(&font.name(), check, *own));
        }
    }
    merged(out)
}

/// Whether the check's line `text` says a font file is not active that the
/// walk `used` counts among the fonts to activate: the walk's own line
/// says it once for all of them, in the person's words, so the font is not
/// named twice.
fn counted_inactive(used: &vtium_config_core::fontuse::Used, text: &str) -> bool {
    used.fonts.iter().any(|font| {
        font.state == State::NotActive
            && font
                .path
                .as_deref()
                .is_some_and(|p| text.contains(&format!(" {} is not active", p.display()))) // not on screen: the check's words, matched in its line
    })
}

/// `problems` with each problem that says the same and plays the same fix
/// as an earlier one folded into that one, whose place then counts the
/// other places folded in, as "vtium.conf line 5 and 9 more". So a machine
/// with dozens of looks that share one missing font lists it once. The
/// same problem at the same place, as the check says it once for each
/// source line of a font set that names the missing font, is one problem
/// at one place.
fn merged(problems: Vec<Problem>) -> Vec<Problem> {
    let mut out: Vec<(Problem, Vec<String>)> = Vec::new();
    for p in problems {
        let same = out.iter_mut().find(|(q, _)| {
            q.stops == p.stops && q.line == p.line && q.more == p.more && q.fix == p.fix
        });
        match same {
            Some((first, others)) => {
                if first.place != p.place && !others.contains(&p.place) {
                    others.push(p.place);
                }
            }
            None => out.push((p, Vec::new())),
        }
    }
    out.into_iter()
        .map(|(mut p, others)| {
            if !others.is_empty() {
                p.place = words::and_more(&p.place, others.len());
            }
            p
        })
        .collect()
}

/// The screen's state: the problems in their order, and the highlighted
/// one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problems {
    problems: Vec<Problem>,
    at: Option<usize>,
    /// Whether the check has judged the document as it stands.
    checked: bool,
    /// Save anyway's question, where its `[p]` opened the list under it:
    /// the message row shows it while the list is open, and Esc asks it
    /// again.
    back: Option<crate::nav::Question>,
}

/// One line of the screen: its text, its role, the problem it belongs to,
/// and on a problem's first line, the key that fixes it, such as `[f]
/// Activate the font`, which ends the line.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Shown {
    text: String,
    role: Role,
    problem: Option<usize>,
    key: Option<String>,
}

impl Shown {
    fn plain(text: impl Into<String>, role: Role) -> Shown {
        Shown {
            text: text.into(),
            role,
            problem: None,
            key: None,
        }
    }
}

impl Problems {
    /// The screen of `problems`, put in its order: those that stop Save
    /// first, then the warnings, each group in the tabs' order, and the
    /// check's own order within a tab.
    pub fn new(mut problems: Vec<Problem>) -> Problems {
        problems.sort_by_key(|p| (!p.stops, p.order()));
        let at = (!problems.is_empty()).then_some(0);
        Problems {
            problems,
            at,
            checked: true,
            back: None,
        }
    }

    /// The list opened from Save anyway's question `question`, which stays
    /// on the message row and which Esc asks again.
    pub fn under(self, question: crate::nav::Question) -> Problems {
        Problems {
            back: Some(question),
            ..self
        }
    }

    /// The question the list was opened under, where `[p]` opened it.
    pub fn back(&self) -> Option<&crate::nav::Question> {
        self.back.as_ref()
    }

    /// The screen of the problems `shared` holds for the open document,
    /// which says so where the check has not judged the document as it
    /// stands.
    pub fn of(shared: &Shared) -> Problems {
        Problems {
            checked: shared.findings().is_some(),
            ..Problems::new(gather(shared))
        }
    }

    /// The problems in the screen's order.
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }

    /// The highlighted problem.
    pub fn highlighted(&self) -> Option<&Problem> {
        self.problems.get(self.at?)
    }

    /// Acts on `key`, which chose the row `id` of `any.problems`, or of
    /// the list under Save anyway's question.
    pub fn key(&mut self, key: &Key, id: &str) -> Act {
        match id {
            "esc.layer.problems" => Act::Close,
            crate::save::PROBLEMS_BACK => match &self.back {
                Some(question) => Act::Again(question.clone()),
                None => Act::Close,
            },
            "move.layer.problems" => {
                let last = isize::try_from(self.problems.len()).unwrap_or(isize::MAX);
                self.step(match key.code {
                    Code::Up => -1,
                    Code::Down => 1,
                    Code::PageUp => -PAGE,
                    Code::PageDown => PAGE,
                    Code::Home => -last,
                    _ => last,
                });
                Act::Stay
            }
            GO | FIX => self.fix(),
            _ => Act::Pass,
        }
    }

    /// Moves the highlight `by` problems, stopping at the first and last.
    pub fn step(&mut self, by: isize) {
        if let Some(last) = self.problems.len().checked_sub(1) {
            self.at = Some(self.at.unwrap_or(0).saturating_add_signed(by).min(last));
        }
    }

    /// A click on the screen's line `line`, the screen drawn in `area`:
    /// any line of a problem highlights it and plays its fix.
    pub fn click(&mut self, line: usize, area: Rect) -> Act {
        let shown = self.shown(usize::from(area.width));
        let top = self.top(&shown, usize::from(area.height));
        let Some(i) = shown.get(top.saturating_add(line)).and_then(|l| l.problem) else {
            return Act::Stay;
        };
        self.at = Some(i);
        self.fix()
    }

    /// Plays the highlighted problem's fix. A problem in a file
    /// vtium-config does not edit has no place to go to, and its key
    /// shows the whole problem instead, as F1 does.
    fn fix(&self) -> Act {
        match self.highlighted() {
            Some(p) if p.fix.kind == Kind::OtherFile => Act::Shell(Action::of(WHOLE)),
            Some(p) => Act::Fix(p.fix.clone()),
            None => Act::Stay,
        }
    }

    /// The highlighted problem's whole text, which F1 opens: its place as
    /// the title, then its line and the rest of what the check says.
    pub fn full_text(&self) -> Option<(String, String)> {
        let p = self.highlighted()?;
        let text = match &p.more {
            Some(more) => format!("{}\n\n{more}", p.line),
            None => p.line.clone(),
        };
        Some((p.place.clone(), text))
    }

    /// The line under the title: what the check found.
    fn summary(&self) -> String {
        let n = self.problems.len();
        let stop = self.problems.iter().filter(|p| p.stops).count();
        match (n, stop) {
            (0, _) if !self.checked => words::NOT_CHECKED.to_owned(),
            (0, _) => words::NO_PROBLEMS.to_owned(),
            (n, 0) => words::warnings(n),
            (n, s) => words::stopping(n, s),
        }
    }

    /// The screen's lines at `width` cells: the title and the summary,
    /// then each group under its heading, and each problem's sentence
    /// wrapped beside the key that fixes it, which ends its first line.
    fn shown(&self, width: usize) -> Vec<Shown> {
        // the screen's own lines wrap too, one cell in from each edge
        let line_room = width.saturating_sub(2).max(8);
        let mut out = vec![Shown::plain(format!(" {TITLE}"), Role::Heading)];
        for part in canvas::wrap(&self.summary(), line_room, usize::MAX) {
            out.push(Shown::plain(format!(" {part}"), Role::Row));
        }
        if self.problems.is_empty() {
            return out;
        }
        // a group with no problem has no heading, since the summary
        // already says what stops Save
        for (stops, heading) in [(true, words::STOP_HEADING), (false, words::WARN_HEADING)] {
            let group: Vec<usize> = (0..self.problems.len())
                .filter(|&i| self.problems.get(i).is_some_and(|p| p.stops == stops))
                .collect();
            if group.is_empty() {
                continue;
            }
            out.push(Shown::plain(String::new(), Role::Row));
            out.push(Shown::plain(format!(" {heading}"), Role::Heading));
            for i in group {
                let Some(p) = self.problems.get(i) else {
                    continue;
                };
                let role = if p.stops {
                    Role::Problems
                } else {
                    Role::Warning
                };
                let key = format!("[f] {}", p.key);
                // the sentence keeps clear of the key, two cells from it
                let room = width.saturating_sub(TEXT_INDENT + cells(&key) + 3).max(8);
                let pad = " ".repeat(TEXT_INDENT);
                for (n, part) in canvas::wrap(&p.line, room, usize::MAX)
                    .into_iter()
                    .enumerate()
                {
                    out.push(Shown {
                        text: format!("{pad}{part}"),
                        role,
                        problem: Some(i),
                        key: (n == 0).then(|| key.clone()),
                    });
                }
            }
        }
        out
    }

    /// The first line of `shown` that a screen of `rows` lines shows: the
    /// highlighted problem's lines stay in view, and where they do not all
    /// fit, its first line does.
    fn top(&self, shown: &[Shown], rows: usize) -> usize {
        let lines: Vec<usize> = shown
            .iter()
            .enumerate()
            .filter(|(_, l)| l.problem.is_some() && l.problem == self.at)
            .map(|(n, _)| n)
            .collect();
        let (Some(&first), Some(&last)) = (lines.first(), lines.last()) else {
            return 0;
        };
        window(shown.len(), rows, Some(last)).min(first)
    }

    /// Draws the screen into `area`, the highlighted problem kept in view.
    pub fn draw(&self, buf: &mut Buffer, area: Rect, color: bool) {
        super::clear(buf, area);
        let width = usize::from(area.width);
        let shown = self.shown(width);
        let rows = usize::from(area.height);
        let top = self.top(&shown, rows);
        for (y, line) in shown.iter().skip(top).take(rows).enumerate() {
            let y = u16::try_from(y).unwrap_or(u16::MAX);
            let lit = line.problem.is_some() && line.problem == self.at;
            let role = if lit {
                bar_row(buf, area, y, Role::RowHighlight, color);
                Role::RowHighlight
            } else {
                line.role
            };
            let fix = line.key.as_deref().unwrap_or("");
            let fix_w = cells(fix);
            let text_w = if fix.is_empty() {
                width
            } else {
                width.saturating_sub(fix_w.saturating_add(2))
            };
            put(
                buf,
                area,
                0,
                y,
                &super::cut(&line.text, text_w),
                role,
                color,
            );
            if !fix.is_empty() && width > fix_w {
                let x = u16::try_from(width.saturating_sub(fix_w.saturating_add(1))).unwrap_or(0);
                put(buf, area, x, y, fix, role, color);
            }
        }
    }
}

/// The row of F1 on the screen, which opens the highlighted problem's
/// whole text.
const WHOLE: &str = "f1.layer";

/// The step of PgUp and PgDn on the screen.
const PAGE: isize = 10;

/// Where a problem's sentence starts.
const TEXT_INDENT: usize = 3;

#[cfg(test)]
mod tests {
    use super::*;

    fn problem(stops: bool, tab: &'static str, line: &str) -> Problem {
        Problem {
            stops,
            place: tab.to_owned(),
            line: line.to_owned(),
            more: None,
            goes: Goes::Item { tab, item: None },
            fix: Fix::new(Kind::ConfLine),
            key: Kind::ConfLine.label().to_owned(),
        }
    }

    /// A problem's text that is longer than the screen is wide wraps
    /// beside the key that fixes it, every word of it on the screen, at
    /// 100 and at 80 columns, and no line is wider than the screen.
    #[test]
    fn a_long_problem_wraps_whole_at_100_and_at_80_columns() {
        let long = "/etc/vtium/vtium.conf: vtium's rendering process cannot read this file, so vtium starts without the settings of this file. The rendering process runs as the account vtium, and the file's mode 0600 does not let that account read the file. Run `chmod 644 /etc/vtium/vtium.conf` to let every account read the file.";
        let list = Problems::new(vec![problem(true, "vtium.conf", long)]);
        for width in [100u16, 80] {
            let area = Rect::new(0, 0, width, 30);
            let mut buf = Buffer::empty(area);
            list.draw(&mut buf, area, false);
            let rows: Vec<String> = (0..area.height)
                .map(|y| {
                    (0..area.width)
                        .map(|x| buf[(x, y)].symbol().to_owned())
                        .collect::<String>()
                })
                .collect();
            // the key at the end of the first line stands apart from the
            // sentence
            let key = format!("[f] {}", Kind::ConfLine.label());
            let words: Vec<&str> = rows
                .iter()
                .flat_map(|r| r.trim_end().trim_end_matches(&key).split_whitespace())
                .collect();
            let joined = words.join(" ");
            assert!(
                joined.contains(long),
                "{width} columns:\n{}",
                rows.join("\n")
            );
            assert!(rows.iter().all(|r| cells(r) == usize::from(width)));
            assert!(
                rows.iter()
                    .any(|r| r.trim_end().ends_with(Kind::ConfLine.label())),
                "{}",
                rows.join("\n")
            );
            assert!(!joined.contains('…'), "nothing is cut");
        }
    }

    /// A `policy` line one edit from `open`: the check's line on it,
    /// which asks whether the file meant `open`, shows whole on the
    /// Problems screen at 80×25 as the problem of its line, stopping Save,
    /// with what the error drops kept for F1.
    #[test]
    fn a_policy_typo_shows_the_checks_question_whole_at_80_columns() {
        use vtium_config_core::drafts::{Checked, Verdict};
        use vtium_config_core::fixture;
        let text = "version = 1\npolicy = opne\n[display-group desk]\n[rules]\ndisplay * -> desk\n"; // not on screen: the test's vtium.conf
        let reading = vtium_settings::reading(text.as_bytes());
        let error = reading
            .errors
            .errors
            .iter()
            .find(|e| matches!(e.problem, vtium_settings::Problem::UnreadablePolicy(_)))
            .map(|e| e.problem.to_string())
            .unwrap_or_default();
        assert!(
            error.contains("Did you mean `open`?"), // not on screen: the check's own words
            "{error}"
        );
        let mut shared = fixture::padnoir::shared();
        let shown = fixture::shown(fixture::padnoir::NAME);
        let at = shown.display();
        shared.checked(
            Checked {
                verdict: Verdict::Failed,
                problems: vec![
                    format!("{at}:2: {error}"),
                    format!("{at}:2: {}", vtium_settings::Drops::Closed),
                ],
                notes: Vec::new(),
            },
            shown.clone(),
        );
        let list = Problems::of(&shared);
        let drops = vtium_settings::Drops::Closed.to_string();
        let typo = list.problems().iter().find(|p| p.line == error);
        assert!(
            typo.is_some_and(|p| p.stops
                && p.goes == Goes::Line(2)
                && p.more.as_deref() == Some(drops.as_str())),
            "{:?}",
            list.problems()
        );
        let area = Rect::new(0, 0, 80, 25);
        let mut buf = Buffer::empty(area);
        list.draw(&mut buf, area, false);
        let rows: Vec<String> = (0..area.height)
            .map(|y| {
                (0..area.width)
                    .map(|x| buf[(x, y)].symbol().to_owned())
                    .collect::<String>()
            })
            .collect();
        let key = format!("[f] {}", Kind::BadSetting.label());
        let joined = rows
            .iter()
            .flat_map(|r| r.trim_end().trim_end_matches(&key).split_whitespace())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(joined.contains(&error), "{}", rows.join("\n"));
        assert!(!joined.contains(&drops), "{}", rows.join("\n"));
    }

    /// A problem found in several places, as a font set's missing font on
    /// each line that names the set, lists once, at its first place with
    /// the count of the others. A problem that says something else, or
    /// plays another fix, stays apart.
    #[test]
    fn the_same_problem_in_several_places_lists_once() {
        let missing = |line: usize| Problem {
            place: words::conf_line(line),
            goes: Goes::Line(line),
            fix: Fix::with(Kind::FontMissing, "proof"),
            ..problem(
                false,
                "looks",
                "Font set proof needs the font JetBrains Mono.",
            )
        };
        let other = Problem {
            fix: Fix::with(Kind::FontMissing, "card"),
            ..missing(20)
        };
        let list = merged(vec![missing(5), missing(8), missing(11), other]);
        let places: Vec<&str> = list.iter().map(|p| p.place.as_str()).collect();
        assert_eq!(
            places,
            [
                words::and_more(&words::conf_line(5), 2).as_str(),
                words::conf_line(20).as_str()
            ]
        );
    }

    /// The check says a font set's missing font once for each source line
    /// that names it, each time at the line of vtium.conf that uses the
    /// set, as on the test laptop on 2026-12-02, where the form wrote
    /// `source=font:atascii` for two roles. The list shows it once, at
    /// that one place, with no count of other places.
    #[test]
    fn the_same_problem_twice_at_one_place_lists_once_with_no_count() {
        let missing = |line: usize| Problem {
            place: words::conf_line(line),
            goes: Goes::Line(line),
            fix: Fix::with(Kind::FontMissing, "atascii"),
            ..problem(
                false,
                "looks",
                "Font set atascii needs the font no-such-font-xyz.",
            )
        };
        let list = merged(vec![missing(13), missing(13)]);
        let places: Vec<&str> = list.iter().map(|p| p.place.as_str()).collect();
        assert_eq!(places, [words::conf_line(13).as_str()]);
        let list = merged(vec![missing(13), missing(13), missing(20)]);
        let places: Vec<&str> = list.iter().map(|p| p.place.as_str()).collect();
        assert_eq!(places, [words::and_more(&words::conf_line(13), 1).as_str()]);
    }

    /// Each problem's first line ends with the key that fixes it, labelled
    /// with what its fix does, and the summary only counts.
    #[test]
    fn each_problem_ends_with_the_key_that_says_what_its_fix_does() {
        let fixes = Problem {
            fix: Fix::new(Kind::FontsNotActive),
            key: Kind::FontsNotActive.label().to_owned(),
            ..problem(false, "fonts", "a")
        };
        let goes = Problem {
            fix: Fix::with(Kind::FontMissing, "proof"),
            key: Kind::FontMissing.label().to_owned(),
            ..problem(false, "looks", "b")
        };
        let both = Problems::new(vec![fixes, goes]);
        assert_eq!(both.summary(), words::warnings(2));
        let keys: Vec<String> = both.shown(80).into_iter().filter_map(|l| l.key).collect();
        assert_eq!(keys, ["[f] Activate the fonts", "[f] Edit the font set"]);
    }

    #[test]
    fn with_no_problem_the_screen_reads_no_problems_found() {
        let list = Problems::new(Vec::new());
        let texts: Vec<String> = list.shown(80).into_iter().map(|l| l.text).collect();
        assert_eq!(texts, [" Problems", " No problems found."]);
    }

    #[test]
    fn the_highlight_stops_at_the_first_and_the_last_problem() {
        let mut list = Problems::new(vec![
            problem(false, "fonts", "a"),
            problem(false, "looks", "b"),
        ]);
        list.step(-1);
        assert_eq!(list.highlighted().map(|p| p.line.as_str()), Some("a"));
        list.step(5);
        assert_eq!(list.highlighted().map(|p| p.line.as_str()), Some("b"));
        let mut empty = Problems::new(Vec::new());
        empty.step(1);
        assert_eq!(empty.highlighted(), None);
    }

    /// The highlighted problem's lines stay in view as the highlight
    /// moves down a screen too short for every problem.
    #[test]
    fn the_highlighted_problem_stays_in_view() {
        let many: Vec<Problem> = (0..20)
            .map(|i| problem(false, "fonts", &format!("problem number {i}")))
            .collect();
        let mut list = Problems::new(many);
        list.step(19);
        let area = Rect::new(0, 0, 80, 10);
        let mut buf = Buffer::empty(area);
        list.draw(&mut buf, area, false);
        let rows: String = (0..area.height)
            .flat_map(|y| (0..area.width).map(move |x| (x, y)))
            .map(|p| buf[p].symbol().to_owned())
            .collect();
        assert!(rows.contains("problem number 19"), "{rows}");
    }
}
