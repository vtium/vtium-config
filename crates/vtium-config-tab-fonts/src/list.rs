//! The list at the left: the filter line, the configuration's own row
//! with Activate needed fonts, and the fonts in their tree, each node with its
//! counts and each font with its mark. The filter line and the
//! configuration's row stay at the top while the tree scrolls under them.
//!
//! The tree's first level, bitmap or outline, opens by default, and each
//! class and family stays closed until the person opens it, so a machine
//! with a thousand fonts first shows a few rows. The list shows the fonts
//! that the filter keeps and the `?` search matches, with every node over
//! a match open while the search filters the list. Both read only what
//! the tab already knows ([`crate::states`]) and what the font helper said
//! of each file, so a filter, a typed character or a node opened shows
//! the rows again without reading a folder or laying out the tree again.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Fonts bullet: the filter line
//!   with its count, the tree, and each row's state.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated":
//!   the list's first item, Activate needed fonts with its count.
//! - ADR-1205 D2: the tree's levels, and each family's styles and mark.
//! - ADR-1205 D3: the filters, and that only File types, all fonts by file type, keeps a font the
//!   font helper has not described.

use std::collections::BTreeSet;

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::Style;
use vtium_config_core::fontpick::FontState;
use vtium_config_core::fontuse::State;
use vtium_config_core::found::fonts::{Filter, FontFile};
use vtium_config_core::ui::Shared;
use vtium_config_widgets::canvas;
use vtium_config_widgets::roles::Role;
use vtium_config_widgets::search::Search;

use crate::active::{self, Source};
use crate::states::{Item, Known};
use crate::tree::{Entry, Level, Node, NodeId, Top};
use crate::words;

/// What the highlight stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sel {
    /// The group at the end of Fonts for text.
    Hidden,
    /// The filter line.
    Filter,
    /// The configuration's row, Activate needed fonts.
    Activate,
    /// A node of the tree: bitmap or outline, a class or a family.
    Node(NodeId),
    /// A font, at its place in the tree.
    Item(Item),
    /// A font's row under Active fonts.
    Active(Item),
}

impl Sel {
    /// The font the highlight stands on, at its place in the tree or under
    /// Active fonts, where it stands on one.
    pub fn item(self) -> Option<Item> {
        match self {
            Sel::Item(item) | Sel::Active(item) => Some(item),
            Sel::Filter | Sel::Activate | Sel::Hidden | Sel::Node(_) => None,
        }
    }
}

/// One row of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// The group of hidden families and its count.
    Hidden(usize),
    Filter,
    Activate,
    /// The entry numbered so of the tree: a node or a font.
    Entry(usize),
    /// The row numbered so among the fonts for text: a family.
    Text(usize),
    /// A line that says why the list shows no font.
    Note(String),
    /// The divider before Active fonts.
    Rule,
}

impl Line {
    /// What the highlight stands on on this row, where it can.
    pub fn sel(&self, known: &Known) -> Option<Sel> {
        match self {
            Line::Filter => Some(Sel::Filter),
            Line::Hidden(_) => Some(Sel::Hidden),
            Line::Activate => Some(Sel::Activate),
            Line::Entry(e) => match known.entry(*e)? {
                Entry::Node(n) => Some(Sel::Node(n.id)),
                Entry::Leaf { at, .. } => {
                    let item = *known.items.get(*at)?;
                    let listed = known.tree.active_of.get(*at).copied().flatten();
                    Some(if listed == Some(*e) {
                        Sel::Active(item)
                    } else {
                        Sel::Item(item)
                    })
                }
            },
            Line::Text(r) => {
                let row = known.text.get(*r)?;
                Some(Sel::Node(known.node(row.entry)?.id))
            }
            Line::Note(_) | Line::Rule => None,
        }
    }
}

