//! The list box that opens under a line with choices: a Flow card's lines,
//! a look card's lines, a setting's values and the roles of a new font
//! set. A tab hands it the line's choices through [`Choices`], and the
//! box draws them, moves its highlight, scrolls, and returns the change
//! the tab named for a kept pick. It knows nothing of fonts, looks or
//! settings.
//!
//! A [`ListBox`] is a value that the tab's state holds while the box is
//! open: its highlight, its offset and its filter. [`ListBox::place`]
//! finds its place in the area the tab gives it, under the line, or above
//! it when the rows below cannot hold every choice and the rows above
//! can. Where neither side holds them all, the larger side does, and the
//! box scrolls. A choice may show rows of its own under it, such as the
//! devices a value matches, which scroll with it and act on it. Drawing takes the state read-only, and keeps the
//! highlight in sight in whatever place it is given. [`ListBox::places`]
//! gives the place of each row drawn, so a click lands on what it hits,
//! from the same layout the drawing uses.
//!
//! The keys: Up and Down move the highlight, Home, End, PgUp and PgDn
//! move it to the ends or by the rows shown, and Enter keeps it. Esc
//! closes the box and changes nothing. A click on a choice highlights it,
//! and a click on the choice already highlighted keeps it, as Enter does.
//! Where the box's node names fields for the search, Ctrl+F or `?`, which
//! the shell hands the box as `?`, opens the search row on the choices'
//! text, and so does a click on the foot's `[Ctrl+F] Search`, which a box
//! that scrolls shows. While the person types there, Enter keeps the
//! highlighted choice, as Enter in the box does, and Esc closes the
//! search and leaves the box open with every choice.
//!
//! References:
//! - ADR-1206 D8: one widget in this crate, drawn in the place a tab
//!   gives it, its state in the tab's state, the choices through the
//!   choices trait, a kept pick as one change, and the search where the
//!   choices are many.
//! - ADR-1403 D11, "The list box": its keys and clicks, and the search
//!   it offers on a long list.
//! - ADR-1403 D11, its note of 2026-12-02: Ctrl+F opens the box's search
//!   on any list box whose node names fields, and Enter in it picks.
//! - ADR-1206 D10: a list box with many choices scrolls and stays
//!   readable.

mod draw;

use std::borrow::Cow;

use ratatui_core::layout::{Position, Rect};

use crate::canvas;
use crate::contract;
use crate::keys::{Code, Key};
use crate::search::{self, Search};
use crate::tab::{Choices, Searchable};

/// What a key or a click did to the list box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome<C> {
    /// The highlight moved, or the box scrolled.
    Moved,
    /// The pick was kept: the change the tab named for it. The box
    /// closes.
    Kept(C),
    /// Esc closed the box, and nothing changed.
    Closed,
    /// The search opened, changed what it shows, kept its filter, or
    /// closed.
    Searched,
    /// The key or the click is not the list box's.
    Ignored,
    /// The click fell outside the box, which the tab decides on.
    Outside,
}

/// Where each part of a drawn list box is, for clicks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Places {
    /// The whole box, its border included.
    pub rect: Rect,
    /// Each row shown, and the number of the choice it holds.
    pub rows: Vec<(Rect, usize)>,
    /// The foot's `[Ctrl+F] Search`, where the box scrolls and offers the
    /// search.
    pub search: Option<Rect>,
}

/// The state of an open list box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListBox {
    /// The node of the interface tree the box is, such as
    /// `looks.look.list`, whose `search` column names its search's fields.
    node: &'static str,
    /// The highlighted choice.
    highlight: usize,
    /// The first of the choices shown, counted among those the filter
    /// keeps.
    offset: usize,
    /// The widest choice's cells, or the widest row under a choice with
    /// its indent.
    widest: usize,
    filter: Option<Search>,
}

/// The cells around a choice's text inside the border: a blank, the
/// mark and a blank before it, and a blank after it.
const AROUND: usize = 4;

/// The cells a row under a choice is indented past the choice's text.
const UNDER_INDENT: usize = 2;

/// One row of a drawn list box: where it is, the choice it belongs to,
/// and which of the choice's rows under it it is, `None` for the choice's
/// own row.
struct Line {
    rect: Rect,
    choice: usize,
    under: Option<usize>,
}

