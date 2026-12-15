//! The state baselines of the acceptance test cases' screens. The check
//! `the screen matches its baseline` compares the whole screen after a
//! step with the case's baseline for that step, a text file under the
//! cases' folder at `baselines/CASE/step-N.txt`, such as
//! `baselines/looks/create-a-new-look/step-6.txt`. Its name is
//! `CASE/step-N`, the path below `baselines/` without `.txt`.
//!
//! The screen is masked before the compare and in the stored file, so a
//! baseline holds only what every run of the case draws ([`mask`]).
//!
//! `unapproved.tsv` beside the baselines lists the baselines the maintainer
//! has not approved, one `NAME<TAB>why` a line. A listed baseline is
//! compared, and a difference is reported and fails nothing. A baseline
//! the list does not name is approved, and a difference fails. A run with
//! the bless variable writes each baseline that is missing or moved, and
//! lists each one it writes as unapproved, approved or not, since what it
//! writes comes from vtium-config's own screen. Without the variable, a
//! missing baseline fails. A baseline that no case's check names, and a
//! row of the list that names no baseline, fail as strays ([`Store::strays`]).
//!
//! Only the stand-in runner judges the check. Tier 3's runner maps the
//! case's devices onto its guest's, so its screens differ, and one
//! baseline cannot serve both.
//!
//! References:
//! - ADR-1518 D2, "The whole screen": a snapshot test against the case's
//!   state baseline for that step, judged by the stand-in runner alone,
//!   with what changes from run to run masked.
//! - ADR-1503 D10: a baseline written from vtium's own output waits for
//!   review, and its author never approves it.
//! - ADR-1503 D11: an unapproved baseline is compared and reported, and
//!   fails no run.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The folder of the baselines, under the cases' folder.
pub const BASELINES: &str = "baselines";

/// The list of the baselines that wait for the maintainer, in the
/// baselines' folder.
pub const UNAPPROVED: &str = "unapproved.tsv";

/// The variable whose presence makes a run write each baseline that is
/// missing or moved, as the scenario tests' other text snapshots do.
pub const BLESS: &str = "VTIUM_CONFIG_BLESS";

/// Why a baseline that a bless run writes waits for the maintainer.
pub const WRITTEN: &str = "written by a bless run from vtium-config's own screen, so no expectation came before it: it waits for the maintainer's review";

/// The head of a new unapproved list.
const HEAD: &str = "# The acceptance test cases' screen baselines that the maintainer has not approved: NAME and why. A listed baseline is compared, and a difference is reported and fails no run. The row goes when the maintainer approves the baseline on the picture sheet, and from then on a difference fails.\n";

/// What masks the run's temporary folder.
pub const TEMPORARY: &str = "<temporary folder>";

/// What masks the time of a version.
pub const TIME: &str = "YYYY-MM-DD hh:mm";

/// Keeps two cases that bless at once from writing the list over each
/// other: the runner plays the cases in parallel.
static LIST: Mutex<()> = Mutex::new(());

/// The name of the baseline of `case`'s screen after the step `step`.
pub fn name(case: &str, step: usize) -> String {
    format!("{case}/step-{step}")
}

/// `screen` with what changes from run to run masked:
///
/// - The run's temporary folder, `temporary`, where the case's machine
///   lies. Its path differs from one checkout and one build folder to the
///   next. Where the screen cuts the path short with `…`, the part before
///   the cut is masked too, since how much of it shows depends on its
///   length. The tail of a path cut at its start shows the case's own
///   folders, which every run shares, and stays.
/// - The time of a version, as File › History and a version's sheet show
///   it, `2026-12-15 18:26` in UTC: a version is written when the case
///   runs.
///
/// A masked row keeps its width. A path cut short fills a room of its own
/// on the screen, so the spaces that make up for its mask stand where it
/// stood, and the columns after it stay in place. A whole path's length
/// moves what follows it, so the spaces for its mask go at the row's end,
/// and the row reads the same whatever the folder's length.
pub fn mask(screen: &str, temporary: &str) -> String {
    let mut out = String::with_capacity(screen.len());
    for (i, row) in screen.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let masked = mask_times(&mask_temporary(row, temporary));
        out.push_str(&masked);
        let (was, now) = (row.chars().count(), masked.chars().count());
        if now < was {
            out.extend(std::iter::repeat_n(' ', was - now));
        }
    }
    out
}

