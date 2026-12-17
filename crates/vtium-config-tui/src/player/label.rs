//! The label finder: where a label is on the screen, and the keys a person
//! presses to reach it. `Click "LABEL"`, `Click Mouse "LABEL"` and
//! `Choose "LABEL"` find their label here, and the use-case runner calls
//! the same code. `Choose` passes over the menus and tabs of the top row,
//! which name places to go to rather than things to choose.
//!
//! The finder looks in this order: the items of an open
//! menu, the buttons of the action bar, the menus and tabs of the top row,
//! and then the lines and boxes of the viewer. A menu, a tab, a button or
//! a menu item matches when its label equals LABEL. An item's trailing
//! `…` is no part of its name, so `Save` names `Save…`, and the case of
//! an item's or a button's first letter is no part of it either, so
//! `the newest snapshot` names `The newest snapshot`. A line or a box
//! of the viewer matches when it begins with LABEL as whole words, after
//! the marks before its first word, such as `▸` or `●`. While a list box
//! is open over the viewer, `Choose` looks only in an open menu and on
//! the action bar, and then among the list box's choices
//! ([`Screen::list_box`]), the rows marked ● or ○ (`marked`). A word
//! ends at a space or a stop such as `,`, `:` or `…`, so `cullet-mono`
//! does not begin `cullet-mono-bold`. The first place
//! that holds a match decides, and two matches there are an error that
//! names both.
//!
//! A viewer that the view splits into panes, with a pane line `│` drawn
//! down it between them, holds lines in each pane: a row of the screen
//! is then a line in each pane, and each begins after the pane line.
//! Where LABEL begins lines in two panes, the pane that holds the
//! highlight decides, since the pane beside a list often names the
//! highlighted item at its top.
//!
//! [`fields`] lists every field of the viewer, which debug mode writes
//! beside each step's screen, and [`field`] reads the value of one of
//! them by its label. A field is a label and its value in columns of
//! their own: the label, then a gap of two spaces or more, then the
//! value, or a line of choices marked ● and ○. A line of a list names
//! one thing and its state in the same columns, so the open tab names
//! the parts of the viewer where it draws a list, and the read takes no
//! line there, even inside a box the tab draws round the list. A heading,
//! a title, a hint or a chain runs its words one space apart, so the read
//! takes none of them. A menu open over the viewer is no part of it, so
//! the read takes no line under the menu. A field whose value is
//! empty shows its label alone, and the open tab names where it draws
//! one (`Tab::reading`).
//!
//! The finder reads the places from the App's own layout, the one the
//! view draws and update reads clicks from, and reads the viewer's lines
//! from the screen the view draws for the App's state. It never reads a
//! terminal.
//!
//! References:
//! - ADR-1208 D3, "A click acts through the keys a person would press":
//!   the order of the places, equal labels and lines that begin with the
//!   label, two matches, and the keys that reach each place.
//! - ADR-1206 D4: the one layout function and its places.
//! - ADR-1516 D3: `Choose` and `Choose … For` resolve their labels
//!   through the finder that `Click` uses.
//! - ADR-1518 D2, "One field", and D4: a field read by its label, inside
//!   the viewer only, from the screen as the view draws it.
//! - The UI spec's every-screen.md, rule 14: a field is a label and its
//!   value, and the field read takes only fields.

use ratatui_core::backend::TestBackend;
use ratatui_core::layout::{Position, Rect};
use ratatui_core::style::Modifier;
use ratatui_core::terminal::Terminal;
use vtium_config_macro::{Character, Key as MacroKey, KeyPress, Mods};
use vtium_config_widgets::menu::Pick;
use vtium_config_widgets::tab::Reading;

use super::encode::press_of_bar;
use super::words;
use crate::app::App;
use crate::view;

/// One cell of the screen as the view draws it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Cell {
    symbol: String,
    reversed: bool,
    underlined: bool,
}

/// The screen as the view draws it for the App's state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    cells: Vec<Vec<Cell>>,
    viewer: Rect,
    /// Where the view puts the console's cursor, if it shows one: after
    /// the text being typed, or on the `_` the view draws there.
    cursor: Option<Position>,
    /// What the open tab tells the field read: where it draws a list, and
    /// where a field shows an empty value.
    reading: Reading,
    /// The boxes of the File or the Actions menu open over the viewer,
    /// and of its submenu, from the App's layout. A menu drops from the
    /// top row, so its top corner sits on the rule above the viewer.
    menus: Vec<Rect>,
}

impl Screen {
    /// The screen `app` draws now.
    pub fn of(app: &App) -> Screen {
        let size = app.size();
        let viewer = if size.too_small() {
            Rect::default()
        } else {
            view::layout(app).frame.regions().viewer
        };
        // a test backend cannot fail
        let Ok(mut terminal) = Terminal::new(TestBackend::new(size.cols, size.rows));
        let _ = terminal.draw(|f| view::draw(app, f));
        let backend = terminal.backend();
        let cursor = backend.cursor_visible().then(|| backend.cursor_position());
        let buf = backend.buffer();
        let a = buf.area;
        let cells = (a.y..a.bottom())
            .map(|y| {
                (a.x..a.right())
                    .map(|x| {
                        buf.cell((x, y)).map_or(
                            Cell {
                                symbol: " ".to_owned(),
                                reversed: false,
                                underlined: false,
                            },
                            |c| Cell {
                                symbol: c.symbol().to_owned(),
                                reversed: c.modifier.contains(Modifier::REVERSED),
                                underlined: c.modifier.contains(Modifier::UNDERLINED),
                            },
                        )
                    })
                    .collect()
            })
            .collect();
        let reading = view::tab_area(app)
            .zip(app.tabs().get(app.nav().tab()))
            .map(|(area, tab)| tab.reading(app.shared(), area))
            .unwrap_or_default();
        let menus = view::layout(app)
            .menu
            .map(|m| m.layout.places().boxes.clone())
            .unwrap_or_default();
        Screen {
            cells,
            viewer,
            cursor,
            reading,
            menus,
        }
    }