impl ListBox {
    /// The list box of the node `node` opened on `choices`, with the
    /// highlight on the line's choice now, or on the first.
    pub fn open<C>(node: &'static str, choices: &dyn Choices<C>) -> ListBox {
        let widest = (0..choices.count())
            .map(|c| {
                let under = choices
                    .under(c)
                    .iter()
                    .map(|u| canvas::cells(u).saturating_add(UNDER_INDENT))
                    .max()
                    .unwrap_or(0);
                canvas::cells(&choices.text(c)).max(under)
            })
            .max()
            .unwrap_or(0);
        ListBox {
            node,
            highlight: choices.current().unwrap_or(0),
            offset: 0,
            widest,
            filter: None,
        }
    }

    /// Reopen the box on a new set of choices, keeping an open search.
    pub fn replace_choices<C>(&mut self, choices: &dyn Choices<C>) {
        let mut next = Self::open(self.node, choices);
        if let Some(mut filter) = self.filter.take() {
            filter.replace_list(&ChoiceList {
                node: self.node,
                choices,
            });
            next.highlight = filter.highlighted().unwrap_or(0);
            next.filter = Some(filter);
        }
        *self = next;
    }

    /// The highlighted choice.
    pub fn highlight(&self) -> usize {
        self.highlight
    }

    /// The first row's place among the choices the box can show.
    pub fn offset(&self) -> usize {
        self.offset
    }

    /// The search over the choices, while it is open or its filter kept.
    /// The search row above the action bar draws it.
    pub fn filter(&self) -> Option<&Search> {
        self.filter.as_ref()
    }

    /// The box's place in `area`, for the line on row `line` and the box's
    /// left edge at column `x`. The box is as wide as its widest choice
    /// with its mark and border, and as high as every choice and the
    /// border, each within `area`.
    pub fn place<C>(&self, choices: &dyn Choices<C>, area: Rect, line: u16, x: u16) -> Rect {
        let below = area.bottom().saturating_sub(line.saturating_add(1));
        let above = line.saturating_sub(area.top());
        let all = choices.height(u16::MAX);
        let (top, height) = if all <= below || (all > above && below >= above) {
            (line.saturating_add(1), choices.height(below))
        } else {
            let height = choices.height(above);
            (line.saturating_sub(height), height)
        };
        // a box that scrolls is wide enough for its foot's count and its
        // search
        let inner = if choices.more_than_shown(height) {
            self.widest
                .saturating_add(AROUND)
                .max(draw::foot_cells(choices.count()))
        } else {
            self.widest.saturating_add(AROUND)
        };
        let width = u16::try_from(inner.saturating_add(2))
            .unwrap_or(u16::MAX)
            .min(area.width);
        let x = x.min(area.right().saturating_sub(width)).max(area.left());
        Rect::new(x, top, width, height)
    }

    /// Whether the box, drawn in `rect`, shows the search in its foot: its
    /// line has more choices than the box shows, and its node names the
    /// fields the search matches.
    pub fn offers_search<C>(&self, choices: &dyn Choices<C>, rect: Rect) -> bool {
        choices.more_than_shown(rect.height) && self.searchable()
    }

    /// Whether the box's search opens on Ctrl+F: its node names the fields
    /// the search matches, however many choices it holds.
    pub fn searchable(&self) -> bool {
        !contract::search(self.node).is_empty()
    }

    /// Acts on `key`, for the box drawn in `rect`.
    pub fn key<C>(&mut self, key: &Key, choices: &dyn Choices<C>, rect: Rect) -> Outcome<C> {
        // the key acts on what the person saw drawn in `rect`
        self.settle(choices, rect);
        if let Some(filter) = self.filter.as_mut().filter(|f| f.typing()) {
            // Enter in the search keeps the highlighted choice, as Enter
            // in the box does; with nothing matching it does nothing
            if *key == Key::plain(Code::Enter) {
                return match filter.highlighted() {
                    Some(_) => self.kept(choices),
                    None => Outcome::Ignored,
                };
            }
            return match filter.key(key) {
                search::Outcome::Typed | search::Outcome::Kept => {
                    self.follow_filter(choices, rect);
                    Outcome::Searched
                }
                search::Outcome::Moved => {
                    self.follow_filter(choices, rect);
                    Outcome::Moved
                }
                search::Outcome::Closed => {
                    self.filter = None;
                    self.settle(choices, rect);
                    Outcome::Searched
                }
                search::Outcome::Resumed | search::Outcome::Ignored => Outcome::Ignored,
            };
        }
        if !key.mods.is_empty() {
            return Outcome::Ignored;
        }
        let far = isize::try_from(choices.count()).unwrap_or(isize::MAX);
        // a page is the choices the box shows, so a row under a choice
        // takes room from the page and no choice is skipped unseen
        let heads = self
            .lines(choices, rect)
            .iter()
            .filter(|l| l.under.is_none())
            .count();
        let page = isize::try_from(heads.max(1)).unwrap_or(1);
        match key.code {
            Code::Up => self.step(-1, choices, rect),
            Code::Down => self.step(1, choices, rect),
            Code::Home => self.step(-far, choices, rect),
            Code::End => self.step(far, choices, rect),
            Code::PageUp => self.step(-page, choices, rect),
            Code::PageDown => self.step(page, choices, rect),
            Code::Enter => self.kept(choices),
            Code::Escape if self.filter.is_some() => {
                self.filter = None;
                self.settle(choices, rect);
                Outcome::Searched
            }
            Code::Escape => Outcome::Closed,
            Code::Char('?') => self.search(choices, rect),
            _ => Outcome::Ignored,
        }
    }

