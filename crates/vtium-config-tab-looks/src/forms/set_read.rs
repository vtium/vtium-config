//! An existing font set read into the form for a new font set, so Edit
//! shows the set's roles, and the font another tab hands the Looks tab
//! put into a role of a set.
//!
//! A font set's text names no role, so the roles follow from its sources
//! in order and from what each font is. The first source with no style
//! is the text font, and each styled source after it is one of the text
//! font's bold and italic faces. Every other source takes the role its
//! face fits, as the font helper described it: the emoji, the symbols and
//! icons, a script, or else the fallback. A layer takes the role its
//! `role=` line names. A source whose role the form already holds once,
//! such as a second fallback, stays in the set after the roles' lines, so
//! a set read and written again keeps every source.
//!
//! References:
//! - ADR-1205 D6: the roles and their order, and, in its note of 2026-11-29, a role read from each source's face.
//! - ADR-1403 D11, its note of 2026-11-29: Edit, Copy and Rename on a font set, and the Fonts tab's Add to a font set.

use std::path::Path;

use vtium_config_core::fontset::{self, Block, SetRole, ToFontSet};
use vtium_config_core::ui::{Command, Shared};
use vtium_font_helper::describe::Face;

use super::new_frit::{self, Field, Form, FormOpen, NewFrit, Pick};
use super::{say, words};
use crate::{Looks, Open, sizes};

/// The face of a source, as the font helper described the font its
/// spelling names: a file by its path, or a family's upright face.
fn face_of<'a>(shared: &'a Shared, spelling: &str) -> Option<&'a Face> {
    let (kind, rest) = spelling.split_once(':')?;
    let fonts = &shared.found.fonts;
    match kind {
        "font" => {
            let want = new_frit::squashed(rest);
            let faces = fonts
                .files()
                .iter()
                .flat_map(|f| f.faces())
                .filter(|face| new_frit::squashed(&face.family) == want);
            let mut first = None;
            for face in faces {
                if fontset::styled(face) == (false, false) {
                    return Some(face);
                }
                first = first.or(Some(face));
            }
            first
        }
        "file" | "bdf" | "hex" | "outline" => fonts.file(Path::new(rest))?.faces().first(),
        _ => None,
    }
}

/// How the form shows a source: the face's name where the font helper
/// described it, else what the source names after its kind.
fn shown(face: Option<&Face>, spelling: &str) -> String {
    match face {
        Some(face) => new_frit::face_name(face),
        None => {
            let named = spelling.split_once(':').map_or(spelling, |(_, r)| r);
            vtium_config_widgets::canvas::printable(named)
        }
    }
}

/// Where box drawing comes from, as the form holds it, for the value of
/// a `glyph-source-box=` line; `None` for a value the form does not know,
/// which then goes with the set's own lines.
fn boxes(value: &str) -> Option<&'static str> {
    ["sprites", "font", "auto"]
        .into_iter()
        .find(|v| *v == value)
}

/// The font set `name` read into the form's roles, its name, its lines of
/// the whole set and the sources no role holds; `None` where the document
/// has no text of that name.
pub fn read(shared: &Shared, name: &str) -> Option<NewFrit> {
    let text = std::str::from_utf8(sizes::font_set_text(shared, name)?).ok()?;
    let parts = fontset::parts(text);
    let mut frit = NewFrit {
        name: name.to_owned(),
        set_lines: parts.set_lines,
        ..NewFrit::default()
    };
    if let Some(value) = &parts.boxes {
        match boxes(value) {
            Some(v) => frit.boxes = Some(v),
            None => frit.set_lines.push(format!("glyph-source-box={value}")),
        }
    }
    let layers = fontset::layer_roles(shared);
    let mut styles: Vec<&'static str> = Vec::new();
    for block in parts.blocks {
        match block {
            Block::Source {
                spelling,
                styled,
                lines,
            } => {
                let face = face_of(shared, &spelling);
                if styled {
                    match frit.text.as_mut() {
                        Some(text) => {
                            styles.push(style_of(&lines));
                            text.lines.extend(lines);
                        }
                        None => frit.extra.extend(lines),
                    }
                    continue;
                }
                let pick = Pick {
                    shown: shown(face, &spelling),
                    base: shown(face, &spelling),
                    lines,
                    proportional: face.is_some_and(fontset::proportional),
                };
                let role = if frit.text.is_none() {
                    SetRole::Text
                } else {
                    fontset::role_of(face)
                };
                place(&mut frit, role, pick);
            }
            Block::Layer(layer) => {
                let role = layers
                    .iter()
                    .find(|(n, _)| *n == layer)
                    .map_or(SetRole::Fallback, |(_, r)| *r);
                let pick = Pick {
                    shown: words::layer_shown(&layer),
                    base: layer.clone(),
                    lines: vec![format!("layer={layer}")],
                    proportional: false,
                };
                place(&mut frit, role, pick);
            }
        }
    }
    if let Some(text) = frit.text.as_mut() {
        text.shown = words::with_styles(&text.base, &styles);
    }
    Some(frit)
}

/// The style a styled source's `style=` line gives it, as the form names
/// it beside the text font.
fn style_of(lines: &[String]) -> &'static str {
    let value = lines
        .iter()
        .find_map(|l| l.strip_prefix("style="))
        .unwrap_or_default();
    match value {
        "bold" => "bold",
        "italic" => "italic",
        _ => "bold-italic",
    }
}

