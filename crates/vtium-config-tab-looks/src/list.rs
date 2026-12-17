//! The Looks tab's list: the looks, then the font sets, the color
//! schemes and the pointer themes, each group under its heading, and the
//! pane at the left that draws them.
//!
//! The looks are vtium's three built-in looks, `default`, `vt-console`
//! and `builtin`, then the `[look NAME]` sections of the open
//! configuration. A built-in look's row says that it is built in, and a
//! section with a built-in look's name shows as that look adjusted, not as
//! a look of its own, because such a section only sets keys on top of the
//! built-in look. Each look's row carries the mark `· 2 fonts not active`
//! where its fonts are not all active, so the gap shows before the console
//! draws without them, and a mark where its font set names a CJK layer
//! with no `unifont` layer after it. The font sets are the installed ones
//! and those the document adds; one the document removes keeps its row
//! with the word that says so. The color schemes are the built-in ones,
//! then the scheme files found, then the schemes of the person's own that
//! only the document adds, and each one the document adds, changes or
//! removes says so in its row. The pointer themes are those found. Every
//! item is read from the document and from the resources found when
//! vtium-config started, so moving through the list reads no folder.
//!
//! References:
//! - ADR-1403 D4: a look is a `[look NAME]` section, which a terminal names with `look =`.
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet: the list in four groups at the left.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated": a look's own mark in its row.
//! - ADR-1204 D16: the built-in looks listed first, a section of their name adjusting them, and the mark of a partial layer stack.

use std::collections::BTreeSet;

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use vtium_config_core::ui::Shared;
use vtium_config_widgets::canvas;
use vtium_config_widgets::roles::Role;
use vtium_config_widgets::search::Search;

use vtium_settings::looks::BuiltinLook;

use crate::draw::put;
use crate::words;

/// One look: a built-in look, with the keys of the section that adjusts
/// it where the document has one, or a look of the document. Each key its
/// card shows is `None` where the look leaves the key to vtium.conf's top
/// level, or for a built-in look to what vtium compiles in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Look {
    pub name: String,
    /// The built-in look of this name, `None` for a look the person wrote.
    pub builtin: Option<BuiltinLook>,
    /// Whether the document has a `[look NAME]` section for the look: for
    /// a built-in look, whether a section adjusts it.
    pub section: bool,
    pub font_set: Option<String>,
    pub size: Option<String>,
    pub palette: Option<String>,
    pub vtlook: Option<String>,
    /// The look's own `pointer-theme`: the SVG file or cursor theme folder
    /// whose pictures its pointer takes.
    pub pointer: Option<String>,
    /// The look's own `min-cell`: the smallest character cell its font may
    /// draw in, `any` where it is `None`.
    pub min_cell: Option<String>,
}

/// The looks of vtium.conf's text `text`: the built-in looks in their
/// order, each with the keys of the section that adjusts it, then the
/// document's other looks in the file's order. A text whose sections do
/// not read has the built-in looks alone.
pub fn looks(text: &str) -> Vec<Look> {
    let written: Vec<Look> = vtium_settings::sections(text.as_bytes())
        .map(|reading| reading.parsed.config.looks)
        .unwrap_or_default()
        .into_iter()
        .map(|l| {
            let value = |key: &str| {
                l.settings
                    .iter()
                    .rev()
                    .find(|s| s.key.name == key)
                    .map(|s| s.value.clone())
            };
            Look {
                builtin: BuiltinLook::named(&l.name),
                section: true,
                font_set: value("font-name"),
                size: value("font-size"),
                palette: value("palette"),
                vtlook: l.vtlook.clone(),
                pointer: value("pointer-theme"),
                min_cell: value(vtium_settings::keys::MIN_CELL.name),
                name: l.name,
            }
        })
        .collect();
    let built_in = BuiltinLook::ALL.into_iter().map(|b| {
        written
            .iter()
            .find(|l| l.builtin == Some(b))
            .cloned()
            .unwrap_or_else(|| Look {
                name: b.name().to_owned(),
                builtin: Some(b),
                ..Look::default()
            })
    });
    let own: Vec<Look> = written
        .iter()
        .filter(|l| l.builtin.is_none())
        .cloned()
        .collect();
    built_in.chain(own).collect()
}

