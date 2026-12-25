//! What each action does to the tab: the moves through the list or
//! among the matches of a kept filter, Enter on an item, `u`, `p`, `w` and
//! Space, a card's moves, steps, list boxes, typed name and Activate, a
//! detail's scroll, the clicks on each, and Find's request to highlight
//! an item. The navigation module hands the tab an action by its row of
//! the key table, so each arm here answers rows of the tab's nodes, and
//! says whether the action acted on the highlighted line of the list:
//! Enter, Space, `u` and a click on the highlighted row do. The shell keeps the `?` search's row and its
//! keys.
//!
//! References:
//! - ADR-1206 D2: update hands the open tab an action from the key table, and the tab returns commands.
//! - ADR-1403 D11, "The list box", "Search, on ?" and "Fonts the configuration uses but has not activated".
//! - ADR-1201 D4: `u` uses a look on the live console, and `w` lets programs resize the grid after a question.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 12: a search's filter closes once the person acts on a line it found.

use ratatui_core::layout::Position;
use vtium_config_core::document::{Change, ConfEdit, Edit};
use vtium_config_core::names::Typed;
use vtium_config_core::ui::{
    Action, Carries, Change as UiChange, Command, Message, Request, Shared,
};
use vtium_config_widgets::input::{self, Button};
use vtium_config_widgets::keys::{Code, Key, Mods};
use vtium_config_widgets::list_box::Outcome as BoxOutcome;
use vtium_config_widgets::tab::Acted;
use vtium_config_widgets::tab::open_list;

use crate::card::{self, Line};
use crate::draw::Panes;
use crate::list::{self, Item};
use crate::{Card, CardOpen, Looks, NODE_CARD_LIST, Open, missing, resources, view, words};

/// The step of Home and End: past either end of any list.
const FAR: isize = isize::MAX / 2;

/// The row whose action, carrying this item, is the yes to the question
/// of letting programs resize the grid.
const WINDOW_OPS: &str = "window-ops.view.looks";

/// What `WINDOW_OPS` carries when the person answered yes.
const ANSWERED_YES: usize = 1;

/// Acts on `action` and returns the commands it makes, and whether it
/// acted on the highlighted line of the list.
pub fn update(tab: &mut Looks, shared: &Shared, action: Action) -> Acted<Command> {
    if action.is(WINDOW_OPS) && action.carries == Carries::Item(ANSWERED_YES) {
        return Acted::elsewhere(window_ops_on());
    }
    let out = match &tab.open {
        Open::Nothing => browse(tab, shared, &action),
        Open::Card(_) => Acted::elsewhere(card_action(tab, shared, &action)),
        Open::Detail { .. } => {
            if action.is("e.layer.font-set")
                && let Open::Detail {
                    item: Item::FontSet(name),
                    ..
                } = &tab.open
            {
                let name = name.clone();
                return Acted::elsewhere(crate::forms::set_name::edit(tab, shared, &name));
            }
            detail(tab, shared, &action);
            Acted::elsewhere(Vec::new())
        }
    };
    tab.offset = view::settled_offset(tab, shared, tab.seen.get());
    out
}

/// The verb of a row's id, its first part, as `up` in `up.view`.
fn verb(action: &Action) -> &str {
    action.row.split('.').next().unwrap_or("")
}

/// The key an action stands for: the key it carries, or the key its row
/// names, for an action the shell sends with nothing but its row.
fn pressed(action: &Action) -> Option<Key> {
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
        "enter" | "list" => Code::Enter,
        "esc" => Code::Escape,
        "backspace" => Code::Backspace,
        "ctrl-f" => Code::Char('?'),
        _ => return None,
    };
    Some(Key::plain(code))
}

/// The rebuilt TUI's key for the older decoder's, which the action
/// carries.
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
fn click(action: &Action) -> Option<Position> {
    match &action.carries {
        Carries::Key(input::Key::Mouse(m)) if m.button == Button::Press(0) => Some(Position::new(
            u16::try_from(m.col).unwrap_or(u16::MAX),
            u16::try_from(m.row).unwrap_or(u16::MAX),
        )),
        _ => None,
    }
}

