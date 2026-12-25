//! The Looks tab's form for making and editing font sets. The text
//! font, its styles and the other roles each have a row. The six
//! drawing ranges follow, then the name and the row that keeps the set.
//!
//! Each font list starts with Other… for a typed name. The list puts
//! active fonts that suit the role first. A file that still waits for
//! the font helper's description appears by name. The text font also
//! offers the built-in fonts. Scripts can hold several fonts, and
//! picking a script font a second time removes it.
//!
//! The font set has a name from the moment the form opens: the first free
//! one of `new-font-set`, `new-font-set-2` and on. Enter on the name lets
//! the person type another, which replaces it whole, and Enter with
//! nothing typed keeps it. A name some font set has already is refused
//! there and on the last row, and the name line opens again with the name
//! offered, so the next name typed replaces it.
//!
//! The last row checks the font set as the console reads it, then puts it
//! into the document as one change, which Undo takes back and Save
//! installs. Esc leaves the form, and nothing is made. Once the form holds
//! a change, Esc asks first, through the confirm question: its yes throws
//! the change away and leaves, and Esc or Ctrl+C on it goes back to the
//! form with the change kept.
//!
//! The same form edits a font set of the person's own: Edit opens it
//! filled in with the set's roles ([`super::set_read`]), its name fixed,
//! and the last row writes the changed set in place of the old one. The
//! text role takes a proportional face too, and the form then says that
//! its text looks uneven in the console's grid.
//!
//! References:
//! - ADR-1201 D3, "A new font set": the roles' choices, written in the order of the roles, and typing kept for a font the list lacks.
//! - ADR-1205 D6: the roles and their order, box drawing apart from it.
//! - ADR-1205 D4: only active fonts are offered.
//! - ADR-1403 D11, its note of 2026-12-02: a font activated in the session is offered once described, and marked as waiting until then.
//! - ADR-1403 D11, its note of 2026-12-03: Other… comes first in each role's list, and Edit opened by a missing font's fix highlights the role that names it.
//! - ADR-1403 D8, "A draft's font set changes": a new font set is a change of the document, kept at once.
//! - ADR-1403 D11, "The list box": a role's list opens under its line, and the search shows where its choices are many.
//! - ADR-1403 D11, its note of 2026-11-29: Edit opens this form on a font set, and a proportional text font is said so.
//! - ADR-1405 D5: Esc on the form asks before it throws away a change.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 8: the form fills a default name, which typing replaces whole, and a name another font set has is said and offered for a rename.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use vtium_config_core::fontset::roles::{Place, Style};

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Position, Rect};
use ratatui_core::terminal::Frame;
use vtium_config_core::document::{Change, Edit, FontSetEdit};
use vtium_config_core::fontset::{self, SetRole, change::Sets};
use vtium_config_core::names::Typed;
use vtium_config_core::ui::{
    Action, Carries, Change as UiChange, Command, Message, Request, Shared,
};
use vtium_config_widgets::canvas;
use vtium_config_widgets::contract::Row;
use vtium_config_widgets::list_box::{self, ListBox, Outcome};
use vtium_config_widgets::roles::Role;
use vtium_config_widgets::search::Search;
use vtium_config_widgets::tab::Choices;
use vtium_config_widgets::tab::open_list;
use vtium_font_helper::describe::Face;

use super::{click, pressed, say, verb, words};
use crate::draw::put;
use crate::list;
use crate::{Looks, Open};

/// The form's node.
const NODE: &str = "looks.new-frit";
/// A role's list box.
const NODE_LIST: &str = "looks.new-frit.list";
/// The name, or a font after Other…, being typed.
const NODE_TYPING: &str = "looks.new-frit.typing";
/// The search row while the person types in a list box's search.
const NODE_SEARCH: &str = "any.search.list";
/// Enter's row on the name and the last row: it types the name, or adds
/// the font set.
const ROW_ENTER: &str = "enter.layer.new-frit";
/// Enter's row on a role: it opens the role's list.
const ROW_LIST: &str = "list.system-fonts";

/// The columns of a row's label, the longest label and two blanks.
const LABEL: usize = 19;

/// The first field of each section and the heading above it.
const SECTIONS: [(Field, &str); 3] = [
    (Field::Text, words::FIELD_TEXT),
    (Field::Scripts, words::ADDITIONAL_FONTS),
    (Field::Box, words::DRAWING),
];

/// One title line, the section headings and the selectable rows.
const COMPACT_HEIGHT: u16 = (1 + SECTIONS.len() + ROWS) as u16;

/// The columns before a row's label inside the viewer.
const INDENT: u16 = 3;

/// The form's fields, in order. The row after them adds the font set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Text,
    Style(Style),
    Scripts,
    Symbols,
    Emoji,
    Fallback,
    Box,
    Blocks,
    Braille,
    Sextants,
    Octants,
    Legacy,
    Name,
}

