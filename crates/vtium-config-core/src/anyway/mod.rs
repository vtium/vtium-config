//! The one question that vtium-config asks wherever it runs the
//! configuration through the check before it saves or installs it, and the
//! check finds problems: "Save anyway, with 2 problems?" in the TUI, or
//! "Install anyway, with 2 problems?" at an install. The question offers
//! four choices: `p` lists the problems, `e` opens vtium.conf in the
//! person's editor and checks the file again when the editor exits, `y`
//! saves or installs anyway, and Esc, or no at a terminal, goes back.
//!
//! The question's words and its keys live here once. The TUI's Save, its
//! Edit as text, and the commands `edit`, `install`, each command's
//! `--install` and `restore --apply` take them from here. A command at a
//! terminal asks it as a prompt, `Install anyway, with 2 problems?
//! [y/N/p/e]`, through [`ask`]. `apply` runs as root and never asks it: it
//! refuses what the check finds, and names `vtium config install`.
//!
//! References:
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 19:
//!   every check asks one question, with its count, its four choices and
//!   its prompt at a terminal.
//! - ADR-1403 D8, its note of 2026-11-28: Save anyway installs every
//!   problem the check reports.

pub mod words;

use std::io::{BufRead, Write};

use crate::drafts::Checked;
use crate::outcome::Fail;

/// The key that lists the problems: `[p] Problems`.
pub const PROBLEMS: char = 'p';

/// The key that opens vtium.conf in the person's editor: `[e] Edit as
/// text`.
pub const EDIT: char = 'e';

/// The key that saves or installs anyway: `[y]`.
pub const YES: char = 'y';

/// What the question asks to go on with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    /// Save, in the TUI: Save's review and Edit as text.
    Save,
    /// An install: `install`, `--install`, `edit` and `restore --apply`.
    Install,
}

/// The question over `n` problems, as `verb` asks it.
pub fn question(verb: Verb, n: usize) -> String {
    words::question(verb, n)
}

/// What the check found, as the question counts it: the problem lines,
/// and how many problems they hold. A check that passed, or found only
/// fonts this machine lacks, holds none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub problems: Vec<String>,
    pub count: usize,
}

impl Found {
    /// What `checked` holds for the question.
    pub fn of(checked: &Checked) -> Found {
        if checked.clears() {
            return Found::default();
        }
        Found {
            problems: checked.problems.clone(),
            count: checked.count().max(1),
        }
    }

    /// Whether the check left no problem to ask about.
    pub fn clear(&self) -> bool {
        self.count == 0
    }
}

/// One answer typed at the prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    Yes,
    No,
    Problems,
    Edit,
}

/// The answer that `line` says: `y` or `yes`, `p`, `e`, and no for
/// anything else, an empty line included, since no is the default.
fn answer(line: &str) -> Answer {
    let line = line.trim().to_lowercase();
    match line.as_str() {
        "yes" => Answer::Yes,
        _ => match line.chars().collect::<Vec<_>>().as_slice() {
            [YES] => Answer::Yes,
            [PROBLEMS] => Answer::Problems,
            [EDIT] => Answer::Edit,
            _ => Answer::No,
        },
    }
}

/// What the prompt ended with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    /// The person answered yes: the install goes on with the problems.
    Yes,
    /// The person answered no, or standard input ended: nothing is
    /// installed.
    No,
    /// An edit left no problem, so the install goes on with nothing to
    /// accept.
    Clear,
}

