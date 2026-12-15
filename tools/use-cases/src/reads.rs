//! The checks that read what the player wrote after a step: a field by
//! its label, from the step's fields file, and the top row's count of the
//! changes not saved, from the step file's first line. Both runners read
//! the latest step file the player wrote and the fields file beside it,
//! `step-NNNN.txt` and `step-NNNN.fields`.
//!
//! References:
//! - ADR-1518 D2: an expected result reads one field by its label, or
//!   whether the open document holds changes not saved, from the top row.
//! - ADR-1518 D4: the player writes the fields it finds beside each step
//!   file, one `LABEL<TAB>VALUE` line each.
//! - ADR-1403 D11, "The frame": the document's facts at the top row's
//!   right.

use crate::check::Check;

/// Whether the field or the top-row check `check` holds on the screen
/// `screen`, the text of a step file, with `fields` the text of the fields
/// file beside it, if the player wrote one. Any other check is not one of
/// these reads, and fails so.
pub fn judge_screen(check: &Check, screen: &str, fields: Option<&str>) -> Result<(), String> {
    match check {
        Check::Field { label, value } => {
            let fields = fields.ok_or("the player wrote no fields file beside the screen")?;
            let got = field(fields, label)?;
            if shows(&got, value) {
                Ok(())
            } else {
                Err(format!("the field {label:?} shows {got:?}, not {value:?}"))
            }
        }
        Check::Waiting(want) => {
            let top = screen.lines().next().unwrap_or_default();
            let got = waiting(top)?;
            match (got, want) {
                (true, false) => Err(format!(
                    "the top row says that changes wait to be saved: {:?}",
                    top.trim()
                )),
                (false, true) => Err(format!(
                    "the top row says that no change waits to be saved: {:?}",
                    top.trim()
                )),
                _ => Ok(()),
            }
        }
        _ => Err("the check reads no field and no top row".to_owned()),
    }
}

/// The value of the field labelled `label` in the fields file `fields`,
/// or why there is none: the label, and the labels the screen has.
fn field(fields: &str, label: &str) -> Result<String, String> {
    let pairs: Vec<(&str, &str)> = fields
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .collect();
    if let Some((_, value)) = pairs.iter().find(|(l, _)| *l == label) {
        return Ok((*value).to_owned());
    }
    let labels: Vec<String> = pairs.iter().map(|(l, _)| format!("{l:?}")).collect();
    Err(if labels.is_empty() {
        format!("the screen has no field {label:?}, and no field at all")
    } else {
        format!(
            "the screen has no field {label:?}; its fields are {}",
            labels.join(", ")
        )
    })
}

/// Whether the value `got` shows `want`: the two are the same, once the
/// marks at the end of `got` are left out. A mark is a word with no letter
/// or digit, such as the ◂ ▸ that a highlighted line draws after its
/// value.
fn shows(got: &str, want: &str) -> bool {
    let mut words: Vec<&str> = got.split_whitespace().collect();
    while words
        .last()
        .is_some_and(|w| !w.chars().any(char::is_alphanumeric))
    {
        words.pop();
    }
    words.join(" ") == want.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether the top row `top` says that changes wait to be saved. The
/// frame draws the document's facts at the row's right end: the mode of
/// the macro's run, `LIVE` or `scratch copy`, then `●` and the count, `● 3
/// not saved`, when changes wait, or `●` alone where the row has no room
/// for the count, then ` · N problems` when the check finds any. A runner
/// plays every case as a macro's run, so the mode always shows. A row
/// whose end is not in that form, or that holds a ● or a count before the
/// mode, fails, so a count that moves elsewhere fails the check rather
/// than reading as no change.
///
/// References:
/// - crates/vtium-config-widgets/src/frame/top.rs, `facts`: the pieces of
///   the facts and their order.
fn waiting(top: &str) -> Result<bool, String> {
    let bad = || {
        format!(
            "the top row does not end with the document's facts as the frame draws them, the mode LIVE or scratch copy, then ● and the count not saved when changes wait: {:?}",
            top.trim()
        )
    };
    let number = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    let mut rest = top.trim_end();
    // the count of problems, last
    if let Some((before, last)) = rest.rsplit_once(" · ")
        && let Some(n) = last
            .strip_suffix(" problems")
            .or_else(|| last.strip_suffix(" problem"))
        && number(n)
    {
        rest = before;
    }
    let mut wait = false;
    if let Some(before) = rest.strip_suffix(" not saved") {
        let (before, n) = before.rsplit_once(' ').ok_or_else(bad)?;
        if !number(n) || n.chars().all(|c| c == '0') {
            return Err(bad());
        }
        rest = before.strip_suffix(" ●").ok_or_else(bad)?;
        wait = true;
    } else if let Some(before) = rest.strip_suffix(" ●") {
        rest = before;
        wait = true;
    }
    // the mode, and before it no other ● or count
    let before = ["LIVE", "scratch copy"]
        .iter()
        .find_map(|m| rest.strip_suffix(m))
        .filter(|b| b.is_empty() || b.ends_with(' '))
        .ok_or_else(bad)?;
    if before.contains('●') || before.contains("not saved") {
        return Err(bad());
    }
    Ok(wait)
}
