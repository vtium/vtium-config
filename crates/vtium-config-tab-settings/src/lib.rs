#![forbid(unsafe_code)]
// The tab reads keys, clicks and the configuration's text, and nothing it
// is given can panic the TUI.
#![deny(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::todo
)]
//! vtium-config-tab-settings: the Settings tab of vtium-config's TUI.
//!
//! The tab shows vtium.conf's top-level keys in the sections of
//! vtium-settings' key table. The sections sit at the left and the
//! highlighted section's keys at the right, each key with its value and
//! whether it is changed or the default, so moving between sections shows
//! their keys without opening them. Enter moves into the keys, and Enter
//! on a key opens its allowed values in the list box, or lets the person
//! type its value. The highlighted key's first sentence sits along the
//! viewer's foot, and F1 opens its whole help. A key whose value vtium
//! cannot take, as the check found it, is marked `problem`, the foot says
//! the check's words, and `[f] Fix` goes to that key. `?` filters the keys by
//! their names and descriptions, so a setting is found by what it does.
//!
//! Below a divider after the last section, Changed settings lists every
//! key whose value differs from the configuration as it was loaded, the
//! installed file, each under its section's title with its loaded value
//! and its value now. Its keys act as in their own sections.
//!
//! The tab draws only into the viewer the frame gives it and reads the
//! shared state only. A change to a value is one command, which the
//! shell's one change function makes and records as one step that Undo
//! takes back. [`sections`] holds the sections and the left pane,
//! [`keys`] the right pane and what the tab says about a key, [`value`]
//! the list box's values, typing and the change, and [`layout`] where
//! each part goes.
//!
//! References:
//! - ADR-1206 D9: each tab is a crate that implements the `Tab` trait
//!   over the shared state, the action and the commands.
//! - ADR-1206 D2, D4: a tab's update returns commands, and its view
//!   draws from the shared state without changing it.
//! - ADR-1403 D11, "The tabs' layouts", the Settings bullet: the two
//!   panes, the key's description along the foot, and F1's whole help.
//! - ADR-1403 D11, "Search, on ?": Settings matches a key and its
//!   description.
//! - ADR-1403 D11, "The tabs' layouts", the Settings bullet's note of
//!   2026-11-28: Changed settings below a divider.
//! - ADR-1403 D11, "Problems and their fixes": a setting's row that shows
//!   a problem offers `[f] Fix`.

pub mod keys;
pub mod layout;
pub mod problems;
pub mod sections;
pub mod value;
pub mod words;

mod act;

use std::borrow::Cow;
use std::cell::{Cell, RefCell};

use ratatui_core::layout::{Position, Rect};
use ratatui_core::terminal::Frame;
use ratatui_core::widgets::Widget;
use ratatui_widgets::block::Block;
use ratatui_widgets::borders::Borders;
use vtium_config_core::document::Document;
use vtium_config_core::fixes::Fix;
use vtium_config_core::ui::{Action, Command, Shared};
use vtium_config_widgets::canvas;
use vtium_config_widgets::contract::{self, Row};
use vtium_config_widgets::list_box::{self, ListBox};
use vtium_config_widgets::roles::Role;
use vtium_config_widgets::search::Search;
use vtium_config_widgets::tab::{Acted, FindItem, Reading, Searchable, Tab, TabSearch};
use vtium_settings::keys::{Key, Kind};

use keys::Line;
use layout::Panes;
use problems::Problem;
use sections::{Mark, Shown, Table};
use value::Values;

/// The node of the list of sections.
const NODE_SECTIONS: &str = "settings";
/// The node of a section's keys.
const NODE_KEYS: &str = "settings.section";
/// The node of a value being typed.
const NODE_TYPING: &str = "settings.section.typing";
/// The node of the list box of a key's values.
const NODE_LIST: &str = "settings.section.list";
/// The node of the list box's search row while the person types in it.
const NODE_SEARCH: &str = "any.search.list";

/// Which pane has the focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Focus {
    Sections,
    Keys,
}

