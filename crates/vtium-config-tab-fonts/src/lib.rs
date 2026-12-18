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
//! The tab opens on the fonts for text ([`text`]): one row for each
//! family that can fill a look's text role, the monospaced families
//! first, each with its state in the one word the font picker gives it.
//! Enter on a family opens its card ([`card`]): its styles, its state in
//! one sentence, the looks that use it and a sample, with `[u] Use in a
//! look`, which gives the font to a look through the same pick as
//! `vtium-config look set --font`.
//!
//! The filter's choice File types lists the fonts found on this system as
//! a tree: bitmap or
//! outline, then the class, then the family, then the family's styles,
//! each a file ([`tree`]). The fonts built into vtium sit under bitmap,
//! and the fonts a font set of the configuration names that no file is
//! found for sit at the first level. Enter or Right opens a node, and Left
//! or Esc closes it. A filter line above the list keeps every font, or one
//! kind, group or script, and the shell's `?` search filters the list by
//! family and file name, through [`Tab::filtered`], with each match's
//! nodes open. Each font carries one mark, `● active`, `○ not active`, `○
//! turned off on purpose`, `○ not active · fails trust`, `not usable yet`
//! or `✗ missing`, the same words every screen gives it, and a family
//! shows the mark its fonts share or how many are active. The highlighted
//! row's facts sit beside the list, so moving through the fonts shows
//! each one's facts without Enter, and the picture of the console sits
//! under the list.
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
//! region's cards: the sample characters, then a card for each script the
//! font covers beyond Latin, Greek and Cyrillic.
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
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, decision 7 and "The screens": the fonts for text first, the tree by file type as a filter, and a font's card.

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
use vtium_config_core::preview::{Place, Previewed, Shows};
use vtium_config_core::ui::{Action, Command, Live, Shared};
use vtium_config_widgets::contract::{self, Row};
use vtium_config_widgets::list_box::{self, ListBox};
use vtium_config_widgets::roles::Role;
use vtium_config_widgets::search::Search;
use vtium_config_widgets::tab::{Acted, Choices, FindItem, Group, Reading, Searchable, Tab};

use layout::Panes;
use list::{ListPane, Opened, Sel};
use states::{Item, Known};
use tree::{Layout, Level, NodeId};

/// The node of the list.
const NODE: &str = "fonts";
/// The node of the list box of the filters.
const NODE_FILTERS: &str = "fonts.filter";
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
    /// The filters, in the list box under the filter line.
    Filters(Box<ListBox>),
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
    open: Open,
    /// The shell's `?` search over the fonts, as [`Tab::filtered`] last
    /// handed it, while its row is open or its filter kept.
    search: Option<Search>,
    /// Whether the picture shows the console drawn in the font, rather
    /// than its sample characters, which `p` switches.
    picture: bool,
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

/// The filters, as the list box's choices.
struct FilterChoices {
    all: Vec<Filter>,
    current: Option<usize>,
}

impl FilterChoices {
    fn new(current: Filter) -> FilterChoices {
        let all = Filter::choices();
        let current = all.iter().position(|f| *f == current);
        FilterChoices { all, current }
    }
}

impl Choices<Filter> for FilterChoices {
    fn count(&self) -> usize {
        self.all.len()
    }

    fn text(&self, choice: usize) -> Cow<'_, str> {
        Cow::Owned(
            self.all
                .get(choice)
                .map_or_else(String::new, |f| words::filter_name(*f)),
        )
    }

    fn current(&self) -> Option<usize> {
        self.current
    }

    fn keep(&self, choice: usize) -> Filter {
        self.all.get(choice).copied().unwrap_or_default()
    }
}

impl Fonts {
    /// The tab on the filter line, showing the fonts for text. `color` is
    /// whether the TUI draws color
    /// ([`vtium_config_widgets::color::enabled`]).
    pub fn new(color: bool) -> Fonts {
        Fonts {
            color,
            sel: Sel::Filter,
            top: 0,
            filter: Filter::Text,
            open: Open::Nothing,
            search: None,
            picture: false,
            toggled: BTreeSet::new(),
            hidden_open: false,
            layout: RefCell::new(Rc::new(Layout::default())),
            known: RefCell::new(Rc::new(Known::default())),
            seen: Cell::new(Rect::default()),
            row: Cell::new(0),
        }
    }

