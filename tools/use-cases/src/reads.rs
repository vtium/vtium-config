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

/// Whether the value `got` shows `want`: the two are the same words. The
/// player writes the value without the marks the view draws beside it,
/// such as the ◂ ▸ of a highlighted line, so the whole value counts.
fn shows(got: &str, want: &str) -> bool {
    let words = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    words(got) == words(want)
}

/// Whether the top row `top` says that changes wait to be saved. The
/// frame draws the document's facts at the row's right end, in the first
/// of its forms that fits. The mode of the macro's run, `LIVE` or
/// `scratch copy`, comes first. When changes wait, the count follows it:
/// `● 3 not saved`, `3 not saved` without ●, `● 3`, or `●` alone where the
/// count cannot be opened. The problems come last: `2 problems`, or the
/// number alone, after ` · `, or after `, ` where a number of changes
/// stands before them. Where even the numbers do not fit, the mode goes.
/// A runner plays every case as a macro's run, so the mode shows unless
/// the row has ● and a number. A row whose end is in none of these forms,
/// or that holds a ● or a count before the facts, fails, so a count that
/// moves elsewhere fails the check rather than reading as no change.
///
/// References:
/// - crates/vtium-config-widgets/src/frame/top.rs, `layout` and `facts`:
///   the forms of the facts, widest first, and the order of their pieces.
fn waiting(top: &str) -> Result<bool, String> {
    let bad = || {
        format!(
            "the top row does not end with the document's facts as the frame draws them, the mode LIVE or scratch copy, then ● and the count not saved when changes wait: {:?}",
            top.trim()
        )
    };
    let number = |s: &str| {
        !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()) && s.chars().any(|c| c != '0')
    };
    let mut rest = top.trim_end();
    // the problems, last: with their word or the number alone
    let mut joined = None;
    for sep in [" · ", ", "] {
        if let Some((before, last)) = rest.rsplit_once(sep)
            && number(
                last.strip_suffix(" problems")
                    .or_else(|| last.strip_suffix(" problem"))
                    .unwrap_or(last),
            )
        {
            rest = before;
            joined = Some(sep);
            break;
        }
    }
    // the changes not saved
    let changes = if let Some(before) = rest.strip_suffix(" not saved") {
        let (before, n) = before.rsplit_once(' ').ok_or_else(bad)?;
        if !number(n) {
            return Err(bad());
        }
        match before.strip_suffix(" ●") {
            Some(before) => {
                rest = before;
                Changes::Dot
            }
            None => {
                rest = before;
                Changes::Words
            }
        }
    } else if let Some((before, n)) = rest.rsplit_once("● ")
        && number(n)
        && (before.is_empty() || before.ends_with(' '))
    {
        rest = before.trim_end();
        Changes::Number
    } else if let Some(before) = rest.strip_suffix(" ●") {
        rest = before;
        Changes::Dot
    } else {
        Changes::None
    };
    let counted = matches!(changes, Changes::Words | Changes::Number);
    if joined == Some(", ") && !counted || joined == Some(" · ") && counted {
        return Err(bad());
    }
    // the mode, which goes only where ● and the numbers do not fit beside
    // it, and before it no other ● or count, and no name where a count
    // stands without ● or without its words
    let mode = ["LIVE", "scratch copy"]
        .iter()
        .find_map(|m| rest.strip_suffix(m))
        .filter(|b| b.is_empty() || b.ends_with(' '));
    let before = match (mode, changes) {
        (Some(before), _) => before,
        (None, Changes::Number) => rest,
        (None, _) => return Err(bad()),
    };
    if before.contains('●')
        || before.contains("not saved")
        || counted && before.trim_end().ends_with('·')
    {
        return Err(bad());
    }
    Ok(changes != Changes::None)
}

/// How the top row shows the changes not saved, in the forms of
/// crates/vtium-config-widgets/src/frame/top.rs, `Changes`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Changes {
    /// No change waits.
    None,
    /// `● 3 not saved`, or `●` alone where the count cannot be opened.
    Dot,
    /// `3 not saved`, its words and no ●, once the name has gone.
    Words,
    /// `● 3`, the number alone, once the name has gone.
    Number,
}
