//! Whether Use can draw a look as the open document configures it. The
//! one guard on Use is a problem of the configuration, judged the way Save
//! judges it: the problems the check of the configuration finds on the
//! look's lines or in its font set's file that stop Save, and the fonts the
//! walk of the fonts in use finds not active or failing the trust rule.
//! Each refusal is worded as its problem, and says where `[f] Fix`
//! resolves it. A font that is not installed leaves Save working, as it
//! leaves Use: the console draws its characters from the font set's next
//! font, as it does once the configuration is saved.
//!
//! The console tries only fonts that are active on it, the ones the
//! installed batch lists, unless root grants the trial. So a font that only
//! the draft activates needs root's grant, which Use asks for ([`Guard`]),
//! and a font set that only the draft holds waits for Save, since the
//! console reads font sets only from the installed folder. What the console
//! draws now refuses nothing: Use of the font set it draws, at the same
//! size or another, runs as any other.
//!
//! References:
//! - ADR-1201 D4, its note of 2026-11-28: Use is refused only by a problem of the configuration or by the console's own limits.
//! - ADR-1205 D4: a look uses only active fonts, and the console tries only fonts the batch makes active.
//! - ADR-1205 D4, its note of 2026-11-30: root grants a trial of a font that only the draft activates.
//! - ADR-1403 D11, "Problems and their fixes": the look's card offers `[f] Fix`.

use std::path::PathBuf;

use vtium_config_core::fontuse::checked::answered;
use vtium_config_core::fontuse::{Font, State};
use vtium_config_core::ui::{Message, Shared};

use super::words;

/// What the guard says of Use of a look.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Guard {
    /// The console can draw the look as it stands.
    Go,
    /// The console draws the look once root grants the trial of these font
    /// files, which only the draft activates; a font of the person's own
    /// by the system copy that stands for it.
    Grant { paths: Vec<PathBuf> },
    /// Use cannot draw the look, for this reason.
    Refused(Message),
}

/// What the guard says of Use of the look `look`, drawn with the font set
/// `set`, as the open document configures it.
pub fn judge(shared: &Shared, look: &str, set: &str) -> Guard {
    match refused(shared, look, set) {
        Err(why) => Guard::Refused(why),
        Ok(paths) if paths.is_empty() => Guard::Go,
        Ok(paths) => Guard::Grant { paths },
    }
}

/// Why Use cannot draw the look, or the font files the console tries
/// only under root's grant, which only the draft activates.
fn refused(shared: &Shared, look: &str, set: &str) -> Result<Vec<PathBuf>, Message> {
    let document = shared.document();
    if document.content().font_sets.kept.contains_key(set)
        && !document.installed().frits.contains_key(set)
    {
        return Err(words::use_after_save(set));
    }
    let used = shared.fonts.used();
    let text = document.text();
    let lines = section(text, look);
    let file = format!("/{set}.vtfrit");
    let found = shared.findings().unwrap_or_default().into_iter().find(|f| {
        let ours = match (&f.file, f.line, &lines) {
            (None, Some(n), Some(lines)) => lines.contains(&n),
            (Some(path), _, _) => path.ends_with(&file),
            _ => false,
        };
        f.stops && ours && !answered(used, &f.text)
    });
    if let Some(found) = found {
        return Err(words::check_problem(&found.text, found.more.as_deref()));
    }
    let fonts: Vec<&Font> = used
        .fonts
        .iter()
        .filter(|f| !f.optional_absent())
        .filter(|f| f.users.iter().any(|u| u.look.as_deref() == Some(look)))
        .collect();
    let inactive = fonts
        .iter()
        .filter(|f| matches!(f.state, State::NotActive))
        .count();
    if inactive > 0 {
        return Err(words::fonts_not_active(look, inactive));
    }
    if let Some(why) = fonts.iter().find_map(|f| match &f.state {
        State::FailsTrust { check, own } => {
            Some(words::font_untrusted(look, &f.name(), check, *own))
        }
        _ => None,
    }) {
        return Err(why);
    }
    // active only through the draft: the installed batch does not list
    // the file the activation acts on, a font of the person's own by the
    // system copy that stands for it
    let mut drafted: Vec<PathBuf> = fonts
        .iter()
        .filter(|f| f.state == State::Active)
        .filter_map(|f| f.copy.as_deref().or(f.path.as_deref()))
        .filter(|p| !shared.fonts.held(p))
        .map(std::path::Path::to_path_buf)
        .collect();
    drafted.sort();
    drafted.dedup();
    Ok(drafted)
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
