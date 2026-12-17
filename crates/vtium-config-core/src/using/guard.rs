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
//! The console's trial draws a font that the draft activates and that is
//! installed for everyone: a file that passes the trust rule and that
//! root has not turned off, though the installed batch does not list it
//! yet. Save then makes it active at every login. The trial reads font
//! sets only from the installed folder, and color schemes only from the
//! installed palette folder. So a look that needs a font that only Save
//! puts on the system, such as the system copy of a font in the person's
//! home folder, or one that root turned off, a font set that the draft
//! adds or replaces, or a color scheme that the draft adds or changes,
//! waits for Save: Use says so and offers Save first
//! ([`Guard::SaveFirst`]). What the console draws now
//! refuses nothing: Use of the font set it draws, at the same size or
//! another, runs as any other.
//!
//! References:
//! - ADR-1201 D4, its note of 2026-11-28: Use is refused only by a problem of the configuration or by the console's own limits.
//! - ADR-1205 D4: a look uses only active fonts, the trust rule, and a font root turned off stays off.
//! - The UI spec's fonts and looks page, decision 1 (docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md): Use draws a font that is installed for everyone and trusted but not active yet, and Save installs its activation.
//! - The UI spec's rules on every screen, rule 4 (docs/design-notes/vtium-config/ui-spec/every-screen.md): Use offers Save first for what only Save puts on the system.
//! - ADR-1403 D11, "Problems and their fixes": the look's card offers `[f] Fix`.
//! - ADR-1403 D5: a look's keys sit over the top level's, so a look that sets no `palette` draws the top level's.

use std::path::Path;

use crate::fontuse::checked::answered;
use crate::fontuse::{Font, State};
use crate::ui::{Message, Shared};

use super::words;

/// What the guard says of Use of a look.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Guard {
    /// The console can draw the look as it stands.
    Go,
    /// The console draws the look once Save installs what it needs, which
    /// only the changes not saved activate or hold; the message offers
    /// Save first.
    SaveFirst(Message),
    /// Use cannot draw the look, for this reason.
    Refused(Message),
}

/// What the guard says of Use of the look `look`, drawn with the font set
/// `set`, as the open document configures it.
pub fn judge(shared: &Shared, look: &str, set: &str) -> Guard {
    let document = shared.document();
    let content = document.content();
    let installed = document.installed();
    // a font set or a color scheme the draft adds or changes: the console
    // draws the installed one, or none, until Save installs the draft's
    let drafted = |kept: Option<&String>, there: Option<&Vec<u8>>| {
        kept.is_some_and(|text| there.map(Vec::as_slice) != Some(text.as_bytes()))
    };
    if drafted(content.font_sets.kept.get(set), installed.frits.get(set)) {
        return Guard::SaveFirst(words::use_after_save(set));
    }
    if let Some(scheme) = palette(document.text(), look)
        && drafted(
            content.schemes.kept.get(&scheme),
            installed.schemes.get(&scheme),
        )
    {
        return Guard::SaveFirst(words::scheme_after_save(&scheme));
    }
    match refused(shared, look, set) {
        Err(why) => Guard::Refused(why),
        Ok(0) => Guard::Go,
        Ok(n) => Guard::SaveFirst(words::save_first(look, n)),
    }
}

/// The color scheme the look `look` draws in the configuration `text`:
/// its own `palette`, else the top level's, which a look's keys sit over.
fn palette(text: &str, look: &str) -> Option<String> {
    crate::look::looks(text)
        .into_iter()
        .find(|l| l.name == look)
        .and_then(|l| l.palette)
        .or_else(|| vtium_settings::setting(text, "palette"))
}

/// Why Use cannot draw the look, or how many of its font files only the
/// draft activates, which the console does not draw until Save.
fn refused(shared: &Shared, look: &str, set: &str) -> Result<usize, Message> {
    let document = shared.document();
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
    // system copy that stands for it. The console draws such a file at
    // once where it is on the system and root has not turned it off, and
    // the look draws it through a font set: a look that names a font file
    // by its path draws only a file the installed batch lists.
    let view = shared.fonts.batch();
    let by_path = set.contains('/');
    let mut drafted: Vec<&Path> = fonts
        .iter()
        .filter(|f| f.state == State::Active)
        .filter_map(|f| f.copy.as_deref().or(f.path.as_deref()))
        .filter(|p| !shared.fonts.held(p))
        .filter(|p| by_path || !drawn_now(view, &document.content().active, p))
        .collect();
    drafted.sort();
    drafted.dedup();
    Ok(drafted.len())
}

/// Whether the console draws the font file at `path`, which the draft
/// activates, before Save: a file on the system now, which neither the
/// installed batch file's `-` lines, for it or a folder above it, nor a
/// list root turned off, turns off. A system copy that the draft
/// installs is not on the system until Save copies it there, and a font
/// root turned off stays off. `view` is the installed batch, `None`
/// before the loop has read it, and `active` the draft's changes to the
/// active resources.
fn drawn_now(
    view: Option<&crate::batch::View>,
    active: &crate::batch::Changes,
    path: &Path,
) -> bool {
    let Some(view) = view else {
        return false;
    };
    let off = view.off(path).is_some() || path.ancestors().any(|p| view.batch().turns_off(p));
    let installs = active.installs().any(|(_, target)| target == path);
    !off && !installs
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

    // The console draws a font file the draft activates before Save,
    // unless root turned it off, by its path or a folder above it, or
    // only Save copies it onto the system.
    #[test]
    fn a_drafted_font_draws_now_unless_root_turned_it_off_or_save_installs_it() {
        use std::path::PathBuf;
        let none = PathBuf::from("/nonexistent/vtium-guard-test");
        let start = crate::batch::Start {
            fresh: vtium_settings::batch::Batch::default(),
            folders: crate::batch::Folders {
                package: none.clone(),
                admin: none,
            },
            trust: vtium_settings::Trust::running_as(0),
        };
        let installed = b"-/usr/share/fonts/off\n-/usr/share/fonts/a/b.ttf\n";
        let view = crate::batch::View::new(Some(installed), &start);
        let mut active = crate::batch::Changes::default();
        let font = Path::new("/usr/share/fonts/x/Wide.ttf");
        assert!(drawn_now(Some(&view), &active, font));
        assert!(!drawn_now(None, &active, font), "the batch is not read yet");
        let off = Path::new("/usr/share/fonts/a/b.ttf");
        assert!(!drawn_now(Some(&view), &active, off), "a -PATH line");
        let below = Path::new("/usr/share/fonts/off/c.ttf");
        assert!(
            !drawn_now(Some(&view), &active, below),
            "a folder's -PATH line"
        );
        active.set_install(PathBuf::from("/home/p/Wide.ttf"), Some(font.to_path_buf()));
        assert!(!drawn_now(Some(&view), &active, font), "Save installs it");
    }
}
