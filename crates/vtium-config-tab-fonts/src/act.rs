//! What each action does to the tab: the moves through the list, Enter
//! on the filter line, the configuration's row, a node of the tree or a
//! font, in the tree or under Active fonts, Right, Left and Esc on the tree, Space and Activate needed fonts, `p`, the detail's scroll and its
//! Enter, a click, `a`'s question ([`crate::add`]), and Find's request to
//! highlight a font. The navigation module hands the tab an action by its
//! row of the key table, so each arm here answers rows of the tab's
//! nodes, and says whether the action acted on the highlighted line of
//! the list: Space, Enter and a click on the highlighted row do. The shell takes the keys of the `?` search's row, and the
//! highlight follows the search the shell hands the tab ([`follow`]).
//!
//! References:
//! - ADR-1206 D2: update hands the open tab an action from the key
//!   table, and the tab returns commands.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated":
//!   Activate needed fonts as one change, its message, and Space as the
//!   knowing choice that turns on a font turned off on purpose.
//! - ADR-1205 D2: Space activates a family or a single style, never a
//!   whole class, writing the batch changes Space writes for each file.
//! - ADR-1205 D5: Space queues a system copy with the activation.
//! - ADR-1205 D8: deactivating a font a look uses asks first.
//! - ADR-1206 D3: the navigation state holds the search, and each tab
//!   keeps the indexes that match.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 12: a
//!   search's filter closes once the person acts on a line it found.

use std::path::PathBuf;

use ratatui_core::layout::Position;
use vtium_config_core::batch::Change as Batch;
use vtium_config_core::document::{self, Edit};
use vtium_config_core::fontuse::{Activated, State, User};
use vtium_config_core::ui::{Action, Carries, Change, Command, Message, Request, Shared};
use vtium_config_widgets::input::{self, Button};
use vtium_config_widgets::keys::{Code, Key, Mods};
use vtium_config_widgets::list_box::Outcome as BoxOutcome;
use vtium_config_widgets::search::Search;
use vtium_config_widgets::tab::Acted;

use crate::list::{self, Sel};
use crate::states::{Item, Known};
use crate::tree::{Entry, Level};
use vtium_config_core::fontpick::own;
use vtium_config_core::found::fonts::Filter;

use crate::card;
use crate::{Fonts, Open, ROW_HIDE, ROW_SPACE, no_images, words};

/// The step of Home and End: past either end of the list.
const FAR: isize = isize::MAX / 2;

/// Acts on `action` and returns the commands it makes.
pub fn update(tab: &mut Fonts, shared: &Shared, action: Action) -> Acted<Command> {
    if let (true, Carries::Item(at)) = (action.is("enter.typing.find"), &action.carries) {
        go_to(tab, shared, *at);
        return Acted::elsewhere(Vec::new());
    }
    if matches!(action.row, "s.view.fonts.sample" | "s.layer.font-card") {
        if tab.previewed_font(shared).is_some() {
            tab.picture = false;
            tab.alternate = !tab.alternate;
        }
        return Acted::elsewhere(Vec::new());
    }
    let out = match &tab.open {
        Open::Detail { .. } => Acted::elsewhere(in_detail(tab, shared, &action)),
        Open::Adding(_) => Acted::elsewhere(crate::add::update(tab, shared, &action)),
        Open::Card(_) => Acted::elsewhere(in_card(tab, shared, &action)),
        Open::Nothing => browse(tab, shared, &action),
    };
    settle(tab, shared);
    out
}

/// The verb of a row's id, its first part, as `up` in `up.view`.
fn verb(action: &Action) -> &str {
    action.row.split('.').next().unwrap_or("")
}

/// The key an action stands for: the key it carries, or the key its row
/// names, for an action the shell sends with nothing but its row.
pub(crate) fn pressed(action: &Action) -> Option<Key> {
    if let Carries::Key(k) = &action.carries {
        return key_of(k);
    }
    let code = match verb(action) {
        "up" => Code::Up,
        "down" => Code::Down,
        "home" => Code::Home,
        "end" => Code::End,
        "pgup" => Code::PageUp,
        "pgdn" => Code::PageDown,
        "enter" => Code::Enter,
        "esc" => Code::Escape,
        "backspace" => Code::Backspace,
        "ctrl-f" => Code::Char('?'),
        _ => return None,
    };
    Some(Key::plain(code))
}

