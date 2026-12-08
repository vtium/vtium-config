//! What `vtium-config --help` says: the usage it prints, the help
//! `--help COMMAND` prints for each command, and the exit statuses. The
//! Help tab's Commands and vtium-config(1), which tools/man generates,
//! read the same words.
//!
//! References:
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

/// What `flow` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const FLOW_DOES: &str = "show how the draft connects displays and input devices";

/// What `flow` does, its arguments and its options, in whole sentences:
/// the body of `--help flow` and of its part of vtium-config(1).
pub const FLOW_DETAIL: &str = "Shows how the current draft connects the connected displays and input devices: the displays, the display rules, the heads, the looks, the input rules and the input devices. Each device appears under the first rule that matches it. Under each connected device, flow lists the match keys a rule can name the device by, one to a line and the strongest first, and rule add takes each key as flow prints it. The first line names the draft, says how it differs from the installed vtium.conf, and counts the problems vtium check-config finds. With --json it prints one JSON object whose version field is 1. It exits 0 whenever it prints, whatever problems it lists.";

/// The example `--help flow` and vtium-config(1) give of `flow`.
pub const FLOW_EXAMPLE: &str = "vtium-config flow --json";

// diff
/// How `diff` is written, in the usage `--help` prints, `--help diff`,
/// the Help tab's Commands and vtium-config(1).
pub const DIFF_FORM: &str = "diff";

/// What `diff` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const DIFF_DOES: &str = "show how the draft differs from the installed vtium.conf";

/// What `diff` does, its arguments and its options, in whole sentences:
/// the body of `--help diff` and of its part of vtium-config(1).
pub const DIFF_DETAIL: &str = "Shows each line the current draft changes from the installed /etc/vtium/vtium.conf, with its line number in the draft. When the draft changes the active resources, diff then shows each line that installing the draft changes in /etc/vtium/batch.conf. It changes nothing.";

/// The example `--help diff` and vtium-config(1) give of `diff`.
pub const DIFF_EXAMPLE: &str = "vtium-config diff";

// install
/// How `install` is written, in the usage `--help` prints, `--help install`,
/// the Help tab's Commands and vtium-config(1).
pub const INSTALL_FORM: &str = "install [--force] [--overwrite]";

/// What `install` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const INSTALL_DOES: &str = "check the draft and install it as /etc/vtium/vtium.conf";

/// What `install` does, its arguments and its options, in whole sentences:
/// the body of `--help install` and of its part of vtium-config(1).
pub const INSTALL_DETAIL: &str = "Checks the current draft with vtium check-config, then installs it with sudo vtium-config apply DIR, which asks for your password (as root, it installs without sudo). It does not install a draft that fails the check (exit 1), or a draft made before the installed file last changed (exit 3). A missing installed file has not changed, because installing the draft overwrites nothing. --overwrite installs a draft made before the installed file last changed, over that change; vtium-config keeps the file it replaces, as it keeps every file an install replaces. update brings that change into the draft instead. When the check exits 6, because its only warnings are about fonts that a font set needs and this machine lacks, install shows the warnings and installs the draft anyway. It exits 4 when sudo refuses. A draft whose only problem is that it has no complete path, so that no connected keyboard can type into a terminal on a connected display, is the one exception. At a terminal, install asks before it installs that draft. --force installs it without asking. Without a terminal and without --force, install refuses it (exit 1). vtium-config keeps the file it replaces, so restore can bring it back. After it installs /etc/vtium/vtium.conf, install asks each running vtium to reload it, and says what each one applied now and what waits for the next session or a restart. The sessions keep running. install then enables vtium with sudo vtium console enable on each VT a head names where vtium is not enabled, and shows what vtium console says, refusals included. At a terminal, it then asks whether to start vtium on those VTs, and to restart it where a changed key waits for a restart or where a vtium runs that cannot reload. A restart keeps the sessions running, but each screen loses its scrollback. Without a terminal, install prints those commands instead.";

/// The example `--help install` and vtium-config(1) give of `install`.
pub const INSTALL_EXAMPLE: &str = "vtium-config install";

// update
/// How `update` is written, in the usage `--help` prints, `--help update`,
/// the Help tab's Commands and vtium-config(1).
pub const UPDATE_FORM: &str = "update [--dry-run]";

/// What `update` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const UPDATE_DOES: &str = "bring a change made to the installed vtium.conf into the draft";

/// What `update` does, its arguments and its options, in whole sentences:
/// the body of `--help update` and of its part of vtium-config(1).
pub const UPDATE_DETAIL: &str = "Merges the change made to the installed /etc/vtium/vtium.conf since the current draft was made from it into the draft, keeping the draft's own changes. The draft then counts as made from the installed file as it is now, so install installs it. Where the draft and the installed file changed the same lines, update changes nothing, lists those lines with the draft's text and the installed file's, and exits 1. Settle them in vtium config tui, or edit the draft with vtium config edit. When no vtium.conf is installed, or it has not changed, update says so and changes nothing. A draft made before vtium-config kept the text of the file it was made from cannot be merged unless history holds that file; update then exits 1 and says so. --dry-run shows the change without saving it.";

/// The example `--help update` and vtium-config(1) give of `update`.
pub const UPDATE_EXAMPLE: &str = "vtium-config update";

// get
/// How `get` is written, in the usage `--help` prints, `--help get`,
/// the Help tab's Commands and vtium-config(1).
pub const GET_FORM: &str = "get KEY";

/// What `get` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const GET_DOES: &str = "show a setting's value in the draft";