/// Which nodes are open: a first-level node other than Active fonts
/// unless the person closed it, any other node once the person opened it.
/// While the search filters the list, every node over a match is open,
/// except Active fonts, which stays as the person left it, so a match
/// shows once unless the person opened the category.
#[derive(Clone, Copy, Debug)]
pub struct Opened<'a> {
    /// The nodes the person opened or closed against their default.
    pub toggled: &'a BTreeSet<NodeId>,
    /// Whether the search filters the list.
    pub searching: bool,
    /// Whether the person opened the hidden families.
    pub hidden: bool,
}

impl Opened<'_> {
    /// Whether `node` is open.
    pub fn open(&self, node: &Node) -> bool {
        self.forced(node) || node.level.open_by_default() != self.toggled.contains(&node.id)
    }

    /// Whether the search holds `node` open, so the person cannot close
    /// it while the search filters the list.
    pub fn forced(&self, node: &Node) -> bool {
        self.searching && node.level != Level::Top(Top::Active)
    }
}

/// Whether `filter` keeps `item`. A built-in font is a monospaced bitmap
/// font; a font no file is found for is known by its name alone, so only
/// All fonts keeps it.
pub fn keeps(filter: Filter, item: Item, shared: &Shared) -> bool {
    match item {
        Item::File(i) => shared
            .found
            .fonts
            .files()
            .get(i)
            .is_some_and(|f| filter.keeps(f)),
        Item::BuiltIn(_) => matches!(filter, Filter::All | Filter::Bitmap | Filter::Monospaced),
        Item::Named(_) => filter == Filter::All,
    }
}

/// Whether the font at `at` shows: `filter` keeps it and, where the
/// search is open or kept, the search matches it.
pub fn kept(
    known: &Known,
    shared: &Shared,
    filter: Filter,
    search: Option<&Search>,
    at: usize,
) -> bool {
    search.is_none_or(|s| s.is_match(at))
        && known
            .items
            .get(at)
            .is_some_and(|&i| keeps(filter, i, shared))
}

/// The positions of the fonts the list keeps: those `filter` keeps and,
/// where the search is open or kept, those it matches.
pub fn shown(
    known: &Known,
    shared: &Shared,
    filter: Filter,
    search: Option<&Search>,
) -> Vec<usize> {
    (0..known.items.len())
        .filter(|&at| kept(known, shared, filter, search, at))
        .collect()
}

/// The rows that stay at the top: the filter line, and the
/// configuration's own row while its fonts are not all active.
pub fn header(known: &Known) -> Vec<Line> {
    let mut out = vec![Line::Filter];
    if !known.counts().all_active() {
        out.push(Line::Activate);
    }
    out
}

/// The rows under the header: the tree's nodes that hold a font the list
/// keeps, and the fonts under the open ones, or a line that says why
/// there is none, with the divider before Active fonts where rows stand
/// above it. While the search filters the list, every node over a match
/// is open.
pub fn body(
    known: &Known,
    shared: &Shared,
    filter: Filter,
    search: Option<&Search>,
    opened: Opened<'_>,
) -> Vec<Line> {
    if known.items.is_empty() {
        return vec![Line::Note(words::EMPTY.to_owned())];
    }
    if filter == Filter::Text {
        let mut rows = Vec::new();
        let mut hidden = Vec::new();
        for (r, row) in text_shown(known, search) {
            if row.hidden(shared) {
                hidden.push(Line::Text(r));
            } else {
                rows.push(Line::Text(r));
            }
        }
        if !hidden.is_empty() {
            rows.push(Line::Hidden(hidden.len()));
            if opened.hidden {
                rows.extend(hidden);
            }
        }
        if !rows.is_empty() {
            return rows;
        }
        return match search.filter(|s| !s.entry().is_empty()) {
            Some(s) => vec![
                Line::Note(words::none_match(s.entry())),
                Line::Note(words::NONE_MATCH_HINT.to_owned()),
            ],
            None => vec![Line::Note(words::NONE_PASS.to_owned())],
        };
    }
    let keep = |at: usize| kept(known, shared, filter, search, at);
    let rows = known.tree.rows(&known.layout, &keep, &|n| opened.open(n));
    if rows.is_empty() {
        return match search.filter(|s| !s.entry().is_empty()) {
            Some(s) => vec![
                Line::Note(words::none_match(s.entry())),
                Line::Note(words::NONE_MATCH_HINT.to_owned()),
            ],
            None => vec![Line::Note(words::NONE_PASS.to_owned())],
        };
    }
    let mut out = Vec::with_capacity(rows.len().saturating_add(1));
    for e in rows {
        let active = matches!(known.node(e), Some(n) if n.level == Level::Top(Top::Active));
        if active && !out.is_empty() {
            out.push(Line::Rule);
        }
        out.push(Line::Entry(e));
    }
    out
}

