//! What the font commands say: `fonts`, `fonts --install-system`, `check
//! FILE`, `remove-frit` and `new-frit`, and the checks of a setting's key
//! and value that `get` and `set` share with them.
//!
//! References:
//! - ADR-1514 D1, D2: each text lives beside the code that shows it, as a
//!   constant, or a function whose arguments are named inside its text,
//!   with a comment that says what it is for and where it shows.

use std::fmt::Display;

/// `fonts`'s usage error.
pub const FONTS_TAKES: &str =
    "fonts takes no argument, --files, or --install-system FILE [--replace]";

/// Why `fonts` knows nothing of a font set's sources: the font helper did
/// not answer.
pub const HELPER_DID_NOT_ANSWER: &str = "the font helper did not respond";

/// The state `fonts` gives a built-in font.
pub const BUILT_IN: &str = "built in";

/// The state `fonts` gives a font set it cannot read, and why.
pub fn cannot_be_read(why: &str) -> String {
    format!("cannot be read: {why}")
}

/// The state `fonts` gives a font set none of whose font files is on this
/// machine, and why.
pub fn no_font_file(why: &str) -> String {
    format!("no font file found: {why}")
}

/// What `fonts` says of a font set's missing fonts when the font helper
/// could not say which: why.
pub fn unknown_sources(why: &str) -> String {
    format!("unknown: {why}")
}

/// `check`'s usage error.
pub const CHECK_TAKES: &str =
    "check requires one file or --all, either with --verbose, or --fix alone";

/// `check`'s summary line after the problems it printed: the file or the
/// font sets' directory it checked, `what`, and the count of problems,
/// `n`, never 0.
pub fn problems(what: &str, n: usize) -> String {
    match n {
        1 => format!("{what}: 1 problem."),
        n => format!("{what}: {n} problems."),
    }
}

/// A key of a font set that vtium does not read, `key`, which vtium
/// ignores with its line, as `check` prints it after the line's place,
/// and the key it likely means, `meant`, where one key vtium reads is
/// close in spelling.
pub fn not_a_key(key: &str, meant: Option<&str>) -> String {
    match meant {
        Some(meant) => format!("{key} is not a key vtium reads; did you mean {meant}?"),
        None => {
            format!("{key} is not a key vtium reads. Correct the spelling, or remove the line.")
        }
    }
}

/// `check`'s problem when the console's check of `file` ends with no
/// problem named, as when a signal kills it: how it ended, `status`.
pub fn check_stopped(file: &str, status: &str) -> String {
    format!("{file}: vtium check-config stopped before it named a problem ({status}).")
}

/// Why `check` reads nothing: there is no file `file`.
pub fn no_such_file(file: &str) -> String {
    format!("{file}: no such file")
}

/// Why `set` refuses `key`: vtium takes it only on its command line.
pub fn command_line_only(key: &str) -> String {
    format!("you can set {key} only on vtium's command line, not in vtium.conf")
}

/// Why `set` refuses `key`: it belongs in a look, which `option` of `look
/// set` sets.
pub fn look_only(key: &str, option: &str) -> String {
    format!(
        "You can set {key} only in a [look NAME] section. Use vtium-config look set NAME {option} VALUE."
    )
}

/// Why `get` or `set` refuses `old`: the setting is now called `key`.
pub fn renamed(old: &str, key: &str) -> String {
    format!("The new name of {old} is {key}. Use {key} instead.")
}

/// Why `get` or `set` refuses `key`: there is no such setting.
pub fn no_setting(key: &str) -> String {
    format!(
        "there is no setting named {key:?}. The Settings tab of vtium-config tui and docs/config.md list all settings."
    )
}

/// Why `set` refuses a switch's value.
pub fn on_or_off(key: &str) -> String {
    format!("{key} takes on or off")
}

/// Why `set` refuses a choice's value: the `choices` it takes, separated
/// by commas.
pub fn takes_one_of(key: &str, choices: &str) -> String {
    format!("{key} takes one of {choices}")
}

/// Why `set` refuses a list of folders: each must be `what`.
pub fn each_folder(key: &str, value: &str, what: &str) -> String {
    format!("{key}={value:?}: each folder must be {what}")
}

/// Why `remove-frit` refuses `name`: there is no font set of that name.
pub fn no_font_set_named(name: &str) -> String {
    format!("there is no font set named {name:?}")
}

/// Why `remove-frit` refuses `name`: it is a font set of vtium's catalog,
/// at `held`.
pub fn catalog_not_removed(name: &str, held: impl Display) -> String {
    format!(
        "{name} is a font set of vtium's catalog, {held}. vtium-config does not remove a font set of the catalog"
    )
}

/// `remove-frit`'s usage error.
pub const REMOVE_FRIT_TAKES: &str = "remove-frit takes one font set's name";

/// `remove-frit`'s usage error for an option it does not take.
pub fn remove_frit_no_option(option: &str) -> String {
    format!("remove-frit has no option {option}")
}