/// What `get` does, its arguments and its options, in whole sentences:
/// the body of `--help get` and of its part of vtium-config(1).
pub const GET_DETAIL: &str = "Shows KEY, its value at the top of the draft, and whether the value is set in the draft or is the default. It changes nothing.";

/// The example `--help get` and vtium-config(1) give of `get`.
pub const GET_EXAMPLE: &str = "vtium-config get font-size";

// set
/// How `set KEY VALUE` is written, in the usage `--help` prints, `--help set`,
/// the Help tab's Commands and vtium-config(1).
pub const SET_FORM: &str = "set KEY VALUE";

/// What `set KEY VALUE` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const SET_DOES: &str = "change a setting in the draft";

/// How `set --unset` is written, in the usage `--help` prints, `--help set`,
/// the Help tab's Commands and vtium-config(1).
pub const SET_UNSET_FORM: &str = "set --unset KEY";

/// What `set --unset` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const SET_UNSET_DOES: &str = "put a setting back to its default";

/// What `set` does, its arguments and its options, in whole sentences:
/// the body of `--help set` and of its part of vtium-config(1).
pub const SET_DETAIL: &str = "Changes a setting at the top of the draft, where it applies to every head, and leaves the rest of the file exactly as it was. --unset comments out the line that sets the key. Like every command that changes the draft, it saves the change even when the check finds problems, and prints what the check finds. --dry-run shows the change without saving it, and --install installs the draft afterwards.";

/// The example `--help set` and vtium-config(1) give of `set`.
pub const SET_EXAMPLE: &str = "vtium-config set font-size 14";

// revert
/// How `revert` is written, in the usage `--help` prints, `--help revert`,
/// the Help tab's Commands and vtium-config(1).
pub const REVERT_FORM: &str = "revert [--dry-run]";

/// What `revert` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const REVERT_DOES: &str = "throw away the draft's changes";

/// What `revert` does, its arguments and its options, in whole sentences:
/// the body of `--help revert` and of its part of vtium-config(1).
pub const REVERT_DETAIL: &str = "Replaces the current draft with a copy of the installed vtium.conf, so the draft's changes are lost. When no vtium.conf is installed, the draft becomes a short comment that says what the file is, and sets no setting. The installed file does not change. --dry-run says how many lines would be lost.";

/// The example `--help revert` and vtium-config(1) give of `revert`.
pub const REVERT_EXAMPLE: &str = "vtium-config revert";

// new
/// How `new` is written, in the usage `--help` prints, `--help new`,
/// the Help tab's Commands and vtium-config(1).
pub const NEW_FORM: &str = "new [--dry-run]";

/// What `new` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const NEW_DOES: &str = "start the draft over from the defaults";

/// What `new` does, its arguments and its options, in whole sentences:
/// the body of `--help new` and of its part of vtium-config(1).
pub const NEW_DETAIL: &str = "Starts the current draft over: a short comment that says what the file is, version = 1 and one empty look, [look default]. The draft sets no setting, so vtium uses every default. The draft's heads, rules and looks are lost. --dry-run says how many lines would be lost.";

/// The example `--help new` and vtium-config(1) give of `new`.
pub const NEW_EXAMPLE: &str = "vtium-config new";

// rule
/// How `rule add` is written, in the usage `--help` prints, `--help rule`,
/// the Help tab's Commands and vtium-config(1).
pub const RULE_ADD_FORM: &str = "rule add [--before N] 'KIND MATCH -> TARGET'";

/// What `rule add` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const RULE_ADD_DOES: &str = "add a rule";

/// How `rule set` with a whole rule is written, in the usage `--help` prints, `--help rule`,
/// the Help tab's Commands and vtium-config(1).
pub const RULE_SET_FORM: &str = "rule set N 'KIND MATCH -> TARGET'";

/// What `rule set` with a whole rule does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const RULE_SET_DOES: &str = "replace rule N";

/// How `rule set` with `--selector` or `--target` is written, in the usage `--help` prints, `--help rule`,
/// the Help tab's Commands and vtium-config(1).
pub const RULE_SET_PARTS_FORM: &str = "rule set N [--selector S] [--target T]";

/// What `rule set` with `--selector` or `--target` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const RULE_SET_PARTS_DOES: &str = "change what rule N matches or where it sends";

/// How `rule move` is written, in the usage `--help` prints, `--help rule`,
/// the Help tab's Commands and vtium-config(1).
pub const RULE_MOVE_FORM: &str = "rule move N --before M | --last";

/// What `rule move` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const RULE_MOVE_DOES: &str = "move rule N";

/// How `rule rm` is written, in the usage `--help` prints, `--help rule`,
/// the Help tab's Commands and vtium-config(1).
pub const RULE_RM_FORM: &str = "rule rm N";

/// What `rule rm` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const RULE_RM_DOES: &str = "remove rule N";

/// What `rule` does, its arguments and its options, in whole sentences:
/// the body of `--help rule` and of its part of vtium-config(1).
pub const RULE_DETAIL: &str = "Changes the [rules] section of the draft. A rule's number N is its place in [rules], counted from 1, as vtium config flow shows it. Without --before, rule add places the new rule so that a broader rule does not catch its devices first: a rule for one device goes before the first rule of its kind for a class of devices, and a rule for a class goes before the first * rule of its kind. Each takes --dry-run and --install.";

/// The example `--help rule` and vtium-config(1) give of `rule`.
pub const RULE_EXAMPLE: &str =
    "vtium-config rule add 'input path:pci-0000:15:00.0-usb-0:3.3 -> desk'";

