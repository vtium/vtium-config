//! The font picker that a look card's Font line opens: a search line, the
//! active text fonts that match what the person types, closest first,
//! and a sample of the highlighted font. The Fonts tab manages activation
//! and installation. A font activated in the draft is available before Save.
//!
//! The fonts are the installed families as vtium-config-core names them,
//! a Nerd Fonts family once. A typed name is compared as the font helper
//! compares family names, with case, blanks, `-` and `_` ignored, over
//! every name the family's files carry. A family whose name is the typed
//! name comes first, then one whose name starts with it, then one whose
//! name holds it, then the families whose names are closest by spelling.
//! Where no name holds the typed name, the picker says so above the
//! closest ones.
//!
//! The picker lists fonts as the font helper describes them. It reads the name tables once the scan finishes, so typing reads no file.
//!
//! References:
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "How do I switch my console to a font I name?", step 2, and "The screens", the font picker: a search line, the fonts whose names match with the closest first, and a sample of the highlighted font.
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "Font names": every name a file carries, a Nerd Fonts family once, and a name that matches no family.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 9: the picker and `look set --font` run the same pick.

use std::path::PathBuf;

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Position, Rect};
use vtium_config_core::fontpick::{self, Family, NamedFile};
use vtium_config_core::fontuse::table::with_machine;
use vtium_config_core::ui::Shared;
use vtium_config_core::ui::shared::FontReads;
use vtium_config_widgets::canvas;
use vtium_config_widgets::keys::{Code, Key};
use vtium_config_widgets::roles::Role;
use vtium_font_helper::outline::family_key;

use crate::draw::{Panes, put};
use crate::words;

/// The key shared by the look and role pickers.
pub(super) const VISIBILITY: &str = "ctrl-a.layer.list";

/// The search, the font names and the list of matches on a look's card.
#[derive(Debug, Default)]
pub struct Picker {
    typed: String,
    highlight: usize,
    top: usize,
    /// The names for this scan and the draft's last choice of active fonts.
    stamp: vtium_config_core::stamp::Stamp,
    revision: Option<u64>,
    show_all: bool,
    has_hidden: bool,
    scanning: bool,
    pub(super) files: Vec<NamedFile>,
    /// The families ready to draw a look in this draft.
    ready: Vec<Family>,
    /// The places among the ready families of those listed for the
    /// typed name, in order, worked out once each time the name changes.
    order: Vec<usize>,
    /// Whether a family's name holds the typed name.
    held: bool,
}

/// What a key did to the picker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The text or the highlight changed, or nothing did.
    Moved,
    /// Enter picked this font.
    Picked(Box<Family>),
    /// Esc closed the picker.
    Closed,
}

/// The most families the picker lists for a typed name that no name
/// holds.
const CLOSEST_MAX: usize = fontpick::names::CLOSEST_MAX;

/// The longest name, in characters, that the closeness of two names is
/// worked out over.
const COMPARED_MAX: usize = 64;

/// How well the compared name `key` matches the family `family`: 0 where
/// one of its names is `key`, 1 where one starts with it, 2 where one
/// holds it, and else 3 and the letters that differ, where they are at
/// most a third of the name; `None` where the family is not close.
fn score(key: &str, family: &Family) -> Option<usize> {
    let most = (key.chars().count() / 3).max(2);
    family
        .keys
        .iter()
        .filter_map(|k| {
            if k == key {
                Some(0)
            } else if k.starts_with(key) {
                Some(1)
            } else if k.contains(key) {
                Some(2)
            } else if k.chars().count().abs_diff(key.chars().count()) > most {
                // the letters that differ are at least the difference in
                // length
                None
            } else {
                let d = distance(key, k);
                (d <= most).then(|| d.saturating_add(3))
            }
        })
        .min()
}

/// The places among `families` of those the typed name `typed` matches,
/// closest first: a family with a name that is the typed name, then one
/// whose name starts with it, then one whose name holds it, then one
/// whose name is alike by spelling. Every family, in its order, where
/// nothing is typed. The second value says whether a name holds the
/// typed name.
pub fn ranked(typed: &str, families: &[Family]) -> (Vec<usize>, bool) {
    let key = family_key(typed);
    if key.is_empty() {
        return ((0..families.len()).collect(), true);
    }
    let mut scored: Vec<(usize, usize)> = families
        .iter()
        .enumerate()
        .filter_map(|(at, f)| score(&key, f).map(|s| (s, at)))
        .collect();
    scored.sort_by(|(a, i), (b, j)| {
        a.cmp(b).then_with(|| {
            let name = |at: &usize| families.get(*at).map(|f| f.name.to_lowercase());
            name(i).cmp(&name(j))
        })
    });
    let held = scored.first().is_some_and(|(s, _)| *s <= 2);
    if !held {
        scored.truncate(CLOSEST_MAX);
    }
    (scored.into_iter().map(|(_, at)| at).collect(), held)
}

