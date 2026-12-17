//! The words of the color schemes: the refusals the message line and the
//! install show, the install's own lines, the problems of a draft's color
//! scheme folder, how many color scheme changes Save's review counts, and
//! what the Looks tab's New, Copy, Rename, Remove, the removal taken back
//! and the editor say as `vtium-config scheme` says it, with the names of
//! their changes.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// Why a scheme of the person's own cannot take a built-in scheme's
/// name.
pub fn built_in(scheme: &str) -> String {
    format!(
        "{scheme} is a built-in color scheme. Give your color scheme another name. To start from the colors of {scheme}, copy {scheme}."
    )
}

/// Why a scheme cannot have the name `scheme`.
pub fn bad_name(scheme: &str) -> String {
    format!(
        "{scheme:?} cannot be the name of a color scheme. A color scheme's name has 1 to 64 letters, digits, ., _, + and -."
    )
}

/// Why the scheme `scheme` cannot be removed.
pub fn nothing_to_remove(scheme: &str) -> String {
    format!("No personal color scheme named {scheme} to remove.")
}

/// Why the install refuses the scheme `scheme`, whose line `line` the
/// strict reader cannot read, for `why`.
pub fn unreadable_line(scheme: &str, line: usize, why: &str) -> String {
    format!(
        "The install leaves out the color scheme {scheme}, because vtium cannot read line {line} of the scheme: {why}"
    )
}

/// Why the install refuses the scheme `scheme`, which the strict
/// reader cannot read as a whole, for `why`.
pub fn unreadable(scheme: &str, why: &str) -> String {
    format!(
        "The install leaves out the color scheme {scheme}, because vtium cannot read the scheme: {why}"
    )
}

/// Why the install refuses to remove the scheme `scheme`, which `by`
/// in vtium.conf names.
pub fn named(scheme: &str, by: &str) -> String {
    format!(
        "The install does not remove the color scheme {scheme}, because {by} uses that scheme. Choose another color scheme there first."
    )
}

/// How many color scheme changes a draft makes, as Save's review and
/// Revert to saved's question count them.
pub fn count(n: usize) -> String {
    match n {
        1 => "1 color scheme change".to_owned(),
        n => format!("{n} color scheme changes"),
    }
}

/// A file of a draft's color scheme folder that the install is asked to
/// read and that names no color scheme.
pub fn not_a_scheme(name: &str) -> String {
    format!("{name} is not a color scheme")
}

/// The install's refusal of a color scheme folder that vtium would not
/// read, at the folder `at` on the way to it.
pub fn folder_refused(
    path: &dyn std::fmt::Display,
    at: &dyn std::fmt::Display,
    why: &dyn std::fmt::Display,
) -> String {
    format!(
        "The install writes no color scheme in {path}, because vtium reads none there: {at}: {why}"
    )
}

/// The install's refusal when neither the color scheme folder nor the
/// folder above it exists.
pub fn no_folder_above(above: &dyn std::fmt::Display, path: &dyn std::fmt::Display) -> String {
    format!(
        "Cannot create the color scheme folder {path}. The parent folder {above} does not exist."
    )
}

/// Why vtium-config cannot name the color scheme folder of `dir`, the
/// folder of vtium.conf that `--configdir` names, which exists: the
/// system cannot resolve its path, for `why`.
pub fn unresolved_configdir(dir: &dyn std::fmt::Display, why: &dyn std::fmt::Display) -> String {
    format!("vtium-config cannot resolve {dir}, the folder of vtium.conf: {why}")
}

/// Why vtium-config cannot name the color scheme folder of `dir`, the
/// folder of vtium.conf that `--configdir` names, which does not exist
/// and whose path holds `..`.
pub fn dotted_configdir(dir: &dyn std::fmt::Display) -> String {
    format!(
        "The folder of vtium.conf, {dir}, does not exist, and its path holds \"..\". So vtium-config cannot tell which folder its color schemes go in. Name the folder without \"..\", or create it first."
    )
}

/// The error of a color scheme path with no file name, after the path.
pub const NO_FILE_NAME: &str = "no file name";

