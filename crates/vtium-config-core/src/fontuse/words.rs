//! The words of the marks every screen shows beside a font for its state,
//! and beside a look whose fonts are not all active.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// The mark of an active font.
pub const ACTIVE: &str = "● active";

/// The mark of a font that is installed and trusted but not active.
pub const NOT_ACTIVE: &str = "○ not active";

/// The mark of a font turned off on purpose.
pub const TURNED_OFF: &str = "○ turned off on purpose";

/// The mark of a font of the person's own, which vtium takes once it is
/// installed as a system font.
pub const NOT_USABLE_YET: &str = "not usable yet";

/// The first part of the mark of a system font that fails the trust rule,
/// before [`FAILS_TRUST`].
pub const NOT_ACTIVE_BESIDE: &str = "○ not active · ";

/// The second part of the mark of a system font that fails the trust
/// rule, in the warning's color.
pub const FAILS_TRUST: &str = "fails trust";

/// The mark of a font with no file installed.
pub const MISSING: &str = "✗ missing";

/// The mark of a look, or of the configuration, whose fonts are not all
/// active, as in `My-Look · 2 fonts not active`.
pub const NOT_ALL_ACTIVE: &str = "○ not all active";
