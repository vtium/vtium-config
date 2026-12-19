//! A look's card: its name, font set, text font, size, color scheme and vtlook, one
//! line each, then the line More details, which opens the rest: the
//! pointer theme and the smallest character cell, and below them
//! the look's fonts by role, each with its mark. The font is the text
//! font of the look's font set, by its family's name, and Enter on it
//! opens the font picker ([`crate::picker`]). Beside the list the card is
//! a summary of the highlighted look; Enter opens it over the viewer to
//! edit it.
//!
//! A built-in look's card shows the fonts vtium compiles in for it where
//! no section names one, and keeps its name. A change to a built-in look
//! writes the `[look NAME]` section that adjusts it, adding the section
//! where the document has none.
//!
//! Each line with choices opens them in the list box under itself. Left
//! and Right step the line to the choice before or after, and Enter or a
//! click keeps a pick from the list box. Either is one change to the look,
//! which the shell's one change function makes and Undo takes back. The
//! first choice of each line leaves the look's own key unset, so the look
//! takes vtium.conf's value. A look with no `vtlook` line draws the
//! vtlook vtium.conf's top level sets, and No filter where it sets none,
//! so No filter writes `vtlook = default` only where the top level sets
//! another. A value the look sets that the choices lack joins them, so
//! stepping from it never drops the look's key. The smallest cell's line
//! steps through the usual cells, and Enter lets the person type `any` or
//! a size such as `8x16`.
//!
//! References:
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "The screens", a look's card: the name, the font set, its text font, size, colors, effect and who uses the look, with the pointer theme and minimum cell behind More.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 20: enough to decide, details on request.
//! - ADR-1205 D6: a look is assembled by role, and picks its effects through its vtlook and one active pointer theme.
//! - ADR-1205 D7: a look offers the sizes its fonts supply.
//! - ADR-1205 D10: a look picks its own color scheme, a built-in one or an active scheme file.
//! - ADR-1304 D5: the look's vtlook wins, then the top level's, then the built-in one, which `vtlook = default` names.
//! - ADR-1403 D11, "The list box": a line's choices open under it, and a kept pick is one change.
//! - ADR-1204 D16: a built-in look's chain, its protected name, and a section that adjusts it.
//! - ADR-1304 D7: `min-cell`, the cell a look's font needs, which the card edits.

use std::borrow::Cow;

use vtium_config_core::commands::value_text;
use vtium_config_core::document::{Change, ConfEdit, Edit};
use vtium_config_core::found::Resource;
use vtium_config_core::found::effects::From;
use vtium_config_core::ui::{Change as UiChange, Command, Shared};
use vtium_config_widgets::tab::Choices;
use vtium_settings::keys::Default as KeyDefault;
use vtium_settings::looks::{BuiltinLook, MinCell, TextFont};

use crate::list::{self, Look};
use crate::{sizes, words};

/// The card's lines, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    /// The display groups that use the look. Enter makes the look the
    /// console's look, in the draft.
    UsedBy,
    Name,
    /// The look's font, by its family's name, which the font picker sets.
    Font,
    Size,
    Palette,
    Vtlook,
    /// The line that opens and closes the lines after it.
    More,
    FontSet,
    Pointer,
    MinCell,
}

impl Line {
    /// Every line, in the card's order: those the card always shows,
    /// then [`Line::More`], then those it shows once More details is open.
    pub const ALL: [Line; 10] = [
        Line::UsedBy,
        Line::Name,
        Line::FontSet,
        Line::Font,
        Line::Size,
        Line::Palette,
        Line::Vtlook,
        Line::More,
        Line::Pointer,
        Line::MinCell,
    ];

