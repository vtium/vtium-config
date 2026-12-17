//! What the help cards say beside the commands' own words: the cards'
//! headings, the root card's groups, the lines that point at other cards,
//! the topics options and exit-status, and vtium-config(1)'s description.
//! Each command's summary, detail and example, what its arguments and
//! options are, and its related commands are written on its node of the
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
pub const SETS_UP: &str = "vtium-config sets up the fonts and settings of the vtium console. A live trial shows a look on a vtium console, and you have 10 seconds to keep the look.";

/// vtium-config(1)'s second paragraph: what vtium-config does with no
/// command, and how to open the TUI.
pub const NO_COMMAND: &str = "With no command, vtium-config lists its commands. vtium-config COMMAND help shows the help card of a command. To open the full-screen tool, run vtium-config tui.";

/// What the commands change, in vtium-config(1)'s description.
pub const DRAFTS: &str = "The commands from flow to edit, and update, change your draft. Your draft is a copy of vtium.conf in ~/.config/vtium/drafts/NAME.conf. Only install writes /etc/vtium/vtium.conf. activate and deactivate keep their changes beside the draft, in NAME.batch. install writes these changes to /etc/vtium/batch.conf. The font set commands new-frit and remove-frit keep their changes in NAME.frits/, beside the draft. install writes these changes to the font set folder.";

/// Exit status 0, in help exit-status and vtium-config(1): the command did what was asked.
pub const EXIT_DONE: &str = "The command did what you asked.";

/// Exit status 1, in help exit-status and vtium-config(1): the command failed.
pub const EXIT_FAILED: &str = "The command failed. For install, the draft failed vtium check-config. For update, the draft and the installed vtium.conf changed the same lines. For check, FILE has an error, or a warning about something other than missing fonts.";

/// Exit status 2, in help exit-status and vtium-config(1): the command line is wrong.
pub const EXIT_WRONG_LINE: &str = "The command line is wrong.";

/// Exit status 3, in help exit-status and vtium-config(1): install found that the installed vtium.conf changed after the draft was made.
pub const EXIT_CHANGED_SINCE: &str = "Installation skipped. The installed vtium.conf changed after the draft was created. Use update to merge those changes into the draft. Use install --overwrite to replace the installed file, or revert to reset the draft to the installed version.";

/// Exit status 4, in help exit-status and vtium-config(1): sudo refused to run apply.
pub const EXIT_SUDO_REFUSED: &str = "sudo refused to run apply.";

/// Exit status 5, in help exit-status and vtium-config(1): a file could not be read or written.
pub const EXIT_FILE_UNREADABLE: &str = "vtium-config could not read or write a file.";

/// Exit status 6, in help exit-status and vtium-config(1): check found no problem but fonts that a font set needs and the machine lacks.
pub const EXIT_MISSING_FONTS: &str = "The only problem that check found in FILE is missing fonts. A font is missing when a font set needs the font and the font is not installed. A font is also missing when it lacks a character that the font set checks for. vtium check-config exits 6 in the same case.";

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

/// The heading before a card's related commands, which follow it on its
/// line, and before them in each command of vtium-config(1).
pub const SEE_ALSO: &str = "See also:";

/// The root card's heading over the commands that change the draft.
pub const GROUP_YOUR_DRAFT: &str = "Your draft, the copy of vtium.conf that commands change:";

/// The root card's heading over head, rule and look.
pub const GROUP_PARTS: &str = "Display groups, rules and looks:";

/// The root card's heading over draft, history, restore and library.
pub const GROUP_VERSIONS: &str = "Drafts and snapshots:";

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

/// What `vtium-config WORD`, `vtium-config help WORD` and the same under
/// a command say when `word` names no command of `path`, the full path of
/// the deepest command the words reached, as `vtium-config library`.
pub fn not_a_command(word: &str, path: &str) -> String {
    format!("{word} is not a command of {path}.")
}

/// The line under [`not_a_command`]: the commands of `path`, the deepest
/// command the words reached, as `names`, separated by commas.
pub fn commands_of(path: &str, names: &str) -> String {
    format!("The commands of {path} are {names}.")
}