    /// Each row as text, one symbol for each cell, so a wide character's
    /// second cell adds nothing.
    pub fn rows(&self) -> Vec<String> {
        self.cells
            .iter()
            .map(|row| row.iter().map(|c| c.symbol.as_str()).collect())
            .collect()
    }

    /// The text of the row `y` from the column `x`, and the column each
    /// character starts at.
    fn row_from(&self, y: u16, x: u16, width: u16) -> Vec<(u16, &str)> {
        let Some(row) = self.cells.get(usize::from(y)) else {
            return Vec::new();
        };
        let end = usize::from(x.saturating_add(width));
        row.iter()
            .enumerate()
            .skip(usize::from(x))
            .take(end.saturating_sub(usize::from(x)))
            .filter(|(_, c)| !c.symbol.is_empty())
            .map(|(i, c)| (u16::try_from(i).unwrap_or(u16::MAX), c.symbol.as_str()))
            .collect()
    }

    /// The text of the row `y` from the column `x` to `end` as a field
    /// shows it. On the line being typed the text ends at the console's
    /// cursor, which stands after the text typed, or on the `_` the view
    /// draws there, so neither the `_` nor anything the view draws after
    /// it is part of the text. A `_` before the cursor is the text's own.
    fn field_text(&self, y: u16, x: u16, end: u16) -> String {
        let end = match self.cursor {
            Some(c) if c.y == y && c.x > x && c.x < end => c.x,
            _ => end,
        };
        self.row_from(y, x, end.saturating_sub(x))
            .into_iter()
            .map(|(_, s)| s)
            .collect()
    }

    /// Whether the console's cursor stands on the row `y` between the
    /// columns `x` and `end`, as it does on the line being typed.
    fn typed_on(&self, y: u16, x: u16, end: u16) -> bool {
        self.cursor
            .is_some_and(|c| c.y == y && (x..end).contains(&c.x))
    }

    /// The panes of the viewer, each as its first column and its width:
    /// the parts of the viewer between the pane lines the view draws, or
    /// the whole viewer where it draws none. A pane line is a column of
    /// `│` from the viewer's first row down to its last row but one, as
    /// the two-pane views draw it, or down to the rows under the panes
    /// where no `│` stands at all: the Settings tab's ends above its foot,
    /// whose line wraps onto one row or more, the others run to the
    /// viewer's foot. A box drawn over the viewer, such as an open list
    /// box or a menu, may cover part of it, and the column inside a box is
    /// no pane line.
    fn panes(&self) -> Vec<(u16, u16)> {
        let v = self.viewer;
        let boxes = self.boxes();
        let rows = v.y..v.bottom().saturating_sub(1);
        let boxed = |x: u16, y: u16| {
            let at = Position::new(x, y);
            boxes.iter().any(|b| b.area.contains(at)) || self.under_menu(at)
        };
        let drawn = |x: u16, y: u16| {
            self.row_from(y, x, 1)
                .first()
                .is_some_and(|(_, s)| *s == "│")
        };
        // a row under the panes, which no column's `│` crosses
        let under = |y: u16| {
            self.row_from(y, v.x, v.width)
                .iter()
                .all(|(_, s)| *s != "│")
        };
        let line = |x: u16| {
            let end = rows
                .clone()
                .find(|&y| !(drawn(x, y) || boxed(x, y)))
                .unwrap_or(rows.end);
            end > v.y
                && (end..rows.end).all(under)
                && (v.y..end).any(|y| drawn(x, y) && !boxed(x, y))
        };
        let mut out = Vec::new();
        let mut from = v.x;
        for x in v.x..v.right() {
            if line(x) {
                if x > from {
                    out.push((from, x.saturating_sub(from)));
                }
                from = x.saturating_add(1);
            }
        }
        if v.right() > from {
            out.push((from, v.right().saturating_sub(from)));
        }
        out
    }

    /// The pane that holds the viewer's highlight on the row `y`, a cell
    /// in reverse video, or the first pane where the row holds none.
    fn lit_pane(&self, y: u16) -> (u16, u16) {
        let panes = self.panes();
        panes
            .iter()
            .copied()
            .find(|&(x, w)| self.reversed_in(y, x, w))
            .or_else(|| panes.first().copied())
            .unwrap_or((self.viewer.x, self.viewer.width))
    }

    /// The pane that holds the column `x`.
    fn pane_of(&self, x: u16) -> (u16, u16) {
        self.panes()
            .into_iter()
            .find(|&(px, pw)| (px..px.saturating_add(pw)).contains(&x))
            .unwrap_or((self.viewer.x, self.viewer.width))
    }