/// The rebuilt TUI's key for the old decoder's, which the action carries.
fn key_of(key: &input::Key) -> Option<Key> {
    let code = match key {
        input::Key::Up => Code::Up,
        input::Key::Down => Code::Down,
        input::Key::Left => Code::Left,
        input::Key::Right => Code::Right,
        input::Key::PageUp => Code::PageUp,
        input::Key::PageDown => Code::PageDown,
        input::Key::Home => Code::Home,
        input::Key::End => Code::End,
        input::Key::Enter => Code::Enter,
        input::Key::Tab => Code::Tab,
        input::Key::BackTab => return Some(Key::plain(Code::Tab).with(Mods::SHIFT)),
        input::Key::Backspace => Code::Backspace,
        input::Key::Interrupt => return Some(Key::ctrl('c')),
        input::Key::Escape => Code::Escape,
        input::Key::Char(c) => Code::Char(*c),
        input::Key::Ctrl(c) => return Some(Key::ctrl(*c)),
        input::Key::Mouse(_) => return None,
    };
    Some(Key::plain(code))
}

/// The cell a left click landed on, where the action carries one.
pub(crate) fn click(action: &Action) -> Option<Position> {
    match &action.carries {
        Carries::Key(input::Key::Mouse(m)) if m.button == Button::Press(0) => Some(Position::new(
            u16::try_from(m.col).unwrap_or(u16::MAX),
            u16::try_from(m.row).unwrap_or(u16::MAX),
        )),
        _ => None,
    }
}

/// A message with nothing behind it.
fn say(line: impl Into<String>) -> Vec<Command> {
    vec![Command::Change(Change::Say(Message {
        line: line.into(),
        more: None,
    }))]
}

/// The keys and clicks of the list while nothing is open over it. Space,
/// Enter and a click on the highlighted row act on the highlighted line;
/// the moves, Right, Left and Esc on the tree, `a`, Activate needed fonts,
/// `p` and a first click act on none.
fn browse(tab: &mut Fonts, shared: &Shared, action: &Action) -> Acted<Command> {
    if let Some(at) = click(action) {
        return clicked(tab, shared, at);
    }
    let known = tab.known(shared);
    let family = tab.selected_text(&known);
    let hidden = family.is_some_and(|row| row.hidden(shared));
    match action.row {
        ROW_HIDE => return Acted::on_line(visibility(tab, shared)),
        ROW_SPACE | crate::add::ROW | "p.view.fonts" | "shift-a.view.fonts" if hidden => {}
        ROW_SPACE => return Acted::on_line(space(tab, shared, action)),
        crate::add::ROW => return Acted::elsewhere(crate::add::start(tab, shared)),
        "right.view.fonts" if tab.filter == Filter::Text => match tab.sel {
            Sel::Hidden if !tab.hidden_open => tab.hidden_open = true,
            Sel::Group(group) if !group.open(tab.group) => {
                return Acted::elsewhere(enter(tab, shared));
            }
            Sel::Files => return Acted::elsewhere(enter(tab, shared)),
            Sel::Group(_) | Sel::Hidden => step(tab, shared, 1),
            _ => {}
        },
        "left.view.fonts" | "esc.view.fonts" if tab.filter == Filter::Text => {
            if tab.sel == Sel::Hidden || hidden {
                tab.hidden_open = false;
                tab.sel = Sel::Hidden;
            } else {
                let close = match tab.sel {
                    Sel::Group(group) if group.open(tab.group) => Some(group),
                    Sel::Group(group) => group.parent(),
                    _ if family.is_some() => tab.group,
                    _ => None,
                };
                if let Some(group) = close {
                    tab.sel = Sel::Group(group);
                    tab.group = group.parent();
                }
            }
        }
        "right.view.fonts" => right(tab, shared),
        "left.view.fonts" | "esc.view.fonts" => close(tab, shared),
        "shift-a.view.fonts" => return Acted::elsewhere(activate_missing(&tab.known(shared))),
        "p.view.fonts" if no_images(shared) => return Acted::elsewhere(say(words::P_NO_IMAGES)),
        "p.view.fonts" => tab.picture = !tab.picture,
        _ => match verb(action) {
            "up" => step(tab, shared, -1),
            "down" => step(tab, shared, 1),
            "home" => step(tab, shared, -FAR),
            "end" => step(tab, shared, FAR),
            "pgup" => step(tab, shared, -page(tab, shared)),
            "pgdn" => step(tab, shared, page(tab, shared)),
            "enter" => return Acted::on_line(enter(tab, shared)),
            _ => {}
        },
    }
    Acted::elsewhere(Vec::new())
}

