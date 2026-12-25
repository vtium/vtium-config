#![forbid(unsafe_code)]
// The tab reads keys, clicks, the configuration's text and the resources
// found on the machine, and nothing it is given can panic the TUI.
#![deny(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::todo
)]
//! vtium-config-tab-looks: the Looks tab of vtium-config's TUI.
//!
//! The tab's list holds the looks of the open configuration, the one this
//! console draws first, then a closed section of the font sets, the color
//! schemes and the pointer themes. Beside the list sits the highlighted
//! look's card, a summary of its font, size, color scheme and vtlook,
//! above the preview: a
//! picture of the sample drawn with the look where this terminal shows
//! pictures, and how the console draws it where it shows none. On a font set, a color scheme or a pointer
//! theme, the same place shows the facts its detail lists, and under a
//! pointer theme's, a picture of its pointers. Enter opens a look's card to edit it, and each line of the card opens its choices in
//! the list box under the line, the Font line the font picker
//! ([`picker`]), and More details the lines behind it. A look whose fonts are not all active
//! says so in its row and on its card, which offers `[A] Activate`. A
//! card or a font set's detail that shows a problem with its fonts offers
//! `[f] Fix`, the fix of that problem from vtium-config-core's fixes table.
//!
//! The tab draws only into the viewer the frame gives it and reads the
//! shared state only. Each change is one command, which the shell's one
//! change function makes and records as one step that Undo takes back.
//! [`list`] holds the list, [`card`] a look's lines and their choices,
//! [`picker`] the font picker,
//! [`drawn`] the colors and the vtlook its preview draws a look with,
//! [`sizes`] the sizes a look's fonts supply, [`resources`] the font
//! sets', color schemes' and pointer themes' facts, [`missing`] the fonts
//! a look uses and Activate, [`schemes`] where a color scheme comes from,
//! what the document does to it and the editor that sets its colors,
//! [`view`] the screens, and [`draw`]
//! where each part goes. [`forms`] holds `n`'s new look and new font
//! set's form, a font set's Edit, Copy and Rename and `r`'s removal of
//! one, a color scheme's New, Copy, Edit, Rename and Remove, the font the
//! Fonts tab's Add to a font set hands the tab, and the questions before
//! a look is deleted, a color scheme is removed or something a look uses
//! is deactivated.
//!
//! References:
//! - ADR-1206 D9: each tab is a crate that implements the `Tab` trait over the shared state, the action and the commands.
//! - ADR-1206 D2, D4: a tab's update returns commands, and its view draws from the shared state without changing it.
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet: the card beside the list, above the preview.
//! - ADR-1403 D11, "The list box", and "Fonts the configuration uses but has not activated".
//! - ADR-1403 D11, "Problems and their fixes": `[f] Fix` where a problem shows.

pub mod card;
pub mod draw;
pub mod drawn;
pub mod forms;
pub mod list;
pub mod missing;
pub mod picker;
pub mod resources;
pub mod schemes;
pub mod sizes;
pub mod view;
pub mod words;

mod act;

use std::borrow::Cow;
use std::cell::{Cell, RefCell};

use ratatui_core::layout::Rect;
use ratatui_core::terminal::Frame;
use vtium_config_core::fixes::Fix;
use vtium_config_core::names::Typed;
use vtium_config_core::preview::{Article, Previewed, Shows};
use vtium_config_core::ui::{Action, Command, Shared};
use vtium_config_widgets::contract::{self, Row};
use vtium_config_widgets::list_box::{self, ListBox};
use vtium_config_widgets::search::Search;
use vtium_config_widgets::tab::Choices as _;
use vtium_config_widgets::tab::{Acted, FindItem, Reading, Searchable, Tab, TabSearch};

use card::Line;
use list::Item;

