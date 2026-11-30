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
//! installed batch lists. So a font that only the draft activates, and a
//! font set that only the draft holds, wait for Save, and Use says to save
//! first instead of sending a trial the console would refuse. What the
//! console draws now refuses nothing: Use of the font set it draws, at the
//! same size or another, runs as any other.
//!
//! References:
//! - ADR-1201 D4, its note of 2026-11-28: Use is refused only by a problem of the configuration or by the console's own limits.
//! - ADR-1205 D4: a look uses only active fonts, and the console tries only fonts the batch makes active.
//! - ADR-1403 D11, "Problems and their fixes": the look's card offers `[f] Fix`.

use vtium_config_core::fontuse::checked::answered;
use vtium_config_core::fontuse::{Font, State};
use vtium_config_core::ui::{Message, Shared};

use super::words;

/// Why Use cannot draw the look `look`, drawn with the font set `set`, as
/// the open document configures it, `None` where it can.
pub fn refusal(shared: &Shared, look: &str, set: &str) -> Option<Message> {
    let document = shared.document();
    if document.content().font_sets.kept.contains_key(set)
        && !document.installed().frits.contains_key(set)
    {
        return Some(words::use_after_save(set));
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
        return Some(words::check_problem(&found.text, found.more.as_deref()));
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
        return Some(words::fonts_not_active(look, inactive));
    }
    // active only through the draft: the installed batch does not list
    // the file the activation acts on, a font of the person's own by the
    // system copy that stands for it
    let drafted = fonts
        .iter()
        .filter(|f| f.state == State::Active)
        .filter(|f| {
            f.copy
                .as_deref()
                .or(f.path.as_deref())
                .is_some_and(|p| !shared.fonts.held(p))
        })
        .count();
    if drafted > 0 {
        return Some(words::save_activation_first(look, drafted));
    }
    fonts.iter().find_map(|f| match &f.state {
        State::FailsTrust { check, own } => {
            Some(words::font_untrusted(look, &f.name(), check, *own))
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
