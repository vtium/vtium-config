//! What one step of a macro does to the TUI: the keys it presses, one at a
//! time with the TUI at rest before each, and the one check it makes,
//! `Expect At`.
//!
//! A key step and `Type` become keys at once. A `Click` finds its label
//! ([`super::label`]) and becomes the keys that reach it. A label the
//! screen does not show anywhere is reached as a person reaches it. Where
//! the open tab says that the line lies inside closed groups
//! (`Tab::closed_over`), the highlight goes to the outermost group over
//! the line, then moves down from each group to the next one under it,
//! and Right opens each closed one on its way, until the highlight moves
//! down onto the line. So a group is looked for only under its own
//! parent, and a group's name that another group shares cannot mislead
//! the step. Where the tab names two such lines in different groups, the
//! step cannot tell which one it names, and fails. Otherwise the label is
//! brought into sight, where the viewer has a highlighted line or a
//! highlighted box: PgDn moves the highlight a page at a time through
//! the list, and once the list ends, PgUp moves it back to the list's
//! start, until a line or a box of the viewer begins with the label. Only
//! the viewer counts then, because what the action bar offers can follow
//! the highlighted line. Where a page key moves nothing, one Down or Up
//! tells the list's end from a list that does not page, which then
//! scrolls a line at a time. `Choose` and `Choose … For` look for their
//! labels the same way, the latter for a line alone. A label on a
//! line or a box of the viewer, or a menu item with no letter, is reached
//! by moving the highlight one key at a time, reading the screen again
//! after each, until the highlight is on the label. The highlight that
//! stops moving before it gets there fails the step.
//!
//! `Choose "LABEL"` presses a menu item or a button as a click does, and
//! on a line or a box of the viewer moves the highlight there and
//! presses Enter. While a list box is open, LABEL is one of its rows,
//! which the highlight moves to, scrolling the list, before Enter. `Choose "VALUE" For "FIELD"` moves the highlight to the
//! line FIELD and reads it. On a line that shows its choices marked ●
//! and ○, Right or Left move toward VALUE. Where the line draws a cursor
//! of its own among them, underlined, the cursor moves and Enter then
//! sets the choice under it; elsewhere Right and Left move ● itself, and
//! the step ends once ● is on VALUE. On any other line, Enter opens the
//! line's choices: in a list box, the highlight moves to the choice,
//! marked ● or ○, that begins with VALUE, never to a grey row the list
//! box draws under a choice, and Enter picks it; otherwise the choices are lines of the viewer, and VALUE is
//! chosen as `Choose "VALUE"` chooses a line.
//! `Erase` presses Backspace while text is being typed: once for each
//! character of a search row's entry, which the TUI's state holds, and
//! elsewhere until a Backspace changes nothing on the screen, which
//! happens once the text is empty.
//!
//! References:
//! - ADR-1208 D3: the player waits until the TUI rests before each step,
//!   and a click acts through the keys a person would press: a menu
//!   item's letter, a button's key, a tab's Alt letter, or Up and Down
//!   until the line is highlighted, Left and Right for a box in the Flow
//!   tab. A greyed item is pressed all the same.
//! - ADR-1208 D2: what each step does, and `Expect At`.
//! - ADR-1518 D1: a macro acts, with `Expect At` as its one check.
//! - ADR-1516 D3: `Choose`, `Choose … For` and `Erase`, which the player
//!   resolves from the TUI's state through the label finder.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 13:
//!   Highlight, Choose and Set find a line below the screen's edge, and a
//!   line inside a closed group opens the group, so no task searches or
//!   grows the terminal only to reach a line.

use vtium_config_macro::{Character, Expectation, Key as MacroKey, KeyPress, KeyStep, Step};
use vtium_config_widgets::keys::Event as Input;
use vtium_config_widgets::menu::Pick;
use vtium_config_widgets::tab::Group;

use super::label::{self, Among, Choice, Found, Listed, Place, Screen, begins};
use super::words;
use crate::app::{App, Event};
use crate::nav::levels::{self, Kind};

/// The most keys one `Click` presses to move a highlight, or to scroll
/// its label into sight, so a list that never reaches its label cannot
/// hold a run forever. A scroll moves a page with each key, so the bound
/// covers lists of thousands of lines.
const SEEK_MAX: usize = 500;

/// The most Backspaces one `Erase` presses where the screen is its only
/// guide, so a text that keeps changing cannot hold a run forever. A
/// line of a macro holds at most this many bytes, so no text a macro
/// typed is longer.
const ERASE_MAX: usize = vtium_config_macro::bounds::LINE_MAX;

