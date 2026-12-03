//! The color scheme editor: the twenty colors of a scheme of the person's
//! own, which are the sixteen colors, the foreground, the background, the
//! cursor and the selection, laid out as a grid of two columns. Up and
//! Down move within a column, and Left and Right move between the
//! columns. Enter opens the highlighted color's list box: first a choice
//! to type the color, then the scheme's own sixteen colors by name, and
//! for the cursor and the selection, a choice that leaves the color
//! unset. `#` types the color straight away, as `#` and six hex digits.
//!
//! Each color kept is one change of the document, which Undo takes back
//! and Save makes real. The change replaces the scheme's whole text,
//! written by vtium-config-core's [`vtium_config_core::schemes::edited`],
//! which keeps the comment lines at the head of the text. A color set to
//! the value it has already changes nothing.
//!
//! The editor reads the scheme's colors from the document each time it
//! draws or acts, so an Undo shows at once. [`super::screen`] draws it.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet's notes on color schemes: the editor, its colors and their swatches, the list box and the typed hex.
//! - ADR-1403 D11, "The list box": a color's choices open under its line, and a kept pick is one change.
//! - ADR-1205 D10, "The file format": Ghostty's theme format and the keys vtium reads.

use ratatui_core::layout::Rect;
use std::borrow::Cow;
use vtium_config_core::document::{Change, Edit, SchemeEdit};
use vtium_config_core::ui::{Action, Change as UiChange, Command, Shared};
use vtium_config_widgets::list_box::{ListBox, Outcome};
use vtium_config_widgets::tab::Choices;
use vtium_term::{Palette, Rgb, Special};

use super::words;
use crate::forms::{click, pressed, say, verb};
use crate::resources;

/// The node of the editor with nothing open over its colors.
pub const NODE: &str = "looks.scheme-edit";
/// The node of a color's list box.
pub const NODE_LIST: &str = "looks.scheme-edit.list";
/// The node of a color being typed.
pub const NODE_TYPING: &str = "looks.scheme-edit.typing";
/// The search row while the person types in the list box's search.
const NODE_SEARCH: &str = "any.search.list";

/// One color the editor sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    /// One of the sixteen colors, by its number.
    Color(u8),
    Foreground,
    Background,
    /// The cursor's color, which a scheme can leave unset.
    Cursor,
    /// The selection's background, which a scheme can leave unset.
    Selection,
}

/// The rows of the grid under the sixteen colors: the foreground beside
/// the background, then the cursor beside the selection.
pub const OTHERS: [[Slot; 2]; 2] = [
    [Slot::Foreground, Slot::Background],
    [Slot::Cursor, Slot::Selection],
];

/// The rows of the grid: eight of the sixteen colors, 0 to 7 at the left
/// and 8 to 15 at the right, then [`OTHERS`].
pub const ROWS: usize = 10;

impl Slot {
    /// The color at `row` and `column` of the grid.
    pub fn at(row: usize, column: usize) -> Option<Slot> {
        let column = column.min(1);
        match row {
            0..8 => u8::try_from(row.saturating_add(column.saturating_mul(8)))
                .ok()
                .map(Slot::Color),
            _ => OTHERS
                .get(row.saturating_sub(8))
                .and_then(|r| r.get(column))
                .copied(),
        }
    }

    /// The label beside the color's swatch.
    pub fn label(self) -> String {
        match self {
            Slot::Color(n) => format!("{n:>2} {}", words::name(n)),
            Slot::Foreground => words::FOREGROUND.to_owned(),
            Slot::Background => words::BACKGROUND.to_owned(),
            Slot::Cursor => words::CURSOR.to_owned(),
            Slot::Selection => words::SELECTION.to_owned(),
        }
    }

    /// What the color is called in a change's name and on the message
    /// line.
    pub fn what(self) -> String {
        match self {
            Slot::Color(n) => words::name(n),
            _ => words::what(&self.label()),
        }
    }

