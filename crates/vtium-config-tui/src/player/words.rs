//! What the macro player says, on the message row, under F1, on standard
//! output in headless play and in a live run's log: why a live run does
//! not start, the line it logs before a real command, how a run stopped
//! or ended, why a step failed, and what a scratch copy would have done
//! in place of a real command.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - ADR-1208 D5: the scratch copy, the live run and its log.
//! - ADR-1208 D6: the failure report.
//! - ADR-1516 D3: why `Choose`, `Choose … For` and `Erase` fail.

use std::fmt::Display;
use std::path::Path;

/// A live run with no log to write each real command to.
pub const NO_LOG: &str =
    "vtium-config: a live run has no log to write its commands to, so it does not run.";

/// The line that refuses a live run asked for by one side alone, or
/// `None` where both or neither ask: the macro `file` with `set_live`
/// for its Set Live, and `flag` for `--live`.
pub fn live_mismatch(file: &str, set_live: bool, flag: bool) -> Option<String> {
    match (set_live, flag) {
        (true, false) => Some(format!(
            "vtium-config: {file} asks for a live run with Set Live, but --live is missing."
        )),
        (false, true) => Some(format!(
            "vtium-config: --live asks for a live run, but {file} does not start with Set Live."
        )),
        _ => None,
    }
}

/// The command Save runs to save the configuration `name`, as a live run
/// logs it.
pub fn save_command(name: &str) -> String {
    let target = crate::save::privileged::TARGET;
    format!("sudo vtium-config apply, saving {name} to {target}")
}

/// The line a live run logs before a real command.
pub fn logged(file: &str, line: usize, command: &str) -> String {
    format!("live macro {file} line {line} runs: {command}")
}

/// A real command whose line could not be logged, for the reason `why`.
pub fn unlogged(why: &str) -> String {
    format!("vtium-config cannot log the command, so it does not run it: {why}")
}

/// The message row after a key from the terminal stopped the macro at
/// `line`, the step `step`.
pub fn stopped(line: usize, step: &str) -> String {
    if line == 0 {
        return "A key from the terminal stopped the macro before its first step.".to_owned();
    }
    format!("A key from the terminal stopped the macro at line {line}: {step}.")
}

/// The message row once the macro ended, which fits one line at 80
/// columns for a file name of up to 40 characters.
pub fn ended(file: &str, line: usize) -> String {
    format!("{file} ended after line {line}: every step passed.")
}

/// The message row after a step failed: the report's first line, and F1
/// for the rest.
pub fn failed(first: &str) -> String {
    format!("{first} Press [F1] for more.")
}

/// The heading in a failure report over the screen as it was, which
/// follows on the lines after it.
pub const THE_SCREEN: &str = "The screen:";

/// The line headless play prints for each step that passed: the macro
/// `file`, the step's `line` and the step.
pub fn step_ok(file: &str, line: usize, step: &impl Display) -> String {
    format!("{file}:{line}: {step}: ok")
}

/// The first line of the report of an `Expect At` that failed: the macro
/// `file`, the step's `line`, the place the step expects, `expected`, and
/// the place vtium-config is on, `at`, each a name that [`place`] gives.
pub fn expected_at(file: &str, line: usize, expected: &str, at: &str) -> String {
    let is_on = is_on(at);
    format!("{file}, line {line}, expects {expected}. {is_on}")
}

/// Where vtium-config is when an `Expect At` failed, `at`, a name that
/// [`place`] gives: the second sentence of the report's first line, and
/// the message row of a fix whose macro failed there.
pub fn is_on(at: &str) -> String {
    format!("vtium-config is on {at}.")
}