/// The list with a look or a font set highlighted.
const NODE_LIST: &str = "looks";
/// The list with a color scheme or a pointer theme highlighted.
const NODE_RESOURCES: &str = "looks-resources";
/// A look's card.
const NODE_CARD: &str = "looks.look";
/// The list box under a line of the card.
const NODE_CARD_LIST: &str = "looks.look.list";
/// The look's name being typed.
const NODE_TYPING: &str = "looks.look.typing";
/// A font set's detail.
const NODE_FONT_SET: &str = "looks.font-set";
/// A color scheme's detail.
const NODE_PALETTE: &str = "looks.palette";
/// A pointer theme's detail.
const NODE_POINTER: &str = "looks.pointer";
/// The search row while the person types in a list box's search.
const NODE_SEARCH: &str = "any.search.list";

/// The list's row of `[n]`, which makes a new look or a new font set.
const ROW_NEW: &str = "n.view.looks";

/// What a look's card has open over its lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardOpen {
    /// Nothing: Up and Down move between the lines and the fonts.
    Nothing,
    /// The look's name, being typed, which opens on the name offered.
    Typing(Typed),
    /// The look's smallest character cell, its `min-cell`, being typed.
    Cell(String),
    /// A line's choices, in the list box under the line.
    List { list: Box<ListBox>, line: Line },
    /// What the look still misses, scrolled down `top` lines.
    Missing { top: usize },
    /// The font picker, which the Font line opens.
    Picker,
}

/// A look's card, open over the viewer: the look, the highlighted row,
/// whether More details is open, and what is open over the rows. The
/// first rows are the card's lines, one for each of [`Line::shown`], and
/// while More details is open, the rows after them are the look's fonts
/// by role.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub name: String,
    pub row: usize,
    pub more: bool,
    pub open: CardOpen,
    /// The built-in look whose copy the card shows since a change to the
    /// built-in look went into the copy: where Undo takes the copy away,
    /// the card shows the built-in look again.
    pub copied_from: Option<String>,
}

impl Card {
    /// The card of the look `name`, on its name, with More details
    /// closed and nothing open.
    pub fn new(name: String) -> Card {
        Card {
            name,
            row: Line::NAME_AT,
            copied_from: None,
            more: false,
            open: CardOpen::Nothing,
        }
    }

    /// The lines the card shows.
    pub fn lines(&self) -> &'static [Line] {
        Line::shown(self.more)
    }

    /// The highlighted line, while the highlight is on one of the lines.
    pub fn line(&self) -> Option<Line> {
        self.lines().get(self.row).copied()
    }
}

/// What is open over the list.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Open {
    Nothing,
    Card(Card),
    /// A font set's, a color scheme's or a pointer theme's detail,
    /// scrolled down `top` rows.
    Detail {
        item: Item,
        top: usize,
    },
}

/// The Looks tab: the highlighted item, what is open over the list, the
/// shell's `?` search as the tab was last handed it, and whether the
/// preview shows a picture of the console or sample characters.
#[derive(Debug)]
pub struct Looks {
    color: bool,
    /// The highlighted item, by its place in [`list::items`].
    highlight: Cell<usize>,
    /// Whether the tab has placed its first highlight, on the
    /// configuration's first look of its own ([`Looks::start`]).
    started: Cell<bool>,
    /// The first row of the list shown.
    offset: usize,
    picture: bool,
    article: Article,
    open: Open,
    /// The shell's `?` search over the list, which keeps only its matches
    /// in the list while it is open or its filter is kept.
    filter: Option<Search>,
    /// The viewer the tab was last drawn in, which a click and a page's
    /// step are read against.
    seen: Cell<Rect>,
    /// Whether the highlight was on a color scheme or a pointer theme when
    /// the tab last saw the shared state, which decides the list's node.
    on_resource: Cell<bool>,
    /// The items' names when the tab last saw the shared state, which the
    /// shell's search reads through [`Searchable`].
    names: RefCell<Vec<String>>,
    /// The new font set's form, open over the tab while it is shown.
    form: Option<forms::new_frit::Form>,
    /// A color scheme's name being typed, or the color scheme editor,
    /// open over the list while it is shown.
    scheme: Option<forms::scheme::Form>,
    /// A font set's name being typed, for its copy or its new name, open
    /// over the list while it is shown.
    naming: Option<forms::set_name::Naming>,
    /// Whether the item the highlight moves to is a color scheme or a
    /// pointer theme, where an update puts the highlight on an item that
    /// only the change it returns adds, so the list the update reads does
    /// not hold it yet.
    placed: Option<bool>,
    /// Whether the section of font sets, color schemes and pointer themes
    /// is open.
    parts: bool,
    /// The picker keeps the font names for the next time it opens.
    picker: RefCell<picker::Picker>,
}