/// The rows a page holds in the list's body.
fn page(tab: &Fonts, shared: &Shared) -> isize {
    let rows = usize::from(tab.panes(tab.seen.get()).list.height)
        .saturating_sub(list::header(&tab.known(shared)).len());
    isize::try_from(rows.max(1)).unwrap_or(1)
}

/// Moves the highlight `by` rows among those it can stand on, and stops
/// at the ends.
fn step(tab: &mut Fonts, shared: &Shared, by: isize) {
    let known = tab.known(shared);
    let order = tab.order(&known, shared);
    let at = order.iter().position(|s| *s == tab.sel).unwrap_or(0);
    let last = order.len().saturating_sub(1);
    let to = at.saturating_add_signed(by).min(last);
    let sel = order.get(to).copied().unwrap_or(Sel::Filter);
    drop(known);
    tab.sel = sel;
}

/// Opens the node at the entry `e` of the tree, or closes it: a
/// first-level node other than Active fonts is open until the person
/// closes it, and any other node closed until the person opens it.
fn set_open(tab: &mut Fonts, known: &Known, e: usize, open: bool) {
    let Some(n) = known.node(e) else { return };
    if open == n.level.open_by_default() {
        tab.toggled.remove(&n.id);
    } else {
        tab.toggled.insert(n.id);
    }
}

/// Whether the node at the entry `e` shows open: every node but Active
/// fonts is while the search filters the list.
fn is_open(tab: &Fonts, known: &Known, e: usize) -> bool {
    known.node(e).is_some_and(|n| tab.opened().open(n))
}

/// Whether the search holds the node at the entry `e` open.
fn forced(tab: &Fonts, known: &Known, e: usize) -> bool {
    known.node(e).is_some_and(|n| tab.opened().forced(n))
}

/// Right: opens the highlighted node, or on an open one moves to its
/// first row.
fn right(tab: &mut Fonts, shared: &Shared) {
    let known = tab.known(shared);
    let Some(e) = tab.sel_entry(&known).filter(|&e| known.node(e).is_some()) else {
        return;
    };
    if is_open(tab, &known, e) {
        step(tab, shared, 1);
    } else {
        set_open(tab, &known, e, true);
    }
}

/// Left and Esc: closes the highlighted node where it is open, else the
/// node the highlighted row is in, and moves the highlight to it. While
/// the search filters the list, it holds every node but Active fonts
/// open, so on those the highlight only moves.
fn close(tab: &mut Fonts, shared: &Shared) {
    let known = tab.known(shared);
    let Some(e) = tab.sel_entry(&known) else {
        if tab.sel == Sel::Filter {
            enter(tab, shared);
        }
        return;
    };
    if known.node(e).is_some() && is_open(tab, &known, e) && !forced(tab, &known, e) {
        set_open(tab, &known, e, false);
        return;
    }
    let Some(p) = known.entry(e).and_then(Entry::parent) else {
        return;
    };
    if let Some(n) = known.node(p) {
        tab.sel = Sel::Node(n.id);
    }
    if !forced(tab, &known, p) {
        set_open(tab, &known, p, false);
    }
}

