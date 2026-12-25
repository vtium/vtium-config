//! The words the configuration screens supply to the search widgets.

pub use crate::paint::words::{more_above, more_below};

/// The prompt for a search across all tabs.
pub const FIND: &str = "Find";

/// The foot of a list box that scrolls: its offer of the search over its
/// choices, which a click opens, as Ctrl+F does.
pub const FOOT_SEARCH: &str = "[Ctrl+F] Search";