/// Why `new-frit --from` reads nothing: `path` is not a regular file.
pub fn not_a_regular_file(path: impl Display) -> String {
    format!("{path} is not a regular file")
}

/// Why `new-frit --from` reads nothing: `path` is larger than `max` bytes.
pub fn larger_than(path: impl Display, max: usize) -> String {
    format!("{path} is larger than {max} bytes")
}

/// `new-frit`'s usage error for an option with no value after it.
pub fn needs_a_value(option: &str) -> String {
    format!("new-frit's {option} needs a value")
}

/// `new-frit`'s usage error for an option it does not take.
pub fn new_frit_no_option(option: &str) -> String {
    format!("new-frit has no option {option}")
}

/// Why `new-frit` refuses `--layer name`: `rule` says what a layer's name
/// may be.
pub fn bad_layer_name(name: &str, rule: &str) -> String {
    format!("{name:?} cannot be a layer's name. {rule}")
}

/// Why `new-frit` refuses a layer it was given twice.
pub fn layer_twice(name: &str) -> String {
    format!("duplicate option --layer {name}")
}

/// Why `new-frit` refuses a layer whose file at `file` does not exist.
pub fn no_layer(name: &str, file: impl Display) -> String {
    format!("there is no layer {name}: {file} does not exist")
}

/// Why `new-frit` refuses two layers of a `role` a font set holds once.
pub fn layer_role_twice(other: &str, name: &str, role: impl Display) -> String {
    format!("{other} and {name} are both {role} layers. A font set holds only one {role} layer")
}

/// Why `new-frit` refuses `name` as a new font set's name.
pub fn bad_new_font_set_name(name: &str) -> String {
    format!(
        "{name:?} cannot be a font set's name. A font set's name has 1 to 64 letters, digits, '.', '_', '+' or '-', and is not the name of a built-in font"
    )
}

/// Why `new-frit --from` refuses a file whose `name=` line, `said`, is not
/// the name `name` it would be installed as.
pub fn names_differ(said: &str, name: &str) -> String {
    format!(
        "the font set says name={said}, but new-frit installs the font set as {name}. Make the two names the same."
    )
}

/// `new-frit --template`'s usage error.
pub const TEMPLATE_TAKES_NOTHING: &str =
    "--template cannot be combined with other arguments to new-frit";

/// Why `new-frit --from` reads nothing: `file` is not UTF-8 text.
pub fn not_utf8_text(file: &str) -> String {
    format!("{file}: not UTF-8 text")
}

/// `new-frit`'s usage error.
pub const NEW_FRIT_TAKES: &str = "new-frit takes FONT... with --name, --cell, --size and --layer, or --from FILE with --name, or --template";

/// Why `fonts --files` and `fonts --install-system` stop: the mount table
/// cannot be read.
pub fn mount_table_unreadable(e: impl Display) -> String {
    format!(
        "vtium-config cannot judge the fonts that it finds, because vtium-config cannot read the mount table: {e}"
    )
}

/// `fonts --install-system`'s usage error.
pub const INSTALL_SYSTEM_TAKES: &str =
    "fonts --install-system takes one FILE and may take --replace";

/// Why `fonts --install-system` installs nothing: the font helper cannot
/// read the file at `path` as a font.
pub fn not_a_font(path: &str, why: &str) -> String {
    format!(
        "{path}: vtium-config cannot install this file as a system font, because the font helper cannot read the file as a font: {why}"
    )
}

/// What `fonts --install-system` says when the same file is installed at
/// `path` already.
pub fn already_installed(path: &str) -> String {
    format!("An identical copy of this font is already installed at {path}. No changes made.")
}

/// The line over the two files when `fonts --install-system` would replace
/// another file of the same name.
pub const DIFFERENT_FILE: &str = "A different file with the same name is already installed.";

/// The installed file's facts, under [`DIFFERENT_FILE`].
pub fn installed_facts(facts: &str) -> String {
    format!("Installed: {facts}")
}

/// The person's file's facts, under [`DIFFERENT_FILE`].
pub fn your_facts(facts: &str) -> String {
    format!("Yours: {facts}")
}

/// The question whether to replace the installed file.
pub const REPLACE_IT: &str = "Replace the installed file with yours?";

/// What `fonts --install-system` says when the installed file is not
/// replaced.
pub const NOT_REPLACED: &str = "Nothing changed. To replace the installed file, answer y at a terminal, or run the command again with --replace.";

/// The line over the command `fonts --install-system` runs to install the
/// file at `source` as `target`.
pub fn runs_this_command(source: &str, target: &str) -> String {
    format!("To install {source} as {target}, vtium-config runs this command:")
}

/// The question whether to run that command.
pub const RUN_IT: &str = "Run this command?";

/// What `fonts --install-system` says when the person answers no: the
/// draft of the install stays at `path`.
pub fn draft_stays(path: &str) -> String {
    format!("No changes made. The draft is still in {path}.")
}