// head
/// How `head add` is written, in the usage `--help` prints, `--help head`,
/// the Help tab's Commands and vtium-config(1).
pub const HEAD_ADD_FORM: &str = "head add NAME [--look L]";

/// What `head add` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const HEAD_ADD_DOES: &str = "add a head";

/// How `head set` is written, in the usage `--help` prints, `--help head`,
/// the Help tab's Commands and vtium-config(1).
pub const HEAD_SET_FORM: &str = "head set NAME [--name NEW] [--look L] [--consoles N] [--login CMD] [--when-display-lost V] [--isolated yes|no] [--switch-on-enter yes|no]";

/// What `head set` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const HEAD_SET_DOES: &str = "change a head's settings";

/// How `head rm` is written, in the usage `--help` prints, `--help head`,
/// the Help tab's Commands and vtium-config(1).
pub const HEAD_RM_FORM: &str = "head rm NAME";

/// What `head rm` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const HEAD_RM_DOES: &str = "delete a head, keeping its rules";

/// How `head active` is written, in the usage `--help` prints, `--help head`,
/// the Help tab's Commands and vtium-config(1).
pub const HEAD_ACTIVE_FORM: &str = "head active NAME";

/// What `head active` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const HEAD_ACTIVE_DOES: &str = "make NAME the active head of the running vtium";

/// What `head` does, its arguments and its options, in whole sentences:
/// the body of `--help head` and of its part of vtium-config(1).
pub const HEAD_DETAIL: &str = "Adds, changes or deletes a [head NAME] section in the draft. A head is a terminal for one or more displays. --name renames the head and every rule that names it. head rm keeps the rules that send to the head; the check reports them until you change or remove each one. head active does not work yet (vtium has no way to receive the request), and exits 2. Each change takes --dry-run and --install.";

/// The example `--help head` and vtium-config(1) give of `head`.
pub const HEAD_EXAMPLE: &str = "vtium-config head set desk --look big";

// look
/// How `look add` is written, in the usage `--help` prints, `--help look`,
/// the Help tab's Commands and vtium-config(1).
pub const LOOK_ADD_FORM: &str = "look add NAME [--frit F] [--size PT] [--cell WxH]";

/// What `look add` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const LOOK_ADD_DOES: &str = "add a look";

/// How `look set` is written, in the usage `--help` prints, `--help look`,
/// the Help tab's Commands and vtium-config(1).
pub const LOOK_SET_FORM: &str = "look set NAME [--name NEW] [--frit F] [--size PT] [--cell WxH] [--engine E] [--hinting H] [--line-spacing PCT] [--ligatures L] [--display-depth D] [--display-dpi DPI] [--login-image FILE] [--login-image-fit FIT] [--login-image-rows N] [--login-image-position P] [--login-image-scale PCT] [--palette NAME] [--pointer-theme PATH] [--smooth-scroll S] [--partial-row P] [--vtlook NAME]";

/// What `look set` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const LOOK_SET_DOES: &str = "change a look's settings";

/// How `look rm` is written, in the usage `--help` prints, `--help look`,
/// the Help tab's Commands and vtium-config(1).
pub const LOOK_RM_FORM: &str = "look rm NAME [--force]";

/// What `look rm` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const LOOK_RM_DOES: &str = "delete a look";

/// What `look` does, its arguments and its options, in whole sentences:
/// the body of `--help look` and of its part of vtium-config(1).
pub const LOOK_DETAIL: &str = "Adds, changes or deletes a [look NAME] section in the draft. A look is what a head draws with: its font set, size and other font settings, its color scheme, and its vtlook (a file of frame filters). --frit sets its font-name, --size its font-size and --cell its character cell; --engine, --hinting, --line-spacing and --ligatures set font-engine, font-hinting, font-line-spacing and font-ligatures; --display-depth, --display-dpi, --login-image, --login-image-fit, --login-image-rows, --login-image-position, --login-image-scale, --palette, --pointer-theme, --smooth-scroll, --partial-row and --vtlook set the keys of the same name. look add takes the same options as look set. A setting a look leaves out comes from the top of vtium.conf, and in one look a font-size other than 0 overrides cell. look rm does not delete a look a head uses, and names those heads, unless --force switches them to the default look. Each takes --dry-run and --install.";

/// The example `--help look` and vtium-config(1) give of `look`.
pub const LOOK_EXAMPLE: &str = "vtium-config look add big --frit monoid --size 14";

// draft
/// How `draft list` is written, in the usage `--help` prints, `--help draft`,
/// the Help tab's Commands and vtium-config(1).
pub const DRAFT_LIST_FORM: &str = "draft list";

/// What `draft list` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const DRAFT_LIST_DOES: &str = "list the drafts, marking the current one";

/// How `draft new` is written, in the usage `--help` prints, `--help draft`,
/// the Help tab's Commands and vtium-config(1).
pub const DRAFT_NEW_FORM: &str = "draft new [NAME] [--from installed|empty|DRAFT]";

/// What `draft new` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const DRAFT_NEW_DOES: &str = "make a draft and make it current";

/// How `draft switch` is written, in the usage `--help` prints, `--help draft`,
/// the Help tab's Commands and vtium-config(1).
pub const DRAFT_SWITCH_FORM: &str = "draft switch NAME";

/// What `draft switch` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const DRAFT_SWITCH_DOES: &str = "make another draft current";

/// How `draft rename` is written, in the usage `--help` prints, `--help draft`,
/// the Help tab's Commands and vtium-config(1).
pub const DRAFT_RENAME_FORM: &str = "draft rename NAME NEW";

/// What `draft rename` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const DRAFT_RENAME_DOES: &str = "rename a draft";

