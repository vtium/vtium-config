//! The organization row and the activation notice stay above the list.
//! Families can appear in several groups. Search shows each match once.
//! The file tree lists styles, built-in fonts, and missing files.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Fonts bullet: the filter line
//!   with its count, the tree, and each row's state.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated":
//!   the list's first item, Activate needed fonts with its count.
//! - ADR-1205 D2: the tree's levels, and each family's styles and mark.
//! - ADR-1205 D3: the filters, and that only File types, all fonts by file type, keeps a font the
//!   font helper has not described.

use std::collections::{BTreeMap, BTreeSet};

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

/// Enter on the header cycles through the two ways to group families
/// and the two ways to put one inside the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Organization {
    Family,
    Script,
    FamilyScript,
    ScriptFamily,
}

impl Organization {
    pub(super) fn next(self) -> Self {
        match self {
            Self::Family => Self::Script,
            Self::Script => Self::FamilyScript,
            Self::FamilyScript => Self::ScriptFamily,
            Self::ScriptFamily => Self::Family,
        }
    }

    pub(super) fn scripts_first(self) -> bool {
        matches!(self, Self::Script | Self::ScriptFamily)
    }

    fn nested(self) -> bool {
        matches!(self, Self::FamilyScript | Self::ScriptFamily)
    }
}

/// A region only organizes the list. The two filters of a group still
/// pick the file and sample, in either order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Branch {
    Group {
        root: Filter,
        child: Option<Filter>,
    },
    Region {
        family: Option<Filter>,
        name: &'static str,
    },
}

impl Branch {
    pub fn root(root: Filter) -> Self {
        Self::Group { root, child: None }
    }

    fn under(parent: Option<Filter>, group: Filter) -> Self {
        match parent {
            Some(root) => Self::Group {
                root,
                child: Some(group),
            },
            None => Self::root(group),
        }
    }

    pub fn heading(self) -> String {
        match self {
            Self::Region { name, .. } => name.to_owned(),
            Self::Group { root, child } => words::group_name(child.unwrap_or(root)),
        }
    }

    pub(super) fn parent(self) -> Option<Self> {
        match self {
            Self::Region { family, .. } => family.map(Self::root),
            Self::Group { root, child } => {
                let family = child.map(|_| root);
                words::region(child.unwrap_or(root))
                    .map(|name| Self::Region { family, name })
                    .or_else(|| family.map(Self::root))
            }
        }
    }

    /// A complete path has at most three headings: region, script and feature.
    pub(super) fn path(self) -> impl Iterator<Item = Self> {
        let parent = self.parent();
        [parent.and_then(Self::parent), parent, Some(self)]
            .into_iter()
            .flatten()
    }

    pub(super) fn open(self, expanded: Option<Self>) -> bool {
        expanded.is_some_and(|b| b.path().any(|part| part == self))
    }

    pub(super) fn has_families(self, mode: Organization) -> bool {
        matches!(self, Self::Group {root, child} if child.is_some() || !mode.nested() || root == Filter::Text)
    }

    /// List the scripts someone will find if they open a region.
    pub(super) fn scripts(self, known: &Known, shared: &Shared) -> String {
        let Self::Region { family, name } = self else {
            return String::new();
        };
        known
            .text
            .iter()
            .filter(|row| !row.hidden(shared))
            .flat_map(|row| memberships(row, true, family))
            .filter(|&g| words::region(g) == Some(name))
            .map(words::filter_name)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
            .join(", ")
            .replace('_', " ")
    }
}

/// What the highlight stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sel {
    Group(Branch),
    Files,
    /// The hidden families at the end of the list.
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
            Sel::Group(_)
            | Sel::Files
            | Sel::Filter
            | Sel::Activate
            | Sel::Hidden
            | Sel::Node(_) => None,
        }
    }
}

/// One row of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    Group(Branch, usize),
    Files,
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
            Line::Group(group, _) => Some(Sel::Group(*group)),
            Line::Files => Some(Sel::Files),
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
    pub group: Option<Branch>,
    pub mode: Organization,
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
        return families(known, shared, search, opened, None);
    }
    let keep = |at: usize| search.is_none_or(|s| s.is_match(at));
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