    /// The lines the card shows, with More details open where `more` is
    /// set.
    pub fn shown(more: bool) -> &'static [Line] {
        let end = if more {
            Line::ALL.len()
        } else {
            Line::MORE_AT.saturating_add(1)
        };
        Line::ALL.get(..end).unwrap_or(&Line::ALL)
    }

    /// The place of [`Line::More`] among [`Line::ALL`].
    const MORE_AT: usize = 7;

    /// The place of [`Line::Name`] among [`Line::ALL`], where a card opens.
    pub const NAME_AT: usize = 1;

    /// The look's key the line sets, for a line with choices.
    pub fn key(self) -> Option<&'static str> {
        match self {
            Line::FontSet => Some("font-name"),
            Line::Size => Some("font-size"),
            Line::Palette => Some("palette"),
            Line::Vtlook => Some("vtlook"),
            Line::Pointer => Some("pointer-theme"),
            Line::MinCell => Some(vtium_settings::keys::MIN_CELL.name),
            Line::UsedBy | Line::Name | Line::Font | Line::More => None,
        }
    }

    /// The line's label on the card.
    pub fn label(self) -> &'static str {
        match self {
            Line::UsedBy => words::USED_BY,
            Line::Name => words::LINE_NAME,
            Line::Font => words::LINE_FONT,
            Line::Size => words::LINE_SIZE,
            Line::Palette => words::LINE_PALETTE,
            Line::Vtlook => words::LINE_VTLOOK,
            Line::More => words::MORE_DETAILS,
            Line::FontSet => words::LINE_FONT_SET,
            Line::Pointer => words::LINE_POINTER,
            Line::MinCell => words::LINE_MIN_CELL,
        }
    }
}

/// One choice of a line: what the list box shows, and the look's value it
/// writes, `None` to leave the key unset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub text: String,
    pub value: Option<String>,
}

impl Choice {
    fn new(text: impl Into<String>, value: Option<String>) -> Choice {
        Choice {
            text: text.into(),
            value,
        }
    }
}

/// A line's choices, which the list box under the line shows, with the
/// look's own among them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineChoices {
    pub line: Line,
    pub choices: Vec<Choice>,
    pub current: Option<usize>,
}

impl Choices<Option<String>> for LineChoices {
    fn count(&self) -> usize {
        self.choices.len()
    }

    fn text(&self, choice: usize) -> Cow<'_, str> {
        self.choices
            .get(choice)
            .map_or(Cow::Borrowed(""), |c| Cow::Borrowed(c.text.as_str()))
    }

    fn current(&self) -> Option<usize> {
        self.current
    }

    fn keep(&self, choice: usize) -> Option<String> {
        self.choices.get(choice).and_then(|c| c.value.clone())
    }
}

/// vtium.conf's top-level value of `key`: what the document sets, else
/// the key's default, or `None` for a key whose default is to be unset.
pub fn top(shared: &Shared, key: &str) -> Option<String> {
    let k = vtium_settings::keys::find(key)?;
    let (value, set) = value_text(k, Some(shared.document().text()));
    (set || k.default != KeyDefault::Unset).then_some(value)
}

/// The vtlook vtium.conf's top level sets, where it names one other than
/// the built-in one, which every look with no `vtlook` line draws.
fn top_vtlook(shared: &Shared) -> Option<String> {
    vtium_settings::setting(shared.document().text(), "vtlook")
        .filter(|v| v != vtium_settings::vtlook::DEFAULT && !v.is_empty())
}

/// A look names its own set, follows the top level, or uses a compiled
/// stack. A look of the person's own inherits default's chain unless
/// the top level gives it a font.
pub(super) fn compiled_look(shared: &Shared, look: &Look) -> Option<BuiltinLook> {
    if look.font_set.is_some() {
        return None;
    }
    let b = look.builtin.unwrap_or(BuiltinLook::Default);
    (b != BuiltinLook::Default
        || vtium_settings::setting(shared.document().text(), "font-name").is_none())
    .then_some(b)
}

/// The name the card shows for the font set the look draws.
pub fn font_set(shared: &Shared, look: &Look) -> Option<String> {
    if let Some(b) = compiled_look(shared, look) {
        return vtium_config_core::look::first_font(b);
    }
    look.font_set
        .clone()
        .or_else(|| vtium_settings::setting(shared.document().text(), "font-name"))
}

/// The chain shown for a look that draws its compiled fonts.
fn compiled(shared: &Shared, look: &Look) -> Option<String> {
    let b = compiled_look(shared, look)?;
    // the built-in font ends every chain, so the line names it only where
    // it is the look's one font
    let chain = vtium_config_core::look::chain(b);
    let fonts: Vec<String> = chain
        .iter()
        .filter(|l| l.font != TextFont::Builtin || chain.len() == 1)
        .map(|l| vtium_config_core::look::font_name(l.font))
        .collect();
    Some(words::chain_shown(&fonts.join(words::CHAIN_THEN)))
}