    /// Acts on a click at `at`, for the box drawn in `rect`.
    pub fn click<C>(&mut self, at: Position, choices: &dyn Choices<C>, rect: Rect) -> Outcome<C> {
        if !rect.contains(at) {
            return Outcome::Outside;
        }
        // the click lands on what the person saw drawn in `rect`
        self.settle(choices, rect);
        let places = self.places(choices, rect);
        if places.search.is_some_and(|s| s.contains(at)) {
            return self.search(choices, rect);
        }
        let Some(&(_, choice)) = places.rows.iter().find(|(r, _)| r.contains(at)) else {
            return Outcome::Ignored;
        };
        if choice == self.highlight {
            return self.kept(choices);
        }
        self.highlight = choice;
        if let Some(filter) = self.filter.as_mut() {
            let from = filter.highlighted().unwrap_or(0);
            let by = signed_gap(filter.matches(), from, choice);
            filter.step(by);
        }
        self.settle(choices, rect);
        Outcome::Moved
    }

    /// The place of each part of the box drawn in `rect`. A row under a
    /// choice is a place of that choice.
    pub fn places<C>(&self, choices: &dyn Choices<C>, rect: Rect) -> Places {
        let rows = self
            .lines(choices, rect)
            .into_iter()
            .map(|l| (l.rect, l.choice))
            .collect();
        let search = self
            .offers_search(choices, rect)
            .then(|| draw::search_place(rect))
            .flatten();
        Places { rect, rows, search }
    }

    /// Each row the box drawn in `rect` shows inside its border, from the
    /// settled offset down: each choice's own row, then the rows under it,
    /// as many as fit.
    fn lines<C>(&self, choices: &dyn Choices<C>, rect: Rect) -> Vec<Line> {
        let inner = Rect::new(
            rect.x.saturating_add(1),
            rect.y.saturating_add(1),
            rect.width.saturating_sub(2),
            rect.height.saturating_sub(2),
        );
        let room = usize::from(inner.height);
        let mut out: Vec<Line> = Vec::new();
        let mut i = self.settled(choices, rect);
        while out.len() < room {
            let Some(choice) = self.choice_at(i, choices) else {
                break;
            };
            let under = choices.under(choice).len();
            for u in std::iter::once(None).chain((0..under).map(Some)) {
                if out.len() >= room {
                    break;
                }
                let y = u16::try_from(out.len()).unwrap_or(u16::MAX);
                out.push(Line {
                    rect: Rect::new(inner.x, inner.y.saturating_add(y), inner.width, 1),
                    choice,
                    under: u,
                });
            }
            i = i.saturating_add(1);
        }
        out
    }

    /// The rows the `i`th of the choices the box can show takes: its own
    /// and those under it.
    fn block<C>(&self, i: usize, choices: &dyn Choices<C>) -> usize {
        self.choice_at(i, choices)
            .map_or(1, |c| choices.under(c).len().saturating_add(1))
    }

    /// The choice that the filter's `i`th match is, or the `i`th choice
    /// with no filter.
    fn choice_at<C>(&self, i: usize, choices: &dyn Choices<C>) -> Option<usize> {
        match &self.filter {
            Some(f) => f.matches().get(i).copied(),
            None => (i < choices.count()).then_some(i),
        }
    }

    /// How many choices the box can show: those the filter keeps, or all.
    fn showable<C>(&self, choices: &dyn Choices<C>) -> usize {
        self.filter
            .as_ref()
            .map_or(choices.count(), |f| f.matches().len())
    }

    /// Where the highlight is among the choices the box can show.
    fn highlight_at(&self) -> Option<usize> {
        match &self.filter {
            Some(f) => f.matches().binary_search(&self.highlight).ok(),
            None => Some(self.highlight),
        }
    }