/// `row` with each whole path of `temporary`, and each start of it that
/// the screen cuts short with `…`, replaced by [`TEMPORARY`].
fn mask_temporary(row: &str, temporary: &str) -> String {
    let temporary = temporary.trim_end_matches('/');
    if temporary.is_empty() {
        return row.to_owned();
    }
    let mut out = String::with_capacity(row.len());
    let mut rest = row;
    while let Some(at) = rest.find('/') {
        let (before, here) = rest.split_at(at);
        out.push_str(before);
        if let Some(after) = here.strip_prefix(temporary) {
            out.push_str(TEMPORARY);
            rest = after;
            continue;
        }
        // the longest start of the folder's path here, cut short by `…`
        let shared = here
            .char_indices()
            .zip(temporary.chars())
            .take_while(|((_, a), b)| a == b)
            .last()
            .map_or(0, |((i, c), _)| i + c.len_utf8());
        if shared > 1 && here[shared..].starts_with('…') {
            // the screen gives a cut path a room of its own, so the mask's
            // spaces stand where the path stood
            out.push_str(TEMPORARY);
            out.push('…');
            let hidden = here[..shared].chars().count();
            out.extend(std::iter::repeat_n(
                ' ',
                hidden.saturating_sub(TEMPORARY.chars().count()),
            ));
            rest = &here[shared + '…'.len_utf8()..];
            continue;
        }
        out.push('/');
        rest = &here[1..];
    }
    out.push_str(rest);
    out
}

