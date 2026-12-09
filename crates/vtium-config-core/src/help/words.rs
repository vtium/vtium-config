//! What the help cards say beside the commands' own words: the cards'
//! headings, the root card's groups, what each kind of argument is, the
//! lines that point at other cards, the topics options and exit-status,
//! and vtium-config(1)'s description. Each command's summary, detail and
//! example, and what its options mean, are written on its node of the
//! command tree, ADR-1407-commands.tsv and ADR-1407-options.tsv. The Help
//! tab's Commands and vtium-config(1), which tools/man generates, read the
//! same words.
//!
//! References:
//! - ADR-1407 D1, "Where it lives": a command's text lives in its row of
//!   the command table, as a key's lives in the key table.
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// What vtium-config is, the first paragraph of vtium-config(1)'s
/// description.
pub const SETS_UP: &str = "Sets up the vtium console's fonts and settings, and can use a look on a vtium console, with 10 seconds to keep it.";

/// vtium-config(1)'s second paragraph: what vtium-config does with no
/// command, and how to open the TUI.
pub const NO_COMMAND: &str = "With no command, vtium-config lists its commands, and vtium-config COMMAND help shows a command's help card. To open the full-screen tool, run vtium-config tui.";

/// What the commands change, in vtium-config(1)'s description.
pub const DRAFTS: &str = "The commands from flow to edit, and update, change your draft, a copy of vtium.conf in ~/.config/vtium/drafts/NAME.conf; only install writes /etc/vtium/vtium.conf. activate and deactivate keep their changes beside the draft, in NAME.batch, and install writes them to /etc/vtium/batch.conf. The font set commands (new-frit, remove-frit) keep their changes beside the draft too, in NAME.frits/, and install writes them to the font sets' directory.";

/// Exit status 0, in help exit-status and vtium-config(1): the command did what was asked.
pub const EXIT_DONE: &str = "The command did what you asked.";

/// Exit status 1, in help exit-status and vtium-config(1): the command failed.
pub const EXIT_FAILED: &str = "The command failed. For install, the draft failed vtium check-config. For update, the draft and the installed vtium.conf changed the same lines. For check, FILE has an error, or a warning about something other than missing fonts.";

/// Exit status 2, in help exit-status and vtium-config(1): the command line is wrong.
pub const EXIT_WRONG_LINE: &str = "The command line is wrong.";

/// Exit status 3, in help exit-status and vtium-config(1): install found that the installed vtium.conf changed after the draft was made.
pub const EXIT_CHANGED_SINCE: &str = "install did not install the draft, because the installed vtium.conf changed after the draft was made. update brings that change into the draft, install --overwrite installs the draft over it, and revert starts the draft again from the installed file.";

/// Exit status 4, in help exit-status and vtium-config(1): sudo refused to run apply.
pub const EXIT_SUDO_REFUSED: &str = "sudo refused to run apply.";

/// Exit status 5, in help exit-status and vtium-config(1): a file could not be read or written.
pub const EXIT_FILE_UNREADABLE: &str = "A file could not be read or written.";

/// Exit status 6, in help exit-status and vtium-config(1): check found no problem but fonts that a font set needs and the machine lacks.
pub const EXIT_MISSING_FONTS: &str = "check found no problem in FILE but fonts that a font set needs and this machine lacks: a font that is not installed, or one that lacks a character the set checks for. vtium check-config exits 6 in the same case.";

/// The heading over a card's usage lines, which follow it on its line.
pub const USAGE: &str = "Usage:";

/// The heading over the commands of a node with children, on its card.
pub const COMMANDS: &str = "Commands:";

/// The heading over the arguments of a command, on its card.
pub const ARGUMENTS: &str = "Arguments:";

/// The heading over the options of a command, on its card and in help
/// options.
pub const OPTIONS: &str = "Options:";

/// The heading before a card's example, which follows it on its line.
pub const EXAMPLE: &str = "Example:";

/// The root card's heading over the commands that change the draft.
pub const GROUP_YOUR_DRAFT: &str = "Your draft, the copy of vtium.conf that commands change:";