    /// Whether the scheme can leave the color unset.
    pub fn unsettable(self) -> bool {
        matches!(self, Slot::Cursor | Slot::Selection)
    }

    /// The color's value in `p`, `None` where it is unset.
    pub fn of(self, p: &Palette) -> Option<Rgb> {
        match self {
            Slot::Color(n) => Some(p.color(n)),
            Slot::Foreground => Some(p.fg()),
            Slot::Background => Some(p.bg()),
            Slot::Cursor => p.special(Special::Cursor),
            Slot::Selection => p.special(Special::SelectionBg),
        }
    }

    /// Sets the color in `p` to `rgb`, or with `None` leaves it unset
    /// where it can be.
    fn set(self, p: &mut Palette, rgb: Option<Rgb>) {
        match (self, rgb) {
            (Slot::Color(n), Some(c)) => p.set_color(n, c),
            (Slot::Foreground, Some(c)) => p.set_fg(c),
            (Slot::Background, Some(c)) => p.set_bg(c),
            (Slot::Cursor, c) => p.set_special(Special::Cursor, c),
            (Slot::Selection, c) => p.set_special(Special::SelectionBg, c),
            _ => {}
        }
    }
}

/// What is open over the editor's colors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Open {
    /// Nothing: the arrows move between the colors.
    Nothing,
    /// The highlighted color's choices, in the list box under it.
    List(Box<ListBox>),
    /// The highlighted color, being typed.
    Typing(String),
}

/// The editor on the person's own scheme `name`: the highlighted color,
/// by its row and column in the grid, and what is open over the colors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Editor {
    pub name: String,
    pub row: usize,
    pub column: usize,
    pub open: Open,
}

impl Editor {
    /// The editor on `name`, with color 0 highlighted.
    pub fn new(name: impl Into<String>) -> Editor {
        Editor {
            name: name.into(),
            row: 0,
            column: 0,
            open: Open::Nothing,
        }
    }

    /// The highlighted color.
    pub fn slot(&self) -> Slot {
        Slot::at(self.row, self.column).unwrap_or(Slot::Color(0))
    }

    /// The node the editor is on.
    pub fn node(&self) -> &'static str {
        match &self.open {
            Open::Nothing => NODE,
            Open::List(list) if list.filter().is_some_and(|f| f.typing()) => NODE_SEARCH,
            Open::List(_) => NODE_LIST,
            Open::Typing(_) => NODE_TYPING,
        }
    }

    /// The open list box, if one is.
    pub fn list(&self) -> Option<&ListBox> {
        match &self.open {
            Open::List(list) => Some(list),
            _ => None,
        }
    }
}

/// One choice of a color's list box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// Lets the person type the color.
    Type,
    /// The scheme's color numbered `n`, which is `rgb`.
    Named(u8, Rgb),
    /// Leaves the color unset.
    Unset,
}

/// The choices of the color `slot` of the scheme `p`: typing it, the
/// scheme's own sixteen colors by name, and for the cursor and the
/// selection, leaving it unset. Each named choice starts with its swatch,
/// which the screen colors where color is on.
pub struct Picks {
    pub slot: Slot,
    pub now: Option<Rgb>,
    pub picks: Vec<Pick>,
}

/// The cells of a swatch and the blank after it, before a named choice's
/// text.
pub const SWATCH: &str = "██ ";

impl Picks {
    /// The choices of `slot` in the scheme `p`.
    pub fn of(slot: Slot, p: &Palette) -> Picks {
        let mut picks = vec![Pick::Type];
        picks.extend((0u8..16).map(|n| Pick::Named(n, p.color(n))));
        if slot.unsettable() {
            picks.push(Pick::Unset);
        }
        Picks {
            slot,
            now: slot.of(p),
            picks,
        }
    }
}

impl Choices<Pick> for Picks {
    fn count(&self) -> usize {
        self.picks.len()
    }

