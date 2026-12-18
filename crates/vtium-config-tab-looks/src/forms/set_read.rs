//! An existing font set read into the form for a new font set, so Edit
//! shows the set's roles, and the font another tab hands the Looks tab
//! put into a role of a set.
//!
//! The form reads roles from source order, explicit choices, faces and
//! layers. When the person edits a role, the original text supplies all
//! other lines, including comments and sources no row shows.
//!
//! References:
//! - ADR-1205 D6: the roles and their order, and, in its note of 2026-11-29, a role read from each source's face.
//! - ADR-1403 D11, its note of 2026-11-29: Edit, Copy and Rename on a font set, and the Fonts tab's Add to a font set.

use std::path::Path;
use std::sync::Arc;

use vtium_config_core::fontset::roles::{self, Place};
use vtium_config_core::fontset::{self, Block, SetRole, ToFontSet};
use vtium_config_core::ui::{Command, Shared};
use vtium_font_helper::describe::Face;

use super::new_frit::{self, Field, Form, FormOpen, NewFrit, Original, Pick};
use super::{say, words};
use crate::{Looks, Open, sizes};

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

pub(super) fn face_of<'a>(shared: &'a Shared, spelling: &str) -> Option<&'a Face> {
    fontset::draft_face(
        &shared.found.fonts,
        &shared.document().content().active,
        spelling,
    )
}

/// Each range has its own setting. A missing key inherits the set's
/// default, even when the default itself is auto.
fn drawing(parts: &fontset::Parts, key: &str) -> Option<&'static str> {
    let value = if key == "glyph-source-box" {
        parts.boxes.as_deref()?
    } else {
        parts.set_lines.iter().find_map(|l| {
            let (k, v) = l.split_once('=')?;
            (k == key).then_some(v)
        })?
    };
    ["sprites", "font", "auto"]
        .into_iter()
        .find(|v| *v == value)
}

/// Reads the set and records which sources belong to each field before
/// the font helper can supply any more descriptions.
pub fn read(shared: &Shared, name: &str) -> Option<NewFrit> {
    let text = std::str::from_utf8(sizes::font_set_text(shared, name)?).ok()?;
    Some(read_text(shared, name, text, &fontset::layer_roles(shared)))
}

pub(crate) fn compiled_form(
    shared: &Shared,
    name: &str,
    look: vtium_settings::looks::BuiltinLook,
) -> Option<Form> {
    let text = fontset::compiled(look)?;
    let copied = fontset::change::Sets::of(shared).copy_name(name);
    let frit = read_text(shared, &copied, &text, &[]);
    Some(Form {
        opened: frit.clone(),
        frit,
        ..Form::default()
    })
}

fn read_text(shared: &Shared, name: &str, text: &str, layers: &[(String, SetRole)]) -> NewFrit {
    let parts = fontset::parts(text);
    let mut frit = NewFrit {
        name: name.to_owned(),
        ..NewFrit::default()
    };
    for key in Field::ALL.into_iter().filter_map(Field::key) {
        if let Some(value) = drawing(&parts, key) {
            frit.drawing.insert(key, value);
        }
    }
    let places = roles::places(
        &parts.blocks,
        |spelling| fontset::role_of(face_of(shared, spelling)),
        |layer| {
            layers
                .iter()
                .find(|(n, _)| n == layer)
                .map_or(SetRole::Fallback, |(_, r)| *r)
        },
    );
    for (block, place) in parts.blocks.into_iter().zip(&places) {
        let pick = match block {
            Block::Source {
                spelling, lines, ..
            } => {
                let face = face_of(shared, &spelling);
                Pick {
                    shown: shown(face, &spelling),
                    lines,
                    proportional: face.is_some_and(fontset::proportional),
                }
            }
            Block::Layer(layer) => Pick {
                shown: words::layer_shown(&layer),
                lines: vec![format!("layer={layer}")],
                proportional: false,
            },
        };
        let field = match *place {
            Place::Role(SetRole::Scripts) => {
                frit.scripts.push(pick);
                continue;
            }
            Place::Role(role) => Field::of(role),
            Place::Styled(style) => Field::Style(style),
            Place::Extra => continue,
        };
        if let Some(slot) = frit.slot(field) {
            if let Some(first) = slot {
                // A role can have several sources with different coverage.
                first.shown.push_str(", ");
                first.shown.push_str(&pick.shown);
                first.lines.extend(pick.lines);
            } else {
                *slot = Some(pick);
            }
        }
    }
    frit.original = Some(Arc::new(Original {
        text: text.to_owned(),
        places,
    }));
    frit
}

/// Changes only the fields that differ from the original set. A copy
/// also takes its new name, leaving the original file alone.
pub(super) fn edited(frit: &NewFrit, old: &Original, name: &str) -> String {
    let parts = fontset::parts(&old.text);
    let mut blocks = Vec::new();
    // Older sets can take their name from the file alone. Saved sets
    // name themselves so a later copy can stand on its own.
    let mut choices = vec![("name", name.to_owned())];
    for field in Field::ALL {
        if let Some(key) = field.key() {
            let value = frit.drawing.get(key).copied();
            if value != drawing(&parts, key) {
                choices.push((key, value.unwrap_or_default().to_owned()));
            }
        }
        let Some(place) = field.place() else { continue };
        let before: Vec<_> = parts
            .blocks
            .iter()
            .zip(&old.places)
            .filter(|(_, p)| **p == place)
            .map(|(block, _)| match block {
                Block::Source { lines, .. } => lines.clone(),
                Block::Layer(layer) => vec![format!("layer={layer}")],
            })
            .collect();
        let now: Vec<_> = frit.picks(field).iter().map(|p| p.lines.clone()).collect();
        blocks.extend(roles::block_edits(place, &before, &now));
    }
    roles::edited_blocks(&old.text, &parts, &old.places, blocks, &choices)
}

/// The font sent by the Fonts tab, as its role's list offers it.
pub fn pick_for(shared: &Shared, field: Field, path: &Path) -> Option<Pick> {
    let fonts = new_frit::active_fonts(shared);
    let target = shared
        .document()
        .content()
        .active
        .install_of(path)
        .unwrap_or(path);
    let (_, faces, spelling) = fonts.iter().find(|(p, _, _)| *p == target)?;
    new_frit::file_pick(field, faces, spelling)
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
        // A catalog family can have several styles on this machine.
        // Only the new copy names their active files.
        if frit
            .text
            .as_ref()
            .and_then(|p| p.lines.first())
            .is_some_and(|s| s.starts_with("source=font:"))
        {
            frit.fill_styles(shared);
        }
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
            line.split('#')
                .next()
                .unwrap_or_default()
                .trim()
                .strip_prefix("source=")
                .and_then(|s| s.split_once(':'))
                .is_some_and(|(_, font)| fonts.iter().any(|f| f == font.trim()))
        })
    };
    Field::ALL
        .into_iter()
        .find(|field| frit.picks(*field).iter().any(names))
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
                field == Field::Scripts && form.frit.scripts.iter().any(|s| s.same_source(&pick));
            if !there {
                form.frit.put(shared, field, Some(pick));
            }
        }
        None => out = say(words::NOT_OFFERED),
    }
    tab.form = Some(form);
    out
}