/// A line on the message line.
fn say(line: impl Into<String>) -> Vec<Command> {
    vec![Command::Change(UiChange::Say(Message {
        line: line.into(),
        more: None,
    }))]
}

/// The keys and clicks of the list with nothing open over it. Enter,
/// Space, `u` and a click on the highlighted row act on the highlighted
/// line; the moves, `p`, `w` and a first click act on none.
fn browse(tab: &mut Looks, shared: &Shared, action: &Action) -> Acted<Command> {
    if let Some(at) = click(action) {
        return clicked_list(tab, shared, at);
    }
    let item = tab.highlighted(shared);
    match (verb(action), action.row, &item) {
        ("up", ..) => step(tab, shared, -1),
        ("down", ..) => step(tab, shared, 1),
        ("home", ..) => step(tab, shared, -FAR),
        ("end", ..) => step(tab, shared, FAR),
        ("pgup", ..) => step(tab, shared, -page(tab)),
        ("pgdn", ..) => step(tab, shared, page(tab)),
        ("enter", ..) => return Acted::on_line(open(tab, shared, item)),
        (_, "space.view.resources", Some(i)) => {
            return Acted::on_line(resources::space(shared, i));
        }
        (_, "u.view.looks", Some(i)) => return Acted::on_line(use_look(i)),
        (_, "s.view.looks", Some(Item::Look(_) | Item::FontSet(_))) => {
            use vtium_config_core::preview::Article;
            tab.article = match tab.article {
                _ if tab.picture => Article::Styles,
                Article::Standard | Article::Matched { .. } => Article::Styles,
                Article::Styles => Article::Symbols,
                Article::Symbols => Article::Scripts,
                Article::Scripts => Article::Standard,
            };
            tab.picture = false;
        }
        (_, "p.view.looks", Some(Item::Look(_) | Item::FontSet(_))) => {
            tab.picture = !tab.picture;
        }
        (_, WINDOW_OPS, Some(Item::Look(_) | Item::FontSet(_))) => {
            return Acted::elsewhere(window_ops(shared));
        }
        _ => {}
    }
    Acted::elsewhere(Vec::new())
}

/// The rows a page holds in the list.
fn page(tab: &Looks) -> isize {
    isize::try_from(Panes::of(tab.seen.get()).list.height.max(1)).unwrap_or(1)
}

/// Moves the highlight `by` items, among those the filter keeps where
/// there is one, and stops at the ends. A highlight that reaches the
/// section's line or goes past it opens the section, so Down onto the
/// line shows what it holds and End goes to the last pointer theme.
fn step(tab: &mut Looks, shared: &Shared, by: isize) {
    if let Some(filter) = tab.filter.as_mut() {
        filter.step(by);
        if let Some(h) = filter.highlighted() {
            tab.highlight.set(h);
        }
        return;
    }
    let last = list::items(shared).len().saturating_sub(1);
    tab.highlight
        .set(tab.highlight.get().saturating_add_signed(by).min(last));
    tab.open_parts(shared);
}

/// Enter on `item`: a look's card, the section opened or closed, or a
/// detail.
pub(crate) fn open(tab: &mut Looks, shared: &Shared, item: Option<Item>) -> Vec<Command> {
    match item {
        Some(Item::Look(name)) => {
            tab.open = Open::Card(Card::new(name));
            Vec::new()
        }
        Some(Item::Section) => {
            tab.parts = !tab.parts;
            if !tab.parts {
                tab.highlight.set(
                    list::items(shared)
                        .iter()
                        .position(|i| *i == Item::Section)
                        .unwrap_or_default(),
                );
            }
            Vec::new()
        }
        Some(item) => {
            tab.open = Open::Detail { item, top: 0 };
            Vec::new()
        }
        None => Vec::new(),
    }
}