    /// Where each line of each pane of the viewer begins, after its marks,
    /// as a label of the field the line shows, in the order of the rows
    /// and, on a row, of the columns. A row of a pane that shows fields
    /// side by side, such as two colors of the color scheme editor's
    /// grid, holds a later label after each label and value: its words
    /// after a gap of two spaces each hold a letter or a digit, and a
    /// value follows them. A line inside a box is the box's, and has no
    /// label of its own, and a line under an open menu is the menu's.
    fn starts(&self) -> Vec<Start> {
        let v = self.viewer;
        let boxes = self.boxes();
        let panes = self.panes();
        let mut out = Vec::new();
        for y in v.y..v.bottom() {
            for &(px, pw) in &panes {
                let line = self.row_from(y, px, pw);
                let Some(x) = text_start(&line) else {
                    continue;
                };
                let at = Position::new(x, y);
                if boxes.iter().any(|b| b.area.contains(at)) || self.under_menu(at) {
                    continue;
                }
                let end = px.saturating_add(pw);
                out.push(Start {
                    y,
                    x,
                    end,
                    first: true,
                });
                if self.choices_in(y, px, pw).is_some() {
                    continue;
                }
                let parts = parts(line.into_iter().filter(|(cx, _)| *cx >= x));
                let mut i = 2;
                while let (Some((lx, label)), Some(_)) = (parts.get(i), parts.get(i + 1)) {
                    if !label
                        .split_whitespace()
                        .all(|w| w.chars().any(char::is_alphanumeric))
                    {
                        break;
                    }
                    out.push(Start {
                        y,
                        x: *lx,
                        end,
                        first: false,
                    });
                    i += 2;
                }
            }
        }
        out
    }

    /// The viewer's highlighted line: the first row of the viewer with a
    /// cell in reverse video.
    pub fn highlight(&self) -> Option<u16> {
        let v = self.viewer;
        (v.y..v.bottom()).find(|&y| {
            self.cells.get(usize::from(y)).is_some_and(|row| {
                row.iter()
                    .skip(usize::from(v.x))
                    .take(usize::from(v.width))
                    .any(|c| c.reversed && !c.symbol.trim().is_empty())
            })
        })
    }

    /// The viewer's row `y` as text: the line of the pane that holds the
    /// highlight on that row, where the viewer shows panes.
    pub fn viewer_line(&self, y: u16) -> String {
        let (x, width) = self.lit_pane(y);
        self.row_from(y, x, width)
            .into_iter()
            .map(|(_, s)| s)
            .collect()
    }

    /// The choices the viewer's row `y` shows marked ● and ○, in the pane
    /// that holds the highlight on that row: one ● on the choice set now
    /// and ○ on each other one, as a line that steps through its choices
    /// with Left and Right shows them. `None` for a row that shows no ●
    /// or no ○. The row ends at its first `│`, where a box's side is drawn
    /// beside it, so the box's own marks count for nothing.
    pub fn choices(&self, y: u16) -> Option<Vec<Choice>> {
        let (x, width) = self.lit_pane(y);
        self.choices_in(y, x, width)
    }

    /// The choices the row `y` shows marked ● and ○ between the columns
    /// `x` and `x + width`, as [`Screen::choices`] reads them.
    fn choices_in(&self, y: u16, x: u16, width: u16) -> Option<Vec<Choice>> {
        let cells = self.cells.get(usize::from(y))?;
        let mut out: Vec<Choice> = Vec::new();
        for (x, s) in self.row_from(y, x, width) {
            match s {
                "│" => break,
                "●" | "○" => out.push(Choice {
                    chosen: s == "●",
                    cursor: false,
                    text: String::new(),
                }),
                _ => {
                    if let Some(c) = out.last_mut() {
                        c.text.push_str(s);
                        c.cursor |= !s.trim().is_empty()
                            && cells.get(usize::from(x)).is_some_and(|c| c.underlined);
                    }
                }
            }
        }
        for c in &mut out {
            c.text = bare(&c.text);
        }
        let chosen = out.iter().filter(|c| c.chosen).count();
        (chosen == 1 && out.len() > 1).then_some(out)
    }

    /// Whether the row `y` shows a character in reverse video between the
    /// columns `x` and `x + width`.
    fn reversed_in(&self, y: u16, x: u16, width: u16) -> bool {
        self.cells.get(usize::from(y)).is_some_and(|row| {
            row.iter()
                .skip(usize::from(x))
                .take(usize::from(width))
                .any(|c| c.reversed && !c.symbol.trim().is_empty())
        })
    }

    /// The list box open in the viewer: the box whose inside holds the
    /// highlight, a row in reverse video, with the text of each row
    /// inside it. A list box draws its choices in a box over the lines
    /// of the tab, and its highlight is the one row in reverse video, so
    /// no other box of the viewer holds one.
    pub fn list_box(&self) -> Option<Listed> {
        self.boxes().into_iter().find_map(|b| {
            let x = b.area.x.saturating_add(1);
            let width = b.area.width.saturating_sub(2);
            let inside = b.area.y.saturating_add(1)..b.area.bottom().saturating_sub(1);
            let highlight = inside.clone().find(|&y| self.reversed_in(y, x, width))?;
            let rows = inside
                .map(|y| {
                    let text: String = self
                        .row_from(y, x, width)
                        .into_iter()
                        .map(|(_, s)| s)
                        .collect();
                    (y, text)
                })
                .collect();
            Some(Listed { rows, highlight })
        })
    }