/// The cell a built-in look's first font needs where no section sets
/// one, as the line shows it.
fn compiled_cell(look: &Look) -> Option<String> {
    let b = look.builtin.filter(|_| look.min_cell.is_none())?;
    let cell = vtium_config_core::look::chain(b)
        .first()
        .map_or(MinCell::Any, |l| l.min_cell);
    Some(words::cell_built_in(&cell.to_string()))
}

/// A size as the card shows it: automatic for 0, else in points.
pub fn size_name(value: &str) -> String {
    match value.parse::<u32>() {
        Ok(0) => words::AUTOMATIC.to_owned(),
        Ok(n) => words::points(n),
        Err(_) => value.to_owned(),
    }
}

/// Whether `r` is active once the document's own changes count.
pub fn active(shared: &Shared, r: &Resource) -> bool {
    r.active(&shared.document().content().active)
}

/// The look's value of `line`'s key, `None` where it leaves the key to
/// vtium.conf. Where the top level sets no vtlook, a look that names the
/// built-in one draws what a look that names none draws, so it is `None`
/// too.
pub fn value(shared: &Shared, look: &Look, line: Line) -> Option<String> {
    match line {
        Line::FontSet => look.font_set.clone(),
        Line::Size => look.size.clone(),
        Line::Palette => look.palette.clone(),
        Line::Vtlook => look
            .vtlook
            .clone()
            .filter(|v| v != vtium_settings::vtlook::DEFAULT || top_vtlook(shared).is_some()),
        Line::Pointer => look.pointer.clone(),
        Line::MinCell => look.min_cell.clone(),
        Line::UsedBy | Line::Name | Line::Font | Line::More => None,
    }
}

/// The choices of `line` for `look`, in the list box's order, with the
/// look's own value among them.
pub fn choices(shared: &Shared, look: &Look, line: Line) -> LineChoices {
    let mut out = match line {
        Line::UsedBy | Line::Name | Line::Font | Line::More => Vec::new(),
        Line::FontSet => font_set_choices(shared, look),
        Line::Size => size_choices(shared, look),
        Line::Palette => palette_choices(shared),
        Line::Vtlook => vtlook_choices(shared),
        Line::Pointer => pointer_choices(shared),
        Line::MinCell => cell_choices(look),
    };
    let now = value(shared, look, line);
    let mut current = out.iter().position(|c| c.value == now);
    if current.is_none()
        && line.key().is_some()
        && let Some(own) = &now
    {
        current = Some(out.len());
        let shown = match line {
            Line::Size => size_name(own),
            Line::Pointer => pointer_value_name(own),
            _ => own.clone(),
        };
        out.push(Choice::new(words::own_choice(&shown), now.clone()));
    }
    LineChoices {
        line,
        choices: out,
        current,
    }
}

/// The font sets a look can name: vtium.conf's first, or the fonts a
/// built-in look compiles in, which leaves the look's own unset, then each
/// font set the document sees that reads, which leaves out one the
/// document removes, then the fonts built into vtium.
fn font_set_choices(shared: &Shared, look: &Look) -> Vec<Choice> {
    let unset = Look {
        font_set: None,
        ..look.clone()
    };
    // Searching for a font set must reach the named set. The inherited
    // choice follows the chain even if a different face draws tomorrow.
    let first = if compiled_look(shared, &unset).is_some() {
        words::BUILT_IN.to_owned()
    } else {
        let top = vtium_settings::setting(shared.document().text(), "font-name");
        words::from_conf(top.as_deref().unwrap_or(words::NONE))
    };
    let mut out = vec![Choice::new(first, None)];
    out.extend(
        list::font_sets(shared)
            .into_iter()
            .filter(|n| matches!(sizes::font_set(shared, n), Some(Ok(_))))
            .map(|n| Choice::new(n.clone(), Some(n))),
    );
    out.extend(
        vtium_font_helper::frit::RESERVED
            .iter()
            .map(|n| Choice::new(words::built_in_font(n), Some((*n).to_owned()))),
    );
    out
}