impl Field {
    /// What the row and its list show when no font fills this role.
    ///
    /// References:
    /// - ADR-1200 D21: a missing style comes from the regular glyph.
    fn unassigned(self) -> &'static str {
        match self {
            Field::Text => words::CHOOSE_TEXT,
            Field::Style(_) => words::SYNTHETIC,
            Field::Scripts | Field::Symbols | Field::Emoji => words::NO_EXTRA_FONT,
            _ => words::LEAVE_EMPTY,
        }
    }

    pub const ALL: [Field; 15] = [
        Field::Text,
        Field::Style(Style::Bold),
        Field::Style(Style::Italic),
        Field::Style(Style::BoldItalic),
        Field::Scripts,
        Field::Symbols,
        Field::Emoji,
        Field::Fallback,
        Field::Box,
        Field::Blocks,
        Field::Braille,
        Field::Sextants,
        Field::Octants,
        Field::Legacy,
        Field::Name,
    ];

    /// The role or style that this field edits.
    pub(crate) fn place(self) -> Option<Place> {
        Some(match self {
            Field::Text => Place::Role(SetRole::Text),
            Field::Style(style) => Place::Styled(style),
            Field::Scripts => Place::Role(SetRole::Scripts),
            Field::Symbols => Place::Role(SetRole::Symbols),
            Field::Emoji => Place::Role(SetRole::Emoji),
            Field::Fallback => Place::Role(SetRole::Fallback),
            _ => return None,
        })
    }

    /// The setting for this range of characters.
    pub(crate) fn key(self) -> Option<&'static str> {
        Some(match self {
            Field::Box => "glyph-source-box",
            Field::Blocks => "glyph-source-block",
            Field::Braille => "glyph-source-braille",
            Field::Sextants => "glyph-source-sextants",
            Field::Octants => "glyph-source-octants",
            Field::Legacy => "glyph-source-legacy",
            _ => return None,
        })
    }

    /// The field that fills `role`.
    pub fn of(role: SetRole) -> Field {
        match role {
            SetRole::Text => Field::Text,
            SetRole::Scripts => Field::Scripts,
            SetRole::Symbols => Field::Symbols,
            SetRole::Emoji => Field::Emoji,
            SetRole::Fallback => Field::Fallback,
        }
    }

    /// The field's place among the form's rows.
    pub fn row(self) -> usize {
        Field::ALL.iter().position(|f| *f == self).unwrap_or(0)
    }

    /// The field's label on the form.
    pub fn label(self) -> &'static str {
        match self {
            Field::Text => fontset::words::role_name(SetRole::Text),
            Field::Style(style) => crate::words::role(Place::Styled(style)),
            Field::Box => words::FIELD_BOX,
            Field::Blocks => words::FIELD_BLOCKS,
            Field::Braille => "Braille",
            Field::Sextants => "Sextants",
            Field::Octants => "Octants",
            Field::Legacy => words::FIELD_LEGACY,
            Field::Scripts => fontset::words::role_name(SetRole::Scripts),
            Field::Symbols => fontset::words::role_name(SetRole::Symbols),
            Field::Emoji => fontset::words::role_name(SetRole::Emoji),
            Field::Fallback => fontset::words::role_name(SetRole::Fallback),
            Field::Name => words::FIELD_NAME,
        }
    }
}

/// The form's rows include the last row that keeps the change.
pub const ROWS: usize = Field::ALL.len() + 1;

/// A font or layer, with the lines that describe it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pick {
    pub shown: String,
    pub lines: Vec<String>,
    pub proportional: bool,
}

impl Pick {
    fn source(field: Field, shown: String, spelling: &str, face: Option<&Face>) -> Pick {
        let lines = match field.place() {
            Some(Place::Role(role)) => vec![fontset::tagged_source(spelling, role)],
            Some(Place::Styled(style)) => vec![
                format!("source={spelling}"),
                format!("style={}", style.name()),
            ],
            _ => Vec::new(),
        };
        Pick {
            shown,
            lines,
            proportional: face.is_some_and(fontset::proportional),
        }
    }

    /// The same source can carry other settings, such as a coverage
    /// range. Picking it again keeps those settings.
    pub(crate) fn same_source(&self, other: &Pick) -> bool {
        fn source(p: &Pick) -> Option<&str> {
            p.lines.first()?.split('#').next().map(str::trim)
        }
        source(self) == source(other)
    }
}

/// The original lines and roles stay with an existing font set, even
/// when the person gives a copy a new name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Original {
    pub(super) text: String,
    pub(super) places: Vec<Place>,
}

/// The fonts and drawing choices of the set being made or edited.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewFrit {
    pub text: Option<Pick>,
    pub bold: Option<Pick>,
    pub italic: Option<Pick>,
    pub bold_italic: Option<Pick>,
    pub scripts: Vec<Pick>,
    pub symbols: Option<Pick>,
    pub emoji: Option<Pick>,
    pub fallback: Option<Pick>,
    pub drawing: BTreeMap<&'static str, &'static str>,
    pub(super) default_drawing: Option<&'static str>,
    overrides: BTreeMap<&'static str, &'static str>,
    pub name: String,
    pub original: Option<Arc<Original>>,
}

impl NewFrit {
    /// Read the console overrides once when the form opens. Only the
    /// choices in the font set itself go into its file.
    pub(super) fn named(shared: &Shared, name: String) -> Self {
        let conf = shared.document().text();
        let overrides = Field::ALL
            .into_iter()
            .filter_map(Field::key)
            .filter_map(|key| Some((key, fontset::drawing_override(conf, key)?)))
            .collect();
        Self {
            name,
            overrides,
            ..Self::default()
        }
    }

    /// The form and the list name the same source for a cleared row.
    fn inherited(&self, key: &str) -> String {
        if let Some(value) = self.overrides.get(key) {
            return words::configured(drawing_shown(value));
        }
        words::inherited(drawing_shown(self.default_drawing.unwrap_or("sprites")))
    }

    /// The font set's name.
    pub fn name(&self) -> String {
        self.name.trim().to_owned()
    }

    /// Writes a new set in role order. An edit keeps the original order
    /// and comments, changing only the choices that differ.
    pub fn text(&self) -> String {
        let name = self.name();
        if let Some(old) = &self.original {
            return super::set_read::edited(self, old, &name);
        }
        let made = words::made_by_form(&name);
        let mut text = format!("# {made}\nname={name}\n");
        for field in Field::ALL {
            for line in self.picks(field).iter().flat_map(|p| &p.lines) {
                text.push_str(line);
                text.push('\n');
            }
            if let Some(key) = field.key()
                && let Some(value) = self.drawing.get(key)
            {
                text.push_str(&format!("{key}={value}\n"));
            }
        }
        text
    }