/// The rows among the fonts for text that the list shows: each family one
/// of whose fonts the search matches, or every family where no search is
/// open or kept.
fn text_shown<'a>(
    known: &'a Known,
    search: Option<&'a Search>,
) -> impl Iterator<Item = (usize, &'a crate::text::TextRow)> {
    known
        .text
        .iter()
        .enumerate()
        .filter(move |(_, row)| search.is_none_or(|s| row.items.iter().any(|&at| s.is_match(at))))
}

/// The rows of the body a window of `rows` shows, from `top`, moved so
/// the row of `sel` shows.
pub fn settled(body: &[Line], known: &Known, sel: Sel, top: usize, rows: usize) -> usize {
    let rows = rows.max(1);
    let mut top = top;
    if let Some(at) = body.iter().position(|l| l.sel(known) == Some(sel)) {
        if at < top {
            top = at;
        } else if at >= top.saturating_add(rows) {
            top = at.saturating_add(1).saturating_sub(rows);
        }
    }
    top.min(body.len().saturating_sub(rows))
}

/// Writes `text` at `x`, `y` in `style`, no further than `right`, and
/// returns the column after it.
pub fn put(buf: &mut Buffer, x: u16, y: u16, text: &str, style: Style, right: u16) -> u16 {
    if x >= right || !buf.area.contains((x, y).into()) {
        return x;
    }
    let room = usize::from(right.saturating_sub(x));
    buf.set_stringn(x, y, canvas::printable(text), room, style)
        .0
}

/// Writes `spans` from `x`, `y`, each in its role's style, or in `over`'s
/// where it is given, as a highlight draws them, and no further than
/// `right`. A row wider than the room left is cut with `…` where it
/// crosses the edge. Returns the column after the last cell written.
pub fn put_spans(
    buf: &mut Buffer,
    (x, y): (u16, u16),
    spans: &[(String, Role)],
    over: Option<Role>,
    color: bool,
    right: u16,
) -> u16 {
    let room = usize::from(right.saturating_sub(x));
    let whole: usize = spans.iter().map(|(t, _)| canvas::cells(t)).sum();
    let mut x = x;
    let mut used = 0usize;
    for (text, role) in spans {
        let left = room.saturating_sub(used);
        if left == 0 {
            break;
        }
        let shown = if whole > room && canvas::cells(text) >= left {
            canvas::fit(text, left)
        } else {
            text.clone()
        };
        used = used.saturating_add(canvas::cells(&shown));
        let style = over.unwrap_or(*role).style(color).cell();
        x = put(buf, x, y, &shown, style, right);
    }
    x
}

/// The list as it shows on one screen.
pub struct ListPane<'a> {
    pub known: &'a Known,
    pub shared: &'a Shared,
    pub filter: Filter,
    pub search: Option<&'a Search>,
    pub opened: Opened<'a>,
    pub sel: Sel,
    /// The first body row the window shows.
    pub top: usize,
    pub color: bool,
}

/// Leave room for "active on save" and a gap after the family name.
const TEXT_MARK: usize = 16;

/// The cells of the mark column, a look's name beside the mark included,
/// in a list as wide as an 100-column screen gives it.
const MARK_WIDE: usize = 28;

/// The cells of the mark column in a narrower list.
const MARK_NARROW: usize = 24;

/// The narrowest list that takes the wide mark column.
const WIDE_FROM: usize = 56;