/// Where each part of the tab is drawn, for clicks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Places {
    /// Each item's row in the list, and the item's place.
    pub items: Vec<(Rect, usize)>,
    /// Each row of an open card, and the row's number.
    pub card: Vec<(Rect, usize)>,
    /// The list box's parts, while one is open.
    pub list: Option<list_box::Places>,
    /// Each row of the new font set's form, and the row's number.
    pub form: Vec<(Rect, usize)>,
}

impl Looks {
    /// The tab on the list, which highlights the configuration's first look
    /// of its own once it first reads the shared state. `color` is
    /// whether the TUI draws color
    /// ([`vtium_config_widgets::color::enabled`]).
    pub fn new(color: bool) -> Looks {
        Looks {
            color,
            highlight: Cell::new(0),
            started: Cell::new(false),
            offset: 0,
            picture: false,
            article: Article::Standard,
            open: Open::Nothing,
            filter: None,
            seen: Cell::new(Rect::default()),
            on_resource: Cell::new(false),
            names: RefCell::new(Vec::new()),
            form: None,
            scheme: None,
            naming: None,
            placed: None,
            parts: true,
            picker: RefCell::default(),
        }
    }

    /// The list and its preview follow the same highlight while the font helper answers.
    fn picker(&self, shared: &Shared) -> std::cell::Ref<'_, picker::Picker> {
        self.picker
            .borrow_mut()
            .refresh(shared, picker::rows(self.seen.get()));
        self.picker.borrow()
    }

    /// Whether the section of font sets, color schemes and pointer themes
    /// is open.
    pub fn parts(&self) -> bool {
        self.parts
    }

    /// Opens the section once the highlight is on its line or on an item
    /// inside it, so a line inside the closed section opens it.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 13: a line inside a closed group opens the group.
    fn open_parts(&mut self, shared: &Shared) {
        let items = list::items(shared);
        if items
            .get(self.highlight.get())
            .is_some_and(|i| i.in_section() || *i == Item::Section)
        {
            self.parts = true;
        }
    }

    /// The highlighted item.
    pub fn highlighted(&self, shared: &Shared) -> Option<Item> {
        self.start(shared);
        list::items(shared).into_iter().nth(self.highlight.get())
    }

    /// Places the first highlight, once, before the tab first reads it: on
    /// the look this console draws, which the list shows first, else on
    /// the configuration's first look of its own, so the tab opens on the
    /// look a person most likely came to change. A configuration with no
    /// look of its own opens on its first built-in look.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, step 1: the highlight starts on the look the console draws.
    fn start(&self, shared: &Shared) {
        if self.started.replace(true) || self.highlight.get() != 0 {
            return;
        }
        if list::console_look(shared).is_some() {
            return;
        }
        let own = list::items(shared)
            .iter()
            .position(|i| matches!(i, Item::Look(n) if list::builtin(n).is_none()));
        if let Some(at) = own {
            self.highlight.set(at);
        }
    }

    /// The new font set's form, if it is open.
    pub fn form(&self) -> Option<&forms::new_frit::Form> {
        self.form.as_ref()
    }

    /// Opens the new font set's form, with no font and its default name,
    /// as `n` on a font set does: `vtium config new-frit` with nothing
    /// after it opens the TUI here.
    pub fn open_new_frit(&mut self, shared: &Shared) {
        self.form = Some(forms::new_frit::Form::new(shared));
    }

    /// A font set's name being typed, if it is.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn naming(&self) -> Option<&forms::set_name::Naming> {
        self.naming.as_ref()
    }

    /// A color scheme's form, if one is open.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn scheme_form(&self) -> Option<&forms::scheme::Form> {
        self.scheme.as_ref()
    }

    /// The look card open over the list, if one is.
    pub fn card(&self) -> Option<&Card> {
        match &self.open {
            Open::Card(c) => Some(c),
            _ => None,
        }
    }

    /// Whether the preview shows a picture of the console in place of
    /// sample characters.
    pub fn picture(&self) -> bool {
        self.picture
    }

    /// Takes what the list's node and the shell's search read from the
    /// shared state.
    fn follow(&self, shared: &Shared) {
        self.start(shared);
        let items = list::items(shared);
        self.on_resource.set(
            matches!(self.open, Open::Nothing)
                && items
                    .get(self.highlight.get())
                    .is_some_and(Item::is_resource),
        );
        *self.names.borrow_mut() = items.iter().map(|i| i.name(shared)).collect();
    }

    /// Where each part of the tab is drawn on `shared`, in the viewer
    /// last drawn.
    pub fn places(&self, shared: &Shared) -> Places {
        if self.naming.is_some() {
            return Places::default();
        }
        if let Some(form) = &self.scheme {
            let list = match form {
                forms::scheme::Form::Editing(ed) => {
                    schemes::screen::places(ed, shared, self.seen.get())
                }
                forms::scheme::Form::Naming { .. } => None,
            };
            return Places {
                list,
                ..Places::default()
            };
        }
        match &self.form {
            Some(form) => {
                let (rows, list) = forms::new_frit::places(form, shared, self.seen.get());
                Places {
                    form: rows,
                    list,
                    ..Places::default()
                }
            }
            None => view::places(self, shared, self.seen.get()),
        }
    }
}

