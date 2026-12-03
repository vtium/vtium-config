//! What the crate's scrolled widgets say on screen: the counts of the
//! choices a list box hides above and below its rows, and of the entries
//! an open menu hides beyond its window, and the list box's offer of its
//! search in its foot. The list box and the menu show the same words, so
//! they are written here once.
//!
//! References:
//! - ADR-1514 D1 and D2: each text is defined once, as a constant or a
//!   function whose arguments are named inside its text.
//! - ADR-1206 D10: lists stay readable with dozens of items.

/// How many choices or entries are hidden above the rows shown, on the
/// top border of a list box and on the first row of an open menu.
pub fn more_above(n: usize) -> String {
    format!("↑ {n} more")
}

/// How many choices or entries are hidden below the rows shown, in the
/// foot of a list box and on the last row of an open menu.
pub fn more_below(n: usize) -> String {
    format!("↓ {n} more")
}

/// The foot of a list box that scrolls: its offer of the search over its
/// choices, which a click opens, as Ctrl+F does.
pub const FOOT_SEARCH: &str = "[Ctrl+F] Search";