/// Asks the question as a prompt on `out`, reading the answers from
/// `input`, over what the check found, `found`. `p` prints the problems
/// and asks again. `e` runs `edit`, which runs the person's editor and
/// checks the file again: with problems left, the prompt asks again with
/// the new count, and with none, it ends with [`Asked::Clear`]. An answer
/// that cannot be read, or the end of `input`, is no.
pub fn ask(
    verb: Verb,
    mut found: Found,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
    edit: &mut dyn FnMut(&mut dyn Write) -> Result<Found, Fail>,
) -> Result<Asked, Fail> {
    if found.clear() {
        return Ok(Asked::Clear);
    }
    loop {
        let _ = write!(out, "{} ", words::prompt(verb, found.count));
        let _ = out.flush();
        let mut line = String::new();
        match input.read_line(&mut line) {
            Ok(0) | Err(_) => {
                let _ = writeln!(out);
                return Ok(Asked::No);
            }
            Ok(_) => {}
        }
        match answer(&line) {
            Answer::Yes => return Ok(Asked::Yes),
            Answer::No => return Ok(Asked::No),
            Answer::Problems => {
                for problem in &found.problems {
                    let _ = writeln!(out, "{problem}");
                }
            }
            Answer::Edit => {
                found = edit(out)?;
                if found.clear() {
                    return Ok(Asked::Clear);
                }
            }
        }
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    fn found(n: usize) -> Found {
        Found {
            problems: (1..=n).map(|i| format!("vtium.conf:{i}: bad")).collect(),
            count: n,
        }
    }

    fn play(verb: Verb, start: Found, typed: &str, after_edit: &[Found]) -> (Asked, String, usize) {
        let mut out = Vec::new();
        let mut input = typed.as_bytes();
        let mut edits = after_edit.iter().cloned();
        let mut ran = 0;
        let asked = ask(verb, start, &mut input, &mut out, &mut |_| {
            ran += 1;
            Ok(edits.next().unwrap_or_default())
        })
        .unwrap();
        (asked, String::from_utf8(out).unwrap(), ran)
    }

    #[test]
    fn the_question_counts_the_problems_for_save_and_for_an_install() {
        assert_eq!(question(Verb::Save, 1), words::question(Verb::Save, 1));
        assert!(question(Verb::Save, 1).starts_with("Save anyway"));
        assert!(question(Verb::Install, 2).starts_with("Install anyway"));
        assert_ne!(question(Verb::Save, 1), question(Verb::Save, 2));
    }

    #[test]
    fn y_installs_anyway_and_anything_else_is_no() {
        for yes in ["y\n", "Y\n", "yes\n", " y \n"] {
            assert_eq!(
                play(Verb::Install, found(2), yes, &[]).0,
                Asked::Yes,
                "{yes:?}"
            );
        }
        for no in ["\n", "n\n", "N\n", "x\n", ""] {
            assert_eq!(
                play(Verb::Install, found(2), no, &[]).0,
                Asked::No,
                "{no:?}"
            );
        }
        let (_, said, _) = play(Verb::Install, found(2), "n\n", &[]);
        assert_eq!(said, format!("{} ", words::prompt(Verb::Install, 2)));
    }

    #[test]
    fn p_prints_the_problems_and_asks_again() {
        let (asked, said, ran) = play(Verb::Install, found(2), "p\nn\n", &[]);
        assert_eq!(asked, Asked::No);
        assert_eq!(ran, 0);
        let prompt = words::prompt(Verb::Install, 2);
        assert_eq!(
            said,
            format!("{prompt} vtium.conf:1: bad\nvtium.conf:2: bad\n{prompt} ")
        );
    }

    #[test]
    fn e_edits_then_asks_again_with_the_new_count_or_goes_on_when_none_is_left() {
        let (asked, said, ran) = play(Verb::Install, found(2), "e\ny\n", &[found(1)]);
        assert_eq!((asked, ran), (Asked::Yes, 1));
        assert!(
            said.ends_with(&format!("{} ", words::prompt(Verb::Install, 1))),
            "{said}"
        );
        let (asked, _, ran) = play(Verb::Install, found(2), "e\n", &[Found::default()]);
        assert_eq!((asked, ran), (Asked::Clear, 1));
    }

    #[test]
    fn nothing_found_asks_nothing() {
        let (asked, said, _) = play(Verb::Install, Found::default(), "y\n", &[]);
        assert_eq!((asked, said.as_str()), (Asked::Clear, ""));
    }
}