impl Tab<Shared, Action, Command> for Looks {
    fn name(&self) -> &'static str {
        words::LOOKS
    }

    /// The node's buttons, less a color scheme's buttons on a pointer
    /// theme, where they do nothing, less `[Space] Activate` on a built-in
    /// color scheme, which is always active, less a card's `[A] Activate`
    /// while the look has no font it can activate, less a font set's Edit
    /// and Rename on a look, which keeps Copy, and with Enter named once
    /// on the new font set's form.
    ///
    /// References:
    /// - ADR-1403 D11, "Fonts the configuration uses but has not
    ///   activated": a card's Activate acts on the fonts that are
    ///   installed and trusted but not active.
    fn bar(&self, shared: &Shared) -> Vec<&'static Row> {
        let mut rows = contract::buttons(self.node());
        if let Some(c) = self.card()
            && act::editable_set(shared, &c.name).is_none()
        {
            rows.retain(|r| r.id != "e.layer.look");
        }
        let highlighted = self.highlighted(shared);
        if !matches!(highlighted, Some(Item::Look(_) | Item::FontSet(_))) {
            rows.retain(|r| r.id != "s.view.looks");
        }
        if matches!(highlighted, Some(Item::Pointer(_))) {
            rows.retain(|r| !forms::scheme::ROWS.contains(&r.id));
        }
        if matches!(highlighted, Some(Item::Scheme(list::Scheme::BuiltIn(_)))) {
            rows.retain(|r| r.id != "space.view.resources");
        }
        let activates = self
            .card()
            .is_some_and(|c| missing::counts(shared.fonts.used(), &c.name).not_active > 0);
        if !activates {
            rows.retain(|r| r.id != "shift-a.layer.look");
        }
        // a card offers Use only where vtium can draw the look's trial,
        // and its line Used by says why elsewhere
        if vtium_config_core::using::words::off(shared.console.live).is_some() {
            rows.retain(|r| r.id != "u.layer.look");
        }
        match highlighted {
            Some(Item::FontSet(_)) => {}
            Some(Item::Look(_)) => {
                rows.retain(|r| r.id != forms::set_name::EDIT);
            }
            _ => rows.retain(|r| !forms::set_name::ROWS.contains(&r.id)),
        }
        match &self.form {
            Some(form) => form.bar(rows),
            None => rows,
        }
    }

    /// Enter's label on the new font set's form, where it differs from
    /// its row's, and on the list, the name of what `[n]` makes: a new
    /// look on a look, and a new font set on a font set.
    ///
    /// References:
    /// - The UI spec's gaps.md, looks 9: the bar names what `n` makes.
    fn bar_labels(&self, shared: &Shared) -> Vec<(&'static str, String)> {
        if let Some(form) = &self.form {
            return form.bar_labels();
        }
        let new = match (&self.open, self.highlighted(shared)) {
            (Open::Nothing, Some(Item::Look(_))) => words::NEW_LOOK,
            (Open::Nothing, Some(Item::FontSet(_))) => words::NEW_FONT_SET,
            _ => return Vec::new(),
        };
        vec![(ROW_NEW, new.to_owned())]
    }

    fn letter(&self) -> char {
        'l'
    }

    /// The list, `looks` on a look or a font set and `looks-resources` on
    /// a color scheme or a pointer theme; a card and what is open on it;
    /// a detail; the new font set's form and what is open on it; or the
    /// search row while the person types in a list box's search. The
    /// shell answers the node of its own `?` search over the list.
    fn node(&self) -> &'static str {
        if let Some(form) = &self.form {
            return form.node();
        }
        if let Some(form) = &self.scheme {
            return form.node();
        }
        if self.naming.is_some() {
            return forms::set_name::NODE;
        }
        match &self.open {
            Open::Nothing if self.on_resource.get() => NODE_RESOURCES,
            Open::Nothing => NODE_LIST,
            Open::Card(c) => match &c.open {
                CardOpen::Typing(_) | CardOpen::Cell(_) => NODE_TYPING,
                CardOpen::List { list, .. } if list.filter().is_some_and(Search::typing) => {
                    NODE_SEARCH
                }
                CardOpen::List { .. } => NODE_CARD_LIST,
                CardOpen::Picker => NODE_SEARCH,
                CardOpen::Nothing | CardOpen::Missing { .. } => NODE_CARD,
            },
            Open::Detail { item, .. } => match item {
                Item::Scheme(_) => NODE_PALETTE,
                Item::Pointer(_) => NODE_POINTER,
                _ => NODE_FONT_SET,
            },
        }
    }

    fn draw(&self, shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
        self.seen.set(area);
        self.follow(shared);
        match (&self.form, &self.scheme, &self.naming) {
            (Some(form), ..) => forms::new_frit::draw(form, shared, frame, area, self.color),
            (None, Some(form), _) => forms::scheme_screens::draw(self, form, shared, frame, area),
            (None, None, Some(n)) => forms::set_name::draw(self, n, shared, frame, area),
            (None, None, None) => view::draw(self, shared, frame, area),
        }
    }

    fn update(&mut self, shared: &Shared, action: Action) -> Vec<Command> {
        self.act(shared, action).commands
    }

    /// Find's Enter goes to its item before anything open sees it; then a
    /// form or a question acts where it owns the action, and the list's
    /// own keys act on the rest, the only ones that act on a line of the
    /// list.
    fn act(&mut self, shared: &Shared, action: Action) -> Acted<Command> {
        self.start(shared);
        let out = if let Some(at) = act::found(&action) {
            act::go_to(self, shared, at);
            Acted::elsewhere(Vec::new())
        } else {
            match forms::update(self, shared, &action) {
                Some(out) => Acted::elsewhere(out),
                None => act::update(self, shared, action),
            }
        };
        self.follow(shared);
        if let Some(resource) = self.placed.take() {
            self.on_resource.set(resource);
        }
        out
    }

    /// F1's text: the full facts of what is highlighted, a card line's
    /// choices, a role's fonts and why each is not active, or a whole
    /// detail; on the new font set's form, what a font set is and what
    /// each role holds. Nothing while a name is typed, where F1 does
    /// nothing.
    fn full_text(&self, shared: &Shared) -> Option<String> {
        if self.naming.is_some() {
            return None;
        }
        match (&self.form, &self.scheme) {
            (Some(form), _) => forms::new_frit::full_text(form, shared),
            (None, Some(form)) => forms::scheme_screens::full_text(form, shared),
            (None, None) => view::full_text(self, shared),
        }
    }

    /// Every look, font set, color scheme and pointer theme, for Find.
    fn find_items(&self, shared: &Shared) -> Vec<FindItem> {
        let used = shared.fonts.used();
        list::items(shared)
            .iter()
            .enumerate()
            .map(|(index, item)| view::find_item(shared, item, index, used))
            .collect()
    }

    fn searchable(&self) -> Option<&dyn TabSearch> {
        Some(self)
    }

    /// The search of the open list box: a card line's, a role's on the
    /// new font set's form, or a color's in the color scheme editor.
    fn search(&self) -> Option<&Search> {
        if let Some(form) = &self.form {
            return form.search();
        }
        if let Some(forms::scheme::Form::Editing(ed)) = &self.scheme {
            return ed.list().and_then(ListBox::filter);
        }
        match &self.open {
            Open::Card(Card {
                open: CardOpen::List { list, .. },
                ..
            }) => list.filter(),
            _ => None,
        }
    }

    /// Keeps the shell's `?` search, so the list shows only its matches,
    /// and puts the highlight on the match it highlights. `None` lists
    /// every item again, with the highlight where it was.
    fn filtered(&mut self, shared: &Shared, search: Option<&Search>) {
        self.start(shared);
        self.filter = search.cloned();
        if let Some(h) = self.filter.as_ref().and_then(Search::highlighted) {
            self.highlight.set(h);
        }
        self.follow(shared);
        self.offset = view::settled_offset(self, shared, self.seen.get());
    }

    /// Highlights the font set `name`, or the look `name` where no font
    /// set has it, in the list, closing a card or a detail open over it.
    /// A name the list does not show, as one the kept filter leaves out,
    /// leaves the highlight where it is.
    fn show(&mut self, shared: &Shared, name: &str) {
        self.start(shared);
        let items = list::items(shared);
        let find = |want: &Item| items.iter().position(|i| i == want);
        let Some(at) = find(&Item::FontSet(name.to_owned()))
            .or_else(|| find(&Item::Look(name.to_owned())))
            .filter(|&at| self.filter.as_ref().is_none_or(|f| f.is_match(at)))
        else {
            return;
        };
        self.highlight.set(at);
        self.open = Open::Nothing;
        self.open_parts(shared);
        if let Some(filter) = self.filter.as_mut() {
            filter.highlight(at);
        }
        self.follow(shared);
        self.offset = view::settled_offset(self, shared, self.seen.get());
    }

    /// The list of looks, font sets, color schemes and pointer themes
    /// holds no field, and neither does the preview's box under the card
    /// beside it, which lists a scheme's colors or a theme's pointers. The
    /// card beside the list does. The font picker's list of fonts holds
    /// no field either. A scheme's detail lists its colors side
    /// by side, a row at a time, and those rows hold no field either.
    fn reading(&self, shared: &Shared, area: Rect) -> Reading {
        if self.form.is_some() || self.scheme.is_some() || self.naming.is_some() {
            return Reading::default();
        }
        let lists = match &self.open {
            Open::Nothing => {
                let panes = draw::Panes::of(area);
                std::iter::once(panes.list).chain(panes.preview).collect()
            }
            Open::Detail { item, top } => resources::detail(shared, item, shared.fonts.used())
                .map(|d| view::detail_swatches(&d, *top, area))
                .unwrap_or_default(),
            Open::Card(Card {
                open: CardOpen::Picker,
                ..
            }) => vec![picker::panes(area).list],
            Open::Card(_) => Vec::new(),
        };
        Reading {
            lists,
            ..Reading::default()
        }
    }

    /// Use the exact name and kind so a look and a font set can share
    /// a name. The regular set editor selects the first missing role.
    fn show_problem(&mut self, shared: &Shared, fix: &Fix) -> Vec<Command> {
        use vtium_config_core::fixes::Kind;

        self.start(shared);
        let items = list::items(shared);
        let target = match (&fix.kind, &fix.item) {
            (Kind::LookFontSetMissing, Some(name)) => Item::Look(name.clone()),
            (Kind::FontMissing, Some(name)) => Item::FontSet(name.clone()),
            _ => Item::Section,
        };
        if let Some(at) = items.iter().position(|i| *i == target) {
            act::go_to(self, shared, at);
        }
        let commands = match target {
            Item::FontSet(name) => forms::set_name::edit(self, shared, &name),
            Item::Look(_) => act::open(self, shared, Some(target)),
            _ => Vec::new(),
        };
        self.follow(shared);
        commands
    }

    /// The fix of the problem the open look's card or font set's detail
    /// shows: the look's or the set's fonts that are not active, that are
    /// not installed or that fail the trust rule. Nothing while a line's
    /// choices, the look's name or a form is open over the card or the list.
    fn fix(&self, shared: &Shared) -> Option<Fix> {
        if self.form.is_some() || self.scheme.is_some() || self.naming.is_some() {
            return None;
        }
        match &self.open {
            Open::Card(c) if matches!(c.open, CardOpen::Nothing | CardOpen::Missing { .. }) => {
                let look = list::look(shared.document().text(), &c.name)?;
                let set = card::font_set(shared, &look);
                missing::look_fix(shared.fonts.used(), &c.name, set.as_deref())
            }
            Open::Detail {
                item: Item::FontSet(name),
                ..
            } => missing::set_fix(shared.fonts.used(), name),
            _ => None,
        }
    }

    /// The highlighted look's font set at its size, in its color
    /// scheme's colors and through its vtlook, or the highlighted font
    /// set at vtium.conf's size, colors and vtlook, as a picture of the
    /// console where `p` turned it on, or the highlighted pointer theme's
    /// pointers, while the list is the screen. Nothing on a color scheme,
    /// and while a card, a detail or a form fills the viewer.
    ///
    /// References:
    /// - ADR-1403 D11, "The tabs' layouts", the Looks bullet's note of 2026-12-02: the preview is a picture drawn with the look.
    fn preview<'a>(&self, shared: &'a Shared) -> Option<Previewed<'a>> {
        if self.form.is_some() || self.scheme.is_some() || self.naming.is_some() {
            return None;
        }
        match &self.open {
            Open::Nothing => {}
            Open::Card(c) => return card_preview(self, shared, c),
            Open::Detail { .. } => return None,
        }
        let place = draw::Panes::of(self.seen.get()).place();
        if let Some(Item::Pointer(at)) = self.highlighted(shared) {
            let theme = &shared.found.pointers.get(at)?.path;
            return Some(Previewed {
                article: Default::default(),
                font: None,
                shows: Shows::Pointers { theme },
                in_document: None,
                place,
            });
        }
        let text = shared.document().text();
        let size = |s: Option<String>| {
            s.or_else(|| vtium_settings::setting(text, "font-size"))
                .and_then(|s| s.parse::<u32>().ok())
                .unwrap_or(0)
        };
        let (font, points, look) = match self.highlighted(shared)? {
            Item::Look(name) => {
                let look = list::look(text, &name)?;
                (
                    card::font_set(shared, &look),
                    size(look.size.clone()),
                    Some(look),
                )
            }
            Item::FontSet(name) => (Some(name), size(None), None),
            _ => return None,
        };
        let (font, in_document) = sample_font(shared, font);
        let shows = if self.picture {
            Shows::Font { detail: false }
        } else {
            Shows::Size {
                points,
                dpi: look.as_ref().map_or_else(
                    || vtium_config_core::preview::console_dpi(shared, shared.machine.dpi),
                    |l| sizes::dpi(shared, &l.name),
                ),
                colors: drawn::colors(shared, look.as_ref()),
                effect: drawn::effect(shared, look.as_ref()),
            }
        };
        Some(Previewed {
            article: if self.picture {
                Article::Standard
            } else {
                self.article
            },
            font,
            shows,
            in_document,
            place,
        })
    }
}