/// How `draft rm` is written, in the usage `--help` prints, `--help draft`,
/// the Help tab's Commands and vtium-config(1).
pub const DRAFT_RM_FORM: &str = "draft rm [NAME]";

/// What `draft rm` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const DRAFT_RM_DOES: &str = "delete a draft";

/// What `draft` does, its arguments and its options, in whole sentences:
/// the body of `--help draft` and of its part of vtium-config(1).
pub const DRAFT_DETAIL: &str = "Manages the drafts in ~/.config/vtium/drafts. A draft is your working copy of vtium.conf. A new draft starts as a copy of the installed file unless --from says otherwise. Without a name it is named after the machine, with -2, -3 and so on added so that no draft is overwritten. draft rename renames a draft with its font set changes and its changes to the active resources, and does not take a name another draft has. draft rm without a name deletes the current draft; the next change starts a new one from the installed file.";

/// The example `--help draft` and vtium-config(1) give of `draft`.
pub const DRAFT_EXAMPLE: &str = "vtium-config draft new laptop --from empty";

// history
/// How `history` is written, in the usage `--help` prints, `--help history`,
/// the Help tab's Commands and vtium-config(1).
pub const HISTORY_FORM: &str = "history";

/// What `history` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const HISTORY_DOES: &str = "list the earlier vtium.conf files that installs replaced";

/// What `history` does, its arguments and its options, in whole sentences:
/// the body of `--help history` and of its part of vtium-config(1).
pub const HISTORY_DETAIL: &str = "Lists the vtium.conf files that installs replaced, newest first: the number to give restore, the file's name (which names the draft whose install replaced it), and when it was replaced, in UTC. vtium-config keeps the 10 newest; set history = N in ~/.config/vtium/vtium-config.conf to keep another number. Each vtium.conf has a history of its own: with --configdir DIR, history and restore list and put back only the files that installs into DIR replaced.";

/// The example `--help history` and vtium-config(1) give of `history`.
pub const HISTORY_EXAMPLE: &str = "vtium-config history";

// restore
/// How `restore` is written, in the usage `--help` prints, `--help restore`,
/// the Help tab's Commands and vtium-config(1).
pub const RESTORE_FORM: &str = "restore [N] [--apply] [--dry-run]";

/// What `restore` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const RESTORE_DOES: &str = "copy an earlier vtium.conf into the draft; --apply installs it";

/// What `restore` does, its arguments and its options, in whole sentences:
/// the body of `--help restore` and of its part of vtium-config(1).
pub const RESTORE_DETAIL: &str = "Copies earlier file N (from history; the newest when no number is given) into the current draft, in place of the draft's vtium.conf. The font set, color scheme and activation changes that wait beside the draft stay. The check runs on the file there, and you install it as usual. --apply then installs the draft as install does: the same check and refusals, and sudo vtium-config apply DIR, which asks for your password. The one difference is an installed file changed by hand since the draft was made: --apply installs over that change, as install --overwrite does, and the history keeps the file it replaces. The changes that wait beside the draft are installed with it. Before it installs, --apply says when each part takes effect, as Save does. --dry-run writes nothing. Alone, it shows the change to the draft and the check's verdict; with --apply, it shows what the install would change in the installed vtium.conf, and installs nothing. --default installs vtium's default configuration, the one new starts from, which sets no key. It makes a new draft named default for it and installs that draft as --apply does, so the draft that was current stays as it was. Before it installs, it shows the change to the installed vtium.conf and says when each part takes effect. Then it asks for a yes. --yes answers yes for a script. Without a terminal and without --yes, it refuses (exit 1). vtium-config keeps the file it replaces, so restore 1 --apply puts that file back. When the TUI does not start because the terminal is smaller than 80x25, restore 1 --apply puts back the file the last install replaced, and restore --default is the way back when no earlier file gives a usable console.";

/// How `restore --default` is written, in the usage `--help` prints,
/// `--help restore`, the Help tab's Commands and vtium-config(1).
pub const RESTORE_DEFAULT_FORM: &str = "restore --default [--yes] [--dry-run]";

/// What `restore --default` does, beside its form in the usage, the Help
/// tab's Commands and vtium-config(1).
pub const RESTORE_DEFAULT_DOES: &str = "install vtium's default configuration, after a yes";

/// The example `--help restore` and vtium-config(1) give of `restore`.
pub const RESTORE_EXAMPLE: &str = "vtium-config restore 1 --apply";

// library
/// How `library list` is written, in the usage `--help` prints, `--help library`,
/// the Help tab's Commands and vtium-config(1).
pub const LIBRARY_LIST_FORM: &str = "library list";

/// What `library list` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const LIBRARY_LIST_DOES: &str = "list the saved looks, heads and rules";

/// How `library add` is written, in the usage `--help` prints, `--help library`,
/// the Help tab's Commands and vtium-config(1).
pub const LIBRARY_ADD_FORM: &str = "library add look|head NAME";

/// What `library add` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const LIBRARY_ADD_DOES: &str = "save a look or head from the draft";

/// How `library take` is written, in the usage `--help` prints, `--help library`,
/// the Help tab's Commands and vtium-config(1).
pub const LIBRARY_TAKE_FORM: &str = "library take look|head NAME";

/// What `library take` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const LIBRARY_TAKE_DOES: &str = "copy a saved look or head into the draft";

/// How `library rm` is written, in the usage `--help` prints, `--help library`,
/// the Help tab's Commands and vtium-config(1).
pub const LIBRARY_RM_FORM: &str = "library rm look|head|rule NAME";

