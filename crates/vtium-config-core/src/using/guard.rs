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
//! installed for everyone: a file in one of the console's font folders
//! that passes the trust rule and that root has not turned off, though
//! the installed batch does not list it yet. Of a family that a font set
//! names, the trial draws only the files named for the family, as the
//! font helper finds a family's file by its name; a file that holds the
//! family under another name needs its path in the request. Save then
//! makes the font active at every login. A font set that the draft adds,
//! which no installed set of its name stands for, goes to the console
//! with Use's request, and the console judges each
//! font it names by the same rule. The trial reads every other font set
//! only from the installed folder, and color schemes only from the
//! installed palette folder. So a look that needs a font that only Save
//! puts on the system, such as the system copy of a font in the person's
//! home folder, or one that root turned off, a font set that the draft
//! replaces, or one too long for the request, or a color scheme that the
//! draft adds or changes, waits for Save: Use says so and offers Save
//! first. What the console draws now
//! refuses nothing: Use of the font set it draws, at the same size or
//! another, runs as any other.
//!
//! References:
//! - ADR-1201 D4, its note of 2026-11-28: Use is refused only by a problem of the configuration or by the console's own limits.
//! - ADR-1205 D4: a look uses only active fonts, the trust rule, and a font root turned off stays off.
//! - The UI spec's fonts and looks page, decision 1 (docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md): Use draws a font that is installed for everyone and trusted but not active yet, and Save installs its activation.
//! - The UI spec's fonts and looks page, the task "How do I switch my console to a font I name?", step 4: the console draws the look at once when the person presses u, though the pick made the look's font set in the draft.
//! - The UI spec's rules on every screen, rule 4 (docs/design-notes/vtium-config/ui-spec/every-screen.md): Use offers Save first for what only Save puts on the system.
//! - ADR-1403 D11, "Problems and their fixes": the look's card offers `[f] Fix`.
//! - ADR-1403 D5: a look's keys sit over the top level's, so a look that sets no `palette` draws the top level's.

use std::path::{Path, PathBuf};

use vtium_settings::fontpath;

use crate::fontuse::checked::answered;
use crate::fontuse::{Font, State};
use crate::ui::{Message, Shared};

use super::words;

/// Make the trial request once, with the font set the console will
/// actually draw. A set of the draft's own goes with the look. A change
/// to an installed set or scheme waits for Save.
pub(super) fn prepare(
    shared: &Shared,
    look: &str,
    set: &str,
    dpi: Option<&str>,
) -> Result<Vec<u8>, Message> {
    let document = shared.document();
    let content = document.content();
    let installed = document.installed();
    let mut carried = match (content.font_sets.kept.get(set), installed.frits.get(set)) {
        (Some(text), None) => Some(text.clone()),
        (Some(text), Some(old)) if text.as_bytes() != old => {
            return Err(words::use_after_save(set));
        }
        _ => None,
    };
    if let Some(scheme) = palette(document.text(), look)
        && let Some(text) = content.schemes.kept.get(&scheme)
        && installed.schemes.get(&scheme).map(Vec::as_slice) != Some(text.as_bytes())
    {
        return Err(words::scheme_after_save(&scheme));
    }
    let n = refused(shared, look, set, &mut carried)?;
    if n > 0 {
        return Err(words::save_first(look, n));
    }
    super::request(
        document.text(),
        look,
        carried.as_deref().map(|text| (set, text)),
        dpi,
    )
    .map_err(|line| {
        if carried.is_some() {
            words::use_after_save(set)
        } else {
            Message { line, more: None }
        }
    })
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
fn refused(
    shared: &Shared,
    look: &str,
    set: &str,
    carried: &mut Option<String>,
) -> Result<usize, Message> {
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
    let held = |path: &Path| {
        shared
            .fonts
            .held_for_trial(path, &document.content().active)
    };
    let view = shared.fonts.batch();
    let by_path = set.contains('/');
    let folders = vtium_folders(document.installed().text.as_deref());
    let now = |named: &str, path: &Path| {
        !by_path && drawn_now(view, &document.content().active, &folders, named, path)
    };
    let mut drafted: Vec<_> = fonts
        .iter()
        .filter(|f| f.state == State::Active)
        .filter_map(|f| Some((f.copy.as_deref().or(f.path.as_deref())?, f.named.as_str())))
        .filter(|(path, named)| !held(path) && !now(named, path))
        .collect();
    // The trial draws just the text face of a picked family. A style
    // file such as Bold must never replace the sample's Regular file.
    if !drafted.is_empty()
        && let Some(text) = carried
        && let Some((named, path)) = picked_file(shared, set, text)
        && drafted.iter().any(|(_, family)| *family == named)
        && fonts.iter().any(|f| {
            f.named == named
                && f.state == State::Active
                && f.path.as_deref() == Some(path)
                && f.copy.is_none()
        })
        && let Some(source) = crate::discover::source_of(path)
        && (held(path) || now(&source, path))
    {
        drafted.retain(|(p, family)| *family != named || !now(&source, p));
        if !held(path) && !now(named, path) {
            *text = text.replacen(
                &format!("\nsource={named}\n"),
                &format!("\nsource={source}\n"),
                1,
            );
        }
    }
    drafted.sort();
    drafted.dedup_by_key(|(p, _)| *p);
    Ok(drafted.len())
}

/// A pick reads the family from the name table. The console sees only
/// file names until the batch lists the font. The trial can carry the
/// exact file in the set a pick made, leaving the draft unchanged.
fn picked_file<'a>(shared: &'a Shared, set: &str, text: &'a str) -> Option<(&'a str, &'a Path)> {
    if !crate::fontpick::set::made_by_pick(set, text) {
        return None;
    }
    let (_, line) = text.split_once("\nsource=")?;
    let (named, _) = line.split_once('\n')?;
    let family = named.strip_prefix("font:")?;
    let (file, face) = crate::fontpick::names::family_face(&shared.found.fonts, family)?;
    // An outline path selects face zero. Other faces need a family lookup.
    (file.faces().first()? == face).then_some((named, file.path()))
}