/// One piece of a step's work, done while the TUI rests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Work {
    /// Presses a key.
    Key(KeyPress),
    /// Hands the TUI a mouse report, as a click sends it.
    Mouse(Input),
    /// Moves the highlight until it is on a label.
    Seek(Seek),
    /// Picks a value among the choices of the highlighted line.
    Choose(Choosing),
    /// Moves the highlight through the viewer's list until a label is
    /// in sight.
    Scroll(Scroll),
    /// Presses Backspace until a press changes nothing on the screen.
    Erase(Erase),
    /// Looks for a label again once the work before it has run, such as
    /// the outermost group over a line inside closed groups.
    Again(Again),
    /// Moves the highlight down from a group until it is on a line under
    /// it that begins with a label.
    Below(Below),
}

/// A step that looks for its label again when its turn comes, without
/// opening groups on its way: the label, and what follows once it is
/// found. The outermost group over a line inside closed groups is
/// reached so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Again {
    label: String,
    after: After,
}

impl Again {
    /// The work of the step, as the TUI rests now.
    pub(super) fn begin(&self, app: &App) -> Begun {
        resolve(app, &self.label, &self.after, false)
    }
}

/// What follows once a label is found: a `Click` reaches it, a `Choose`
/// reaches it and presses Enter on a line or a box, and a `Choose … For`
/// reaches the line and picks the value among its choices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum After {
    Click,
    Choose,
    Set { value: String },
}

/// What a piece of work that reads the screen asks for next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Turn {
    /// Presses this key, then asks again.
    Press(KeyPress),
    /// Hands its place to this work.
    Then(Vec<Work>),
    /// The work is done.
    Done,
}

/// A highlight on its way to a label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Seek {
    label: String,
    toward: Toward,
    pressed: usize,
    /// Where the highlight was before the last key, to see that it moved.
    last: Option<String>,
}

/// What the highlight moves through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Toward {
    /// The lines of the viewer, with Up and Down.
    Line,
    /// The boxes of the viewer, with Left and Right.
    Box,
    /// The items of the open menu with no letter, with Up and Down, then
    /// Enter.
    Menu(Pick),
}

/// What a step needs from the TUI when it begins: work to do, or nothing.
pub(super) type Begun = Result<Vec<Work>, String>;

/// The work of a key step, a `Type` or a click, or the outcome of a check,
/// as the TUI rests at the step's start. A `Sleep`, a `Screenshot`, `Set
/// Live`, a comment and a blank line have no work here.
pub(super) fn begin(app: &App, step: &Step, encoder: &mut super::encode::Encoder) -> Begun {
    match step {
        Step::Key(k) => Ok(pressed(*k)),
        Step::Type(text) => text
            .as_str()
            .chars()
            .map(|c| typed(c).map(Work::Key))
            .collect(),
        Step::Click(l) => resolve(app, l.as_str(), &After::Click, true),
        Step::ClickMouse(l) => {
            let screen = Screen::of(app);
            let found = label::find(app, &screen, l.as_str())?;
            Ok(encoder
                .click(found.cell.0, found.cell.1)
                .into_iter()
                .map(Work::Mouse)
                .collect())
        }
        Step::Choose(l) => resolve(app, l.as_str(), &After::Choose, true),
        Step::ChooseFor { value, field } => resolve(
            app,
            field.as_str(),
            &After::Set {
                value: value.as_str().to_owned(),
            },
            true,
        ),
        Step::Erase => erase(app),
        // the player checks an Expect itself, since its report names both
        // places (`expect`)
        Step::Expect(_)
        | Step::Sleep(_)
        | Step::Screenshot(_)
        | Step::SetLive
        | Step::Comment(_)
        | Step::Blank => Ok(Vec::new()),
    }
}

/// The work of a key step: its key once for each press, with each
/// modifier on the side the macro named. The encoder sends the same bytes
/// for either side, and the key keeps its side up to there.
fn pressed(k: KeyStep) -> Vec<Work> {
    (0..k.count().get()).map(|_| Work::Key(k.press())).collect()
}

/// The key that types `c`: Space for a space, and the character itself
/// for the rest.
pub(super) fn typed(c: char) -> Result<KeyPress, String> {
    if c == ' ' {
        return Ok(KeyPress::plain(MacroKey::Space));
    }
    Character::new(c)
        .map(|c| KeyPress::plain(MacroKey::Char(c)))
        .ok_or_else(|| words::cannot_type(c))
}