/// The script and feature must belong to the same file.
fn memberships(
    row: &crate::text::TextRow,
    scripts: bool,
    parent: Option<Filter>,
) -> impl Iterator<Item = Filter> + '_ {
    row.groups
        .iter()
        .copied()
        .filter(move |g| matches!(g, Filter::Cjk | Filter::Other | Filter::Script(_)) == scripts)
        .filter(move |&g| parent.is_none_or(|p| row.matching(p, Some(g)).next().is_some()))
}

/// Latin has a direct entry for terminal text. Keep Other at the end.
fn script_order(branch: Branch) -> (u8, &'static str, &'static str) {
    match branch {
        Branch::Region { name, .. } => (1, name, ""),
        Branch::Group { root, child } => match child.unwrap_or(root) {
            Filter::Script("Latin") => (0, "", ""),
            Filter::Other => (2, "", ""),
            g => (
                1,
                words::region(g).unwrap_or_default(),
                words::filter_name(g),
            ),
        },
    }
}

impl Organization {
    /// When leaving search or showing a hidden family, prefer the same
    /// script, then its region, then the first eligible heading.
    pub(super) fn branch(
        self,
        row: &crate::text::TextRow,
        current: Option<Branch>,
    ) -> Option<Branch> {
        let (first, second, region) = match current {
            Some(Branch::Group { root, child }) => (
                Some(root),
                child,
                words::region(if self.scripts_first() {
                    root
                } else {
                    child.unwrap_or(root)
                }),
            ),
            Some(Branch::Region { family, name }) => (family, None, Some(name)),
            None => (None, None, None),
        };
        let choose = |scripts, parent, preferred| {
            memberships(row, scripts, parent).min_by_key(|&g| {
                (
                    Some(g) != preferred,
                    scripts && region.is_some() && words::region(g) != region,
                    scripts.then(|| script_order(Branch::root(g))),
                )
            })
        };
        if first == Some(Filter::Text)
            || (self == Self::Family && first.is_none_or(|g| !row.groups.contains(&g)))
        {
            return Some(Branch::root(Filter::Text));
        }
        let root = choose(self.scripts_first(), None, first)?;
        if self.nested() {
            let child = choose(!self.scripts_first(), Some(root), second)?;
            Some(Branch::under(Some(root), child))
        } else {
            Some(Branch::root(root))
        }
    }
}

/// Only the open region needs individual script counts. A family with
/// several scripts in one region contributes once to that region.
fn grouped(
    rows: &mut Vec<Line>,
    visible: &[(usize, &crate::text::TextRow)],
    opened: Opened<'_>,
    parent: Option<Filter>,
) {
    let scripts = opened.mode.scripts_first() != parent.is_some();
    let mut counts = BTreeMap::new();
    let expanded = opened
        .group
        .into_iter()
        .flat_map(Branch::path)
        .find(|b| matches!(b, Branch::Region { .. }));
    let mut seen = Vec::new();
    for (_, row) in visible {
        seen.clear();
        for group in memberships(row, scripts, parent) {
            if scripts && let Some(name) = words::region(group) {
                let region = Branch::Region {
                    family: parent,
                    name,
                };
                if !seen.contains(&name) {
                    seen.push(name);
                    *counts.entry(region).or_default() += 1;
                }
                if expanded != Some(region) {
                    continue;
                }
            }
            *counts.entry(Branch::under(parent, group)).or_default() += 1;
        }
    }
    let mut groups: Vec<_> = counts.into_iter().collect();
    if scripts {
        groups.sort_by_key(|&(branch, _)| script_order(branch));
    }
    for (branch, count) in groups {
        rows.push(Line::Group(branch, count));
        if let Branch::Group { root, child } = branch
            && branch.open(opened.group)
        {
            let matches = visible
                .iter()
                .copied()
                .filter(|(_, r)| r.matching(root, child).next().is_some());
            if branch.has_families(opened.mode) {
                rows.extend(matches.map(|(r, _)| Line::Text(r)));
            } else {
                grouped(rows, &matches.collect::<Vec<_>>(), opened, Some(root));
            }
        }
    }
}