/// The console can only use a saved set. The picture helper can also
/// draw the draft by name with the text from the document.
fn sample_font(shared: &Shared, font: Option<String>) -> (Option<String>, Option<String>) {
    let draft = font
        .as_ref()
        .filter(|name| {
            shared
                .document()
                .content()
                .font_sets
                .kept
                .contains_key(*name)
        })
        .cloned();
    (font, draft)
}

/// The open card previews the look, or the highlighted font in the
/// picker. A size list asks for the cell and grid beside its highlight.
///
/// References:
/// - ADR-1201 D4, "Sizes, live on a vtium console": the preview follows the highlight in a look card's size list.
/// - ADR-1205 D7: a look offers the sizes its fonts supply.
/// - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "The screens": a look's card draws a sample in the look's font and colors, and the font picker a sample of the highlighted font.
fn card_preview<'a>(tab: &Looks, shared: &'a Shared, c: &Card) -> Option<Previewed<'a>> {
    let area = tab.seen.get();
    let text = shared.document().text();
    let look = list::look(text, &c.name)?;
    let size = match &c.open {
        CardOpen::List {
            list,
            line: Line::Size,
        } => card::choices(shared, &look, Line::Size).keep(list.highlight()),
        CardOpen::Nothing
        | CardOpen::Typing(_)
        | CardOpen::Cell(_)
        | CardOpen::List { .. }
        | CardOpen::Picker => look.size.clone(),
        CardOpen::Missing { .. } => return None,
    };
    let points = size
        .or_else(|| vtium_settings::setting(text, "font-size"))
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    let place = view::card_place(c, area, shared.console.graphics);
    let (font, in_document) = match &c.open {
        CardOpen::Picker => {
            let file = tab.picker(shared).sample_file()?;
            (Some(file.to_string_lossy().into_owned()), None)
        }
        _ => sample_font(shared, card::font_set(shared, &look)),
    };
    Some(Previewed {
        article: Default::default(),
        in_document,
        font,
        shows: Shows::Size {
            points,
            dpi: sizes::dpi(shared, &look.name),
            colors: drawn::colors(shared, Some(&look)),
            effect: drawn::effect(shared, Some(&look)),
        },
        place: Some(place),
    })
}

/// The `?` search over the list, by each item's name.
impl TabSearch for Looks {
    fn search_node(&self) -> &'static str {
        if self.on_resource.get() {
            NODE_RESOURCES
        } else {
            NODE_LIST
        }
    }
}

impl Searchable for Looks {
    fn fields(&self) -> &'static [&'static str] {
        vtium_config_widgets::contract::search(self.search_node())
    }

    fn count(&self) -> usize {
        self.names.borrow().len()
    }

    /// The highlighted item, where the search row opens.
    fn highlighted(&self) -> Option<usize> {
        Some(self.highlight.get())
    }

    fn text(&self, item: usize, field: usize) -> Option<Cow<'_, str>> {
        (field == 0)
            .then(|| self.names.borrow().get(item).cloned())
            .flatten()
            .map(Cow::Owned)
    }
}