    /// The offset that keeps the highlight in sight in `rect`, from the
    /// offset the state holds, without changing the state. The highlighted
    /// choice shows with its rows under it where they fit, and else at the
    /// top, with as many of them as fit. The box shows no blank row below
    /// its last choice while choices are hidden above.
    fn settled<C>(&self, choices: &dyn Choices<C>, rect: Rect) -> usize {
        let rows = shown_rows(rect).max(1);
        let len = self.showable(choices);
        // the first of the choices before `to` that fit in the rows with
        // every choice after it up to `to`, going no higher than `floor`
        let fits_from = |to: usize, floor: usize| -> usize {
            let mut from = to;
            let mut used = 0usize;
            while let Some(before) = from.checked_sub(1).filter(|b| *b >= floor) {
                let more = used.saturating_add(self.block(before, choices));
                if more > rows {
                    break;
                }
                used = more;
                from = before;
            }
            from
        };
        let mut offset = self.offset;
        if let Some(at) = self.highlight_at() {
            if at < offset {
                offset = at;
            } else {
                offset = fits_from(at.saturating_add(1), offset).min(at);
            }
        }
        // no blank rows below the last choice while choices are hidden
        // above
        offset.min(fits_from(len, 0))
    }

    /// Takes the settled offset as the state's own.
    fn settle<C>(&mut self, choices: &dyn Choices<C>, rect: Rect) {
        self.offset = self.settled(choices, rect);
    }

    /// Moves the highlight `by` among the choices the box can show, and
    /// stops at the ends.
    fn step<C>(&mut self, by: isize, choices: &dyn Choices<C>, rect: Rect) -> Outcome<C> {
        match self.filter.as_mut() {
            Some(filter) => {
                if filter.step(by) == search::Outcome::Ignored {
                    return Outcome::Ignored;
                }
                if let Some(h) = filter.highlighted() {
                    self.highlight = h;
                }
            }
            None => {
                let Some(last) = choices.count().checked_sub(1) else {
                    return Outcome::Ignored;
                };
                self.highlight = self.highlight.saturating_add_signed(by).min(last);
            }
        }
        self.settle(choices, rect);
        Outcome::Moved
    }

    /// The highlight follows the filter's, after a key the search took.
    fn follow_filter<C>(&mut self, choices: &dyn Choices<C>, rect: Rect) {
        if let Some(h) = self.filter.as_ref().and_then(Search::highlighted) {
            self.highlight = h;
        }
        self.settle(choices, rect);
    }

    /// Enter, or a click on the highlighted choice: the change the tab
    /// named for it, where the box shows it.
    fn kept<C>(&self, choices: &dyn Choices<C>) -> Outcome<C> {
        let shown = self.highlight < choices.count() && self.highlight_at().is_some();
        if shown {
            Outcome::Kept(choices.keep(self.highlight))
        } else {
            Outcome::Ignored
        }
    }

    /// Ctrl+F or `?`: opens the search where the box's node names fields,
    /// or puts the cursor back in a kept filter's entry.
    fn search<C>(&mut self, choices: &dyn Choices<C>, _rect: Rect) -> Outcome<C> {
        if let Some(filter) = self.filter.as_mut() {
            filter.key(&Key::char('?'));
            return Outcome::Searched;
        }
        if !self.searchable() {
            return Outcome::Ignored;
        }
        let list = ChoiceList {
            node: self.node,
            choices,
        };
        self.filter = Some(Search::open(&list, Some(self.highlight)));
        Outcome::Searched
    }
}

/// The rows a box drawn in `rect` shows choices on, inside its border.
fn shown_rows(rect: Rect) -> usize {
    usize::from(rect.height.saturating_sub(2))
}

/// How far `to` is from `from` among `matches`, as a signed count.
fn signed_gap(matches: &[usize], from: usize, to: usize) -> isize {
    let at = |c: usize| matches.binary_search(&c).unwrap_or(0);
    let (a, b) = (at(from), at(to));
    let gap = isize::try_from(a.abs_diff(b)).unwrap_or(0);
    if b >= a { gap } else { -gap }
}

/// A line's choices as a list the search matches on each choice's text.
struct ChoiceList<'a, C> {
    node: &'static str,
    choices: &'a dyn Choices<C>,
}

impl<C> Searchable for ChoiceList<'_, C> {
    fn search_node(&self) -> &'static str {
        self.node
    }

    fn count(&self) -> usize {
        self.choices.count()
    }

    fn text(&self, item: usize, field: usize) -> Option<Cow<'_, str>> {
        (field == 0 && item < self.choices.count()).then(|| self.choices.text(item))
    }
}