/// What is open over the panes.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Open {
    /// Nothing: the person moves through the sections or the keys.
    Nothing,
    /// The highlighted key's values, in the list box under its line.
    Values { list: Box<ListBox>, values: Values },
    /// The highlighted key's value, being typed.
    Typing(String),
}

/// The Settings tab: the sections and their keys, the highlighted section
/// and key, what is open over them, and the shell's `?` filter over the
/// keys.
#[derive(Debug)]
pub struct Settings {
    color: bool,
    table: Table,
    focus: Focus,
    section: usize,
    /// The highlighted key, by its number in the flat list, while the keys
    /// have the focus.
    key: usize,
    left_offset: usize,
    right_offset: usize,
    open: Open,
    /// The copy of the shell's search over every key, while its row is
    /// open or its filter kept. The tab moves the copy's highlight among
    /// the matches while the filter is kept.
    filter: Option<Search>,
    /// The viewer the tab was last drawn in, which a click and a page's
    /// step are read against, so they act on what the person saw.
    seen: Cell<Rect>,
    /// The rows the foot's line took, wrapped, when the tab last drew.
    foot_rows: Cell<u16>,
    /// The search's highlight when the tab was last handed it, so the
    /// tab knows which way Up or Down in the search row moved it.
    search_at: Option<usize>,
    /// The keys Changed settings lists, worked out again only when the
    /// configuration's text or the installed file's differs from the one
    /// they were worked out from.
    changed: RefCell<Changed>,
}

/// The changed keys, with the texts they were worked out from.
#[derive(Debug, Default)]
struct Changed {
    text: String,
    installed: Option<String>,
    keys: Vec<usize>,
    /// Whether `keys` was ever worked out.
    known: bool,
}

/// Where each part of the tab is drawn, for clicks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Places {
    /// Each section's row, and the section's number.
    pub sections: Vec<(Rect, usize)>,
    /// Each key's row, and the key's number in the flat list.
    pub keys: Vec<(Rect, usize)>,
    /// The list box's parts, while it is open.
    pub list: Option<list_box::Places>,
}

impl Settings {
    /// The tab on the list of sections, with the first highlighted.
    /// `color` is whether the TUI draws color
    /// ([`vtium_config_widgets::color::enabled`]).
    pub fn new(color: bool) -> Settings {
        Settings {
            color,
            table: Table::new(),
            focus: Focus::Sections,
            section: 0,
            key: 0,
            left_offset: 0,
            right_offset: 0,
            open: Open::Nothing,
            filter: None,
            seen: Cell::new(Rect::default()),
            foot_rows: Cell::new(1),
            search_at: None,
            changed: RefCell::new(Changed::default()),
        }
    }

    /// Works the changed keys out again where `document`'s text or its
    /// installed file differs from the one they were worked out from. Each
    /// of the tab's ways in that is handed the shared state calls this
    /// first, so the rest reads [`Settings::changed_keys`].
    fn refresh(&self, document: &Document) {
        let installed = document.installed().text.as_deref();
        let Ok(mut c) = self.changed.try_borrow_mut() else {
            return;
        };
        if c.known && c.text == document.text() && c.installed.as_deref() == installed {
            return;
        }
        *c = Changed {
            text: document.text().to_owned(),
            installed: installed.map(str::to_owned),
            keys: sections::changed(&self.table, document),
            known: true,
        };
    }

    /// The keys Changed settings lists, as last worked out.
    fn changed_keys(&self) -> Vec<usize> {
        self.changed
            .try_borrow()
            .map_or_else(|_| Vec::new(), |c| c.keys.clone())
    }

    /// The changed keys that the filter, where there is one, keeps.
    fn changed_matches(&self) -> Vec<usize> {
        let mut keys = self.changed_keys();
        if let Some(f) = &self.filter {
            keys.retain(|&k| f.is_match(k));
        }
        keys
    }

    /// Whether Changed settings is the highlighted entry.
    fn on_changed(&self) -> bool {
        self.section == self.table.changed_section()
    }