    /// What `field` holds, as the form's row shows it.
    pub fn shown(&self, field: Field) -> String {
        if field == Field::Name {
            return self.name.clone();
        }
        if let Some(key) = field.key() {
            let Some(value) = self.drawing.get(key) else {
                return self.inherited(key);
            };
            let shown = drawing_shown(value);
            return match self.overrides.get(key) {
                Some(actual) => words::overridden(shown, drawing_shown(actual)),
                None => shown.to_owned(),
            };
        }
        let picks = self.picks(field);
        if picks.is_empty() {
            return field.unassigned().to_owned();
        }
        picks
            .iter()
            .map(|p| p.shown.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The fonts or layers held by a row, in source order.
    pub(super) fn picks(&self, field: Field) -> &[Pick] {
        match field {
            Field::Text => self.text.as_slice(),
            Field::Style(Style::Bold) => self.bold.as_slice(),
            Field::Style(Style::Italic) => self.italic.as_slice(),
            Field::Style(Style::BoldItalic) => self.bold_italic.as_slice(),
            Field::Scripts => &self.scripts,
            Field::Symbols => self.symbols.as_slice(),
            Field::Emoji => self.emoji.as_slice(),
            Field::Fallback => self.fallback.as_slice(),
            _ => &[],
        }
    }

    /// The pick of a field that holds one.
    pub(super) fn slot(&mut self, field: Field) -> Option<&mut Option<Pick>> {
        match field {
            Field::Text => Some(&mut self.text),
            Field::Style(Style::Bold) => Some(&mut self.bold),
            Field::Style(Style::Italic) => Some(&mut self.italic),
            Field::Style(Style::BoldItalic) => Some(&mut self.bold_italic),
            Field::Symbols => Some(&mut self.symbols),
            Field::Emoji => Some(&mut self.emoji),
            Field::Fallback => Some(&mut self.fallback),
            _ => None,
        }
    }

    /// The first text font supplies its family's active styles. A style
    /// already chosen stays in place when the text font changes.
    pub(crate) fn put(&mut self, shared: &Shared, field: Field, pick: Option<Pick>) {
        if field == Field::Scripts {
            match pick {
                None => self.scripts.clear(),
                Some(p) => match self.scripts.iter().position(|s| s.same_source(&p)) {
                    Some(at) => {
                        self.scripts.remove(at);
                    }
                    None => self.scripts.push(p),
                },
            }
            return;
        }
        let first = field == Field::Text && self.text.is_none();
        if let Some(slot) = self.slot(field) {
            if let (Some(old), Some(new)) = (&slot, &pick)
                && old.same_source(new)
            {
                return;
            }
            *slot = pick;
        }
        if first {
            self.fill_styles(shared);
        }
    }

    pub(super) fn fill_styles(&mut self, shared: &Shared) {
        let Some(spelling) = self
            .text
            .as_ref()
            .and_then(|p| p.lines.first())
            .and_then(|l| l.strip_prefix("source="))
        else {
            return;
        };
        let Some(face) = super::set_read::face_of(shared, spelling) else {
            return;
        };
        let family = fontset::squashed(&face.family);
        for (_, faces, other) in active_fonts(shared) {
            let Some(f) = faces.first() else { continue };
            if fontset::squashed(&f.family) != family {
                continue;
            }
            let Some(style) = Style::of_face(f) else {
                continue;
            };
            let field = Field::Style(style);
            if let Some(slot) = self.slot(field) {
                slot.get_or_insert_with(|| Pick::source(field, face_name(f), &other, Some(f)));
            }
        }
    }

    fn holds(&self, field: Field, value: &Value) -> bool {
        match value {
            Value::Leave => self.picks(field).is_empty(),
            Value::Pick(p) => self.picks(field).iter().any(|s| s.same_source(p)),
            Value::Drawing(v) => field.key().and_then(|k| self.drawing.get(k)).copied() == *v,
            Value::Other => false,
        }
    }
}

/// The drawing choice shown for one range of characters.
fn drawing_shown(value: &str) -> &'static str {
    match value {
        "none" => words::LEAVE_EMPTY,
        "font" => words::BOX_FONT,
        "auto" => words::BOX_AUTO,
        _ => words::BOX_OWN,
    }
}

/// What a choice of a role's list does when it is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// Leaves the role empty, or for the scripts empties it.
    Leave,
    /// Fills the role with a font.
    Pick(Pick),
    /// Sets where a range's shapes come from, with no line for the default.
    Drawing(Option<&'static str>),
    /// Lets the person type a font that the list lacks.
    Other,
}

/// One choice of a role's list: its name, the note beside it, and what
/// keeping it does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub name: String,
    pub note: String,
    pub value: Value,
}

/// A role's choices, which the list box under the role's line shows, each
/// as its name with its note in a column beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoleChoices {
    pub field: Field,
    pub choices: Vec<Choice>,
    pub current: Option<usize>,
    /// Whether this role has any eligible files from hidden families.
    has_hidden: bool,
    /// Each choice's text, its name padded to the widest name, then its
    /// note.
    texts: Vec<String>,
}