/// Search lists each matching family once, across all branches.
/// Hide can ask which headings will remain before it moves the cursor.
pub(super) fn families(
    known: &Known,
    shared: &Shared,
    search: Option<&Search>,
    opened: Opened<'_>,
    hiding: Option<usize>,
) -> Vec<Line> {
    let (hidden, visible): (Vec<_>, Vec<_>) = text_shown(known, search)
        .partition(|(_, row)| Some(row.entry) == hiding || row.hidden(shared));
    let mut rows = Vec::new();
    if let Some(s) = search {
        rows.extend(visible.into_iter().map(|(r, _)| Line::Text(r)));
        if rows.is_empty() && hidden.is_empty() {
            rows.push(Line::Note(words::none_match(s.entry())));
            rows.push(Line::Note(words::NONE_MATCH_HINT.to_owned()));
        }
    } else {
        grouped(&mut rows, &visible, opened, None);
        rows.push(Line::Files);
        if !opened.mode.scripts_first() && !visible.is_empty() {
            let all = Branch::root(Filter::Text);
            rows.push(Line::Group(all, visible.len()));
            if all.open(opened.group) {
                rows.extend(visible.into_iter().map(|(r, _)| Line::Text(r)));
            }
        }
    }
    if !hidden.is_empty() {
        rows.push(Line::Hidden(hidden.len()));
        if opened.hidden {
            rows.extend(hidden.into_iter().map(|(r, _)| Line::Text(r)));
        }
    }
    rows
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
        // Leave room for the first children of an open group near the bottom.
        if matches!(sel, Sel::Group(_) | Sel::Hidden) {
            let children = body
                .iter()
                .skip(at + 1)
                .take(rows.saturating_sub(1).min(4))
                .take_while(|line| match line {
                    Line::Text(_) => true,
                    Line::Group(b, _) => b.parent().map(Sel::Group) == Some(sel),
                    _ => false,
                })
                .count();
            top = top.max((at + 1 + children).saturating_sub(rows));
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
            Line::Group(group, count) => {
                let marker = if group.open(self.opened.group) {
                    "▾ "
                } else {
                    "▸ "
                };
                let indent = Self::indent(group.path().count() - 1);
                vec![
                    (format!("{indent}{marker}"), Role::Row),
                    (words::group_label(&group.heading(), *count), Role::Heading),
                ]
            }
            Line::Files => vec![
                (" ▸ ".to_owned(), Role::Row),
                (words::filter_name(Filter::All).to_owned(), Role::Heading),
            ],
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
            let mut families = None;
            let mut right = match self.search {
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
                    families = Some(shown);
                    words::text_count(shown, active)
                }
            };
            let full = words::heading(self.opened.mode, false);
            let compact = canvas::cells(full) + canvas::cells(&right) + 2 > width;
            let mut left = words::heading(self.opened.mode, compact).to_owned();
            if let Some(count) = families
                && canvas::cells(&left) + canvas::cells(&right) + 2 > width
            {
                right = words::families(count);
            }
            if let Some(s) = self.search {
                left.push_str(&words::matching(s.entry()));
            }
            return line_ends(left, right, width);
        }
        let files = self
            .known
            .items
            .iter()
            .enumerate()
            .filter_map(|(at, item)| matches!(item, Item::File(_)).then_some(at));
        let total = files.clone().count();
        let mut left = words::show(self.filter).to_owned();
        let right = match self.search {
            Some(s) => {
                left.push_str(&words::matching(s.entry()));
                words::files_of(files.filter(|&at| s.is_match(at)).count(), total)
            }
            None => words::count(total, files.filter(|&at| self.known.active(at)).count()),
        };
        line_ends(left, right, width)
    }

    /// A family's row among the fonts for text: its name, then its state
    /// in one word.
    fn text_line(&self, r: usize, width: usize) -> Vec<(String, Role)> {
        let Some(row) = self.known.text.get(r) else {
            return Vec::new();
        };
        let lead = Self::indent(if row.hidden(self.shared) {
            2
        } else if self.search.is_some() {
            1
        } else {
            self.opened.group.map_or(2, |b| 1 + b.path().count())
        });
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
        let search = self.search?;
        let kept: Vec<usize> = self
            .known
            .tree
            .under(&self.known.layout, e)
            .into_iter()
            .filter(|&at| !matches!(self.known.items.get(at), Some(Item::BuiltIn(_))))
            .filter(|&at| search.is_match(at))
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