    /// The highlighted box of the viewer, in heavy lines, as the Flow tab
    /// draws the box under its cursor: its left column, its top row and
    /// its right column.
    pub fn heavy_box(&self) -> Option<(u16, u16, u16)> {
        self.boxes()
            .into_iter()
            .find(|b| b.heavy)
            .map(|b| (b.area.x, b.area.y, b.area.right().saturating_sub(1)))
    }

    /// The boxes drawn in the viewer: a corner, the top border to the
    /// other corner, and the rows down to the bottom corner. An open
    /// menu's box is no box of the viewer, a submenu's included, whose
    /// corner sits inside it.
    fn boxes(&self) -> Vec<Drawn> {
        let v = self.viewer;
        let mut out = Vec::new();
        for y in v.y..v.bottom() {
            for (x, s) in self.row_from(y, v.x, v.width) {
                let heavy = match s {
                    "┌" | "╭" => false,
                    "┏" => true,
                    _ => continue,
                };
                if self.under_menu(Position::new(x, y)) {
                    continue;
                }
                let right = self
                    .row_from(y, x.saturating_add(1), v.right().saturating_sub(x))
                    .into_iter()
                    .find(|(_, s)| matches!(*s, "┐" | "╮" | "┓"))
                    .map(|(rx, _)| rx);
                let bottom = (y.saturating_add(1)..v.bottom()).find(|&by| {
                    self.row_from(by, x, 1)
                        .first()
                        .is_some_and(|(_, s)| matches!(*s, "└" | "╰" | "┗"))
                });
                if let (Some(right), Some(bottom)) = (right, bottom) {
                    out.push(Drawn {
                        area: Rect::new(
                            x,
                            y,
                            right.saturating_sub(x).saturating_add(1),
                            bottom.saturating_sub(y).saturating_add(1),
                        ),
                        heavy,
                    });
                }
            }
        }
        out
    }

    /// The first inner line of a box, and the column its text starts at.
    fn box_label(&self, b: &Drawn) -> (u16, String) {
        let y = b.area.y.saturating_add(1);
        let x = b.area.x.saturating_add(1);
        let line: Vec<(u16, &str)> = self.row_from(y, x, b.area.width.saturating_sub(2));
        let start = line
            .iter()
            .find(|(_, s)| !s.trim().is_empty())
            .map_or(x, |(i, _)| *i);
        (start, line.into_iter().map(|(_, s)| s).collect())
    }

    /// Whether the cell `at` lies under an open menu, which is no part of
    /// the viewer: the read takes no field there and the finder no line.
    fn under_menu(&self, at: Position) -> bool {
        self.menus.iter().any(|r| r.contains(at))
    }
}

/// One choice of a line that shows its choices marked ● and ○.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    /// Whether the choice is the one set now, marked ●.
    pub chosen: bool,
    /// Whether the cursor that Left and Right move is on the choice,
    /// drawn underlined, on a line where Enter sets the choice under it.
    pub cursor: bool,
    /// The choice's words.
    pub text: String,
}

/// A list box as the screen shows it: each row inside its box, by the
/// row of the screen it is on, and the row of its highlight. The rows
/// hold the choices, each marked ● or ○, and the grey rows a choice
/// shows under itself, which the highlight never sits on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub rows: Vec<(u16, String)>,
    pub highlight: u16,
}

/// A box drawn in the viewer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Drawn {
    area: Rect,
    heavy: bool,
}

/// Where a label may begin on a row of the viewer: its row, its column,
/// the column where its pane ends, and whether it begins the line, as a
/// label `Click` and `Choose` reach does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Start {
    y: u16,
    x: u16,
    end: u16,
    first: bool,
}

/// The parts of a line, each with the column it starts at: its text
/// between gaps of two blank cells or more.
fn parts<'a>(line: impl Iterator<Item = (u16, &'a str)>) -> Vec<(u16, String)> {
    let mut out: Vec<(u16, String)> = Vec::new();
    let mut blanks = 2usize;
    for (x, s) in line {
        if s.trim().is_empty() {
            blanks = blanks.saturating_add(1);
            continue;
        }
        match out.last_mut() {
            Some((_, text)) if blanks < 2 => {
                text.push_str(&" ".repeat(blanks));
                text.push_str(s);
            }
            _ => out.push((x, s.to_owned())),
        }
        blanks = 0;
    }
    out
}

/// Where a label was found, which says how the player reaches it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// An item of the open menu, or of its submenu.
    MenuItem {
        pick: Pick,
        letter: Option<char>,
        greyed: Option<String>,
    },
    /// A button of the action bar, by its key in the bar's form.
    Button { key: String },
    /// The File or the Actions menu's name.
    Menu { letter: char },
    /// A tab's name.
    Tab { letter: char },
    /// A line of the viewer, by its row.
    Line { row: u16 },
    /// A box of the viewer, by its top row.
    Box { row: u16 },
}

/// A label found on the screen: where it is, and its first cell, where
/// `Click Mouse` clicks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub place: Place,
    pub cell: (u16, u16),
}

