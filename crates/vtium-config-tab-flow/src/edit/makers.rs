//! The part makers. Enter on a template in PARTS, or on an empty place in
//! NEW PATH, opens its stage's maker, which asks one question and lists
//! the choices that answer it: the whole-kind and nothing choices first,
//! then, under OR CHOOSE BY, the ways to choose by one match key, each of
//! which opens its picker ([`super::pickers`]) as the list box under the
//! choice. A choice makes a part,
//! which joins its group in PARTS; from NEW PATH it also goes into the new
//! path. New terminal… makes a terminal with the next free name, and from
//! NEW PATH opens the new terminal's card.
//!
//! Making a part changes no document: the parts are the tab's own until a
//! path that holds them is added.
//!
//! References:
//! - ADR-1403 D7, "Templates and the part makers": the makers' headings,
//!   questions, choices and words, and what a choice makes.
//! - ADR-1403 D7, "The nothing choices": No input and Nowhere.
//! - ADR-1204 D16: the built-in looks, which the Look maker offers
//!   beside the draft's own.
//! - ADR-1405 D4: the picker opens as the list box over the maker.

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Position, Rect};
use vtium_config_core::route;
use vtium_config_core::ui::{Action, Change, Command};
use vtium_config_widgets::canvas::{cells, fit};
use vtium_config_widgets::list_box::Outcome;
use vtium_config_widgets::roles::Role;
use vtium_settings::looks::BuiltinLook;

use super::card::Card;
use super::pickers::{self, Pick, Picker, Picks};
use super::{Typed, plan, typing, verb, words};
use crate::page::Model;
use crate::page::draw::Sheet;
use crate::page::layout::{Obj, Slot};
use crate::parts::{self, Stage};
use crate::paths::{ANY_KEYBOARD, ANY_POINTER, Piece};
use crate::{FlowTab, Level, say};

/// An open part maker: its stage, whether it was opened from NEW PATH, the
/// choice under the cursor, and its picker, while one is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Maker {
    pub stage: Stage,
    pub from_new: bool,
    pub line: usize,
    pub picker: Option<Picker>,
}

impl Maker {
    /// The node of the interface tree the maker is on.
    pub fn node(&self) -> &'static str {
        match &self.picker {
            None => "flow.maker",
            Some(Picker { typing: None, .. }) => "flow.maker.picker",
            Some(_) => "flow.maker.picker.typing",
        }
    }
}

/// What choosing a maker's choice does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Make {
    /// Makes this part, as All keyboards or No input.
    Part(Piece),
    /// Opens the picker of the values of this match key.
    Filter(&'static str),
    /// Makes a terminal of its own, with the next free name.
    NewTerminal,
}

/// One choice of a maker: its label, what it catches, and what choosing
/// it does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub label: String,
    pub about: String,
    pub make: Make,
}

/// The choices that match by one key, each with its key, its label and
/// what it catches: a display's first, then an input's.
const FILTERS: [(&str, &str, &str); 11] = [
    ("edid", words::THIS_MONITOR, words::THIS_MONITOR_ABOUT),
    ("connector", words::CONNECTOR, words::CONNECTOR_ABOUT),
    ("connector-path", words::HUB_PORT, words::HUB_PORT_ABOUT),
    ("card", words::GRAPHICS_CARD, words::GRAPHICS_CARD_ABOUT),
    ("path", words::USB_PORT, words::USB_PORT_ABOUT),
    (
        "serial",
        words::THIS_ONE_DEVICE,
        words::THIS_ONE_DEVICE_ABOUT,
    ),
    ("id", words::MODEL, words::MODEL_ABOUT),
    (
        "bluetooth",
        words::BLUETOOTH_DEVICE,
        words::BLUETOOTH_DEVICE_ABOUT,
    ),
    ("name", words::DEVICE_NAME, words::DEVICE_NAME_ABOUT),
    ("class", words::DEVICE_TYPE, words::DEVICE_TYPE_ABOUT),
    ("udev", words::UDEV_PROPERTY, words::UDEV_PROPERTY_ABOUT),
];