/// A click on an item's row: the first highlights it, and a click on the
/// highlighted row opens it, as Enter does, which acts on the line.
fn clicked_list(tab: &mut Looks, shared: &Shared, at: Position) -> Acted<Command> {
    let places = tab.places(shared);
    let Some(&(_, i)) = places.items.iter().find(|(r, _)| r.contains(at)) else {
        return Acted::elsewhere(Vec::new());
    };
    if i == tab.highlight.get() {
        let item = tab.highlighted(shared);
        return Acted::on_line(open(tab, shared, item));
    }
    tab.highlight.set(i);
    tab.open_parts(shared);
    if let Some(filter) = tab.filter.as_mut() {
        let place = |x: usize| filter.matches().iter().position(|&m| m == x);
        if let (Some(from), Some(to)) = (filter.highlighted().and_then(place), place(i)) {
            let by = isize::try_from(to).unwrap_or(0) - isize::try_from(from).unwrap_or(0);
            filter.step(by);
        }
    }
    Acted::elsewhere(Vec::new())
}

/// The item Find's Enter goes to, where `action` is Find's Enter.
pub(crate) fn found(action: &Action) -> Option<usize> {
    match (action.is("enter.typing.find"), &action.carries) {
        (true, Carries::Item(at)) => Some(*at),
        _ => None,
    }
}

/// Find's Enter on an item: the item is highlighted in the list, with
/// nothing open over it, the filter cleared and the section that holds
/// it open, so the item shows. A form, a color scheme's screens or a name
/// being typed close as Esc closes them, so none of them reads Find's
/// Enter as its own.
pub(crate) fn go_to(tab: &mut Looks, shared: &Shared, at: usize) {
    if at < list::items(shared).len() {
        tab.form = None;
        tab.scheme = None;
        tab.naming = None;
        tab.highlight.set(at);
        tab.open = Open::Nothing;
        tab.filter = None;
        tab.open_parts(shared);
    }
}

/// `u`: uses the look on the live console. The live console's module
/// decides whether the console can take it, and says why where it cannot,
/// in the words every screen uses. Use acts on a look alone, so on any
/// other item the message line says so.
///
/// References:
/// - ADR-1201 D4, its note of 2026-11-29: Use applies a look, and a font set reaches the console only through a look.
fn use_look(item: &Item) -> Vec<Command> {
    match item {
        Item::Look(name) => vec![Command::Change(UiChange::Use(name.clone()))],
        _ => say(words::USE_A_LOOK),
    }
}

/// `w`: asks whether to let programs resize the console's grid, or says
/// that the document already lets them.
///
/// References:
/// - ADR-1201 D4, "Sizes, live on a vtium console": `w` asks, and only a yes sets `allow-window-ops`.
fn window_ops(shared: &Shared) -> Vec<Command> {
    let on = vtium_settings::keys::find("allow-window-ops").is_some_and(|k| {
        vtium_config_core::commands::value_text(k, Some(shared.document().text())).0 == "on"
    });
    if on {
        return say(words::WINDOW_OPS_ON);
    }
    vec![Command::Request(Request::Ask {
        question: words::WINDOW_OPS_QUESTION.to_owned(),
        then: Action::item(WINDOW_OPS, ANSWERED_YES),
    })]
}

/// The yes to `w`'s question: `allow-window-ops = on`, as one change.
fn window_ops_on() -> Vec<Command> {
    let key = vtium_settings::keys::find("allow-window-ops").map_or("allow-window-ops", |k| k.name);
    vec![Command::Change(UiChange::Document(Change::new(
        words::WINDOW_OPS_STEP,
        Edit::Conf(vec![ConfEdit::Top {
            key,
            value: Some("on".to_owned()),
        }]),
    )))]
}

/// A detail's keys: Up and Down scroll it, and Esc goes back to the list
/// with the same item highlighted.
fn detail(tab: &mut Looks, shared: &Shared, action: &Action) {
    let last = match &tab.open {
        Open::Detail { item, .. } => {
            let used = shared.fonts.used();
            resources::detail(shared, item, used)
                .map_or(0, |d| view::detail_last_top(&d, tab.seen.get()))
        }
        _ => return,
    };
    if verb(action) == "esc" {
        tab.open = Open::Nothing;
        return;
    }
    let Open::Detail { top, .. } = &mut tab.open else {
        return;
    };
    match verb(action) {
        "up" => *top = top.saturating_sub(1),
        "down" => *top = top.saturating_add(1).min(last),
        _ => {}
    }
}