impl Found {
    /// The keys a person presses to reach the label at once: a menu
    /// item's letter, a button's key, a menu's or a tab's Alt letter.
    /// `None` for a line or a box, or a letterless menu item, which the
    /// player reaches by moving the highlight, and `Err` for a key a macro
    /// has no name for.
    pub fn keys(&self) -> Option<Result<Vec<KeyPress>, String>> {
        let alt = |c: char| {
            Character::new(c).map(|c| KeyPress {
                mods: Mods {
                    alt: true,
                    ..Mods::NONE
                },
                key: MacroKey::Char(c),
            })
        };
        let one = |k: Option<KeyPress>, what: &str| {
            Some(
                k.map(|k| vec![k])
                    .ok_or_else(|| words::key_has_no_name(what)),
            )
        };
        match &self.place {
            Place::MenuItem {
                letter: Some(c), ..
            } => one(
                Character::new(*c).map(|c| KeyPress::plain(MacroKey::Char(c))),
                &c.to_string(),
            ),
            Place::Button { key } => one(press_of_bar(key), key),
            Place::Menu { letter } | Place::Tab { letter } => one(alt(*letter), words::ALT_LETTER),
            Place::MenuItem { letter: None, .. } | Place::Line { .. } | Place::Box { .. } => None,
        }
    }
}

/// Whether `text` begins with `label` as whole words, after its leading
/// spaces and the marks before its first word, with the spaces in `text`
/// read as one.
pub fn begins(text: &str, label: &str) -> bool {
    after(text, label).is_some()
}

/// The text of `text` after `label`, where `text` begins with it as
/// [`begins`] reads it, with the spaces in `text` read as one.
fn after(text: &str, label: &str) -> Option<String> {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut rest = flat.as_str();
    loop {
        if let Some(after) = rest.strip_prefix(label)
            && after
                .chars()
                .next()
                .is_none_or(|c| c.is_whitespace() || ",.:;…·".contains(c))
        {
            return Some(after.to_owned());
        }
        // a mark before the first word, such as ▸, ● or │, then a space
        match rest.split_once(' ') {
            Some((mark, after)) if !mark.chars().any(char::is_alphanumeric) => rest = after,
            _ => return None,
        }
    }
}

/// Whether the row `text` of a list box is a choice, marked ● or ○,
/// rather than a row the list box draws under a choice, which begins
/// with the words it shows, indented.
pub(super) fn marked(text: &str) -> bool {
    matches!(text.trim_start().chars().next(), Some('●' | '○'))
}

/// The column where the text of a line starts after its marks.
fn text_start(line: &[(u16, &str)]) -> Option<u16> {
    let mut seen_mark = false;
    for (x, s) in line {
        if s.trim().is_empty() {
            continue;
        }
        if s.chars().any(char::is_alphanumeric) || seen_mark {
            return Some(*x);
        }
        seen_mark = true;
    }
    None
}

/// A label's name as a menu or a button writes it, without a trailing
/// `…`, which says that more follows and is no part of the name.
fn named(text: &str) -> &str {
    text.trim_end_matches('…')
        .trim_end_matches("...")
        .trim_end()
}

/// Whether a menu item's or a button's name `name` is `label`. Their
/// first letters may differ in case, since a step writes a name in the
/// middle of its sentence, as in "Choose the newest snapshot.", where the
/// menu begins it with a capital.
fn same(name: &str, label: &str) -> bool {
    let mut a = name.chars();
    let mut b = label.chars();
    match (a.next(), b.next()) {
        (Some(x), Some(y)) => x.to_lowercase().eq(y.to_lowercase()) && a.eq(b),
        (None, None) => true,
        _ => false,
    }
}

/// Finds `label` on `app`'s screen: in an open menu, on the action bar,
/// on the top row, then in the viewer.
pub fn find(app: &App, screen: &Screen, label: &str) -> Result<Found, String> {
    look(app, screen, label, Among::Everything)?.ok_or_else(|| words::no_label(label))
}

/// The value of the field labelled `label` among the viewer's fields
/// ([`fields`]): on a line of choices, the one marked ●, and on any other
/// line the text after the label, up to a gap of two spaces or a drawn
/// line, such as the side of a box beside it. Either is read without the
/// marks the view draws beside a value (`bare`). A line being typed reads
/// as the text typed, up to the console's cursor, so it is empty before
/// any is. A field the open tab says is empty is a field even with no
/// value after its label, and its value is still what the screen shows
/// there, so a word drawn in place of a value reads as that word. Where
/// two fields have the label in two panes, the pane that holds the
/// highlight decides. `Err` names the label where the viewer shows no
/// such field, and both lines where it shows two.
pub fn field(screen: &Screen, label: &str) -> Result<String, String> {
    pick(screen, &screen.shown(), label)
}

/// The value of the field labelled `label` among `shown`, as [`field`]
/// reads it.
fn pick(screen: &Screen, shown: &[Shown], label: &str) -> Result<String, String> {
    let hits = shown
        .iter()
        .filter(|f| f.label == label)
        .map(|f| Found {
            place: Place::Line { row: f.y },
            cell: (f.x, f.y),
        })
        .collect();
    let hits = in_lit_pane(screen, hits);
    let found = one(hits, label, words::VIEWER)?.ok_or_else(|| words::no_field(label))?;
    Ok(shown
        .iter()
        .find(|f| (f.x, f.y) == found.cell)
        .map(|f| f.value.clone())
        .unwrap_or_default())
}