/// The work of a step that names `label`, as the TUI rests now, with
/// `after` saying what follows once the label is found. Where the screen
/// does not show it, `groups` lets the closed groups that hold it open
/// first ([`beyond`]).
fn resolve(app: &App, label: &str, after: &After, groups: bool) -> Begun {
    match after {
        After::Click => click(app, label, groups),
        After::Choose => choose(app, label, groups),
        After::Set { value } => choose_for(app, value, label, groups),
    }
}

/// The work of `Click "LABEL"`: the keys that reach the label, or the
/// work that reaches it where the screen does not show it.
fn click(app: &App, label: &str, groups: bool) -> Begun {
    let screen = Screen::of(app);
    match label::look(app, &screen, label, Among::Everything)? {
        Some(found) => reach(&found, label),
        None => beyond(app, &screen, label, After::Click, groups),
    }
}

/// The work of `Choose "LABEL"`: a menu item or a button is pressed as a
/// click presses it, and a line or a box of the viewer is highlighted
/// and then gets Enter. While a list box is open over the viewer, it
/// takes the keys a menu or a button does not, so LABEL is then one of
/// its rows, each marked ● or ○, which the highlight moves to, scrolling
/// the list where the row is not in sight, before Enter picks it.
fn choose(app: &App, label: &str, groups: bool) -> Begun {
    let screen = Screen::of(app);
    if screen.list_box().is_some() {
        if let Some(found) = label::look(app, &screen, label, Among::Pressed)? {
            return reach(&found, label);
        }
        return Ok(vec![Work::Choose(Choosing {
            value: label.to_owned(),
            field: None,
            stage: Stage::Opened { down: true },
            pressed: 0,
            last: None,
        })]);
    }
    match label::look(app, &screen, label, Among::Choices)? {
        Some(found) => chosen(&found, label),
        None => beyond(app, &screen, label, After::Choose, groups),
    }
}

/// The work that chooses a label already found: a menu item or a button
/// is pressed, and a line or a box is reached and gets Enter.
fn chosen(found: &Found, label: &str) -> Begun {
    let mut work = reach(found, label)?;
    if matches!(found.place, Place::Line { .. } | Place::Box { .. }) {
        work.push(enter());
    }
    Ok(work)
}

/// The work that reaches a label the screen does not show. Where
/// `groups` allows it, the open tab's own list or its kept filter is in
/// front, and the tab names the groups over a line that the label names,
/// a closed one among them, the step reaches the line through them
/// ([`through`]). Where the tab names two such lines, in different
/// groups, the step cannot tell which one the label names, and fails.
/// Otherwise the label is scrolled into sight ([`scroll`]), so a menu, a
/// sheet or a level open over the list keeps the keys that reach it.
fn beyond(app: &App, screen: &Screen, label: &str, after: After, groups: bool) -> Begun {
    let node = app.node();
    let list = levels::kind(node) == Kind::View || node == "any.filter";
    let mut lines = if groups && list {
        app.tabs()
            .get(app.nav().tab())
            .map(|t| t.closed_over(app.shared(), label))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    match lines.len() {
        0 => scroll(app, screen, label, after),
        1 => Ok(through(lines.remove(0), label, after)),
        _ => {
            let at: Vec<String> = lines
                .iter()
                .take(2)
                .map(|over| {
                    let names: Vec<&str> = over.iter().map(|g| g.name.as_str()).collect();
                    words::in_groups(&names)
                })
                .collect();
            Err(words::twice(words::LIST, label, &at))
        }
    }
}

/// The work that reaches the line `label` names through the groups `over`
/// it, outermost first: the highlight goes to the outermost group, which
/// the list shows at its first level, moves down from each group to the
/// next one under it, and last moves down to the line. Right opens each
/// closed group on the way, and leaves the highlight on it.
fn through(over: Vec<Group>, label: &str, after: After) -> Vec<Work> {
    let mut work = Vec::new();
    for (n, group) in over.into_iter().enumerate() {
        let closed = group.closed;
        work.push(if n == 0 {
            Work::Again(Again {
                label: group.name,
                after: After::Click,
            })
        } else {
            Work::Below(Below::new(group.name, None))
        });
        if closed {
            work.push(Work::Key(KeyPress::plain(MacroKey::Right)));
        }
    }
    work.push(Work::Below(Below::new(label.to_owned(), Some(after))));
    work
}

/// A line under the highlighted group on its way to the highlight: Down
/// moves the highlight a line at a time, as a person moves down into what
/// a group holds, until the highlighted line begins with the label. The
/// first Down leaves the group's own line, so a group whose name begins
/// with the label is never taken for the line. A highlight that stops
/// moving before it gets there fails the step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Below {
    label: String,
    /// What follows once the line is reached: `None` for a group on the
    /// way to a line.
    after: Option<After>,
    pressed: usize,
    /// Where the highlight was before the last key, to see that it moved.
    last: Option<String>,
}