/// The keys a display's choices match by; every other key is an input's.
const DISPLAY_KEYS: [&str; 4] = ["edid", "connector", "connector-path", "card"];

/// The choices of the maker of `stage`: the whole-kind and nothing parts
/// first, then the choices that match by one key. `looks` are the names
/// of the looks a terminal can draw with besides the default look, as
/// [`looks`] gives them.
pub fn choices(stage: Stage, looks: &[String]) -> Vec<Choice> {
    use crate::words as w;
    let one = |label: &str, about: &str, make: Make| Choice {
        label: label.to_owned(),
        about: about.to_owned(),
        make,
    };
    let input = |s: &str| Make::Part(Piece::Input(s.to_owned()));
    let filters = |display: bool| {
        FILTERS
            .iter()
            .filter(move |(key, _, _)| DISPLAY_KEYS.contains(key) == display)
            .map(move |(key, label, about)| one(label, about, Make::Filter(key)))
    };
    match stage {
        Stage::Display => std::iter::once(one(
            route::words::ANY_DISPLAY,
            route::words::EVERY_DISPLAY,
            Make::Part(Piece::Display("*".to_owned())),
        ))
        .chain(filters(true))
        .collect(),
        Stage::Input => [
            one(w::NO_INPUT, w::NO_INPUT_DETAIL, Make::Part(Piece::NoInput)),
            one(
                route::words::ANY_KEYBOARD_TITLE,
                route::words::EVERY_KEYBOARD,
                input(ANY_KEYBOARD),
            ),
            one(
                route::words::ANY_POINTER_TITLE,
                route::words::EVERY_POINTER,
                input(ANY_POINTER),
            ),
            one(
                route::words::ANY_INPUT_TITLE,
                route::words::EVERY_INPUT,
                input("*"),
            ),
        ]
        .into_iter()
        .chain(filters(false))
        .collect(),
        Stage::Terminal => vec![
            one(
                words::NEW_TERMINAL_CHOICE,
                w::NEW_TERMINAL_DETAIL,
                Make::NewTerminal,
            ),
            one(
                w::ACTIVE_TERMINAL,
                w::ACTIVE_DETAIL,
                Make::Part(Piece::Active),
            ),
            one(
                w::NO_TERMINAL,
                w::NO_TERMINAL_DETAIL,
                Make::Part(Piece::NoTerminal),
            ),
        ],
        Stage::Look => std::iter::once(one(
            w::DEFAULT_LOOK_PART,
            w::DEFAULT_LOOK_DETAIL,
            Make::Part(Piece::Look(None)),
        ))
        .chain(looks.iter().map(|l| {
            let about = if BuiltinLook::named(l).is_some() {
                crate::words::BUILT_IN_LOOK
            } else {
                w::LOOK
            };
            one(l, about, Make::Part(Piece::Look(Some(l.clone()))))
        }))
        .collect(),
    }
}

/// The names of the looks a terminal of `model`'s draft can choose
/// besides the default look: the draft's own, then the built-in looks.
pub fn looks(model: &Model) -> Vec<String> {
    parts::looks(&model.flow)
}

/// The rows above a maker's first choice: the breadcrumb, a blank row and
/// the heading.
const TOP: usize = 3;

/// The part of the viewer `area` where a maker lists its choices, under
/// its heading: each line names one choice and what it matches, so the
/// player's field read takes none of them as a field.
pub(crate) fn list_area(area: Rect) -> Rect {
    let top = u16::try_from(TOP).unwrap_or(u16::MAX);
    Rect::new(
        area.x,
        area.y.saturating_add(top),
        area.width,
        area.height.saturating_sub(top),
    )
}