/// Keep the next visible family in reach when hiding several in a row.
/// Show follows the family back to its usual place.
fn visibility(tab: &mut Fonts, shared: &Shared) -> Vec<Command> {
    let known = tab.known(shared);
    let Some(row) = tab.selected_text(&known) else {
        return Vec::new();
    };
    if row.reserved(shared) {
        return Vec::new();
    }
    let hidden = !row.hidden(shared);
    if !hidden {
        tab.group = tab.group_for(row);
    } else {
        tab.hidden_open = false;
        let order = tab.order(&known, shared);
        let mut next = order.iter().copied().skip_while(|s| *s != tab.sel).skip(1);
        match next.next() {
            Some(first @ (Sel::Group(_) | Sel::Files)) => {
                // The last family in CJK can also be the last one in
                // Han. Skip every heading that goes away with it.
                let after = list::families(&known, shared, None, tab.opened(), Some(row.entry));
                let remains = |sel: &Sel| after.iter().any(|l| l.sel(&known) == Some(*sel));
                tab.sel = std::iter::once(first)
                    .chain(next)
                    .find(remains)
                    .unwrap_or(Sel::Files);
                tab.group = tab
                    .group
                    .and_then(|b| b.path().filter(|&p| remains(&Sel::Group(p))).last());
            }
            Some(sel) => tab.sel = sel,
            None => step(tab, shared, -1),
        }
    }
    vec![Command::Change(Change::FontHidden {
        name: row.family.name.clone(),
        hidden,
    })]
}

/// Enter: switching the grouping, Activate needed fonts on the
/// configuration's row, a node opened or closed, and a font's detail on
/// a font.
fn enter(tab: &mut Fonts, shared: &Shared) -> Vec<Command> {
    match tab.sel {
        Sel::Hidden => {
            tab.hidden_open = !tab.hidden_open;
            Vec::new()
        }
        Sel::Node(id) if tab.filter == Filter::Text => {
            if let Some(row) = tab.known(shared).text_row(id) {
                if row.hidden(shared) {
                    return visibility(tab, shared);
                }
                tab.open = Open::Card(card::Card { id, looks: None });
            }
            Vec::new()
        }
        Sel::Node(_) => {
            let known = tab.known(shared);
            if let Some(e) = tab.sel_entry(&known) {
                let open = is_open(tab, &known, e);
                set_open(tab, &known, e, !open);
            }
            Vec::new()
        }
        Sel::Filter => {
            tab.alternate = false;
            if tab.filter == Filter::All {
                tab.filter = Filter::Text;
                tab.sel = Sel::Files;
            } else {
                tab.mode = tab.mode.next();
                tab.group = None;
                tab.hidden_open = false;
            }
            tab.top = 0;
            Vec::new()
        }
        Sel::Files => {
            tab.alternate = false;
            tab.filter = Filter::All;
            tab.sel = Sel::Filter;
            tab.top = 0;
            Vec::new()
        }
        Sel::Group(group) => {
            tab.alternate = false;
            tab.group = if group.open(tab.group) {
                group.parent()
            } else {
                Some(group)
            };
            Vec::new()
        }
        Sel::Activate => activate_missing(&tab.known(shared)),
        Sel::Item(item) | Sel::Active(item) => {
            let own = tab.file(shared).is_some_and(own::is_own);
            tab.open = Open::Detail { item, top: 0, own };
            Vec::new()
        }
    }
}

/// Activate needed fonts: every font the configuration uses that is installed
/// and trusted but not active goes into the document's batch as one
/// change. The message says what it activated, and names apart the fonts
/// turned off on purpose, which stay off, and those it cannot activate,
/// with why behind F1. The message goes first, so a change the document
/// refuses replaces it with the reason.
pub fn activate_missing(known: &Known) -> Vec<Command> {
    Activated::of(known.used()).commands()
}

