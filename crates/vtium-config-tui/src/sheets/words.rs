//! What the sheets over a tab say on screen: F1's sheet with a message in
//! full and the keys of a screen, Ctrl+F's Find, the Problems screen, File
//! › New…, Manage configurations…, and the message lines after a
//! configuration opens or is made.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - crates/AGENTS.md, "Strings on screen", rules 7 and 8: one line where
//!   a paragraph was, and every key named for pressing in brackets.

/// The title of F1's sheet that holds the rest of a message.
pub const MESSAGE: &str = "The message in full";

/// The title of F1's sheet that lists every key of the screen called
/// `screen`.
pub fn keys_of(screen: &str) -> String {
    format!("Keys of {screen}")
}

/// Find's count row with nothing typed: what Find searches, `among` the
/// tabs' names as a list.
pub fn find_searches(among: &str) -> String {
    format!("Find searches the names in {among}.")
}

/// Find's count row when nothing matches what is typed.
pub fn found_nothing(among: &str) -> String {
    format!("Nothing found in {among}.")
}

/// Find's count row: how many names match what is typed.
pub fn found(n: usize, among: &str) -> String {
    format!("{n} found in {among}")
}

/// The tabs' names as Find's count row lists them: `Fonts`, `Fonts and
/// Looks`, or `Fonts, Looks and Flow`.
pub fn among(names: &[&str]) -> String {
    match names {
        [] => "no tab".to_owned(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => {
            let rest = rest.join(", ");
            format!("{rest} and {last}")
        }
    }
}

/// The title of the sheet of Manage configurations….
pub const MANAGE_TITLE: &str = "Manage configurations";

/// A configuration's state on the Manage sheet, with `n` changes not
/// saved.
pub fn not_saved(n: usize) -> String {
    format!("● {n} not saved")
}

/// The mark on the Manage sheet beside the configuration that is open.
pub const OPEN_NOW: &str = "open now";

/// The line under the Manage sheet's list: where the configurations
/// live, and which file holds what is saved.
pub const WHERE: &str =
    "The configurations are in ~/.config/vtium/drafts. /etc/vtium/vtium.conf holds the saved one.";

/// Why the name typed on File › New… or for a rename on the Manage sheet
/// cannot be a configuration's name.
pub const BAD_NAME: &str = "A name has 1 to 64 letters, digits, '.', '_', '+' or '-'. A name cannot start with '.' or '-'.";

/// The Manage sheet's line after a rename.
pub fn renamed(from: &str, to: &str) -> String {
    format!("Renamed {from} to {to}.")
}

/// The Manage sheet's line after a delete.
pub fn deleted(name: &str) -> String {
    format!("Deleted {name}. /etc/vtium/vtium.conf is untouched.")
}

/// Delete's one question on the Manage sheet, naming what is lost with
/// `count` changes not saved, and what stays, in one line at 80 columns
/// for a short name.
pub fn delete(name: &str, count: usize) -> String {
    match count {
        0 => format!("Delete {name} with its text and font sets? /etc does not change."),
        1 => format!(
            "Delete {name} with its font sets and 1 change not saved? /etc does not change."
        ),
        n => format!(
            "Delete {name} with its font sets and {n} changes not saved? /etc does not change."
        ),
    }
}

/// The title of the sheet of File › New….
pub const NEW_TITLE: &str = "New configuration";

/// File › New…'s line on what the open configuration `open`, with `n`
/// changes not saved, keeps.
pub fn new_keeps(open: &str, n: usize) -> String {
    match n {
        0 => format!("Reopen {open} from File › Open."),
        1 => format!("Reopen {open} with 1 unsaved change from File › Open."),
        n => format!("Reopen {open} with {n} unsaved changes from File › Open."),
    }
}

/// File › New…'s name field: the name typed, then the cursor.
pub fn name_field(name: &str, cursor: &str) -> String {
    format!("Name    {name}{cursor}")
}

/// File › New…'s first choice of where to start, after its label.
pub fn start_field(saved: &str) -> String {
    format!("Start   {saved}")
}

/// File › New…'s choice to start from the installed file.
pub const FROM_SAVED: &str = "from the installed configuration in /etc/vtium/vtium.conf";

/// Beside that choice, greyed, when nothing is installed.
pub const NOTHING_SAVED: &str = "nothing is saved yet";

/// File › New…'s choice to start from vtium's defaults.
pub const FROM_DEFAULTS: &str =
    "from vtium's defaults, with all settings reset and one look named default";

/// Why File › New… cannot make a configuration with the name typed.
pub fn taken(name: &str) -> String {
    format!("A configuration named {name} already exists.")
}

/// The message line when File › Open names a configuration that does not
/// exist.
pub fn no_such(name: &str) -> String {
    format!("There is no configuration named {name}.")
}

/// The message line after a configuration opens: `name` is open, and
/// `was`, the one open before, keeps its `kept` changes.
pub fn opened(name: &str, was: &str, kept: usize) -> String {
    match kept {
        0 => format!("Opened {name}. Reopen {was} from File › Open."),
        1 => format!("Opened {name}. {was} still has 1 unsaved change."),
        n => format!("Opened {name}. {was} still has {n} unsaved changes."),
    }
}

/// The message line after File › New… made a configuration: `name` is
/// open, and `was`, the one open before, keeps its `kept` changes.
pub fn made(name: &str, was: &str, kept: usize) -> String {
    match kept {
        0 => format!("Created {name}. Reopen {was} from File › Open."),
        1 => format!("Created {name}. {was} still has 1 unsaved change."),
        n => format!("Created {name}. {was} still has {n} unsaved changes."),
    }
}

/// The Problems screen's summary when the check found nothing.
pub const NO_PROBLEMS: &str = "No problems found.";

/// The Problems screen's summary before the check has run on the
/// configuration as it is now.
pub const NOT_CHECKED: &str =
    "No results yet. The configuration has changed since the last check.";

/// The Problems screen's heading over the problems that stop Save.
pub const STOP_HEADING: &str = "Fix these before you save";

/// The Problems screen's heading over the warnings.
pub const WARN_HEADING: &str = "Warnings";

/// The Problems screen's line on the order of its list.
pub const ORDER: &str =
    "Problems that stop Save come first, then warnings. Each group follows the order of the tabs.";

/// The key at the end of each problem's first line on the Problems
/// screen.
pub const FIX_BUTTON: &str = "[f] Fix";

/// The start of the Problems screen's summary, for `n` problems that are
/// all warnings. What `[f]` does follows it.
pub fn warnings(n: usize) -> String {
    match n {
        1 => "1 warning, and Save still works.".to_owned(),
        n => format!("{n} warnings, and Save still works."),
    }
}

/// The start of the Problems screen's summary, for `n` problems, `s` of
/// which stop Save. What `[f]` does follows it.
pub fn stopping(n: usize, s: usize) -> String {
    match (n, s) {
        (1, _) => "1 problem stops Save.".to_owned(),
        (n, s) if s == n => format!("{n} problems stop Save."),
        (n, 1) => format!("{n} problems, and 1 stops Save."),
        (n, s) => format!("{n} problems, and {s} stop Save."),
    }
}

/// The end of the Problems screen's summary, with one problem, whose fix
/// makes the change.
pub const F_FIXES_IT: &str = "[f] fixes the problem.";

/// The end of the Problems screen's summary, with one problem, whose fix
/// only goes to its place, since vtium-config cannot resolve it itself.
pub const F_GOES_TO_IT: &str = "[f] goes to the problem.";

/// The end of the Problems screen's summary, with several problems, when
/// the highlighted one's fix makes the change.
pub const F_FIXES_HIGHLIGHTED: &str = "[f] fixes the highlighted problem.";

/// The end of the Problems screen's summary, with several problems, when
/// the highlighted one's fix only goes to its place.
pub const F_GOES_TO_HIGHLIGHTED: &str = "[f] goes to the highlighted problem.";

/// A problem's place on the Problems screen and in Save's review, when
/// the check finds the same problem in `n` more places.
pub fn and_more(place: &str, n: usize) -> String {
    format!("{place} and {n} more")
}

/// Where a problem is on the Problems screen: line `n` of vtium.conf.
pub fn conf_line(n: usize) -> String {
    format!("vtium.conf line {n}")
}

/// Where a problem is on the Problems screen: line `n` of the file
/// `file`.
pub fn file_line(file: &str, n: usize) -> String {
    format!("{file} line {n}")
}

/// A problem on the Problems screen: a font that fails the trust rule,
/// which Activate needed fonts leaves.
pub fn fails_trust(name: &str) -> String {
    format!("You cannot activate {name}. The font fails the trust rule.")
}

/// What resolves a font that fails the trust rule, after `check`, the
/// check it failed.
pub fn fails_trust_advice(check: &str) -> String {
    format!(
        "{check} To fix the problem, give the file and each folder above it to root. Remove write access for all other users."
    )
}

/// A problem on the Problems screen: a font in the person's own folders,
/// which vtium takes only once it is installed as a system font.
pub fn own_font(name: &str) -> String {
    format!("vtium cannot use {name} yet. The font is in your own fonts folder.")
}

/// What resolves a font in the person's own folders, after `check`, what
/// the check says of it.
pub fn own_font_advice(check: &str) -> String {
    format!(
        "{check} To fix the problem, install the font as a system font. [f] goes to the font, and [Enter] there installs it."
    )
}

/// What resolves the `n` fonts the configuration uses that are not
/// active.
pub fn inactive_advice(n: usize) -> String {
    match n {
        1 => "To fix the problem, activate the font. [f] runs Activate needed fonts.".to_owned(),
        _ => "To fix the problem, activate the fonts. [f] runs Activate needed fonts.".to_owned(),
    }
}