/// The cells of the name column of a list `width` cells wide: what the
/// mark column leaves.
pub fn name_cells(width: usize) -> usize {
    let mark = if width >= WIDE_FROM {
        MARK_WIDE
    } else {
        MARK_NARROW
    };
    width.saturating_sub(mark)
}

impl ListPane<'_> {
    /// The rows of the body, under the header.
    pub fn body(&self) -> Vec<Line> {
        body(
            self.known,
            self.shared,
            self.filter,
            self.search,
            self.opened,
        )
    }

    /// The rows the list shows, header first, from the window's top.
    pub fn rows(&self, rect: Rect) -> Vec<Line> {
        let header = header(self.known);
        let body = self.body();
        let rows = usize::from(rect.height).saturating_sub(header.len());
        let top = settled(&body, self.known, self.sel, self.top, rows);
        header
            .into_iter()
            .chain(body.into_iter().skip(top).take(rows))
            .collect()
    }

    /// Where each row that the highlight can stand on is drawn in `rect`.
    pub fn places(&self, rect: Rect) -> Vec<(Rect, Sel)> {
        self.rows(rect)
            .iter()
            .enumerate()
            .filter_map(|(i, line)| {
                let y = rect.y.saturating_add(u16::try_from(i).ok()?);
                Some((Rect::new(rect.x, y, rect.width, 1), line.sel(self.known)?))
            })
            .collect()
    }

    /// Draws the list in `rect`.
    pub fn draw(&self, buf: &mut Buffer, rect: Rect) {
        let width = usize::from(rect.width);
        for (i, line) in self.rows(rect).iter().enumerate() {
            let Ok(dy) = u16::try_from(i) else { break };
            let y = rect.y.saturating_add(dy);
            let lit = line.sel(self.known) == Some(self.sel);
            let spans = self.spans(line, width);
            let right = rect.right();
            let over = lit.then_some(Role::RowHighlight);
            let mut x = put_spans(buf, (rect.x, y), &spans, over, self.color, right);
            if lit {
                let fill = Role::RowHighlight.style(self.color).cell();
                while x < right {
                    x = put(buf, x, y, " ", fill, right);
                }
            }
        }
    }

    /// The spans of `line` in a list `width` cells wide.
    fn spans(&self, line: &Line, width: usize) -> Vec<(String, Role)> {
        match line {
            Line::Filter => self.filter_line(width),
            Line::Activate => self.activate_line(),
            Line::Entry(e) => match self.known.entry(*e) {
                Some(Entry::Node(n)) => self.node_line(*e, n, width),
                Some(Entry::Leaf { at, depth, .. }) => self.item_line(*e, *at, *depth, width),
                None => Vec::new(),
            },
            Line::Text(r) => self.text_line(*r, width),
            Line::Hidden(count) => {
                let marker = if self.opened.hidden { " ▾ " } else { " ▸ " };
                vec![
                    (marker.to_owned(), Role::Row),
                    (words::hidden_fonts(*count), Role::Heading),
                ]
            }
            Line::Note(text) => vec![(format!(" {text}"), Role::Dim)],
            // the divider, from under the names to the marks' end, as
            // Settings draws the one before Changed settings
            Line::Rule => vec![(
                format!("  {}", "─".repeat(width.saturating_sub(3))),
                Role::Dim,
            )],
        }
    }

    /// The filter line: which filter shows and what the search matches at
    /// the left, and the count at the right.
    fn filter_line(&self, width: usize) -> Vec<(String, Role)> {
        if self.filter == Filter::Text {
            let right = match self.search {
                Some(_) => words::count_of(
                    text_shown(self.known, self.search).count(),
                    self.known.text.len(),
                ),
                None => {
                    let mut shown = 0;
                    let mut active = 0;
                    for row in &self.known.text {
                        if !row.hidden(self.shared) {
                            shown += 1;
                            active += usize::from(row.state == FontState::Ready);
                        }
                    }
                    words::text_count(shown, active)
                }
            };
            let mut left = words::show(self.filter);
            if let Some(s) = self.search {
                left.push_str(&words::matching(s.entry()));
            }
            return line_ends(left, right, width);
        }
        let shown = shown(self.known, self.shared, self.filter, self.search);
        // the files the list shows: a font a set names with no file, and
        // the built-in font, have none
        let fonts = |at: &usize| matches!(self.known.items.get(*at), Some(Item::File(_)));
        let n = shown.iter().filter(|a| fonts(a)).count();
        let mut left = words::show(self.filter);
        let right = match self.search {
            Some(s) => {
                left.push_str(&words::matching(s.entry()));
                let all = (0..self.known.items.len()).filter(|a| fonts(a)).count();
                words::files_of(n, all)
            }
            None => {
                let active = shown
                    .iter()
                    .filter(|a| fonts(a) && self.known.active(**a))
                    .count();
                words::count(n, active)
            }
        };
        line_ends(left, right, width)
    }

    /// A family's row among the fonts for text: its name, then its state
    /// in one word.
    fn text_line(&self, r: usize, width: usize) -> Vec<(String, Role)> {
        let Some(row) = self.known.text.get(r) else {
            return Vec::new();
        };
        let lead = Self::indent(if row.hidden(self.shared) { 2 } else { 1 });
        let name = pad(
            &row.family.name,
            width.saturating_sub(lead.len() + TEXT_MARK),
        );
        vec![
            (lead, Role::Row),
            (name, Role::Heading),
            (
                row.label(self.shared).to_owned(),
                crate::card::state_role(row.state),
            ),
        ]
    }

    /// The configuration's own row: its mark, then Activate needed fonts with
    /// its count, or what keeps its fonts from being all active.
    fn activate_line(&self) -> Vec<(String, Role)> {
        let counts = &self.known.counts();
        let n = counts.not_active;
        let (mark, role) = vtium_config_core::fontuse::NOT_ALL_ACTIVE;
        let name = self.shared.document().name();
        let mut out = vec![(" ".to_owned(), Role::Row), (mark.to_owned(), role)];
        if n > 0 {
            out.push((" · ".to_owned(), Role::Row));
            out.push((words::activate_row(n), Role::Heading));
        } else {
            out.push((
                words::not_all_row(
                    name,
                    counts.fails_trust,
                    self.known.used().in_home().len(),
                    counts.missing,
                ),
                Role::Dim,
            ));
        }
        out
    }

    /// The blanks before a row at `depth`.
    fn indent(depth: usize) -> String {
        " ".repeat(depth.saturating_mul(2).saturating_add(1))
    }

    /// A node's row: `▸` where it is closed and `▾` where it is open, its
    /// name, then a family's mark, the look that uses it and its styles,
    /// or a group's count of fonts.
    fn node_line(&self, e: usize, node: &Node, width: usize) -> Vec<(String, Role)> {
        let open = self.opened.open(node);
        let marker = if open { "▾ " } else { "▸ " };
        let lead = format!("{}{marker}", Self::indent(node.depth));
        let name_cells = name_cells(width).saturating_sub(canvas::cells(&lead));
        let (fonts, active) = self.known.counts_of.get(e).copied().unwrap_or((0, 0));
        let mut out = vec![
            (lead, Role::Row),
            (pad(&node.name, name_cells), Role::Heading),
        ];
        match node.level {
            Level::Family if self.known.tree.in_active(&self.known.layout, e) => {
                out.extend(family_source(self.known, e));
                out.push((words::family_aside(&node.styles, fonts), Role::Dim));
            }
            Level::Family => {
                let mark = family_mark(self.known, e);
                let all = fonts > 0 && active == fonts;
                out.extend(mark);
                if let Some(look) = family_look(self.known, self.shared, e) {
                    let role = if all { Role::Dim } else { Role::Warning };
                    out.push((" · ".to_owned(), Role::Row));
                    out.push((look, role));
                }
                out.push((words::family_aside(&node.styles, fonts), Role::Dim));
            }
            Level::Top(Top::NotInstalled | Top::Elsewhere) => {
                out.push((words::NAMES_IT.to_owned(), Role::Dim));
            }
            Level::Top(Top::Active) => {
                let (fonts, _) = self.kept_counts(e).unwrap_or((fonts, active));
                out.push((words::files(fonts), Role::Dim));
            }
            // the built-in font's class holds no file to count
            Level::Top(Top::Kind(_)) | Level::Class(_) => {
                let (fonts, active) = self.kept_counts(e).unwrap_or((fonts, active));
                if fonts > 0 {
                    out.push((words::count(fonts, active), Role::Dim));
                }
            }
        }
        out
    }

    /// How many fonts under the node at the entry `e` the filter and the
    /// search keep, and how many of those are active; `None` while the
    /// list keeps every font, whose counts the tab already knows.
    fn kept_counts(&self, e: usize) -> Option<(usize, usize)> {
        if self.filter == Filter::All && self.search.is_none() {
            return None;
        }
        let kept: Vec<usize> = self
            .known
            .tree
            .under(&self.known.layout, e)
            .into_iter()
            .filter(|&at| !matches!(self.known.items.get(at), Some(Item::BuiltIn(_))))
            .filter(|&at| kept(self.known, self.shared, self.filter, self.search, at))
            .collect();
        let active = kept.iter().filter(|&&at| self.known.active(at)).count();
        Some((kept.len(), active))
    }

    /// A font's row at the entry `e`: its style and its file's name, or
    /// its name, then its mark, and the look that uses it beside a mark
    /// that is not active. Under Active fonts, the row names where its
    /// activation comes from in place of the mark, and a font of your own
    /// that the document installs shows its system copy's name.
    fn item_line(&self, e: usize, at: usize, depth: usize, width: usize) -> Vec<(String, Role)> {
        let Some(&item) = self.known.items.get(at) else {
            return Vec::new();
        };
        let listed = self.known.tree.active_of.get(at).copied().flatten() == Some(e);
        let lead = Self::indent(depth);
        let mut name_cells = name_cells(width).saturating_sub(canvas::cells(&lead));
        let mut out = vec![(lead, Role::Row)];
        match item {
            Item::File(i) => {
                let f = self.shared.found.fonts.files().get(i);
                let file = match f {
                    Some(f) if listed => active::shown_path(self.shared, f)
                        .file_name()
                        .map_or_else(|| f.resource.name(), |n| n.to_string_lossy().into_owned()),
                    Some(f) => f.resource.name(),
                    None => String::new(),
                };
                let mut style = self
                    .known
                    .spot(at)
                    .map(|s| s.style.clone())
                    .unwrap_or_default();
                if let Some(size) = f.and_then(strike) {
                    if !style.is_empty() {
                        style.push(' ');
                    }
                    style.push_str(&size);
                }
                if !style.is_empty() {
                    let style = format!("{style}  ");
                    let cells = canvas::cells(&style).min(name_cells);
                    out.push((canvas::fit(&style, cells), Role::Row));
                    name_cells = name_cells.saturating_sub(cells);
                }
                out.push((pad(&file, name_cells), Role::Dim));
            }
            Item::BuiltIn(name) => out.push((pad(name, name_cells), Role::Row)),
            Item::Named(_) => out.push((
                pad(
                    self.known.fields.get(at).map_or("", |f| f[0].as_str()),
                    name_cells,
                ),
                Role::Row,
            )),
        }
        let state_cells = width.saturating_sub(name_cells_of(&out)).saturating_sub(1);
        if listed {
            if let Some(source) = self.known.source(at) {
                out.push(words::source_mark(source));
            }
            return out;
        }
        // an active font that the console draws says so in place of its
        // mark, since the console draws only active fonts
        let active = self.known.state(at).is_none_or(|s| *s == State::Active);
        let marks: Vec<(String, Role)> = match self.known.state(at) {
            _ if active && self.known.console_draws(self.shared, item) => {
                vec![(words::CONSOLE_DRAWS.0.to_owned(), words::CONSOLE_DRAWS.1)]
            }
            None => vec![(words::ALWAYS.0.to_owned(), words::ALWAYS.1)],
            Some(state) => words::short_mark(state, state_cells)
                .into_iter()
                .map(|(w, r)| (w.to_owned(), r))
                .collect(),
        };
        let used = canvas::cells(&marks.iter().map(|(w, _)| w.as_str()).collect::<String>());
        out.extend(marks);
        let inactive = self.known.state(at).is_some_and(|s| *s != State::Active);
        if inactive && let Some(look) = words::first_look(self.known.users(self.shared, item)) {
            let room = state_cells.saturating_sub(used).saturating_sub(3);
            if room >= 4 {
                out.push((" · ".to_owned(), Role::Row));
                out.push((canvas::fit(&look, room), Role::Warning));
            }
        }
        out
    }
}