/// The install's refusal of an installed color scheme that is not a
/// regular file.
pub fn not_regular(shown: &dyn std::fmt::Display) -> String {
    format!("{shown} is not a regular file. The install does not read or replace the file")
}

/// The install's refusal of an installed color scheme larger than vtium
/// reads.
pub fn too_large(shown: &dyn std::fmt::Display, max: u64) -> String {
    format!(
        "{shown} is larger than the {max} bytes that a color scheme may hold. The install does not replace the file"
    )
}

/// The install's refusal of a color scheme folder it made that another
/// user owns.
pub fn belongs_to(path: &dyn std::fmt::Display, uid: u32) -> String {
    format!("{path} belongs to user {uid}, not to the user that the install runs as")
}

/// The error of a write into the color scheme folder before it is open.
pub const FOLDER_NOT_OPEN: &str = "the color scheme folder is not open";

/// The first column of the install's line for a color scheme it did not
/// write, after a failure.
pub const NOT_WRITTEN: &str = "not written";

/// A color scheme of a draft larger than vtium reads.
pub fn larger_than(max: usize) -> String {
    format!("this color scheme is larger than {max} bytes")
}

/// A color scheme of a draft that is not UTF-8.
pub const NOT_UTF8: &str = "this color scheme is not UTF-8 text";

/// An entry of a draft's color scheme folder that is not a regular file.
pub const NOT_REGULAR_CHANGE: &str =
    "this entry is not a regular file. A color scheme change is a regular file";

/// A file of a draft's color scheme folder with neither of the two
/// endings.
pub const NOT_A_CHANGE: &str = "this file is not a color scheme change. A draft's color scheme folder holds only NAME.palette and NAME.removed files.";

/// A draft's color scheme folder that both adds and removes a scheme.
pub fn adds_and_removes(dir: &dyn std::fmt::Display, scheme: &str) -> String {
    format!("{dir}: the folder both adds and removes the color scheme {scheme}")
}

/// The name of each of the sixteen colors, by its number, as programs
/// ask for it with the SGR codes 30 to 37 and 90 to 97. Code and tests
/// reach a name through [`name`].
const NAMES: [&str; 16] = [
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "white",
    "bright black",
    "bright red",
    "bright green",
    "bright yellow",
    "bright blue",
    "bright magenta",
    "bright cyan",
    "bright white",
];

/// The name of the color numbered `n`, `color N` past the sixteen.
pub fn name(n: u8) -> String {
    NAMES
        .get(usize::from(n))
        .map_or_else(|| format!("color {n}"), |s| (*s).to_owned())
}

/// The label of the scheme's foreground color, past the sixteen.
pub const FOREGROUND: &str = "Foreground";

/// The label of the scheme's background color.
pub const BACKGROUND: &str = "Background";

/// The label of the scheme's cursor color.
pub const CURSOR: &str = "Cursor";

/// The label of the scheme's selection color.
pub const SELECTION: &str = "Selection";

/// What a color is called in the names of changes and on the message
/// line: `red` for color 1, `foreground`, `cursor`, `selection`.
pub fn what(label: &str) -> String {
    label.to_lowercase()
}

/// Where in a palette file the strict reader stops, and why.
pub fn on_line(line: usize, why: &str) -> String {
    format!("line {line}: {why}")
}

/// The name of the change that sets the scheme `scheme`'s color `what`
/// to `hex`.
pub fn color_set(scheme: &str, what: &str, hex: &str) -> String {
    format!("set {scheme}'s {what} color to {hex}")
}

/// The name of the change that leaves the scheme `scheme`'s color `what`
/// unset.
pub fn color_unset(scheme: &str, what: &str) -> String {
    format!("unset {scheme}'s {what} color")
}

/// The name of the change that sets several colors of the scheme
/// `scheme` at once, as `scheme set` does.
pub fn colors_set(scheme: &str) -> String {
    format!("change the colors of the color scheme {scheme}")
}

/// The first line of a scheme that the editor writes where its text has
/// no comment at its head.
pub fn edited_comment(scheme: &str) -> String {
    format!("{scheme}: a color scheme edited with vtium-config")
}

