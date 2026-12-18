//! What the flow's commands say on the command line: `flow`, `diff`,
//! `install`, `update`, `get`, `set`, `revert`, `new`, `rule`,
//! `display-group`, `look`, `draft`, `history`, `restore`, `library` and
//! `edit`, their usage errors, the lines they print as they change the
//! draft, and the note on the old words of a renamed command.
//!
//! References:
//! - ADR-1514 D1, D2: each text lives beside the code that shows it, as a
//!   constant, or a function whose arguments are named inside its text,
//!   with a comment that says what it is for and where it shows.

use std::fmt::Display;

/// `flow`'s usage error.
pub const FLOW_TAKES: &str = "flow accepts only --json";

/// `diff`'s usage error.
pub const DIFF_TAKES: &str = "diff accepts only --verbose";

/// `install`'s usage error.
pub const INSTALL_TAKES: &str = "install accepts only --force";

/// `get`'s usage error.
pub const GET_TAKES: &str = "get requires one key";

/// `set`'s usage error.
pub const SET_TAKES: &str = "set takes KEY VALUE, or --unset KEY";

/// `rule`'s usage error with no subcommand.
pub const RULE_TAKES: &str = "rule takes add, set, move or rm";

/// `rule add`'s usage error.
pub const RULE_ADD_TAKES: &str =
    "rule add requires one rule, such as 'input class:keyboard -> roaming'";

/// `rule set`'s usage error.
pub const RULE_SET_TAKES: &str = "rule set requires N and a rule, or N with --selector or --target";

/// `rule move`'s usage error without a rule number.
pub const RULE_MOVE_TAKES: &str = "rule move requires N with --before M or --last";

/// `rule move`'s usage error without where to move the rule.
pub const RULE_MOVE_WHERE: &str = "rule move requires --before M or --last";

/// `rule rm`'s usage error.
pub const RULE_RM_TAKES: &str = "rule rm requires N";

/// `display-group`'s usage error with no subcommand.
pub const HEAD_TAKES: &str = "display-group takes add, set, rm or active";

/// `display-group add`'s usage error.
pub const HEAD_ADD_TAKES: &str = "display-group add requires NAME";

/// `display-group set`'s usage error without a display group's name.
pub const HEAD_SET_TAKES: &str = "display-group set requires NAME and the settings to change";

/// `display-group set`'s usage error without a setting to change.
pub const HEAD_SET_NEEDS: &str = "display-group set requires at least one setting to change";

/// `display-group rm`'s usage error.
pub const HEAD_RM_TAKES: &str = "display-group rm requires NAME";

/// Why `display-group active` does nothing yet.
pub const HEAD_ACTIVE_NOT_YET: &str =
    "display-group active does not work yet: vtium has no way to receive the request";

/// `look`'s usage error with no subcommand.
pub const LOOK_TAKES: &str = "look takes add, set, copy, rm or use";

/// `look add`'s usage error.
pub const LOOK_ADD_TAKES: &str = "look add requires NAME";

/// `look set`'s usage error without a look's name.
pub const LOOK_SET_TAKES: &str = "look set requires NAME and the settings to change";

/// `look use`'s usage error.
pub const LOOK_USE_TAKES: &str = "look use requires NAME";

/// `look set`'s usage error without a setting to change.
pub const LOOK_SET_NEEDS: &str = "look set requires at least one setting to change or unset";

/// Why `look add` and `look set` refuse `--frit FONT` for the look
/// `look`: no font of that name is on this machine, as `vtium
/// check-config` warns of a look that names one. It names where
/// vtium-config looked, the font sets' directory `folder`, or none where
/// there is no such directory, and the kbd console font folders `kbd`,
/// and what to do.
pub fn no_such_font(look: &str, font: &str, folder: Option<impl Display>, kbd: &str) -> String {
    match folder {
        Some(folder) => format!(
            "Look {look} cannot use the font {font}, because this machine has no font of that name. vtium-config looked for the font set file {font}.vtfrit in {folder} and in its category folders. vtium-config also looked for a kbd console font named {font} in {kbd}. Correct the name, or make the font set first with new-frit."
        ),
        None => format!(
            "Look {look} cannot use the font {font}, because this machine has no font of that name. There is no font set folder to look in. vtium-config looked for a kbd console font named {font} in {kbd}. Correct the name, or make the font set first with new-frit."
        ),
    }
}

/// `look rm`'s usage error.
pub const LOOK_RM_TAKES: &str = "look rm requires NAME";

/// `look copy`'s usage error.
pub const LOOK_COPY_TAKES: &str = "look copy requires NAME and NEW";

