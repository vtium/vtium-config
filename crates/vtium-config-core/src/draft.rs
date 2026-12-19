//! What a save changes (ADR-1201 D5): the files of the configuration it
//! writes, each with its text before and after, the frits and color
//! schemes it removes, and
//! the lines that differ, which the TUI's save view and the commands show
//! before anything is written.

use std::path::{Path, PathBuf};

/// One file a save replaces or writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEdit {
    /// Where the file is installed, such as `/etc/vtium/vtium.conf`.
    pub path: PathBuf,
    /// The file as it was read, `None` when it did not exist.
    pub old: Option<String>,
    /// The whole file as the save writes it.
    pub new: String,
}

/// A frit or a color scheme a save removes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Removal {
    /// The installed file, such as `/etc/vtium/fonts/old.vtfrit` or
    /// `/etc/vtium/palettes/old.palette`.
    pub path: PathBuf,
    /// Its bytes as they were read, so `apply` refuses the removal when the
    /// frit changed since.
    pub old: Vec<u8>,
}

/// Everything one save changes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// The files it writes: color schemes, frits, the batch file and
    /// vtium.conf.
    pub files: Vec<FileEdit>,
    pub removals: Vec<Removal>,
    /// The fonts of the person's own it installs as system fonts, which
    /// go in before every other file, so the batch file it writes can
    /// activate them.
    pub system_fonts: Vec<crate::apply::SystemFont>,
    /// What the install accepts from `vtium check-config` beyond a pass,
    /// because the person confirmed it. The draft's `MANIFEST` records it,
    /// and `apply` then accepts the same from the check.
    pub accepts: Accepts,
    /// What the privileged step does on the VTs once the files are
    /// written. The draft's `MANIFEST` records the person's answer to
    /// Save's question, and `apply` then enables, starts and restarts
    /// vtium itself.
    pub after: After,
    /// The draft Save's review showed, `None` where no review showed it:
    /// its vtium.conf, its font set and color scheme changes, and its
    /// changes to the active resources. The TUI's privileged step installs
    /// nothing where the draft no longer holds the same, as after a
    /// `vtium config set` or a `vtium-config scheme add` while the review
    /// was open, so Save never installs what the person did not see.
    pub reviewed: Option<Box<crate::document::Content>>,
    /// Whether the person saves away from the console, as over ssh,
    /// where no key of theirs reaches vtium's banner
    /// ([`crate::apply::at_console`]). The draft's `MANIFEST` records it,
    /// and `apply` then installs with no trial and leaves the running
    /// sessions as they are.
    pub away: bool,
}

/// What the privileged step does on the VTs once it wrote the system's
/// vtium.conf, a font set or a color scheme: vtium reads them only when it
/// starts on a VT.
///
/// References:
/// - ADR-1201 D5, "The VTs a head names, and the restart that applies the
///   file": enabling vtium on each VT a head names, and the start and
///   restart that apply the file, only after a yes.
/// - ADR-1403 D8, its note of 2026-11-28 on Save's last screen: the TUI
///   asks before sudo, and the bundle records the answer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum After {
    /// Nothing: whoever runs the install takes the step afterwards, as
    /// `vtium config install` does, asking at the terminal. In the TUI a
    /// plan with this value has not had Save's question yet. A bundle
    /// records nothing for it.
    #[default]
    Caller,
    /// The person answered no: `apply` enables vtium on each VT a head
    /// names where it is not enabled, and starts and restarts nothing.
    Enable,
    /// The person answered yes: `apply` enables vtium as for
    /// [`After::Enable`], then starts it on those VTs and restarts it on
    /// each VT it runs on.
    Restart,
}

/// What an install accepts from `vtium check-config` beyond a pass, or a
/// check that finds only fonts the machine lacks.
///
/// References:
/// - ADR-1403 D8: a missing complete route that the person confirms in
///   Save's review; and, from its note of 2026-11-28, every problem, after
///   Save anyway in the TUI.
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 19:
///   every problem, after a yes to the one question at any check, or an
///   install with `--force`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Accepts {
    /// Nothing more: the check must pass, or find only fonts this machine
    /// lacks.
    #[default]
    Nothing,
    /// A vtium.conf whose one problem is that it wires no complete route.
    NoRoute,
    /// Every problem the check reports, because the person answered yes
    /// to the one question, in Save or at an install, or ran the install
    /// with `--force`. A check that cannot run still stops the install.
    Problems,
}

impl Plan {
    /// Whether the save changes nothing.
    pub fn is_empty(&self) -> bool {
        self.files.is_empty() && self.removals.is_empty() && self.system_fonts.is_empty()
    }

    /// How many files the save writes or removes.
    pub fn len(&self) -> usize {
        self.files
            .len()
            .saturating_add(self.removals.len())
            .saturating_add(self.system_fonts.len())
    }

    /// How many font sets the save writes or removes.
    pub fn font_sets(&self) -> usize {
        self.count_ending("vtfrit")
    }

    /// How many color schemes the save writes or removes.
    pub fn schemes(&self) -> usize {
        self.count_ending("palette")
    }

