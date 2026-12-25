#![forbid(unsafe_code)]
// The tab reads keys, clicks, font files' names and what the font helper
// says of them, and nothing it is given can panic the TUI.
#![deny(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::todo
)]
//! vtium-config-tab-fonts: the Fonts tab of vtium-config's TUI.
//!
//! The header switches between family features and writing systems.
//! Each group expands in place. Search lists each matching family once,
//! including families that cover more than one script. File types opens
//! the tree of individual files, including built-in and missing fonts.
//! Both views use the same family nodes for activation and previews.
//!
//! Space activates or deactivates a family, every file of it that passes
//! the trust rule, or a single style, as one change, and asks first when
//! a look uses a font it would deactivate. For a personal font Space
//! queues the system copy that Save makes. Space leaves a whole class
//! or file type alone. When the configuration uses fonts that are
//! installed and trusted but inactive, Activate needed fonts activates
//! them all as one change and leaves the fonts turned
//! off on purpose off. Enter opens a font's full detail, where Enter on a
//! font of your own starts its install as a system font too. A font
//! reaches the console only through a look that the Looks tab uses, so
//! the tab previews fonts and sends none to the console.
//!
//! The tab draws only into the viewer the frame gives it and reads the
//! shared state only. [`tree`] lays out the tree once for each change of
//! the fonts found, and [`states`] works out every font's state and each
//! node's counts once for each change of the document or of the fonts
//! found, from the shared state's walk of the fonts in use and its batch,
//! so a key that moves, opens, filters or searches reads no folder.
//! [`list`] holds the list,
//! [`facts`] the facts beside it, [`detail`] a font's detail, [`add`] the
//! question of Add to a font set, which
//! hands an active family or style to the Looks tab's form for a font
//! set, [`layout`] where each part goes, and [`cards`] the sample
//! region's cards with terminal text, font properties and sentences.
//!
//! References:
//! - ADR-1206 D9: each tab is a crate that implements the `Tab` trait
//!   over the shared state, the action and the commands.
//! - ADR-1206 D2, D4: a tab's update returns commands, and its view
//!   draws from the shared state without changing it.
//! - ADR-1403 D11, "The tabs' layouts", the Fonts bullet: the facts
//!   beside the list, and the picture under it.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated":
//!   the marks, Activate needed fonts and its count.
//! - ADR-1403 D11, "Search, on ?": Fonts matches a font's family and its
//!   file's name.
//! - ADR-1206 D3: the navigation state holds the search, and each tab
//!   keeps the indexes that match.
//! - ADR-1201 D4: the Fonts tab previews a font as a picture of the
//!   console.
//! - ADR-1205 D2: the tree, and Space at a family or a single style.
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, decision 7 and "The screens": the family groups, the file tree, and a font’s card.

pub mod active;
pub mod add;
pub mod card;
pub mod cards;
pub mod detail;
pub mod facts;
pub mod layout;
pub mod list;
pub mod states;
pub mod text;
pub mod tree;
pub mod words;

mod act;

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::rc::Rc;

use ratatui_core::layout::Rect;
use ratatui_core::terminal::Frame;
use ratatui_core::widgets::Widget;
use ratatui_widgets::block::Block;
use ratatui_widgets::borders::Borders;
use vtium_config_core::found::fonts::{Filter, FontFile};
use vtium_config_core::preview::{Article, Place, Previewed, Shows};
use vtium_config_core::ui::{Action, Command, Live, Shared};
use vtium_config_widgets::contract::{self, Row};
use vtium_config_widgets::list_box;
use vtium_config_widgets::roles::Role;
use vtium_config_widgets::search::Search;
use vtium_config_widgets::tab::{Acted, FindItem, Group, Reading, Searchable, Tab, TabSearch};

use layout::Panes;
use list::{Branch, ListPane, Opened, Organization, Sel};
use states::{Item, Known};
use tree::{Layout, Level, NodeId};

/// The node of the list.
const NODE: &str = "fonts";
/// The node of a font's detail.
const NODE_FONT: &str = "fonts.font";
/// The search row while the person types in a list box's search.
const NODE_SEARCH: &str = "any.search.list";
/// The row of Activate needed fonts.
const ROW_ACTIVATE: &str = "shift-a.view.fonts";
/// The row of Space.
const ROW_SPACE: &str = "space.view.fonts";
/// Moves a family into or out of Hidden fonts.
const ROW_HIDE: &str = "h.view.fonts";
/// The row of Enter in a font's detail, which installs a font of your
/// own as a system font.
const ROW_INSTALL: &str = "enter.layer.font";

