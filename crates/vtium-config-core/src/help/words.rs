//! What `vtium-config --help` says beside the commands' own words: the
//! usage's paragraphs, how each form of a command is written, what the
//! three forms that are neither a command nor one option do, and the exit
//! statuses. Each command's summary, detail and example, and what its
//! options mean, are written on its node of the command tree,
//! ADR-1407-commands.tsv and ADR-1407-options.tsv. The Help tab's Commands
//! and vtium-config(1), which tools/man generates, read the same words.
//!
//! References:
//! - ADR-1407 D1, "Where it lives": a command's text lives in its row of
//!   the command table, as a key's lives in the key table.
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// What vtium-config is, the usage's first paragraph and the first of
/// vtium-config(1)'s description.
pub const SETS_UP: &str = "Sets up the vtium console's fonts and settings, and can use a look on a vtium console, with 10 seconds to keep it.";

/// The usage's second paragraph and vtium-config(1)'s: what vtium-config
/// does with no command, and how to open the TUI.
pub const NO_COMMAND: &str = "With no command, vtium-config prints its usage. To open the full-screen tool, run vtium-config tui.";

/// What the commands change, after the list of commands in the usage and
/// in vtium-config(1)'s description.
pub const DRAFTS: &str = "The commands from flow to edit, and update, change your draft, a copy of vtium.conf in ~/.config/vtium/drafts/NAME.conf; only install writes /etc/vtium/vtium.conf. activate and deactivate keep their changes beside the draft, in NAME.batch, and install writes them to /etc/vtium/batch.conf. The font set commands (new-frit, remove-frit) keep their changes beside the draft too, in NAME.frits/, and install writes them to the font sets' directory.";

/// The line of the usage after the list of commands, which names `--help
/// COMMAND` and leads to the `about` topic.
pub const ONE_COMMAND: &str = "Help on one command: vtium-config --help COMMAND. Also:";

/// What `--help about` prints, beside the topic's name in the usage.
pub const ABOUT_DOES: &str = "vtium-config's name, version and logo";

/// The heading over the exit statuses in the usage.
pub const EXIT_STATUS_HEADING: &str = "Exit status:";

/// Exit status 0, in the usage and vtium-config(1): the command did what was asked.
pub const EXIT_DONE: &str = "The command did what you asked.";

/// Exit status 1, in the usage and vtium-config(1): the command failed.
pub const EXIT_FAILED: &str = "The command failed. For install, the draft failed vtium check-config. For update, the draft and the installed vtium.conf changed the same lines. For check, FILE has an error, or a warning about something other than missing fonts.";

/// Exit status 2, in the usage and vtium-config(1): the command line is wrong.
pub const EXIT_WRONG_LINE: &str = "The command line is wrong.";

/// Exit status 3, in the usage and vtium-config(1): install found that the installed vtium.conf changed after the draft was made.
pub const EXIT_CHANGED_SINCE: &str = "install did not install the draft, because the installed vtium.conf changed after the draft was made. update brings that change into the draft, install --overwrite installs the draft over it, and revert starts the draft again from the installed file.";

/// Exit status 4, in the usage and vtium-config(1): sudo refused to run apply.
pub const EXIT_SUDO_REFUSED: &str = "sudo refused to run apply.";

/// Exit status 5, in the usage and vtium-config(1): a file could not be read or written.
pub const EXIT_FILE_UNREADABLE: &str = "A file could not be read or written.";

/// Exit status 6, in the usage and vtium-config(1): check found no problem but fonts that a font set needs and the machine lacks.
pub const EXIT_MISSING_FONTS: &str = "check found no problem in FILE but fonts that a font set needs and this machine lacks: a font that is not installed, or one that lacks a character the set checks for. vtium check-config exits 6 in the same case.";

/// What `--help TOPIC` says of a topic it has no help on.
pub fn no_help(name: &str) -> String {
    format!("no help on {name}")
}

/// The line under [`no_help`] that lists the topics `--help` takes,
/// separated by commas.
pub fn topics(names: &str) -> String {
    format!("Topics: {names}")
}

/// A form of a command as `--help COMMAND` prints it under Usage.
pub fn command_form(form: &str) -> String {
    format!("vtium-config {form}")
}

/// The usage's first line: how vtium-config's command line is written.
pub fn usage(synopsis: &str) -> String {
    format!("Usage: {synopsis}")
}