/// A person's name for the node `node` of ADR-1403's interface tree, as
/// a failed `Expect At` names the place it expects and the place
/// vtium-config is on. A node with no name here keeps its id.
pub fn place(node: &str) -> String {
    match node {
        "tui" => "the TUI",
        "flow" => "the Flow tab",
        "flow.detail" => "a part's detail on the Flow tab",
        "flow.detail.typing" => "the label field of a part's detail",
        "flow.detail.choices" => "the choices of a part's detail",
        "flow.info" => "the detail of a part in CONFIGURATION",
        "flow.card" => "a route's card",
        "flow.card.list" => "the list box of a route's card",
        "flow.card.typing" => "a text field of a route's card",
        "flow.new-card" => "the card of NEW ROUTE",
        "flow.maker" => "a part maker on the Flow tab",
        "flow.maker.picker" => "the filter picker of a part maker",
        "flow.maker.picker.typing" => "the text field of the filter picker",
        "flow.others" => "the list of other inputs",
        "flow.policy" => "the list box of the policies",
        "looks" => "the Looks tab",
        "looks-resources" => "the color schemes and pointer themes of the Looks tab",
        "looks.look" => "a look's card",
        "looks.look.list" => "the list box of a look's card",
        "looks.look.typing" => "a text field of a look's card",
        "looks.font-set" => "a font set's detail",
        "looks.palette" => "a color scheme's detail",
        "looks.pointer" => "a pointer theme's detail",
        "looks.scheme-name" => "the name field of a color scheme",
        "looks.scheme-edit" => "the color scheme editor",
        "looks.scheme-edit.list" => "the list box of the color scheme editor",
        "looks.scheme-edit.typing" => "a color field of the color scheme editor",
        "looks.new-frit" => "the form for a new font set",
        "looks.new-frit.typing" => "a text field of the font set form",
        "looks.new-frit.list" => "the list box of the font set form",
        "looks.font-set-name" => "the name field of a font set",
        "fonts" => "the Fonts tab",
        "fonts.filter" => "the filters of the Fonts tab",
        "fonts.add-to-set" => "the question of Add to a font set",
        "fonts.font" => "a font's detail",
        "fonts.card" => "a font's card",
        "fonts.card.looks" => "the list of looks under a font's card",
        "effects" => "the Effects tab",
        "effects.filter" => "the filters of the Effects tab",
        "effects.effect" => "an item's detail on the Effects tab",
        "settings" => "the Settings tab",
        "settings.section" => "a section of the Settings tab",
        "settings.section.typing" => "the value field of a setting",
        "settings.section.list" => "the list box of a setting",
        "help" => "the Help tab",
        "any" => "a screen over a tab",
        "any.question.confirm" => "the question before an action",
        "any.question.deactivate" => "the question before a deactivation",
        "any.question.system-font" => "the question before a system font install",
        "any.question.missing-font" => "the question about a missing font",
        "any.question.window-ops" => "the question about Text area size set by programs",
        "any.question.quit" => "the question before Quit",
        "any.question.anyway" => "the question before Save saves anyway",
        "any.problems.anyway" => "the Problems list under the question before Save saves anyway",
        "any.use" => "the countdown of Use",
        "any.too-small" => "the screen for a terminal that is too small",
        "any.about" => "the help that [F1] opens",
        "any.search" => "the search row",
        "any.search.list" => "the search row of a list box",
        "any.filter" => "a list with a filter",
        "any.find" => "Find",
        "any.menu.file" => "the File menu",
        "any.menu.file.open" => "the Open submenu",
        "any.menu.file.history" => "the History submenu",
        "any.menu.file.manage" => "Manage configurations",
        "any.menu.file.manage.typing" => "the name field of Manage configurations",
        "any.menu.actions" => "the Actions menu",
        "any.history.version" => "the sheet of a snapshot",
        "any.history.view" => "the changes of a snapshot",
        "any.problems" => "the Problems screen",
        "any.save" => "Save's review",
        "any.save.restart" => "Save's question about a restart",
        "any.save.done" => "Save's last screen",
        "any.save.trial" => "Save's live trial screen",
        "any.changes" => "Show changes",
        "any.editor" => "Edit as text",
        "any.new" => "File › New…",
        _ => node,
    }
    .to_owned()
}

/// Why a step failed after the TUI exited with `status`: every step
/// but a comment, a blank line and a `Sleep` fails once the TUI has left.
pub fn has_exited(status: u8) -> String {
    format!("the TUI has exited, with status {status}.")
}

/// Why `Type` failed: the character `c` is no key a terminal sends.
pub fn cannot_type(c: char) -> String {
    format!("{c:?} cannot be typed: it is no key a terminal sends.")
}

/// Why `Click` failed: the menu item `label` is greyed out for the
/// reason `why`.
pub fn greyed(label: &str, why: &str) -> String {
    format!("{label:?} is greyed out ({why}) and has no letter to press.")
}

/// Why `Click` failed: the highlight stopped short of `label`.
pub fn stops_before(label: &str) -> String {
    format!("the highlight stops before it reaches {label:?}.")
}