/// `scheme`'s usage error without a subcommand.
pub const SCHEME_TAKES: &str = "scheme takes add, copy, rename, rm, keep or set";

/// `scheme`'s usage error for a subcommand it does not have.
pub fn scheme_not(sub: &str) -> String {
    format!("scheme takes add, copy, rename, rm, keep or set, not {sub}")
}

/// `scheme add`'s usage error.
pub const SCHEME_ADD_TAKES: &str = "scheme add requires NAME";

/// `scheme copy`'s usage error.
pub const SCHEME_COPY_TAKES: &str = "scheme copy requires NAME and NEW";

/// `scheme rename`'s usage error.
pub const SCHEME_RENAME_TAKES: &str = "scheme rename requires NAME and NEW";

/// `scheme rm`'s usage error.
pub const SCHEME_RM_TAKES: &str = "scheme rm requires NAME";

/// `scheme keep`'s usage error.
pub const SCHEME_KEEP_TAKES: &str = "scheme keep requires NAME";

/// `scheme set`'s usage error without a scheme's name or a color to set.
pub const SCHEME_SET_TAKES: &str = "scheme set requires NAME and at least one color to set";

/// Why `scheme set` refuses the value `value` of `--color`, which is no
/// color number and color.
pub fn not_a_numbered_color(value: &str) -> String {
    format!("--color takes N=#rrggbb, with N from 0 to 15, not {value}")
}

/// Why `scheme set` refuses the value `value` of the option `option`,
/// which is no color.
pub fn not_a_color(option: &str, value: &str) -> String {
    format!("{option} takes a color as #rrggbb, not {value}")
}

/// Why `look set --unset` refuses the key `key`, which no look sets.
pub fn not_a_look_key(key: &str) -> String {
    format!("look set --unset takes a key that a look sets, such as vtlook or font-size, not {key}")
}

/// Why `look set --font` refuses the option `option`: with --font, look
/// set takes only --size, --dry-run and --install.
pub fn not_with_font(option: &str) -> String {
    format!("look set --font takes only --size, --dry-run and --install, not {option}.")
}

/// Why `look add` and `look set` refuse the option `option` beside
/// `--frit FONT`, where FONT names no font set: the command then gives the
/// look the installed font of that name, as `look set --font` does.
pub fn not_with_font_name(font: &str, option: &str) -> String {
    format!(
        "{font} names no font set, so --frit gives the look the installed font of that name. With such a font, look set takes only --size, --dry-run and --install, not {option}."
    )
}

/// Why `look set` refuses the key `key`, which it is asked both to set
/// with `option` and to unset.
pub fn given_and_unset(key: &str, option: &str) -> String {
    format!("look set cannot both set and unset {key}. Give {option} or --unset {key}, not both.")
}

/// `copy-frit`'s usage error.
pub const COPY_FRIT_TAKES: &str = "copy-frit requires NAME and NEW";

/// `rename-frit`'s usage error.
pub const RENAME_FRIT_TAKES: &str = "rename-frit requires NAME and NEW";

/// `edit-frit`'s usage error.
pub const EDIT_FRIT_TAKES: &str = "edit-frit requires NAME and at least one of --text, --bold, --italic, --bold-italic, --script, --symbols, --emoji, --fallback, --cell or --size";

/// `draft`'s usage error with no subcommand.
pub const DRAFT_TAKES: &str = "draft takes list, new, switch or rm";

/// `draft new`'s usage error.
pub const DRAFT_NEW_TAKES: &str = "draft new takes at most one name";

/// Why `draft rm` with no name removes nothing: no draft is current.
pub const NO_CURRENT_DRAFT: &str = "there is no current draft to remove";

/// `draft`'s usage error for a subcommand it does not take, which lists its forms.
pub const DRAFT_FORMS: &str =
    "draft takes list, new [NAME] [--from installed|empty|DRAFT], switch NAME or rm [NAME]";

/// `history`'s usage error.
pub const HISTORY_TAKES: &str = "history takes no arguments";

/// `undo`'s usage error.
pub const UNDO_TAKES: &str = "undo takes no arguments";

/// `redo`'s usage error.
pub const REDO_TAKES: &str = "redo takes no arguments";

/// The undo step of `new`, which starts the draft again from vtium's
/// defaults, named as File › New… names that starting point. `undo` says
/// it when it takes the step back.
pub const NEW_FROM_DEFAULTS: &str = "New from vtium's defaults";

/// `restore`'s usage error.
pub const RESTORE_TAKES: &str = "restore takes at most one number";

/// What `restore N --apply --dry-run` says last when the check passes.
pub const APPLY_DRY_RUN_PASSES: &str =
    "Validation passed. Dry run (--dry-run). No files copied to the draft or installed.";