impl RoleChoices {
    fn new(field: Field, choices: Vec<Choice>, frit: &NewFrit) -> RoleChoices {
        let widest = choices
            .iter()
            .filter(|c| !c.note.is_empty())
            .map(|c| canvas::cells(&c.name))
            .max()
            .unwrap_or(0)
            .min(40);
        let texts = choices
            .iter()
            .map(|c| {
                if c.note.is_empty() {
                    c.name.clone()
                } else {
                    let pad = widest.saturating_sub(canvas::cells(&c.name));
                    format!("{}{}  {}", c.name, " ".repeat(pad), c.note)
                }
            })
            .collect();
        let current = choices.iter().position(|c| frit.holds(field, &c.value));
        RoleChoices {
            field,
            choices,
            current,
            has_hidden: false,
            texts,
        }
    }
}

impl Choices<Value> for RoleChoices {
    fn count(&self) -> usize {
        self.choices.len()
    }

    fn text(&self, choice: usize) -> Cow<'_, str> {
        self.texts
            .get(choice)
            .map_or(Cow::Borrowed(""), |t| Cow::Borrowed(t.as_str()))
    }

    fn current(&self) -> Option<usize> {
        self.current
    }

    fn keep(&self, choice: usize) -> Value {
        self.choices
            .get(choice)
            .map_or(Value::Leave, |c| c.value.clone())
    }
}

/// A face as a list shows it: its family, and its style unless that is
/// the regular one.
pub(crate) fn face_name(face: &Face) -> String {
    let style = face.style.trim();
    let name = if style.is_empty() || style.eq_ignore_ascii_case("regular") {
        face.family.clone()
    } else {
        format!("{} {style}", face.family)
    };
    canvas::printable(&name)
}

/// Preferred faces come first. Other active files remain available for
/// a secondary role or a text style.
fn preferred(face: &Face, field: Field) -> bool {
    match field.place() {
        Some(Place::Role(role)) => fontset::suitable(face, role),
        Some(Place::Styled(style)) => fontset::styled(face) == style.flags(),
        _ => false,
    }
}

/// The same pick for a font chosen here or on the Fonts tab.
pub(super) fn file_pick(field: Field, face: &Face, spelling: &str) -> Option<Pick> {
    // A path in a font set opens the first face of a collection.
    if field == Field::Text && !preferred(face, field) {
        return None;
    }
    Some(Pick::source(field, face_name(face), spelling, Some(face)))
}

/// The active font files vtium can use, each with the faces the font
/// helper described and the `source=` spelling that names the file, as
/// `vtium-config edit-frit` takes them too.
pub(crate) fn active_fonts(shared: &Shared) -> Vec<(&Path, &[Face], String)> {
    fontset::active_fonts(&shared.found.fonts, &shared.document().content().active)
}

/// The active font files vtium can use that the font helper has not
/// described yet, each with the `source=` spelling that names it.
fn waiting_fonts(shared: &Shared) -> Vec<(&Path, String)> {
    shared
        .found
        .fonts
        .waiting()
        .filter(|f| {
            let r = &f.resource;
            !r.own && !r.hidden && r.trust.is_ok() && r.active(&shared.document().content().active)
        })
        .filter_map(|f| Some((f.path(), vtium_config_core::discover::source_of(f.path())?)))
        .collect()
}

/// A drawing row offers inheritance and the drawing sources. Each font list
/// starts with Other… and, on an optional row, its default. The text role
/// offers the fonts built into vtium last.
///
/// References:
/// - ADR-1403 D11, its note of 2026-12-03: Other… comes first in each role's list.
pub fn choices(shared: &Shared, field: Field, frit: &NewFrit) -> RoleChoices {
    role_choices(shared, field, frit, false)
}

fn role_choices(shared: &Shared, field: Field, frit: &NewFrit, show_all: bool) -> RoleChoices {
    let choice = |name: String, note: String, value| Choice { name, note, value };
    if field == Field::Name {
        return RoleChoices::new(field, Vec::new(), frit);
    }
    if let Some(key) = field.key() {
        let out = std::iter::once(None)
            .chain(
                vtium_settings::keys::GLYPH_SOURCES
                    .iter()
                    .copied()
                    .map(Some),
            )
            .map(|v| {
                choice(
                    v.map_or_else(|| frit.inherited(key), |s| drawing_shown(s).to_owned()),
                    String::new(),
                    Value::Drawing(v),
                )
            })
            .collect();
        return RoleChoices::new(field, out, frit);
    }
    // Other… comes first, so a person who types their own font reaches
    // it without scrolling a long list
    let mut out = vec![choice(words::OTHER.to_owned(), String::new(), Value::Other)];
    if field != Field::Text {
        out.push(choice(
            field.unassigned().to_owned(),
            String::new(),
            Value::Leave,
        ));
    }
    let mut fonts = active_fonts(shared);
    if field != Field::Text {
        fonts.sort_by_key(|(_, faces, _)| !faces.first().is_some_and(|f| preferred(f, field)));
    }
    let mut has_hidden = false;
    for (path, faces, spelling) in &fonts {
        let Some(face) = faces.first() else {
            continue;
        };
        let Some(pick) = file_pick(field, face, spelling) else {
            continue;
        };
        if !shared.documents.hidden_font_keys().is_empty()
            && let Some(name) = vtium_config_core::fontpick::names::listed_family(faces)
            && shared.font_hidden(&name)
        {
            has_hidden = true;
            if !show_all {
                continue;
            }
        }
        let note = words::font_note(face, !shared.fonts.table().users(path).is_empty());
        out.push(choice(pick.shown.clone(), note, Value::Pick(pick)));
    }
    for (path, spelling) in waiting_fonts(shared) {
        let name = path
            .file_name()
            .map_or_else(String::new, |n| canvas::printable(&n.to_string_lossy()));
        let pick = Pick::source(field, name.clone(), &spelling, None);
        out.push(choice(name, words::WAITING.to_owned(), Value::Pick(pick)));
    }
    if field == Field::Text {
        out.extend(shared.found.fonts.built_in.iter().map(|name| {
            choice(
                (*name).to_owned(),
                words::BUILT_IN.to_owned(),
                Value::Pick(Pick::source(
                    field,
                    (*name).to_owned(),
                    &format!("builtin:{name}"),
                    None,
                )),
            )
        }));
    }
    let mut result = RoleChoices::new(field, out, frit);
    result.has_hidden = has_hidden;
    result
}

