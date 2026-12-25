//! A search row over a list of items. [`Search::open`] filters the list.
//! [`Search::pick`] lets a person choose a match with Enter and move by
//! a page with PgUp and PgDn. The caller supplies the page step and prompt.
//!
//! The row reads the fields of each item once when it opens. Typing
//! filters that copy. Enter keeps a filter, `?` resumes it, and Esc
//! clears it. The caller draws the row with [`row::draw`].
//!
//! References:
//! - ADR-1206 D3, "One search component": the component owns the row,
//!   the entry, the help and the keys, takes anything `Searchable`, and
//!   keeps the indexes that match.
//! - ADR-1206 D10: filtering as the person types on a small board.
//! - ADR-1403 D11, "Search, on ?" and "Find, on Ctrl+F": the keys of the
//!   row and of Find, and Find's prompt.
//! - ADR-1403 D11, its note of 2026-12-02: Ctrl+F is the one search key, and `?` does what it does.

mod list;
pub mod matcher;
pub mod row;
pub mod words;

pub use list::{Haystack, Searchable};
use std::rc::Rc;

use crate::keys::{Code, Key};
use matcher::Pattern;

/// The prompt before the entry, which names what the row does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prompt {
    /// `?`: the row filters the list on screen, opened by Ctrl+F or `?`.
    Search,
    /// Enter picks a match. The caller names the prompt and the page step.
    Pick { label: &'static str, page: usize },
}

impl Prompt {
    /// The prompt as the row writes it.
    pub fn text(self) -> &'static str {
        match self {
            Prompt::Search => "?",
            Prompt::Pick { label, .. } => label,
        }
    }
}

/// What a key did to the search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The entry changed, and the matches with it.
    Typed,
    /// The highlight moved among the matches.
    Moved,
    /// Enter kept the filter: the cursor leaves the entry, and the list's
    /// keys act on what matches.
    Kept,
    /// `?` put the cursor back in the entry of a kept filter.
    Resumed,
    /// The row closes and the filter is cleared: the holder drops the
    /// search.
    Closed,
    /// The key is not the row's.
    Ignored,
}

/// The state of one search row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Search {
    prompt: Prompt,
    entry: String,
    typing: bool,
    pattern: Pattern,
    haystack: Rc<Haystack>,
    matches: Vec<usize>,
    /// Where the highlight is among `matches`.
    at: Option<usize>,
    help: String,
}

impl Search {
    /// Opens the `?` row over `list`, with the cursor in an empty entry,
    /// every item matching, and the highlight on `highlighted`, the item
    /// the list highlights now.
    pub fn open(list: &dyn Searchable, highlighted: Option<usize>) -> Search {
        Search::over(Prompt::Search, list.haystack(), list.help(), highlighted)
    }

    /// Keep the query when the list offers a different set of choices.
    /// Indexes and matches in the old list no longer identify the same rows.
    pub(crate) fn replace_list(&mut self, list: &dyn Searchable) {
        self.haystack = Rc::new(list.haystack());
        self.matches = self.pattern.filter(&self.haystack);
        self.at = (!self.matches.is_empty()).then_some(0);
    }

    /// Open a picker whose page keys move the highlight by `page` matches.
    pub fn pick(list: &dyn Searchable, label: &'static str, page: usize) -> Search {
        Search::over(
            Prompt::Pick { label, page },
            list.haystack(),
            String::new(),
            None,
        )
    }

    fn over(
        prompt: Prompt,
        haystack: Haystack,
        help: String,
        highlighted: Option<usize>,
    ) -> Search {
        let matches: Vec<usize> = (0..haystack.items.len()).collect();
        let at = highlighted.filter(|&h| h < matches.len());
        Search {
            prompt,
            entry: String::new(),
            typing: true,
            pattern: Pattern::default(),
            haystack: Rc::new(haystack),
            matches,
            at,
            help,
        }
    }

    /// The prompt the row writes before the entry.
    pub fn prompt(&self) -> Prompt {
        self.prompt
    }