impl Below {
    fn new(label: String, after: Option<After>) -> Below {
        Below {
            label,
            after,
            pressed: 0,
            last: None,
        }
    }

    /// The next Down toward the line, or the work that follows once the
    /// highlight is on it.
    pub(super) fn next(&mut self, app: &App) -> Result<Turn, String> {
        let screen = Screen::of(app);
        let Some(at) = screen.highlight() else {
            return Err(words::no_line_highlighted(&self.label));
        };
        let text = screen.viewer_line(at);
        if self.pressed > 0 && begins(&text, &self.label) {
            return Ok(match &self.after {
                None | Some(After::Click) => Turn::Done,
                Some(After::Choose) => Turn::Then(vec![enter()]),
                Some(After::Set { value }) => Turn::Then(vec![picking(value, &self.label)]),
            });
        }
        let here = format!("{at}:{text}");
        if self.last.as_ref() == Some(&here) || self.pressed >= SEEK_MAX {
            return Err(words::stops_before(&self.label));
        }
        self.last = Some(here);
        self.pressed = self.pressed.saturating_add(1);
        Ok(Turn::Press(KeyPress::plain(MacroKey::Down)))
    }
}

/// The work that looks for a label that the screen does not show: where
/// the viewer has a highlighted line or a highlighted box and no menu is
/// open, the highlight moves through the list until a line or a box of
/// the viewer begins with the label, or a line alone for `Choose … For`.
/// Elsewhere no key brings it into sight, and the step fails.
fn scroll(app: &App, screen: &Screen, label: &str, after: After) -> Begun {
    let lit = screen.highlight().is_some() || screen.heavy_box().is_some();
    if app.nav().menu().is_some() || !lit {
        return Err(match after {
            After::Choose => words::no_choice(label),
            After::Set { .. } => words::no_line_begins(label),
            After::Click => words::no_label(label),
        });
    }
    Ok(vec![Work::Scroll(Scroll {
        label: label.to_owned(),
        after,
        down: true,
        paging: true,
        probing: false,
        pressed: 0,
        last: None,
    })])
}

/// The work of `Choose "VALUE" For "FIELD"`: the highlight moves to the
/// one line of the viewer that begins with FIELD, and then picks VALUE.
/// A line the screen does not show is reached first, as a `Click`
/// reaches it.
fn choose_for(app: &App, value: &str, field: &str, groups: bool) -> Begun {
    let screen = Screen::of(app);
    match line_of(&screen, field)? {
        Some(found) => set(&found, value, field),
        None => beyond(
            app,
            &screen,
            field,
            After::Set {
                value: value.to_owned(),
            },
            groups,
        ),
    }
}

/// The one line of the viewer that begins with `field`, if it shows one.
fn line_of(screen: &Screen, field: &str) -> Result<Option<Found>, String> {
    let lines: Vec<Found> = label::viewer_hits(screen, field)
        .into_iter()
        .filter(|f| matches!(f.place, Place::Line { .. }))
        .collect();
    label::one(lines, field, words::VIEWER)
}

/// The work that moves the highlight to the line `found`, which begins
/// with `field`, and then picks `value` among its choices.
fn set(found: &Found, value: &str, field: &str) -> Begun {
    let mut work = reach(found, field)?;
    work.push(picking(value, field));
    Ok(work)
}

/// The work that picks `value` among the choices of the highlighted line,
/// which begins with `field`.
fn picking(value: &str, field: &str) -> Work {
    Work::Choose(Choosing {
        value: value.to_owned(),
        field: Some(field.to_owned()),
        stage: Stage::Field,
        pressed: 0,
        last: None,
    })
}