/// The built-in look named `name`, `None` for a look the person wrote.
pub fn builtin(name: &str) -> Option<BuiltinLook> {
    BuiltinLook::named(name)
}

/// The look named `name` in `text`.
pub fn look(text: &str, name: &str) -> Option<Look> {
    looks(text).into_iter().find(|l| l.name == name)
}

/// The terminals of `text` that draw the look `name`: those whose
/// `look =` names it, and for `default` those that name none or name a
/// look the document has no section for. A text that runs vtium's
/// built-in terminal has its terminal `console`, which draws `default`.
pub fn users(text: &str, name: &str) -> Vec<String> {
    let config = vtium_settings::sections(text.as_bytes())
        .map_or_else(vtium_settings::Config::builtin, |r| r.parsed.config);
    vtium_config_core::ops::heads_run(text)
        .into_iter()
        .filter(|h| match config.drawn(h) {
            vtium_settings::Drawn::Builtin { look, .. } => look.name() == name,
            vtium_settings::Drawn::Written(l) => l.name == name,
        })
        .map(|h| h.name)
        .collect()
}

/// The layers the font set `name` names with its `layer=` lines, in its
/// order, as the document holds the set.
pub fn stack(shared: &Shared, name: &str) -> Vec<String> {
    let Some(text) = crate::sizes::font_set_text(shared, name) else {
        return Vec::new();
    };
    String::from_utf8_lossy(text)
        .lines()
        .filter_map(|line| {
            let (key, value) = line.split_once('=')?;
            (key.trim() == "layer").then(|| value.trim().to_owned())
        })
        .collect()
}

/// The CJK layers of the font set that the look `look` draws with that no
/// `unifont` layer follows, so the look draws Han, kana and Hangul as
/// hollow boxes wherever those layers cannot. A built-in look's stack is
/// always complete, so it has none.
pub fn partial(shared: &Shared, look: &Look) -> Vec<String> {
    if look.builtin.is_some() {
        return Vec::new();
    }
    let Some(set) = crate::card::font_set(shared, look) else {
        return Vec::new();
    };
    let layers = stack(shared, &set);
    vtium_settings::looks::partial_stack(&layers)
        .into_iter()
        .map(str::to_owned)
        .collect()
}

/// The words beside a look in the list: that it is built in, and whether
/// a section adjusts it; the mark of a partial stack; and `fonts`, the
/// mark of its fonts that are not all active.
pub fn look_mark(shared: &Shared, look: &Look, fonts: Option<String>) -> Option<String> {
    let mut parts = Vec::new();
    match (look.builtin, look.section) {
        (Some(_), false) => parts.push(words::BUILT_IN.to_owned()),
        (Some(_), true) => parts.push(words::BUILT_IN_ADJUSTED.to_owned()),
        (None, _) => {}
    }
    let partial = partial(shared, look);
    if !partial.is_empty() {
        parts.push(words::partial_mark(&partial));
    }
    parts.extend(fonts);
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// A color scheme of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scheme {
    /// A scheme built into vtium, by its name.
    BuiltIn(&'static str),
    /// A scheme file, by its place among the files found.
    File(usize),
    /// A scheme of the person's own that only the document adds, by its
    /// name, which Save installs.
    Added(String),
}

/// One item of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    /// A look, built in or of the document, by its name.
    Look(String),
    /// A font set, by its name.
    FontSet(String),
    /// A color scheme.
    Scheme(Scheme),
    /// A pointer theme, by its place among the themes found.
    Pointer(usize),
}

/// The four groups of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Looks,
    FontSets,
    Schemes,
    Pointers,
}

impl Item {
    /// The group the item stands in.
    pub fn group(&self) -> Group {
        match self {
            Item::Look(_) => Group::Looks,
            Item::FontSet(_) => Group::FontSets,
            Item::Scheme(_) => Group::Schemes,
            Item::Pointer(_) => Group::Pointers,
        }
    }

    /// Whether the item is a color scheme or a pointer theme, the items
    /// Space activates, which put the list in the node `looks-resources`.
    pub fn is_resource(&self) -> bool {
        matches!(self.group(), Group::Schemes | Group::Pointers)
    }

