//! The fonts a font set's own sources name and this machine lacks: the
//! problem the font set owns, which `[u]` Use on a look, Save and the Looks
//! tab's marks name before the console draws the set without them.
//!
//! The check of the configuration, `vtium check-config`, is the one
//! judge: each of its lines "Font set NAME needs the font FONT, and …"
//! on a font the set's own sources name is one such font, once, however
//! many source lines name it. A font that only a layer of the set names
//! keeps its own rule: the set draws without it by design, so it is no
//! problem of the set's ([`super::checked::answered`]). Until the check
//! has judged the document as it stands, as just after a change, the walk
//! of the fonts in use stands in for it: a font the set's own sources
//! name, with no file of it installed.
//!
//! A set with such a font still draws, through its other fonts, so what
//! the person learns here warns and never blocks.
//!
//! References:
//! - ADR-1403 D11, its note of 2026-12-03: a font set owns the problem of a font it names that this machine lacks, and `[u]` Use and Save say so before they act.
//! - ADR-1204 D7: check-config names each missing font, and the set draws through its fallbacks.
//! - ADR-1204 D8, "A set finds its optional sources": a font only a layer names is no problem of the set's.

use crate::fixes::{Fix, Kind, missing_font};
use crate::ui::Shared;
use crate::ui::shared::Finding;

use super::checked::answered;
use super::{State, Used};

/// The fonts the font set `set`'s own sources name and this machine
/// lacks, each by the name or path its source gives after the colon, once
/// each, in the order the check names them. Empty where the set lacks
/// none, or where the walk did not reach the set because no look and no
/// top-level `font-name` uses it.
pub fn of_set(shared: &Shared, set: &str) -> Vec<String> {
    of_set_in(shared, set, shared.findings().as_deref())
}

/// [`of_set`], with `findings` what the check found in the open document,
/// as [`Shared::findings`] gives it: read once for each of many sets, as
/// the Looks tab draws a mark beside each set it lists.
pub fn of_set_in(shared: &Shared, set: &str, findings: Option<&[Finding]>) -> Vec<String> {
    let used = shared.fonts.used();
    let mut out: Vec<String> = Vec::new();
    match findings {
        Some(findings) => {
            let wanted = Fix::with(Kind::FontMissing, set);
            for finding in findings {
                if Fix::of_finding(finding) != wanted || answered(used, &finding.text) {
                    continue;
                }
                if let Some(font) = missing_font(&finding.text) {
                    push(&mut out, font);
                }
            }
        }
        None => {
            for font in walked(used, set) {
                push(&mut out, &font);
            }
        }
    }
    out
}

/// The font set the look `look` draws with, and the fonts that set's own
/// sources name and this machine lacks; `None` where the set lacks none.
/// A look that names no font takes the top level's `font-name`.
pub fn of_look(shared: &Shared, look: &str) -> Option<(String, Vec<String>)> {
    let set = super::font_names(shared.document().text())
        .into_iter()
        .find(|(l, _)| l.as_deref() == Some(look))
        .map(|(_, set)| set)?;
    let fonts = of_set(shared, &set);
    (!fonts.is_empty()).then_some((set, fonts))
}

/// The fonts of `set`'s own sources that the walk `used` finds no file
/// of, by the name after the source's colon. A source names its font as
/// `KIND:NAME`; a `font-name` that names no font set at all, such as a
/// kbd console font this machine lacks, has no colon, and is the check's
/// problem of the look rather than one of a set's.
fn walked(used: &Used, set: &str) -> Vec<String> {
    used.fonts
        .iter()
        .filter(|f| f.state == State::Missing && !f.optional_absent())
        .filter(|f| {
            f.users
                .iter()
                .any(|u| u.font_set == set && u.layer.is_none())
        })
        .filter_map(|f| f.named.split_once(':').map(|(_, name)| name.to_owned()))
        .collect()
}

/// Adds `font` to `out` unless it is there already.
fn push(out: &mut Vec<String>, font: &str) {
    if !out.iter().any(|f| f == font) {
        out.push(font.to_owned());
    }
}