/// `row` with each time of a version, `YYYY-MM-DD hh:mm`, replaced by
/// [`TIME`].
fn mask_times(row: &str) -> String {
    let chars: Vec<char> = row.chars().collect();
    let shape = "dddd-dd-dd dd:dd";
    let fits = |at: usize| {
        shape.chars().enumerate().all(|(i, s)| {
            chars.get(at + i).is_some_and(|&c| match s {
                'd' => c.is_ascii_digit(),
                s => c == s,
            })
        })
    };
    let mut out = String::with_capacity(row.len());
    let mut i = 0;
    while i < chars.len() {
        let digit_before = i > 0 && chars.get(i - 1).is_some_and(char::is_ascii_digit);
        if !digit_before && fits(i) {
            out.push_str(TIME);
            i += shape.len();
        } else if let Some(&c) = chars.get(i) {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// The rows of `want` and `got` that differ, each by its number from 1,
/// the baseline's row after `-` and the screen's after `+`.
pub fn diff(want: &str, got: &str) -> String {
    let want: Vec<&str> = want.lines().collect();
    let got: Vec<&str> = got.lines().collect();
    let mut out = Vec::new();
    for i in 0..want.len().max(got.len()) {
        let (w, g) = (want.get(i), got.get(i));
        if w != g {
            out.push(format!("row {}:", i + 1));
            if let Some(w) = w {
                out.push(format!("- {}", w.trim_end()));
            }
            if let Some(g) = g {
                out.push(format!("+ {}", g.trim_end()));
            }
        }
    }
    out.join("\n")
}

/// What a judged screen came to, when it fails nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Judged {
    /// The screen is its baseline.
    Matches,
    /// The bless run wrote the baseline, and listed it as unapproved.
    Written,
    /// The screen moved from an unapproved baseline: the rows that moved,
    /// to report.
    Moved(String),
}

/// The store of the baselines: their folder, which holds the list.
#[derive(Clone, Debug)]
pub struct Store {
    pub dir: PathBuf,
}

impl Store {
    /// The store of the cases' folder `cases`.
    pub fn of(cases: &Path) -> Store {
        Store {
            dir: cases.join(BASELINES),
        }
    }

    /// The file of the baseline `name`.
    pub fn path(&self, name: &str) -> PathBuf {
        self.dir.join(format!("{name}.txt"))
    }

    /// The names the unapproved list gives, in its order.
    pub fn unapproved(&self) -> Result<Vec<String>, String> {
        let list = self.dir.join(UNAPPROVED);
        let text = match std::fs::read_to_string(&list) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(format!("{}: {e}", list.display())),
        };
        text.lines()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'))
            .map(|(n, l)| match l.split_once('\t') {
                Some((name, why)) if !name.is_empty() && !why.trim().is_empty() => {
                    Ok(name.to_owned())
                }
                _ => Err(format!(
                    "{}:{}: a row is NAME, a tab and why",
                    list.display(),
                    n + 1
                )),
            })
            .collect()
    }

    /// Judges the masked screen `screen` against the baseline `name`, and
    /// with `bless` writes it where it is missing or moved.
    pub fn judge(&self, name: &str, screen: &str, bless: bool) -> Result<Judged, String> {
        let path = self.path(name);
        let stored = match std::fs::read_to_string(&path) {
            Ok(text) => Some(text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        if stored.as_deref() == Some(screen) {
            return Ok(Judged::Matches);
        }
        if bless {
            self.write(name, screen)?;
            return Ok(Judged::Written);
        }
        let Some(stored) = stored else {
            return Err(format!(
                "the screen has no baseline {name}, at {}; with {BLESS}=1 the run writes it, unapproved:\n{screen}",
                path.display()
            ));
        };
        let moved = diff(&stored, screen);
        if self.unapproved()?.iter().any(|n| n == name) {
            return Ok(Judged::Moved(moved));
        }
        Err(format!(
            "the screen moved from its baseline {name}, at {}; with {BLESS}=1 the run writes it again, unapproved:\n{moved}",
            path.display()
        ))
    }

    /// Writes `screen` as the baseline `name`, and lists it as unapproved
    /// where the list does not yet.
    fn write(&self, name: &str, screen: &str) -> Result<(), String> {
        let path = self.path(name);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        std::fs::write(&path, screen).map_err(|e| format!("{}: {e}", path.display()))?;
        let _held = LIST
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if self.unapproved()?.iter().any(|n| n == name) {
            return Ok(());
        }
        let list = self.dir.join(UNAPPROVED);
        let mut text = std::fs::read_to_string(&list).unwrap_or_else(|_| HEAD.to_owned());
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&format!("{name}\t{WRITTEN}\n"));
        std::fs::write(&list, text).map_err(|e| format!("{}: {e}", list.display()))
    }

    /// Each stray of the store: a baseline whose name `named` lacks, as no
    /// case's check names it, and a row of the unapproved list that names
    /// no baseline.
    pub fn strays(&self, named: &BTreeSet<String>) -> Result<Vec<String>, String> {
        let mut found = BTreeSet::new();
        files(&self.dir, &self.dir, &mut found)?;
        let mut out: Vec<String> = found
            .iter()
            .filter(|n| !named.contains(*n))
            .map(|n| {
                format!(
                    "the baseline {n}, at {}, is named by no case's check `the screen matches its baseline`",
                    self.path(n).display()
                )
            })
            .collect();
        for n in self.unapproved()? {
            if !found.contains(&n) {
                out.push(format!(
                    "{} lists {n}, which is no baseline",
                    self.dir.join(UNAPPROVED).display()
                ));
            }
        }
        Ok(out)
    }
}

/// Adds the name of each `.txt` file under `dir` to `out`, as its path
/// below `top` without `.txt`. Any other file but the list is a stray too.
fn files(top: &Path, dir: &Path, out: &mut BTreeSet<String>) -> Result<(), String> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("{}: {e}", dir.display())),
    };
    for entry in entries {
        let path = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if path.is_dir() {
            files(top, &path, out)?;
            continue;
        }
        let below = path
            .strip_prefix(top)
            .map_err(|e| format!("{}: {e}", path.display()))?
            .to_string_lossy()
            .into_owned();
        if below == UNAPPROVED {
            continue;
        }
        out.insert(below.strip_suffix(".txt").unwrap_or(&below).to_owned());
    }
    Ok(())
}