    /// The item's name as its row and the search show it.
    pub fn name(&self, shared: &Shared) -> String {
        match self {
            Item::Look(name) | Item::FontSet(name) | Item::Scheme(Scheme::Added(name)) => {
                name.clone()
            }
            Item::Scheme(Scheme::BuiltIn(name)) => (*name).to_owned(),
            Item::Scheme(Scheme::File(at)) => shared
                .found
                .palettes
                .files
                .get(*at)
                .map(|f| f.name.clone())
                .unwrap_or_default(),
            Item::Pointer(at) => shared
                .found
                .pointers
                .get(*at)
                .map(|r| pointer_name(&r.name()))
                .unwrap_or_default(),
        }
    }
}

/// A pointer theme's name as the list shows it: vtium's own pictures by
/// that name, and a folder by its name.
pub fn pointer_name(file: &str) -> String {
    if file.ends_with(".svg") {
        words::POINTER_OWN.to_owned()
    } else {
        canvas::printable(file)
    }
}

/// The font sets the document sees, by name, in order: the installed
/// ones and those the document adds.
pub fn font_sets(shared: &Shared) -> Vec<String> {
    let document = shared.document();
    let mut names: BTreeSet<String> = document.installed().frits.keys().cloned().collect();
    names.extend(document.content().font_sets.kept.keys().cloned());
    names.into_iter().collect()
}

/// Every item of the list, in its order: the looks, the built-in ones
/// first, the font sets, the color schemes, then the pointer themes.
pub fn items(shared: &Shared) -> Vec<Item> {
    let mut out: Vec<Item> = looks(shared.document().text())
        .into_iter()
        .map(|l| Item::Look(l.name))
        .collect();
    out.extend(font_sets(shared).into_iter().map(Item::FontSet));
    out.extend(
        shared
            .found
            .palettes
            .built_in
            .iter()
            .map(|n| Item::Scheme(Scheme::BuiltIn(n))),
    );
    out.extend(
        (0..shared.found.palettes.files.len())
            .filter(|&at| {
                shared
                    .found
                    .palettes
                    .files
                    .get(at)
                    .is_some_and(|f| !f.resource.hidden)
            })
            .map(|at| Item::Scheme(Scheme::File(at))),
    );
    out.extend(
        crate::schemes::added(shared)
            .into_iter()
            .map(|n| Item::Scheme(Scheme::Added(n))),
    );
    out.extend((0..shared.found.pointers.len()).map(Item::Pointer));
    out
}

/// One row the list pane draws: a group's heading, or an item by its
/// place in [`items`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Heading(Group),
    Item(usize),
}

/// The rows of the list: each group's heading before its first item, then
/// the items, and only those `filter` keeps where it is given, with the
/// headings of the groups that keep one.
pub fn rows(items: &[Item], filter: Option<&Search>) -> Vec<Row> {
    let mut out = Vec::new();
    let mut last = None;
    for (i, item) in items.iter().enumerate() {
        if filter.is_some_and(|f| !f.is_match(i)) {
            continue;
        }
        let group = item.group();
        if last != Some(group) {
            out.push(Row::Heading(group));
            last = Some(group);
        }
        out.push(Row::Item(i));
    }
    out
}

/// What the list pane draws.
pub struct Pane<'a> {
    pub shared: &'a Shared,
    pub items: &'a [Item],
    pub rows: &'a [Row],
    /// The highlighted item, by its place in `items`.
    pub highlight: Option<usize>,
    /// The first row shown.
    pub offset: usize,
    /// Each look's mark: built in, a partial stack, its fonts that are
    /// not all active.
    pub marks: &'a dyn Fn(&str) -> Option<String>,
}

/// The cells a name in the list keeps beside its state, at the least,
/// where the name is that long.
const MIN_NAME: usize = 10;