    /// What is typed.
    pub fn entry(&self) -> &str {
        &self.entry
    }

    /// Whether the cursor is in the entry, rather than the filter kept.
    pub fn typing(&self) -> bool {
        self.typing
    }

    /// The help's words for the fields the search matches, such as
    /// `family, file`, or empty where the row names none, as in Find.
    pub fn help(&self) -> &str {
        &self.help
    }

    /// The indexes of the items that match, in the list's order.
    pub fn matches(&self) -> &[usize] {
        &self.matches
    }

    /// How many items the list holds, matching or not.
    pub fn count(&self) -> usize {
        self.haystack.items.len()
    }

    /// The highlighted item's index in the list, `None` where nothing
    /// matches.
    pub fn highlighted(&self) -> Option<usize> {
        self.at.and_then(|at| self.matches.get(at).copied())
    }

    /// Whether the item numbered `item` matches.
    pub fn is_match(&self, item: usize) -> bool {
        self.matches.binary_search(&item).is_ok()
    }

    /// Puts the highlight on `item`, the list's own index, where it
    /// matches, as the list's highlight moved while the filter was kept.
    /// An item that does not match leaves the highlight where it is.
    pub fn highlight(&mut self, item: usize) {
        if let Ok(at) = self.matches.binary_search(&item) {
            self.at = Some(at);
        }
    }

    /// Acts on `key`, as the row's keys say.
    pub fn key(&mut self, key: &Key) -> Outcome {
        if !self.typing {
            return match key.code {
                Code::Char('?') if key.typed().is_some() => {
                    self.typing = true;
                    Outcome::Resumed
                }
                Code::Escape if key.mods.is_empty() => Outcome::Closed,
                _ => Outcome::Ignored,
            };
        }
        if let Some(c) = key.typed() {
            self.entry.push(c);
            self.refilter();
            return Outcome::Typed;
        }
        if !key.mods.is_empty() {
            return Outcome::Ignored;
        }
        match key.code {
            Code::Backspace if self.entry.pop().is_some() => {
                self.refilter();
                Outcome::Typed
            }
            Code::Backspace | Code::Escape => Outcome::Closed,
            Code::Enter
                if matches!(self.prompt, Prompt::Pick { .. }) && self.highlighted().is_none() =>
            {
                Outcome::Ignored
            }
            Code::Enter => {
                self.typing = false;
                Outcome::Kept
            }
            Code::Up => self.step(-1),
            Code::Down => self.step(1),
            Code::PageUp | Code::PageDown => {
                let Prompt::Pick { page, .. } = self.prompt else {
                    return Outcome::Ignored;
                };
                let step = isize::try_from(page).unwrap_or(1);
                self.step(if key.code == Code::PageUp {
                    -step
                } else {
                    step
                })
            }
            _ => Outcome::Ignored,
        }
    }

    /// Moves the highlight `by` matches, down for a positive `by`, and
    /// stops at the first and the last. A list whose filter is kept moves
    /// its highlight with this.
    pub fn step(&mut self, by: isize) -> Outcome {
        let Some(last) = self.matches.len().checked_sub(1) else {
            return Outcome::Ignored;
        };
        let at = self.at.unwrap_or(0);
        self.at = Some(at.saturating_add_signed(by).min(last));
        Outcome::Moved
    }

    /// Matches the haystack against the entry as it is now. A pattern
    /// that narrows the last one reads only the last matches. The
    /// highlighted item keeps the highlight while it matches, and
    /// otherwise the first match takes it.
    fn refilter(&mut self) {
        let was = self.highlighted();
        let next = matcher::pattern(&self.entry);
        self.matches = if next.narrows(&self.pattern) {
            next.refine(&self.haystack, &self.matches)
        } else {
            next.filter(&self.haystack)
        };
        self.pattern = next;
        self.at = match was.and_then(|w| self.matches.binary_search(&w).ok()) {
            Some(at) => Some(at),
            None => (!self.matches.is_empty()).then_some(0),
        };
    }
}