/// What Space does where the highlight stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Space {
    /// Space does nothing here, and the bar does not offer it: on the
    /// filter line, the configuration's row, bitmap or outline, a class,
    /// and a group of fonts that were not found. The message says why.
    Off(Message),
    /// The bar offers Why on built-in, missing and untrusted fonts.
    Why(Message),
    /// Space changes these files, as one change.
    Changes(Files),
}

/// The files Space activates or deactivates as one change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Files {
    /// The family's or the font's name.
    pub name: String,
    /// Whether it is a whole family.
    pub family: bool,
    /// Whether Space deactivates them: every trusted file is active.
    pub deactivate: bool,
    /// The system files it changes.
    pub files: Vec<PathBuf>,
    /// Personal fonts that need a system copy when the person saves.
    pub home: Vec<PathBuf>,
    /// The looks that use the files.
    pub users: Vec<User>,
    /// The family's files that fail the trust rule, which stay as they
    /// are: each one's name and the check it fails.
    pub untrusted: Vec<(String, String)>,
    /// The entry of the tree the highlight stands on, which the
    /// question's yes carries.
    pub entry: usize,
}

/// What Space does on the highlighted row of `known`.
pub fn space_on(tab: &Fonts, shared: &Shared, known: &Known) -> Space {
    if tab.open != Open::Nothing {
        return Space::Off(message(words::SPACE_ON_FILTER));
    }
    match tab.sel {
        Sel::Hidden => return Space::Off(message(words::HIDDEN_GROUP)),
        Sel::Group(_) | Sel::Files | Sel::Filter => {
            return Space::Off(message(words::SPACE_ON_FILTER));
        }
        Sel::Activate => return Space::Off(message(words::SPACE_ON_ACTIVATE)),
        Sel::Node(_) | Sel::Item(_) | Sel::Active(_) => {}
    }
    let Some(e) = tab.sel_entry(known) else {
        return Space::Off(message(words::SPACE_ON_FILTER));
    };
    match known.entry(e) {
        Some(Entry::Node(n)) if n.level == Level::Family => {
            // One text family can span several classes in the file tree.
            if tab.filter == Filter::Text
                && let Some(row) = known.text_row(n.id)
            {
                if row.hidden(shared) {
                    return Space::Off(message(words::SHOW_HINT));
                }
                family(known, shared, e, &row.family.name, &row.items)
            } else {
                family(
                    known,
                    shared,
                    e,
                    &n.name,
                    &known.tree.under(&known.layout, e),
                )
            }
        }
        Some(Entry::Node(_)) => Space::Off(message(words::SPACE_ON_GROUP)),
        Some(Entry::Leaf { at, .. }) => one(known, shared, *at, e),
        None => Space::Off(message(words::SPACE_ON_FILTER)),
    }
}

/// A message with nothing behind it.
fn message(line: impl Into<String>) -> Message {
    Message {
        line: line.into(),
        more: None,
    }
}

/// Space on the font at `at`: the file it activates or deactivates, or
/// why it changes nothing.
fn one(known: &Known, shared: &Shared, at: usize, entry: usize) -> Space {
    let Some(&item) = known.items.get(at) else {
        return Space::Off(message(words::SPACE_ON_FILTER));
    };
    let Item::File(i) = item else {
        return match item {
            Item::Named(_) => Space::Why(message(words::space_missing(
                known.fields.get(at).map_or("", |f| f[0].as_str()),
            ))),
            _ => Space::Why(message(words::SPACE_BUILT_IN)),
        };
    };
    let Some(f) = shared.found.fonts.files().get(i) else {
        return Space::Off(message(words::SPACE_ON_FILTER));
    };
    family(known, shared, entry, &f.resource.name(), &[at])
}