// flow
/// How `flow` is written, in the usage `--help` prints, `--help flow`,
/// the Help tab's Commands and vtium-config(1).
pub const FLOW_FORM: &str = "flow [--json]";

// diff
/// How `diff` is written, in the usage `--help` prints, `--help diff`,
/// the Help tab's Commands and vtium-config(1).
pub const DIFF_FORM: &str = "diff";

// install
/// How `install` is written, in the usage `--help` prints, `--help install`,
/// the Help tab's Commands and vtium-config(1).
pub const INSTALL_FORM: &str = "install [--force] [--overwrite]";

// update
/// How `update` is written, in the usage `--help` prints, `--help update`,
/// the Help tab's Commands and vtium-config(1).
pub const UPDATE_FORM: &str = "update [--dry-run]";

// get
/// How `get` is written, in the usage `--help` prints, `--help get`,
/// the Help tab's Commands and vtium-config(1).
pub const GET_FORM: &str = "get KEY";

// set
/// How `set KEY VALUE` is written, in the usage `--help` prints, `--help set`,
/// the Help tab's Commands and vtium-config(1).
pub const SET_FORM: &str = "set KEY VALUE";

/// How `set --unset` is written, in the usage `--help` prints, `--help set`,
/// the Help tab's Commands and vtium-config(1).
pub const SET_UNSET_FORM: &str = "set --unset KEY";

// revert
/// How `revert` is written, in the usage `--help` prints, `--help revert`,
/// the Help tab's Commands and vtium-config(1).
pub const REVERT_FORM: &str = "revert [--dry-run]";

// new
/// How `new` is written, in the usage `--help` prints, `--help new`,
/// the Help tab's Commands and vtium-config(1).
pub const NEW_FORM: &str = "new [--dry-run]";

// rule
/// How `rule add` is written, in the usage `--help` prints, `--help rule`,
/// the Help tab's Commands and vtium-config(1).
pub const RULE_ADD_FORM: &str = "rule add [--before N] 'KIND MATCH -> TARGET'";

/// How `rule set` with a whole rule is written, in the usage `--help` prints, `--help rule`,
/// the Help tab's Commands and vtium-config(1).
pub const RULE_SET_FORM: &str = "rule set N 'KIND MATCH -> TARGET'";

/// How `rule set` with `--selector` or `--target` is written, in the usage `--help` prints, `--help rule`,
/// the Help tab's Commands and vtium-config(1).
pub const RULE_SET_PARTS_FORM: &str = "rule set N [--selector S] [--target T]";

/// What `rule set` with `--selector` or `--target` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const RULE_SET_PARTS_DOES: &str = "change what rule N matches or where it sends";

/// How `rule move` is written, in the usage `--help` prints, `--help rule`,
/// the Help tab's Commands and vtium-config(1).
pub const RULE_MOVE_FORM: &str = "rule move N --before M | --last";

/// How `rule rm` is written, in the usage `--help` prints, `--help rule`,
/// the Help tab's Commands and vtium-config(1).
pub const RULE_RM_FORM: &str = "rule rm N";

// head
/// How `head add` is written, in the usage `--help` prints, `--help head`,
/// the Help tab's Commands and vtium-config(1).
pub const HEAD_ADD_FORM: &str = "head add NAME [--look L]";

/// How `head set` is written, in the usage `--help` prints, `--help head`,
/// the Help tab's Commands and vtium-config(1).
pub const HEAD_SET_FORM: &str = "head set NAME [--name NEW] [--look L] [--consoles N] [--login CMD] [--when-display-lost V] [--isolated yes|no] [--switch-on-enter yes|no]";

/// How `head rm` is written, in the usage `--help` prints, `--help head`,
/// the Help tab's Commands and vtium-config(1).
pub const HEAD_RM_FORM: &str = "head rm NAME";

/// How `head active` is written, in the usage `--help` prints, `--help head`,
/// the Help tab's Commands and vtium-config(1).
pub const HEAD_ACTIVE_FORM: &str = "head active NAME";

// look
/// How `look add` is written, in the usage `--help` prints, `--help look`,
/// the Help tab's Commands and vtium-config(1).
pub const LOOK_ADD_FORM: &str = "look add NAME [--frit F] [--size PT] [--cell WxH]";