/// What is open over the form's rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormOpen {
    /// Nothing: Up and Down move between the rows.
    Nothing,
    /// The highlighted role's choices, in the list box under its line.
    List {
        list: Box<ListBox>,
        field: Field,
        show_all: bool,
    },
    /// The name, or a font typed after Other… for a role.
    Typing { field: Field, text: Typed },
}

/// The new font set's form: the font set being made, the highlighted row,
/// and what is open over the rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Form {
    pub frit: NewFrit,
    /// The highlighted row: a field, or the add row after them.
    pub row: usize,
    pub open: FormOpen,
    /// The font set of the person's own that the form edits in place,
    /// whose name the form keeps; `None` for a new font set.
    pub editing: Option<String>,
    /// The look whose card opened the form to make a set for this look.
    pub for_look: Option<String>,
    /// What the form held when it opened, before the person changed it.
    pub opened: NewFrit,
}

impl Default for Form {
    fn default() -> Form {
        Form {
            frit: NewFrit::default(),
            row: 0,
            open: FormOpen::Nothing,
            editing: None,
            for_look: None,
            opened: NewFrit::default(),
        }
    }
}

impl Form {
    /// The form for a new font set, named the first free one of
    /// `new-font-set`, `new-font-set-2` and on.
    pub fn new(shared: &Shared) -> Form {
        let frit = NewFrit::named(shared, Sets::of(shared).new_name());
        Form {
            frit: frit.clone(),
            opened: frit,
            ..Form::default()
        }
    }

    /// Whether the form holds changes: what it holds differs from what it
    /// held when it opened.
    pub fn changed(&self) -> bool {
        self.frit != self.opened
    }

    /// The highlighted field, `None` on the add row.
    pub fn field(&self) -> Option<Field> {
        Field::ALL.get(self.row).copied()
    }

    /// The node the form is on: a role's list box, its search row while
    /// the person types in it, a value being typed, or the form's rows.
    pub fn node(&self) -> &'static str {
        match &self.open {
            FormOpen::List { list, .. } if list.filter().is_some_and(Search::typing) => NODE_SEARCH,
            FormOpen::List { .. } => NODE_LIST,
            FormOpen::Typing { .. } => NODE_TYPING,
            FormOpen::Nothing => NODE,
        }
    }

    /// The action bar's buttons out of `rows`, the node's, with Enter
    /// named once, by what it does on the highlighted row: the row that
    /// opens a role's list on a role, and the other on the name and the
    /// last row.
    pub fn bar(&self, rows: Vec<&'static Row>) -> Vec<&'static Row> {
        if self.open != FormOpen::Nothing {
            return rows;
        }
        let other = match self.field() {
            Some(Field::Name) | None => ROW_LIST,
            Some(_) => ROW_ENTER,
        };
        rows.into_iter().filter(|r| r.id != other).collect()
    }

    /// The label Enter's button takes in place of its row's: on the name,
    /// which Enter lets the person type, since the row's own says what
    /// Enter does on the last row.
    pub fn bar_labels(&self) -> Vec<(&'static str, String)> {
        if self.open == FormOpen::Nothing && self.field() == Some(Field::Name) {
            vec![(ROW_ENTER, words::ENTER_ON_NAME.to_owned())]
        } else {
            Vec::new()
        }
    }

    /// The search row of the open list box, while it has one.
    pub fn search(&self) -> Option<&Search> {
        match &self.open {
            FormOpen::List { list, .. } => list.filter(),
            _ => None,
        }
    }
}

/// The open form of `tab`.
fn form_of(tab: &mut Looks) -> Option<&mut Form> {
    tab.form.as_mut()
}

/// Acts on `action` while the form is open.
pub fn update(tab: &mut Looks, shared: &Shared, action: &Action) -> Vec<Command> {
    let area = tab.seen.get();
    let Some(form) = form_of(tab) else {
        return Vec::new();
    };
    match &form.open {
        FormOpen::Typing { .. } => typing(form, shared, action),
        FormOpen::List { .. } => list_keys(form, shared, action, area),
        FormOpen::Nothing => rows_keys(tab, shared, action, area),
    }
}

/// A key on the form's rows, with nothing open over them.
fn rows_keys(tab: &mut Looks, shared: &Shared, action: &Action, area: Rect) -> Vec<Command> {
    if let Some(at) = click(action) {
        let Some(form) = form_of(tab) else {
            return Vec::new();
        };
        let Some(&(_, row)) = rows(area).iter().find(|(r, _)| r.contains(at)) else {
            return Vec::new();
        };
        if row != form.row {
            form.row = row;
            return Vec::new();
        }
        return enter(tab, shared);
    }
    let last = ROWS.saturating_sub(1);
    let Some(form) = form_of(tab) else {
        return Vec::new();
    };
    match verb(action) {
        "up" => form.row = form.row.saturating_sub(1),
        "down" => form.row = form.row.saturating_add(1).min(last),
        "home" | "pgup" => form.row = 0,
        "end" | "pgdn" => form.row = last,
        "esc" => return leave(tab, action),
        "enter" | "list" => return enter(tab, shared),
        _ => {}
    }
    Vec::new()
}

