//! The undo steps a draft keeps beside it, in the file `NAME.undo` of the
//! drafts' folder. Each change to the draft, from the TUI or from a
//! command, is written there as the draft is written, so a command can
//! take back a change the TUI made, and the TUI can take back a change a
//! command made.
//!
//! The file holds the [`History`] whole: each step's name and what the
//! draft held before and after it, how many steps are made, where the
//! saved document stands among them, and the names of the changes not
//! saved that no step holds. When the file keeps a return to the installed files but loses the saved draft, the optional `restored` record counts the steps since that return.
//!
//! The file is a list of records, each a line with a
//! key, then for a record that carries text the text's length in bytes,
//! the text itself and a newline. A length, not a quote or an escape,
//! bounds each text, so a vtium.conf, a font set or a color scheme goes in
//! as it is, whatever it holds.
//!
//! The file keeps at most [`STEPS_MAX`] bytes. A history that would write
//! more forgets its oldest steps first, as many as it takes, and counts
//! each one it forgets that the saved document lies past as a change not
//! saved that no step holds.
//!
//! References:
//! - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): `vtium-config undo` and `redo`, once the draft keeps its undo steps beside it.
//! - ADR-1403 D8, "vtium-config's store: drafts and the library": the files a draft keeps beside it.

use std::collections::VecDeque;
use std::path::Path;

use super::undo::History;
use super::{Base, Content, Step};
use crate::batch::Changes;

/// The first line of every steps file, which names its form.
const FIRST: &str = "vtium-config undo steps 1"; // not on screen: the first line of a draft's NAME.undo file

/// The most bytes a steps file keeps.
pub const STEPS_MAX: usize = 4 << 20;

/// The text of the steps file of the draft `draft`, which keeps
/// `history`, its oldest steps forgotten until the text fits in
/// [`STEPS_MAX`] bytes.
pub fn text(history: &History, draft: &str) -> String {
    let header = |made, fork| format!("{FIRST}\nmade {made}\nfork {fork}\n"); // not on screen: the first three records of the steps file
    let mut out = header(0, 0);
    // With no steps left, every unsaved change needs its name. As steps fit, each unsaved step replaces the last such name.
    let mut lost = String::new();
    let mut starts = Vec::new();
    let names = history.names_for_file();
    let all = names.len();
    let away = history.away();
    for name in names {
        starts.push(lost.len());
        record(&mut lost, "lost", &name);
        if out.len().saturating_add(lost.len()) > STEPS_MAX {
            // Even the names exceed the limit. An empty history makes the next reader count changes from the draft.
            return out;
        }
    }
    // Try steps in the reverse of the order they would be dropped. Redo keeps its nearest steps first, then Undo keeps its newest.
    let steps = history.steps().iter().enumerate();
    let redo = steps.clone().skip(history.made());
    let undo = steps.take(history.made()).rev();
    // Drop the earlier names only if the step that restored the installed files no longer fits.
    let cancelled = starts
        .get(all.saturating_sub(away))
        .copied()
        .unwrap_or(lost.len());
    let mut start = cancelled;
    let mut kept = VecDeque::new();
    let mut bytes = 0usize;
    let (mut made, mut fork) = (0usize, 0usize);
    for (at, step) in redo.chain(undo) {
        let mut line = String::new();
        record(&mut line, "step", &step.name);
        line.push_str("before\n");
        content(&mut line, &step.before, draft);
        line.push_str("after\n");
        content(&mut line, &step.after, draft);
        if at < history.made() {
            made = made.saturating_add(1);
        }
        if at < history.fork() {
            fork = fork.saturating_add(1);
        }
        let distance = made.abs_diff(fork);
        let remaining = all.saturating_sub(distance);
        let names = starts.get(remaining).copied().unwrap_or(lost.len());
        bytes = bytes.saturating_add(line.len());
        let mut next = header(made, fork);
        let skip = if distance > away {
            // Undo can cross the restore. If the original save point is gone, the reader needs the count as well as the earlier names.
            if remaining > 0 {
                next.push_str(&format!("restored {away}\n")); // not on screen: the optional restore count in the steps file
            }
            0
        } else {
            cancelled
        };
        if next
            .len()
            .saturating_add(names.saturating_sub(skip))
            .saturating_add(bytes)
            > STEPS_MAX
        {
            break;
        }
        start = skip;
        lost.truncate(names);
        out = next;
        if at >= history.made() {
            kept.push_back(line);
        } else {
            kept.push_front(line);
        }
    }
    out.push_str(lost.get(start..).unwrap_or_default());
    out.extend(kept);
    out
}