/// The usual smallest cells a look's font may draw in, after `any`.
const CELLS: [&str; 5] = ["8x16", "9x18", "10x20", "12x24", "16x32"];

/// The smallest cells a look can state: `any`, or for a built-in look
/// the cell vtium compiles in, which leaves the look's own unset, then
/// the usual cells.
fn cell_choices(look: &Look) -> Vec<Choice> {
    let unset = Look {
        min_cell: None,
        ..look.clone()
    };
    let first = compiled_cell(&unset).unwrap_or_else(|| words::CELL_ANY.to_owned());
    std::iter::once(Choice::new(first, None))
        .chain(CELLS.iter().map(|c| Choice::new(*c, Some((*c).to_owned()))))
        .collect()
}

/// The value of `min-cell` that the typed text `typed` gives: `Ok(None)`
/// for `any` or nothing, which leaves the key unset, `Ok(Some)` for a size
/// such as `8x16`, or why the text is not a cell.
pub fn typed_cell(typed: &str) -> Result<Option<String>, String> {
    let text = typed.trim();
    if text.is_empty() || text == words::CELL_ANY {
        return Ok(None);
    }
    match MinCell::parse(text) {
        Some(cell) => Ok(Some(cell.to_string())),
        None => Err(words::not_a_cell(text)),
    }
}

/// The sizes a look can take: vtium.conf's first, automatic, then the
/// sizes the look's text font supplies. A size whose character cell the
/// font's file gives, a bitmap font's strike, names that cell beside it,
/// and the grid the cell gives on the first display where one is
/// connected, so the person compares the sizes before picking one. The
/// cells stand in a column of their own after the sizes. Where the cell
/// is smaller than the one the look's font needs ([`font_needs`]), vtium
/// draws that size in the next font of the look's chain, so the line says
/// another font draws it and gives no grid.
///
/// References:
/// - The UI spec's gaps.md, looks 5: the size list shows each size's cell and grid beside it.
/// - ADR-1304 D7: a cell smaller than `min-cell` moves the look to its next font.
fn size_choices(shared: &Shared, look: &Look) -> Vec<Choice> {
    let top = top(shared, "font-size").unwrap_or_default();
    let mut out = vec![
        Choice::new(words::from_conf(&size_name(&top)), None),
        Choice::new(words::AUTOMATIC, Some("0".to_owned())),
    ];
    let supplied = sizes::supplied(
        shared,
        font_set(shared, look).as_deref(),
        sizes::dpi(shared, &look.name),
    );
    let needs = font_needs(shared, look);
    let points = supplied.points();
    let wide = points
        .iter()
        .map(|n| words::points(*n).chars().count())
        .max()
        .unwrap_or(0);
    out.extend(points.into_iter().map(|n| {
        let size = words::points(n);
        let text = match (supplied.cell(n), needs) {
            (Some(cell), MinCell::At { width, height }) if !needs.met_by(cell.0, cell.1) => {
                words::size_under_min_cell(&format!("{size:<wide$}"), cell, (width, height))
            }
            (Some(cell), _) => {
                let grid = shared
                    .machine
                    .display
                    .and_then(|(w, h)| Some((w.checked_div(cell.0)?, h.checked_div(cell.1)?)));
                let padded = format!("{size:<wide$}");
                words::size_with_cell(&padded, cell, grid)
            }
            (None, _) => size,
        };
        Choice::new(text, Some(n.to_string()))
    }));
    out
}

/// The smallest character cell the look's first font needs, which vtium
/// judges each size's cell against: the look's own `min-cell`, else the
/// cell a built-in look's first font needs where the look draws its own
/// chain, and `any` where the look draws a font that vtium.conf or its
/// section names, as vtium judges that font against no cell. A `min-cell`
/// that does not read drops the look's section, so it needs no cell.
///
/// References:
/// - ADR-1304 D7: `min-cell`, and the next font where a cell is smaller.
/// - ADR-1204 D16: a built-in look's chain, and the font a person chose
///   before it.
fn font_needs(shared: &Shared, look: &Look) -> MinCell {
    if let Some(own) = &look.min_cell {
        return MinCell::parse(own).unwrap_or_default();
    }
    compiled_look(shared, look)
        .and_then(|b| vtium_config_core::look::chain(b).first())
        .map_or(MinCell::Any, |l| l.min_cell)
}

