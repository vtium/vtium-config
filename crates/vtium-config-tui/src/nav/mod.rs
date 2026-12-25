//! The one navigation module: where the person is, and what each key and
//! click does there. The state holds the open tab, each tab's stack of
//! the levels open in it, the question over everything, the menu that is
//! open with its highlighted item and submenu, the search row, and the
//! sheets open over the tab ([`crate::sheets`]), the top last.
//!
//! For the node that is open, [`Nav::key`] looks up the key's row in the
//! compiled key table. It handles itself the rows that are the same
//! everywhere, Tab, Shift-Tab, the digits, the Alt letters, F10, `.`, Esc
//! on a level, a question's answers and a menu's keys, and answers with a
//! [`Step`] for the rest: an action for the open tab, or one for the
//! shell's own handler in [`crate::app::update`]. It never reads or
//! changes a tab's state: it asks a tab only for its name, its letter, its
//! node and its search.
//!
//! Ctrl+F is the one search key, and `?` does what it does. Where a list
//! box is open, the list box's own search opens over its choices; where
//! the tab's list in front of the person declares the search, the search
//! row opens over it; and elsewhere Find opens over every tab. Ctrl+F in
//! a search row opens Find with what was typed.
//!
//! The search over the open tab's list is the navigation state's. It
//! opens with the highlight on the item the list highlights, takes every
//! key of the search row, and goes back to that item when Ctrl+F or `?`
//! resumes a kept filter. A kept filter waits while the tab shows
//! something over the list that offers no search of its own, such as a
//! form, a card or a list box, so the keys and the search row there are
//! that level's, and acts again once the list is in front. The App hands
//! the tab the search after each key.
//!
//! References:
//! - ADR-1206 D3: one navigation module owns where the person is, the
//!   menus and the search row's state, and reads the compiled tables.
//! - ADR-1206 D4: the navigation module calls the tables and each tab's
//!   queries, and never a tab's state.
//! - ADR-1403 D11, "Alt letters", "The menus", "The mouse": the keys and
//!   clicks of the top row, the menus and the action bar.
//! - ADR-1403 D11, its note of 2026-12-02: Ctrl+F is the one search key,
//!   targeted where a list is in front, and `?` does what it does.

pub mod levels;
pub mod menus;

use ratatui_core::layout::Position;
use vtium_config_core::ui::Action;
use vtium_config_widgets::contract;
use vtium_config_widgets::frame::{Bar, Hit, MenuName, Places};
use vtium_config_widgets::input;
use vtium_config_widgets::keys::{Code, Key, Mods, Mouse};
use vtium_config_widgets::menu::{MenuHit, MenuPlaces, Pick};
use vtium_config_widgets::search::{Outcome, Search};

use crate::BoxTab;
use crate::menus::{Line, Submenu, Then};
use crate::sheets::{Act, Sheet};
use levels::Kind;
use menus::{Done, Open, Which};

/// A question over everything, such as "Delete the look big?": its words,
/// its node of the interface tree, the action a yes hands the tab, and the
/// action `[n]` hands it, where `[n]` does more than cancel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub text: String,
    pub node: &'static str,
    pub then: Action,
    pub no: Option<Action>,
}

/// The row whose action opens Find, where nothing in front offers the
/// search.
const FIND: &str = "ctrl-f.view";

/// What follows a key or a click once the navigation module has moved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// Nothing more.
    Nothing,
    /// The open tab's update takes the action.
    Tab(Action),
    /// The shell's own handler takes the action, such as Undo or Quit.
    Shell(Action),
    /// The shell carries out what a sheet asked for.
    Sheet(Act),
}

/// What the navigation module reads besides its own state: the tabs, for
/// their names, letters, nodes and searches, the lines of each menu, and
/// whether the screen is below the minimum size.
pub struct Here<'a> {
    pub tabs: &'a [BoxTab],
    /// The lines of a menu, which the menus build from the shared state.
    pub menu: &'a dyn Fn(Which) -> Vec<Line>,
    /// The lines of a submenu.
    pub submenu: &'a dyn Fn(Submenu) -> Vec<Line>,
    pub too_small: bool,
}