/// What is open over the list.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Open {
    /// Nothing: the person moves through the list.
    Nothing,
    /// A font's detail, scrolled to `top`; `own` for a font of your own,
    /// which Enter installs as a system font.
    Detail { item: Item, top: usize, own: bool },
    /// The question of Add to a font set, in the list box under the
    /// highlighted row.
    Adding(Box<add::Adding>),
    /// A family's card, from the fonts for text.
    Card(card::Card),
}

/// The Fonts tab: the highlighted row, the list's window, the filter, the
/// shell's `?` search as last handed over, what is open over the list,
/// whether the picture shows the console or the sample characters, and
/// what it knows of every font.
#[derive(Debug)]
pub struct Fonts {
    color: bool,
    sel: Sel,
    /// The first row of the list's body the window shows.
    top: usize,
    filter: Filter,
    /// One expanded family group keeps a family in only one place.
    group: Option<Branch>,
    mode: Organization,
    open: Open,
    /// The shell's `?` search over the fonts, as [`Tab::filtered`] last
    /// handed it, while its row is open or its filter kept.
    search: Option<Search>,
    /// Whether the picture shows the console drawn in the font, rather
    /// than its sample characters, which `p` switches.
    picture: bool,
    alternate: bool,
    /// The nodes of the tree the person opened or closed: a first-level
    /// node is open and every other node closed until then.
    toggled: BTreeSet<NodeId>,
    /// Whether Hidden fonts is open below the text families.
    hidden_open: bool,
    /// The tree of the fonts found, as they were when it was laid out.
    layout: RefCell<Rc<Layout>>,
    /// What the tab knows of every font, for the document and the fonts
    /// found as they were when it was built, shared with each action that
    /// reads it while it changes the tab.
    known: RefCell<Rc<Known>>,
    /// The viewer the tab was last drawn in, which a click and a page's
    /// step are read against.
    seen: Cell<Rect>,
    /// Where the highlight last stood among the rows it can stand on,
    /// which it keeps when its row leaves the list, as a font deactivated
    /// under Active fonts does.
    row: Cell<usize>,
}

impl Fonts {
    /// The tab on its organization row, with the groups closed. `color` is
    /// whether the TUI draws color
    /// ([`vtium_config_widgets::color::enabled`]).
    pub fn new(color: bool) -> Fonts {
        Fonts {
            color,
            sel: Sel::Filter,
            top: 0,
            filter: Filter::Text,
            group: None,
            mode: Organization::Family,
            open: Open::Nothing,
            search: None,
            picture: false,
            alternate: false,
            toggled: BTreeSet::new(),
            hidden_open: false,
            layout: RefCell::new(Rc::new(Layout::default())),
            known: RefCell::new(Rc::new(Known::default())),
            seen: Cell::new(Rect::default()),
            row: Cell::new(0),
        }
    }