/// The work of `Erase`. A search row's entry is part of the TUI's state,
/// so its characters are counted, and a Backspace on its empty entry,
/// which would close the row, is never pressed. Every other place where
/// text is typed shows the text on the screen, and a Backspace on its
/// empty text changes nothing.
fn erase(app: &App) -> Begun {
    let node = app.node();
    if levels::kind(node) != Kind::Typing {
        return Err(words::nothing_typed(node));
    }
    let backspace = || Work::Key(KeyPress::plain(MacroKey::Backspace));
    if let Some(entry) = search_entry(app) {
        return Ok(entry.chars().map(|_| backspace()).collect());
    }
    Ok(vec![Work::Erase(Erase {
        last: None,
        pressed: 0,
    })])
}

/// The entry of the search row being typed in: Find's, the `?` search
/// over a tab's list, or the search of a list box. `None` where the text
/// being typed is a tab's or a sheet's own.
fn search_entry(app: &App) -> Option<String> {
    match app.node() {
        "any.find" => app
            .nav()
            .sheets()
            .last()
            .and_then(|s| s.search())
            .map(|s| s.entry().to_owned()),
        "any.search" | "any.search.list" => {
            crate::view::search_shown(app).map(|s| s.entry().to_owned())
        }
        _ => None,
    }
}

/// The work that reaches a label already found: its keys, or a move of
/// the highlight onto it.
fn reach(found: &Found, label: &str) -> Begun {
    if let Some(keys) = found.keys() {
        return keys.map(|k| k.into_iter().map(Work::Key).collect());
    }
    let toward = match &found.place {
        Place::Line { .. } => Toward::Line,
        Place::Box { .. } => Toward::Box,
        Place::MenuItem {
            greyed: Some(why), ..
        } => {
            return Err(words::greyed(label, why));
        }
        Place::MenuItem { pick, .. } => Toward::Menu(*pick),
        Place::Button { .. } | Place::Menu { .. } | Place::Tab { .. } => return Ok(Vec::new()),
    };
    Ok(vec![Work::Seek(Seek {
        label: label.to_owned(),
        toward,
        pressed: 0,
        last: None,
    })])
}

impl Seek {
    /// The next key that moves the highlight toward the label, or `None`
    /// once the label is reached.
    pub(super) fn next(&mut self, app: &App) -> Result<Option<KeyPress>, String> {
        let screen = Screen::of(app);
        let (here, key) = match self.toward {
            Toward::Line => self.line(&screen)?,
            Toward::Box => self.boxed(&screen)?,
            Toward::Menu(pick) => match self.menu(app, pick)? {
                Some(step) => step,
                None => return Ok(None),
            },
        };
        let Some(key) = key else {
            return Ok(None);
        };
        if self.last.as_ref() == Some(&here) || self.pressed >= SEEK_MAX {
            return Err(words::stops_before(&self.label));
        }
        self.last = Some(here);
        self.pressed = self.pressed.saturating_add(1);
        Ok(Some(KeyPress::plain(key)))
    }

    /// Where the highlighted line is, and Down or Up toward the line that
    /// begins with the label, or no key on it.
    fn line(&self, screen: &Screen) -> Result<(String, Option<MacroKey>), String> {
        let Some(at) = screen.highlight() else {
            return Err(words::no_line_highlighted(&self.label));
        };
        let text = screen.viewer_line(at);
        if begins(&text, &self.label) {
            return Ok((text, None));
        }
        let target = label::viewer_hits(screen, &self.label)
            .into_iter()
            .find_map(|f| match f.place {
                Place::Line { row } => Some(row),
                _ => None,
            })
            .ok_or_else(|| words::no_line_begins(&self.label))?;
        let key = if target > at {
            MacroKey::Down
        } else {
            MacroKey::Up
        };
        Ok((format!("{at}:{text}"), Some(key)))
    }

    /// Where the heavy box is, and Right or Left toward the box whose
    /// first line begins with the label, or no key on it.
    fn boxed(&self, screen: &Screen) -> Result<(String, Option<MacroKey>), String> {
        let hits: Vec<Found> = label::viewer_hits(screen, &self.label)
            .into_iter()
            .filter(|f| matches!(f.place, Place::Box { .. }))
            .collect();
        let Some(target) = hits.first() else {
            return Err(words::no_box_begins(&self.label));
        };
        let Some(at) = screen.heavy_box() else {
            return Err(words::no_box_highlighted(&self.label));
        };
        let Place::Box { row } = target.place else {
            return Ok((String::new(), None));
        };
        if row == at.1 && target.cell.0 > at.0 && target.cell.0 <= at.2 {
            return Ok((String::new(), None));
        }
        let after = (row, target.cell.0) > (at.1, at.0);
        let key = if after {
            MacroKey::Right
        } else {
            MacroKey::Left
        };
        Ok((format!("{}:{}", at.1, at.0), Some(key)))
    }