/// How `look set` is written, in the usage `--help` prints, `--help look`,
/// the Help tab's Commands and vtium-config(1).
pub const LOOK_SET_FORM: &str = "look set NAME [--name NEW] [--frit F] [--size PT] [--cell WxH] [--engine E] [--hinting H] [--line-spacing PCT] [--ligatures L] [--display-depth D] [--display-dpi DPI] [--login-image FILE] [--login-image-fit FIT] [--login-image-rows N] [--login-image-position P] [--login-image-scale PCT] [--palette NAME] [--pointer-theme PATH] [--smooth-scroll S] [--partial-row P] [--vtlook NAME]";

/// How `look rm` is written, in the usage `--help` prints, `--help look`,
/// the Help tab's Commands and vtium-config(1).
pub const LOOK_RM_FORM: &str = "look rm NAME [--force]";

// draft
/// How `draft list` is written, in the usage `--help` prints, `--help draft`,
/// the Help tab's Commands and vtium-config(1).
pub const DRAFT_LIST_FORM: &str = "draft list";

/// How `draft new` is written, in the usage `--help` prints, `--help draft`,
/// the Help tab's Commands and vtium-config(1).
pub const DRAFT_NEW_FORM: &str = "draft new [NAME] [--from installed|empty|DRAFT]";

/// How `draft switch` is written, in the usage `--help` prints, `--help draft`,
/// the Help tab's Commands and vtium-config(1).
pub const DRAFT_SWITCH_FORM: &str = "draft switch NAME";

/// How `draft rename` is written, in the usage `--help` prints, `--help draft`,
/// the Help tab's Commands and vtium-config(1).
pub const DRAFT_RENAME_FORM: &str = "draft rename NAME NEW";

/// How `draft rm` is written, in the usage `--help` prints, `--help draft`,
/// the Help tab's Commands and vtium-config(1).
pub const DRAFT_RM_FORM: &str = "draft rm [NAME]";

// history
/// How `history` is written, in the usage `--help` prints, `--help history`,
/// the Help tab's Commands and vtium-config(1).
pub const HISTORY_FORM: &str = "history";

// restore
/// How `restore` is written, in the usage `--help` prints, `--help restore`,
/// the Help tab's Commands and vtium-config(1).
pub const RESTORE_FORM: &str = "restore [N] [--apply] [--dry-run]";

/// How `restore --default` is written, in the usage `--help` prints,
/// `--help restore`, the Help tab's Commands and vtium-config(1).
pub const RESTORE_DEFAULT_FORM: &str = "restore --default [--yes] [--dry-run]";

// library
/// How `library list` is written, in the usage `--help` prints, `--help library`,
/// the Help tab's Commands and vtium-config(1).
pub const LIBRARY_LIST_FORM: &str = "library list";

/// How `library add` is written, in the usage `--help` prints, `--help library`,
/// the Help tab's Commands and vtium-config(1).
pub const LIBRARY_ADD_FORM: &str = "library add look|head NAME";

/// How `library take` is written, in the usage `--help` prints, `--help library`,
/// the Help tab's Commands and vtium-config(1).
pub const LIBRARY_TAKE_FORM: &str = "library take look|head NAME";

/// How `library rm` is written, in the usage `--help` prints, `--help library`,
/// the Help tab's Commands and vtium-config(1).
pub const LIBRARY_RM_FORM: &str = "library rm look|head|rule NAME";

// edit
/// How `edit` is written, in the usage `--help` prints, `--help edit`,
/// the Help tab's Commands and vtium-config(1).
pub const EDIT_FORM: &str = "edit [--install]";

// fonts
/// How `fonts` alone is written, in the usage `--help` prints, `--help fonts`,
/// the Help tab's Commands and vtium-config(1).
pub const FONTS_FORM: &str = "fonts";

/// How `fonts --files` is written, in the usage `--help` prints, `--help fonts`,
/// the Help tab's Commands and vtium-config(1).
pub const FONTS_FILES_FORM: &str = "fonts --files";

/// How `fonts --install-system` is written, in the usage `--help` prints, `--help fonts`,
/// the Help tab's Commands and vtium-config(1).
pub const FONTS_INSTALL_SYSTEM_FORM: &str = "fonts --install-system FILE [--replace]";

// check
/// How `check` is written, in the usage `--help` prints, `--help check`,
/// the Help tab's Commands and vtium-config(1).
pub const CHECK_FORM: &str = "check FILE";

