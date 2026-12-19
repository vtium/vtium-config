//! The Looks tab's list: the looks, then a closed section that holds the
//! font sets, the color schemes and the pointer themes, each group under
//! its heading, and the pane at the left that draws them.
//!
//! The looks come first: the look this console draws, marked so, then
//! the `[look NAME]` sections of the open configuration, then vtium's
//! three built-in looks, `default`, `vt-console` and `builtin`. Under
//! each look's name, a line names its font and its size. The section
//! "Font sets and pointer themes" follows, closed, so the list shows what
//! a person picks from and keeps the parts of a look out of the way. It
//! opens as the highlight reaches its line, and Enter there closes it
//! again. A built-in look's row says that it is built in, and a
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
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "The screens", the Looks tab: the console's look first and marked, each line naming the look's font and size, and the font sets and pointer themes in a closed section at the end.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rules 13 and 20: a line inside a closed group opens the group, and a list keeps the parts its items are made of in a closed section.
//! - ADR-1403 D4: a look is a `[look NAME]` section, which a terminal names with `look =`.
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet: the list in four groups at the left.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated": a look's own mark in its row.
//! - ADR-1204 D16: the built-in looks listed first, a section of their name adjusting them, and the mark of a partial layer stack.

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use vtium_config_core::ui::Shared;
use vtium_config_widgets::canvas;
use vtium_config_widgets::roles::Role;
use vtium_config_widgets::search::Search;

use crate::draw::put;
use crate::words;

pub use vtium_config_core::look::{Look, builtin, look, looks};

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

/// The look this console draws: the look of the display group that
/// vtium-config runs in, as Use finds that group, `None` where no group
/// is known to be the console's. The configuration is read once.
pub fn console_look(shared: &Shared) -> Option<String> {
    let head = vtium_config_core::using::console_head(shared)?;
    let text = shared.document().text();
    let config = vtium_settings::sections(text.as_bytes())
        .map_or_else(vtium_settings::Config::builtin, |r| r.parsed.config);
    let run = vtium_config_core::ops::heads_run(text)
        .into_iter()
        .find(|h| h.name == head)?;
    Some(match config.drawn(&run) {
        vtium_settings::Drawn::Builtin { look, .. } => look.name().to_owned(),
        vtium_settings::Drawn::Written(l) => l.name.clone(),
    })
}

/// The words beside a look in the list: that this console draws it,
/// where `console` names it; that it is built in, and whether a section
/// adjusts it; the mark of a partial stack; and `fonts`, the mark of its
/// fonts that are not all active.
pub fn look_mark(
    shared: &Shared,
    look: &Look,
    console: Option<&str>,
    fonts: Option<String>,
) -> Option<String> {
    let mut parts = Vec::new();
    if console == Some(look.name.as_str()) {
        parts.push(words::THIS_CONSOLE.to_owned());
    }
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
    /// The line of the section that holds the font sets, the color
    /// schemes and the pointer themes, which opens and closes it.
    Section,
    /// A font set, by its name.
    FontSet(String),
    /// A color scheme.
    Scheme(Scheme),
    /// A pointer theme, by its place among the themes found.
    Pointer(usize),
}

/// The groups of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Looks,
    /// The section's own line, under no heading.
    Section,
    FontSets,
    Schemes,
    Pointers,
}

impl Item {
    /// The group the item stands in.
    pub fn group(&self) -> Group {
        match self {
            Item::Look(_) => Group::Looks,
            Item::Section => Group::Section,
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

    /// Whether the closed section holds the item.
    pub fn in_section(&self) -> bool {
        !matches!(self, Item::Look(_) | Item::Section)
    }

    /// The item's name as its row and the search show it. The section's
    /// line has none, so the search never finds it.
    pub fn name(&self, shared: &Shared) -> String {
        match self {
            Item::Section => String::new(),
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
    vtium_config_core::fontset::change::Sets::of(shared).names()
}

/// Every item of the list, in its order: the looks, the one this console
/// draws first, then the configuration's own, then the built-in ones;
/// the section's line; and in the section the font sets, the color
/// schemes, then the pointer themes.
pub fn items(shared: &Shared) -> Vec<Item> {
    let all = looks(shared.document().text());
    let console = console_look(shared);
    let mut ordered: Vec<&Look> = Vec::new();
    ordered.extend(all.iter().filter(|l| Some(&l.name) == console.as_ref()));
    ordered.extend(
        all.iter()
            .filter(|l| l.builtin.is_none() && Some(&l.name) != console.as_ref()),
    );
    ordered.extend(
        all.iter()
            .filter(|l| l.builtin.is_some() && Some(&l.name) != console.as_ref()),
    );
    let mut out: Vec<Item> = ordered
        .into_iter()
        .map(|l| Item::Look(l.name.clone()))
        .collect();
    out.push(Item::Section);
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

/// One row the list pane draws: a group's heading, an item by its place
/// in [`items`], or the line under a look that names its font and size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Heading(Group),
    Item(usize),
    /// The font and the size of the look at this place in [`items`].
    Detail(usize),
}

/// The rows of the list: each group's heading before its first item, then
/// the items, each look with the line of its font and size under it. The
/// section's items show only where `open`. Where `filter` is given, only
/// the items it keeps show, those in the section too, with the headings
/// of the groups that keep one, and no section's line.
pub fn rows(items: &[Item], filter: Option<&Search>, open: bool) -> Vec<Row> {
    let mut out = Vec::new();
    let mut last = None;
    for (i, item) in items.iter().enumerate() {
        match filter {
            Some(f) if !f.is_match(i) || *item == Item::Section => continue,
            None if item.in_section() && !open => continue,
            _ => {}
        }
        let group = item.group();
        if last != Some(group) && group != Group::Section {
            out.push(Row::Heading(group));
        }
        last = Some(group);
        out.push(Row::Item(i));
        if matches!(item, Item::Look(_)) {
            out.push(Row::Detail(i));
        }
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
    /// Each look's font and size, as the line under its name shows them.
    pub details: &'a dyn Fn(&str) -> String,
    /// Whether the section is open.
    pub open: bool,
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
                Row::Detail(i) => {
                    if let Some(Item::Look(name)) = self.items.get(i) {
                        let text = canvas::fit(&(self.details)(name), width.saturating_sub(6));
                        let style = Role::Dim.style(color).cell();
                        put(buf, area.x.saturating_add(5), y, &text, style, area);
                    }
                }
                Row::Item(i) if self.items.get(i) == Some(&Item::Section) => {
                    let lit = self.highlight == Some(i);
                    let role = if lit {
                        Role::RowHighlight
                    } else {
                        Role::Heading
                    };
                    let line = Rect::new(area.x, y, area.width, 1);
                    let style = role.style(color).cell();
                    put(buf, area.x, y, &" ".repeat(width), style, line);
                    let mark = if self.open {
                        words::OPEN_MARK
                    } else {
                        words::CLOSED_MARK
                    };
                    let text =
                        canvas::fit(&format!("{mark} {}", words::PARTS), width.saturating_sub(2));
                    put(buf, area.x.saturating_add(1), y, &text, style, line);
                    places.push((line, i));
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