/// A style and a family follow the same rule. Activate every eligible
/// file that is off, or deactivate the whole selection if all are on.
fn family(known: &Known, shared: &Shared, entry: usize, name: &str, items: &[usize]) -> Space {
    let family = matches!(known.entry(entry), Some(Entry::Node(_)));
    let name = vtium_config_widgets::canvas::printable(name);
    let mut active = Vec::new();
    let mut inactive = Vec::new();
    let mut home = Vec::new();
    let mut untrusted = Vec::new();
    let mut users = Vec::new();
    for &at in items {
        let (Some(Item::File(i)), Some(state)) = (known.items.get(at), known.state(at)) else {
            continue;
        };
        let Some(f) = shared.found.fonts.files().get(*i) else {
            continue;
        };
        let path = shared.fonts.table().acting(f.path());
        match state {
            State::FailsTrust { own: true, .. } => home.push(f.path().to_path_buf()),
            State::FailsTrust { check, .. } => untrusted.push((f.resource.name(), check.clone())),
            State::Missing if !family => return Space::Why(message(words::space_missing(&name))),
            State::Missing => {}
            State::Active => {
                if !active.iter().any(|p| p == path) {
                    active.push(path.to_path_buf());
                }
                for u in known.users_of(f.path()).iter().chain(known.users_of(path)) {
                    if !users.contains(u) {
                        users.push(u.clone());
                    }
                }
            }
            State::NotActive | State::TurnedOff(_) => {
                if !inactive.iter().any(|p| p == path) {
                    inactive.push(path.to_path_buf());
                }
            }
        }
    }
    let deactivate = inactive.is_empty() && home.is_empty();
    if deactivate && active.is_empty() {
        return Space::Why(Message {
            line: words::space_untrusted(&name),
            more: untrusted.first().map(|(_, check)| check.clone()),
        });
    }
    Space::Changes(Files {
        name,
        family,
        deactivate,
        files: if deactivate { active } else { inactive },
        home,
        users,
        untrusted,
        entry,
    })
}

/// Space on the highlighted row: activates a family's trusted files, or
/// one style's file, as one change, or deactivates them where they are
/// all active. Deactivating what a look uses asks first, and the
/// question's yes hands the action back carrying the row's entry. Where
/// Space cannot act, the message says why.
fn space(tab: &Fonts, shared: &Shared, action: &Action) -> Vec<Command> {
    let known = tab.known(shared);
    let files = match space_on(tab, shared, &known) {
        Space::Off(m) | Space::Why(m) => {
            return vec![Command::Change(Change::Say(m))];
        }
        Space::Changes(files) => files,
    };
    let confirmed = matches!(action.carries, Carries::Item(c) if c == files.entry);
    if files.deactivate && !files.users.is_empty() && !confirmed {
        return vec![Command::Request(Request::Ask {
            question: words::deactivate_question(&files.name, &words::users(&files.users, 2)),
            then: Action::item(ROW_SPACE, files.entry),
        })];
    }
    let mut edits = Vec::new();
    let n = files.files.len() + files.home.len();
    if !files.home.is_empty() {
        let Some(folder) = vtium_config_core::fontpick::shared::system_fonts(shared) else {
            return vec![Command::Change(Change::Say(message(words::FONTS_NOT_READ)))];
        };
        let replaces = own::replacements(&files.home, &folder);
        if !confirmed && !replaces.is_empty() {
            return vec![Command::Request(Request::Ask {
                question: vtium_config_core::fontpick::words::install_for_everyone(
                    &files.name,
                    &replaces,
                ),
                then: Action::item(ROW_SPACE, files.entry),
            })];
        }
        for source in files.home {
            let target = match own::destination(&source, &folder) {
                Ok(target) => target,
                Err(why) => return vec![Command::Change(Change::Say(message(why)))],
            };
            edits.push(Edit::Install {
                source,
                target: Some(target.clone()),
            });
            edits.push(Edit::Active {
                path: target,
                change: Some(Batch::Activate),
            });
        }
    }
    let want = if files.deactivate {
        Batch::Deactivate
    } else {
        Batch::Activate
    };
    let draft = &shared.document().content().active;
    for path in files.files {
        // Deactivating a new copy cancels both steps. The installed
        // batch stays as it was, even when this copy was a replacement.
        if files.deactivate
            && let Some((source, _)) = draft.installs().find(|(_, target)| *target == path)
        {
            // An earlier Install only remains a separate choice.
            let history = shared.documents.history();
            let activated = history
                .steps()
                .iter()
                .take(history.made())
                .rev()
                .find(|step| step.before.active.get(&path) != step.after.active.get(&path));
            if activated.is_none_or(|step| step.before.active.install_of(source).is_none()) {
                edits.push(Edit::Install {
                    source: source.to_owned(),
                    target: None,
                });
            }
            let change = activated.and_then(|step| step.before.active.get(&path));
            edits.push(Edit::Active { path, change });
        } else {
            let change = (shared.fonts.held(&path) == files.deactivate).then_some(want);
            edits.push(Edit::Active { path, change });
        }
    }
    let step = match (files.family, files.deactivate) {
        (false, false) => words::activate_step(&files.name),
        (false, true) => words::deactivate_step(&files.name),
        (true, false) => words::activate_family_step(&files.name, n),
        (true, true) => words::deactivate_family_step(&files.name, n),
    };
    let edit = match <[Edit; 1]>::try_from(edits) {
        Ok([one]) => one,
        Err(edits) => Edit::All(edits),
    };
    let mut out = Vec::new();
    // the message goes first, so a change the document refuses replaces
    // it with the reason
    if let Some((first, check)) = files.untrusted.first() {
        out.push(Command::Change(Change::Say(Message {
            line: words::family_untrusted(files.untrusted.len(), first),
            more: Some(check.clone()),
        })));
    }
    out.push(Command::Change(Change::Document(document::Change::new(
        step, edit,
    ))));
    out
}