    /// The keys of the highlighted entry that the filter, where there is
    /// one, keeps: a section's, or Changed settings'.
    fn kept_keys(&self) -> Vec<usize> {
        if self.on_changed() {
            return self.changed_matches();
        }
        self.table.section(self.section).map_or_else(Vec::new, |s| {
            s.keys
                .clone()
                .filter(|&k| self.filter.as_ref().is_none_or(|f| f.is_match(k)))
                .collect()
        })
    }

    /// The sections and their keys.
    pub fn table(&self) -> &Table {
        &self.table
    }

    /// The highlighted section's number.
    pub fn section(&self) -> usize {
        self.section
    }

    /// The highlighted key, while the keys have the focus.
    pub fn key(&self) -> Option<&'static Key> {
        self.lit_key()
            .and_then(|at| self.table.entry(at))
            .map(|e| e.key)
    }

    /// The sections the left pane shows, each with its count: every
    /// section, or while the search filters, those that keep a key, each
    /// with how many it keeps.
    ///
    /// Changed settings comes last, with how many keys it lists or keeps,
    /// and shows while the search filters only where it keeps a key.
    fn shown(&self) -> Vec<Shown> {
        let changed = Shown {
            section: self.table.changed_section(),
            count: self.changed_matches().len(),
        };
        self.table
            .sections
            .iter()
            .enumerate()
            .map(|(section, s)| Shown {
                section,
                count: match &self.filter {
                    Some(f) => s.keys.clone().filter(|&k| f.is_match(k)).count(),
                    None => s.keys.len(),
                },
            })
            .chain(std::iter::once(changed))
            .filter(|s| self.filter.is_none() || s.count > 0)
            .collect()
    }

    /// The left pane's rows: the entries [`Settings::shown`] gives, with
    /// the divider before Changed settings.
    fn left_rows(&self) -> Vec<Option<Shown>> {
        sections::rows_of(&self.shown(), self.table.changed_section())
    }

    /// The rows of the right pane for the highlighted section.
    fn lines(&self) -> Vec<Line> {
        if self.on_changed() {
            keys::changed_lines(&self.table, &self.changed_keys(), self.filter.as_ref())
        } else {
            keys::lines(&self.table, self.section, self.filter.as_ref())
        }
    }

    /// The highlighted key while the keys have the focus, and while the
    /// filter, where there is one, matches something.
    ///
    /// On Changed settings, a key set back to its loaded value leaves the
    /// list, and the highlight stands on the next key the list keeps, or
    /// the last where none follows; on an empty list, on nothing.
    fn lit_key(&self) -> Option<usize> {
        if self.focus != Focus::Keys {
            return None;
        }
        if self.on_changed() {
            let kept = self.changed_matches();
            return kept
                .iter()
                .find(|&&k| k >= self.key)
                .or(kept.last())
                .copied();
        }
        let matched = self
            .filter
            .as_ref()
            .is_none_or(|f| f.highlighted().is_some());
        matched.then_some(self.key)
    }

    /// The right pane as it shows on `shared`, with the rows of the keys
    /// of `problems` marked.
    fn right_pane<'a>(
        &'a self,
        shared: &'a Shared,
        lines: &'a [Line],
        changed: &'a [usize],
        problems: &'a [Problem],
    ) -> keys::Pane<'a> {
        let rows = keys::rows(self.panes().right);
        keys::Pane {
            table: &self.table,
            document: shared.document(),
            section: self.section,
            lines,
            offset: keys::settled(lines, self.lit_key(), self.right_offset, rows),
            highlight: self.lit_key(),
            typing: match &self.open {
                Open::Typing(text) => Some(text.as_str()),
                _ => None,
            },
            matching: self.filter.as_ref().map(|_| self.kept_keys().len()),
            changed: self.on_changed().then_some(changed),
            problems,
        }
    }

    /// The first section the left pane shows, so the highlighted one does.
    fn left_settled(&self, shown: &[Option<Shown>]) -> usize {
        let rows = sections::rows(self.panes().left).max(1);
        let at = shown
            .iter()
            .position(|s| s.is_some_and(|s| s.section == self.section))
            .unwrap_or(0);
        let mut offset = self.left_offset;
        if at < offset {
            offset = at;
        } else if at >= offset.saturating_add(rows) {
            offset = at.saturating_add(1).saturating_sub(rows);
        }
        offset.min(shown.len().saturating_sub(rows))
    }

    /// Takes the offsets the view would draw from as the tab's own, after
    /// the highlight moved.
    fn settle(&mut self) {
        let shown = self.left_rows();
        self.left_offset = self.left_settled(&shown);
        let lines = self.lines();
        let rows = keys::rows(self.panes().right);
        self.right_offset = keys::settled(&lines, self.lit_key(), self.right_offset, rows);
    }

    /// The list box's place under the highlighted key's line, in the
    /// viewer last drawn.
    fn list_rect(&self, shared: &Shared, values: &Values) -> Rect {
        let panes = self.panes();
        let lines = self.lines();
        let changed = self.changed_keys();
        let pane = self.right_pane(shared, &lines, &changed, &[]);
        let line = pane
            .places(panes.right)
            .into_iter()
            .find(|(_, k)| *k == self.key)
            .map_or(panes.right.y, |(r, _)| r.y);
        let columns = pane.columns(panes.right);
        let x = panes
            .right
            .x
            .saturating_add(u16::try_from(columns.name).unwrap_or(0));
        match &self.open {
            Open::Values { list, .. } => list.place(values, panes.right, line, x),
            _ => Rect::default(),
        }
    }

    /// Where each part of the tab is drawn on `shared`, in the viewer last
    /// drawn.
    pub fn places(&self, shared: &Shared) -> Places {
        self.refresh(shared.document());
        let panes = self.panes();
        let shown = self.left_rows();
        let offset = self.left_settled(&shown);
        let sections = shown
            .iter()
            .skip(offset)
            .take(sections::rows(panes.left))
            .enumerate()
            .filter_map(|(i, s)| {
                let s = (*s)?;
                let dy = u16::try_from(i).ok()?;
                let y = panes
                    .left
                    .y
                    .saturating_add(sections::FIRST_ROW)
                    .saturating_add(dy);
                Some((Rect::new(panes.left.x, y, panes.left.width, 1), s.section))
            })
            .collect();
        let lines = self.lines();
        let changed = self.changed_keys();
        let keys = self
            .right_pane(shared, &lines, &changed, &[])
            .places(panes.right);
        let list = match &self.open {
            Open::Values { list, values } => {
                Some(list.places(values, self.list_rect(shared, values)))
            }
            _ => None,
        };
        Places {
            sections,
            keys,
            list,
        }
    }

    /// The foot's line: what is typed, the check's words for the
    /// highlighted key where its value is one of `problems`, the
    /// highlighted key's first sentence, or the highlighted section's
    /// description.
    fn foot(&self, problems: &[Problem]) -> String {
        let cells = self.foot_cells();
        match (&self.open, self.focus) {
            (Open::Typing(_), _) => match self.table.entry(self.key).map(|e| e.key.kind) {
                Some(Kind::KeyBinding) => words::TYPING_BINDING.to_owned(),
                _ => words::TYPING.to_owned(),
            },
            (_, Focus::Keys) => self.lit_key().map_or(String::new(), |at| {
                let problem = self
                    .table
                    .entry(at)
                    .and_then(|e| problems::find(problems, e.key.name));
                match problem {
                    Some(p) if !self.on_changed() => p.text.clone(),
                    _ => keys::foot(&self.table, at, self.filter.as_ref(), cells),
                }
            }),
            (_, Focus::Sections) => self.about().unwrap_or_default().to_owned(),
        }
    }

    /// What the highlighted section covers, or Changed settings.
    fn about(&self) -> Option<&'static str> {
        match self.table.section(self.section) {
            Some(s) => Some(s.about),
            None => self.on_changed().then_some(words::CHANGED_ABOUT),
        }
    }

    /// The panes of the viewer last drawn, with the foot it drew.
    fn panes(&self) -> Panes {
        Panes::with_foot(self.seen.get(), self.foot_rows.get())
    }

    /// The cells the foot's line has, in the viewer last drawn.
    fn foot_cells(&self) -> usize {
        usize::from(self.panes().foot.width).saturating_sub(3)
    }
}