/// The keys and clicks of an open card.
fn card_action(tab: &mut Looks, shared: &Shared, action: &Action) -> Vec<Command> {
    let Open::Card(c) = &mut tab.open else {
        return Vec::new();
    };
    let text = shared.document().text();
    // Undo took away the copy of a built-in look that the card followed,
    // so the card shows the built-in look again
    if list::look(text, &c.name).is_none()
        && let Some(from) = c.copied_from.take()
    {
        c.name = from;
    }
    let Some(look) = list::look(text, &c.name) else {
        tab.open = Open::Nothing;
        return Vec::new();
    };
    match &c.open {
        CardOpen::Typing(_) => typing(tab, shared, action),
        CardOpen::Cell(_) => typing_cell(tab, shared, &look, action),
        CardOpen::List { .. } => list_box(tab, shared, &look, action),
        CardOpen::Picker => picking(tab, shared, &look, action),
        CardOpen::Missing { .. } => missing_view(tab, shared, action),
        CardOpen::Nothing => card_keys(tab, shared, &look, action),
    }
}

/// The set on the card and, for a compiled set, the look that supplies
/// its sources. An explicit choice of the built-in font needs no file.
pub(super) fn editable_set(
    shared: &Shared,
    look: &str,
) -> Option<(String, Option<vtium_settings::looks::BuiltinLook>)> {
    let look = list::look(shared.document().text(), look)?;
    let name = card::font_set(shared, &look)?;
    let compiled = card::compiled_look(shared, &look).or_else(|| {
        vtium_font_helper::frit::RESERVED
            .contains(&name.as_str())
            .then_some(vtium_settings::looks::BuiltinLook::Builtin)
    });
    if compiled.is_none() {
        crate::sizes::font_set_text(shared, &name)?;
    }
    Some((name, compiled))
}

/// Editing through a look leaves the other looks on the original set.
/// Editing through the set itself changes it for everyone who uses it.
fn edit_for_look(tab: &mut Looks, shared: &Shared, look: &str) -> Vec<Command> {
    let Some((name, compiled)) = editable_set(shared, look) else {
        return say(words::CHOOSE_SET);
    };
    let out = if let Some(b) = compiled {
        let Some(form) = crate::forms::set_read::compiled_form(shared, &name, b) else {
            return say(words::CHOOSE_SET);
        };
        tab.form = Some(form);
        say(crate::forms::words::edit_copies_set(&name))
    } else {
        crate::forms::set_name::edit(tab, shared, &name)
    };
    if let Some(form) = &mut tab.form {
        form.for_look = Some(look.to_owned());
        let sets = vtium_config_core::fontset::change::Sets::of(shared);
        let (top, users) = sets.named_by(&name);
        if form.editing.is_some() && (top || users.iter().any(|l| l != look)) {
            form.editing = None;
            form.frit.name = sets.copy_name(&name);
            form.opened = form.frit.clone();
            return say(words::COPY_SHARED);
        }
    }
    out
}