/// What `restore N --apply --dry-run` says last when the check finds
/// problems.
pub const APPLY_DRY_RUN_PROBLEMS: &str =
    "Validation found problems. Dry run (--dry-run). No files copied to the draft or installed.";

/// `restore --default`'s usage error, for a number or `--apply` beside it.
pub const RESTORE_DEFAULT_TAKES: &str =
    "restore --default takes only --yes and --dry-run, and installs without --apply";

/// `restore`'s usage error for `--yes` without `--default`.
pub const YES_GOES_WITH_DEFAULT: &str = "--yes goes with restore --default";

/// The name `restore --default` gives the draft it makes, or the start of
/// it when a draft already has the name.
pub const DEFAULT_DRAFT: &str = "default";

/// Why `restore --default` installs nothing with no terminal to ask at
/// and no `--yes`.
pub const DEFAULT_NEEDS_YES: &str = "Nothing installed: restore --default asks before it replaces vtium.conf, but standard input is not a terminal. To install vtium's default configuration with no question, run vtium-config restore --default --yes.";

/// What `restore --default` says when the installed vtium.conf at `path`
/// is already vtium's default configuration.
pub fn already_default(path: impl Display) -> String {
    format!("Nothing to install: {path} is already vtium's default configuration.")
}

/// What `restore --default` says it replaces, below the difference it
/// shows: the vtium.conf at `path`, which the history then keeps.
pub fn default_replaces(path: impl Display) -> String {
    format!(
        "restore --default replaces {path} with vtium's default configuration. vtium-config keeps the replaced file as a snapshot. vtium-config restore 1 --apply puts the snapshot back."
    )
}

/// What `restore --default` says it replaces when no vtium.conf is
/// installed at `path`.
pub fn default_replaces_nothing(path: impl Display) -> String {
    format!(
        "restore --default installs vtium's default configuration as {path}. No vtium.conf is installed there now."
    )
}

/// `restore --default`'s question at a terminal, its gate; the answer is
/// typed after it on the same line.
pub const DEFAULT_QUESTION: &str = "Install vtium's default configuration?";

/// Why `restore --default` installs nothing after a no to its question.
pub const DEFAULT_NOT_INSTALLED: &str =
    "Installation canceled. The installed vtium.conf and your drafts are unchanged.";

/// What `restore --default --dry-run` says last when the check passes.
pub const DEFAULT_DRY_RUN_PASSES: &str =
    "Validation passed. Dry run (--dry-run). No draft created or installed.";

/// What `restore --default --dry-run` says last when the check finds
/// problems.
pub const DEFAULT_DRY_RUN_PROBLEMS: &str =
    "Validation found problems. Dry run (--dry-run). No draft created or installed.";

/// `library`'s usage error with no subcommand.
pub const LIBRARY_TAKES: &str = "library takes list, add, take or rm";

/// `library`'s usage error for a form it does not take, which lists its forms.
pub const LIBRARY_FORMS: &str = "library takes list, add look|display-group NAME, add rule N, take look|display-group NAME, take rule N or rm look|display-group NAME or rm rule N";

/// `edit`'s usage error.
pub const EDIT_TAKES: &str = "edit takes only --install";

/// The usage error for an option given with no value after it.
pub fn needs_a_value(option: &str) -> String {
    format!("{option} needs a value")
}

/// The usage error for an option the command does not take.
pub fn unknown_option(option: &str) -> String {
    format!("unknown option {option}")
}

/// The usage error for a rule number that is not one.
pub fn not_a_rule_number(word: &str) -> String {
    format!("{word:?} is not a rule number. Rule numbers start at 1")
}

/// The name `--dry-run`'s difference gives the file at `path` as the
/// change would leave it.
pub fn after(path: &str) -> String {
    format!("{path} (after)")
}

/// The name `diff` gives the file at `path` as installing the draft would
/// write it.
pub fn after_install(path: &str) -> String {
    format!("{path} (after install)")
}

/// What `--dry-run` says when the check passes.
pub const DRY_RUN_PASSES: &str = "Validation passed. Dry run (--dry-run). No files written.";

/// What `--dry-run` says when the check finds problems.
pub const DRY_RUN_PROBLEMS: &str =
    "Validation found problems. Dry run (--dry-run). No files written.";

/// What a command says when its change leaves the draft as it was.
pub fn unchanged(name: &str) -> String {
    format!("draft {name} unchanged")
}

/// What a command says of each file it writes, at `path`.
pub fn wrote(path: impl Display) -> String {
    format!("wrote {path}")
}