impl Pane<'_> {
    /// Draws the pane into `area`, and returns where each item's row went.
    /// Each item's line names it, and its state, such as `built in`,
    /// stands in a column of its own at the line's right.
    ///
    /// References:
    /// - The UI spec's every-screen.md, rule 14: a list's line names one
    ///   thing, and its state stands in a column of its own.
    pub fn draw(&self, buf: &mut Buffer, area: Rect, color: bool) -> Vec<(Rect, usize)> {
        let mut places = Vec::new();
        let width = usize::from(area.width);
        // what the check found, read once for the font sets drawn
        let findings = std::cell::OnceCell::new();
        for (dy, row) in (0..area.height).zip(self.rows.iter().skip(self.offset)) {
            let y = area.y.saturating_add(dy);
            match *row {
                Row::Heading(g) => {
                    let style = Role::Heading.style(color).cell();
                    put(
                        buf,
                        area.x.saturating_add(1),
                        y,
                        words::group(g),
                        style,
                        area,
                    );
                }
                Row::Item(i) => {
                    let Some(item) = self.items.get(i) else {
                        continue;
                    };
                    let lit = self.highlight == Some(i);
                    let role = if lit { Role::RowHighlight } else { Role::Row };
                    let line = Rect::new(area.x, y, area.width, 1);
                    let style = role.style(color).cell();
                    put(buf, area.x, y, &" ".repeat(width), style, line);
                    let name = item.name(self.shared);
                    let mark = match item {
                        Item::Look(name) => (self.marks)(name),
                        Item::FontSet(name) => font_set_mark(
                            self.shared,
                            name,
                            findings.get_or_init(|| self.shared.findings()).as_deref(),
                        ),
                        Item::Scheme(s) => crate::schemes::mark(self.shared, s).map(str::to_owned),
                        _ => None,
                    };
                    // the name, and its state in a column of its own at
                    // the line's right
                    let room = width.saturating_sub(4);
                    let keep = canvas::cells(&name).min(MIN_NAME);
                    let mark = mark.map(|m| canvas::fit(&m, room.saturating_sub(keep + 2)));
                    let marked = mark.as_deref().map_or(0, |m| canvas::cells(m) + 2);
                    let shown = canvas::fit(&name, room.saturating_sub(marked));
                    put(buf, area.x.saturating_add(3), y, &shown, style, line);
                    if let Some(mark) = mark {
                        let cells = u16::try_from(canvas::cells(&mark)).unwrap_or(u16::MAX);
                        let at = area.right().saturating_sub(1).saturating_sub(cells);
                        put(buf, at, y, &mark, style, line);
                    }
                    places.push((line, i));
                }
            }
        }
        places
    }
}

/// The words beside a font set: that the document adds or removes it,
/// and how many of the fonts its own sources name this machine lacks, by
/// `findings`, what the check found in the open document, which the draw
/// reads once for every set it lists.
///
/// References:
/// - ADR-1403 D11, its note of 2026-12-03: a font set that lacks a font is marked so on the Looks tab.
fn font_set_mark(
    shared: &Shared,
    name: &str,
    findings: Option<&[vtium_config_core::ui::shared::Finding]>,
) -> Option<String> {
    let document = shared.document();
    let sets = &document.content().font_sets;
    if sets.removed.contains(name) {
        return Some(words::REMOVED_AT_SAVE.to_owned());
    }
    let new = (sets.kept.contains_key(name) && !document.installed().frits.contains_key(name))
        .then_some(words::NEW_NOT_SAVED.to_owned());
    let lacks = vtium_config_core::fontuse::lacks::of_set_in(shared, name, findings).len();
    let missing = (lacks > 0).then(|| words::fonts_missing(lacks));
    match (new, missing) {
        (Some(new), Some(missing)) => Some(format!("{new} · {missing}")),
        (new, missing) => new.or(missing),
    }
}

/// The first row the pane shows so that `at`, a row's place, stays in
/// sight in `height` rows, from the offset `offset` it showed last.
pub fn settled(at: Option<usize>, offset: usize, height: usize, len: usize) -> usize {
    let height = height.max(1);
    let mut offset = offset;
    if let Some(at) = at {
        if at < offset {
            // the heading above the first item of a group shows with it
            offset = at.saturating_sub(1);
        } else if at >= offset.saturating_add(height) {
            offset = at.saturating_add(1).saturating_sub(height);
        }
    }
    offset.min(len.saturating_sub(height))
}