/// Puts `pick` into the role `role` of `frit`: the scripts take any
/// number, and a role that holds one already leaves `pick` among the
/// sources no role holds, in its place in the order.
fn place(frit: &mut NewFrit, role: SetRole, pick: Pick) {
    let slot = match role {
        SetRole::Scripts => {
            frit.scripts.push(pick);
            return;
        }
        SetRole::Text => &mut frit.text,
        SetRole::Symbols => &mut frit.symbols,
        SetRole::Emoji => &mut frit.emoji,
        SetRole::Fallback => &mut frit.fallback,
    };
    if slot.is_none() {
        *slot = Some(pick);
    } else {
        frit.extra.extend(pick.lines);
    }
}

/// The pick for `field` of the active font file at `path`, as the role's
/// list offers it: the text font with its bold and italic faces, or the
/// font on its own. `None` where the file is not among the active fonts
/// the font helper described, or no face of it fits the role.
pub fn pick_for(shared: &Shared, field: Field, path: &Path) -> Option<Pick> {
    let fonts = new_frit::active_fonts(shared);
    let role = field.role()?;
    let (_, faces, spelling) = fonts.iter().find(|(p, _, _)| *p == path)?;
    let face = faces.iter().find(|f| fontset::fits(f, role))?;
    Some(if field == Field::Text {
        new_frit::text_pick(&fonts, face, spelling)
    } else {
        Pick::source(new_frit::face_name(face), spelling)
    })
}

/// The form on the font set `name`: in place for a set of the person's
/// own, and for a set that ships with vtium, filled in from it under a
/// copy's name, so Enter adds a copy. `None` where the document has no
/// text of that name. Where the set names a font this machine lacks, the
/// highlight starts on the first role that names it, where the missing
/// font's fix leaves the person to pick another font.
///
/// References:
/// - ADR-1403 D11, its note of 2026-12-03: the fix of a set's missing font goes to the set's role in the form.
pub fn form_on(shared: &Shared, name: &str) -> Option<Form> {
    let mut frit = read(shared, name)?;
    let lacks = vtium_config_core::fontuse::lacks::of_set(shared, name);
    let row = naming(&frit, &lacks).map_or(0, Field::row);
    let editing = if fontset::ships(shared, name) {
        frit.name = vtium_config_core::fontset::change::Sets::of(shared).copy_name(name);
        None
    } else {
        Some(name.to_owned())
    };
    Some(Form {
        opened: frit.clone(),
        frit,
        editing,
        row,
        ..Form::default()
    })
}

/// The first of `frit`'s roles, in the form's order, whose font a
/// `source=` line names by one of `fonts`, the names after the source's
/// colon.
pub fn naming(frit: &NewFrit, fonts: &[String]) -> Option<Field> {
    let names = |pick: &Pick| {
        pick.lines.iter().any(|line| {
            line.strip_prefix("source=")
                .and_then(|s| s.split_once(':'))
                .is_some_and(|(_, font)| fonts.iter().any(|f| f == font.trim()))
        })
    };
    let one = |pick: &Option<Pick>| pick.as_ref().is_some_and(names);
    Field::ALL.into_iter().find(|field| match field {
        Field::Text => one(&frit.text),
        Field::Scripts => frit.scripts.iter().any(names),
        Field::Symbols => one(&frit.symbols),
        Field::Emoji => one(&frit.emoji),
        Field::Fallback => one(&frit.fallback),
        Field::Box | Field::Name => false,
    })
}

/// The font another tab hands the tab, `to`: the form for its font set,
/// a new one or an existing one as [`form_on`] opens it, at the role, with
/// the font in it. Whatever else was open over the list closes. An open
/// form never loses its changes: where it edits `to`'s font set in place,
/// the font goes into it beside them; where it holds changes for another
/// set, it stays as it is, and the message line says why.
pub fn take(tab: &mut Looks, shared: &Shared, to: &ToFontSet) -> Vec<Command> {
    let edits_it = |form: &Form| to.set.is_some() && form.editing == to.set;
    let (mut form, mut out) = match tab.form.take() {
        Some(open) if edits_it(&open) => (open, Vec::new()),
        Some(open) if open.changed() => {
            tab.form = Some(open);
            return say(words::FORM_HOLDS_CHANGES);
        }
        open => match &to.set {
            None => (Form::new(shared), Vec::new()),
            Some(name) => match form_on(shared, name) {
                Some(form) if form.editing.is_none() => (form, say(words::edit_copies_set(name))),
                Some(form) => (form, Vec::new()),
                None => {
                    tab.form = open;
                    return say(words::no_such_set(name));
                }
            },
        },
    };
    let field = Field::of(to.role);
    form.row = field.row();
    form.open = FormOpen::Nothing;
    tab.open = Open::Nothing;
    tab.scheme = None;
    tab.naming = None;
    match pick_for(shared, field, &to.path) {
        Some(pick) => {
            let there =
                field == Field::Scripts && form.frit.scripts.iter().any(|s| s.lines == pick.lines);
            if !there {
                form.frit.put(field, Some(pick));
            }
        }
        None => out = say(words::NOT_OFFERED),
    }
    tab.form = Some(form);
    out
}