    /// The tab on the header, showing all fonts by file type, as
    /// the tests of the tree start it.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn by_file_type(color: bool) -> Fonts {
        Fonts {
            filter: Filter::All,
            ..Fonts::new(color)
        }
    }

    /// What the tab knows of every font, built again first where the
    /// document or the fonts found changed since. The tree is laid out
    /// again only where the fonts found changed.
    pub fn known(&self, shared: &Shared) -> Rc<Known> {
        if !self.layout.borrow().holds(shared) {
            *self.layout.borrow_mut() = Rc::new(Layout::of(shared));
        }
        let layout = Rc::clone(&self.layout.borrow());
        let stale = {
            let known = self.known.borrow();
            !known.holds(shared) || !Rc::ptr_eq(&known.layout, &layout)
        };
        if stale {
            *self.known.borrow_mut() = Rc::new(Known::of(shared, layout));
        }
        Rc::clone(&self.known.borrow())
    }

    /// Find, Show, and recorded steps all prefer the current group.
    fn group_for(&self, row: &text::TextRow) -> Option<Branch> {
        self.mode.branch(row, self.group)
    }

    /// Give the list the full height while browsing closed groups.
    /// Opening a group reserves space for its samples so the list stays
    /// still as the highlight moves among families.
    fn panes(&self, area: Rect) -> Panes {
        let mut panes = Panes::of(area);
        if self.filter == Filter::Text
            && !self.group.is_some_and(|b| b.has_families(self.mode))
            && self.search.is_none()
            && !matches!(self.open, Open::Card(_))
        {
            panes.list.height = area.height;
            panes.picture = Rect::default();
        }
        panes
    }

    /// Which nodes of the tree are open.
    fn opened(&self) -> Opened<'_> {
        Opened {
            toggled: &self.toggled,
            hidden: self.hidden_open,
            group: self.group,
            mode: self.mode,
            searching: self.search.is_some(),
        }
    }

    /// What the highlight stands on.
    pub fn sel(&self) -> Sel {
        self.sel
    }

    /// The filter the list shows.
    pub fn filter(&self) -> Filter {
        self.filter
    }

    /// Whether the picture shows the console rather than the sample
    /// characters.
    pub fn picture(&self) -> bool {
        self.picture
    }

    /// The family node whose card is open.
    pub fn card(&self) -> Option<NodeId> {
        match &self.open {
            Open::Card(c) => Some(c.id),
            _ => None,
        }
    }

    /// The font whose detail is open.
    pub fn detail(&self) -> Option<Item> {
        match self.open {
            Open::Detail { item, .. } => Some(item),
            _ => None,
        }
    }

    /// The shell's `?` search as the tab last received it, whose matches
    /// the list shows, while its row is open or its filter kept.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn filtered_by(&self) -> Option<&Search> {
        self.search.as_ref()
    }

    /// The rows the highlight can stand on, in the list's order, while
    /// nothing is open over the list.
    fn order(&self, known: &Known, shared: &Shared) -> Vec<Sel> {
        let body = list::body(
            known,
            shared,
            self.filter,
            self.search.as_ref(),
            self.opened(),
        );
        list::header(known)
            .iter()
            .chain(body.iter())
            .filter_map(|l| l.sel(known))
            .collect()
    }

    /// The entry of the tree the highlight stands on, where it stands on
    /// a node or a font.
    pub(crate) fn sel_entry(&self, known: &Known) -> Option<usize> {
        match self.sel {
            Sel::Node(id) => known.node_entry(id),
            Sel::Item(item) => known.item_entry(item),
            Sel::Active(item) => known.active_entry(item),
            Sel::Filter | Sel::Group(_) | Sel::Files | Sel::Activate | Sel::Hidden => None,
        }
    }

    /// The selected family while the list has focus.
    fn selected_text<'a>(&self, known: &'a Known) -> Option<&'a text::TextRow> {
        match self.sel {
            Sel::Node(id) if self.filter == Filter::Text && self.open == Open::Nothing => {
                known.text_row(id)
            }
            _ => None,
        }
    }

    /// The highlight, kept where it stands while the list still shows
    /// it, else on the nearest node over it that the list shows, else on
    /// the header. Where its row left the tree, as a font
    /// deactivated under Active fonts leaves it, the highlight takes the
    /// row now at the place it stood.
    fn settled_sel(&self, known: &Known, shared: &Shared) -> Sel {
        let order = self.order(known, shared);
        // among the fonts for text, a font stands for its family's row,
        // as Find or a search may put the highlight on one
        if self.filter == Filter::Text
            && let Some(at) = self.sel.item().and_then(|item| known.position(item))
            && let Some(row) = known.text_row_of(at)
            && let Some(n) = known.node(row.entry)
            && order.contains(&Sel::Node(n.id))
        {
            return Sel::Node(n.id);
        }
        if let Some(at) = order.iter().position(|s| *s == self.sel) {
            self.row.set(at);
            return self.sel;
        }
        let Some(e) = self.sel_entry(known) else {
            let gone = matches!(self.sel, Sel::Node(_) | Sel::Item(_) | Sel::Active(_));
            let at = self.row.get().min(order.len().saturating_sub(1));
            return match order.get(at) {
                Some(&sel) if gone => sel,
                _ => Sel::Filter,
            };
        };
        known
            .tree
            .over(&known.layout, e)
            .into_iter()
            .filter_map(|p| known.node(p).map(|n| Sel::Node(n.id)))
            .find(|s| order.contains(s))
            .unwrap_or(Sel::Filter)
    }

    /// The list as it shows on `shared`.
    fn pane<'a>(&'a self, known: &'a Known, shared: &'a Shared) -> ListPane<'a> {
        ListPane {
            known,
            shared,
            filter: self.filter,
            search: self.search.as_ref(),
            opened: self.opened(),
            sel: self.settled_sel(known, shared),
            top: self.top,
            color: self.color,
        }
    }

    /// The file of the highlighted font, or of the font whose detail is
    /// open.
    fn file<'s>(&self, shared: &'s Shared) -> Option<&'s FontFile> {
        let item = match (&self.open, self.sel) {
            (Open::Detail { item, .. }, _) => *item,
            (_, sel) => sel.item()?,
        };
        match item {
            Item::File(i) => shared.found.fonts.files().get(i),
            _ => None,
        }
    }

    /// The font the install as a system font acts on: the font of your
    /// own whose detail is open or that the list highlights, or why there
    /// is none. Actions › Install as a system font… asks this.
    pub fn system_font(&self, shared: &Shared) -> Result<PathBuf, String> {
        vtium_config_core::fontpick::own::target(self.file(shared))
    }

    /// Search and All families have no selected property.
    fn branch(&self) -> Option<(Filter, Option<Filter>)> {
        match self.group {
            Some(Branch::Group { root, child })
                if self.filter == Filter::Text && self.search.is_none() && root != Filter::Text =>
            {
                Some((root, child))
            }
            _ => None,
        }
    }

    fn article(&self, shared: &Shared, font: &str) -> Article {
        if self.picture {
            return Article::Standard;
        }
        let (writing, feature) = match (self.branch(), self.alternate) {
            (Some((root, child)), false) if self.mode.scripts_first() => (Some(root), child),
            (Some((root, child)), false) => (child, Some(root)),
            (None, true) => cards::specialty(shared, font),
            _ => return Article::Standard,
        };
        Article::Matched { writing, feature }
    }

    fn sample_title(&self, article: Article) -> String {
        match article {
            _ if self.picture => words::PICTURE.to_owned(),
            Article::Matched { writing, feature } => words::matched_title(writing, feature),
            _ => words::SAMPLE.to_owned(),
        }
    }

    fn sample(&self, shared: &Shared, region: Rect) -> Option<(String, Article, cards::Cards)> {
        let font = self.previewed_font(shared)?;
        let article = self.article(shared, &font);
        let samples = match article {
            _ if self.picture => Vec::new(),
            Article::Matched {
                writing: Some(Filter::Script(name)),
                ..
            } => vtium_script_samples::of(name).into_iter().collect(),
            Article::Matched { .. } => Vec::new(),
            _ => cards::samples(shared, &font),
        };
        Some((font, article, cards::lay_out(region, &samples)))
    }

    /// A file, a family's first file or the built-in face. Its heading
    /// also previews it because there is just one built-in face.
    fn previewed_font(&self, shared: &Shared) -> Option<String> {
        let sel = match &self.open {
            Open::Nothing => self.sel,
            Open::Card(c) => Sel::Node(c.id),
            _ => return None,
        };
        let item = match sel {
            Sel::Item(item) | Sel::Active(item) => item,
            Sel::Node(id) => {
                let known = self.known(shared);
                if self
                    .selected_text(&known)
                    .is_some_and(|row| row.hidden(shared))
                {
                    return None;
                }
                if let Some((root, child)) = self.branch() {
                    let row = known.text_row(id)?;
                    let at = row.matching(root, child).min_by_key(|&at| {
                        let Some(Item::File(i)) = known.items.get(at) else {
                            return true;
                        };
                        !shared
                            .found
                            .fonts
                            .files()
                            .get(*i)
                            .and_then(|file| file.faces().first())
                            .is_some_and(|f| f.style.eq_ignore_ascii_case("Regular"))
                    })?;
                    *known.items.get(at)?
                } else {
                    known.node_sample(known.node_entry(id)?)?
                }
            }
            _ => return None,
        };
        match item {
            Item::File(i) => Some(
                shared
                    .found
                    .fonts
                    .files()
                    .get(i)?
                    .path()
                    .to_str()?
                    .to_owned(),
            ),
            Item::BuiltIn(name) => Some(name.to_owned()),
            Item::Named(_) => None,
        }
    }

    /// The node's buttons: without Activate needed fonts while no font waits,
    /// without Space where it acts on nothing, as on a group of the tree,
    /// without Add to set where `a` adds no font, as on the header,
    /// without the install as a system font in the detail of a font that
    /// is not your own.
    fn rows_for(&self, shared: &Shared) -> Vec<&'static Row> {
        let known = self.known(shared);
        let missing = known.counts().not_active;
        let family = self.selected_text(&known);
        if family.is_some_and(|row| row.hidden(shared)) {
            return contract::buttons(self.node())
                .into_iter()
                .filter(|r| r.state != "view:fonts" || r.id == "enter.view.fonts")
                .collect();
        }
        let sample = self.previewed_font(shared).is_some();
        let space = !matches!(act::space_on(self, shared, &known), act::Space::Off(_));
        let adds = add::adds(self, shared, &known);
        let own = matches!(self.open, Open::Detail { own: true, .. });
        contract::buttons(self.node())
            .into_iter()
            .filter(|r| sample || !matches!(r.id, "s.view.fonts.sample" | "s.layer.font-card"))
            .filter(|r| r.id != ROW_ACTIVATE || missing > 0)
            .filter(|r| r.id != ROW_HIDE || family.is_some_and(|row| !row.reserved(shared)))
            .filter(|r| r.id != ROW_SPACE || space)
            .filter(|r| r.id != add::ROW || adds)
            .filter(|r| {
                r.id != card::ROW_USE
                    || self
                        .card()
                        .and_then(|id| known.text_row(id))
                        .is_some_and(|row| row.regular)
            })
            .filter(|r| r.id != ROW_INSTALL || own)
            .collect()
    }

    /// The rows of the open detail in `area` and the first of them it
    /// shows under its title, as it is scrolled; `None` where no detail
    /// is open.
    fn detail_rows(&self, shared: &Shared, area: Rect) -> Option<(Vec<(String, Role)>, usize)> {
        let Open::Detail { item, top, .. } = &self.open else {
            return None;
        };
        let known = self.known(shared);
        let (title, entries) = detail::entries(&known, shared, *item);
        let rows = detail::rows(&title, &entries, usize::from(area.width));
        let top = (*top).min(detail::last_top(rows.len(), usize::from(area.height)));
        Some((rows, top))
    }

    /// Draws the card `c` in `area`: its lines over the list's rows and the
    /// facts, the sample under them, and the list box of the looks while
    /// `u` has it open.
    fn draw_card(
        &self,
        known: &Known,
        shared: &Shared,
        c: &card::Card,
        frame: &mut Frame<'_>,
        area: Rect,
    ) {
        let color = self.color;
        let buf = frame.buffer_mut();
        let rect = card::rect(area);
        let lines = known
            .text_row(c.id)
            .map(|row| card::lines(known, shared, row, usize::from(area.width)))
            .unwrap_or_default();
        card::draw(&lines, buf, rect, color);
        let panes = self.panes(area);
        if panes.picture.height > 2
            && let Some((_, article, sample)) = self.sample(shared, panes.picture)
        {
            cards::draw(
                &sample,
                &self.sample_title(article),
                no_images(shared),
                buf,
                color,
            );
        }
        if let Some(lb) = &c.looks {
            let choices = card::LookChoices::of(shared);
            let below = u16::try_from(lines.len()).unwrap_or(u16::MAX);
            let at = card::looks_rect(lb, &choices, area, below);
            lb.draw(&choices, buf, at, color);
        }
    }

    /// The card's lines' count, where a card is open, which the list box
    /// of the looks goes under.
    pub(crate) fn card_lines(&self, shared: &Shared) -> u16 {
        let Open::Card(c) = &self.open else {
            return 0;
        };
        let known = self.known(shared);
        let width = usize::from(self.seen.get().width);
        let n = known
            .text_row(c.id)
            .map_or(0, |row| card::lines(&known, shared, row, width).len());
        u16::try_from(n).unwrap_or(u16::MAX)
    }

    /// The viewer the tab was last drawn in.
    pub(crate) fn seen(&self) -> Rect {
        self.seen.get()
    }

    /// Where each part of the tab is drawn on `shared`, in the viewer last
    /// drawn: each row of the list the highlight can stand on, and the
    /// list box's parts while it is open.
    pub fn places(&self, shared: &Shared) -> Places {
        let panes = self.panes(self.seen.get());
        let known = self.known(shared);
        let rows = match self.open {
            Open::Detail { .. } => Vec::new(),
            _ => self.pane(&known, shared).places(panes.list),
        };
        let filters = match &self.open {
            Open::Adding(adding) => Some(add::places(self, shared, adding)),
            _ => None,
        };
        Places { rows, filters }
    }
}