/// The filter line's spans: `left` at the left and `right` at the right
/// of a line `width` cells wide, `left` cut where both do not fit.
fn line_ends(left: String, right: String, width: usize) -> Vec<(String, Role)> {
    let room = width.saturating_sub(1);
    let gap = room
        .saturating_sub(canvas::cells(&left))
        .saturating_sub(canvas::cells(&right))
        .max(1);
    let left = canvas::fit(&left, room.saturating_sub(canvas::cells(&right) + 1));
    vec![
        (left, Role::Row),
        (" ".repeat(gap), Role::Row),
        (right, Role::Dim),
    ]
}

/// The cells `spans` take.
fn name_cells_of(spans: &[(String, Role)]) -> usize {
    spans.iter().map(|(t, _)| canvas::cells(t)).sum()
}

/// The mark of the family at the entry `e`: the mark its fonts share,
/// where they all have one, else how many of them are active.
pub fn family_mark(known: &Known, e: usize) -> Vec<(String, Role)> {
    let under = known.tree.under(&known.layout, e);
    let mut states = under.iter().map(|&at| known.state(at));
    let first = states.next().flatten();
    if let Some(first) = first
        && states.all(|s| s.is_some_and(|s| s.words() == first.words()))
    {
        return first
            .mark()
            .into_iter()
            .map(|(w, r)| (w.to_owned(), r))
            .collect();
    }
    let (fonts, active) = known.counts_of.get(e).copied().unwrap_or((0, 0));
    words::family_mark(active, fonts)
}

