//! What the vtium-config binary says on its standard error and output:
//! the usage errors of its command line, its refusals as root, the errors
//! of `tui` and of `tui --macro FILE`, the advice of `tui` on a terminal
//! too small for it, the lines of `preview FONT...`, and
//! the line a live macro run writes where there is no journal. The words
//! of the commands it hands on, `check`, `install`, the flow's commands
//! and the rest, live in vtium-config-core, and the TUI's in its tabs and
//! in vtium-config-tui.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - ADR-1200 D4: one line a result, and exit 2 on a usage error.

use std::fmt::Display;
use std::path::Path;

/// A line vtium-config writes on standard error: its name, then `why`.
pub fn says(why: &str) -> String {
    format!("vtium-config: {why}")
}

/// The line after a usage error, which points at the help.
pub const TRY_HELP: &str = "Try vtium-config --help.";

/// The binary cannot close the descriptors it inherited on exec, with
/// the error `e`, so it runs no command.
pub fn cannot_start_safely(e: &dyn Display) -> String {
    format!("cannot start safely: cannot mark inherited file descriptors close-on-exec: {e}")
}

/// As root, the path or program option `option` is refused.
pub fn option_as_root(option: &str) -> String {
    format!(
        "{option} cannot be used as root: as root, vtium-config reads and writes only /etc/vtium and its font set directory, and checks files with the vtium it was built with"
    )
}

/// As root, the step `arg` that releases the TUI's signals and runs
/// another program is refused.
pub fn internal_step_as_root(arg: &str) -> String {
    format!(
        "{arg} cannot be used as root: it is an internal step of the full-screen tool, which runs as your user"
    )
}

/// As root, `tui` and `new-frit` alone, which open the TUI, are refused.
pub const TUI_NOT_AS_ROOT: &str =
    "do not run this as root. Run vtium config as yourself; it asks for sudo when it installs.";

/// As root, the TUI refuses to start, should it be reached past the
/// command line's own refusal.
pub const START_NOT_AS_ROOT: &str =
    "do not run this as root. Run it as yourself; it asks for sudo when it installs.";

/// As root, the command `command`, which reads files the user names or
/// starts the glyph helper, is refused.
pub fn command_as_root(command: &str) -> String {
    format!(
        "run vtium config {command} as yourself, not as root: it needs no root, and as root it could read files that only you should choose"
    )
}

/// A usage error: the argument `arg` is not UTF-8.
pub fn not_utf8(arg: &str) -> String {
    format!("{arg} is not UTF-8")
}

/// A usage error: the option `option` comes last, with no value after
/// it.
pub fn needs_value(option: &str) -> String {
    format!("{option} needs a value")
}

/// A usage error: the option `option`, before any command, is not one
/// vtium-config takes.
pub fn unknown_option(option: &str) -> String {
    format!("unknown option {option}")
}

/// A usage error: the command `command` is not one vtium-config has.
pub fn unknown_command(command: &str) -> String {
    format!("unknown command {command}")
}

/// A usage error: `command`, `new-frit`, with nothing after it opens the
/// TUI, so it needs a terminal.
pub fn fonts_away_from_terminal(command: &str) -> String {
    format!("{command} takes FONT..., --from FILE or --template away from a terminal")
}

/// A usage error: `tui` with an argument that is not one of its options.
pub const TUI_TAKES_NO_ARGUMENT: &str = "tui takes no argument";

/// A usage error: `tui` away from a terminal, with no macro to play.
pub const TUI_NEEDS_TERMINAL: &str = "tui needs a terminal, or --macro FILE to play with none";

/// A usage error: a command of the flow's that reached the command line's
/// last arm, which only works on the draft.
pub const WORKS_ON_DRAFT: &str = "this command works on the draft";

/// A usage error: `serve` with an argument.
pub const SERVE_TAKES_NO_ARGUMENT: &str = "serve takes no argument";

/// A usage error: `--sandbox` with `value`, which is neither on nor off.
pub fn sandbox_on_or_off(value: &str) -> String {
    format!("--sandbox is on or off, and {value:?} is neither")
}

/// A usage error of `tui`: the option `option` is given twice.
pub fn given_twice(option: &str) -> String {
    format!("{option} is given twice")
}

/// A usage error of `tui`: `other` is none of its options.
pub fn tui_takes(other: &str) -> String {
    format!("tui takes --macro FILE, --macro -, --live and --macro-debug DIR, not {other}")
}

/// A usage error of `tui`: `--live` with no macro to play.
pub const LIVE_NEEDS_MACRO: &str = "--live plays a macro, so it needs --macro";

/// A usage error of `tui`: `--macro-debug` with no macro to play.
pub const DEBUG_NEEDS_MACRO: &str = "--macro-debug needs --macro";

/// A live macro run refused because the switch `key` is off in the
/// vtium.conf at `conf`.
pub fn live_runs_off(key: &str, conf: &Path) -> String {
    let conf = conf.display();
    format!("live macro runs are off on this machine: {key} is off in {conf}.")
}

