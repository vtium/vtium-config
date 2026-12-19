//! What the commands `activate`, `deactivate` and `active` print, the
//! states and origins the tabs show beside an active resource, the
//! warnings before a deactivation, and the errors of a draft's
//! `NAME.batch` file and of the batch file.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - ADR-1205 D4, as amended on 2026-11-27: what `vtium config active`
//!   prints.
//! - ADR-1205 D8: deactivating a resource warns and names the looks that
//!   use it.

/// A failure of `activate`, `deactivate` or `active` on standard error,
/// after the program's name.
pub fn failed(why: &str) -> String {
    format!("vtium-config: {why}")
}

/// The line after a usage error of `activate`, `deactivate` or `active`.
pub const TRY_HELP: &str = "Try vtium-config --help.";

/// An option `activate` or `deactivate` does not take.
pub fn no_option(command: &str, option: &str) -> String {
    format!("{command} takes no option {option}")
}

/// `activate --needed` given paths as well.
pub fn needed_or_paths(command: &str) -> String {
    format!("{command} takes either --needed or the paths of resources, not both")
}

/// `activate` or `deactivate` given no path.
pub fn needs_paths(command: &str) -> String {
    format!("{command} takes the path of one or more resources")
}

/// `--dry-run` and `--install` given together.
pub const DRY_RUN_OR_INSTALL: &str = "give --dry-run or --install, not both";

/// `active` given an argument.
pub const ACTIVE_TAKES_NONE: &str = "active takes no arguments";

/// The state of the built-in font, in `active`'s third column and the tabs.
pub const ALWAYS_ACTIVE: &str = "always active";

/// The state of a resource the system lacks and the draft leaves so.
pub const NOT_ACTIVE: &str = "not active";

/// The state of a resource the draft activates.
pub const ACTIVATES: &str = "activates on install";

/// The state of a resource the draft deactivates.
pub const DEACTIVATES: &str = "deactivates on install";

/// Where the built-in font's state comes from, in `active`'s fourth
/// column.
pub const BUILT_IN: &str = "built in";

/// Where a state comes from when the draft makes it, in `active`'s fourth
/// column and after a font turned off in the draft.
pub const THE_DRAFT: &str = "the draft";

/// Where a resource's state comes from when the list of a fresh install
/// activates it, in `active`'s fourth column.
pub const FRESH_INSTALL: &str = "fresh install";

/// The state `vtium config active` prints for a path that a list
/// activates and where no file is installed, and the reason the Fonts tab
/// gives for a font with no file.
pub const NOT_INSTALLED: &str = "not installed";

/// The first column of `activate`'s line for a resource already active.
pub const ALREADY_ACTIVE: &str = "already active";

/// The first column of `activate`'s line for a resource the draft already
/// activates.
pub const ALREADY_ACTIVATES: &str = "already activates on install";

/// The first column of `activate --needed`'s line for a font turned off
/// on purpose.
pub const STAYS_OFF: &str = "stays off";

/// The last column of `activate --needed`'s line for a font turned off
/// on purpose: where it is turned off.
pub fn turned_off_in(by: &str) -> String {
    format!("turned off on purpose in {by}")
}

/// The first column of `activate --needed`'s line for a font it cannot
/// activate.
pub const CANNOT_ACTIVATE: &str = "cannot activate";

/// An activation refused because the batch file would grow past what
/// vtium reads.
pub fn list_full(kib: usize, change: &str, kind: &str) -> String {
    format!(
        "vtium-config did not {change} this {kind}, because the list of active resources is full. vtium reads at most {kib} KiB of that list, about a thousand paths. Deactivate resources that you do not use to make room."
    )
}

/// `deactivate` of a resource that is not active.
pub fn not_active_nothing_to_deactivate(path: &str) -> String {
    format!("Nothing to deactivate: {path} is not active.")
}

/// Changes refused because the batch file they make is longer than vtium
/// reads.
pub fn too_long(kib: usize, len: usize) -> String {
    format!(
        "These changes would make the list of active resources too long. vtium reads at most {kib} KiB of the list, about a thousand paths. With these changes, the list is {len} bytes. Activate fewer resources, or deactivate resources that you do not use."
    )
}

/// The line after the reasons a change was refused.
pub fn nothing_changed(name: &str) -> String {
    format!("No changes made. The same resources are active in draft {name}.")
}

/// The last line of `activate` or `deactivate` with `--dry-run`.
pub const DRY_RUN_SAVED_NOTHING: &str = "Dry run only. vtium-config made no changes (--dry-run).";