/// The card's own keys: Up and Down between its rows, Left and Right
/// step a line, Enter opens a line's list box, types the name or opens
/// what the look misses, `A` activates its fonts, `u` uses it, and Esc
/// goes back to the list with the look highlighted.
fn card_keys(tab: &mut Looks, shared: &Shared, look: &list::Look, action: &Action) -> Vec<Command> {
    if let Some(at) = click(action) {
        return clicked_card(tab, shared, look, at);
    }
    let roles = missing::roles(shared.fonts.used(), &look.name).len();
    let Open::Card(c) = &mut tab.open else {
        return Vec::new();
    };
    let last = last_row(c, roles);
    match action.row {
        "e.layer.look" => return edit_for_look(tab, shared, &look.name),
        "up.layer.look" => c.row = c.row.saturating_sub(1),
        "down.layer.look" => c.row = c.row.saturating_add(1).min(last),
        "left.layer.look" | "right.layer.look" => {
            let by = if action.row.starts_with("left") {
                -1
            } else {
                1
            };
            let out = c
                .line()
                .map(|line| card::step(shared, look, line, by))
                .unwrap_or_default();
            c.follow_copy(shared, look, !out.is_empty());
            return out;
        }
        "esc.layer.look" => {
            let name = c.name.clone();
            tab.open = Open::Nothing;
            if let Some(at) = list::items(shared)
                .iter()
                .position(|i| *i == Item::Look(name.clone()))
            {
                tab.highlight.set(at);
            }
        }
        "shift-a.layer.look" => return missing::activate(shared.fonts.used(), &look.name),
        "u.layer.look" => return use_look(&Item::Look(look.name.clone())),
        NEXT_LOOK => next_look(tab, shared, 1),
        PREVIOUS_LOOK => next_look(tab, shared, -1),
        row if verb(action) == "enter" || row.starts_with("list.") => {
            return enter_card(tab, shared, look);
        }
        _ => {}
    }
    Vec::new()
}

/// The row of the card's key that opens the next look's card.
const NEXT_LOOK: &str = "next.layer.look";

/// The row of the card's key that opens the card of the look before.
const PREVIOUS_LOOK: &str = "previous.layer.look";

/// `n` and `p` on a card: the card of the look `by` places after this
/// one among the looks of the list, built-in looks included, with the
/// same row highlighted where the other look's card has it, so a person
/// sets one line on each look in turn without the list. The list's
/// highlight follows, so Esc goes back to the look the card shows. Past
/// either end of the looks, the card stays.
///
/// References:
/// - The UI spec's gaps.md, looks 3: a look's card offers keys for the next and previous look.
fn next_look(tab: &mut Looks, shared: &Shared, by: isize) {
    let Open::Card(c) = &mut tab.open else {
        return;
    };
    let items = list::items(shared);
    let looks: Vec<(usize, &String)> = items
        .iter()
        .enumerate()
        .filter_map(|(at, i)| match i {
            Item::Look(name) => Some((at, name)),
            _ => None,
        })
        .collect();
    let Some(here) = looks.iter().position(|(_, name)| **name == c.name) else {
        return;
    };
    let Some(&(at, name)) = here.checked_add_signed(by).and_then(|i| looks.get(i)) else {
        return;
    };
    let roles = missing::roles(shared.fonts.used(), name).len();
    c.name = name.clone();
    c.row = c.row.min(last_row(c, roles));
    tab.highlight.set(at);
}

/// The card's last row: its last line, or while More details is open,
/// the last of the look's `roles` role rows.
fn last_row(c: &Card, roles: usize) -> usize {
    let rows = if c.more { roles } else { 0 };
    c.lines().len().saturating_add(rows).saturating_sub(1)
}

/// Enter on the card's highlighted row: a line's list box, the font
/// picker, More details opened or closed, the name or the smallest cell
/// typed, or what the look misses. A built-in look's name stays, and the
/// message line says so.
fn enter_card(tab: &mut Looks, shared: &Shared, look: &list::Look) -> Vec<Command> {
    let Open::Card(c) = &mut tab.open else {
        return Vec::new();
    };
    match c.line() {
        Some(Line::Font) => {
            tab.picker.get_mut().open();
            c.open = CardOpen::Picker;
        }
        Some(Line::More) => c.more = !c.more,
        Some(Line::UsedBy) => return card::make_console_s(shared, look),
        Some(Line::Name) if look.builtin.is_some() => {
            return say(words::cannot_rename_built_in(&look.name));
        }
        Some(Line::Name) => c.open = CardOpen::Typing(Typed::offer(look.name.clone())),
        Some(Line::MinCell) => {
            let now = look.min_cell.as_deref().unwrap_or(words::CELL_ANY);
            c.open = CardOpen::Cell(now.to_owned());
            return say(words::TYPE_CELL);
        }
        Some(line) => {
            let choices = card::choices(shared, look, line);
            c.open = CardOpen::List {
                list: Box::new(open_list(NODE_CARD_LIST, &choices)),
                line,
            };
        }
        None => c.open = CardOpen::Missing { top: 0 },
    }
    Vec::new()
}