    /// Where the open menu's highlight is, and Down or Up toward the
    /// item, or Enter on it. `None` once Enter has been pressed.
    fn menu(&self, app: &App, pick: Pick) -> Result<Option<(String, Option<MacroKey>)>, String> {
        let Some(open) = app.nav().menu() else {
            // Enter chose the item, which closed the menu
            return Ok(None);
        };
        let (now, want) = match pick {
            Pick::Item(i) => (open.highlight, i),
            Pick::Sub(i) => (open.sub.as_ref().and_then(|s| s.highlight), i),
        };
        let key = match now {
            Some(h) if h == want => MacroKey::Enter,
            Some(h) if h > want => MacroKey::Up,
            _ => MacroKey::Down,
        };
        if self.last.as_deref() == Some("enter") {
            return Ok(None);
        }
        let here = if key == MacroKey::Enter {
            "enter".to_owned()
        } else {
            format!("{now:?}")
        };
        Ok(Some((here, Some(key))))
    }
}

/// A label on its way into sight: the highlight moves down through the
/// viewer's list a page at a time, as a person scrolls with PgDn, and
/// once the list ends, up to its start with PgUp. The label is in sight
/// as soon as a line or a box of the viewer begins with it, and the
/// highlight then moves onto it as a click's does.
///
/// A page key that moves nothing is followed by one Down or Up: where
/// that moves nothing either, the list ends there, and where it moves,
/// the list does not page, and the rest of the scroll moves a line at a
/// time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Scroll {
    label: String,
    /// What follows once the label is in sight.
    after: After,
    down: bool,
    /// Whether the list moves a page with PgDn and PgUp.
    paging: bool,
    /// Whether the last key was the Down or Up that follows a page key
    /// that moved nothing.
    probing: bool,
    pressed: usize,
    /// The screen before the last key, its highlight included, to see
    /// that the key moved something.
    last: Option<Screen>,
}

impl Scroll {
    /// The work that reaches the label once it is in sight, or the next
    /// key toward it.
    pub(super) fn next(&mut self, app: &App) -> Result<Turn, String> {
        let screen = Screen::of(app);
        let found = match &self.after {
            After::Set { .. } => line_of(&screen, &self.label)?,
            _ => label::look(app, &screen, &self.label, Among::Viewer)?,
        };
        if let Some(found) = found {
            let work = match &self.after {
                After::Choose => chosen(&found, &self.label)?,
                After::Click => reach(&found, &self.label)?,
                After::Set { value } => set(&found, value, &self.label)?,
            };
            return Ok(Turn::Then(work));
        }
        let moved = self.last.as_ref() != Some(&screen);
        if !moved && self.paging && !self.probing {
            // a page key moved nothing: one line tells whether the list
            // ends here or does not page
            self.probing = true;
        } else if !moved {
            // the list ends here
            if !self.down {
                return Err(self.nowhere());
            }
            self.down = false;
            self.probing = false;
        } else if self.probing {
            // a line moved where a page did not
            self.paging = false;
            self.probing = false;
        }
        if self.pressed >= SEEK_MAX {
            return Err(words::scroll_gave_up(&self.label, self.pressed));
        }
        self.last = Some(screen);
        self.pressed = self.pressed.saturating_add(1);
        let key = match (self.down, self.paging && !self.probing) {
            (true, true) => MacroKey::PageDown,
            (true, false) => MacroKey::Down,
            (false, true) => MacroKey::PageUp,
            (false, false) => MacroKey::Up,
        };
        Ok(Turn::Press(KeyPress::plain(key)))
    }

    /// Why the label cannot be reached: neither end of the list brought
    /// it into sight.
    fn nowhere(&self) -> String {
        match self.after {
            After::Choose => words::nowhere_to_choose(&self.label),
            After::Set { .. } => words::nowhere_to_set(&self.label),
            After::Click => words::nowhere_to_click(&self.label),
        }
    }
}

/// A value on its way to being picked among a line's choices, or among
/// the rows of a list box already open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Choosing {
    value: String,
    /// The line whose choices these are: `None` for a `Choose` among the
    /// rows of a list box that was open before it.
    field: Option<String>,
    stage: Stage,
    pressed: usize,
    /// Where the choice or the highlight was before the last key, to see
    /// that it moved.
    last: Option<String>,
}