/// Where each of a maker's choices is drawn, by its row below [`TOP`]:
/// the label OR CHOOSE BY takes a row before the first choice that
/// filters.
fn rows(list: &[Choice]) -> Vec<usize> {
    let first_filter = list.iter().position(|c| matches!(c.make, Make::Filter(_)));
    (0..list.len())
        .map(|i| match first_filter {
            Some(f) if i >= f => i.saturating_add(1),
            _ => i,
        })
        .collect()
}

impl FlowTab {
    /// Opens the maker of `stage`, from NEW PATH where `from_new` holds.
    pub(crate) fn open_maker(&mut self, stage: Stage, from_new: bool) -> Vec<Command> {
        self.open_level(Level::Maker(Box::new(Maker {
            stage,
            from_new,
            line: 0,
            picker: None,
        })))
    }

    /// An action on an open maker, its picker's list box, or the value
    /// typed after Other….
    pub(crate) fn maker_action(
        &mut self,
        model: &Model,
        mut maker: Maker,
        action: &Action,
    ) -> Vec<Command> {
        if let Some(p) = maker.picker.as_mut()
            && let Some(typed) = p.typing.as_mut()
        {
            return match typing(typed, action, 200) {
                Typed::Edited => {
                    self.level = Level::Maker(Box::new(maker));
                    Vec::new()
                }
                Typed::Ignored => Vec::new(),
                Typed::Cancel => {
                    p.typing = None;
                    self.level = Level::Maker(Box::new(maker));
                    vec![Command::Change(Change::Quiet)]
                }
                Typed::Keep => {
                    let value = pickers::keyed(p.key, typed);
                    match pickers::check_typed(maker.stage, p.key, &value) {
                        Ok(sel) => {
                            let piece = part_of(maker.stage, sel.clone());
                            self.make_part(model, piece, sel, maker.from_new)
                        }
                        Err(why) => say(why),
                    }
                }
            };
        }
        if maker.picker.is_some() {
            return self.picker_action(model, maker, action);
        }
        let rows = usize::from(self.viewer().height);
        let page = rows.saturating_sub(TOP).max(1);
        let last = choices(maker.stage, &looks(model)).len().saturating_sub(1);
        let line = maker.line;
        maker.line = match verb(action) {
            "up" | "wheel-up" => line.saturating_sub(1),
            "down" | "wheel-down" => line.saturating_add(1).min(last),
            "home" => 0,
            "end" => last,
            "pgup" => line.saturating_sub(page),
            "pgdn" => line.saturating_add(page).min(last),
            "esc" => return self.close_level(),
            "enter" | "list" => return self.maker_enter(model, maker),
            "click" => return self.maker_click(model, maker, action),
            _ => return Vec::new(),
        };
        self.level = Level::Maker(Box::new(maker));
        Vec::new()
    }

    /// A key or a click on the picker's list box: Enter or a click on the
    /// highlighted value picks it, and Esc closes the box and leaves the
    /// maker on the choice it opened from. A click outside the box does
    /// nothing while it is open.
    fn picker_action(&mut self, model: &Model, mut maker: Maker, action: &Action) -> Vec<Command> {
        let (stage, line, viewer) = (maker.stage, maker.line, self.viewer());
        let Some(p) = maker.picker.as_mut() else {
            return Vec::new();
        };
        let list = pickers::values(&model.flow, stage, p.key);
        let picks = Picks(&list);
        let rect = picker_rect(model, stage, line, p, viewer);
        let outcome = match (super::clicked(action), super::pressed(action)) {
            (Some((x, y)), _) => p.list.click(position(x, y), &picks, rect),
            (None, Some(key)) => p.list.key(&key, &picks, rect),
            (None, None) => Outcome::Ignored,
        };
        match outcome {
            Outcome::Kept(at) => self.pick_value(model, maker, &list, at),
            Outcome::Closed => {
                maker.picker = None;
                self.level = Level::Maker(Box::new(maker));
                vec![Command::Change(Change::Quiet)]
            }
            Outcome::Moved | Outcome::Searched | Outcome::Ignored | Outcome::Outside => {
                self.level = Level::Maker(Box::new(maker));
                Vec::new()
            }
        }
    }