/// Why `Click` failed: no line of the viewer is highlighted to move from
/// toward `label`.
pub fn no_line_highlighted(label: &str) -> String {
    format!("nothing in the viewer is highlighted, so no key moves to {label:?}.")
}

/// Why `Click` failed: no line of the viewer begins with `label`.
pub fn no_line_begins(label: &str) -> String {
    format!("no line of the viewer begins with {label:?}.")
}

/// Why a field read failed: no line or box of the viewer begins with
/// `label`. A test runner shows it when a step reads a field.
pub fn no_field(label: &str) -> String {
    format!("the viewer shows no field labelled {label:?}.")
}

/// Why `Click` failed: no box of the viewer begins with `label`.
pub fn no_box_begins(label: &str) -> String {
    format!("no box of the viewer begins with {label:?}.")
}

/// Why `Click` failed: no box of the viewer is highlighted to move from
/// toward `label`.
pub fn no_box_highlighted(label: &str) -> String {
    format!("no box of the viewer is highlighted, so no key moves to {label:?}.")
}

/// Why `Click` failed: the screen shows no `label`.
pub fn no_label(label: &str) -> String {
    format!("the screen shows no {label:?} to click.")
}

/// Why `Click` failed: the screen shows no `label`, and moving the
/// highlight to each end of the viewer's list did not bring it into
/// sight.
pub fn nowhere_to_click(label: &str) -> String {
    format!(
        "the screen shows no {label:?} to click, with the highlight moved to either end of the list."
    )
}

/// Why `Choose` failed: the screen shows no `label`, and moving the
/// highlight to each end of the viewer's list did not bring it into
/// sight.
pub fn nowhere_to_choose(label: &str) -> String {
    format!(
        "the screen shows no {label:?} to choose, with the highlight moved to either end of the list."
    )
}

/// Why `Choose … For` failed: the viewer shows no line that begins with
/// `field`, and moving the highlight to each end of the viewer's list did
/// not bring one into sight.
pub fn nowhere_to_set(field: &str) -> String {
    format!(
        "no line of the viewer begins with {field:?}, with the highlight moved to either end of the list."
    )
}

/// Why `Click` or `Choose` failed: `n` keys moved the highlight through
/// the viewer's list without reaching either end of it, and no line or
/// box brought into sight on the way began with `label`.
pub fn scroll_gave_up(label: &str, n: usize) -> String {
    format!(
        "the list still had more after {n} keys that moved through it, and none brought {label:?} into sight."
    )
}

/// Why `Choose` failed: no menu item, button or line on the screen is
/// `label`.
pub fn no_choice(label: &str) -> String {
    format!("the screen shows no {label:?} to choose.")
}

/// Why `Choose … For` failed: the line `field` offers no choice that
/// begins with `value`.
pub fn no_such_choice(value: &str, field: &str) -> String {
    format!("{field:?} offers no choice {value:?}.")
}

/// Why `Erase` failed: nothing is being typed at the node `node`.
pub fn nothing_typed(node: &str) -> String {
    format!("nothing is being typed at {node}, so there is no text to erase.")
}

/// Why `Erase` failed: a Backspace ended the typing at the node `node`
/// before the text was empty.
pub fn erase_ended_typing(node: &str) -> String {
    format!("a Backspace ended the typing before the text was empty, and the TUI is at {node}.")
}

/// Why `Erase` failed: the text still changed after `n` Backspaces.
pub fn erase_never_empty(n: usize) -> String {
    format!("the text is still not empty after {n} Backspaces.")
}

/// Why `Click` failed: the place `place` shows `label` twice, at the
/// two places `at`, each as [`cell`] or [`in_groups`] names it.
pub fn twice(place: &str, label: &str, at: &[String]) -> String {
    let at = at.join(" and ");
    format!("{place} shows {label:?} twice, {at}.")
}

/// A cell of the screen where [`twice`] found the label: its row and its
/// column.
pub fn cell(row: u16, column: u16) -> String {
    format!("at row {row} column {column}")
}

/// The groups over a line where [`twice`] found the label in a closed
/// group: each group's name, outermost first.
pub fn in_groups(groups: &[&str]) -> String {
    let groups = groups.join(" › ");
    format!("in {groups}")
}

/// Where a step looks for a line inside closed groups: the open tab's
/// list, with the groups that hold the line.
pub const LIST: &str = "the tab's list";

/// Where `Click` looks first: the open menu.
pub const OPEN_MENU: &str = "the open menu";

