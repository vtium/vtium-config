//! The words of the fixes: what to do at the place a fix that cannot make
//! the change goes to, which the Problems list's foot shows, and why a fix
//! cannot run, which the message line shows.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// A system font that fails the trust rule. Each line of what to do fits
/// the message line at 80 columns.
pub const FAILS_TRUST: &str =
    "No automatic fix: the font's owner or mode must change, and [F1] says how.";
/// A font in the person's own folder, which installs as a system font.
pub const OWN_FOLDER: &str = "No automatic fix: [Enter] on the font installs it as a system font.";
/// A font a font set needs and this machine lacks, said once its fix has
/// opened the font set's form on the role that names the font.
pub const FONT_MISSING: &str =
    "No automatic fix: pick a font for this role, or install the font it names.";
/// A look whose font set this machine lacks.
pub const FONT_SET_MISSING: &str = "No automatic fix: pick a font set this machine has.";
/// A head whose look vtium.conf does not have.
pub const LOOK_MISSING: &str =
    "No automatic fix: give the head a look that vtium.conf has, or add the look.";
/// A configuration with no complete route from a display to an input.
pub const NO_ROUTE: &str =
    "No automatic fix: wire a display to an input here, then [Ctrl+S] saves it.";
/// A key with a value vtium cannot take.
pub const BAD_SETTING: &str =
    "No automatic fix: [Enter] on the key changes its value to one vtium can take.";
/// A line of vtium.conf that vtium cannot read.
pub const CONF_LINE: &str = "No automatic fix: [e] opens the configuration in your editor.";
/// A problem in a font set's file.
pub const FONT_SET_FILE: &str =
    "No automatic fix: the font set's file needs a change in your editor.";
/// A problem in another file vtium reads.
pub const OTHER_FILE: &str =
    "No automatic fix: vtium-config does not edit the file the problem names.";

/// A fix whose macro needs an item that the problem does not name.
pub const NO_ITEM: &str = "The fix cannot run: the problem does not name its item.";

/// An item no macro step can hold.
pub fn unquotable(item: &str) -> String {
    format!("The fix cannot run: {item:?} cannot be written in a macro.")
}

/// A macro of the table that does not parse.
pub fn unreadable(why: &str) -> String {
    format!("The fix cannot run: {why}")
}

/// A fix whose macro stopped at a step.
pub fn failed(why: &str) -> String {
    format!("The fix cannot run here: {why}")
}