    /// The picker's line `at` of `list` kept: a value makes its part, and
    /// Other… starts typing a value.
    fn pick_value(
        &mut self,
        model: &Model,
        mut maker: Maker,
        list: &[Pick],
        at: usize,
    ) -> Vec<Command> {
        match list.get(at) {
            Some(Pick::Value { sel, .. }) => {
                let piece = part_of(maker.stage, sel.clone());
                let title = parts::title_of(&model.flow, &model.own, &piece);
                self.make_part(model, piece, title, maker.from_new)
            }
            Some(Pick::Typed) => {
                if let Some(p) = maker.picker.as_mut() {
                    p.typing = Some(String::new());
                }
                self.level = Level::Maker(Box::new(maker));
                vec![Command::Change(Change::Quiet)]
            }
            None => {
                self.level = Level::Maker(Box::new(maker));
                Vec::new()
            }
        }
    }

    /// A click on a maker's choice highlights it, and a click on the
    /// highlighted one chooses it, as Enter does.
    fn maker_click(&mut self, model: &Model, mut maker: Maker, action: &Action) -> Vec<Command> {
        let Some((x, y)) = super::clicked(action) else {
            return Vec::new();
        };
        let viewer = self.viewer();
        let inside = x >= usize::from(viewer.x) && x < usize::from(viewer.right());
        let Some(row) = y
            .checked_sub(usize::from(viewer.y).saturating_add(TOP))
            .filter(|_| inside)
        else {
            return Vec::new();
        };
        let Some(at) = rows_of(maker.stage, &looks(model))
            .iter()
            .position(|r| *r == row)
        else {
            return Vec::new();
        };
        if at == maker.line {
            return self.maker_enter(model, maker);
        }
        maker.line = at;
        self.level = Level::Maker(Box::new(maker));
        Vec::new()
    }

    /// Enter on the maker's highlighted choice: makes the part, or opens
    /// the picker as the list box under the choice.
    fn maker_enter(&mut self, model: &Model, mut maker: Maker) -> Vec<Command> {
        let Some(choice) = choices(maker.stage, &looks(model))
            .into_iter()
            .nth(maker.line)
        else {
            return Vec::new();
        };
        match choice.make {
            Make::Part(piece) => {
                let title = parts::title_of(&model.flow, &model.own, &piece);
                self.make_part(model, piece, title, maker.from_new)
            }
            Make::Filter(key) => {
                let label = FILTERS
                    .iter()
                    .find(|(k, _, _)| *k == key)
                    .map_or(words::UDEV_PROPERTY, |(_, l, _)| l);
                let list = pickers::values(&model.flow, maker.stage, key);
                maker.picker = Some(Picker::open(key, label, &list));
                self.level = Level::Maker(Box::new(maker));
                // with no value to list, the message row says how to type one
                if list.len() == 1 {
                    say(words::NO_VALUES)
                } else {
                    vec![Command::Change(Change::Quiet)]
                }
            }
            Make::NewTerminal => {
                let made: Vec<String> = self
                    .state
                    .parts
                    .iter()
                    .filter_map(|p| match &p.piece {
                        Piece::Terminal(n) => Some(n.clone()),
                        _ => None,
                    })
                    .collect();
                let name = plan::new_name_besides(&model.flow, &model.doc, &made);
                let out =
                    self.make_part(model, Piece::Terminal(name.clone()), name, maker.from_new);
                if maker.from_new {
                    let card = Card::new(Obj::New(Slot::Terminal), &self.state.new, model);
                    self.level = Level::Card(Box::new(card));
                }
                out
            }
        }
    }