/// Where the person is.
#[derive(Clone, Debug, Default)]
pub struct Nav {
    tab: usize,
    /// For each tab, the levels the tab asked to open over it, the top
    /// last. Each tab keeps its own, so going back to a tab finds the
    /// place the person left.
    levels: Vec<Vec<&'static str>>,
    question: Option<Question>,
    /// Save anyway's question while the step its `[p]` or `[e]` started
    /// runs: the Problems list over it, or the person's editor. The shell
    /// takes it, to ask it again afterwards.
    parked: Option<Question>,
    menu: Option<Open>,
    search: Option<Search>,
    /// The sheets open over the tab, the top last: F1's help over the
    /// Problems list, say, or Find over a sheet.
    sheets: Vec<Sheet>,
}

impl Nav {
    /// The navigation state of `tabs` tabs, on the first with nothing
    /// open.
    pub fn new(tabs: usize) -> Nav {
        Nav {
            levels: vec![Vec::new(); tabs],
            ..Nav::default()
        }
    }

    /// The open tab's index.
    pub fn tab(&self) -> usize {
        self.tab
    }

    /// The levels open over the tab `tab`, the top last.
    pub fn levels(&self, tab: usize) -> &[&'static str] {
        self.levels.get(tab).map_or(&[], Vec::as_slice)
    }

    /// The question over everything, where one is open.
    pub fn question(&self) -> Option<&Question> {
        self.question.as_ref()
    }

    /// The open menu, where one is open.
    pub fn menu(&self) -> Option<&Open> {
        self.menu.as_ref()
    }

    /// The search over the tab's list, where one is open, whether it acts
    /// now or waits under what the tab opened over the list.
    pub fn search(&self) -> Option<&Search> {
        self.search.as_ref()
    }

    /// The search over the tab's list while it acts: while the person
    /// types in it, or while the tab's node in front declares the search
    /// and is not a list box. While the tab shows something over the list
    /// that offers no search of its own, such as a form or a card, or a
    /// list box with its own search, a kept filter waits, and the keys and
    /// the search row are that level's.
    pub fn live_search(&self, tabs: &[BoxTab]) -> Option<&Search> {
        let search = self.search.as_ref()?;
        let here = self.tab_node(tabs);
        let list_box = levels::listed(here, "ctrl-f.layer.list").is_some();
        (search.typing() || !contract::search(here).is_empty() && !list_box).then_some(search)
    }

    /// The sheets open over the tab, the top last.
    pub fn sheets(&self) -> &[Sheet] {
        &self.sheets
    }

    /// The sheet on top, to change.
    pub fn sheet_mut(&mut self) -> Option<&mut Sheet> {
        self.sheets.last_mut()
    }

    /// Every open sheet, to change, as Show changes reads its lines again
    /// after a change to the document.
    pub fn sheets_mut(&mut self) -> &mut [Sheet] {
        &mut self.sheets
    }

    /// Opens `sheet` over everything open, closing a menu, as a menu
    /// closes when the person turns to something else.
    pub fn open_sheet(&mut self, sheet: Sheet) {
        self.menu = None;
        self.sheets.push(sheet);
    }

    /// Closes the sheet on top.
    pub fn close_sheet(&mut self) {
        self.sheets.pop();
    }

    /// Closes every sheet, the search row and the levels open over the tab
    /// at `index`, and goes to that tab, as Find's Enter does.
    pub fn go_clear(&mut self, index: usize, tabs: usize) {
        self.sheets.clear();
        self.search = None;
        self.menu = None;
        if let Some(levels) = self.levels.get_mut(index) {
            levels.clear();
        }
        self.go_to(index, tabs);
    }