/// The font folders the console looks in for a font file the batch does
/// not list, under the installed vtium.conf `installed`: the folders its
/// `font-paths` names, else the system font folders, then vtium's own
/// font folder and kbd's console-font folders
/// ([`vtium_settings::fontpath::folders`]). A test build reads the system's
/// folders where the test lays the machine out.
fn vtium_folders(installed: Option<&str>) -> Vec<PathBuf> {
    let font_paths = installed.and_then(|text| vtium_settings::setting(text, "font-paths"));
    let system = fontpath::folders(None);
    fontpath::folders(font_paths.as_deref())
        .into_iter()
        .map(|folder| {
            if system.contains(&folder) {
                crate::places::machine_file(&folder)
            } else {
                folder
            }
        })
        .collect()
}

/// Whether the console draws the font file at `path`, which the draft
/// activates and the font set names as `named`, before Save, as its trial
/// of a look finds such a file. The file lies in one of `folders`, the
/// console's font folders, and is on the system now. Neither the installed
/// batch file's `-` lines, for it or a folder above it, nor a list root
/// turned off, turns it off. A file that a `font:` source finds by its
/// family is named for the family, as the font helper takes it by its
/// name ([`fontpath::named_for`]): a kbd console font in a console-font
/// folder, else an outline file. So a file that holds the family under
/// another name, which the console does not look for, waits for Save. A
/// system copy that the draft installs is not on the system until Save
/// copies it there, and a font root turned off stays off. `view` is the
/// installed batch, `None` before the loop has read it, and `active` the
/// draft's changes to the active resources.
fn drawn_now(
    view: Option<&crate::batch::View>,
    active: &crate::batch::Changes,
    folders: &[PathBuf],
    named: &str,
    path: &Path,
) -> bool {
    let Some(view) = view else {
        return false;
    };
    if !fontpath::inside(path, folders) {
        return false;
    }
    if let Some(family) = named.strip_prefix("font:") {
        let console = path.parent().is_some_and(|dir| {
            let dir = dir.to_path_buf();
            vtium_settings::batch::CONSOLE_FONT_FOLDERS
                .iter()
                .any(|c| crate::places::machine_file(Path::new(c)) == dir)
        });
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if !fontpath::named_for(name, family, console) {
            return false;
        }
    }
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
        let folders = vtium_settings::fontpath::folders(None);
        let now = |active: &crate::batch::Changes, named: &str, path: &str| {
            drawn_now(Some(&view), active, &folders, named, Path::new(path))
        };
        let font = "/usr/share/fonts/x/Wide.ttf";
        assert!(now(&active, "font:Wide", font));
        assert!(now(&active, "outline:/usr/share/fonts/x/Wide.ttf", font));
        assert!(
            !drawn_now(None, &active, &folders, "font:Wide", Path::new(font)),
            "the batch is not read yet"
        );
        let off = "/usr/share/fonts/a/b.ttf";
        assert!(
            !now(&active, "outline:/usr/share/fonts/a/b.ttf", off),
            "a -PATH line"
        );
        let below = "/usr/share/fonts/off/c.ttf";
        assert!(
            !now(&active, "outline:/usr/share/fonts/off/c.ttf", below),
            "a folder's -PATH line"
        );
        active.set_install(PathBuf::from("/home/p/Wide.ttf"), Some(PathBuf::from(font)));
        assert!(!now(&active, "font:Wide", font), "Save installs it");
    }

    // The console's trial draws a file the batch does not list only in
    // the font folders of the configuration it runs, and of a font set's
    // family only the files named for the family, as the console finds
    // them by their names: a file that holds the family under another name
    // waits for Save.
    //
    // References:
    // - The UI spec's fonts and looks page, decision 1: Use draws a font that is installed for everyone and trusted but not active yet.
    #[test]
    fn a_drafted_font_draws_now_only_in_the_font_folders_and_named_for_its_family() {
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
        let view = crate::batch::View::new(Some(b""), &start);
        let active = crate::batch::Changes::default();
        let system = vtium_folders(None);
        let opt = vtium_folders(Some("version = 1\nfont-paths = /opt/fonts\n"));
        let now = |folders: &[PathBuf], named: &str, path: &str| {
            drawn_now(Some(&view), &active, folders, named, Path::new(path))
        };
        let wide = "/usr/share/fonts/x/Wide-Regular.ttf";
        assert!(now(&system, "font:Wide", wide));
        assert!(
            !now(&opt, "font:Wide", wide),
            "font-paths leaves /usr/share/fonts out"
        );
        assert!(now(&opt, "font:Wide", "/opt/fonts/Wide.ttf"));
        assert!(
            !now(&system, "font:Wide", "/home/p/fonts/Wide.ttf"),
            "no font folder"
        );
        assert!(
            !now(&system, "bdf:/srv/w.bdf", "/srv/w.bdf"),
            "no font folder"
        );
        assert!(
            !now(&system, "font:Wide", "/usr/share/fonts/x/Broad.ttf"),
            "another name"
        );
        assert!(
            !now(&system, "font:Wide", "/usr/share/fonts/x/Wide-Bold.ttf"),
            "another style's file"
        );
        assert!(now(
            &system,
            "font:Wide Bold Oblique",
            "/usr/share/fonts/x/Wide-BoldOblique.ttf"
        ));
    }
}
