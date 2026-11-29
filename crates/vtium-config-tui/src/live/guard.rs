//! Whether Try live can draw a look or a font set as the open document
//! configures it. The one guard on a trial is a problem of the
//! configuration, judged the way Save judges it: the problems the check of
//! the configuration finds on the look's lines or in its font set's file
//! that stop Save, and the fonts the walk of the fonts in use finds not
//! active or failing the trust rule. Each refusal is worded as its
//! problem, and says where `[f] Fix` resolves it. A font that is not
//! installed leaves Save working, as it leaves the trial: the console
//! draws its characters from the font set's next font, as it does once the
//! configuration is saved.
//!
//! A font the document activates counts as active, because the console's
//! font helper may open a font that passes the trust rule while a trial
//! runs, even before the installed batch lists it. A font set the document
//! holds and Save has not installed is one the console cannot read yet.
//! What the console draws now refuses nothing: a trial of the font set it
//! draws, at the same size or another, runs as any other.
//!
//! References:
//! - ADR-1201 D4, its note of 2026-11-28: a trial is refused only by a problem of the configuration or by the console's own limits.
//! - ADR-1205 D4, its note of 2026-11-28: a trial may draw trusted fonts the batch does not list yet.
//! - ADR-1403 D11, "Problems and their fixes": the look's card and the font set's detail offer `[f] Fix`.

use vtium_config_core::fontuse::checked::answered;
use vtium_config_core::fontuse::{Font, State};
use vtium_config_core::ui::{Message, Shared};

use super::words;

/// What Try live tries, as the guard judges it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tried<'a> {
    /// The look of this name, drawn with the font set `set`.
    Look { look: &'a str, set: &'a str },
    /// The font set of this name on its own.
    FontSet(&'a str),
}

impl Tried<'_> {
    /// The font set the trial draws with.
    fn set(&self) -> &str {
        match self {
            Tried::Look { set, .. } | Tried::FontSet(set) => set,
        }
    }
}

/// Why Try live cannot draw `tried` as the open document configures it,
/// `None` where it can.
pub fn refusal(shared: &Shared, tried: Tried<'_>) -> Option<Message> {
    let set = tried.set();
    let document = shared.document();
    if document.content().font_sets.kept.contains_key(set)
        && !document.installed().frits.contains_key(set)
    {
        return Some(words::try_after_save(set));
    }
    let used = shared.fonts_used();
    let text = document.text();
    let lines = match tried {
        Tried::Look { look, .. } => section(text, look),
        Tried::FontSet(_) => None,
    };
    let file = format!("/{set}.vtfrit");
    let found = shared.findings().unwrap_or_default().into_iter().find(|f| {
        let ours = match (&f.file, f.line, &lines) {
            (None, Some(n), Some(lines)) => lines.contains(&n),
            (Some(path), _, _) => path.ends_with(&file),
            _ => false,
        };
        f.stops && ours && !answered(&used, &f.text)
    });
    if let Some(found) = found {
        return Some(words::check_problem(&found.text, found.more.as_deref()));
    }
    let fonts: Vec<&Font> = used
        .fonts
        .iter()
        .filter(|f| !f.optional_absent())
        .filter(|f| {
            f.users.iter().any(|u| match tried {
                Tried::Look { look, .. } => u.look.as_deref() == Some(look),
                Tried::FontSet(set) => u.font_set == set,
            })
        })
        .collect();
    let what = match tried {
        Tried::Look { look, .. } => words::Tried::Look(look),
        Tried::FontSet(set) => words::Tried::FontSet(set),
    };
    let inactive = fonts
        .iter()
        .filter(|f| matches!(f.state, State::NotActive))
        .count();
    if inactive > 0 {
        return Some(words::fonts_not_active(what, inactive));
    }
    fonts.iter().find_map(|f| match &f.state {
        State::FailsTrust { check, own } => {
            Some(words::font_untrusted(what, &f.name(), check, *own))
        }
        _ => None,
    })
}

/// The lines of the look `look`'s section in the vtium.conf `text`, from
/// its `[look NAME]` line to the line before the next section's, counted
/// from 1 as the check counts them.
fn section(text: &str, look: &str) -> Option<std::ops::Range<usize>> {
    let header = |line: &str| {
        let line = line.trim();
        line.starts_with('[') && line.ends_with(']')
    };
    let names = |line: &str| {
        line.trim()
            .strip_prefix('[')
            .and_then(|l| l.strip_suffix(']'))
            .and_then(|l| l.trim().strip_prefix("look"))
            .is_some_and(|rest| rest.trim() == look)
    };
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.iter().position(|l| names(l))?;
    let end = lines
        .iter()
        .skip(start + 1)
        .position(|l| header(l))
        .map_or(lines.len(), |n| start + 1 + n);
    Some(start + 1..end + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_s_section_runs_to_the_next_section() {
        let text = "font-size = 9\n[look big]\nfont-size = 99\n\n[look small]\nfont-size = 8\n";
        assert_eq!(section(text, "big"), Some(2..5));
        assert_eq!(section(text, "small"), Some(5..7));
        assert_eq!(section(text, "none"), None);
    }
}