/// The color schemes a look can name: vtium.conf's first, then the
/// built-in ones, then `custom`, whose colors are vtium.conf's
/// `palette-*` keys, then each active scheme file by the name a look gives
/// it, then each scheme of the person's own that only the document adds
/// and activates. A packaged file that the administrator's hides, a file
/// that takes a built-in scheme's name, a name a look cannot name and a
/// scheme the document removes are left out.
///
/// References:
/// - ADR-1205 D10, "How a look picks a palette": a look names a built-in
///   palette, `custom`, or an active palette file.
fn palette_choices(shared: &Shared) -> Vec<Choice> {
    let top = top(shared, "palette").unwrap_or_default();
    let palettes = &shared.found.palettes;
    let mut out = vec![Choice::new(words::from_conf(&top), None)];
    out.extend(
        palettes
            .built_in
            .iter()
            .chain([&vtium_settings::palette::CUSTOM])
            .map(|n| Choice::new(*n, Some((*n).to_owned()))),
    );
    for f in &palettes.files {
        let nameable =
            vtium_settings::palette::named(&f.name) && !vtium_settings::palette::built_in(&f.name);
        if nameable
            && !f.resource.hidden
            && active(shared, &f.resource)
            && !crate::schemes::removed(shared, &f.name)
        {
            out.push(Choice::new(f.name.clone(), Some(f.name.clone())));
        }
    }
    for name in crate::schemes::added(shared) {
        let s = crate::list::Scheme::Added(name.clone());
        if crate::schemes::active(shared, &s) {
            out.push(Choice::new(name.clone(), Some(name)));
        }
    }
    out
}

/// The vtlooks a look can name, in the Effects tab's order: vtium.conf's
/// first where the top level sets one, then No filter, the presets and
/// the administrator's. A vtlook that does not read says so, and can
/// still be picked.
fn vtlook_choices(shared: &Shared) -> Vec<Choice> {
    let top = top_vtlook(shared);
    let mut out = Vec::new();
    if let Some(name) = &top {
        out.push(Choice::new(words::from_conf(name), None));
    }
    for v in shared.found.effects.vtlooks.iter().filter(|v| !v.hidden) {
        let text = match (&v.from, &v.reads) {
            (From::BuiltIn, _) => words::NO_FILTER.to_owned(),
            (_, Err(_)) => words::does_not_read(&v.name),
            (_, Ok(())) => v.name.clone(),
        };
        let value = match v.from {
            From::BuiltIn => top
                .as_ref()
                .map(|_| vtium_settings::vtlook::DEFAULT.to_owned()),
            _ => Some(v.name.clone()),
        };
        out.push(Choice::new(text, value));
    }
    out
}

/// The pointer themes a look can name: vtium.conf's first, which leaves
/// the look's own unset, then each active theme.
fn pointer_choices(shared: &Shared) -> Vec<Choice> {
    let top = top(shared, "pointer-theme");
    let shown = top
        .as_deref()
        .map_or_else(|| words::POINTER_OWN.to_owned(), pointer_value_name);
    let mut out = vec![Choice::new(words::from_conf(&shown), None)];
    out.extend(
        shared
            .found
            .pointers
            .iter()
            .filter(|r| !r.hidden && r.trust.is_ok() && active(shared, r))
            .map(|r| {
                Choice::new(
                    list::pointer_name(&r.name()),
                    Some(r.path.to_string_lossy().into_owned()),
                )
            }),
    );
    out
}

/// A `pointer-theme` value by the name its theme's list row has.
fn pointer_value_name(value: &str) -> String {
    let file = std::path::Path::new(value)
        .file_name()
        .map_or_else(|| value.to_owned(), |n| n.to_string_lossy().into_owned());
    list::pointer_name(&file)
}