/// Writes the record `key` that carries `text`.
fn record(out: &mut String, key: &str, text: &str) {
    out.push_str(&format!("{key} {}\n", text.len()));
    out.push_str(text);
    out.push('\n');
}

/// Writes the records of what the draft `draft` holds in `c`.
fn content(out: &mut String, c: &Content, draft: &str) {
    #[cfg(test)]
    tests::CONTENTS.with(|n| n.set(n.get().saturating_add(1)));
    record(out, "text", &c.text);
    for (name, text) in &c.font_sets.kept {
        record(out, "font-set", &format!("{name}\n{text}"));
    }
    for name in &c.font_sets.removed {
        record(out, "font-set-removed", name);
    }
    for problem in &c.font_sets.problems {
        record(out, "font-set-problem", problem);
    }
    for (name, text) in &c.schemes.kept {
        record(out, "scheme", &format!("{name}\n{text}"));
    }
    for name in &c.schemes.removed {
        record(out, "scheme-removed", name);
    }
    for problem in &c.schemes.problems {
        record(out, "scheme-problem", problem);
    }
    if !c.active.is_empty() {
        record(out, "active", &c.active.text(draft));
    }
    for path in &c.picked {
        record(out, "picked", &path.to_string_lossy());
    }
    if let Some(hash) = &c.base.hash {
        record(out, "base", hash);
    }
    if let Some(text) = &c.base.text {
        record(out, "base-text", text);
    }
}

/// The history a steps file's `text` keeps, or why it cannot be read: a
/// file of another form, cut short, or with a record out of place.
pub fn parse(text: &str) -> Result<History, String> {
    let mut rest = text
        .strip_prefix(FIRST)
        .and_then(|r| r.strip_prefix('\n'))
        .ok_or_else(|| super::words::STEPS_UNREADABLE.to_owned())?;
    let bad = || super::words::STEPS_UNREADABLE.to_owned();
    let (mut made, mut fork, mut restored) = (None, None, None);
    let mut lost = Vec::new();
    let mut steps: Vec<Step> = Vec::new();
    // which side of the last step the content records fill
    let mut after = false;
    while !rest.is_empty() {
        let (line, tail) = rest.split_once('\n').ok_or_else(bad)?;
        let (key, value) = line.split_once(' ').unwrap_or((line, ""));
        rest = tail;
        let count = |v: &str| v.parse::<usize>().map_err(|_| bad());
        match key {
            "made" => made = Some(count(value)?),
            "fork" => fork = Some(count(value)?),
            "restored" => restored = Some(count(value)?),
            "before" | "after" if value.is_empty() && !steps.is_empty() => {
                after = key == "after";
            }
            _ => {
                let len = count(value)?;
                let payload = rest.get(..len).ok_or_else(bad)?;
                rest = rest
                    .get(len..)
                    .and_then(|r| r.strip_prefix('\n'))
                    .ok_or_else(bad)?;
                match key {
                    "lost" if steps.is_empty() => lost.push(payload.to_owned()),
                    "step" => {
                        steps.push(Step {
                            name: payload.to_owned(),
                            before: Content::default(),
                            after: Content::default(),
                        });
                        after = false;
                    }
                    _ => {
                        let step = steps.last_mut().ok_or_else(bad)?;
                        let c = if after {
                            &mut step.after
                        } else {
                            &mut step.before
                        };
                        fill(c, key, payload).ok_or_else(bad)?;
                    }
                }
            }
        }
    }
    History::of_parts(
        steps,
        made.ok_or_else(bad)?,
        fork.ok_or_else(bad)?,
        lost,
        restored,
    )
    .ok_or_else(bad)
}