/// The title of help options.
pub const OPTIONS_TITLE: &str = "vtium-config help options";

/// What help options lists, under its title.
pub const OPTIONS_SUMMARY: &str =
    "Each command takes these options before its words, as in vtium-config --configdir DIR flow.";

/// What --help and -h do, in help options.
pub const HELP_OPTION_DOES: &str = "print the help card of the command before it, and exit";

/// What --version does, in help options.
pub const VERSION_DOES: &str = "print the version and exit";

/// The title of help exit-status.
pub const EXIT_STATUS_TITLE: &str = "vtium-config help exit-status";

/// What help exit-status lists, under its title.
pub const EXIT_STATUS_SUMMARY: &str = "The statuses vtium-config exits with, and what each means.";

/// The heading before the keys that do in the TUI what a command does,
/// which follow it on its line, on the command's card and in its part of
/// vtium-config(1).
pub const IN_THE_TUI: &str = "In the TUI:";

/// One key on a card's In the TUI line: the key in brackets as the action
/// bar writes it, its label, and where it acts, as `[Ctrl+S] Save, on any
/// tab`.
pub fn tui_key(key: &str, label: &str, place: &str) -> String {
    format!("[{key}] {label}, {place}")
}

/// An item of the File menu on a card's In the TUI line, by its path, as
/// `File › Show changes`, where `item` is the item's name.
pub fn file_menu_item(item: &str) -> String {
    format!("File › {item}")
}

/// The line under a key's meaning in F1's list and the Help tab, naming
/// the command that does what the key does, where `path` is its full
/// path, as `vtium-config install`.
pub fn on_the_command_line(path: &str) -> String {
    format!("On the command line: {path}")
}

/// Where a key acts that works on every tab, on a card's In the TUI line.
pub const ON_ANY_TAB: &str = "on any tab";

/// Where a key of the Fonts tab acts, on a card's In the TUI line.
pub const ON_THE_FONTS_TAB: &str = "on the Fonts tab";

/// Where a key of the Looks tab acts, on a card's In the TUI line.
pub const ON_THE_LOOKS_TAB: &str = "on the Looks tab";

/// Where a key of the Flow tab acts, on a card's In the TUI line.
pub const ON_THE_FLOW_TAB: &str = "on the Flow tab";

/// Where a key acts on a display or an input device, on a card's In the
/// TUI line: the part's detail, which Enter on the part opens.
pub const IN_A_PART_S_DETAIL: &str = "on a part's Label line on the Flow tab";

/// Where a key acts on a color scheme, a pointer theme or an effect, on a
/// card's In the TUI line.
pub const ON_THE_LOOKS_AND_EFFECTS_TABS: &str = "on the Looks and Effects tabs";

/// Where a key of the Settings tab's sections acts, on a card's In the
/// TUI line.
pub const ON_THE_SETTINGS_TAB: &str = "on the Settings tab";

/// Where a key of a look's card acts, on a card's In the TUI line.
pub const IN_A_LOOK_S_CARD: &str = "in a look's card";

/// Where a key of Show changes acts, on a card's In the TUI line.
pub const IN_SHOW_CHANGES: &str = "in Show changes";

/// Where a key of Save's review acts when the installed vtium.conf
/// changed after the draft was made, on a card's In the TUI line.
pub const IN_SAVE_S_REVIEW_WHEN_CHANGED: &str = "in Save's review when vtium.conf changed on disk";

/// Where a key of File › Open's submenu acts, on a card's In the TUI line.
pub const IN_FILE_OPEN: &str = "in File › Open";

/// Where a key of Manage configurations acts, on a card's In the TUI line.
pub const IN_MANAGE_CONFIGURATIONS: &str = "in File › Open › Manage configurations…";

/// Where a key of File › New…'s sheet acts, on a card's In the TUI line.
pub const IN_FILE_NEW: &str = "in File › New…";

/// Where a key of the sheet of a version from History acts, on a card's
/// In the TUI line.
pub const IN_A_VERSION_FROM_HISTORY: &str = "in a snapshot that File › History lists";