/// The look's font as a person names it: the family of its font set's
/// text font, the first source the set names, as the fonts found name
/// it. A built-in look that draws its own chain names the chain, a font
/// built into vtium is named so, and a font set that names no source, or
/// that the document does not hold, is named by the set's own name.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "Font names": a set that vtium-config makes names the font by the family's full name.
pub fn font_name(shared: &Shared, look: &Look) -> String {
    if let Some(chain) = compiled(shared, look) {
        return chain;
    }
    let Some(set) = font_set(shared, look) else {
        return words::from_conf(words::NONE);
    };
    if vtium_font_helper::frit::RESERVED.contains(&set.as_str()) {
        return words::built_in_font(&set);
    }
    let first = sizes::font_set_text(shared, &set).and_then(|text| {
        vtium_config_core::fontpick::set::sources(&String::from_utf8_lossy(text))
            .into_iter()
            .next()
    });
    first
        .and_then(|spelling| family_of(shared, &spelling))
        .unwrap_or(set)
}

/// The family the source spelled `spelling` draws: the family a `font:`
/// source or a kbd console font names, and a font file's first family as
/// the font helper described it, else its file's name less its
/// extensions and a `-Regular`.
fn family_of(shared: &Shared, spelling: &str) -> Option<String> {
    let (kind, rest) = spelling.split_once(':')?;
    match kind {
        "font" | "kbd" => Some(rest.to_owned()),
        "file" | "bdf" | "hex" | "outline" => {
            let path = std::path::Path::new(rest);
            let described = shared
                .found
                .fonts
                .file(path)
                .and_then(|f| f.faces().first().map(|face| face.family.clone()))
                .filter(|f| !f.is_empty());
            described.or_else(|| {
                let name = path.file_name()?.to_str()?;
                let stem = name.split('.').next().unwrap_or(name);
                let stem = stem.strip_suffix("-Regular").unwrap_or(stem); // not on screen: a font file's style in its name
                (!stem.is_empty()).then(|| stem.to_owned())
            })
        }
        _ => None,
    }
}

/// What `line` shows for `look`: its value, or vtium.conf's where the
/// look leaves the key unset.
pub fn shown(shared: &Shared, look: &Look, line: Line) -> String {
    match line {
        Line::UsedBy => words::display_groups(&list::users(shared.document().text(), &look.name)),
        Line::Name => look.name.clone(),
        Line::Font => font_name(shared, look),
        Line::More => String::new(),
        Line::FontSet => match (&look.font_set, compiled(shared, look)) {
            (Some(name), _) => name.clone(),
            (None, Some(_)) => words::BUILT_IN.to_owned(),
            (None, None) => words::from_conf(
                vtium_settings::setting(shared.document().text(), "font-name")
                    .as_deref()
                    .unwrap_or(words::NONE),
            ),
        },
        Line::MinCell => match (&look.min_cell, compiled_cell(look)) {
            (Some(own), _) => own.clone(),
            (None, Some(built_in)) => built_in,
            (None, None) => words::CELL_ANY.to_owned(),
        },
        Line::Size => look.size.as_deref().map_or_else(
            || words::from_conf(&size_name(&top(shared, "font-size").unwrap_or_default())),
            size_name,
        ),
        Line::Palette => look
            .palette
            .clone()
            .unwrap_or_else(|| words::from_conf(&top(shared, "palette").unwrap_or_default())),
        Line::Vtlook => match value(shared, look, line) {
            Some(name) if name == vtium_settings::vtlook::DEFAULT => words::NO_FILTER.to_owned(),
            Some(name) => name,
            None => top_vtlook(shared).map_or_else(
                || words::NO_FILTER.to_owned(),
                |name| words::from_conf(&name),
            ),
        },
        Line::Pointer => match &look.pointer {
            Some(own) => pointer_value_name(own),
            None => words::from_conf(
                &top(shared, "pointer-theme")
                    .as_deref()
                    .map_or_else(|| words::POINTER_OWN.to_owned(), pointer_value_name),
            ),
        },
    }
}

/// The key the line Used by offers after its value, where the console
/// draws another look than `look`: Enter makes `look` the console's look.
///
/// References:
/// - The steering session's call on the hands-on walk of 2026-12-17, finding W1b: the card offers a plain action that makes the look the console's look in the draft, beside Use.
pub fn used_by_key(shared: &Shared, look: &Look) -> Option<&'static str> {
    (list::console_look(shared).as_deref() != Some(look.name.as_str()))
        .then_some(words::MAKE_CONSOLE_S)
}

