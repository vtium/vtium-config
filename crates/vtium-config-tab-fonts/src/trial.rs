//! Try live on a font: the font's path, which the console takes in place
//! of a font set's name, or why the console cannot try it. The trial
//! itself, its countdown and `k` that keeps it, is the shell's, so the
//! tab only returns the path to try.
//!
//! A trial is refused only by a problem of the configuration: a font that
//! is not installed, that fails the trust rule, or that the document does
//! not activate. A font the document activates can be tried before Save,
//! because the console's font helper may open a trusted font the installed
//! batch does not list yet while the trial runs. The tab also never sends
//! a path that would not reach the console whole, one that holds a
//! control character, so that no byte of it ends the request early. The
//! console checks the rest, and its answer names the font it kept where
//! it refuses one.
//!
//! References:
//! - ADR-1200 D5, "Trying one font from vtium-config's Fonts tab": `t`,
//!   the path in place of a font set's name, and the console's checks.
//! - ADR-1201 D4, its note of 2026-11-28: a trial is refused only by a problem of the configuration or by the console's own limits.
//! - ADR-1205 D4, its note of 2026-11-28: a trial may draw trusted fonts the batch does not list yet.
//! - ADR-1206 D2: a tab returns commands, and the shell runs the trial.

use vtium_config_core::fontuse::State;
use vtium_config_core::found::fonts::FontFile;
use vtium_settings::fontpath;

use crate::words;

/// Why the console would refuse a font: the message line, and the text
/// F1 opens behind it, where there is more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub line: String,
    pub more: Option<String>,
}

fn refused(line: String, more: Option<&str>) -> Refused {
    Refused {
        line,
        more: more.map(str::to_owned),
    }
}

/// The path of `f` to try on the console, whose state in the document is
/// `state`, or why the console cannot try it.
pub fn path_to_try(f: &FontFile, state: &State) -> Result<String, Refused> {
    let name = vtium_config_widgets::canvas::printable(&f.resource.name());
    if f.resource.own {
        return Err(refused(words::try_own(&name), None));
    }
    let Some(path) = f.path().to_str().filter(|p| fontpath::plain(p)) else {
        return Err(refused(
            words::try_unplain(&name),
            Some(words::TRY_UNPLAIN_MORE),
        ));
    };
    match state {
        State::FailsTrust { check, .. } => Err(Refused {
            line: words::try_untrusted(&name),
            more: Some(check.clone()),
        }),
        State::Missing => Err(refused(words::try_missing(&name), None)),
        State::NotActive | State::TurnedOff(_) => Err(refused(words::try_inactive(&name), None)),
        State::Active => Ok(path.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use vtium_config_core::discover::Place;
    use vtium_config_core::found::{Kind, Origin, Resource};

    use super::*;

    fn file(path: &str, own: bool) -> FontFile {
        FontFile {
            resource: Resource {
                path: PathBuf::from(path),
                kind: Kind::Font,
                trust: Ok(()),
                own,
                hidden: false,
                origin: Origin::BatchFile,
            },
            place: Place::System,
            duplicate: None,
            described: None,
            asked: false,
        }
    }

    const DEJAVU: &str = "/usr/share/fonts/TTF/DejaVuSansMono.ttf";

    #[test]
    fn an_active_trusted_font_is_sent_by_its_path() {
        let got = path_to_try(&file(DEJAVU, false), &State::Active);
        assert_eq!(got, Ok(DEJAVU.to_owned()));
    }

    // A font the document activates is tried before Save: the console's
    // font helper may open it while the trial runs. A font outside the
    // console's font folders is the console's to refuse.
    //
    // References:
    // - ADR-1205 D4, its note of 2026-11-28: a trial may draw trusted fonts the batch does not list yet.
    #[test]
    fn a_font_only_the_document_activates_is_tried() {
        let opt = file("/opt/fonts/a/Mono.ttf", false);
        assert_eq!(
            path_to_try(&opt, &State::Active),
            Ok("/opt/fonts/a/Mono.ttf".to_owned())
        );
    }

    #[test]
    fn a_font_the_configuration_cannot_draw_says_why() {
        let f = file(DEJAVU, false);
        let line = |s: &State| path_to_try(&f, s).map_err(|r| r.line);
        assert_eq!(
            line(&State::NotActive),
            Err(words::try_inactive("DejaVuSansMono.ttf"))
        );
        assert_eq!(
            line(&State::Missing),
            Err(words::try_missing("DejaVuSansMono.ttf"))
        );
        let own = file("/home/u/.local/share/fonts/Mine.ttf", true);
        assert_eq!(
            path_to_try(&own, &State::Active).map_err(|r| r.line),
            Err(words::try_own("Mine.ttf"))
        );
        let odd = file("/usr/share/fonts/C\x1bMono.ttf", false);
        assert!(path_to_try(&odd, &State::Active).is_err());
    }
}