/// How far a [`Choosing`] has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// The highlight is on the field's line, which is not read yet.
    Field,
    /// The line shows its choices marked ● and ○, and Right or Left
    /// steps them.
    Stepping,
    /// Enter set the choice under the cursor of a line of choices.
    Set,
    /// Enter opened the line's choices. `down` says which way the
    /// highlight moves while VALUE is not in sight.
    Opened { down: bool },
}

impl Choosing {
    /// The next key toward VALUE, the work that takes over, or nothing
    /// once VALUE is picked.
    pub(super) fn next(&mut self, app: &App) -> Result<Turn, String> {
        let screen = Screen::of(app);
        match self.stage {
            Stage::Field => {
                let shown = self.field_line(&screen)?;
                if let Some(shown) = shown {
                    self.stage = Stage::Stepping;
                    return self.step(&shown);
                }
                self.stage = Stage::Opened { down: true };
                Ok(Turn::Press(KeyPress::plain(MacroKey::Enter)))
            }
            Stage::Stepping => {
                let shown = self
                    .field_line(&screen)?
                    .ok_or_else(|| words::stops_before(&self.value))?;
                self.step(&shown)
            }
            Stage::Set => Ok(Turn::Done),
            Stage::Opened { down } => match screen.list_box() {
                Some(listed) => self.in_list(&listed, down),
                None => Ok(Turn::Then(choose_line(app, &self.value)?)),
            },
        }
    }

    /// The choices of the highlighted line of the viewer, which must be
    /// the field's: `None` where it shows none marked ● and ○.
    fn field_line(&self, screen: &Screen) -> Result<Option<Vec<Choice>>, String> {
        let field = self.field.as_deref().unwrap_or_default();
        let at = screen
            .highlight()
            .filter(|&at| begins(&screen.viewer_line(at), field))
            .ok_or_else(|| words::stops_before(field))?;
        Ok(screen.choices(at))
    }

    /// Why VALUE cannot be picked: the field does not offer it, or the
    /// list box holds no row that begins with it.
    fn absent(&self) -> String {
        match &self.field {
            Some(field) => words::no_such_choice(&self.value, field),
            None => words::no_choice(&self.value),
        }
    }

    /// Right or Left on a line of choices, from the cursor where the line
    /// draws one and else from the choice set now, toward the choice that
    /// begins with VALUE. Once the cursor is on it, Enter sets it. Nothing
    /// is pressed once ● is on it, as on a line where Right and Left set
    /// the choice itself.
    fn step(&mut self, shown: &[Choice]) -> Result<Turn, String> {
        let target = shown
            .iter()
            .position(|c| begins(&c.text, &self.value))
            .ok_or_else(|| self.absent())?;
        let chosen = shown.iter().position(|c| c.chosen).unwrap_or(target);
        if chosen == target {
            return Ok(Turn::Done);
        }
        let from = shown.iter().position(|c| c.cursor).unwrap_or(chosen);
        if from == target {
            self.stage = Stage::Set;
            return Ok(Turn::Press(KeyPress::plain(MacroKey::Enter)));
        }
        let key = if target > from {
            MacroKey::Right
        } else {
            MacroKey::Left
        };
        self.moved(from.to_string(), key)
    }

    /// Up or Down in an open list box toward the choice, marked ● or ○,
    /// that begins with VALUE, then Enter on it. A grey row the list box
    /// draws under a choice is never the target, since the highlight
    /// never sits on one. While no choice shown begins with VALUE, the
    /// highlight moves down to the end of the list and then up to its
    /// start.
    fn in_list(&mut self, listed: &Listed, down: bool) -> Result<Turn, String> {
        let at = listed
            .rows
            .iter()
            .position(|(y, _)| *y == listed.highlight)
            .unwrap_or_default();
        let here = listed
            .rows
            .get(at)
            .map(|(y, text)| format!("{y}:{text}"))
            .unwrap_or_default();
        let target = listed
            .rows
            .iter()
            .position(|(_, text)| label::marked(text) && begins(text, &self.value));
        let key = match target {
            Some(t) if t == at => return Ok(Turn::Then(vec![enter()])),
            Some(t) if t > at => MacroKey::Down,
            Some(_) => MacroKey::Up,
            None if down => MacroKey::Down,
            None => MacroKey::Up,
        };
        if target.is_none() && self.last.as_ref() == Some(&here) {
            // the highlight reached an end of the list
            if !down {
                return Err(self.absent());
            }
            self.stage = Stage::Opened { down: false };
            self.last = None;
            return self.moved(here, MacroKey::Up);
        }
        self.moved(here, key)
    }