/// What `library rm` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const LIBRARY_RM_DOES: &str = "delete a saved item";

/// What `library` does, its arguments and its options, in whole sentences:
/// the body of `--help library` and of its part of vtium-config(1).
pub const LIBRARY_DETAIL: &str = "Keeps looks, heads and rules outside any draft, in ~/.config/vtium/library.conf, written as vtium.conf sections. Adding and taking copy an item; the original stays. Rules in the library, and removing an item, do not work yet; vtium-config says so when you try.";

/// The example `--help library` and vtium-config(1) give of `library`.
pub const LIBRARY_EXAMPLE: &str = "vtium-config library add look big";

// edit
/// How `edit` is written, in the usage `--help` prints, `--help edit`,
/// the Help tab's Commands and vtium-config(1).
pub const EDIT_FORM: &str = "edit [--install]";

/// What `edit` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const EDIT_DOES: &str = "edit the draft in your editor, as visudo does";

/// What `edit` does, its arguments and its options, in whole sentences:
/// the body of `--help edit` and of its part of vtium-config(1).
pub const EDIT_DETAIL: &str = "Opens a copy of the current draft in your editor ($VISUAL, else $EDITOR, else vi). When you save and quit, the copy becomes the draft and vtium check-config checks it. If the check finds errors or warnings, vtium-config prints them and asks whether to edit again. When the check exits 6, because it warns only of missing fonts, vtium-config shows the warnings and does not ask. With --install, it then installs the draft, but only if the check exits 0 or 6.";

/// The example `--help edit` and vtium-config(1) give of `edit`.
pub const EDIT_EXAMPLE: &str = "vtium-config edit --install";

// fonts
/// How `fonts` alone is written, in the usage `--help` prints, `--help fonts`,
/// the Help tab's Commands and vtium-config(1).
pub const FONTS_FORM: &str = "fonts";

/// What `fonts` alone does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const FONTS_DOES: &str =
    "list the font sets and built-in fonts, and the font files each is missing";

/// How `fonts --files` is written, in the usage `--help` prints, `--help fonts`,
/// the Help tab's Commands and vtium-config(1).
pub const FONTS_FILES_FORM: &str = "fonts --files";

/// What `fonts --files` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const FONTS_FILES_DOES: &str = "list the font files found on this machine";

/// How `fonts --install-system` is written, in the usage `--help` prints, `--help fonts`,
/// the Help tab's Commands and vtium-config(1).
pub const FONTS_INSTALL_SYSTEM_FORM: &str = "fonts --install-system FILE [--replace]";

/// What `fonts --install-system` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const FONTS_INSTALL_SYSTEM_DOES: &str = "install a font file of yours as a system font";

/// What `fonts` does, its arguments and its options, in whole sentences:
/// the body of `--help fonts` and of its part of vtium-config(1).
pub const FONTS_DETAIL: &str = "fonts lists every font set and built-in font, one per line: its name, whether vtium can read it, and the font files it needs that are not on this machine. It changes nothing and needs no root. fonts --files lists every font file that vtium-config finds. vtium-config looks in the system's font folders, in vtium's own, in kbd's console-font folders, in the folders that font-paths names, and in your own ~/.local/share/fonts and ~/.fonts. Each line has ten tab-separated columns. The first four are the file, the kind of folder, its state in your current draft as active prints it, and whether it passes the trust rule. The next five describe the font: its family and style, the sizes it supplies, monospaced or proportional, the scripts it covers, and its groups, such as Nerd Fonts, Powerline, color emoji or box drawing. The last column notes a file that a package installed too. The trust rule decides which files vtium may draw from. The file and each folder above it must belong to root, and no one else may write to them. None of them may be a symbolic link, and the file's filesystem must stay mounted. The font helper reads each file in its sandbox, and each line prints as soon as its file is read. When you have no draft yet, fonts --files makes one from the installed vtium.conf, as active does. A font in your own folder is not usable, because vtium draws only from fonts that root owns. Install it as a system font first. fonts --install-system FILE copies FILE into /usr/local/share/fonts, owned by root with mode 0644. vtium-config reads FILE once into a draft, and the font helper checks that the draft's copy is a font. apply checks the font through the font helper again before it writes it. A font that a package installed under /usr/share/fonts is refused, because it is a system font already, and so is a font in vtium's own fonts folder or in one of kbd's console-font folders. When /usr/local/share/fonts already holds the same file, nothing changes. When it holds a different file of the same name, the command shows both files. The command replaces the installed file only after you answer y, or with --replace. The draft is installed through sudo vtium-config apply DIR. At a terminal the command shows that command and asks before it runs it. Away from a terminal it prints the draft and the command, and runs nothing. After the copy, apply checks the font against the trust rule. Installing a font does not activate it: run activate afterwards.";

/// The example `--help fonts` and vtium-config(1) give of `fonts`.
pub const FONTS_EXAMPLE: &str =
    "vtium-config fonts --install-system ~/.local/share/fonts/MyMono.ttf";

// check
/// How `check` is written, in the usage `--help` prints, `--help check`,
/// the Help tab's Commands and vtium-config(1).
pub const CHECK_FORM: &str = "check FILE";

/// What `check` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const CHECK_DOES: &str = "check a font set (NAME.vtfrit) or a vtium.conf";

/// What `check` does, its arguments and its options, in whole sentences:
/// the body of `--help check` and of its part of vtium-config(1).
pub const CHECK_DETAIL: &str = "Checks FILE as the console would read it. A file named NAME.vtfrit is checked as a font set, and any other file as a vtium.conf, settings and sections together. Each problem prints with the file's name and line number, and a good file prints \"ok FILE\". It changes nothing and needs no root. It exits 0 when it finds no problem and 1 when it finds one. It exits 6, as vtium check-config does, when a vtium.conf's only problems are fonts that a font set needs and this machine lacks.";