    /// The node of the interface tree the person is on: the question, the
    /// screen below the minimum size, the open menu or submenu, the search
    /// row, the level open at the top of the tab, or the tab's own node.
    pub fn node(&self, tabs: &[BoxTab], too_small: bool) -> &'static str {
        if self.question.is_none()
            && !too_small
            && let Some(menu) = &self.menu
        {
            return match menu.sub {
                Some(sub) => sub.which.node(),
                None => menu.which.node(),
            };
        }
        self.under_menu(tabs, too_small)
    }

    /// The node under the open menu: the node the person is on once the
    /// menu closes. More's menu lists what this node's action bar has no
    /// room for.
    pub fn under_menu(&self, tabs: &[BoxTab], too_small: bool) -> &'static str {
        if let Some(q) = &self.question {
            return q.node;
        }
        if too_small {
            return "any.too-small";
        }
        if let Some(sheet) = self.sheets.last() {
            return sheet.node();
        }
        if let Some(search) = self.live_search(tabs) {
            return if search.typing() {
                "any.search"
            } else {
                "any.filter"
            };
        }
        self.tab_node(tabs)
    }

    /// The node of the open tab with no menu, question or search over it:
    /// the level at the top of its stack, or the tab's own node.
    pub fn tab_node(&self, tabs: &[BoxTab]) -> &'static str {
        if let Some(top) = self.levels(self.tab).last() {
            return top;
        }
        tabs.get(self.tab).map_or("tui", |t| t.node())
    }

    /// Acts on `key` where the person is, and says what follows.
    pub fn key(&mut self, key: &Key, here: &Here<'_>) -> Step {
        let node = self.node(here.tabs, here.too_small);
        let kind = levels::kind(node);
        if kind == Kind::Menu {
            return self.menu_key(key, node, here);
        }
        // Ctrl+S opens Save's review from every tab, level and sheet that
        // has no row of its own for it, before the sheet, card or form
        // there sees the key
        if *key == Key::ctrl('s') && levels::saves_from(node) {
            return self.row(levels::SAVE, key, here);
        }
        // Ctrl+R opens History from the same places, over whatever is
        // open there
        if *key == Key::ctrl('r') && levels::history_from(node) {
            return self.open_history(here);
        }
        if let Some(step) = self.sheet_key(key, node) {
            return step;
        }
        if matches!(node, "any.search" | "any.filter")
            && let Some(step) = self.search_key(key, node, here)
        {
            return step;
        }
        // the top row's Alt letters act on a tab and on a card, form or
        // list open over it, and under a kept filter on the tab's list
        if matches!(kind, Kind::View | Kind::Layer)
            && let Some(letter) = key.alt_letter()
        {
            let at = if node == "any.filter" {
                self.tab_node(here.tabs)
            } else {
                node
            };
            return self.alt(letter, at, here);
        }
        let row = levels::row_for(node, key).or_else(|| {
            (node == "any.filter").then(|| levels::row_for(self.tab_node(here.tabs), key))?
        });
        let Some(row) = row else {
            return Step::Nothing;
        };
        self.row(row.id, key, here)
    }

    /// Acts on the row `id`, which a key or a button chose.
    fn row(&mut self, id: &'static str, key: &Key, here: &Here<'_>) -> Step {
        match id {
            "tab.view" => self.step_tab(true, here),
            "shift-tab.view" => self.step_tab(false, here),
            "1.view" | "2.view" | "3.view" | "4.view" | "5.view" | "6.view" => {
                if let Some(i) = id
                    .split('.')
                    .next()
                    .and_then(|d| d.parse::<usize>().ok())
                    .and_then(|d| d.checked_sub(1))
                    .filter(|&i| i < here.tabs.len())
                {
                    self.tab = i;
                }
                Step::Nothing
            }
            "alt-f.view" | "f10.view" => self.open_menu(Which::File, here),
            "alt-a.view" => self.open_menu(Which::Actions, here),
            "period.view" | "period.layer" => self.open_menu(Which::More, here),
            // a yes goes where its action's row goes: the tab's question
            // to the tab, a sheet's to the shell
            "y.question" | "y.question.system-font" | crate::live::USE_ANYWAY => {
                match self.question.take() {
                    Some(q) => self.row_of_item(q.then),
                    None => Step::Nothing,
                }
            }
            // a question's second answer that acts, as the install of a
            // system font that leaves the font not active
            crate::live::INSTALL_ONLY | crate::live::GO_TO_SET => {
                match self.question.take().and_then(|q| q.no) {
                    Some(no) => self.row_of_item(no),
                    None => Step::Nothing,
                }
            }
            // the quit question's answers are the shell's
            // and Ctrl+C on any question stops vtium-config at once, as it
            // does everywhere
            crate::app::keep::SAVE_THEN_QUIT | crate::app::keep::DISCARD | "ctrl-c.question" => {
                self.question = None;
                Step::Shell(Action::of(id))
            }
            "n.question" | "esc.question" | "esc.question.quit" | crate::save::BACK => {
                self.question = None;
                Step::Nothing
            }
            // Save anyway's `[p]` and `[e]` set the question aside for the
            // shell, which lists the problems or runs the editor and then
            // asks it again
            crate::save::PROBLEMS | crate::save::EDIT => {
                self.parked = self.question.take();
                Step::Shell(Action::of(id))
            }
            // a list box's Ctrl+F and `?` open its own search, which the
            // tab holds, as the list box reads the key `?`
            "ctrl-f.layer.list" => Step::Tab(Action::key(id, input::Key::Char('?'))),
            // Ctrl+F and `?` open the search row over the list in front,
            // and Find where nothing in front offers the search
            "ctrl-f.view.search" | "ctrl-f.layer.search" => self.search_here(here),
            _ if id.starts_with("esc.layer") => {
                if let Some(levels) = self.levels.get_mut(self.tab) {
                    levels.pop();
                }
                Step::Tab(Action::of(id))
            }
            _ => match crate::app::update::route(id) {
                crate::app::update::Route::Tab => Step::Tab(carrying(id, key)),
                _ => Step::Shell(Action::of(id)),
            },
        }
    }

    /// An Alt letter on the node `node`, a tab or a level open over one:
    /// File, Actions, the Problems list, or the tab whose letter it is,
    /// regardless of case. A level that lists the top row's rows keeps
    /// its place in its tab, so going back to that tab finds it open.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 11:
    ///   a key on the top row works at once, and a tab's key works from a
    ///   card or a form.
    fn alt(&mut self, letter: char, node: &'static str, here: &Here<'_>) -> Step {
        let listed = |name: &str| levels::top_row(node, name);
        match letter {
            'f' if listed("alt-f") => self.open_menu(Which::File, here),
            'a' if listed("alt-a") => self.open_menu(Which::Actions, here),
            'p' if listed("alt-p") => Step::Shell(Action::of("alt-p.view")),
            _ => {
                let to = here.tabs.iter().position(|t| {
                    t.letter().to_lowercase().eq(std::iter::once(letter)) && listed("alt-tab")
                });
                if let Some(i) = to {
                    self.tab = i;
                }
                Step::Nothing
            }
        }
    }

    fn step_tab(&mut self, next: bool, here: &Here<'_>) -> Step {
        let n = here.tabs.len();
        if n > 0 {
            self.tab = if next {
                (self.tab + 1) % n
            } else {
                (self.tab + n - 1) % n
            };
        }
        Step::Nothing
    }

    /// Opens the menu `which`, unless it has no item at all, as More's
    /// menu has none where every button fits.
    fn open_menu(&mut self, which: Which, here: &Here<'_>) -> Step {
        let lines = (here.menu)(which);
        if !lines.is_empty() {
            self.menu = Some(Open::new(which, &lines));
        }
        Step::Nothing
    }

    /// Opens File's menu with History's list open beside it, as Ctrl+R
    /// does from any screen, the newest snapshot highlighted. Esc then
    /// closes the list and the menu together.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/gaps.md, installing and
    ///   putting back 1: History in one step, from every screen.
    fn open_history(&mut self, here: &Here<'_>) -> Step {
        let lines = (here.menu)(Which::File);
        if let Some(open) = Open::with_sub(Which::File, &lines, Submenu::History, here.submenu) {
            self.menu = Some(open);
        }
        Step::Nothing
    }

    /// A key while a menu is open.
    fn menu_key(&mut self, key: &Key, node: &'static str, here: &Here<'_>) -> Step {
        let Some(mut open) = self.menu else {
            return Step::Nothing;
        };
        let lines = (here.menu)(open.which);
        let sub_lines = open
            .sub
            .map(|s| (here.submenu)(s.which))
            .unwrap_or_default();
        let Some(row) = levels::row_for(node, key) else {
            return Step::Nothing;
        };
        let done = match row.id {
            "updown.layer.menu" => {
                open.move_by(key.code == Code::Down, &lines, &sub_lines);
                Done::Stay
            }
            "leftright.layer.menu" if key.code == Code::Right => open.right(&lines, here.submenu),
            "leftright.layer.menu" => open.left(),
            "esc.layer.menu" => open.escape(),
            "f10.layer.menu" => Done::Closed,
            id if id.starts_with("enter.layer.menu") => open.enter(&lines, here.submenu),
            id if id.starts_with("letters.layer.menu") => match key.typed() {
                Some(c) if open.sub.is_none() => open.letter(c, &lines, here.submenu),
                _ => Done::Stay,
            },
            // the keys that quit, and the rows that do nothing in a menu,
            // Ctrl+Z and Ctrl+Y among them
            id => {
                self.menu = Some(open);
                return match crate::app::update::route(id) {
                    crate::app::update::Route::Tab => Step::Nothing,
                    _ => Step::Shell(Action::of(id)),
                };
            }
        };
        self.after_menu(open, done, here)
    }

    /// What follows a menu's key or click.
    fn after_menu(&mut self, mut open: Open, done: Done, here: &Here<'_>) -> Step {
        match done {
            Done::Stay => {
                self.menu = Some(open);
                Step::Nothing
            }
            Done::Closed => {
                self.menu = None;
                Step::Nothing
            }
            Done::Beside(which) => {
                open = Open::new(which, &(here.menu)(which));
                self.menu = Some(open);
                Step::Nothing
            }
            Done::Chose(then) => {
                self.menu = None;
                match then {
                    // More's items are the bar's buttons, which do what
                    // their keys do on the screen under the menu
                    Then::Act(action) if open.which == Which::More => self.press(action.row, here),
                    Then::Act(action) => self.row_of_item(action),
                    Then::Sub(_) | Then::Nothing => Step::Nothing,
                }
            }
        }
    }

    /// A menu item's action, which goes where its row's action goes.
    fn row_of_item(&self, action: Action) -> Step {
        match crate::app::update::route(action.row) {
            crate::app::update::Route::Tab => Step::Tab(action),
            _ => Step::Shell(action),
        }
    }

    /// Does what the row `id`'s first key does where the person is, as a
    /// click on a button of the action bar does.
    fn press(&mut self, id: &str, here: &Here<'_>) -> Step {
        let key =
            contract::row(id).and_then(|r| Key::named(r.key.split(", ").next().unwrap_or(r.key)));
        match key {
            Some(key) => self.key(&key, here),
            None => Step::Nothing,
        }
    }

    /// Ctrl+F, or `?`, where no list box is open and no search row acts:
    /// the search row over the tab's list in front, where its node's
    /// `search` column names fields and the tab offers its search, or
    /// else Find over every tab. A sheet in front offers no search of its
    /// own, so Find opens over it.
    fn search_here(&mut self, here: &Here<'_>) -> Step {
        let node = self.tab_node(here.tabs);
        let list = here.tabs.get(self.tab).and_then(|t| t.searchable());
        match list {
            Some(list) if self.sheets.is_empty() && !contract::search(node).is_empty() => {
                self.search = Some(Search::open(list, list.highlighted()));
                Step::Nothing
            }
            _ => Step::Shell(Action::of(FIND)),
        }
    }

    /// A description can move a file to a different group. Match the
    /// entry against the new order and follow the tab's selected file.
    pub(crate) fn described(&mut self, tabs: &[BoxTab], shared: &vtium_config_core::ui::Shared) {
        let Some(search) = &self.search else {
            return;
        };
        let Some(list) = tabs.get(self.tab).and_then(|t| t.described_list(shared)) else {
            return;
        };
        let mut next = Search::open(list, list.highlighted());
        for c in search.entry().chars() {
            next.key(&Key::char(c));
        }
        if !search.typing() {
            next.key(&Key::plain(Code::Enter));
        }
        self.search = Some(next);
    }

    /// Closes the `?` search and clears its filter, as when the person
    /// leaves the tab it filters.
    pub fn close_search(&mut self) {
        self.search = None;
    }

    /// A key on the sheet on top, while nothing is over it: what the sheet
    /// asks for, or `None` for a key the sheet leaves to its row.
    fn sheet_key(&mut self, key: &Key, node: &'static str) -> Option<Step> {
        let sheet = self.sheets.last_mut().filter(|s| s.node() == node)?;
        match sheet.key(key, levels::row_for(node, key)) {
            Act::Pass => None,
            Act::Stay => Some(Step::Nothing),
            Act::Close => {
                self.sheets.pop();
                Some(Step::Nothing)
            }
            act => Some(Step::Sheet(act)),
        }
    }

    /// A key while the search row is open: the row's own keys, or `None`
    /// for a key the row leaves to the list.
    fn search_key(&mut self, key: &Key, node: &'static str, here: &Here<'_>) -> Option<Step> {
        // Ctrl+C quits from the search row as from everywhere
        if *key == Key::ctrl('c') {
            return Some(Step::Shell(Action::of("ctrl-c.any")));
        }
        let search = self.search.as_mut()?;
        // Ctrl+F while typing opens Find with what was typed; with the
        // filter kept, it puts the cursor back in the entry, as `?` does
        let key = match (*key == Key::ctrl('f'), search.typing()) {
            (true, true) => return Some(Step::Shell(Action::of("ctrl-f.typing.search"))),
            (true, false) => Key::char('?'),
            (false, _) => *key,
        };
        match search.key(&key) {
            Outcome::Closed => {
                self.search = None;
                Some(Step::Nothing)
            }
            Outcome::Ignored if node == "any.search" => Some(Step::Nothing),
            Outcome::Ignored => None,
            // the list moved its highlight while the filter was kept, and
            // the entry resumes from there
            Outcome::Resumed => {
                let list = here.tabs.get(self.tab).and_then(|t| t.searchable());
                if let Some(item) = list.and_then(|l| l.highlighted()) {
                    search.highlight(item);
                }
                Some(Step::Nothing)
            }
            Outcome::Typed | Outcome::Moved | Outcome::Kept => Some(Step::Nothing),
        }
    }

    /// Acts on a click at `at`, which the frame's `places` and the open
    /// menu's `menu` say what it hits. A click in the viewer goes to the
    /// open tab as its row of a click, with the screen's cell, which the
    /// tab lays out against the viewer it was drawn in.
    pub fn click(
        &mut self,
        at: Position,
        places: &Places,
        bar: &Bar,
        menu: Option<&MenuPlaces>,
        here: &Here<'_>,
    ) -> Step {
        let node = self.node(here.tabs, here.too_small);
        match levels::kind(node) {
            Kind::Menu => return self.menu_click(at, places, menu, here),
            Kind::Question | Kind::TooSmall => return Step::Nothing,
            _ => {}
        }
        // a click on the sheet on top is the sheet's, and one elsewhere in
        // the viewer reaches nothing under it
        if let Some(sheet) = self.sheets.last_mut() {
            let placed = sheet.place(&places.regions);
            let on = placed.inner.contains(at)
                || placed.frame.as_ref().is_some_and(|f| f.area().contains(at));
            if on {
                return match sheet.click(at, &placed) {
                    Act::Pass | Act::Stay => Step::Nothing,
                    Act::Close => {
                        self.sheets.pop();
                        Step::Nothing
                    }
                    act => Step::Sheet(act),
                };
            }
            if places.regions.viewer.contains(at) {
                return Step::Nothing;
            }
        }
        // the top row's clicks act on a tab and on a level open over it,
        // and under a kept filter on the tab's list, as its keys do
        let top = if node == "any.filter" {
            self.tab_node(here.tabs)
        } else {
            node
        };
        let listed = |name: &str| levels::top_row(top, name);
        match places.hit(at) {
            Some(Hit::Menu(name)) if listed("click-menu") => self.open_menu(which_of(name), here),
            Some(Hit::Tab(i)) if listed("click-tab") && i < here.tabs.len() => {
                self.tab = i;
                Step::Nothing
            }
            // a click on the problems count does what Alt+P does
            Some(Hit::Problems) if listed("click-facts") => Step::Shell(Action::of("alt-p.view")),
            Some(Hit::NotSaved) if listed("click-facts") => {
                Step::Shell(Action::of("click-facts.view"))
            }
            Some(Hit::More) => self.open_menu(Which::More, here),
            Some(Hit::Menu(_) | Hit::Tab(_) | Hit::NotSaved | Hit::Problems) => Step::Nothing,
            Some(Hit::Button(i)) => match bar.buttons.get(i).and_then(|b| b.action) {
                Some(id) => self.press(id, here),
                None => Step::Nothing,
            },
            None => {
                // a click reaches the list under a kept filter, as a key does
                let under = (node == "any.filter").then(|| self.tab_node(here.tabs));
                self.viewer_click(at, places, node, under)
            }
        }
    }

    /// A click in the viewer, which goes to the open tab as the first row
    /// of a click that `node` hands the tab, or else `under`'s.
    fn viewer_click(
        &mut self,
        at: Position,
        places: &Places,
        node: &'static str,
        under: Option<&'static str>,
    ) -> Step {
        let viewer = places.regions.viewer;
        if !viewer.contains(at) {
            return Step::Nothing;
        }
        let click_row = |id: &str| {
            contract::node(id).and_then(|n| {
                n.rows()
                    .filter(|r| r.supported && r.key.starts_with("Click"))
                    .find(|r| crate::app::update::route(r.id) == crate::app::update::Route::Tab)
            })
        };
        let row = click_row(node).or_else(|| under.and_then(click_row));
        match row {
            Some(row) => Step::Tab(Action::key(
                row.id,
                input::Key::Mouse(input::Mouse {
                    button: input::Button::Press(0),
                    col: usize::from(at.x),
                    row: usize::from(at.y),
                }),
            )),
            None => Step::Nothing,
        }
    }

    fn menu_click(
        &mut self,
        at: Position,
        places: &Places,
        menu: Option<&MenuPlaces>,
        here: &Here<'_>,
    ) -> Step {
        let Some(mut open) = self.menu else {
            return Step::Nothing;
        };
        let lines = (here.menu)(open.which);
        let hit = menu.map_or(MenuHit::Outside, |m| m.hit(at));
        let done = match hit {
            MenuHit::Item(Pick::Item(i)) => open.click_item(i, &lines, here.submenu),
            MenuHit::Item(Pick::Sub(i)) => open.click_sub(i, here.submenu),
            MenuHit::Inside => Done::Stay,
            // a click on the other menu's name opens it in this one's place
            MenuHit::Outside => match places.hit(at) {
                Some(Hit::Menu(name)) if which_of(name) != open.which => {
                    Done::Beside(which_of(name))
                }
                _ => Done::Closed,
            },
        };
        self.after_menu(open, done, here)
    }

    /// Opens the level `node` over the open tab, as the tab asked.
    pub fn open_level(&mut self, node: &'static str) {
        if let Some(levels) = self.levels.get_mut(self.tab) {
            levels.push(node);
        }
    }

    /// Closes the level at the top of the open tab, as the tab asked.
    pub fn close_level(&mut self) {
        if let Some(levels) = self.levels.get_mut(self.tab) {
            levels.pop();
        }
    }

    /// Asks `question` over everything, a yes handing the tab `then`.
    pub fn ask(&mut self, text: String, then: Action) {
        self.ask_on("any.question.confirm", text, then);
    }

    /// Asks `question` as the question node `node`, such as Edit as text's
    /// question to edit again, a yes handing `then` to whoever acts on its
    /// row.
    pub fn ask_on(&mut self, node: &'static str, text: String, then: Action) {
        self.menu = None;
        self.question = Some(Question {
            text,
            node,
            then,
            no: None,
        });
    }

    /// Closes the question that is open, with no answer.
    pub fn drop_question(&mut self) {
        self.question = None;
    }

    /// The question that Save anyway's `[p]` or `[e]` set aside, which the
    /// shell asks again once the step it started is done.
    pub fn take_parked(&mut self) -> Option<Question> {
        self.parked.take()
    }

    /// Asks `question` again, as it was asked before.
    pub fn ask_again(&mut self, question: Question) {
        self.menu = None;
        self.question = Some(question);
    }

    /// Asks `question` as the question node `node`, a yes handing `then`
    /// and `[n]` handing `no` to whoever acts on its row.
    pub fn ask_with(&mut self, node: &'static str, text: String, then: Action, no: Action) {
        self.ask_on(node, text, then);
        if let Some(q) = &mut self.question {
            q.no = Some(no);
        }
    }

    /// Goes to the tab at `index`.
    pub fn go_to(&mut self, index: usize, tabs: usize) {
        if index < tabs {
            self.tab = index;
        }
    }
}