/// A field the viewer shows: the row and the column where its label
/// starts, its label and its value.
struct Shown {
    y: u16,
    x: u16,
    label: String,
    value: String,
}

impl Screen {
    /// Every field of the viewer, in the order of its rows and, on a
    /// row, of its columns. A line, or a box's first line, is a field
    /// where its words, after its marks, run up to two spaces, or up to a
    /// choice marked ● or ○, and a value follows; so is each later label
    /// of a row that shows fields side by side (`Screen::starts`). The
    /// line being typed is a field with nothing typed as well, and so is
    /// a label that the open tab says shows an empty value. A line that
    /// starts in a list the open tab names, or that is itself a choice
    /// marked ● or ○, is no field.
    fn shown(&self) -> Vec<Shown> {
        let boxes = self.boxes();
        let mut lines: Vec<(u16, u16, u16)> = boxes
            .iter()
            .map(|b| {
                (
                    b.area.y.saturating_add(1),
                    self.box_label(b).0,
                    b.area.right().saturating_sub(1),
                )
            })
            .collect();
        lines.extend(self.starts().into_iter().map(|s| (s.y, s.x, s.end)));
        lines.sort_unstable();
        lines.dedup();
        let mut out = Vec::new();
        for (y, x, end) in lines {
            if self.listed(x, y, &boxes) || self.chosen_line(x, y) {
                continue;
            }
            let typed = self.typed_on(y, x, end);
            let empty = self.reading.empty.contains(&Position::new(x, y));
            let text: String = self
                .row_from(y, x, end.saturating_sub(x))
                .into_iter()
                .map(|(_, s)| s)
                .collect();
            let label = if empty {
                let text = text.split(drawn_line).next().unwrap_or_default();
                Some(
                    text.split("  ")
                        .next()
                        .unwrap_or_default()
                        .trim()
                        .to_owned(),
                )
                .filter(|l| !l.is_empty())
            } else {
                label_of(&text, typed)
            };
            let Some(label) = label else {
                continue;
            };
            let value = self.value_at(y, x, end, &label);
            if typed || empty || !value.is_empty() {
                out.push(Shown { y, x, label, value });
            }
        }
        out
    }

    /// Whether the column `x` of the row `y` lies in a list the open tab
    /// names, where no line is a field. A box drawn over a list, such as a
    /// sheet the shell opens over the tab, holds lines of its own, but a
    /// list the tab draws inside a box, such as the colors of a color
    /// scheme's preview, is still a list.
    fn listed(&self, x: u16, y: u16, boxes: &[Drawn]) -> bool {
        let at = Position::new(x, y);
        self.reading.lists.iter().any(|r| {
            r.contains(at)
                && boxes
                    .iter()
                    .filter(|b| b.area.contains(at))
                    .all(|b| b.area.intersection(*r) == *r)
        })
    }

    /// Whether the line whose words start at the column `x` of the row
    /// `y` is a choice of a list, marked ● or ○ before its words, as the
    /// choices a display part's card lists under its heading.
    fn chosen_line(&self, x: u16, y: u16) -> bool {
        let (px, _) = self.pane_of(x);
        self.row_from(y, px, x.saturating_sub(px))
            .into_iter()
            .rev()
            .find(|(_, s)| !s.trim().is_empty())
            .is_some_and(|(_, s)| marked(s))
    }

    /// The value of the field whose label `label` starts at the column
    /// `x` of the row `y`, in a pane or a box that ends at `end`.
    fn value_at(&self, y: u16, x: u16, end: u16, label: &str) -> String {
        if let Some(choices) = self.choices_in(y, x, end.saturating_sub(x)) {
            return choices
                .into_iter()
                .find(|c| c.chosen)
                .map(|c| c.text)
                .unwrap_or_default();
        }
        let text = self.field_text(y, x, end);
        let rest = after(&gapped(&text), label).unwrap_or_default();
        let rest = rest.split(drawn_line).next().unwrap_or_default();
        let rest = rest.trim_start_matches(|c: char| c == ':' || c == GAP || c.is_whitespace());
        bare(rest.split(GAP).next().unwrap_or_default())
    }
}

/// What stands for a gap of two spaces or more in a line that [`gapped`]
/// marks, so that [`after`], which reads the spaces as one, keeps the
/// place where a value ends. No label holds it.
const GAP: char = '\u{1f}';

/// `text` with each run of two spaces or more marked by [`GAP`].
fn gapped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut spaces = 0usize;
    for c in text.chars() {
        if c == ' ' {
            spaces += 1;
            continue;
        }
        match spaces {
            0 => {}
            1 => out.push(' '),
            _ => {
                out.push(' ');
                out.push(GAP);
                out.push(' ');
            }
        }
        spaces = 0;
        out.push(c);
    }
    out
}

/// The marks the views draw before a value, which are no part of it: the
/// dot or the cross before a font's or a look's state, such as
/// `● active`, `○ not active` or `✗ missing` (vtium-config-core's
/// `fontuse::words`, and the Fonts and Looks tabs' words), and the swatch
/// `██` before a color of the color scheme editor (the Looks tab's
/// `schemes::screen`).
const MARKS_BEFORE: [&str; 4] = ["●", "○", "✗", "██"];

/// The marks the views draw after a value: the arrows `◂ ▸` at the right
/// of the Looks card's highlighted line, which Left and Right step, and
/// which can come one space after a long value (the Looks tab's
/// `words::STEPS`).
const MARKS_AFTER: [&str; 2] = ["◂", "▸"];