/// Esc on the form's rows: the form closes at once while it holds no
/// change. With a change, it asks first, and the question's yes comes
/// back as Esc carrying an item, which a key press never carries, and
/// closes the form. Esc or Ctrl+C on the question hands the tab nothing,
/// so the form stays with the change kept.
fn leave(tab: &mut Looks, action: &Action) -> Vec<Command> {
    let Some(form) = form_of(tab) else {
        return Vec::new();
    };
    let yes = matches!(action.carries, Carries::Item(_));
    if yes || !form.changed() {
        tab.form = None;
        return Vec::new();
    }
    vec![Command::Request(Request::Ask {
        question: words::throw_away(form.editing.as_deref()),
        then: Action::item(action.row, 0),
    })]
}

/// Enter on the highlighted row: a role's list box, the name typed, or
/// the font set added.
fn enter(tab: &mut Looks, shared: &Shared) -> Vec<Command> {
    let Some(form) = form_of(tab) else {
        return Vec::new();
    };
    match form.field() {
        Some(Field::Name) if form.editing.is_some() => say(words::NAME_ON_EDIT),
        Some(Field::Name) => {
            form.open = FormOpen::Typing {
                field: Field::Name,
                text: Typed::offer(form.frit.name.clone()),
            };
            say(words::TYPE_NAME)
        }
        Some(field) => {
            let c = choices(shared, field, &form.frit);
            form.open = FormOpen::List {
                list: Box::new(open_list(NODE_LIST, &c)),
                field,
                show_all: false,
            };
            Vec::new()
        }
        None => add(tab, shared),
    }
}

/// The keys and clicks of a role's list box. A kept choice fills the role,
/// or lets the person type a font after Other…; Esc closes the box and
/// changes nothing.
fn list_keys(form: &mut Form, shared: &Shared, action: &Action, area: Rect) -> Vec<Command> {
    let FormOpen::List {
        list,
        field,
        show_all,
    } = &mut form.open
    else {
        return Vec::new();
    };
    let field = *field;
    let c = role_choices(shared, field, &form.frit, *show_all);
    if action.is(crate::picker::VISIBILITY) && c.has_hidden {
        *show_all = !*show_all;
        list.replace_choices(&role_choices(shared, field, &form.frit, *show_all));
        return Vec::new();
    }
    let rect = list_rect(list, &c, form.row, area);
    let outcome = match (click(action), pressed(action)) {
        (Some(at), _) => list.click(at, &c, rect),
        (None, Some(key)) => list.key(&key, &c, rect),
        (None, None) => Outcome::Ignored,
    };
    match outcome {
        Outcome::Kept(Value::Other) => {
            form.open = FormOpen::Typing {
                field,
                text: Typed::default(),
            };
            return say(words::TYPE_FONT);
        }
        Outcome::Kept(Value::Drawing(v)) => {
            if let Some(key) = field.key() {
                if let Some(value) = v {
                    form.frit.drawing.insert(key, value);
                } else {
                    form.frit.drawing.remove(key);
                }
            }
        }
        Outcome::Kept(Value::Leave) => form.frit.put(shared, field, None),
        Outcome::Kept(Value::Pick(p)) => form.frit.put(shared, field, Some(p)),
        Outcome::Closed => {}
        Outcome::Moved | Outcome::Searched | Outcome::Ignored | Outcome::Outside => {
            return Vec::new();
        }
    }
    form.open = FormOpen::Nothing;
    Vec::new()
}

/// The keys of a value being typed: a character or Backspace edits it,
/// Enter keeps it and moves to the next row, and Esc drops it. On the
/// name the value is the name, which opens on the name the font set has:
/// the first character typed replaces that name whole, Enter with
/// nothing typed keeps it, and a name [`Sets::refusal`] refuses, as the
/// last row, Copy and Rename refuse it, stays typed and offered again
/// while the message line says why. On a role the value is a font, which
/// fills the role unless it is empty.
fn typing(form: &mut Form, shared: &Shared, action: &Action) -> Vec<Command> {
    let editing = form.editing.is_some();
    let FormOpen::Typing { field, text } = &mut form.open else {
        return Vec::new();
    };
    match action.row {
        "enter.typing.new-frit" | "enter.typing" => {
            let typed = text.text().trim().to_owned();
            match *field {
                Field::Name if typed.is_empty() => {}
                Field::Name => {
                    if let Some(why) = (!editing)
                        .then(|| Sets::of(shared).refusal(&typed))
                        .flatten()
                    {
                        text.offer_again();
                        return say(why);
                    }
                    form.frit.name = typed;
                }
                _ if typed.is_empty() => {}
                f => {
                    let spelling = vtium_config_core::commands::source_spelling(&typed);
                    let face = super::set_read::face_of(shared, &spelling);
                    form.frit
                        .put(shared, f, Some(Pick::source(f, typed, &spelling, face)));
                }
            }
            form.open = FormOpen::Nothing;
            form.row = form.row.saturating_add(1).min(ROWS.saturating_sub(1));
        }
        "esc.typing" => form.open = FormOpen::Nothing,
        "backspace.typing" => text.erase(),
        "char.typing" | "q.typing" => {
            if let Some(ch) = pressed(action).and_then(|k| k.typed()) {
                text.put(ch);
            }
        }
        _ => {}
    }
    Vec::new()
}

