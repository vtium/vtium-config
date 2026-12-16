//! The words of the color schemes: the refusals the message line and the
//! install show, the install's own lines, the problems of a draft's color
//! scheme folder, and how many color scheme changes Save's review counts.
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
    format!("Nothing to remove: no color scheme of your own has the name {scheme}.")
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
        "The install cannot make the color scheme folder {path}, because the folder {above} does not exist."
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