/// A value as a line shows it, without the marks the view draws beside
/// it. The value ends at a gap of two spaces, where the view draws
/// something of its own beside it: the arrows `◂ ▸` of the Looks card's
/// highlighted line, the hint `[Enter] types a new name` beside the Flow
/// card's highlighted Name line, or the mark `default`, `changed` or
/// `problem` beside a value of the Settings tab. The marks of
/// [`MARKS_BEFORE`] at its start and of [`MARKS_AFTER`] at its end go as
/// well. Any other text is the value's, a symbol alone such as the `#`
/// that starts a color being typed included.
fn bare(text: &str) -> String {
    let text = text.trim_start();
    let text = text.split("  ").next().unwrap_or_default();
    let mut words: Vec<&str> = text.split_whitespace().collect();
    let marks = words
        .iter()
        .take_while(|w| MARKS_BEFORE.contains(w))
        .count();
    words.drain(..marks);
    while words.last().is_some_and(|w| MARKS_AFTER.contains(w)) {
        words.pop();
    }
    words.join(" ")
}

/// Each field the viewer shows, in the order of its rows and, on a row,
/// of its columns, with its label and the value [`field`] reads for that
/// label. A label that two fields show reads as no field, as [`field`]
/// reads it, unless the pane that holds the highlight decides.
pub fn fields(screen: &Screen) -> Vec<(String, String)> {
    let shown = screen.shown();
    let mut out: Vec<(String, String)> = Vec::new();
    for f in &shown {
        if out.iter().any(|(l, _)| *l == f.label) {
            continue;
        }
        if let Ok(value) = pick(screen, &shown, &f.label) {
            out.push((f.label.clone(), value));
        }
    }
    out
}

/// The label of a line that shows a field: its words after its marks, up
/// to two spaces or to a choice marked ● or ○, where more follows before
/// a drawn line, or, on the line being typed (`typed`), where nothing
/// does yet.
fn label_of(text: &str, typed: bool) -> Option<String> {
    let mut rest = text.trim_start();
    // the marks before the first word, such as ▸ or ●, each then a space
    while let Some((mark, after)) = rest.split_once(' ')
        && !mark.is_empty()
        && !mark.chars().any(char::is_alphanumeric)
    {
        rest = after.trim_start();
    }
    let rest = rest.split(drawn_line).next().unwrap_or_default();
    let end = [rest.find("  "), rest.find(['●', '○'])]
        .into_iter()
        .flatten()
        .min()?;
    let (label, value) = rest.split_at(end);
    let label = label.trim_end();
    (!label.is_empty() && (typed || !value.trim().is_empty())).then(|| label.to_owned())
}

/// Whether `c` draws a line, as the `│` where a pane beside a line begins,
/// or the side of a box drawn beside it: a field's label and value end
/// there.
fn drawn_line(c: char) -> bool {
    ('\u{2500}'..='\u{257f}').contains(&c)
}

/// The places a search for a label reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Among {
    /// Every place a click reaches.
    Everything,
    /// Every place but the menus and tabs of the top row, where `Choose`
    /// looks: those name places to go to, so a tab's name there never
    /// hides a line of the viewer that begins with the same words.
    Choices,
    /// The items of an open menu and the buttons of the action bar, the
    /// places a key reaches while a list box over the viewer takes the
    /// rest.
    Pressed,
    /// The lines and boxes of the viewer alone, where a label scrolls
    /// into sight. What the action bar offers can follow the highlighted
    /// line, so a scroll never stops on a button that a line far down the
    /// list brought.
    Viewer,
}

/// Finds `label` among the places `among` names, in the finder's order:
/// `None` where none holds it, and an error where the first place that
/// holds it holds it twice.
pub(super) fn look(
    app: &App,
    screen: &Screen,
    label: &str,
    among: Among,
) -> Result<Option<Found>, String> {
    if among == Among::Viewer {
        return one(viewer_hits(screen, label), label, words::VIEWER);
    }
    let shown = view::layout(app);
    let places = shown.frame.places();
    // the items of an open menu, its submenu first
    if let Some(menu) = &shown.menu {
        let mut hits = Vec::new();
        for (rect, pick) in &menu.layout.places().items {
            let line = match pick {
                Pick::Sub(i) => menu.sub.get(*i),
                Pick::Item(i) => menu.lines.get(*i),
            };
            if let Some(c) = line.and_then(crate::menus::Line::choice)
                && same(named(&c.item.label), label)
            {
                hits.push(Found {
                    place: Place::MenuItem {
                        pick: *pick,
                        letter: c.item.letter,
                        greyed: c.item.greyed.clone(),
                    },
                    cell: (rect.x, rect.y),
                });
            }
        }
        hits.sort_by_key(|f| {
            !matches!(
                f.place,
                Place::MenuItem {
                    pick: Pick::Sub(_),
                    ..
                }
            )
        });
        if let Some(found) = one(hits, label, words::OPEN_MENU)? {
            return Ok(Some(found));
        }
    }
    // the buttons of the action bar, those More holds included
    let mut hits = Vec::new();
    for (i, b) in shown.bar.buttons.iter().enumerate() {
        if same(named(&b.label), label) {
            let cell = places
                .buttons
                .iter()
                .find(|(j, _)| *j == i)
                .or_else(|| places.buttons.first())
                .map_or((0, 0), |(_, r)| (r.x, r.y));
            hits.push(Found {
                place: Place::Button { key: b.key.clone() },
                cell,
            });
        }
    }
    if label == "More"
        && let Some(r) = places.more
    {
        hits.push(Found {
            place: Place::Button {
                key: ".".to_owned(),
            },
            cell: (r.x, r.y),
        });
    }
    if let Some(found) = one(hits, label, words::ACTION_BAR)? {
        return Ok(Some(found));
    }
    // the menus and tabs of the top row
    let mut hits = Vec::new();
    for (name, letter, rect) in [
        ("File", 'f', places.menus[0]),
        ("Actions", 'a', places.menus[1]),
    ] {
        if name == label {
            hits.push(Found {
                place: Place::Menu { letter },
                cell: (rect.x, rect.y),
            });
        }
    }
    for (tab, rect) in app.tabs().iter().zip(&places.tabs) {
        if tab.name() == label {
            hits.push(Found {
                place: Place::Tab {
                    letter: tab.letter(),
                },
                cell: (rect.x, rect.y),
            });
        }
    }
    if among == Among::Everything
        && let Some(found) = one(hits, label, words::TOP_ROW)?
    {
        return Ok(Some(found));
    }
    // the lines and boxes of the viewer
    if among == Among::Pressed {
        return Ok(None);
    }
    one(viewer_hits(screen, label), label, words::VIEWER)
}