/// The add row: the font set put into the document as one change, the
/// form closed and the font set highlighted in the list; or why not, on
/// the message line. A set needs a text font. A new set whose name
/// [`Sets::refusal`] refuses, such as one some font set has already,
/// opens the name line with the name offered, so the person types
/// another. An edited set replaces the old one under its
/// name through the code `vtium-config edit-frit` runs, which says the
/// same sentence, unless the form holds no change: then the form closes
/// and writes nothing.
fn add(tab: &mut Looks, shared: &Shared) -> Vec<Command> {
    let Some(form) = tab.form.as_ref() else {
        return Vec::new();
    };
    if let (Some(name), false) = (&form.editing, form.changed()) {
        let line = fontset::words::unchanged(name);
        tab.form = None;
        return say(line);
    }
    if form.frit.text.is_none() {
        return say(words::NEEDS_TEXT);
    }
    let name = form.editing.clone().unwrap_or_else(|| form.frit.name());
    let text = form.frit.text();
    let sets = Sets::of(shared);
    let made = match &form.editing {
        Some(_) => match sets.edit(&name, &text) {
            Ok(made) => made,
            Err(why) => return say(why),
        },
        None => {
            if let Some(why) = sets.refusal(&name) {
                if let Some(form) = tab.form.as_mut() {
                    form.row = Field::Name.row();
                    form.open = FormOpen::Typing {
                        field: Field::Name,
                        text: Typed::offer(name),
                    };
                }
                return say(why);
            }
            if let Some(why) = sets.unreadable(&name, &text) {
                return say(why);
            }
            let keep = Edit::FontSet {
                frit: name.clone(),
                edit: FontSetEdit::Keep(text),
            };
            // A set made on a look's card and the look's choice of that
            // set are one change, so Undo restores both together.
            let edit = if let Open::Card(c) = &mut tab.open {
                let console = vtium_config_core::using::console_head(shared);
                let Some((look, change)) = crate::list::look(shared.document().text(), &c.name)
                    .and_then(|look| {
                        let change = vtium_config_core::look::key_change(
                            &look,
                            "font-name",
                            Some(name.clone()),
                            console.as_deref(),
                        )?;
                        Some((look, change))
                    })
                else {
                    return say(vtium_config_core::look::words::no_such_look(&c.name));
                };
                c.follow_copy(shared, &look, true);
                Edit::All(vec![keep, change.edit])
            } else {
                keep
            };
            let change = Change::new(words::added(&name), edit);
            finish(tab, shared, &name);
            return vec![Command::Change(UiChange::Document(change))];
        }
    };
    finish(tab, shared, &name);
    // the message goes before the change, so a change the document
    // refuses replaces it with the reason
    vec![
        Command::Change(UiChange::Say(Message {
            line: made.said,
            more: None,
        })),
        Command::Change(UiChange::Document(made.change)),
    ]
}

/// Return to the open card or highlight the set in the list.
fn finish(tab: &mut Looks, shared: &Shared, name: &str) {
    tab.form = None;
    if matches!(tab.open, Open::Nothing) {
        tab.highlight.set(place_after_add(shared, name));
        tab.placed = Some(false);
    }
}

/// The place in the list the font set `name` takes once the document
/// adds it: after the looks and the section's line, among the font sets
/// in the order of their names.
pub(crate) fn place_after_add(shared: &Shared, name: &str) -> usize {
    let looks = list::items(shared)
        .iter()
        .filter(|i| matches!(i, list::Item::Look(_) | list::Item::Section))
        .count();
    let before = list::font_sets(shared)
        .iter()
        .filter(|n| n.as_str() < name)
        .count();
    // a set the document has already sits where it is
    let before = match list::font_sets(shared).iter().position(|n| n == name) {
        Some(at) => at,
        None => before,
    };
    looks.saturating_add(before)
}

/// The viewer `area` less a column at each side.
fn inset(area: Rect) -> Rect {
    Rect::new(
        area.x.saturating_add(1),
        area.y,
        area.width.saturating_sub(2),
        area.height,
    )
}

/// Only the fields and the final action take clicks or keyboard focus.
/// Keep their row numbers the same when a heading takes a line.
pub fn rows(area: Rect) -> Vec<(Rect, usize)> {
    let r = inset(area);
    let mut y = r.y.saturating_add(1 + u16::from(r.height > COMPACT_HEIGHT));
    let mut rows = Vec::with_capacity(ROWS);
    for i in 0..ROWS {
        if let Some(field) = Field::ALL.get(i)
            && (SECTIONS.iter().any(|(first, _)| first == field)
                || (*field == Field::Name && r.height > COMPACT_HEIGHT + 1))
        {
            y = y.saturating_add(1);
        }
        if y >= r.bottom() {
            break;
        }
        rows.push((Rect::new(r.x, y, r.width, 1), i));
        y = y.saturating_add(1);
    }
    rows
}

/// The column where a row's value starts.
fn value_x(area: Rect) -> u16 {
    inset(area)
        .x
        .saturating_add(INDENT.saturating_sub(1))
        .saturating_add(u16::try_from(LABEL).unwrap_or(0))
}

/// Where the list box of the row `row` goes, under the row's line, its
/// border a column before the value.
fn list_rect(list: &ListBox, c: &RoleChoices, row: usize, area: Rect) -> Rect {
    let y = rows(area)
        .iter()
        .find(|(_, i)| *i == row)
        .map_or(area.y, |(r, _)| r.y);
    list.place(c, area, y, value_x(area).saturating_sub(1))
}