/// The highlight follows the search's.
pub fn follow(tab: &mut Fonts, shared: &Shared) {
    let Some(at) = tab.search.as_ref().and_then(Search::highlighted) else {
        return;
    };
    let item = tab.known(shared).items.get(at).copied();
    if let Some(item) = item {
        tab.sel = Sel::Item(item);
    }
}

/// A click on a row of the list: the first highlights it, and a click on
/// what is highlighted acts on it as Enter does.
fn clicked(tab: &mut Fonts, shared: &Shared, at: Position) -> Acted<Command> {
    let places = tab.places(shared);
    let Some(&(_, sel)) = places.rows.iter().find(|(r, _)| r.contains(at)) else {
        return Acted::elsewhere(Vec::new());
    };
    if tab.sel == sel {
        return Acted::on_line(enter(tab, shared));
    }
    tab.sel = sel;
    Acted::elsewhere(Vec::new())
}

/// Find's Enter on a font: the font is highlighted, with the filter and
/// the search cleared where they would hide it, and whatever was open
/// over the list closed.
pub(crate) fn go_to(tab: &mut Fonts, shared: &Shared, at: usize) {
    let item = tab.known(shared).items.get(at).copied();
    let Some(item) = item else { return };
    tab.open = Open::Nothing;
    tab.search = None;
    if tab.known(shared).text_row_of(at).is_none() {
        tab.filter = Filter::All;
    }
    tab.sel = Sel::Item(item);
    settle(tab, shared);
}

/// The keys of a font's card: `u` opens the list box of the looks and its
/// pick gives the font to a look, the yes to the question of a font in the
/// home folder makes the pick with the install, `f` shows the family's
/// files in the tree by file type, and Esc goes back to the list.
fn in_card(tab: &mut Fonts, shared: &Shared, action: &Action) -> Vec<Command> {
    let known = tab.known(shared);
    let Open::Card(c) = &tab.open else {
        return Vec::new();
    };
    let id = c.id;
    let row = known.text_row(id).cloned();
    if c.looks.is_some() {
        let choices = card::LookChoices::of(shared);
        let area = tab.seen();
        let below = tab.card_lines(shared);
        let (at, key) = (click(action), pressed(action));
        let Open::Card(c) = &mut tab.open else {
            return Vec::new();
        };
        let Some(lb) = c.looks.as_mut() else {
            return Vec::new();
        };
        let rect = card::looks_rect(lb, &choices, area, below);
        let outcome = match (at, key) {
            (Some(at), _) => lb.click(at, &choices, rect),
            (None, Some(key)) => lb.key(&key, &choices, rect),
            (None, None) => BoxOutcome::Ignored,
        };
        return card::in_looks(c, shared, row.as_ref(), outcome);
    }
    if let Some(choice) = card::answered(action) {
        return row.map_or_else(Vec::new, |row| card::pick(shared, &row, choice, true));
    }
    match action.row {
        card::ROW_USE if row.is_some_and(|r| r.regular) => {
            let Open::Card(c) = &mut tab.open else {
                return Vec::new();
            };
            card::start(c, shared)
        }
        card::ROW_FILES => {
            files(tab, &known, id);
            Vec::new()
        }
        _ if verb(action) == "esc" => {
            tab.open = Open::Nothing;
            Vec::new()
        }
        _ => Vec::new(),
    }
}

