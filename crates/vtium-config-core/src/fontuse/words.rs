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

/// Why vtium does not draw a family in the person's home folder, in a
/// family's facts, above what Space does there.
pub const HOME_DRAWS: &str = "vtium draws only fonts installed for everyone.";

/// What a font in the person's home folder needs, said once beside the
/// font that the Fonts tab highlights: vtium draws it once Save installs
/// it for everyone.
pub const HOME_ONE: &str = "vtium draws only fonts installed for everyone. [Space] installs this one for everyone when you save.";

/// What the fonts in the person's home folder need, said once where a
/// screen lists them all, as Activate needed fonts' `[F1]` does.
pub const HOME_ANY: &str = "vtium draws only fonts installed for everyone. In the Fonts tab, [Space] on a font installs it for everyone when you save.";

/// Why a font that a look uses is not drawn while it is in the person's
/// home folder, after the font's name in the list of what the look
/// misses.
pub const MISS_HOME: &str = "is in your home folder. vtium draws only fonts installed for everyone. In the Fonts tab, [Space] on the font installs it for everyone when you save.";

/// The mark of a font with no file installed.
pub const MISSING: &str = "✗ missing";

/// The mark of a look, or of the configuration, whose fonts are not all
/// active, as in `My-Look · 2 fonts not active`.
pub const NOT_ALL_ACTIVE: &str = "○ not all active";