/// A click on a card's row: the first highlights it, and a click on the
/// highlighted row acts as Enter does.
fn clicked_card(tab: &mut Looks, shared: &Shared, look: &list::Look, at: Position) -> Vec<Command> {
    let places = tab.places(shared);
    let Some(&(_, row)) = places.card.iter().find(|(r, _)| r.contains(at)) else {
        return Vec::new();
    };
    let Open::Card(c) = &mut tab.open else {
        return Vec::new();
    };
    if c.row == row {
        return enter_card(tab, shared, look);
    }
    c.row = row;
    Vec::new()
}

/// The keys and clicks of a line's list box: a kept pick is one change,
/// and Esc closes the box unchanged.
fn list_box(tab: &mut Looks, shared: &Shared, look: &list::Look, action: &Action) -> Vec<Command> {
    let area = tab.seen.get();
    let Open::Card(c) = &mut tab.open else {
        return Vec::new();
    };
    let CardOpen::List { list, line } = &mut c.open else {
        return Vec::new();
    };
    let line = *line;
    let choices = card::choices(shared, look, line);
    let probe = Card {
        name: c.name.clone(),
        row: c.row,
        more: c.more,
        open: CardOpen::Nothing,
        copied_from: None,
    };
    let rect = view::list_box_rect(&probe, list, &choices, area);
    let outcome = match (click(action), pressed(action)) {
        (Some(at), _) => list.click(at, &choices, rect),
        (None, Some(key)) => list.key(&key, &choices, rect),
        (None, None) => BoxOutcome::Ignored,
    };
    match outcome {
        BoxOutcome::Kept(value) => {
            c.open = CardOpen::Nothing;
            let out = card::pick(shared, look, line, value);
            c.follow_copy(shared, look, !out.is_empty());
            out
        }
        BoxOutcome::Closed => {
            c.open = CardOpen::Nothing;
            Vec::new()
        }
        BoxOutcome::Moved | BoxOutcome::Searched | BoxOutcome::Ignored | BoxOutcome::Outside => {
            Vec::new()
        }
    }
}

/// The keys of the font picker: a character or Backspace changes the name
/// typed, Up and Down move the highlight, Esc goes back to the card, and
/// Enter gives the look the highlighted font through vtium-config-core's
/// pick, as one change, with the message line saying what changed. A
/// change to a built-in look goes into a copy of the person's own, whose
/// card then shows. Where the pick cannot take the font, the card shows
/// again and the message line says why.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, decision 10: the first change to a built-in look copies it under a name of the person's own.
fn picking(tab: &mut Looks, shared: &Shared, look: &list::Look, action: &Action) -> Vec<Command> {
    let rows = crate::picker::rows(tab.seen.get());
    let Open::Card(c) = &mut tab.open else {
        return Vec::new();
    };
    let picker = tab.picker.get_mut();
    picker.refresh(shared, rows);
    if action.is(crate::picker::VISIBILITY) {
        picker.toggle_visibility();
        return Vec::new();
    }
    let Some(key) = pressed(action) else {
        return Vec::new();
    };
    match picker.key(&key, rows) {
        crate::picker::Outcome::Moved => Vec::new(),
        crate::picker::Outcome::Closed => {
            c.open = CardOpen::Nothing;
            Vec::new()
        }
        crate::picker::Outcome::Picked(family) => {
            let picked = crate::picker::with_pick(shared, &picker.files, |p| {
                p.pick(&look.name, &family, None)
            });
            c.open = CardOpen::Nothing;
            match picked {
                Ok(made) => {
                    let out = crate::forms::made(made);
                    c.follow_copy(shared, look, !out.is_empty());
                    out
                }
                Err(why) => say(why),
            }
        }
    }
}

impl Card {
    /// Keep the card on the new look after changing a built-in look.
    pub(crate) fn follow_copy(&mut self, shared: &Shared, look: &list::Look, changed: bool) {
        if changed && let Some(copy) = card::copy_of(shared, look) {
            self.copied_from = Some(look.name.clone());
            self.name = copy;
        }
    }
}