/// What the card's title row says of Use after the look's name: `[u]`
/// tries the look now where vtium can draw the trial, and in a terminal
/// that is no vtium console, that trying needs one.
///
/// References:
/// - The steering session's call on the hands-on walk of 2026-12-17, finding W1b: Use stays "try it now" and is offered only where vtium can draw it; elsewhere the card says in one line that trying needs vtium's console.
pub fn try_line(shared: &Shared) -> &'static str {
    match shared.console.live {
        live if vtium_config_core::using::words::off(live).is_none() => words::TRY_NOW,
        vtium_config_core::ui::Live::NotVtium => words::TRY_NEEDS_CONSOLE,
        _ => "",
    }
}

/// Enter on the line Used by: the change that makes `look` the look of
/// the console's display group, in the draft, which Save installs; or why
/// not, on the message line: the console's display group already uses it,
/// or no display group is known to be the console's.
pub fn make_console_s(shared: &Shared, look: &Look) -> Vec<Command> {
    let Some(head) = vtium_config_core::using::console_head(shared) else {
        return crate::forms::say(words::NO_CONSOLE_GROUP);
    };
    match vtium_config_core::using::change(shared.document().text(), &look.name, &head) {
        Some(change) => crate::forms::made(vtium_config_core::document::Made {
            change,
            said: words::made_console_s(&look.name, &head),
        }),
        None => crate::forms::say(words::console_s_already(&look.name)),
    }
}

/// The change that sets `line`'s key of `look` to `value`, or unsets it
/// with `None`, through vtium-config-core's
/// [`vtium_config_core::look::key_change`], which `look set --unset`
/// runs too. A change to the built-in look the console draws gives the
/// console's display group the copy it goes into.
pub fn pick(shared: &Shared, look: &Look, line: Line, value: Option<String>) -> Vec<Command> {
    let console = vtium_config_core::using::console_head(shared);
    line.key()
        .and_then(|key| vtium_config_core::look::key_change(look, key, value, console.as_deref()))
        .map(|change| vec![Command::Change(UiChange::Document(change))])
        .unwrap_or_default()
}

/// The copy of the person's own that a change to the built-in look
/// `look` goes into ([`vtium_config_core::look::copy_for`]), which the
/// card then shows; `None` for a look the person wrote.
pub fn copy_of(shared: &Shared, look: &Look) -> Option<String> {
    let document = shared.document();
    vtium_config_core::look::copy_for(
        document.text(),
        document.content().base.text.as_deref(),
        &look.name,
        None,
    )
    .ok()
    .flatten()
    .map(|c| c.name)
}

/// Left or Right on `line`: the change that steps it `by` one choice, or
/// nothing at either end or on a line with no choices.
pub fn step(shared: &Shared, look: &Look, line: Line, by: isize) -> Vec<Command> {
    let c = choices(shared, look, line);
    let Some(last) = c.choices.len().checked_sub(1) else {
        return Vec::new();
    };
    let to = match c.current {
        Some(at) => at.saturating_add_signed(by).min(last),
        None => 0,
    };
    if Some(to) == c.current {
        return Vec::new();
    }
    pick(shared, look, line, c.keep(to))
}

/// The change that renames the look `old` to the typed `text`, with every
/// terminal that draws it, or why the document refuses the name. A name
/// left as it was makes no change. A built-in look's name is refused,
/// since a section of that name would adjust the built-in look, and so is
/// a name another look has.
pub fn rename(shared: &Shared, old: &str, text: &str) -> Result<Vec<Command>, String> {
    let new = text.trim();
    if new == old {
        return Ok(Vec::new());
    }
    if list::builtin(new).is_some() {
        return Err(words::name_is_built_in(new));
    }
    if vtium_config_core::names::another_look_has(shared.document().text(), old, new) {
        return Err(words::another_look_has(new, old));
    }
    let edit = Edit::Conf(vec![ConfEdit::LookRename {
        name: old.to_owned(),
        new: new.to_owned(),
    }]);
    let document = shared.document();
    document
        .content()
        .edited(&edit, document.installed())
        .map(|_| {
            vec![Command::Change(UiChange::Document(Change::new(
                words::renamed(old, new),
                edit,
            )))]
        })
}