impl Tab<Shared, Action, Command> for Settings {
    fn name(&self) -> &'static str {
        words::SETTINGS
    }

    /// The node's buttons, as the key table gives them.
    fn bar(&self, _shared: &Shared) -> Vec<&'static Row> {
        contract::buttons(self.node())
    }

    fn letter(&self) -> char {
        's'
    }

    /// The list of sections, a section's keys, a value being typed, a
    /// key's values in the list box, or the search row while the person
    /// types in the list box's search. The shell answers the node of its
    /// own `?` search row, and a kept filter leaves the node of the keys
    /// it filters, whose keys act on what matches.
    fn node(&self) -> &'static str {
        match &self.open {
            Open::Typing(_) => NODE_TYPING,
            Open::Values { list, .. } if list.filter().is_some_and(Search::typing) => NODE_SEARCH,
            Open::Values { .. } => NODE_LIST,
            Open::Nothing => match self.focus {
                Focus::Keys => NODE_KEYS,
                Focus::Sections => NODE_SECTIONS,
            },
        }
    }

    /// The list of sections at the left holds no field. The keys beside
    /// it do.
    fn reading(&self, _shared: &Shared, area: Rect) -> Reading {
        Reading {
            lists: vec![Panes::with_foot(area, self.foot_rows.get()).left],
            ..Reading::default()
        }
    }

    fn draw(&self, shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
        self.seen.set(area);
        self.refresh(shared.document());
        // the foot's line wrapped, whose rows the panes above give up
        let problems = problems::of(shared);
        let foot = canvas::wrap(&self.foot(&problems), self.foot_cells(), usize::MAX);
        self.foot_rows
            .set(u16::try_from(foot.len()).unwrap_or(u16::MAX).max(1));
        let panes = self.panes();
        let color = self.color;
        let buf = frame.buffer_mut();
        let shown = self.left_rows();
        let entry = self.filter.as_ref().map(|f| words::matching(f.entry()));
        let mark = match self.focus {
            Focus::Sections => Mark::Focus,
            Focus::Keys => Mark::Open,
        };
        let lit = shown.iter().flatten().any(|s| s.section == self.section);
        sections::Pane {
            table: &self.table,
            rows: &shown,
            highlight: (self.filter.is_none() || lit).then_some((self.section, mark)),
            offset: self.left_settled(&shown),
            title: entry.as_deref(),
        }
        .draw(buf, panes.left, color);
        Block::new()
            .borders(Borders::LEFT)
            .border_style(Role::Row.style(color).cell())
            .render(panes.rule, buf);
        let lines = self.lines();
        let changed = self.changed_keys();
        let cursor =
            self.right_pane(shared, &lines, &changed, &problems)
                .draw(buf, panes.right, color);
        for (y, line) in (panes.foot.y..panes.foot.bottom()).zip(&foot) {
            sections::put(
                buf,
                panes.foot.x.saturating_add(2),
                y,
                line,
                Role::Dim.style(color).cell(),
                panes.foot,
            );
        }
        if let Open::Values { list, values } = &self.open {
            let rect = self.list_rect(shared, values);
            list.draw(values, buf, rect, color);
        }
        if let Some(at) = cursor {
            frame.set_cursor_position(at);
        }
    }

    fn update(&mut self, shared: &Shared, action: Action) -> Vec<Command> {
        self.act(shared, action).commands
    }

    fn act(&mut self, shared: &Shared, action: Action) -> Acted<Command> {
        self.refresh(shared.document());
        act::update(self, shared, action)
    }

    /// F1's text: on a key, its whole help, its default and its value now;
    /// on a section, its description where the foot cut it. Nothing while
    /// a value is typed, where F1 does nothing.
    fn full_text(&self, shared: &Shared) -> Option<String> {
        self.refresh(shared.document());
        match (&self.open, self.focus) {
            (Open::Typing(_), _) => None,
            (_, Focus::Keys) => keys::full_help(&self.table, self.lit_key()?, shared.document()),
            (_, Focus::Sections) => {
                let title = self.table.title(self.section)?;
                let about = self.about()?;
                (canvas::cells(about) > self.foot_cells())
                    .then(|| format!("{}\n\n{about}", words::place(&[title])))
            }
        }
    }

    /// Every key, for Find: its name and description, its section, and
    /// its value now.
    fn find_items(&self, shared: &Shared) -> Vec<FindItem> {
        (0..self.table.entries.len())
            .filter_map(|at| keys::find_item(&self.table, at, shared.document()))
            .collect()
    }

    fn searchable(&self) -> Option<&dyn TabSearch> {
        Some(self)
    }

    /// Highlight the exact key in its section, as Find does.
    fn show_problem(&mut self, _shared: &Shared, fix: &Fix) -> Vec<Command> {
        if let Some(name) = &fix.item
            && let Some(at) = self.table.entries.iter().position(|e| e.key.name == name)
        {
            act::go_to(self, at);
        }
        Vec::new()
    }

    /// The fix of the highlighted key's value where vtium cannot take it,
    /// as its row shows: it goes to the key. Nothing on Changed settings,
    /// whose rows show no mark, and while a value is open.
    fn fix(&self, shared: &Shared) -> Option<Fix> {
        if self.open != Open::Nothing || self.on_changed() {
            return None;
        }
        let key = self.key()?;
        problems::find(&problems::of(shared), key.name).map(Problem::fix)
    }

    /// The search of the list box of a key's values, while the box is
    /// open and its search is open or kept.
    fn search(&self) -> Option<&Search> {
        match &self.open {
            Open::Values { list, .. } => list.filter(),
            _ => None,
        }
    }

    /// Keeps the copy of the shell's search, and the highlight follows
    /// its highlighted key into the key's section. `None` clears the
    /// filter, and every section and key shows again.
    ///
    /// On Changed settings, the highlight stays there while a changed key
    /// matches, on the changed key nearest the search's highlight in the
    /// way it moved.
    fn filtered(&mut self, shared: &Shared, search: Option<&Search>) {
        self.refresh(shared.document());
        self.filter = search.cloned();
        let at = search.and_then(Search::highlighted);
        let back = matches!((self.search_at, at), (Some(was), Some(now)) if now < was);
        self.search_at = at;
        act::follow(self, back);
        self.settle();
    }
}