/// Where each part of the tab is drawn, for clicks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Places {
    /// Each row the highlight can stand on, and what it stands on there.
    pub rows: Vec<(Rect, Sel)>,
    /// The parts of Add to a font set’s
    /// question, while one is open.
    pub filters: Option<list_box::Places>,
}

/// The cells inside a box's border.
fn inner(rect: Rect) -> Rect {
    Rect::new(
        rect.x.saturating_add(1),
        rect.y.saturating_add(1),
        rect.width.saturating_sub(2),
        rect.height.saturating_sub(2),
    )
}

/// Whether this terminal has said it shows no pictures.
fn no_images(shared: &Shared) -> bool {
    shared.console.live != Live::Asking && !shared.console.graphics
}

impl Tab<Shared, Action, Command> for Fonts {
    fn name(&self) -> &'static str {
        words::FONTS
    }

    fn letter(&self) -> char {
        'n'
    }

    /// The list, a font's detail, Add to a
    /// font set's question, or the search row while the person types in
    /// the question's search. The shell answers the search row's node
    /// while its `?` search is open,
    /// and a kept filter leaves the list's node, whose keys act on what
    /// matches.
    fn node(&self) -> &'static str {
        match &self.open {
            Open::Card(c) if c.looks.is_some() => card::NODE_LOOKS,
            Open::Card(_) => card::NODE,
            Open::Detail { .. } => NODE_FONT,
            Open::Adding(adding) if add::search(adding).is_some_and(Search::typing) => NODE_SEARCH,
            Open::Adding(_) => add::NODE,
            Open::Nothing => NODE,
        }
    }

    /// The list of fonts, with its line of filters, holds no field. A
    /// font's detail does.
    fn reading(&self, shared: &Shared, area: Rect) -> Reading {
        if self.detail_rows(shared, area).is_some() || matches!(self.open, Open::Card(_)) {
            return Reading::default();
        }
        Reading {
            lists: vec![self.panes(area).list],
            ..Reading::default()
        }
    }

    fn draw(&self, shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
        self.seen.set(area);
        let known = self.known(shared);
        let color = self.color;
        let buf = frame.buffer_mut();
        if let Some((rows, top)) = self.detail_rows(shared, area) {
            detail::draw(&rows, top, buf, area, color);
            return;
        }
        let panes = self.panes(area);
        if let Open::Card(c) = &self.open {
            self.draw_card(&known, shared, c, frame, area);
            return;
        }
        let pane = self.pane(&known, shared);
        pane.draw(buf, panes.list);
        Block::new()
            .borders(Borders::LEFT)
            .border_style(Role::Row.style(color).cell())
            .render(panes.rule, buf);
        let space = act::space_on(self, shared, &known);
        let width = usize::from(panes.facts.width);
        let lines = facts::wrapped(
            match &self.open {
                Open::Adding(adding) => add::lines(adding, width),
                _ => facts::lines(
                    &known,
                    shared,
                    pane.sel,
                    &space,
                    width,
                    self.filter,
                    self.mode,
                ),
            },
            width,
        );
        facts::draw(&lines, buf, panes.facts, color);
        if let Some(caption) = &shared.pictures.line {
            let marks = shared.pictures.marks();
            facts::draw_caption((&caption.line, marks), &lines, buf, panes.facts, color);
        }
        if panes.picture.height > 2
            && let Some((_, article, sample)) = self.sample(shared, panes.picture)
        {
            let title = self.sample_title(article);
            cards::draw(&sample, &title, no_images(shared), buf, color);
        }
        if let Open::Adding(adding) = &self.open {
            add::draw(self, adding, shared, buf, color);
        }
    }

    fn update(&mut self, shared: &Shared, action: Action) -> Vec<Command> {
        act::update(self, shared, action).commands
    }

    fn act(&mut self, shared: &Shared, action: Action) -> Acted<Command> {
        act::update(self, shared, action)
    }

    /// The action bar's buttons: the node's, without Activate needed fonts
    /// while no font on `shared` waits to be activated.
    /// A font's detail takes its rows from the viewer's top. The list,
    /// with its facts and its picture, fills the viewer.
    fn rows_taken(&self, shared: &Shared, area: Rect) -> Option<u16> {
        let (rows, top) = self.detail_rows(shared, area)?;
        Some(u16::try_from(rows.len().saturating_sub(top)).unwrap_or(u16::MAX))
    }

    fn bar(&self, shared: &Shared) -> Vec<&'static Row> {
        self.rows_for(shared)
    }

    /// More names how many fonts need activation. Space says what
    /// happens to the highlighted family or style.
    fn bar_labels(&self, shared: &Shared) -> Vec<(&'static str, String)> {
        let known = self.known(shared);
        let mut labels = vec![(ROW_ACTIVATE, words::activate_row(known.counts().not_active))];
        if self
            .selected_text(&known)
            .is_some_and(|row| row.hidden(shared))
        {
            return vec![("enter.view.fonts", words::SHOW_FONT.to_owned())];
        }
        if self.sel == Sel::Filter {
            labels.push((
                "enter.view.fonts",
                words::switch(self.filter, self.mode).to_owned(),
            ));
        } else if let Sel::Group(group) = self.sel
            && group.open(self.group)
        {
            labels.push(("enter.view.fonts", words::COLLAPSE.to_owned()));
        }
        if self.sel == Sel::Activate {
            labels.push(("enter.view.fonts", words::ACTIVATE.to_owned()));
        }
        match act::space_on(self, shared, &known) {
            act::Space::Changes(files) if files.deactivate => {
                labels.push((ROW_SPACE, words::DEACTIVATE.to_owned()));
            }
            act::Space::Why(_) => labels.push((ROW_SPACE, words::WHY.to_owned())),
            _ => {}
        }
        labels
    }

    /// The search in Add to a font set.
    fn search(&self) -> Option<&Search> {
        match &self.open {
            Open::Adding(adding) => add::search(adding),
            _ => None,
        }
    }

    /// The tab keeps the search it is handed, lists only the fonts that
    /// match, and puts its highlight on the search's.
    fn filtered(&mut self, shared: &Shared, search: Option<&Search>) {
        // Closing a search should leave the selected family in reach,
        // including after an action that clears the search.
        if search.is_none()
            && self.filter == Filter::Text
            && let Sel::Node(id) = self.sel
            && let Some(row) = self.known(shared).text_row(id)
            && !row.hidden(shared)
        {
            self.group = self.group_for(row);
        }
        self.search = search.cloned();
        act::follow(self, shared);
        act::settle(self, shared);
    }

    /// The highlighted font at the document's size: its sample characters,
    /// or the console drawn in it where `p` switched the picture on, in
    /// the box under the list where the viewer leaves it room.
    fn preview<'a>(&self, shared: &'a Shared) -> Option<Previewed<'a>> {
        let (font, article, sample) = self.sample(shared, self.panes(self.seen.get()).picture)?;
        let place = sample.everyday;
        Some(Previewed {
            article,
            font: Some(font),
            shows: Shows::Font {
                detail: !self.picture,
            },
            in_document: None,
            place: (place.height > 2).then(|| {
                let inner = inner(place);
                Place::new(inner.x, inner.y, inner.width, inner.height)
            }),
        })
    }

    /// The script cards after the sample characters, each with the place
    /// of its picture: one for each script the highlighted font covers
    /// beyond Latin, Greek and Cyrillic that fits beside the sample
    /// characters, and none while the picture shows the console.
    fn cards(&self, shared: &Shared) -> Vec<vtium_config_core::preview::Card> {
        let region = self.panes(self.seen.get()).picture;
        if region.height <= 2 {
            return Vec::new();
        }
        self.sample(shared, region)
            .map(|(_, _, sample)| cards::placed(&sample))
            .unwrap_or_default()
    }

    /// The font of your own whose detail is open or that the list
    /// highlights.
    fn own_font(&self, shared: &Shared) -> Option<PathBuf> {
        self.system_font(shared).ok()
    }

    /// F1's text: the highlighted row's facts uncut, then the full text
    /// of the line beside the preview, where a fact is wider than the
    /// pane, which wraps it, or the line has more than it shows. Nothing in a detail, which scrolls,
    /// and cuts its lines only under the question before a font of your
    /// own is installed, where F1 does nothing; nor in the list box.
    fn full_text(&self, shared: &Shared) -> Option<String> {
        if self.open != Open::Nothing {
            return None;
        }
        let known = self.known(shared);
        let sel = self.settled_sel(&known, shared);
        let width = usize::from(self.panes(self.seen.get()).facts.width);
        let space = act::space_on(self, shared, &known);
        let lines = facts::lines(&known, shared, sel, &space, width, self.filter, self.mode);
        let more = shared
            .pictures
            .line
            .as_ref()
            .and_then(|l| l.more.as_deref());
        if !facts::cut(&lines, width) && more.is_none() {
            return None;
        }
        let mut text = lines.iter().map(facts::text).collect::<Vec<_>>().join("\n");
        if let Some(more) = more {
            text.push_str("\n\n");
            text.push_str(more);
        }
        Some(text)
    }

    /// Reveal the file named by the trust check even when a filter
    /// hides it. A problem without a file name opens the list.
    fn show_problem(
        &mut self,
        shared: &Shared,
        fix: &vtium_config_core::fixes::Fix,
    ) -> Vec<Command> {
        self.open = Open::Nothing;
        if let Some(path) = &fix.item
            && let Some(i) = shared.found.fonts.position(std::path::Path::new(path))
            && let Some(at) = self.known(shared).position(Item::File(i))
        {
            // The text list groups files by family. Fix names one file.
            self.filter = Filter::All;
            act::go_to(self, shared, at);
        }
        Vec::new()
    }

    /// Every font, for Find: its file's name and its family, its group,
    /// and its mark.
    fn find_items(&self, shared: &Shared) -> Vec<FindItem> {
        let known = self.known(shared);
        (0..known.items.len())
            .filter_map(|at| {
                let [family, file] = known.fields.get(at)?.clone();
                let fact = match known.state(at) {
                    Some(s) => s.words(),
                    None => words::ALWAYS.0.to_owned(),
                };
                // a font no file is installed for is known by its family
                let (name, description) = if file.is_empty() {
                    (family, None)
                } else {
                    (file, (!family.is_empty()).then_some(family))
                };
                let e = known.tree.leaf_of.get(at).copied()?;
                let over = known.tree.over(&known.layout, e);
                let nodes: Vec<&str> = over
                    .iter()
                    .rev()
                    .filter_map(|&p| known.node(p))
                    .filter(|n| n.level != Level::Family)
                    .map(|n| n.name.as_str())
                    .collect();
                Some(FindItem {
                    name,
                    description,
                    place: words::find_place(&nodes),
                    fact,
                    index: at,
                })
            })
            .collect()
    }

    fn described_list(&self, shared: &Shared) -> Option<&dyn TabSearch> {
        self.known(shared);
        Some(self)
    }

    fn searchable(&self) -> Option<&dyn TabSearch> {
        Some(self)
    }

    /// The nodes over each font whose family or file's name is `name`,
    /// outermost first, where a closed node holds one: the bitmap or
    /// outline node, the class, and for a font named by its file, the
    /// family. A family's own row names it, so a font named by its family
    /// is reached on that row, and its family stays as it is. Fonts in the
    /// same nodes count once, such as a family's styles. A font listed
    /// under Active fonts counts at its place in the tree above the
    /// divider alone. The path can include a region, script and feature.
    fn closed_over(&self, shared: &Shared, name: &str) -> Vec<Vec<Group>> {
        let known = self.known(shared);
        if self.filter == Filter::Text {
            let Some(row) = known.text.iter().find(|r| r.family.name == name) else {
                return Vec::new();
            };
            if row.hidden(shared) && !self.hidden_open {
                return vec![vec![Group {
                    name: words::HIDDEN.to_owned(),
                    closed: true,
                }]];
            }
            if self.search.is_none()
                && !row.hidden(shared)
                && let Some(group) = self.group_for(row)
                && self.group != Some(group)
            {
                let path = group
                    .path()
                    .map(|branch| Group {
                        name: branch.heading(),
                        closed: !branch.open(self.group),
                    })
                    .collect();
                return vec![path];
            }
            return Vec::new();
        }
        let opened = self.opened();
        let mut lines: Vec<Vec<Group>> = Vec::new();
        for (at, [family, file]) in known.fields.iter().enumerate() {
            let Some(&leaf) = known.tree.leaf_of.get(at) else {
                continue;
            };
            let line = if family == name {
                known
                    .entry(leaf)
                    .and_then(tree::Entry::parent)
                    .filter(|&p| known.node(p).is_some_and(|n| n.level == Level::Family))
                    .unwrap_or(leaf)
            } else if file == name {
                leaf
            } else {
                continue;
            };
            let over: Vec<Group> = known
                .tree
                .over(&known.layout, line)
                .into_iter()
                .rev()
                .filter_map(|p| known.node(p))
                .map(|n| Group {
                    name: n.name.clone(),
                    closed: !opened.open(n),
                })
                .collect();
            if !lines.contains(&over) {
                lines.push(over);
            }
        }
        if lines.iter().flatten().any(|g| g.closed) {
            lines
        } else {
            Vec::new()
        }
    }
}

/// The `?` search over every font the tab lists, by its family and its
/// file's name.
impl TabSearch for Fonts {
    fn search_node(&self) -> &'static str {
        NODE
    }
}

impl Searchable for Fonts {
    fn fields(&self) -> &'static [&'static str] {
        vtium_config_widgets::contract::search(self.search_node())
    }

    /// The highlighted font's place among every font the tab lists.
    fn highlighted(&self) -> Option<usize> {
        self.sel
            .item()
            .and_then(|item| self.known.borrow().position(item))
    }

    fn count(&self) -> usize {
        self.known.borrow().items.len()
    }

    fn text(&self, item: usize, field: usize) -> Option<Cow<'_, str>> {
        let known = self.known.borrow();
        let fields = known.fields.get(item)?;
        fields.get(field).map(|t| Cow::Owned(t.clone()))
    }
}