/// Puts the record `key`, which carries `payload`, into `c`; `None` for a
/// key no content record has.
fn fill(c: &mut Content, key: &str, payload: &str) -> Option<()> {
    let named = || payload.split_once('\n');
    match key {
        "text" => c.text = payload.to_owned(),
        "font-set" => {
            let (name, text) = named()?;
            c.font_sets.kept.insert(name.to_owned(), text.to_owned());
        }
        "font-set-removed" => {
            c.font_sets.removed.insert(payload.to_owned());
        }
        "font-set-problem" => c.font_sets.problems.push(payload.to_owned()),
        "scheme" => {
            let (name, text) = named()?;
            c.schemes.kept.insert(name.to_owned(), text.to_owned());
        }
        "scheme-removed" => {
            c.schemes.removed.insert(payload.to_owned());
        }
        "scheme-problem" => c.schemes.problems.push(payload.to_owned()),
        "active" => c.active = Changes::parse(payload, Path::new("")).ok()?,
        "picked" => {
            c.picked.insert(payload.into());
        }
        "base" => {
            c.base = Base {
                hash: Some(payload.to_owned()),
                text: c.base.text.take(),
            };
        }
        "base-text" => c.base.text = Some(payload.to_owned()),
        _ => return None,
    }
    Some(())
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::batch::Change;

    thread_local! {
        pub(super) static CONTENTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    #[test]
    fn trimming_writes_each_step_at_most_once() {
        let mut h = History::default();
        for n in 0..128 {
            h.record(Step {
                name: format!("step {n}"),
                before: Content::default(),
                after: Content {
                    text: "x".repeat(STEPS_MAX / 64),
                    ..Content::default()
                },
            });
        }
        h.saved_here();
        for _ in 0..96 {
            h.back();
        }
        CONTENTS.with(|n| n.set(0));
        let file = text(&h, "desk");
        let writes = CONTENTS.with(std::cell::Cell::get);
        assert_eq!(
            writes, 128,
            "63 steps fit and the next one exceeds the limit"
        );
        let kept = parse(&file).unwrap();
        assert_eq!(kept.steps().len(), 63);
        assert_eq!(kept.to_redo(), h.to_redo());
        assert_eq!(kept.unsaved(), h.unsaved());
    }

    #[test]
    fn even_a_list_of_lost_names_must_fit_the_file() {
        let h = History::opened(vec!["x".repeat(STEPS_MAX)]);
        let file = text(&h, "desk");
        assert!(file.len() <= STEPS_MAX);
        assert!(parse(&file).is_ok());
    }

    fn content(text: &str) -> Content {
        let mut c = Content {
            text: text.to_owned(),
            base: Base::of(Some("version = 1\n")),
            ..Content::default()
        };
        c.font_sets
            .kept
            .insert("mine".to_owned(), "source=builtin:unifont\n".to_owned());
        c.font_sets.removed.insert("mono".to_owned());
        c.schemes
            .kept
            .insert("warm".to_owned(), "color1 = #ff5555\n".to_owned());
        c.schemes.removed.insert("nord".to_owned());
        c.active.set(
            PathBuf::from("/usr/share/fonts/Terminus.otb"),
            Some(Change::Activate),
        );
        c.picked
            .insert(PathBuf::from("/usr/share/fonts/Terminus.otb"));
        c
    }

    fn history() -> History {
        let mut h = History::opened(vec!["font-name = mono in vtium.conf".to_owned()]);
        // texts that a quote, an escape or a record's own words would break
        let odd = "version = 1\nstep 3\nabc\n\n# \"quoted\" \\ after 12\n";
        h.record(Step {
            name: "the first\nline".to_owned(),
            before: Content::default(),
            after: content(odd),
        });
        h.record(Step {
            name: "font-size = 24 in big".to_owned(),
            before: content(odd),
            after: content("version = 1\n"),
        });
        h.back();
        h
    }

    #[test]
    fn a_history_reads_back_as_it_was_written() {
        let h = history();
        let text = text(&h, "desk");
        assert_eq!(parse(&text), Ok(h));
    }

    #[test]
    fn a_file_cut_short_or_of_another_form_is_refused() {
        let text = text(&history(), "desk");
        for cut in [10, text.len() / 2, text.len() - 1] {
            assert!(parse(&text[..cut]).is_err(), "cut at {cut}");
        }
        assert!(parse("vtium-config undo steps 2\nmade 0\nfork 0\n").is_err());
        assert!(parse(&format!("{FIRST}\nmade 0\nfork 0\nrestored 1\n")).is_err());
        assert!(parse("").is_err());
    }

    #[test]
    fn a_history_too_large_for_the_file_forgets_its_oldest_steps() {
        let mut h = History::default();
        let big = "x".repeat(STEPS_MAX / 3);
        for n in 0..4 {
            h.record(Step {
                name: format!("step {n}"),
                before: Content::default(),
                after: Content {
                    text: big.clone(),
                    ..Content::default()
                },
            });
        }
        let kept = parse(&text(&h, "desk")).unwrap();
        assert!(kept.steps().len() < 4);
        assert_eq!(kept.steps().last().map(|s| s.name.as_str()), Some("step 3"));
        // the forgotten steps lie between the saved document and the open
        // one, so they still count as changes not saved
        assert_eq!(kept.away(), 4);
        assert_eq!(kept.unsaved().first().map(String::as_str), Some("step 0"));
    }
}