/// `activate` of the built-in font.
pub const BUILT_IN_ALWAYS_ACTIVE: &str = "The built-in font is always active.";

/// `deactivate` of the built-in font, which it refuses.
pub const BUILT_IN_CANNOT_DEACTIVATE: &str =
    "The built-in font is always active. You cannot deactivate the built-in font.";

/// A word given to `activate` or `deactivate` that is not a plain absolute
/// path.
pub fn not_a_path(word: &str) -> String {
    format!(
        "{word} is not the path of a resource. Give the absolute path of the resource, with no .., such as /usr/share/fonts/TTF/Hack-Regular.ttf."
    )
}

/// `active`'s last line when there is no batch file.
pub fn no_batch_file(file: &str) -> String {
    format!("vtium uses the resources of a fresh install, because {file} does not exist.")
}

/// A line of the batch file that is not UTF-8, which vtium-config cannot
/// keep in the file it writes.
pub fn not_utf8(file: &str, line: usize) -> String {
    format!(
        "{file}:{line}: this line is not UTF-8 text. vtium ignores the line. vtium-config cannot keep the line in the file that vtium-config writes. As root, fix or remove the line, then install again."
    )
}

/// A line of a draft's `NAME.batch` that starts `install` but does not
/// read as one.
pub fn bad_install_line(file: &str, n: usize) -> String {
    format!(
        "{file} line {n}: vtium-config cannot read this line. An install line reads install SOURCE, a tab, and TARGET, with absolute paths."
    )
}

/// A line of a draft's `NAME.batch` that does not read as a change.
pub fn bad_change_line(file: &str, n: usize) -> String {
    format!(
        "{file} line {n}: vtium-config cannot read this line. Each line reads activate PATH or deactivate PATH, with an absolute path."
    )
}

/// How many changes a draft makes to the active resources, in the state
/// line and `revert --dry-run`.
pub fn resource_changes(n: usize) -> String {
    match n {
        1 => "1 change to the active resources".to_owned(),
        n => format!("{n} changes to the active resources"),
    }
}

/// The detail line of a resource that something activates, where `from`
/// is one of the texts below that say where the activation comes from.
pub fn active_from(from: &str) -> String {
    format!("Active: {from}")
}

/// The detail line of a resource that a line of batch.conf turns off,
/// where `from` is one of the texts below that say so.
pub fn not_active_from(from: &str) -> String {
    format!("Not active: {from}")
}

/// Where the activation of a resource that batch.conf lists comes from,
/// in its detail line and on its own in the Fonts tab's From fact.
pub const BATCH_FILE_LISTS: &str = "batch.conf lists this resource.";

/// Where the activation of a resource that the list of a fresh install
/// activates comes from, in its detail line and on its own in the Fonts
/// tab's From fact.
pub const FRESH_INSTALL_ACTIVATES: &str = "the list of a fresh install activates this resource.";

/// Where the activation of a resource that a package's list activates
/// comes from, in its detail line and on its own in the Fonts tab's From
/// fact.
pub fn package_activates(name: &str) -> String {
    format!("the {name} package activates this resource.")
}

/// Where the activation of a resource that one of root's lists activates
/// comes from, in its detail line and on its own in the Fonts tab's From
/// fact.
pub fn root_list_activates(name: &str) -> String {
    format!("root's list {name} in /etc/vtium/batch.d activates this resource.")
}

/// Why a resource that a list activates is not active, because a line of
/// batch.conf turns it off, in its detail line and on its own in the
/// Fonts tab's From fact.
pub fn batch_file_turns_off_over(list: &str) -> String {
    format!("a line of batch.conf turns off what the {list} list activates.")
}

/// Why a resource is not active, because a line of batch.conf turns it
/// off, in its detail line and on its own in the Fonts tab's From fact.
pub const BATCH_FILE_TURNS_OFF: &str = "a line of batch.conf turns off this resource.";

/// A resource vtium-config cannot judge, because it cannot read the mount
/// table.
pub fn no_mount_table(path: &str, e: &dyn std::fmt::Display) -> String {
    format!(
        "{path}: vtium-config cannot check this file because it cannot read the mount table: {e}."
    )
}

/// A folder given as a pointer theme that holds no pictures.
pub fn not_a_pointer_theme(path: &str) -> String {
    format!(
        "{path}: this folder is not a pointer theme. A pointer theme holds a cursors folder with pictures."
    )
}