    /// Presses `key` from `here`, unless the last key left the choice or
    /// the highlight where it was, or the step has pressed too many.
    fn moved(&mut self, here: String, key: MacroKey) -> Result<Turn, String> {
        if self.last.as_ref() == Some(&here) || self.pressed >= SEEK_MAX {
            return Err(words::stops_before(&self.value));
        }
        self.last = Some(here);
        self.pressed = self.pressed.saturating_add(1);
        Ok(Turn::Press(KeyPress::plain(key)))
    }
}

/// The Enter that picks or opens what is highlighted.
fn enter() -> Work {
    Work::Key(KeyPress::plain(MacroKey::Enter))
}

/// The work that chooses the line of the viewer that begins with
/// `value`, as `Choose "VALUE"` chooses a line. A line out of sight, as in
/// a picker that lists more fonts than the screen shows, is scrolled into
/// sight first ([`scroll`]).
fn choose_line(app: &App, value: &str) -> Begun {
    let screen = Screen::of(app);
    let lines: Vec<Found> = label::viewer_hits(&screen, value)
        .into_iter()
        .filter(|f| matches!(f.place, Place::Line { .. }))
        .collect();
    match label::one(lines, value, words::VIEWER)? {
        Some(found) => {
            let mut work = reach(&found, value)?;
            work.push(enter());
            Ok(work)
        }
        None => scroll(app, &screen, value, After::Choose),
    }
}

/// Backspaces on their way to an empty text that only the screen shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Erase {
    /// The screen before the last Backspace.
    last: Option<Vec<String>>,
    pressed: usize,
}

impl Erase {
    /// The next Backspace, or nothing once the last one changed nothing
    /// on the screen, because the text was empty.
    pub(super) fn next(&mut self, app: &App) -> Result<Option<KeyPress>, String> {
        let rows = Screen::of(app).rows();
        if self.last.as_ref() == Some(&rows) {
            return Ok(None);
        }
        let node = app.node();
        if levels::kind(node) != Kind::Typing {
            return Err(words::erase_ended_typing(node));
        }
        if self.pressed >= ERASE_MAX {
            return Err(words::erase_never_empty(self.pressed));
        }
        self.last = Some(rows);
        self.pressed = self.pressed.saturating_add(1);
        Ok(Some(KeyPress::plain(MacroKey::Backspace)))
    }
}

/// Whether the TUI, at rest, is where `expectation` says, or else the
/// node it is at.
pub(super) fn expect(app: &App, expectation: &Expectation) -> Result<(), &'static str> {
    let Expectation::At(node) = expectation;
    let at = app.node();
    if at == node.as_str() { Ok(()) } else { Err(at) }
}

/// What a step does once the TUI has left with `status`: a comment, a
/// blank line and a `Sleep` pass, and every other step fails, since
/// nothing is left for it to act on.
pub(super) fn after_exit(step: &Step, status: u8) -> Result<(), String> {
    match step {
        Step::Comment(_) | Step::Blank | Step::Sleep(_) => Ok(()),
        _ => Err(words::has_exited(status)),
    }
}

/// The event a piece of work hands the TUI, for a mouse report.
pub(super) fn mouse(input: Input) -> Option<Event> {
    match input {
        Input::Mouse(m) => Some(Event::Mouse(m)),
        Input::Key(k) => Some(Event::Key(k)),
        Input::Reply(_) => None,
    }
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test fails by panicking"
)]
mod tests {
    use vtium_config_macro::{Side, parse};

    use super::*;

    #[test]
    fn a_key_step_hands_on_its_key_with_the_side_of_each_modifier() {
        let m = parse("RCtrl+Alt+RShift+S 2\n").unwrap();
        let Some(Step::Key(k)) = m.steps().first() else {
            panic!("a key step: {m:?}");
        };
        let work = pressed(*k);
        assert_eq!(work.len(), 2);
        for w in work {
            let Work::Key(p) = w else {
                panic!("a key: {w:?}");
            };
            let sides = (p.mods.ctrl_side(), p.mods.alt_side(), p.mods.shift_side());
            assert_eq!(
                sides,
                (Some(Side::Right), Some(Side::Left), Some(Side::Right))
            );
        }
    }
}