    /// Makes the part `piece`, named `title`, and adds it to PARTS, or
    /// finds the part PARTS holds with the same match, and closes the
    /// maker. From NEW PATH the part also goes into the new path, where
    /// the highlight moves to it; else the highlight moves to it in PARTS.
    pub(crate) fn make_part(
        &mut self,
        model: &Model,
        piece: Piece,
        title: String,
        from_new: bool,
    ) -> Vec<Command> {
        let mut out = self.close_level();
        let there = self.state.new.has(&piece);
        let at = parts::make(&mut self.state.parts, &model.flow, piece.clone(), title);
        let name = self
            .state
            .parts
            .get(at)
            .map(|p| p.title.clone())
            .unwrap_or_default();
        if !from_new {
            self.state.at = Some(Obj::Pal(Slot::of(&piece)));
            out.extend(say(words::part_made(&name)));
            return out;
        }
        let at = match &piece {
            Piece::Display(s) => Obj::New(Slot::Display(s.clone())),
            Piece::Input(s) => Obj::New(Slot::Input(s.clone())),
            Piece::NoInput => Obj::New(Slot::Special(Piece::NoInput)),
            _ => Obj::New(Slot::Terminal),
        };
        if !there {
            out.extend(self.pick(model, piece));
        }
        self.state.at = Some(at);
        out
    }
}

/// The part of `stage` that matches by `sel`.
fn part_of(stage: Stage, sel: String) -> Piece {
    match stage {
        Stage::Display => Piece::Display(sel),
        _ => Piece::Input(sel),
    }
}

/// The rows below [`TOP`] where the maker of `stage` draws its choices.
fn rows_of(stage: Stage, looks: &[String]) -> Vec<usize> {
    rows(&choices(stage, looks))
}

/// The screen position of the cell `x`, `y`.
fn position(x: usize, y: usize) -> Position {
    Position::new(
        u16::try_from(x).unwrap_or(u16::MAX),
        u16::try_from(y).unwrap_or(u16::MAX),
    )
}

/// The rows below [`TOP`] of `list`'s choices, and the first row shown in
/// a viewer `height` rows tall with the cursor on `line`: the window of
/// rows scrolls just enough to show the cursor's choice.
fn window(list: &[Choice], line: usize, height: usize) -> (Vec<usize>, usize) {
    let at = rows(list);
    let room = height.saturating_sub(TOP).max(1);
    let cursor_row = at.get(line).copied().unwrap_or(0);
    let first = cursor_row.saturating_add(1).saturating_sub(room);
    (at, first)
}

/// The column where the maker draws what its choices catch, after the
/// widest label, in an area `width` cells wide.
fn about_x(list: &[Choice], width: usize) -> usize {
    let label_w = list
        .iter()
        .map(|c| cells(&c.label))
        .max()
        .unwrap_or(0)
        .min(width / 2);
    5usize.saturating_add(label_w).saturating_add(3)
}

/// The place of the picker `p`'s list box in `area`, the viewer, for the
/// maker of `stage` with its choice `line` highlighted: under that choice,
/// or above it where the rows below are too few, beside the labels.
fn picker_rect(model: &Model, stage: Stage, line: usize, p: &Picker, area: Rect) -> Rect {
    let list = choices(stage, &looks(model));
    let (at, first) = window(&list, line, usize::from(area.height));
    let row = at
        .get(line)
        .copied()
        .unwrap_or(0)
        .saturating_sub(first)
        .saturating_add(TOP);
    let y = area
        .y
        .saturating_add(u16::try_from(row).unwrap_or(u16::MAX));
    // the box's border goes in the gap after the labels, so the labels
    // stay in sight beside it
    let x = area.x.saturating_add(
        u16::try_from(about_x(&list, usize::from(area.width)).saturating_sub(2))
            .unwrap_or(u16::MAX),
    );
    let picks = pickers::values(&model.flow, stage, p.key);
    p.list.place(&Picks(&picks), area, y, x)
}