/// The example `--help check` and vtium-config(1) give of `check`.
pub const CHECK_EXAMPLE: &str = "vtium-config check /etc/vtium/vtium.conf";

// new-frit
/// How `new-frit FONT...` is written, in the usage `--help` prints, `--help new-frit`,
/// the Help tab's Commands and vtium-config(1).
pub const NEW_FRIT_FORM: &str =
    "new-frit FONT... [--name NAME] [--cell WxH] [--size POINTS] [--layer NAME]...";

/// What `new-frit FONT...` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const NEW_FRIT_DOES: &str = "make a font set from fonts, in your draft";

/// How `new-frit --from` is written, in the usage `--help` prints, `--help new-frit`,
/// the Help tab's Commands and vtium-config(1).
pub const NEW_FRIT_FROM_FORM: &str = "new-frit --from FILE [--name NAME]";

/// What `new-frit --from` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const NEW_FRIT_FROM_DOES: &str = "add the font set in FILE to your draft";

/// How `new-frit --template` is written, in the usage `--help` prints, `--help new-frit`,
/// the Help tab's Commands and vtium-config(1).
pub const NEW_FRIT_TEMPLATE_FORM: &str = "new-frit --template";

/// What `new-frit --template` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const NEW_FRIT_TEMPLATE_DOES: &str = "print a font set to edit, for new-frit --from";

/// How `new-frit` with no argument is written, in the usage `--help` prints, `--help new-frit`,
/// the Help tab's Commands and vtium-config(1).
pub const NEW_FRIT_ASK_FORM: &str = "new-frit";

/// What `new-frit` with no argument does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const NEW_FRIT_ASK_DOES: &str = "open the full-screen tool at its new font set page";

/// What `new-frit` does, its arguments and its options, in whole sentences:
/// the body of `--help new-frit` and of its part of vtium-config(1).
pub const NEW_FRIT_DETAIL: &str = "Makes a font set from the fonts, in order: each later font supplies characters the earlier ones lack. A FONT is a family name, or a source as a font set file writes it (kbd:ter-v16n, builtin:vtium-builtin). --name names the font set; without it, the name comes from the first font. --cell and --size set the character size. Each --layer adds a layer from the layers folder of the font sets' directory, such as nerd-symbols or noto-emoji. The layers follow the fonts in the order of their roles: scripts, then symbols, then emoji, then the fallback, whatever order you give them in. --from takes a font set file you wrote, and --template prints one to start from. vtium-config checks the font set before it saves anything. The font set then waits in your draft, in ~/.config/vtium/drafts/DRAFT.frits/, and install installs it with the draft. new-frit prints what the check of the draft finds and how the draft stands.";

/// The example `--help new-frit` and vtium-config(1) give of `new-frit`.
pub const NEW_FRIT_EXAMPLE: &str = "vtium-config new-frit unifont --name my-font --size 14";

// tui
/// How `tui` alone is written, in the usage `--help` prints, `--help tui`,
/// the Help tab's Commands and vtium-config(1).
pub const TUI_FORM: &str = "tui";

/// What `tui` alone does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const TUI_DOES: &str = "open the full-screen tool";

/// How `tui --macro FILE` is written, in the usage `--help` prints, `--help tui`,
/// the Help tab's Commands and vtium-config(1).
pub const TUI_MACRO_FORM: &str = "tui --macro FILE [--macro-debug DIR]";

/// What `tui --macro FILE` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const TUI_MACRO_DOES: &str =
    "play the keys and checks in FILE in the full-screen tool, on a scratch copy";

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

/// What `tui --macro FILE --live` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const TUI_MACRO_LIVE_DOES: &str =
    "play FILE on the real configuration and run its real commands";

/// What `tui` does, its arguments and its options, in whole sentences:
/// the body of `--help tui` and of its part of vtium-config(1).
pub const TUI_DETAIL: &str = "Opens the full-screen tool, where you set up the console's displays, keyboards, fonts and settings, and use a look on a vtium console, with 10 seconds to keep it. It runs as you, never as root, asks for sudo when it installs, and needs a terminal on both standard input and standard output. --macro plays a macro, a .vtmacro file of keys and checks, one step a line, and any key you press stops it. A macro plays on a scratch copy of your draft, so its Save and its actions only say what they would do. With no terminal, as under ssh without one, the macro plays without a screen and prints each step's result. --macro-debug writes the screen after each step into the new folder DIR. --live plays on the real configuration and runs the real commands, Save and the actions included, and the macro must also start with Set Live. A live run logs each real command in the system journal before it runs it. allow-macro-live in /etc/vtium/vtium.conf can turn live runs off. The exit status is 0 when every step passed, 1 when a step failed or the run was refused, and 2 when the macro does not parse.";

/// The example `--help tui` and vtium-config(1) give of `tui`.
pub const TUI_EXAMPLE: &str = "vtium-config tui --macro cullet-11.vtmacro";

// remove-frit
/// How `remove-frit` is written, in the usage `--help` prints, `--help remove-frit`,
/// the Help tab's Commands and vtium-config(1).
pub const REMOVE_FRIT_FORM: &str = "remove-frit NAME";

/// What `remove-frit` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const REMOVE_FRIT_DOES: &str = "remove a font set, in your draft";

