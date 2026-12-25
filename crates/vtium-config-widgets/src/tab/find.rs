//! Find searches the names and descriptions supplied by all the tabs.

use std::borrow::Cow;

use super::FindItem;
use crate::search::{Search, Searchable};

/// One page of matches, with room left for the entry itself.
pub const FIND_ROWS: usize = crate::frame::SEARCH_ROWS_MAX as usize - 1;

/// Open the search across all tabs.
pub fn find(items: &[FindItem]) -> Search {
    Search::pick(&FindList(items), crate::words::FIND, FIND_ROWS)
}

/// Find's items as a list the search matches on each item's name and
/// description.
struct FindList<'a>(&'a [FindItem]);

impl Searchable for FindList<'_> {
    fn count(&self) -> usize {
        self.0.len()
    }

    fn text(&self, item: usize, field: usize) -> Option<Cow<'_, str>> {
        let item = self.0.get(item)?;
        match field {
            0 => Some(Cow::Borrowed(item.name.as_str())),
            1 => item.description.as_deref().map(Cow::Borrowed),
            _ => None,
        }
    }

    fn fields(&self) -> &'static [&'static str] {
        &["name", "description"]
    }
}