/// Draws the maker `m` into `area`: its heading and question, then its
/// choices, the cursor's highlighted. While its picker is open, the
/// cursor's choice says what the picker lists, and the picker's list box
/// opens under it; while a value is typed after Other…, the value shows
/// on the choice's row in place of the box, and the function returns
/// where the console's cursor goes, on the value's `_`.
pub fn draw(
    model: &Model,
    m: &Maker,
    buf: &mut Buffer,
    area: Rect,
    color: bool,
) -> Option<Position> {
    let list = choices(m.stage, &looks(model));
    let mut typing_at = None;
    let width = usize::from(area.width);
    let height = usize::from(area.height);
    let (at, first) = window(&list, m.line, height);
    let dx = about_x(&list, width);
    let label_w = dx.saturating_sub(8);
    {
        let mut s = Sheet::new(buf, area, color);
        // a maker opened from PARTS is the template's, under its name
        s.crumb(if m.from_new {
            m.stage.name()
        } else {
            crate::words::template_name(m.stage)
        });
        // the heading and its question, one space apart, as a title
        let (heading, question) = words::maker_heading(m.stage);
        let x = s.put_bold(1, 2, heading, Role::Heading);
        s.put(
            x.saturating_add(1),
            2,
            &fit(question, width.saturating_sub(x).saturating_sub(2)),
            Role::Dim,
        );
        if let Some(f) = list.iter().position(|c| matches!(c.make, Make::Filter(_)))
            && let Some(row) = at.get(f).and_then(|r| r.checked_sub(1))
            && row >= first
        {
            s.put_bold(
                3,
                TOP.saturating_add(row - first),
                words::OR_CHOOSE_BY,
                Role::Heading,
            );
        }
        for (i, c) in list.iter().enumerate() {
            let Some(row) = at.get(i).and_then(|r| r.checked_sub(first)) else {
                continue;
            };
            let y = TOP.saturating_add(row);
            if y >= height {
                break;
            }
            let cursor = i == m.line;
            if cursor {
                s.highlight(y);
            }
            let role = if cursor {
                Role::RowHighlight
            } else {
                Role::Row
            };
            let dim = if cursor {
                Role::RowHighlight
            } else {
                Role::Dim
            };
            s.put(3, y, "○", dim);
            s.put(5, y, &fit(&c.label, label_w), role);
            let room = width.saturating_sub(dx).saturating_sub(1);
            let typed = match (&m.picker, cursor) {
                (
                    Some(Picker {
                        typing: Some(t), ..
                    }),
                    true,
                ) => Some(super::entry(t, room)),
                _ => None,
            };
            let about = match (&typed, &m.picker, cursor) {
                (Some(entry), ..) => entry.clone(),
                (None, Some(p), true) => words::picker_about(p.key).to_owned(),
                _ => c.about.clone(),
            };
            let x = s.put(dx, y, &fit(&about, room), dim);
            if typed.is_some() {
                typing_at = super::cursor_at(area, x, y);
            }
            if c.make == Make::Filter("udev") && !(cursor && m.picker.is_some()) {
                s.put(x.saturating_add(1), y, words::ADVANCED, dim);
            }
        }
    }
    if let Some(p) = m.picker.as_ref().filter(|p| p.typing.is_none()) {
        let picks = pickers::values(&model.flow, m.stage, p.key);
        let rect = picker_rect(model, m.stage, m.line, p, area);
        p.list.draw(&Picks(&picks), buf, rect, color);
    }
    typing_at
}

/// The full text behind the maker's highlighted choice, for F1: its
/// label, what it catches, and what choosing it does.
pub fn full_text(model: &Model, m: &Maker) -> Option<String> {
    if let Some(p) = &m.picker {
        return match pickers::values(&model.flow, m.stage, p.key).get(p.line())? {
            Pick::Value { sel, devices } => Some(format!("{sel}: {}.", devices.join(", "))),
            Pick::Typed => Some(words::typed_full(p.label)),
        };
    }
    let c = choices(m.stage, &looks(model)).into_iter().nth(m.line)?;
    Some(format!("{}: {}.", c.label, c.about))
}