/// The lines and boxes of the viewer that begin with `label`, in each of
/// its panes. A row inside a box counts as the box's, never as a line of
/// its own. Where the label begins lines in two panes, the pane that
/// holds the highlight keeps its own (`in_lit_pane`).
pub fn viewer_hits(screen: &Screen, label: &str) -> Vec<Found> {
    let mut hits = Vec::new();
    for b in &screen.boxes() {
        let (x, text) = screen.box_label(b);
        if begins(&text, label) {
            hits.push(Found {
                place: Place::Box { row: b.area.y },
                cell: (x, b.area.y.saturating_add(1)),
            });
        }
    }
    for s in screen.starts().into_iter().filter(|s| s.first) {
        let text: String = screen
            .row_from(s.y, s.x, s.end.saturating_sub(s.x))
            .into_iter()
            .map(|(_, t)| t)
            .collect();
        if begins(&text, label) {
            hits.push(Found {
                place: Place::Line { row: s.y },
                cell: (s.x, s.y),
            });
        }
    }
    in_lit_pane(screen, hits)
}

/// `hits` with only those in the pane that holds the viewer's highlight,
/// where they lie in more than one pane and that pane holds one. A pane
/// beside a list often shows the highlighted item's name at its top, as
/// the Fonts tab's facts do: a person who names the item means the line
/// of the list, where the highlight moves.
fn in_lit_pane(screen: &Screen, hits: Vec<Found>) -> Vec<Found> {
    let pane = |f: &Found| screen.pane_of(f.cell.0);
    let Some(first) = hits.first().map(pane) else {
        return hits;
    };
    if hits.iter().all(|f| pane(f) == first) {
        return hits;
    }
    let Some(lit) = screen.highlight().map(|y| screen.lit_pane(y)) else {
        return hits;
    };
    if !hits.iter().any(|f| pane(f) == lit) {
        return hits;
    }
    hits.into_iter().filter(|f| pane(f) == lit).collect()
}

/// The one match of a place, `None` for none, and an error that names
/// both for two.
pub(super) fn one(mut hits: Vec<Found>, label: &str, place: &str) -> Result<Option<Found>, String> {
    match hits.len() {
        0 => Ok(None),
        1 => Ok(hits.pop()),
        _ => {
            let at: Vec<String> = hits
                .iter()
                .take(2)
                .map(|f| words::cell(f.cell.1, f.cell.0))
                .collect();
            Err(words::twice(place, label, &at))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_begins_with_a_label_as_whole_words_after_its_marks() {
        assert!(begins("  ▸ Terminus    ter-u16n.psf.gz", "Terminus"));
        assert!(begins("Font set  terminus", "Font set"));
        assert!(begins("● 11 pt", "11 pt"));
        assert!(begins("│ console │", "console"));
        assert!(!begins("Terminus2", "Terminus"));
        assert!(!begins("Size 11 pt", "11 pt"));
        assert!(!begins("cullet-mono-bold", "cullet-mono"));
        assert!(begins("Save…", "Save"));
    }

    #[test]
    fn a_list_box_s_choice_is_marked_and_a_row_under_it_is_not() {
        assert!(marked(" ● terminus"));
        assert!(marked(" ○ cullet-mono"));
        assert!(!marked("     card0 eDP-1"));
    }

    #[test]
    fn a_menu_s_trailing_ellipsis_is_no_part_of_the_name() {
        assert_eq!(named("Save…"), "Save");
        assert_eq!(named("New..."), "New");
        assert_eq!(named("Undo"), "Undo");
    }

    #[test]
    fn a_step_names_a_menu_item_with_its_first_letter_in_either_case() {
        assert!(same("The first item", "the first item"));
        assert!(same("History", "History"));
        assert!(!same("The first item", "the First item"));
        assert!(!same("History", "Histor"));
        assert!(!same("", "a"));
    }
}