    fn text(&self, choice: usize) -> Cow<'_, str> {
        match self.picks.get(choice) {
            Some(Pick::Type) => Cow::Borrowed(words::TYPE_CHOICE),
            Some(Pick::Named(n, rgb)) => Cow::Owned(format!(
                "{SWATCH}{}",
                words::named_choice(*n, &resources::hex(*rgb))
            )),
            Some(Pick::Unset) => Cow::Borrowed(words::UNSET_CHOICE),
            None => Cow::Borrowed(""),
        }
    }

    /// The choice of the color as it is: the color of its own number for
    /// one of the sixteen, else the first named color of its value, or
    /// leaving it unset.
    fn current(&self) -> Option<usize> {
        let own = match self.slot {
            Slot::Color(n) => Some(n),
            _ => None,
        };
        let by_value = |want: Option<u8>| {
            self.picks.iter().position(|p| match (p, self.now) {
                (Pick::Named(n, rgb), Some(now)) => *rgb == now && want.is_none_or(|w| w == *n),
                (Pick::Unset, None) => true,
                _ => false,
            })
        };
        own.and_then(|n| by_value(Some(n)))
            .or_else(|| by_value(None))
    }

    fn keep(&self, choice: usize) -> Pick {
        self.picks.get(choice).copied().unwrap_or(Pick::Type)
    }
}

/// The colors of the scheme `name` as the document holds them, or why
/// they cannot be read; `None` once the scheme is gone.
pub fn colors(shared: &Shared, name: &str) -> Option<Result<Palette, String>> {
    super::by_name(shared, name).and_then(|s| super::colors(shared, &s))
}

/// The choices of the highlighted color, where the scheme reads.
pub fn picks(ed: &Editor, shared: &Shared) -> Option<Picks> {
    let p = colors(shared, &ed.name)?.ok()?;
    Some(Picks::of(ed.slot(), &p))
}

/// The color that the typed text `typed` names: `#` and six hex digits,
/// or the six digits alone, in either case.
pub fn typed_color(typed: &str) -> Option<Rgb> {
    let digits = typed.trim();
    let digits = digits.strip_prefix('#').unwrap_or(digits);
    if digits.len() != 6 || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |at: usize| {
        digits
            .get(at..at.saturating_add(2))
            .and_then(|h| u8::from_str_radix(h, 16).ok())
    };
    Some(Rgb::new(byte(0)?, byte(2)?, byte(4)?))
}

/// The one change that sets the color `slot` of the scheme `name` to
/// `rgb`, or with `None` leaves it unset; nothing where the color has
/// that value already or the scheme does not read.
pub fn set(shared: &Shared, name: &str, slot: Slot, rgb: Option<Rgb>) -> Vec<Command> {
    let Some(Ok(mut p)) = colors(shared, name) else {
        return Vec::new();
    };
    if slot.of(&p) == rgb || (rgb.is_none() && !slot.unsettable()) {
        return Vec::new();
    }
    slot.set(&mut p, rgb);
    let old = super::own_text(shared, name);
    let text = vtium_config_core::schemes::edited(old.as_deref(), &words::edited_comment(name), &p);
    let step = match rgb {
        Some(c) => words::color_set(name, &slot.what(), &resources::hex(c)),
        None => words::color_unset(name, &slot.what()),
    };
    vec![Command::Change(UiChange::Document(Change::new(
        step,
        Edit::Scheme {
            scheme: name.to_owned(),
            edit: SchemeEdit::Keep(text),
        },
    )))]
}

/// What the editor does with `action`, in the viewer `area`: its
/// commands, and whether the editor closes, as Esc on its colors does.
pub fn update(
    ed: &mut Editor,
    shared: &Shared,
    action: &Action,
    area: Rect,
) -> (Vec<Command>, bool) {
    match &ed.open {
        Open::Nothing => keys(ed, shared, action),
        Open::List(_) => (list_box(ed, shared, action, area), false),
        Open::Typing(_) => (typing(ed, shared, action), false),
    }
}