/// The `?` search over every key the tab shows, by its name and its
/// description.
impl TabSearch for Settings {
    fn search_node(&self) -> &'static str {
        match self.focus {
            Focus::Keys => NODE_KEYS,
            Focus::Sections => NODE_SECTIONS,
        }
    }
}

impl Searchable for Settings {
    fn fields(&self) -> &'static [&'static str] {
        vtium_config_widgets::contract::search(self.search_node())
    }

    fn count(&self) -> usize {
        self.table.entries.len()
    }

    fn text(&self, item: usize, field: usize) -> Option<Cow<'_, str>> {
        let key = self.table.entry(item)?.key;
        match field {
            0 => Some(Cow::Borrowed(key.name)),
            1 => Some(Cow::Owned(key.what_line())),
            _ => None,
        }
    }

    /// The highlighted key, or on the list of sections the highlighted
    /// section's first key, or Changed settings' first.
    fn highlighted(&self) -> Option<usize> {
        match self.focus {
            Focus::Keys if self.on_changed() => self.lit_key(),
            Focus::Keys => Some(self.key),
            Focus::Sections if self.on_changed() => self.changed_keys().first().copied(),
            Focus::Sections => self.table.section(self.section).map(|s| s.keys.start),
        }
    }
}

/// The cell `at` as a position.
fn position(col: usize, row: usize) -> Position {
    Position::new(
        u16::try_from(col).unwrap_or(u16::MAX),
        u16::try_from(row).unwrap_or(u16::MAX),
    )
}