/// The mark of the family at the entry `e` under Active fonts: the
/// source its fonts share, else how many sources they have.
pub fn family_source(known: &Known, e: usize) -> Vec<(String, Role)> {
    let mut sources: Vec<&Source> = Vec::new();
    for at in known.tree.under(&known.layout, e) {
        if let Some(s) = known.source(at)
            && !sources.contains(&s)
        {
            sources.push(s);
        }
    }
    match sources.as_slice() {
        [one] => vec![words::source_mark(one)],
        _ => vec![(words::sources(sources.len()), Role::Active)],
    }
}

/// The look first among the users of the family at the entry `e`'s
/// fonts.
pub fn family_look(known: &Known, shared: &Shared, e: usize) -> Option<String> {
    known
        .tree
        .under(&known.layout, e)
        .into_iter()
        .filter_map(|at| known.items.get(at))
        .find_map(|&item| words::first_look(known.users(shared, item)))
}

/// A bitmap font's first size, as `8×16`, where the font helper found
/// one.
fn strike(f: &FontFile) -> Option<String> {
    let face = f.faces().first()?;
    if face.outline {
        return None;
    }
    let s = face.strikes.first()?;
    Some(words::strike(s.width, s.height))
}

/// `text` cut to `cells` and padded to them, a blank kept at the end.
fn pad(text: &str, cells: usize) -> String {
    let cut = canvas::fit(text, cells.saturating_sub(1));
    let room = cells.saturating_sub(canvas::cells(&cut));
    format!("{cut}{}", " ".repeat(room))
}