/// The action of the row `id` for `key`: a key a row takes as it is, such
/// as a letter typed or a digit, travels with the action.
fn carrying(id: &'static str, key: &Key) -> Action {
    match old_key(key) {
        Some(k) => Action::key(id, k),
        None => Action::of(id),
    }
}

/// `key` in the older key type that vtium-config-core's action carries,
/// where that type has the key.
fn old_key(key: &Key) -> Option<input::Key> {
    use input::Key as K;
    let ctrl = key.mods.contains(Mods::CTRL);
    Some(match key.code {
        Code::Up => K::Up,
        Code::Down => K::Down,
        Code::Left => K::Left,
        Code::Right => K::Right,
        Code::Home => K::Home,
        Code::End => K::End,
        Code::PageUp => K::PageUp,
        Code::PageDown => K::PageDown,
        Code::Enter => K::Enter,
        Code::Tab if key.mods.contains(Mods::SHIFT) => K::BackTab,
        Code::Tab => K::Tab,
        Code::Backspace => K::Backspace,
        Code::Escape => K::Escape,
        Code::Char('c') if ctrl => K::Interrupt,
        Code::Char(c) if ctrl => K::Ctrl(c),
        Code::Char(c) if !key.mods.contains(Mods::ALT) => K::Char(c),
        _ => return None,
    })
}

fn which_of(name: MenuName) -> Which {
    match name {
        MenuName::File => Which::File,
        MenuName::Actions => Which::Actions,
    }
}

/// A mouse report in the shell's terms: a press of the left button, at
/// its cell, or `None` for anything else, which the TUI does not read.
pub fn pressed(mouse: &Mouse) -> Option<Position> {
    match mouse.button {
        input::Button::Press(0) => Some(Position::new(
            u16::try_from(mouse.col).unwrap_or(u16::MAX),
            u16::try_from(mouse.row).unwrap_or(u16::MAX),
        )),
        _ => None,
    }
}