/// What `remove-frit` does, its arguments and its options, in whole sentences:
/// the body of `--help remove-frit` and of its part of vtium-config(1).
pub const REMOVE_FRIT_DETAIL: &str = "Removes the font set NAME.vtfrit in your draft. The removal waits in ~/.config/vtium/drafts/DRAFT.frits/ until you install the draft, and install then keeps the file as NAME.vtfrit.bak. For a font set that only your draft adds, remove-frit takes the new font set back out of the draft. It does not remove a built-in font, a name with no font set, or a set of vtium's catalog. When font-name names the font set, at the top of vtium.conf or in a look, the removal still waits in the draft. The check then lists each line that names it, and install refuses the draft until those lines name another font.";

/// The example `--help remove-frit` and vtium-config(1) give of `remove-frit`.
pub const REMOVE_FRIT_EXAMPLE: &str = "vtium-config remove-frit my-font";

// activate
/// How `activate PATH...` is written, in the usage `--help` prints, `--help activate`,
/// the Help tab's Commands and vtium-config(1).
pub const ACTIVATE_FORM: &str = "activate PATH... [--dry-run] [--install]";

/// What `activate PATH...` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const ACTIVATE_DOES: &str =
    "let vtium use a font, color scheme, color map, shader or pointer theme";

/// How `activate --needed` is written, in the usage `--help` prints, `--help activate`,
/// the Help tab's Commands and vtium-config(1).
pub const ACTIVATE_NEEDED_FORM: &str = "activate --needed [--dry-run] [--install]";

/// What `activate --needed` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const ACTIVATE_NEEDED_DOES: &str = "activate the fonts the draft uses that are not active";

/// What `activate` does, its arguments and its options, in whole sentences:
/// the body of `--help activate` and of its part of vtium-config(1).
pub const ACTIVATE_DETAIL: &str = "Activates, in the draft, each resource that a PATH names. A resource is a font, color scheme, color map, shader or pointer theme, given by its absolute path. vtium uses only the active resources, which /etc/vtium/batch.conf lists. activate first checks that root owns the file and each folder above it, and that nobody else can write them. None of them may be a symbolic link. The file must be on a filesystem that stays mounted, so a file on removable media or a network filesystem fails. If any PATH fails, activate changes nothing. The change waits in the draft until you install it, and revert drops it. When no batch.conf is installed yet, the install writes one from the resources of a fresh install, with your change. --dry-run shows the change without saving it, and --install installs the draft afterwards. With --needed in place of the paths, activate does what the TUI's Activate needed fonts does. It activates every font that the draft's font sets use and that is installed, passes the check and is not active. A font turned off on purpose stays off: one that a - line in batch.conf, a list in /etc/vtium/batch.d or the draft turns off. Each such font gets a line that starts with \"stays off\". A font that is not installed or fails the check gets a line that starts with \"cannot activate\" and says why. The console's check reads the fonts that are active now, so until you install the change it says that each font the draft activates is not active. activate --needed leaves those lines out of the check's report.";

/// The example `--help activate` and vtium-config(1) give of `activate`.
pub const ACTIVATE_EXAMPLE: &str = "vtium-config activate /usr/share/fonts/TTF/Hack-Regular.ttf";

// deactivate
/// How `deactivate` is written, in the usage `--help` prints, `--help deactivate`,
/// the Help tab's Commands and vtium-config(1).
pub const DEACTIVATE_FORM: &str = "deactivate PATH... [--dry-run] [--install]";

/// What `deactivate` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const DEACTIVATE_DOES: &str = "stop vtium using a resource";

/// What `deactivate` does, its arguments and its options, in whole sentences:
/// the body of `--help deactivate` and of its part of vtium-config(1).
pub const DEACTIVATE_DETAIL: &str = "Deactivates, in the draft, each resource that a PATH names. Once you install the change, vtium no longer uses the resource: it treats a font as a missing font, and any other resource as a file that does not exist. When a look uses the resource, deactivate names the look. It can tell this for a font that a font set names by its path, for a color scheme, and for a color map or shader that the look's vtlook names. It cannot tell this for a font that a font set names by its family. The built-in font is always active, and deactivate refuses it. The change waits in the draft until you install it, and revert drops it. --dry-run shows the change without saving it, and --install installs the draft afterwards.";

/// The example `--help deactivate` and vtium-config(1) give of `deactivate`.
pub const DEACTIVATE_EXAMPLE: &str =
    "vtium-config deactivate /usr/share/vtium/fonts/CulletMono-Bold.ttf";

// active
/// How `active` is written, in the usage `--help` prints, `--help active`,
/// the Help tab's Commands and vtium-config(1).
pub const ACTIVE_FORM: &str = "active";

/// What `active` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const ACTIVE_DOES: &str = "list the resources vtium may use, with the draft's changes";

/// What `active` does, its arguments and its options, in whole sentences:
/// the body of `--help active` and of its part of vtium-config(1).
pub const ACTIVE_DETAIL: &str = "Lists the active resources, one per line, tab-separated: the kind (font, color scheme, color map, shader or pointer theme), the path, and the state. The built-in font comes first and is always active. A resource the draft activates says activates on install, and one it deactivates says deactivates on install. When no /etc/vtium/batch.conf is installed, the list is the resources of a fresh install, and a last line says so. It changes nothing.";

/// The example `--help active` and vtium-config(1) give of `active`.
pub const ACTIVE_EXAMPLE: &str = "vtium-config active";

// preview
/// How `preview` is written, in the usage `--help` prints, `--help preview`,
/// the Help tab's Commands and vtium-config(1).
pub const PREVIEW_FORM: &str = "preview FONT... [--size POINTS]";