/// The warning before a deactivation of the pointer theme vtium.conf's
/// top level, or the look `look`, names.
pub fn deactivate_pointer_theme(look: Option<&str>) -> String {
    match look {
        None => "vtium.conf's pointer-theme names this pointer theme. After the install, each look with no pointer theme of its own shows vtium's own pointer pictures instead.".to_owned(),
        Some(look) => format!(
            "Look {look} uses this pointer theme. After the install, look {look} shows vtium's own pointer pictures instead."
        ),
    }
}

/// The warning before a deactivation of a font that the top level, or the
/// look `look`, uses through the font set `set`.
pub fn deactivate_font(look: Option<&str>, set: &str) -> String {
    match look {
        None => format!(
            "vtium.conf's top level uses this font through the font set {set}. After the install, each display group that uses the top level draws text without this font."
        ),
        Some(look) => format!(
            "Look {look} uses this font through the font set {set}. After the install, look {look} draws text without this font."
        ),
    }
}

/// The warning before a deactivation of a color scheme that the top
/// level, or the look `look`, uses.
pub fn deactivate_palette(look: Option<&str>) -> String {
    match look {
        None => "vtium.conf's top level uses this color scheme. After the install, each display group that uses the top level draws without this color scheme.".to_owned(),
        Some(look) => format!(
            "Look {look} uses this color scheme. After the install, look {look} draws without this color scheme."
        ),
    }
}

/// The warning before a deactivation of a resource of kind `kind` that the
/// top level, or the look `look`, uses through the vtlook `vtlook`.
pub fn deactivate_through_vtlook(look: Option<&str>, kind: &str, vtlook: &str) -> String {
    match look {
        None => format!(
            "vtium.conf's top level uses this {kind} through the vtlook {vtlook}. After the install, each display group that uses the top level draws with no effects."
        ),
        Some(look) => format!(
            "Look {look} uses this {kind} through the vtlook {vtlook}. After the install, look {look} draws with no effects."
        ),
    }
}

/// `activate-shipped` given an argument, which it does not take.
pub fn shipped_takes_none(arg: &str) -> String {
    format!("activate-shipped takes no argument, but got {arg}")
}

/// `activate-shipped` run by a user other than root.
pub const SHIPPED_AS_ROOT: &str = "activate-shipped changes root's list of active resources. Run the command as root: sudo vtium-config activate-shipped";

/// What `activate-shipped` prints after it added `n` resources the package
/// newly ships to the batch file `file`, keeping the earlier file as
/// `backup`, before one line for each resource.
pub fn shipped_added(n: usize, file: &str, backup: &str) -> String {
    match n {
        1 => format!(
            "This vtium ships 1 new resource. vtium-config activated the resource in {file}. vtium-config keeps the earlier file as {backup}. To put back the earlier file, copy {backup} over {file}."
        ),
        _ => format!(
            "This vtium ships {n} new resources. vtium-config activated the resources in {file}. vtium-config keeps the earlier file as {backup}. To put back the earlier file, copy {backup} over {file}."
        ),
    }
}

/// One line of `activate-shipped`'s list of what it activated: its kind,
/// such as font or shader, and its path, separated by tabs.
pub fn shipped_line(kind: &str, path: &str) -> String {
    format!("activated\t{kind}\t{path}")
}

/// What `activate-shipped` prints when vtium refuses the batch file, after
/// the refusal `why`, which names the file and the reason.
pub fn shipped_refused(why: &str) -> String {
    format!("{why} activate-shipped leaves the file unchanged.")
}

/// `activate-shipped`'s failure when the batch file `file` with the lines
/// of the `n` new resources would be `len` bytes, longer than the `max`
/// bytes vtium reads.
pub fn shipped_too_long(file: &str, n: usize, len: usize, max: usize) -> String {
    match n {
        1 => format!(
            "activate-shipped left {file} unchanged. With the line for 1 new resource, {file} would be {len} bytes, longer than the {max} bytes that vtium reads. Remove lines that the file does not need, then run sudo vtium-config activate-shipped again."
        ),
        _ => format!(
            "activate-shipped left {file} unchanged. With the lines for {n} new resources, {file} would be {len} bytes, longer than the {max} bytes that vtium reads. Remove lines that the file does not need, then run sudo vtium-config activate-shipped again."
        ),
    }
}

/// `activate-shipped`'s failure when writing the batch file `file`, or the
/// record beside it, failed with the error `error`.
pub fn shipped_not_written(file: &str, error: &str) -> String {
    format!(
        "activate-shipped could not write {file} or the record of the files that vtium ships: {error}. The batch file is the earlier one or the new one, never half of each."
    )
}
