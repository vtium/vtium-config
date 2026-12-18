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

/// What `set font-name`, `look set --frit` and the TUI say when the font
/// name `typed`, which a `font-name` gives and which names no font set,
/// matches more than one installed font, before they list each with its
/// file. vtium-config changes nothing, since it cannot tell which one the
/// person means.
pub fn more_than_one_named(typed: &str) -> String {
    format!(
        "More than one installed font is named {typed}, so vtium-config changed nothing. Give a look one of them with look set LOOK --font and its file:"
    )
}

/// What the TUI's message row says when it reads a `font-name` of the
/// draft, `typed`, which names no font set and more than one installed
/// font, `names`; vtium-config leaves the value as it is.
pub fn more_than_one_in_draft(typed: &str, names: &str) -> String {
    format!(
        "More than one installed font is named {typed}: {names}. Pick one on the look's Font line."
    )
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
/// goes into the copy `copy` of the person's own; `console` names the
/// console's display group where it drew `from` and the same change gives
/// it the copy.
pub fn built_in_copied(from: &str, copy: &str, console: Option<&str>) -> String {
    match console {
        Some(head) => format!(
            "The look {from} is built into vtium, so the change went into a copy, {copy}, and display group {head} uses it."
        ),
        None => {
            format!("The look {from} is built into vtium, so the change went into a copy, {copy}.")
        }
    }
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

/// The one question a pick asks of a font in the person's home folder,
/// before the pick installs it for everyone; `replaces` names the files
/// of the same names already installed, which Save replaces.
pub fn install_for_everyone(font: &str, replaces: &[String]) -> String {
    let ask = format!("Install {font} for everyone when you save?");
    match replaces {
        [] => ask,
        [file] => format!("{ask} Save replaces the {file} already installed."),
        files => {
            let n = files.len();
            format!("{ask} Save replaces the {n} files of the same names already installed.")
        }
    }
}

/// Why a pick cannot install the font file `path` for everyone: its name
/// is not one a system font may have.
pub fn not_installable(path: &str) -> String {
    format!("{path} cannot be installed for everyone: a system font cannot have its name.")
}

/// Enter in the detail of a font that is a system font already.
pub const SYSTEM_FONT_NOT_YOURS: &str =
    "This font is a system font already. vtium-config installs only your own fonts.";

/// While vtium-config checks the fonts before their install.
pub const CHECKING_FONT: &str = "vtium-config checks the fonts before the install…";

/// Why the Fonts tab has no font of your own to install now.
pub const NO_OWN_FONT: &str = "Highlight a font in Your own fonts to install it as a system font.";

/// The name of the change that gives the top level of vtium.conf the font
/// `font`, which each look that names no font of its own draws, as the
/// quit question and History list it.
pub fn font_of_looks(font: &str) -> String {
    format!("the font of the looks with no font of their own to {font}")
}

/// What the message row and `set font-name` say once the top level of
/// vtium.conf has the font `font`, with the size where the change sets
/// one.
pub fn looks_use(font: &str, size: Option<&str>) -> String {
    match size {
        Some(size) => format!("The looks with no font of their own use {font} at {size} pt."),
        None => format!("The looks with no font of their own use {font}."),
    }
}