// new-frit
/// How `new-frit FONT...` is written, in the usage `--help` prints, `--help new-frit`,
/// the Help tab's Commands and vtium-config(1).
pub const NEW_FRIT_FORM: &str =
    "new-frit FONT... [--name NAME] [--cell WxH] [--size POINTS] [--layer NAME]...";

/// How `new-frit --from` is written, in the usage `--help` prints, `--help new-frit`,
/// the Help tab's Commands and vtium-config(1).
pub const NEW_FRIT_FROM_FORM: &str = "new-frit --from FILE [--name NAME]";

/// How `new-frit --template` is written, in the usage `--help` prints, `--help new-frit`,
/// the Help tab's Commands and vtium-config(1).
pub const NEW_FRIT_TEMPLATE_FORM: &str = "new-frit --template";

/// How `new-frit` with no argument is written, in the usage `--help` prints, `--help new-frit`,
/// the Help tab's Commands and vtium-config(1).
pub const NEW_FRIT_ASK_FORM: &str = "new-frit";

/// What `new-frit` with no argument does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const NEW_FRIT_ASK_DOES: &str = "open the full-screen tool at its new font set page";

// tui
/// How `tui` alone is written, in the usage `--help` prints, `--help tui`,
/// the Help tab's Commands and vtium-config(1).
pub const TUI_FORM: &str = "tui";

/// How `tui --macro FILE` is written, in the usage `--help` prints, `--help tui`,
/// the Help tab's Commands and vtium-config(1).
pub const TUI_MACRO_FORM: &str = "tui --macro FILE [--macro-debug DIR]";

/// How `tui --macro -` is written, in the usage `--help` prints, `--help tui`,
/// the Help tab's Commands and vtium-config(1).
pub const TUI_MACRO_INPUT_FORM: &str = "tui --macro -";

/// What `tui --macro -` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const TUI_MACRO_INPUT_DOES: &str =
    "play the steps that arrive on standard input, each as it comes";

/// How `tui --macro FILE --live` is written, in the usage `--help` prints, `--help tui`,
/// the Help tab's Commands and vtium-config(1).
pub const TUI_MACRO_LIVE_FORM: &str = "tui --macro FILE --live";

// remove-frit
/// How `remove-frit` is written, in the usage `--help` prints, `--help remove-frit`,
/// the Help tab's Commands and vtium-config(1).
pub const REMOVE_FRIT_FORM: &str = "remove-frit NAME";

// activate
/// How `activate PATH...` is written, in the usage `--help` prints, `--help activate`,
/// the Help tab's Commands and vtium-config(1).
pub const ACTIVATE_FORM: &str = "activate PATH... [--dry-run] [--install]";

/// How `activate --needed` is written, in the usage `--help` prints, `--help activate`,
/// the Help tab's Commands and vtium-config(1).
pub const ACTIVATE_NEEDED_FORM: &str = "activate --needed [--dry-run] [--install]";

// deactivate
/// How `deactivate` is written, in the usage `--help` prints, `--help deactivate`,
/// the Help tab's Commands and vtium-config(1).
pub const DEACTIVATE_FORM: &str = "deactivate PATH... [--dry-run] [--install]";

// active
/// How `active` is written, in the usage `--help` prints, `--help active`,
/// the Help tab's Commands and vtium-config(1).
pub const ACTIVE_FORM: &str = "active";

// preview
/// How `preview` is written, in the usage `--help` prints, `--help preview`,
/// the Help tab's Commands and vtium-config(1).
pub const PREVIEW_FORM: &str = "preview FONT... [--size POINTS]";

// use-frit
/// How `use-frit` is written, in the usage `--help` prints, `--help use-frit`,
/// the Help tab's Commands and vtium-config(1).
pub const USE_FRIT_FORM: &str = "use-frit NAME";

// apply
/// How `apply` is written, in the usage `--help` prints, `--help apply`,
/// the Help tab's Commands and vtium-config(1).
pub const APPLY_FORM: &str = "apply DIR";

// activate-shipped
/// How `activate-shipped` is written, in the usage `--help` prints,
/// `--help activate-shipped`, the Help tab's Commands and vtium-config(1).
pub const ACTIVATE_SHIPPED_FORM: &str = "activate-shipped";

// report
/// How `report` is written, in the usage `--help` prints, `--help report`,
/// the Help tab's Commands and vtium-config(1).
pub const REPORT_FORM: &str = "report [--save[=PATH]] [--lines N] [--previous-boot]";