/// What `remove-frit` says when it takes back a font set the draft added,
/// at `path`.
pub fn removed(path: impl Display) -> String {
    format!("removed {path}")
}

/// Why `remove-frit` removes nothing: no installed font set is named
/// `font_set`, and the draft adds none.
pub fn nothing_to_remove(font_set: &str, name: &str) -> String {
    format!(
        "There is no font set named {font_set} to remove: no installed font set has that name, and draft {name} does not add one."
    )
}

/// The usage error of `revert` and `new`, which take only `--dry-run`.
pub fn takes_only_dry_run(command: &str) -> String {
    format!("{command} accepts only --dry-run")
}

/// What `revert --dry-run` and `new --dry-run` say the command would lose:
/// the `lines` of the draft, then each change `beside` it.
pub fn would_lose(command: &str, lines: &str, name: &str, beside: &[String]) -> String {
    let beside: String = beside.iter().map(|w| format!(", and {w}")).collect();
    format!("{command} would lose {lines} of draft {name}{beside}")
}

/// `rule`'s usage error for a subcommand it does not take.
pub fn rule_not(sub: &str) -> String {
    format!("rule takes add, set, move or rm, not {sub}")
}

/// `route`'s usage error with no subcommand.
pub const ROUTE_TAKES: &str = "route takes add, set, rm or use";

/// `route`'s usage error for a subcommand it does not take.
pub fn route_not(sub: &str) -> String {
    format!("route takes add, set, rm or use, not {sub}")
}

/// `route add`'s and `route use`'s usage error.
pub fn route_parts_take(sub: &str) -> String {
    format!("route {sub} takes no word of its own. Name the parts with --display and --input")
}

/// `route set`'s usage error.
pub const ROUTE_SET_TAKES: &str = "route set requires NAME, the name of the route's display group";

/// `route set`'s usage error when it names nothing to change.
pub const ROUTE_SET_NEEDS: &str =
    "route set requires at least one of --display, --input, --name and --look";

/// `route rm`'s usage error.
pub const ROUTE_RM_TAKES: &str = "route rm requires NAME, the name of the route's display group";

/// `label`'s usage error.
pub const LABEL_TAKES: &str = "label requires PART and LABEL. An empty LABEL removes the label";

/// `label`'s usage error when it names both kinds of part.
pub const LABEL_ONE_KIND: &str = "label takes --display or --input, not both";

/// `display-group set`'s usage error for a `--switch-on-enter` value it
/// does not take.
pub fn yes_or_no(value: &str) -> String {
    format!("--switch-on-enter takes yes or no, not {value}.")
}

/// What `display-group rm` says of the `rules`, separated by commas, that
/// still send to the display group it removed.
pub fn rules_still_send(rules: &str, name: &str) -> String {
    format!(
        "rules {rules} still send to {name}. The check reports these rules until you change or remove each one"
    )
}

/// `display-group`'s usage error for a subcommand it does not take.
pub fn head_not(sub: &str) -> String {
    format!("display-group takes add, set, rm or active, not {sub}")
}

/// The note on standard error when a command line names `old`, the old
/// words of the command `new`, such as `head` for `display-group`. For
/// one release vtium-config runs the old words as the new command.
///
/// References:
/// - ADR-1520 D8, "The migration": a renamed command still runs for one
///   release and prints a warning that names the new word.
pub fn old_command(old: &str, new: &str) -> String {
    format!(
        "vtium-config {old} is the old name of this command. vtium-config runs it as vtium-config {new}. Write vtium-config {new}."
    )
}

/// `look`'s usage error for a subcommand it does not take.
pub fn look_not(sub: &str) -> String {
    format!("look takes add, set, copy, rm or use, not {sub}")
}

/// Why `draft new` refuses `name` as a draft's name.
pub fn bad_draft_name(name: &str) -> String {
    format!(
        "{name:?} cannot be a draft's name. A draft's name has 1 to 64 letters, digits, '.', '_', '+' or '-'"
    )
}

/// What `draft new` and `draft switch` say of the draft they make current.
pub fn now_current(name: &str) -> String {
    format!("draft {name} is now current")
}

/// What `draft rm` says once it removed the draft.
pub fn removed_draft(name: &str) -> String {
    format!("removed draft {name}")
}

/// Why `restore` restores nothing: there is no earlier file `n`.
pub fn no_earlier_file(n: usize) -> String {
    format!("there is no snapshot {n}. vtium config history lists the snapshots")
}

/// Why `edit` leaves the draft as it was: the editor failed.
pub fn editor_failed(editor: &str) -> String {
    format!("the editor {editor} failed, so the draft is unchanged")
}