    /// The tab on the filter line, showing all fonts by file type, as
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

    /// Which nodes of the tree are open.
    fn opened(&self) -> Opened<'_> {
        Opened {
            toggled: &self.toggled,
            hidden: self.hidden_open,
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
            Sel::Filter | Sel::Activate | Sel::Hidden => None,
        }
    }

    /// The selected family in Fonts for text, while the list has focus.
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
    /// the filter line. Where its row left the tree, as a font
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

    /// The sample region `region`'s cards: the sample characters card, and
    /// while it shows, a card for each script the previewed font covers
    /// beyond the everyday ones, as many as fit. The picture of the
    /// console takes the whole region.
    fn laid_cards(&self, shared: &Shared, region: Rect) -> cards::Cards {
        let samples = match self.previewed_font(shared) {
            Some(font) if !self.picture => cards::samples(shared, &font),
            _ => Vec::new(),
        };
        cards::lay_out(region, &samples)
    }

    /// The font the picture under the list shows while the list
    /// highlights a font or a family: the font's file's path or its name,
    /// or the family's first file. `None` on the filter line, the
    /// configuration's row, a group, a font no file is installed for, and
    /// while a level is open over the list.
    fn previewed_font(&self, shared: &Shared) -> Option<String> {
        let sel = match &self.open {
            Open::Nothing => self.sel,
            Open::Card(c) => Sel::Node(c.id),
            _ => return None,
        };
        let path = |i: usize| {
            Some(
                shared
                    .found
                    .fonts
                    .files()
                    .get(i)?
                    .path()
                    .to_str()?
                    .to_owned(),
            )
        };
        match sel {
            Sel::Item(Item::File(i)) | Sel::Active(Item::File(i)) => path(i),
            Sel::Item(Item::BuiltIn(name)) | Sel::Active(Item::BuiltIn(name)) => {
                Some(name.to_owned())
            }
            Sel::Node(id) => {
                let known = self.known(shared);
                if self
                    .selected_text(&known)
                    .is_some_and(|row| row.hidden(shared))
                {
                    return None;
                }
                let e = known.node_entry(id)?;
                if known.node(e)?.level != Level::Family {
                    return None;
                }
                let first = known.tree.under(&known.layout, e).into_iter().next()?;
                match known.items.get(first)? {
                    Item::File(i) => path(*i),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The node's buttons: without Activate needed fonts while no font waits,
    /// without Space where it acts on nothing, as on a group of the tree,
    /// without Add to set where `a` adds no font, as on the filter line,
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
        let space = !matches!(act::space_on(self, shared, &known), act::Space::Off(_));
        let adds = add::adds(self, shared, &known);
        let own = matches!(self.open, Open::Detail { own: true, .. });
        contract::buttons(self.node())
            .into_iter()
            .filter(|r| r.id != ROW_ACTIVATE || missing > 0)
            .filter(|r| r.id != ROW_HIDE || family.is_some_and(|row| !row.reserved(shared)))
            .filter(|r| r.id != ROW_SPACE || space)
            .filter(|r| r.id != add::ROW || adds)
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
        let panes = Panes::of(area);
        if panes.picture.height > 2 {
            cards::draw(
                &self.laid_cards(shared, panes.picture),
                words::SAMPLE,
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

    /// The list box of the filters' place, under the filter line.
    fn filters_rect(&self, choices: &FilterChoices) -> Rect {
        let panes = Panes::of(self.seen.get());
        let area = Rect::new(
            panes.list.x,
            panes.list.y,
            panes.list.width,
            self.seen.get().height,
        );
        match &self.open {
            Open::Filters(lb) => {
                lb.place(choices, area, panes.list.y, panes.list.x.saturating_add(1))
            }
            _ => Rect::default(),
        }
    }

    /// Where each part of the tab is drawn on `shared`, in the viewer last
    /// drawn: each row of the list the highlight can stand on, and the
    /// list box's parts while it is open.
    pub fn places(&self, shared: &Shared) -> Places {
        let panes = Panes::of(self.seen.get());
        let known = self.known(shared);
        let rows = match self.open {
            Open::Detail { .. } => Vec::new(),
            _ => self.pane(&known, shared).places(panes.list),
        };
        let filters = match &self.open {
            Open::Filters(lb) => {
                let choices = FilterChoices::new(self.filter);
                Some(lb.places(&choices, self.filters_rect(&choices)))
            }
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
    /// The list box of the filters' parts, or of Add to a font set's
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

    /// The list, the list box of the filters, a font's detail, Add to a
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
            Open::Filters(_) => NODE_FILTERS,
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
            lists: vec![Panes::of(area).list],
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
        let panes = Panes::of(area);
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
                    self.filter == Filter::Text,
                ),
            },
            width,
        );
        facts::draw(&lines, buf, panes.facts, color);
        if let Some(caption) = &shared.pictures.line {
            let marks = shared.pictures.marks();
            facts::draw_caption((&caption.line, marks), &lines, buf, panes.facts, color);
        }
        if panes.picture.height > 2 {
            let title = if self.picture {
                words::PICTURE
            } else {
                words::SAMPLE
            };
            cards::draw(
                &self.laid_cards(shared, panes.picture),
                title,
                no_images(shared),
                buf,
                color,
            );
        }
        if let Open::Filters(lb) = &self.open {
            let choices = FilterChoices::new(self.filter);
            let rect = self.filters_rect(&choices);
            lb.draw(&choices, buf, rect, color);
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

    /// The search of the list box of the filters, while it is open or its
    /// filter kept.
    fn search(&self) -> Option<&Search> {
        match &self.open {
            Open::Filters(lb) => lb.filter(),
            Open::Adding(adding) => add::search(adding),
            _ => None,
        }
    }

    /// The tab keeps the search it is handed, lists only the fonts that
    /// match, and puts its highlight on the search's.
    fn filtered(&mut self, shared: &Shared, search: Option<&Search>) {
        self.search = search.cloned();
        act::follow(self, shared);
        act::settle(self, shared);
    }

    /// The highlighted font at the document's size: its sample characters,
    /// or the console drawn in it where `p` switched the picture on, in
    /// the box under the list where the viewer leaves it room.
    fn preview<'a>(&self, shared: &'a Shared) -> Option<Previewed<'a>> {
        let font = self.previewed_font(shared)?;
        let place = self
            .laid_cards(shared, Panes::of(self.seen.get()).picture)
            .everyday;
        Some(Previewed {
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
        let region = Panes::of(self.seen.get()).picture;
        if region.height <= 2 {
            return Vec::new();
        }
        cards::placed(&self.laid_cards(shared, region))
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
        let width = usize::from(Panes::of(self.seen.get()).facts.width);
        let space = act::space_on(self, shared, &known);
        let lines = facts::lines(
            &known,
            shared,
            sel,
            &space,
            width,
            self.filter == Filter::Text,
        );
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

    fn searchable(&self) -> Option<&dyn Searchable> {
        Some(self)
    }

    /// The nodes over each font whose family or file's name is `name`,
    /// outermost first, where a closed node holds one: the bitmap or
    /// outline node, the class, and for a font named by its file, the
    /// family. A family's own row names it, so a font named by its family
    /// is reached on that row, and its family stays as it is. Fonts in the
    /// same nodes count once, such as a family's styles. A font listed
    /// under Active fonts counts at its place in the tree above the
    /// divider alone. The fonts for text are one level, so there no node
    /// stands over a font.
    fn closed_over(&self, shared: &Shared, name: &str) -> Vec<Vec<Group>> {
        if self.filter == Filter::Text {
            return Vec::new();
        }
        let known = self.known(shared);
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
impl Searchable for Fonts {
    fn search_node(&self) -> &'static str {
        NODE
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