/// How many letters to add, take away or change to turn `a` into `b`,
/// over the first [`COMPARED_MAX`] characters of each.
fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().take(COMPARED_MAX).collect();
    let b: Vec<char> = b.chars().take(COMPARED_MAX).collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut diagonal = row.first().copied().unwrap_or_default();
        if let Some(first) = row.first_mut() {
            *first = i.saturating_add(1);
        }
        for (j, cb) in b.iter().enumerate() {
            let above = row.get(j.saturating_add(1)).copied().unwrap_or_default();
            let left = row.get(j).copied().unwrap_or_default();
            let next = diagonal
                .saturating_add(usize::from(ca != cb))
                .min(above.saturating_add(1))
                .min(left.saturating_add(1));
            diagonal = above;
            if let Some(cell) = row.get_mut(j.saturating_add(1)) {
                *cell = next;
            }
        }
    }
    row.last().copied().unwrap_or_default()
}

/// Runs `f` with vtium-config-core's pick over the open document of
/// `shared` and the installed fonts `files`, judged against the batch the
/// loop last read, or one that activates nothing before it has read it.
pub fn with_pick<R>(
    shared: &Shared,
    files: &[NamedFile],
    f: impl FnOnce(&fontpick::Picker<'_>) -> R,
) -> R {
    let unread;
    let reads = match shared.fonts.reads() {
        Some(reads) => reads,
        None => {
            unread = FontReads::unread(shared.found.places.as_ref().map_or(0, |p| p.euid));
            &unread
        }
    };
    let console = vtium_config_core::using::console_head(shared);
    with_machine(
        reads,
        &shared.found.fonts,
        shared.fonts.copies(),
        |machine| {
            f(&fontpick::Picker {
                document: shared.document(),
                frits: vtium_config_core::fontset::frits_dir(shared),
                machine,
                files,
                console: console.as_deref(),
            })
        },
    )
}

impl Picker {
    /// Start a new search with the fonts already read.
    pub(super) fn open(&mut self) {
        self.typed.clear();
        self.show_all = false;
        // Hide and Show change preferences without revising the active fonts.
        self.revision = None;
        self.order.clear();
    }

    /// Include hidden families for this search only.
    pub(super) fn toggle_visibility(&mut self) {
        if self.has_hidden {
            self.show_all = !self.show_all;
            self.order.clear();
            self.revision = None;
        }
    }

    /// Each batch of descriptions can add matches or move a family in the list. Keep the highlight on the same family if it still matches.
    pub(super) fn refresh(&mut self, shared: &Shared, rows: usize) {
        let fonts = &shared.found.fonts;
        if self.stamp != fonts.stamp() {
            self.stamp = fonts.stamp();
            self.scanning = fonts.waiting().next().is_some();
            self.files = if self.scanning {
                fontpick::names::named_files(fonts, &|_| Vec::new())
            } else {
                fontpick::names::named_files(fonts, &fontpick::names::name_table_families)
            };
        } else if self.revision == Some(shared.fonts.revision()) {
            return;
        }
        self.revision = Some(shared.fonts.revision());
        let selected = self.highlighted().map(|f| f.name.clone());
        let top = self.top;
        self.has_hidden = false;
        self.ready = fontpick::names::text_families(shared, &self.files)
            .filter_map(|(family, state)| {
                if state != fontpick::FontState::Ready {
                    return None;
                }
                let hidden = shared.font_hidden(&family.name);
                self.has_hidden |= hidden;
                (self.show_all || !hidden).then_some(family)
            })
            .collect();
        self.retyped();
        if let Some(name) = selected
            && let Some(at) = self
                .order
                .iter()
                .position(|&i| self.ready.get(i).is_some_and(|f| f.name == name))
        {
            self.highlight = at;
            self.top = settled(at, top, rows);
        }
    }

    /// The highlighted font.
    fn highlighted(&self) -> Option<&Family> {
        self.ready.get(*self.order.get(self.highlight)?)
    }

    /// Draw the same Regular file that Enter will pick.
    pub fn sample_file(&self) -> Option<PathBuf> {
        fontpick::names::pick_files(self.highlighted()?, &self.files)
            .into_iter()
            .next()
    }

    /// Acts on `key`: a character types, Backspace takes the last one
    /// back, Up and Down move the highlight, Enter picks the highlighted
    /// font, and Esc closes the picker.
    pub fn key(&mut self, key: &Key, rows: usize) -> Outcome {
        let count = self.order.len();
        match key.code {
            Code::Escape => return Outcome::Closed,
            Code::Enter => {
                return self
                    .highlighted()
                    .map_or(Outcome::Moved, |f| Outcome::Picked(Box::new(f.clone())));
            }
            Code::Up => self.highlight = self.highlight.saturating_sub(1),
            Code::Down => {
                self.highlight = self
                    .highlight
                    .saturating_add(1)
                    .min(count.saturating_sub(1));
            }
            Code::PageUp => self.highlight = self.highlight.saturating_sub(rows.max(1)),
            Code::PageDown => {
                self.highlight = self
                    .highlight
                    .saturating_add(rows.max(1))
                    .min(count.saturating_sub(1));
            }
            Code::Home => self.highlight = 0,
            Code::End => self.highlight = count.saturating_sub(1),
            Code::Backspace => {
                self.typed.pop();
                self.retyped();
            }
            _ => {
                if let Some(c) = key.typed() {
                    self.typed.push(c);
                    self.retyped();
                }
            }
        }
        self.top = settled(self.highlight, self.top, rows);
        Outcome::Moved
    }

    fn retyped(&mut self) {
        self.highlight = 0;
        self.top = 0;
        (self.order, self.held) = ranked(&self.typed, &self.ready);
    }
}

/// The first line shown so that `at` stays in sight in `rows` lines, from
/// `top`.
fn settled(at: usize, top: usize, rows: usize) -> usize {
    let rows = rows.max(1);
    if at < top {
        at
    } else if at >= top.saturating_add(rows) {
        at.saturating_add(1).saturating_sub(rows)
    } else {
        top
    }
}

/// The rows of the list's pane above the fonts: the title, the search
/// line, and the line that says a name holds nothing typed.
const HEAD_ROWS: u16 = 3;

/// The list of fonts takes half the width. The sample and the keys take the rest.
pub fn panes(area: Rect) -> Panes {
    Panes::with_list(area, (area.width / 2).max(crate::draw::LIST_MIN))
}

/// The fonts' lines the picker shows in `area`.
pub fn rows(area: Rect) -> usize {
    usize::from(panes(area).list.height.saturating_sub(HEAD_ROWS))
}

/// Draws the search line and the matching fonts on the left, and the highlighted font's name, the keys, and the sample caption on the right. Returns the cursor position after the typed name.
pub fn draw(
    picker: &Picker,
    shared: &Shared,
    look: &str,
    buf: &mut Buffer,
    area: Rect,
    color: bool,
) -> Option<Position> {
    let panes = panes(area);
    let left = panes.list;
    let width = usize::from(left.width);
    put(
        buf,
        left.x.saturating_add(1),
        left.y,
        &canvas::fit(&words::picker_title(look), width.saturating_sub(1)),
        Role::Heading.style(color).cell(),
        left,
    );
    let search_y = left.y.saturating_add(1);
    let label = format!(" {:<8}", words::PICKER_SEARCH);
    let at = put(
        buf,
        left.x,
        search_y,
        &label,
        Role::Row.style(color).cell(),
        left,
    );
    let shown = canvas::fit(
        &picker.typed,
        usize::from(left.right().saturating_sub(at)).saturating_sub(1),
    );
    let end = put(
        buf,
        at,
        search_y,
        &shown,
        Role::Row.style(color).cell(),
        left,
    );
    let scanning = shared.found.pending() || picker.scanning;
    if scanning || !picker.held || picker.ready.is_empty() {
        let (message, role) = if scanning {
            (words::READING_FONTS, Role::Dim)
        } else if picker.has_hidden && !picker.show_all {
            (words::NO_VISIBLE_FONT, Role::Dim)
        } else {
            (words::NO_READY_FONT, Role::Warning)
        };
        put(
            buf,
            left.x.saturating_add(1),
            search_y.saturating_add(1),
            &canvas::fit(message, width.saturating_sub(1)),
            role.style(color).cell(),
            left,
        );
    }
    let first = search_y.saturating_add(2);
    let rows = usize::from(left.bottom().saturating_sub(first));
    let fonts = picker.order.iter().filter_map(|i| picker.ready.get(*i));
    for (n, family) in fonts.skip(picker.top).take(rows).enumerate() {
        let y = first.saturating_add(u16::try_from(n).unwrap_or(u16::MAX));
        let lit = n.saturating_add(picker.top) == picker.highlight;
        let role = if lit { Role::RowHighlight } else { Role::Row };
        let line = Rect::new(left.x, y, left.width, 1);
        let style = role.style(color).cell();
        put(buf, left.x, y, &" ".repeat(width), style, line);
        put(
            buf,
            left.x.saturating_add(3),
            y,
            &canvas::fit(&family.name, width.saturating_sub(4)),
            style,
            line,
        );
    }
    crate::draw::rule(buf, panes.rule, color);
    let card = panes.card;
    if picker.has_hidden {
        put(
            buf,
            card.x,
            card.y.saturating_add(1),
            words::visibility(picker.show_all),
            Role::Heading.style(color).cell(),
            card,
        );
    }
    if let Some(family) = picker.highlighted() {
        put(
            buf,
            card.x,
            card.y,
            &family.name,
            Role::Heading.style(color).cell(),
            card,
        );
        // the keys, then the line the shell gives beside the sample, such
        // as the cell and the grid of the font at the look's size, each
        // wrapped in the rows over the sample's box
        let width = usize::from(card.width);
        let room = usize::from(card.height.saturating_sub(2));
        let mut rows = crate::draw::wrap(words::PICKER_KEYS, width, room);
        if let Some(line) = shared.pictures.line.as_ref() {
            rows.push(String::new());
            rows.extend(crate::draw::wrap(&line.line, width, room));
        }
        for (n, row) in rows.iter().take(room).enumerate() {
            put(
                buf,
                card.x,
                card.y
                    .saturating_add(2)
                    .saturating_add(u16::try_from(n).unwrap_or(u16::MAX)),
                row,
                Role::Dim.style(color).cell(),
                card,
            );
        }
    }
    Some(Position::new(end, search_y))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn family(name: &str, more: &[&str]) -> Family {
        let mut keys: Vec<String> = std::iter::once(name)
            .chain(more.iter().copied())
            .map(family_key)
            .collect();
        keys.sort();
        Family {
            name: name.to_owned(),
            font: name.to_owned(),
            keys,
            ..Family::default()
        }
    }

    fn names(typed: &str, families: &[Family]) -> (Vec<String>, bool) {
        let (at, held) = ranked(typed, families);
        (
            at.iter()
                .filter_map(|i| families.get(*i).map(|f| f.name.clone()))
                .collect(),
            held,
        )
    }

    // The family whose name is what was typed comes first, then the one
    // whose name starts with it, then one alike by spelling.
    #[test]
    fn the_closest_name_comes_first() {
        let families = [
            family("CaskaydiaCove Nerd Font", &["CaskaydiaCove NF"]),
            family("Cascadia Code NF", &[]),
            family("Cascadia Code NF Light", &[]),
            family("Terminus", &[]),
        ];
        let (listed, held) = names("cascadia code nf", &families);
        assert!(held);
        assert_eq!(
            listed,
            [
                "Cascadia Code NF",
                "Cascadia Code NF Light",
                "CaskaydiaCove Nerd Font"
            ]
        );
    }

    // A name that no family holds lists the families closest by spelling,
    // and says that none holds it.
    #[test]
    fn a_name_no_family_holds_lists_the_closest() {
        let families = [
            family("CaskaydiaCove Nerd Font", &["CaskaydiaCove NF"]),
            family("Cascadia Code NF", &[]),
            family("Terminus", &[]),
        ];
        let (listed, held) = names("Cascadia Cove NF", &families);
        assert!(!held);
        assert_eq!(listed, ["Cascadia Code NF", "CaskaydiaCove Nerd Font"]);
    }

    // Nothing typed lists every family in its order.
    #[test]
    fn nothing_typed_lists_every_family() {
        let families = [family("b", &[]), family("a", &[])];
        assert_eq!(names("", &families).0, ["b", "a"]);
    }
}