/// `f` on a font's card: the list of all fonts by file type, with the
/// family open and highlighted, and each node over it open.
fn files(tab: &mut Fonts, known: &Known, id: crate::tree::NodeId) {
    tab.filter = Filter::All;
    tab.open = Open::Nothing;
    if let Some(e) = known.node_entry(id) {
        for p in known.tree.over(&known.layout, e) {
            set_open(tab, known, p, true);
        }
        set_open(tab, known, e, true);
    }
    tab.sel = Sel::Node(id);
    tab.top = 0;
}

/// The keys of a font's detail: Up and Down scroll it, Esc goes back,
/// and Enter on a font of your own starts its install as a system font.
fn in_detail(tab: &mut Fonts, shared: &Shared, action: &Action) -> Vec<Command> {
    let Open::Detail { item, top, own } = tab.open else {
        return Vec::new();
    };
    let area = tab.seen.get();
    let last = {
        let known = tab.known(shared);
        let (title, entries) = crate::detail::entries(&known, shared, item);
        let rows = crate::detail::rows(&title, &entries, usize::from(area.width));
        crate::detail::last_top(rows.len(), usize::from(area.height))
    };
    match action.row {
        "up.layer.detail" => {
            tab.open = Open::Detail {
                item,
                top: top.min(last).saturating_sub(1),
                own,
            };
        }
        "down.layer.detail" => {
            tab.open = Open::Detail {
                item,
                top: top.saturating_add(1).min(last),
                own,
            };
        }
        "enter.layer.font" => {
            return match tab.system_font(shared) {
                Ok(path) => {
                    tab.open = Open::Detail { item, top: 0, own };
                    let name = tab
                        .file(shared)
                        .map(|f| vtium_config_widgets::canvas::printable(&f.resource.name()))
                        .unwrap_or_default();
                    own::install(name, vec![path])
                }
                Err(why) => say(why),
            };
        }
        _ if verb(action) == "esc" => tab.open = Open::Nothing,
        _ => {}
    }
    Vec::new()
}

/// After an action: the highlight stays on a row the list shows, and the
/// window moves so it shows the highlight. A font or node the list hides
/// only because a node over it is closed, as after Find or a search,
/// opens the nodes over it, so the highlight stays on it.
pub fn settle(tab: &mut Fonts, shared: &Shared) {
    let known = tab.known(shared);
    if tab.filter == Filter::Text {
        if let Some(row) = tab
            .sel
            .item()
            .and_then(|item| known.position(item))
            .and_then(|at| known.text_row_of(at))
        {
            if row.hidden(shared) {
                tab.hidden_open = true;
            } else if tab.search.is_none() {
                tab.group = tab.group_for(row);
            }
        }
    } else if !tab.order(&known, shared).contains(&tab.sel)
        && let Some(e) = tab.sel_entry(&known)
    {
        for p in known.tree.over(&known.layout, e) {
            set_open(tab, &known, p, true);
        }
    }
    let sel = tab.settled_sel(&known, shared);
    let body = tab.pane(&known, shared).body();
    let rows = usize::from(tab.panes(tab.seen.get()).list.height)
        .saturating_sub(list::header(&known).len());
    let top = list::settled(&body, &known, sel, tab.top, rows);
    tab.sel = sel;
    tab.top = top;
}