/// Why a vtium.conf that fails its check fails it, when the check names
/// no error.
pub const CANNOT_BE_READ: &str = "it cannot be read";

/// A live macro run refused because the vtium.conf at `conf` fails its
/// owner and mode check for `why`, so the switch `key` cannot be trusted.
pub fn live_runs_unknown(conf: &Path, why: &str, key: &str) -> String {
    let conf = conf.display();
    format!(
        "live macro runs are off: {conf} does not pass its check ({why}), so whether {key} allows them is unknown."
    )
}

/// `tui` on a terminal of `cols` by `rows`, smaller than the `need_cols`
/// by `need_rows` the TUI draws on: the TUI does not start, and the lines
/// below say the way back.
pub fn start_too_small(cols: u16, rows: u16, need_cols: u16, need_rows: u16) -> String {
    format!(
        "this terminal is {cols}×{rows}, and vtium-config needs at least {need_cols}×{need_rows}, so it did not start and changed nothing."
    )
}

/// Below [`start_too_small`]: the line before the command that puts back
/// the vtium.conf the last install replaced, which the installed history
/// holds from `when`, in UTC to the minute, where the history says when.
pub fn start_restore_last(when: Option<&str>) -> String {
    match when {
        Some(when) => {
            format!("To put back the vtium.conf that the last install replaced ({when} UTC), run:")
        }
        None => "To put back the vtium.conf that the last install replaced, run:".to_owned(),
    }
}

/// Below [`start_restore_last`], indented on a line of its own: the
/// command that puts back the vtium.conf the last install replaced.
pub const START_RESTORE_COMMAND: &str = "vtium-config restore 1 --apply";

/// Below [`START_RESTORE_COMMAND`]: how to choose another earlier vtium.conf.
pub const START_RESTORE_OTHERS: &str = "vtium-config history lists the earlier files, and vtium-config restore N --apply puts back file N.";

/// Below [`START_RESTORE_OTHERS`]: the line before the command that
/// installs vtium's default configuration, the way back when no earlier
/// vtium.conf gives a usable console.
pub const START_RESTORE_DEFAULT: &str = "If none of them gives a usable console, install vtium's default configuration, which asks you first:";

/// Below the line that says no install has replaced a vtium.conf yet:
/// the line before the command that installs vtium's default
/// configuration.
pub const START_DEFAULT_ONLY: &str =
    "To install vtium's default configuration instead, which asks you first, run:";

/// Below [`START_RESTORE_DEFAULT`] or [`START_DEFAULT_ONLY`], indented
/// on a line of its own: the command that installs vtium's default
/// configuration.
pub const START_DEFAULT_COMMAND: &str = "vtium-config restore --default";

/// The TUI cannot take the terminal, for the error `e`.
pub fn cannot_use_terminal(e: &dyn Display) -> String {
    format!("cannot use this terminal: {e}")
}

/// The macro file at `path` cannot be read, for the error `e`.
pub fn cannot_read_macro(path: &Path, e: &dyn Display) -> String {
    let path = path.display();
    format!("cannot read the macro {path}: {e}")
}

/// A usage error of `preview`: `--size` without a size from 1 to 96.
pub const PREVIEW_SIZE_RANGE: &str = "preview's --size takes 1 to 96 points";

/// A usage error of `preview`: the option `option` is not one it takes.
pub fn preview_no_option(option: &str) -> String {
    format!("preview has no option {option}")
}

/// A usage error of `preview`: no font named.
pub const PREVIEW_NEEDS_FONT: &str = "preview needs at least one font";

/// The size field of a line of `preview`: `points` points.
pub fn points(points: u32) -> String {
    format!("{points} pt")
}

/// The summary field of a line of `preview` where no display was
/// measured: the character cell, `width` by `height` pixels, and how many
/// of the specimen's `of` characters the font draws itself, `covered`.
pub fn cell_summary(width: u32, height: u32, covered: usize, of: usize) -> String {
    format!(
        "character cell {width}x{height}\tcan display {covered} of the preview's {of} characters"
    )
}

/// The summary field of a line of `preview` on a measured display: the
/// character cell, `width` by `height` pixels, the console's grid of
/// `columns` by `rows` characters, and how many of the specimen's `of`
/// characters the font draws itself, `covered`.
pub fn cell_summary_on_console(
    width: u32,
    height: u32,
    columns: u32,
    rows: u32,
    covered: usize,
    of: usize,
) -> String {
    format!(
        "character cell {width}x{height}, console {columns}x{rows} characters\tcan display {covered} of the preview's {of} characters"
    )
}

/// What the journal's socket returns when it took only part of a live
/// run's line.
pub const JOURNAL_TOOK_PART: &str = "the journal took part of the line";

/// A live run's line refused by the journal at `socket`, for `journal`,
/// and by standard error, for `e`, so the step fails and its command does
/// not run.
pub fn journal_and_stderr_refused(socket: &Path, journal: &dyn Display, e: &dyn Display) -> String {
    let socket = socket.display();
    format!(
        "the journal at {socket} cannot take it ({journal}), and standard error cannot either ({e})"
    )
}