/// The root card's heading over head, rule and look.
pub const GROUP_PARTS: &str = "Heads, rules and looks:";

/// The root card's heading over draft, history, restore and library.
pub const GROUP_VERSIONS: &str = "Drafts and earlier versions:";

/// The root card's heading over the commands for fonts and the active
/// resources.
pub const GROUP_RESOURCES: &str = "Fonts and resources:";

/// The root card's heading over tui and report.
pub const GROUP_MORE: &str = "More:";

/// The last line but one of a card of a node with commands, where `path`
/// is the node's full path, as `vtium-config library`.
pub fn more_cards(path: &str) -> String {
    format!("{path} COMMAND help shows a command's help card.")
}

/// The root card's last line: the topics that are not commands.
pub const THE_REST: &str =
    "vtium-config help options, help exit-status and help about show the rest.";

/// The line that ends a usage error, where `path` is the full path of the
/// deepest command the words reached, as `vtium-config library take`.
pub fn try_card(path: &str) -> String {
    format!("Try {path} help.")
}

/// What `vtium-config help WORDS` says when `words` name no command.
pub fn no_command(words: &str) -> String {
    format!("no command {words}")
}

/// The line under [`no_command`]: the commands of `path`, the deepest
/// command the words reached, as `names`, separated by commas.
pub fn commands_of(path: &str, names: &str) -> String {
    format!("The commands of {path} are {names}.")
}

/// The title of help options.
pub const OPTIONS_TITLE: &str = "vtium-config help options";

/// What help options lists, under its title.
pub const OPTIONS_SUMMARY: &str =
    "The options every command takes before its words, as vtium-config --configdir DIR flow.";

/// What --help and -h do, in help options.
pub const HELP_OPTION_DOES: &str = "print the help card of the command before it, and exit";

/// What --version does, in help options.
pub const VERSION_DOES: &str = "print the version and exit";

/// The title of help exit-status.
pub const EXIT_STATUS_TITLE: &str = "vtium-config help exit-status";

/// What help exit-status lists, under its title.
pub const EXIT_STATUS_SUMMARY: &str = "The statuses vtium-config exits with, and what each means.";

/// What an argument that names a setting is, on a card's Arguments list.
pub const KIND_KEY: &str = "a setting's name, as vtium.conf writes it";

/// What an argument that gives a setting's value is.
pub const KIND_VALUE: &str = "the setting's new value";

/// What an argument that is a whole rule is.
pub const KIND_RULE_TEXT: &str = "a rule, written as a line of vtium.conf's [rules] section";

/// What an argument that names a rule of the draft is.
pub const KIND_RULE: &str = "a rule's number in the draft, as vtium-config flow shows it";

/// What an argument that gives a new name is.
pub const KIND_NEW_NAME: &str = "the name to give it";

/// What an argument that names a head of the draft is.
pub const KIND_HEAD: &str = "a head's name in the draft";

/// What an argument that names a look of the draft is.
pub const KIND_LOOK: &str = "a look's name in the draft";

/// What an argument that names a draft is.
pub const KIND_DRAFT: &str = "a draft's name, as vtium-config draft list shows it";

/// What an argument that names an earlier vtium.conf is.
pub const KIND_HISTORY: &str = "an earlier file's number, as vtium-config history shows it";

/// What an argument that names a look in the library is.
pub const KIND_LIBRARY_LOOK: &str = "the look's name, as vtium-config library list shows it";

/// What an argument that names a head in the library is.
pub const KIND_LIBRARY_HEAD: &str = "the head's name, as vtium-config library list shows it";

/// What an argument that names a rule in the library is.
pub const KIND_LIBRARY_RULE: &str = "the rule's number, as vtium-config library list shows it";

/// What an argument that names a file is.
pub const KIND_FILE: &str = "a file, or what the text below says it may be";

/// What an argument that names a folder is.
pub const KIND_DIR: &str = "a folder's path";

/// What an argument that names a font set is.
pub const KIND_FRIT: &str = "a font set's or built-in font's name, as vtium-config fonts lists it";
