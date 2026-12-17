//! The seams between the TUI's shell and its tabs. Every tab implements
//! [`Tab`], and the shell holds the six tabs as `Box<dyn Tab<S, A, C>>`, so
//! it reaches a tab only through the trait and names no tab's crate. A tab
//! gains a shared behaviour by implementing that behaviour's own small
//! trait: [`Searchable`] for the `?` search over its list, and [`Choices`]
//! for the list box under a line with choices. Each trait gives default
//! methods, so a tab writes only what differs from them.
//!
//! The trait names the shared state, the action and the commands through
//! the type parameters `S`, `A` and `C`, because this crate sits below the
//! crate that defines them. The shared state also names, through
//! [`Previews`], the type a tab's preview is, so the shell asks the open
//! tab what to preview through the trait as it asks everything else, and
//! through [`Fixes`] the type a problem's fix is, so the shell asks the
//! open tab for the fix of the problem its screen shows.
//!
//! The shell owns the `?` search. Its navigation state holds the one
//! search component and draws its row, opened only where the node's
//! `search` column names fields. The tab hands the component its items and
//! fields through [`Searchable`], and the shell hands the tab the matches
//! after each key through [`Tab::filtered`]. A list box's own search lives
//! in the list box (ADR-1206 D8), and [`Tab::search`] gives it to the shell
//! to draw.
//!
//! References:
//! - ADR-1206 D9: the shell and the tabs are crates joined by traits with
//!   default methods, and the shell holds the tabs as trait objects.
//! - ADR-1206 D2: a tab's update takes an action and returns commands,
//!   and its view draws from the model without changing it.
//! - ADR-1206 D4: the navigation module asks each tab for its node, the
//!   full text behind its highlighted line and the items Find searches.
//! - ADR-1206 D3: the navigation state holds the search, and each tab
//!   keeps the indexes that match.
//! - ADR-1206 D3, "The navigation module owns F1's help and Find": F1's
//!   list of every key of a screen is the Help tab's topic for that tab.
//! - ADR-1403 D11, "The menus": Actions › Install as a system font… acts
//!   on a font of the person's own, and is greyed out elsewhere.
//! - ADR-1201 D4: the Fonts, Looks and Effects tabs preview a font or an
//!   effect as a picture of the console.
//! - ADR-1403 D11, "Problems and their fixes": a look's card, a font set's
//!   detail and a setting's row that show a problem offer `[f] Fix`.
//! - The UI spec's every-screen.md, rule 14: a field is a label and its
//!   value, and a list's line, a heading, a title, a hint and a chain are
//!   none, so [`Tab::reading`] tells the player's field read what the
//!   screen alone does not.

mod choices;
mod fixes;
mod previews;
mod search;

pub use choices::Choices;
pub use fixes::{FIX_ROWS, Fixes};
pub use previews::Previews;
pub use search::{Haystack, Searchable};

use ratatui_core::layout::{Position, Rect};
use ratatui_core::terminal::Frame;

use crate::contract::{self, Row};
use crate::roles::Role;

/// What every tab of the TUI answers. `S` is the shared state every tab
/// reads, `A` the action the navigation module hands the open tab, and `C`
/// a command the tab's update returns.
pub trait Tab<S: Previews + Fixes, A, C> {
    /// The tab's name on the top row, such as `Fonts`.
    fn name(&self) -> &'static str;

    /// The letter that, with Alt, goes to the tab, such as `n` for Fonts.
    /// The top row draws it bold and underlined in the tab's name.
    fn letter(&self) -> char;

    /// The node of the interface tree the tab is on: the tab's own node,
    /// or the level open in it, such as `fonts` or `fonts.font`.
    fn node(&self) -> &'static str;

    /// Draws the tab into `area`, the viewer's region that the frame gives
    /// it, from `shared` and the tab's own state. Drawing changes nothing:
    /// a selection the view needs to scroll comes from the tab's state.
    fn draw(&self, shared: &S, frame: &mut Frame<'_>, area: Rect);

    /// How many rows from the top of `area` the tab's lines take, as it
    /// stands, where they end above the area's foot, such as a font's
    /// detail shorter than the viewer. A sheet the shell opens over the
    /// tab then starts under those rows, so it covers none of them. Where
    /// the area has no room for both, the shell draws the tab in the rows
    /// above the sheet, and the tab cuts its last line there with `…`. A
    /// tab that fills its area answers `None`, and a sheet opens over it.
    fn rows_taken(&self, _shared: &S, _area: Rect) -> Option<u16> {
        None
    }

    /// Acts on `action`, which the navigation module read from the key
    /// table's row for the key, and returns what follows: effects for the
    /// loop, changes to `shared`, and requests to the navigation module.
    /// The tab changes only its own state here, and `shared` through the
    /// commands it returns.
    fn update(&mut self, shared: &S, action: A) -> Vec<C>;

    /// Acts on `action` as [`Tab::update`] does, and says whether the
    /// action acted on the highlighted line of the tab's list, as Enter
    /// and Space do, rather than only moving the highlight, changing what
    /// the tab shows, such as `p`'s picture, or doing nothing. The shell
    /// calls this in place of `update`, and closes a kept `?` filter once
    /// the tab acted on a line it found. A tab with no search answers that
    /// it acted on no line.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 12:
    ///   a search's filter closes once the person acts on a line it found.
    fn act(&mut self, shared: &S, action: A) -> Acted<C> {
        Acted::elsewhere(self.update(shared, action))
    }

    /// The rows a key line and F1's list of keys show on the tab's node,
    /// in order of priority, from the compiled tables.
    fn key_line(&self) -> Vec<&'static Row> {
        contract::labelled(self.node())
    }