/// What `preview` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const PREVIEW_DOES: &str =
    "show a preview of each font, as an image if this terminal supports images";

/// What `preview` does, its arguments and its options, in whole sentences:
/// the body of `--help preview` and of its part of vtium-config(1).
pub const PREVIEW_DETAIL: &str = "Prints one line for each font: its name, size, character cell, and how many of the preview's characters it can display. In a terminal that supports kitty graphics, an image of the preview follows the line. A FONT is the name of a font set or a built-in font, or a source as new-frit takes it. --size sets the size in points; the default is vtium.conf's font-size, else 12.";

/// The example `--help preview` and vtium-config(1) give of `preview`.
pub const PREVIEW_EXAMPLE: &str = "vtium-config preview unifont --size 16";

// use-frit
/// How `use-frit` is written, in the usage `--help` prints, `--help use-frit`,
/// the Help tab's Commands and vtium-config(1).
pub const USE_FRIT_FORM: &str = "use-frit NAME";

/// What `use-frit` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const USE_FRIT_DOES: &str = "switch the running console to a font set or built-in font";

/// What `use-frit` does, its arguments and its options, in whole sentences:
/// the body of `--help use-frit` and of its part of vtium-config(1).
pub const USE_FRIT_DETAIL: &str = "Switches the vtium console you are typing in to the font set or built-in font NAME, until this session ends. vtium-config checks NAME first, then checks that this terminal is a vtium console, and sends nothing otherwise. It fails and says why when NAME is neither a font set nor a built-in font.";

/// The example `--help use-frit` and vtium-config(1) give of `use-frit`.
pub const USE_FRIT_EXAMPLE: &str = "vtium-config use-frit unifont";

// apply
/// How `apply` is written, in the usage `--help` prints, `--help apply`,
/// the Help tab's Commands and vtium-config(1).
pub const APPLY_FORM: &str = "apply DIR";

/// What `apply` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const APPLY_DOES: &str = "check a saved draft and install it (as root)";

/// What `apply` does, its arguments and its options, in whole sentences:
/// the body of `--help apply` and of its part of vtium-config(1).
pub const APPLY_DETAIL: &str = "Checks the draft in DIR and installs it. A command that changes something writes DIR and prints the sudo command that runs apply on it. apply runs as root.";

/// The example `--help apply` and vtium-config(1) give of `apply`.
pub const APPLY_EXAMPLE: &str = "sudo vtium-config apply /home/me/.local/state/vtium/drafts/1";

// activate-shipped
/// How `activate-shipped` is written, in the usage `--help` prints,
/// `--help activate-shipped`, the Help tab's Commands and vtium-config(1).
pub const ACTIVATE_SHIPPED_FORM: &str = "activate-shipped";

/// What `activate-shipped` does, beside its form in the usage, the Help
/// tab's Commands and vtium-config(1).
pub const ACTIVATE_SHIPPED_DOES: &str =
    "after an upgrade, activate what vtium newly ships (as root)";

/// What `activate-shipped` does, in whole sentences: the body of `--help
/// activate-shipped` and of its part of vtium-config(1).
pub const ACTIVATE_SHIPPED_DETAIL: &str = "Adds to /etc/vtium/batch.conf each resource that this vtium ships and the version before it did not, such as a new shader or color scheme. The package runs it as root after each upgrade. A resource that root deactivated stays inactive, and so does one that batch.conf turns off with a - line. It replaces batch.conf in one step and keeps the earlier file as /etc/vtium/batch.conf.bak, so copying that file back undoes the change. It keeps the list of the files vtium shipped in /var/lib/vtium/shipped.conf, which tells the next upgrade what is new. Without batch.conf, vtium already uses every resource it ships, so the command writes nothing. It prints nothing when nothing is new.";

/// The example `--help activate-shipped` and vtium-config(1) give of
/// `activate-shipped`.
pub const ACTIVATE_SHIPPED_EXAMPLE: &str = "sudo vtium-config activate-shipped";

// report
/// How `report` is written, in the usage `--help` prints, `--help report`,
/// the Help tab's Commands and vtium-config(1).
pub const REPORT_FORM: &str = "report [--save[=PATH]] [--lines N] [--previous-boot]";

/// What `report` does, beside its form in the usage, the Help tab's
/// Commands and vtium-config(1).
pub const REPORT_DOES: &str = "collect what a bug report needs into one document";

/// What `report` does, its arguments and its options, in whole sentences:
/// the body of `--help report` and of its part of vtium-config(1).
pub const REPORT_DETAIL: &str = "Collects what a bug report needs into one plain-text document and prints it: the vtium builds installed and the features each was built with, the kernel and the distribution, the state of each vtium console, the displays the kernel sees, vtium's configuration, and the log of each console. It changes nothing on the machine. --save writes the document to a new file in the current directory, named vtium-report-YYYYMMDD-HHMMSS.txt (the time in UTC); --save=PATH writes it to PATH. Either prints the file's path and never replaces an existing file. --lines sets how many of each console's latest log lines to include (300 by default). --previous-boot reads the logs of the boot before this one, for example after a crash that forced a reboot. Run as a user, each part it cannot read says so and names the command that reads it. Run as root (for the kernel's display state and the whole journal), it writes no file and takes no --save, so save its output with sudo vtium-config report > vtium-report.txt. It leaves out the hostname and monitors' serial numbers, but it can still name user accounts (in the logs, in vtium console status and in vtium.conf), and the log times show your time zone. Read the report before you share it.";

/// The example `--help report` and vtium-config(1) give of `report`.
pub const REPORT_EXAMPLE: &str = "vtium-config report --save";
