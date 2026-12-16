//! What Show changes says on screen: its titles and their grey words, the
//! checked pair at the top right, the notes where nothing differs, the
//! headings over the font set, color scheme and active resource changes,
//! and the last row while the lines do not fit. A version from History,
//! shown in the same screen, uses these words too.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - ADR-1403 D11, "Show changes and Edit as text": the screen's title,
//!   its checked pair and its headings.

/// The title of Changes only.
pub const CHANGES: &str = "Changes not saved";

/// The grey words after the title of Changes only.
pub const AGAINST: &str = "against /etc/vtium/vtium.conf";

/// The grey words after the whole file's title.
pub const AS_SAVED: &str = "as it will be saved";

/// The grey words after a snapshot's title.
pub const READ_ONLY: &str = "against the open document, read-only";

/// The toggle's label on the action bar while the whole file shows.
pub const CHANGES_ONLY: &str = "Changes only";

/// The checked pair at the top right while Changes only shows.
pub const CHANGES_ONLY_CHECKED: &str = "✓ Changes only    Whole file";

/// The checked pair at the top right while the whole file shows.
pub const WHOLE_FILE_CHECKED: &str = "  Changes only  ✓ Whole file";

/// Changes only, with nothing changed.
pub const NOTHING: &str = "No changes. The configuration is the same as /etc/vtium/vtium.conf.";

/// A snapshot with the open document's text.
pub const SAME_VERSION: &str = "This snapshot is the same as the open document.";

/// The whole file's title, which names the configuration `name`.
pub fn file(name: &str) -> String {
    format!("{name}'s vtium.conf")
}

/// A snapshot's title, by `when` it was replaced.
pub fn version(when: &str) -> String {
    format!("Snapshot of {when}")
}

/// The heading over the font set changes.
pub const FONT_SETS: &str = "Font sets";

/// The heading over the color scheme changes.
pub const SCHEMES: &str = "Color schemes";

/// The heading over the active resources of `kind` the document changes,
/// as "Active fonts" or "Active pointer themes".
pub fn active(kind: vtium_config_core::found::Kind) -> String {
    let kinds = kind.plural();
    format!("Active {kinds}")
}

/// After a font set or a color scheme that replaces the installed one.
pub const REPLACES: &str = " · replaces the installed one";

/// The line where the document changes no font set, no color scheme and
/// no active resource.
pub const UNCHANGED: &str = "Fonts unchanged";

/// The last row while the lines do not fit: which of the `of` lines
/// show.
pub fn lines(first: usize, last: usize, of: usize) -> String {
    format!("lines {first} to {last} of {of}")
}
