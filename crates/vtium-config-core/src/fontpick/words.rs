//! The words of a pick of a font by its name: each state of a font in one
//! word, as the font picker, the Fonts tab and `look set --font` give it;
//! what `look set --font` says of a name that matches no installed font,
//! or more than one; and the sentence a pick says once it is made.

/// The state of a font installed for everyone and active.
pub const READY: &str = "ready";

/// The state of a font installed for everyone that vtium does not draw
/// yet. A pick activates it.
pub const NOT_ACTIVE: &str = "not active";

/// The state of a font installed for this user alone, which vtium does
/// not draw.
pub const IN_HOME: &str = "in your home folder";

/// The state of a font that root, or the draft, turned off on purpose.
pub const TURNED_OFF: &str = "turned off";

/// The state of a font installed for everyone that fails the trust rule.
pub const NOT_TRUSTED: &str = "not trusted";

/// The state of a font of which no file is installed.
pub const NOT_INSTALLED: &str = "not installed";

/// What `look set --font` says when no installed font has the name the
/// person typed.
pub fn no_font_named(typed: &str) -> String {
    format!("No installed font is named {typed}.")
}

/// The line before the installed fonts whose names are closest to the
/// name the person typed.
pub const CLOSEST: &str = "The installed fonts with the closest names:";

/// What `look set --font` says when the name matches more than one
/// installed font, before it lists each with its file, whose path names
/// that one.
pub fn more_than_one(typed: &str) -> String {
    format!("More than one installed font is named {typed}. Give the file of one as --font:")
}

/// The name of the change that gives the look `look` the font `font`,
/// which the quit question and History list.
pub fn font_of_look(look: &str, font: &str) -> String {
    format!("the font of {look} to {font}")
}

/// What the message row and `look set --font` say once a look has its
/// font, with the size where the look sets one.
pub fn look_uses(look: &str, font: &str, size: Option<&str>) -> String {
    match size {
        Some(size) => format!("The look {look} uses {font} at {size} pt."),
        None => format!("The look {look} uses {font}."),
    }
}

/// What the message row says when a change to the built-in look `from`
/// goes into the copy `copy` of the person's own.
pub fn built_in_copied(from: &str, copy: &str) -> String {
    format!("The look {from} is built into vtium, so the change went into a copy, {copy}.")
}

/// Why a pick does not take a font that is installed for this user alone:
/// vtium draws only fonts that root installed.
pub fn in_home_folder(font: &str) -> String {
    format!(
        "{font} is in your home folder, so vtium cannot draw it. vtium draws only fonts that root installed."
    )
}

/// The first line of a font set that a pick makes for the font `font`,
/// a comment that says where the set came from.
pub fn made_for(name: &str, font: &str) -> String {
    format!("# {name}: made by vtium-config for the font {font}")
}