/// The keys of the look's name being typed, which opens on the name the
/// look has: the first character typed replaces that name whole,
/// Backspace edits it, Enter renames the look as one change, and Esc
/// keeps the name it had. Enter with nothing typed keeps the name too. A
/// name the document refuses, such as one another look has, stays typed
/// and offered again, and the message line says why.
fn typing(tab: &mut Looks, shared: &Shared, action: &Action) -> Vec<Command> {
    let Open::Card(c) = &mut tab.open else {
        return Vec::new();
    };
    let CardOpen::Typing(typed) = &mut c.open else {
        return Vec::new();
    };
    match action.row {
        "enter.typing" => {
            let new = match typed.text().trim() {
                "" => c.name.clone(),
                t => t.to_owned(),
            };
            match card::rename(shared, &c.name, &new) {
                Ok(out) => {
                    c.name = new;
                    c.open = CardOpen::Nothing;
                    out
                }
                Err(why) => {
                    typed.offer_again();
                    say(why)
                }
            }
        }
        "esc.typing" => {
            c.open = CardOpen::Nothing;
            Vec::new()
        }
        "backspace.typing" => {
            typed.erase();
            Vec::new()
        }
        "char.typing" | "q.typing" => {
            if let Some(ch) = pressed(action).and_then(|k| k.typed()) {
                typed.put(ch);
            }
            Vec::new()
        }
        _ => Vec::new(),
    }
}

/// The keys of the look's smallest cell being typed: a character or
/// Backspace edits it, Enter sets it as one change, and Esc keeps the
/// cell it had. A text that is not a cell stays typed, and the message
/// line says why.
///
/// References:
/// - ADR-1304 D7: `min-cell` is `any`, or a width and a height in pixels.
fn typing_cell(
    tab: &mut Looks,
    shared: &Shared,
    look: &list::Look,
    action: &Action,
) -> Vec<Command> {
    let Open::Card(c) = &mut tab.open else {
        return Vec::new();
    };
    let CardOpen::Cell(text) = &mut c.open else {
        return Vec::new();
    };
    match action.row {
        "enter.typing" => match card::typed_cell(text) {
            Ok(value) => {
                c.open = CardOpen::Nothing;
                if value == look.min_cell {
                    return Vec::new();
                }
                let out = card::pick(shared, look, Line::MinCell, value);
                c.follow_copy(shared, look, !out.is_empty());
                out
            }
            Err(why) => say(why),
        },
        "esc.typing" => {
            c.open = CardOpen::Nothing;
            Vec::new()
        }
        "backspace.typing" => {
            text.pop();
            Vec::new()
        }
        "char.typing" | "q.typing" => {
            if let Some(ch) = pressed(action).and_then(|k| k.typed()) {
                text.push(ch);
            }
            Vec::new()
        }
        _ => Vec::new(),
    }
}

/// The keys of what the look still misses: Up and Down scroll it, `A`
/// activates what can be activated, and Esc goes back to the card.
fn missing_view(tab: &mut Looks, shared: &Shared, action: &Action) -> Vec<Command> {
    let name = match &tab.open {
        Open::Card(c) => c.name.clone(),
        _ => return Vec::new(),
    };
    let width = usize::from(tab.seen.get().width).saturating_sub(6);
    let rows = view::misses_lines(shared, &name, width).len();
    let room = usize::from(tab.seen.get().height.saturating_sub(2));
    let last = rows.saturating_sub(room);
    if action.row == "shift-a.layer.look" {
        return missing::activate(shared.fonts.used(), &name);
    }
    let Open::Card(c) = &mut tab.open else {
        return Vec::new();
    };
    let CardOpen::Missing { top } = &mut c.open else {
        return Vec::new();
    };
    match action.row {
        "esc.layer.look" => c.open = CardOpen::Nothing,
        "up.layer.look" => *top = top.saturating_sub(1),
        "down.layer.look" => *top = top.saturating_add(1).min(last),
        _ => {}
    }
    Vec::new()
}