/// Draws the form in `area`, the viewer, with the open list box over its
/// rows and the cursor in a value being typed.
pub fn draw(form: &Form, shared: &Shared, frame: &mut Frame<'_>, area: Rect, color: bool) {
    let buf = frame.buffer_mut();
    let r = inset(area);
    let title = match &form.editing {
        Some(name) => words::edit_title(name),
        None => words::FORM_TITLE.to_owned(),
    };
    let heading = Role::Heading.style(color).cell();
    let dim = Role::Dim.style(color).cell();
    let end = put(buf, r.x, r.y, &title, heading, r);
    let context = if let Some(name) = &form.editing {
        let (top, looks) = crate::resources::set_users(shared, name);
        Some(words::used_by_set(top, &looks))
    } else {
        form.for_look.as_deref().map(words::for_look)
    };
    if let Some(context) = context {
        let (x, y) = if r.height > COMPACT_HEIGHT {
            (r.x, r.y.saturating_add(1))
        } else {
            (end.saturating_add(2), r.y)
        };
        put(buf, x, y, &context, dim, r);
    }
    let fields = rows(area);
    for (field, label) in SECTIONS {
        let Some((rect, _)) = fields.get(field.row()) else {
            continue;
        };
        let y = rect.y.saturating_sub(1);
        put(buf, r.x, y, label, heading, r);
        if field == Field::Scripts {
            put(buf, value_x(area), y, words::ROW_ORDER, dim, r);
        } else if field == Field::Text && form.frit.text.as_ref().is_some_and(|p| p.proportional) {
            put(
                buf,
                value_x(area),
                y,
                words::PROPORTIONAL,
                Role::Warning.style(color).cell(),
                r,
            );
        }
    }
    let open = match &form.open {
        FormOpen::List {
            list,
            field,
            show_all,
        } => Some((
            list,
            role_choices(shared, *field, &form.frit, *show_all),
            *show_all,
        )),
        _ => None,
    };
    let mut cursor = None;
    for (mut rect, i) in fields {
        let lit = i == form.row && open.is_none();
        if i == form.row
            && let Some((_, c, all)) = &open
            && c.has_hidden
        {
            let hint = crate::words::visibility(*all);
            let x = rect
                .right()
                .saturating_sub(u16::try_from(hint.len()).unwrap_or_default());
            put(buf, x, rect.y, hint, heading, rect);
            rect.width = x.saturating_sub(rect.x).saturating_sub(1);
        }
        let cursor_here = draw_row(form, buf, rect, i, lit, color);
        cursor = cursor.or(cursor_here);
    }
    if let Some((list, c, _)) = open {
        list.draw(&c, buf, list_rect(list, &c, form.row, area), color);
    }
    if let Some(at) = cursor {
        frame.set_cursor_position(at);
    }
}

/// Draws the form's row `i` in `rect`, highlighted where `lit` says, and
/// returns where the cursor goes while its value is typed.
fn draw_row(
    form: &Form,
    buf: &mut Buffer,
    rect: Rect,
    i: usize,
    lit: bool,
    color: bool,
) -> Option<Position> {
    let base = if lit { Role::RowHighlight } else { Role::Row };
    let style = base.style(color).cell();
    put(
        buf,
        rect.x,
        rect.y,
        &" ".repeat(usize::from(rect.width)),
        style,
        rect,
    );
    let x = rect.x.saturating_add(INDENT.saturating_sub(1));
    let Some(field) = Field::ALL.get(i).copied() else {
        let add = if lit {
            Role::RowHighlight
        } else {
            Role::Heading
        };
        let label = if form.editing.is_some() {
            words::KEEP_EDIT
        } else {
            words::ADD
        };
        put(buf, x, rect.y, label, add.style(color).cell(), rect);
        return None;
    };
    let mut cursor = None;
    let value = match &form.open {
        FormOpen::Typing { text, .. } if i == form.row => {
            let text = text.text();
            let at = x
                .saturating_add(u16::try_from(LABEL).unwrap_or(0))
                .saturating_add(u16::try_from(canvas::cells(text)).unwrap_or(0));
            cursor = Some(Position::new(
                at.min(rect.right().saturating_sub(1)),
                rect.y,
            ));
            text.to_owned()
        }
        _ => form.frit.shown(field),
    };
    let label = field.label();
    let pad = LABEL.saturating_sub(canvas::cells(label));
    let text = format!("{label}{}{value}", " ".repeat(pad));
    put(buf, x, rect.y, &text, style, rect);
    cursor
}

/// Where each row of the form and the open list box's parts are drawn in
/// `area`.
pub fn places(
    form: &Form,
    shared: &Shared,
    area: Rect,
) -> (Vec<(Rect, usize)>, Option<list_box::Places>) {
    let list = match &form.open {
        FormOpen::List {
            list,
            field,
            show_all,
        } => {
            let c = role_choices(shared, *field, &form.frit, *show_all);
            Some(list.places(&c, list_rect(list, &c, form.row, area)))
        }
        _ => None,
    };
    (rows(area), list)
}

/// F1's text on the form: what a font set is and what each role holds,
/// and in a role's list the highlighted choice in full. Nothing while a
/// value is typed, where F1 does nothing.
pub fn full_text(form: &Form, shared: &Shared) -> Option<String> {
    let mut out = String::new();
    match &form.open {
        FormOpen::Typing { .. } => return None,
        FormOpen::List {
            list,
            field,
            show_all,
        } => {
            let c = role_choices(shared, *field, &form.frit, *show_all);
            if let Some(choice) = c.choices.get(list.highlight()) {
                out.push_str(words::THIS_CHOICE);
                out.push_str("\n  ");
                out.push_str(&choice.name);
                if !choice.note.is_empty() {
                    out.push_str("\n  ");
                    out.push_str(&choice.note);
                }
                if let Value::Pick(p) = &choice.value {
                    for line in &p.lines {
                        out.push_str("\n  ");
                        out.push_str(line);
                    }
                }
            }
        }
        FormOpen::Nothing => {
            if let Some(field) = form.field() {
                out.push_str(&format!("{}: {}", field.label(), form.frit.shown(field)));
            }
        }
    }
    if !out.is_empty() {
        out.push_str("\n\n");
    }
    out.push_str(&words::ABOUT_FONT_SETS.join("\n"));
    Some(out)
}