    /// How many files whose names end in `.EXTENSION` the save writes or
    /// removes.
    fn count_ending(&self, extension: &str) -> usize {
        let ends = |path: &Path| path.extension().is_some_and(|e| e == extension);
        self.files
            .iter()
            .filter(|f| ends(&f.path))
            .count()
            .saturating_add(self.removals.iter().filter(|r| ends(&r.path)).count())
    }

    /// Whether the save writes the batch file, the list of active
    /// resources: vtium's own, or `batch.conf` in the configuration
    /// directory an install to other directories writes.
    pub fn writes_batch(&self) -> bool {
        self.files.iter().any(|f| {
            f.path == Path::new(vtium_settings::batch::BATCH_FILE)
                || f.path.file_name().is_some_and(|n| n == "batch.conf")
        })
    }
}

/// A line that differs between a file before and after: a line removed
/// (`new` is `None`), added (`old` is `None`), or changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The line's number in the file after, from 1; for a removed line,
    /// the number of the line before which it was.
    pub line: usize,
    pub old: Option<String>,
    pub new: Option<String>,
}

/// The lines that differ between `old` and `new`, in order: the longest
/// run of lines both keep stays, and every other line is removed or
/// added, a removal followed by an addition at one place shown as one
/// changed line.
pub fn changes(old: &str, new: &str) -> Vec<Change> {
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    // the common prefix and suffix need no table
    let lead = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let trail = a
        .iter()
        .rev()
        .zip(b.iter().rev())
        .take(a.len().min(b.len()).saturating_sub(lead))
        .take_while(|(x, y)| x == y)
        .count();
    let a_mid = a
        .get(lead..a.len().saturating_sub(trail))
        .unwrap_or_default();
    let b_mid = b
        .get(lead..b.len().saturating_sub(trail))
        .unwrap_or_default();
    // longest common subsequence of the middles, by a table of lengths
    let width = b_mid.len().saturating_add(1);
    let mut table = vec![0usize; a_mid.len().saturating_add(1).saturating_mul(width)];
    for i in (0..a_mid.len()).rev() {
        for j in (0..b_mid.len()).rev() {
            let here = i.saturating_mul(width).saturating_add(j);
            let value = if a_mid.get(i) == b_mid.get(j) {
                table
                    .get(here.saturating_add(width).saturating_add(1))
                    .map_or(1, |v| v.saturating_add(1))
            } else {
                let down = table.get(here.saturating_add(width)).copied().unwrap_or(0);
                let right = table.get(here.saturating_add(1)).copied().unwrap_or(0);
                down.max(right)
            };
            if let Some(slot) = table.get_mut(here) {
                *slot = value;
            }
        }
    }
    let at = |i: usize, j: usize| {
        table
            .get(i.saturating_mul(width).saturating_add(j))
            .copied()
            .unwrap_or(0)
    };
    let mut out: Vec<Change> = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < a_mid.len() || j < b_mid.len() {
        let line = lead.saturating_add(j).saturating_add(1);
        match (a_mid.get(i), b_mid.get(j)) {
            (Some(x), Some(y)) if x == y => {
                i = i.saturating_add(1);
                j = j.saturating_add(1);
            }
            (Some(x), y)
                if y.is_none() || at(i.saturating_add(1), j) >= at(i, j.saturating_add(1)) =>
            {
                out.push(Change {
                    line,
                    old: Some((*x).to_owned()),
                    new: None,
                });
                i = i.saturating_add(1);
            }
            (_, Some(y)) => {
                // an addition right after a removal at the same place is a
                // change of that line
                match out.last_mut() {
                    Some(last) if last.new.is_none() && last.line == line => {
                        last.new = Some((*y).to_owned());
                    }
                    _ => out.push(Change {
                        line,
                        old: None,
                        new: Some((*y).to_owned()),
                    }),
                }
                j = j.saturating_add(1);
            }
            (_, None) => break,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(line: usize, old: Option<&str>, new: Option<&str>) -> Change {
        Change {
            line,
            old: old.map(str::to_owned),
            new: new.map(str::to_owned),
        }
    }

    #[test]
    fn a_changed_line_is_one_change() {
        assert_eq!(
            changes("a\nb\nc\n", "a\nB\nc\n"),
            [change(2, Some("b"), Some("B"))]
        );
    }

    #[test]
    fn an_added_line_and_a_removed_line_are_each_one_change() {
        assert_eq!(changes("a\nc\n", "a\nb\nc\n"), [change(2, None, Some("b"))]);
        assert_eq!(changes("a\nb\nc\n", "a\nc\n"), [change(2, Some("b"), None)]);
        assert_eq!(changes("", "x\n"), [change(1, None, Some("x"))]);
    }

    #[test]
    fn the_same_text_has_no_change() {
        assert_eq!(changes("a\nb\n", "a\nb\n"), []);
        assert_eq!(changes("", ""), []);
    }

    #[test]
    fn changes_far_apart_are_each_shown() {
        assert_eq!(
            changes("1\n2\n3\n4\n5\n", "1\nX\n3\n4\n5\nY\n"),
            [change(2, Some("2"), Some("X")), change(6, None, Some("Y"))]
        );
    }
}