    /// The buttons of the action bar on the tab's node, in order of
    /// priority, from the compiled tables, as they stand on `shared`. The
    /// bar leaves out the lowest first where they do not fit.
    fn bar(&self, _shared: &S) -> Vec<&'static Row> {
        contract::buttons(self.node())
    }

    /// The labels the tab gives its buttons on `shared` in place of their
    /// rows' own, by the row's id, such as `Activate needed (3)` for
    /// `shift-a.view.fonts`. A tab whose buttons say what their rows say
    /// gives none.
    fn bar_labels(&self, _shared: &S) -> Vec<(&'static str, String)> {
        Vec::new()
    }

    /// The names the More menu gives the tab's buttons on `shared` where
    /// the bar's label is a shorter one, by the row's id, such as
    /// `Activate needed fonts (3)` for the bar's `Activate needed (3)`. A
    /// tab whose bar says each name in full gives none.
    fn more_labels(&self, _shared: &S) -> Vec<(&'static str, String)> {
        Vec::new()
    }

    /// The items the tab adds to the Actions menu, after the menu's own.
    /// A tab adds none unless it has an action of its own there.
    fn menu_items(&self, _shared: &S) -> Vec<MenuItem<A>> {
        Vec::new()
    }

    /// The full text behind the highlighted line, where the screen cut it
    /// to one line, which F1 opens. A tab that cuts no line has none.
    fn full_text(&self, _shared: &S) -> Option<String> {
        None
    }

    /// The items of the tab that Ctrl+F's Find searches. A tab that Find
    /// does not search has none.
    fn find_items(&self, _shared: &S) -> Vec<FindItem> {
        Vec::new()
    }

    /// The tab's `?` search, where the tab implements [`Searchable`]: such
    /// a tab answers `Some(self)`. A tab that offers no search answers
    /// `None`, and `?` then reaches no list in it.
    fn searchable(&self) -> Option<&dyn Searchable> {
        None
    }

    /// The search of the tab's open list box, while one is open or its
    /// filter is kept, which the shell draws where the frame puts the
    /// search row. A tab with no list box open answers `None`; the `?`
    /// search over the tab's own list is the shell's.
    fn search(&self) -> Option<&crate::search::Search> {
        None
    }

    /// Hands the tab the shell's `?` search over its list after each key
    /// that changed it: what matches, the highlighted match, the entry and
    /// whether the person still types in it. The tab keeps the copy and
    /// lists only the items that match, with the highlight on the one the
    /// search highlights. `None` clears the filter, and the tab lists every
    /// item again. A tab that offers no search ignores it.
    fn filtered(&mut self, _shared: &S, _search: Option<&crate::search::Search>) {}

    /// Highlights the item named `name`, as another tab or Find asked when
    /// it sent the person here, such as a look's font set shown in the
    /// Fonts tab. A tab with no item of that name leaves its highlight
    /// where it is.
    fn show(&mut self, _shared: &S, _name: &str) {}

    /// The groups over each line named `name`, where a closed group
    /// holds one of them: for each such line, every group over it from
    /// the list's first level in, by the names their own lines show, and
    /// whether each is closed, such as the Fonts tab's `Bitmap`, open,
    /// and its class `Built into vtium`, closed, over the font
    /// `vtium-builtin`. Two lines in the same groups count once. A step
    /// that reaches the line by its name goes to the outermost group and
    /// down from each group to the next under it, opening each closed
    /// one on its way with Right, as a person opens a group to reach what
    /// is inside it. Two answers name two lines in different groups, and
    /// the step cannot tell which one it names. A tab with no such line,
    /// a line in no closed group, or no groups at all answers none.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 13:
    ///   a line inside a closed group opens the group.
    fn closed_over(&self, _shared: &S, _name: &str) -> Vec<Vec<Group>> {
        Vec::new()
    }

    /// What the tab previews on `shared` and where: a font or an effect
    /// as the shared state's [`Previews::Preview`] names it. A tab that
    /// previews nothing, or nothing now, answers `None`.
    fn preview<'a>(&self, _shared: &'a S) -> Option<S::Preview<'a>> {
        None
    }

    /// The cards that follow the tab's preview on `shared`, each a
    /// picture of its own in its place, such as the Fonts tab's script
    /// cards after a font's sample characters. A tab shows none by
    /// default.
    fn cards(&self, _shared: &S) -> S::Cards {
        S::Cards::default()
    }

    /// The lines of F1's list of every key of the screen on `node`, laid
    /// out `width` columns wide, each with the role it is drawn in, where
    /// the tab gives a topic for that screen: the Help tab answers for the
    /// node of every tab and of each level open over one. Every other tab
    /// answers `None`, and the shell lists the node's keys itself.
    fn keys_help(&self, _node: &'static str, _width: u16) -> Option<Vec<(String, Role)>> {
        None
    }

    /// The font file from the person's own folders that the tab
    /// highlights, which Actions › Install as a system font… copies into
    /// the system's fonts folder. A tab that highlights no such file
    /// answers `None`, and the menu greys the item out.
    fn own_font(&self, _shared: &S) -> Option<std::path::PathBuf> {
        None
    }

    /// The fix of the problem the tab's screen shows on `shared`, such as
    /// the fonts a look's card says are not active, which `[f] Fix` plays.
    /// The action bar offers `[f] Fix` only while the tab answers one, and
    /// the shell, not the tab, plays it, as the Problems list's line plays
    /// its fix. A tab whose screen shows no problem answers `None`.
    fn fix(&self, _shared: &S) -> Option<S::Fix> {
        None
    }

    /// What the player's field read cannot tell from the screen the tab
    /// draws in `area`, as it stands: where the tab draws a list, and
    /// where a field shows an empty value. A tab that draws neither
    /// answers the default, which leaves the read to the screen alone.
    fn reading(&self, _shared: &S, _area: Rect) -> Reading {
        Reading::default()
    }
}