/// The keys on the colors: the arrows move, Enter opens the list box,
/// `#` types the color, and Esc closes the editor.
fn keys(ed: &mut Editor, shared: &Shared, action: &Action) -> (Vec<Command>, bool) {
    match action.row {
        "up.layer.scheme-edit" => ed.row = ed.row.saturating_sub(1),
        "down.layer.scheme-edit" => ed.row = ed.row.saturating_add(1).min(ROWS.saturating_sub(1)),
        "left.layer.scheme-edit" => ed.column = 0,
        "right.layer.scheme-edit" => ed.column = 1,
        "enter.layer.scheme-edit" => {
            if let Some(choices) = picks(ed, shared) {
                ed.open = Open::List(Box::new(ListBox::open(NODE_LIST, &choices)));
            }
        }
        "hash.layer.scheme-edit" => return (start_typing(ed, shared), false),
        _ if verb(action) == "esc" => return (Vec::new(), true),
        _ => {}
    }
    (Vec::new(), false)
}

/// Opens the typing of the highlighted color, where the scheme reads.
fn start_typing(ed: &mut Editor, shared: &Shared) -> Vec<Command> {
    if !matches!(colors(shared, &ed.name), Some(Ok(_))) {
        return Vec::new();
    }
    ed.open = Open::Typing("#".to_owned());
    say(words::type_color(&ed.slot().what()))
}

/// The keys and clicks of the list box: a kept color is one change,
/// Type a color opens the typing, and Esc closes the box unchanged.
fn list_box(ed: &mut Editor, shared: &Shared, action: &Action, area: Rect) -> Vec<Command> {
    let Some(choices) = picks(ed, shared) else {
        ed.open = Open::Nothing;
        return Vec::new();
    };
    let rect = super::screen::list_rect(ed, &choices, area);
    let Open::List(list) = &mut ed.open else {
        return Vec::new();
    };
    let outcome = match (click(action), pressed(action)) {
        (Some(at), _) => list.click(at, &choices, rect),
        (None, Some(key)) => list.key(&key, &choices, rect),
        (None, None) => Outcome::Ignored,
    };
    match outcome {
        Outcome::Kept(Pick::Type) => start_typing(ed, shared),
        Outcome::Kept(Pick::Named(_, rgb)) => {
            ed.open = Open::Nothing;
            set(shared, &ed.name, ed.slot(), Some(rgb))
        }
        Outcome::Kept(Pick::Unset) => {
            ed.open = Open::Nothing;
            set(shared, &ed.name, ed.slot(), None)
        }
        Outcome::Closed => {
            ed.open = Open::Nothing;
            Vec::new()
        }
        Outcome::Moved | Outcome::Searched | Outcome::Ignored | Outcome::Outside => Vec::new(),
    }
}

/// The keys of a color being typed: a character or Backspace edits it,
/// Enter keeps it as one change, and Esc drops it. A text that names no
/// color stays typed, and the message line says why.
fn typing(ed: &mut Editor, shared: &Shared, action: &Action) -> Vec<Command> {
    let Open::Typing(text) = &mut ed.open else {
        return Vec::new();
    };
    match action.row {
        "enter.typing" => match typed_color(text) {
            Some(rgb) => {
                ed.open = Open::Nothing;
                set(shared, &ed.name, ed.slot(), Some(rgb))
            }
            None => say(words::not_a_color(text)),
        },
        "esc.typing" => {
            ed.open = Open::Nothing;
            Vec::new()
        }
        "backspace.typing" => {
            text.pop();
            Vec::new()
        }
        "char.typing" | "q.typing" => {
            if let Some(ch) = pressed(action).and_then(|k| k.typed())
                && text.chars().count() < 16
            {
                text.push(ch);
            }
            Vec::new()
        }
        _ => Vec::new(),
    }
}