/// The comment on the first line of a scheme New or Copy writes.
pub fn made_from(name: &str, from: &str) -> String {
    format!("{name}: made by vtium-config from the colors of {from}")
}

/// Why a typed name cannot name a new scheme.
pub fn scheme_taken(name: &str) -> String {
    format!("A color scheme named {name} exists already. Type another name.")
}

/// Why a scheme of the person's own whose file is not text cannot be
/// renamed.
pub fn not_text(name: &str) -> String {
    format!("You cannot rename {name}: {name}.palette is not text.")
}

/// Why a scheme cannot be copied, renamed, removed or changed: no scheme
/// has the name `name`.
pub fn no_such_scheme(name: &str) -> String {
    format!("The configuration has no color scheme {name}.")
}

/// Why a scheme cannot be copied or changed: vtium cannot read it.
pub fn unreadable_scheme(name: &str) -> String {
    format!("vtium cannot read the color scheme {name}. vtium-config check shows why.")
}

/// Why a built-in scheme cannot be renamed, removed or changed in place.
pub fn built_in_not_changed(name: &str) -> String {
    format!("You cannot change {name}, which is built into vtium. Copy it to make your own.")
}

/// Why a scheme that ships with vtium cannot be renamed, removed or
/// changed in place.
pub fn shipped_not_changed(name: &str) -> String {
    format!("You cannot change {name}, which ships with vtium. Copy it to make your own.")
}

/// Why a scheme that the next save removes cannot be renamed, removed or
/// changed.
pub fn removed_not_changed(name: &str) -> String {
    format!("You cannot change {name}: Save removes the color scheme.")
}

/// Why a color of a scheme cannot be left unset: only the cursor and the
/// selection can.
pub fn cannot_unset(what: &str) -> String {
    format!(
        "A color scheme always sets its {what} color. Only the cursor and the selection colors can be unset."
    )
}

/// The name of the change that makes a color scheme, which Undo and
/// History show.
pub fn scheme_made(name: &str) -> String {
    format!("make the color scheme {name}")
}

/// The name of the change that copies a color scheme.
pub fn scheme_copied(from: &str, name: &str) -> String {
    format!("copy the color scheme {from} as {name}")
}

/// The name of the change that renames a color scheme.
pub fn scheme_renamed(old: &str, new: &str) -> String {
    format!("color scheme {old} renamed {new}")
}

/// The name of the change that marks a color scheme for removal.
pub fn scheme_removed(name: &str) -> String {
    format!("remove the color scheme {name}")
}

/// The name of the change that takes a color scheme's mark for removal
/// back.
pub fn scheme_kept(name: &str) -> String {
    format!("keep the color scheme {name}")
}

/// What the message line and `scheme add` say once a new scheme is made.
pub fn made(name: &str, from: &str) -> String {
    format!("The color scheme {name} is new. Its colors are those of {from}.")
}

/// What the message line and `scheme copy` say once a scheme's copy is
/// made.
pub fn copied(from: &str, name: &str) -> String {
    format!("The color scheme {name} is a copy of {from}.")
}

/// What the message line and `scheme rename` say once a scheme is
/// renamed.
pub fn renamed(old: &str, new: &str) -> String {
    format!("The color scheme {old} is now {new}.")
}

/// What the message line and `scheme rm` say once a scheme is marked for
/// removal.
pub fn removed(name: &str) -> String {
    format!("Save removes the color scheme {name}.")
}

/// What the message line and `scheme keep` say once a scheme's mark for
/// removal is taken back.
pub fn removal_taken_back(name: &str) -> String {
    format!("Canceled removal of color scheme {name}. Saving will keep it.")
}

/// What the message line and `scheme set` say once a scheme's colors
/// change.
pub fn changed(name: &str) -> String {
    format!("The color scheme {name} is changed.")
}

/// What `scheme set` says when the scheme `name` has the colors given
/// already, which writes nothing.
pub fn unchanged(name: &str) -> String {
    format!("Color scheme {name} is unchanged. No files written.")
}