/// Where `Click` looks next: the action bar.
pub const ACTION_BAR: &str = "the action bar";

/// Where `Click` looks next: the menus and tabs of the top row.
pub const TOP_ROW: &str = "the top row";

/// Where `Click` looks last: the viewer.
pub const VIEWER: &str = "the viewer";

/// Why `Click` failed: the key of what it found, `what`, has no name in
/// a macro.
pub fn key_has_no_name(what: &str) -> String {
    format!("its key, {what}, has no name in a macro, so no step can press it.")
}

/// The key of a menu or a tab, as [`key_has_no_name`] names it.
pub const ALT_LETTER: &str = "an Alt letter";

/// Why a key cannot be pressed: a terminal sends nothing for `press`.
pub fn sends_nothing(press: &impl Display) -> String {
    format!("{press} cannot be pressed: a terminal sends nothing for it.")
}

/// Why a key cannot be pressed: a terminal sends `press` as the bytes
/// `sent`, which the TUI reads as `read`.
pub fn sends_other(press: &impl Display, sent: &str, read: &str) -> String {
    format!(
        "{press} cannot be pressed: a terminal sends it as {sent}, which the TUI reads as {read}."
    )
}

/// What the TUI reads from bytes that make no event.
pub const NO_KEY: &str = "no key";

/// What the TUI reads from bytes that make events but no key.
pub const NO_KEY_BUT_REPORT: &str = "no key, but a report or a reply";

/// What the TUI reads from bytes that make `n` events: the keys among
/// them, in order.
pub fn inputs(n: usize, keys: &[String]) -> String {
    let keys = keys.join(" then ");
    format!("{n} inputs, {keys}")
}

/// Why `--macro-debug` cannot start: the folder `dir` exists already.
pub fn debug_exists(dir: &Path) -> String {
    let dir = dir.display();
    format!(
        "vtium-config: {dir} exists already: --macro-debug needs a folder that does not exist yet."
    )
}

/// Why debug mode cannot write `path`, with the error `e`.
pub fn cannot_write(path: &Path, e: &std::io::Error) -> String {
    let path = path.display();
    format!("vtium-config cannot write {path}: {e}")
}

/// A scratch copy that could not be made in `path`, with the error `e`.
pub fn cannot_copy(path: &Path, e: &std::io::Error) -> String {
    let path = path.display();
    format!("vtium-config cannot make the scratch copy in {path}: {e}")
}

/// The error [`cannot_copy`] names when every name for a scratch copy is
/// taken.
pub const EVERY_NAME_TAKEN: &str = "every name is taken";

/// Install as a system font… of `source` on a scratch copy.
pub fn scratch_font(source: &Path) -> String {
    let source = source.display();
    format!(
        "On a scratch copy, vtium-config would ready {source} as a system font, and changes nothing."
    )
}

/// A Save on a scratch copy whose draft `name` is missing.
pub fn scratch_no_draft(name: &str) -> String {
    format!("Draft {name} is missing from the scratch copy.")
}

/// A Save on a scratch copy whose draft `name` the check refuses, with
/// what the check found, `problems`, a line each, which F1 shows.
pub fn scratch_refused(name: &str, problems: &[String]) -> String {
    let mut out =
        format!("the check found problems in draft {name}. The scratch copy keeps your changes.");
    for line in problems {
        out.push('\n');
        out.push_str(line);
    }
    out
}

/// What a Save on a scratch copy says it would do: run `command`, which
/// would change `files`.
pub fn scratch_saved(command: &str, files: &[String]) -> String {
    let files = files.join(", ");
    format!(
        "On a scratch copy, Save changes nothing. Save would run {command}, which would change {files}."
    )
}

/// A font set a Save on a scratch copy would write, among the files
/// [`scratch_saved`] names.
pub fn scratch_font_set(name: &str) -> String {
    format!("the font set {name}")
}

/// A font set a Save on a scratch copy would remove.
pub fn scratch_font_set_removed(name: &str) -> String {
    format!("the font set {name}, removed")
}

/// A color scheme a Save on a scratch copy would write.
pub fn scratch_scheme(scheme: &str) -> String {
    format!("the color scheme {scheme}")
}

/// A color scheme a Save on a scratch copy would remove.
pub fn scratch_scheme_removed(scheme: &str) -> String {
    format!("the color scheme {scheme}, removed")
}