/// What a tab tells the player's field read about its screen. A list's
/// line names one thing and its state in columns, as a field shows its
/// label and its value, so the screen alone cannot tell a list from a
/// card. A field whose value is empty shows its label alone, as a
/// heading shows its words, so the screen alone cannot tell the two
/// apart either.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    /// The parts of the tab's area that hold no field: a list, whose
    /// lines each name one thing, or a diagram, such as the Flow tab's
    /// routes. The field read takes no line that starts there.
    pub lists: Vec<Rect>,
    /// The first cell of each label whose field shows an empty value.
    pub empty: Vec<Position>,
}

/// What a tab did with an action, as [`Tab::act`] answers: the commands
/// its update returns, and whether it acted on the highlighted line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Acted<C> {
    pub commands: Vec<C>,
    /// Whether the action acted on the highlighted line of the list.
    pub on_line: bool,
}

impl<C> Acted<C> {
    /// An action that acted on the highlighted line, with its commands.
    pub fn on_line(commands: Vec<C>) -> Acted<C> {
        Acted {
            commands,
            on_line: true,
        }
    }

    /// An action that acted on no line: one that moved the highlight,
    /// changed what the tab shows, acted on the tab as a whole, or did
    /// nothing, with its commands.
    pub fn elsewhere(commands: Vec<C>) -> Acted<C> {
        Acted {
            commands,
            on_line: false,
        }
    }
}

/// A group of a tab's list over a line, as [`Tab::closed_over`] names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// The name the group's own line shows, such as `Symbols and glyphs`.
    pub name: String,
    /// Whether the group is closed, so the lines under it show only once
    /// it opens.
    pub closed: bool,
}

/// An item a tab adds to the Actions menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItem<A> {
    /// The item's name, such as `Install as a system font`.
    pub label: String,
    /// The item's letter inside the open menu, drawn bold and underlined.
    pub letter: Option<char>,
    /// The key that does the same outside the menu, in the bar's form,
    /// which the menu's column of shortcuts writes bare.
    pub shortcut: Option<&'static str>,
    /// The action that choosing the item hands the tab.
    pub action: A,
    /// Why the item cannot act here, shown beside it greyed out. `None`
    /// where it can act.
    pub greyed: Option<String>,
}

/// An item that Find lists among its matches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FindItem {
    /// The item's name, which the search matches.
    pub name: String,
    /// The item's description, which the search also matches, where the
    /// item has one.
    pub description: Option<String>,
    /// Where the item lives, such as `Fonts` or `Settings › Fonts and text`.
    pub place: String,
    /// One fact about the item, shown beside it.
    pub fact: String,
    /// The tab's own index of the item, by which the tab highlights it
    /// when the person goes to the match.
    pub index: usize,
}
