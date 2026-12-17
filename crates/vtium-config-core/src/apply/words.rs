//! What `vtium-config apply` says, the privileged step an install runs as
//! root: why it refuses a draft or a file, what it writes and what it does
//! not, and the refusals of "install as a system font". The TUI's Save
//! shows these too, and `install` reads some of them back from apply's
//! output.
//!
//! References:
//! - ADR-1514 D1, D2: each text lives beside the code that shows it, as a
//!   constant, or a function whose arguments are named inside its text,
//!   with a comment that says what it is for and where it shows.

use std::fmt::Display;

use super::Installer;

/// What `apply` says of a file that changed after the draft was made.
/// `install` finds these words in `apply`'s output to choose its exit code.
pub const CHANGED: &str = "changed after vtium-config made the draft";

/// Why a change that moves the frits' folder and also writes or
/// removes a frit is refused, by the TUI's save and by `apply`.
pub const FRITS_MOVE_FIRST: &str = "this install changes font-frits and also adds, replaces or removes font sets. Those font sets would go to the old folder. Install the font-frits change first, then change the font sets.";

/// What `apply` prints when it installs a vtium.conf that wires no
/// complete route, because the person confirmed it.
pub const ACCEPTED_NO_ROUTE: &str = "The draft's vtium.conf has no complete route. vtium-config installs the file because you confirmed the install.";

/// What `apply` prints when it installs a configuration that `vtium
/// check-config` refuses, because the person chose Save anyway.
pub const ACCEPTED_PROBLEMS: &str = "vtium check-config refuses the draft's configuration. vtium-config installs the configuration because you chose Save anyway.";

/// Why a font file's name is refused: it names no file.
pub const NOT_A_FILE_NAME: &str = "this text is not a file name.";

/// Why a font file's name is refused: it is too long.
pub const NAME_TOO_LONG: &str =
    "this file name is longer than the 255 bytes that a file name may hold.";

/// Why a font file's name is refused: it starts with a dot.
pub const NAME_HIDDEN: &str = "this file name starts with a dot. A dot at the start hides a file. Rename the file so that its name starts with another character.";

/// Why a font file's name is refused: it holds a control character.
pub const NAME_CONTROL: &str =
    "this file name holds a control character. Give the file a name with no control character.";

/// Why a font file's name is refused: it does not end like a font file's.
pub const NAME_NOT_A_FONT: &str = "this file name does not end like the name of a font file. vtium-config installs a file whose name ends in .ttf, .otf, .ttc, .otc, .otb or .hex. A PSF or BDF font's name ends in .psf, .psfu or .bdf, and then .gz, .bz2, .xz or .zst can follow.";

/// Why the file at `path` cannot go in a draft.
pub fn not_in_a_draft(path: impl Display) -> String {
    format!("{path} is not a file that a draft can contain")
}

/// Why the file at `path` cannot be a draft's removal.
pub fn not_removable(path: impl Display) -> String {
    format!("{path} is not a font set or a color scheme that a draft can remove")
}

/// Why the font file at `path` is refused: its name is not UTF-8.
pub fn name_not_utf8(path: impl Display) -> String {
    format!("{path}: this file name is not UTF-8 text. Rename the file.")
}

/// Why the font file at `source` is not installed as a system font: it is
/// in `folder`, where `by` installed it.
pub fn system_font_already(source: impl Display, by: Installer, folder: impl Display) -> String {
    match by {
        Installer::Package => format!(
            "{source}: this font is a system font already. A package installed the font in {folder}. A second install would only make a duplicate."
        ),
        Installer::Vtium => format!(
            "{source}: this font is a system font already. vtium installed the font in {folder}. A second install would only make a duplicate."
        ),
        Installer::Kbd => format!(
            "{source}: this console font is a system font already. kbd installed the font in {folder}. A second install would only make a duplicate."
        ),
    }
}

/// Why "install as a system font" reads nothing: there is no file at
/// `path`.
pub fn no_such_file(path: impl Display) -> String {
    format!("{path}: this file does not exist")
}

/// Why a system font cannot be written into the draft: its target names
/// no file.
pub const NO_FONT_FILE_NAME: &str = "no font file name";

/// Why a font file is not read: `path` is not a regular file.
pub fn not_regular(path: impl Display) -> String {
    format!("{path}: this path is not a regular file")
}

/// Why a font file is not read: it is larger than `limit` bytes.
pub fn font_too_large(path: impl Display, limit: u64) -> String {
    format!("{path}: this file is larger than the {limit} bytes that a font file may hold")
}

/// Why no draft can be written for an install: every folder name is
/// taken.
pub const NO_FREE_DRAFT_DIRECTORY: &str = "no free name for a draft folder";

/// Why `apply` refuses to run: more than one of sudo's, pkexec's and
/// doas's variables are set, `names`.
pub fn several_set(names: &str) -> String {
    format!(
        "apply refuses to run: {names} are all set. sudo, pkexec and doas each set only their own variable. So at least one of the variables came from your own environment. Run apply through sudo, pkexec or doas, with the environment that the program sets."
    )
}

/// Why `apply` refuses the draft's file `name`: user `uid` owns it.
pub fn untrusted_owner(name: &str, uid: u32) -> String {
    format!("{name} belongs to user {uid}, not to root or to the user who made the draft")
}

/// Why `apply` refuses the draft's file `name`: it cannot be opened, as
/// when it is a link.
pub fn link_refused(name: &str, e: impl Display) -> String {
    format!("{name}: {e} (a draft cannot contain a link)")
}

/// Why `apply` refuses the draft's file `name`: it has a hard link.
pub fn hard_link(name: &str) -> String {
    format!("{name} has a hard link. A draft cannot contain a link")
}

/// Why `apply` refuses the draft's file `name`: it is larger than `max`
/// bytes.
pub fn larger_than(name: &str, max: u64) -> String {
    format!("{name} is larger than {max} bytes")
}

/// Why `apply` refuses the draft: line `n` of its manifest is not a draft
/// line.
pub fn bad_manifest_line(manifest: &str, n: usize) -> String {
    format!("{manifest} line {n} is not a valid draft line")
}

/// What `apply` says when vtium check-config refuses the key `key` on line
/// `n` of the draft's file `name`.
pub fn refused_key(name: &str, n: &str, key: &str) -> String {
    format!("{name} line {n}: vtium check-config refused the key {key}")
}

/// What `apply` says when vtium check-config refuses line `n` of the
/// draft's file `name`.
pub fn refused_line(name: &str, n: &str) -> String {
    format!("{name} line {n}: vtium check-config refused this line")
}

/// What `apply` says when vtium check-config refuses the draft's file
/// `name` as a whole.
pub fn refused_file(name: &str) -> String {
    format!("{name}: vtium check-config refused the file")
}

/// What `apply` says when vtium check-config refuses the draft and names
/// no file.
pub const REFUSED_DRAFT: &str = "vtium check-config refused the draft";

/// The line over what vtium check-config refused, when `apply` installs
/// nothing.
pub const REFUSED_DRAFT_LIST: &str = "vtium check-config refused the draft:";

/// The line after what vtium check-config refused: the `command` that
/// shows the full report.
pub fn full_report(command: &str) -> String {
    format!("Run {command} as yourself to see the full report.")
}

/// `apply`'s usage error.
pub const APPLY_TAKES: &str = "apply takes one draft folder";

/// Why `apply` refuses a draft while another `apply` runs on this
/// machine: the other may be trying its own install on a VT, and would
/// write over this one once kept.
pub const ANOTHER_APPLY: &str =
    "another install runs on this machine. Wait until that install ends, then install again.";

/// The line after `apply`'s failure.
pub const NOTHING_INSTALLED: &str = "vtium-config did not install anything.";

/// What names a font set or a color scheme: the top level's `key` in
/// vtium.conf.
pub fn named_at_top(key: &str) -> String {
    format!("{key} in vtium.conf")
}

/// What names a font set or a color scheme: `key` in the look `look`, on
/// vtium.conf's line `line`.
pub fn named_in_look(key: &str, look: &str, line: usize) -> String {
    format!("`{key}` in `[look {look}]`, vtium.conf line {line},")
}

/// Why `apply` refuses the draft: its manifest is not UTF-8.
pub fn manifest_not_utf8(manifest: &str) -> String {
    format!("{manifest}: not UTF-8")
}

/// Why `apply` installs nothing: the file at `path` changed after the
/// draft was made.
pub fn would_undo(path: impl Display) -> String {
    format!(
        "{path} {CHANGED}. The draft would write over that change. Make your change again in a new draft."
    )
}

/// Why `apply` refuses the draft's font set `name`.
pub fn not_a_font_set(name: &str) -> String {
    format!("{name}: not a valid font set")
}

/// Why `apply` refuses line `n` of the draft's font set `name`.
pub fn bad_font_set_line(name: &str, n: usize) -> String {
    format!("{name} line {n}: not a valid font set line")
}

/// Why `apply` does not remove the font set at `path`: `by` uses it.
pub fn not_removed(path: impl Display, by: &str) -> String {
    format!("Installation leaves {path} in place because {by} uses this font set")
}

/// `apply`'s line for a file it did not write, after one failed: the
/// status and the path, separated by a tab.
pub fn not_written(path: impl Display) -> String {
    format!("not written\t{path}")
}

/// What `apply` says when it wrote batch.conf from the list of a fresh
/// install but could not keep the record of the files vtium ships at
/// `path`, which `error` says why. The install itself succeeded.
pub fn record_not_written(path: impl Display, error: impl Display) -> String {
    format!(
        "vtium-config could not write {path}: {error}. That file records the files that vtium ships. The install succeeded. If this install deactivated a resource that vtium ships, the next upgrade may activate that resource again."
    )
}

/// How apply's refusals name the installed vtium.conf.
pub const INSTALLED_CONF: &str = "the installed vtium.conf";

/// Why apply cannot check vtium.conf at `path`: it is larger than `max`
/// bytes.
pub fn conf_too_large(path: impl Display, max: u64) -> String {
    format!("{path} is larger than {max} bytes. The install cannot check a file that large.")
}

/// The start of each refusal when apply has no private folder for the
/// check's copies of the draft's frits.
const NO_PRIVATE_FOLDER: &str = "The install has no private folder for its check of the draft's font sets. As root, the install makes that folder under /run. As a user, the install makes the folder under XDG_RUNTIME_DIR.";

/// Why apply has no private folder: XDG_RUNTIME_DIR is not an absolute
/// path.
pub fn no_runtime_dir() -> String {
    format!("{NO_PRIVATE_FOLDER} XDG_RUNTIME_DIR does not hold an absolute path.")
}

/// Why apply has no private folder: vtium reads no font set in `base`.
pub fn untrusted_base(base: impl Display, why: impl Display) -> String {
    format!(
        "{NO_PRIVATE_FOLDER} The install makes no copies in {base}, because vtium reads no font set there: {why}"
    )
}

/// Why apply has no private folder: `base` does not exist.
pub fn no_base(base: impl Display) -> String {
    format!("{NO_PRIVATE_FOLDER} The folder {base} does not exist.")
}

/// Why apply has no private folder: it cannot use `base`, for `why`.
pub fn unusable_base(base: impl Display, why: &str) -> String {
    format!("{NO_PRIVATE_FOLDER} The install cannot use {base}: {why}")
}

/// Why apply has no private folder: making it failed, for `why`.
pub fn no_private_folder(why: impl Display) -> String {
    format!("{NO_PRIVATE_FOLDER} {why}")
}

/// Why apply's check cannot run: its copy of the font set `name` could not
/// be written into `dir`.
pub fn copy_not_written(name: &str, dir: impl Display, e: impl Display) -> String {
    format!("The install could not write its copy of {name} for the check into {dir}: {e}")
}

/// Why vtium refuses a folder: it is not a folder.
pub const NOT_A_FOLDER: &str = "that path is not a folder.";

/// Why vtium refuses a folder: reading it failed with `e`.
pub fn reading_failed(e: impl Display) -> String {
    format!("vtium cannot read that folder ({e}).")
}

/// Why vtium refuses a folder it cannot read.
pub const CANNOT_BE_READ: &str = "vtium cannot read that folder.";

/// Why apply writes no font set in `path`: vtium reads none there.
pub fn writes_none_there(path: impl Display, why: impl Display) -> String {
    format!(
        "The install writes no font set in {path}, because vtium reads no font set there: {why}"
    )
}

/// Why apply writes no font set: the folder for font sets at `path` does
/// not exist.
pub fn no_font_set_folder(path: impl Display) -> String {
    format!(
        "The font set folder {path} does not exist. The install cannot write or remove font sets there."
    )
}

/// Why a font set is not written: its target names no file.
pub const NO_FILE_NAME: &str = "no file name";

/// Why apply does not replace the font set at `path`: it is not a regular
/// file.
pub fn not_regular_not_replaced(path: impl Display) -> String {
    format!("{path} is not a regular file. The install does not read or replace the file")
}

/// Why apply does not replace the font set at `path`: it is larger than a
/// font set may be.
pub fn font_set_too_large_not_replaced(path: impl Display, max: impl Display) -> String {
    format!(
        "{path} is larger than the {max} bytes that a font set may hold. The install does not replace the file"
    )
}

/// Why apply, as root, does not install the system font `name`: it cannot
/// read /etc/passwd.
pub fn passwd_unreadable(name: &str, e: impl Display) -> String {
    format!(
        "{name}: vtium-config cannot read /etc/passwd to find the account that the font helper runs as: {e}"
    )
}

/// Why apply, as root, does not install the system font `name`: there is
/// no user nobody.
pub fn no_nobody(name: &str) -> String {
    format!(
        "{name}: /etc/passwd has no user nobody for the font helper to run as. The font helper never runs as root"
    )
}

/// Why a font file is no font: it maps no character to a glyph.
pub const MAPS_NOTHING: &str =
    "the file contains no character-to-glyph mappings, so vtium cannot render any text with it";

/// Why apply does not install the system font `name`: the font helper
/// cannot read it as a font, for `why`.
pub fn not_a_font(name: &str, why: &str) -> String {
    format!(
        "{name}: vtium-config does not install this file as a system font. The font helper cannot read the file as a font: {why}"
    )
}

/// Why apply does not install the system font `name`: the font helper
/// gave no description of it, for `why`.
pub fn not_described_why(name: &str, why: &str) -> String {
    format!(
        "{name}: vtium-config does not install this file as a system font. The font helper gave no description of the file: {why}"
    )
}

/// Why apply does not install the system font `name`: the font helper
/// gave no description of it.
pub fn not_described(name: &str) -> String {
    format!(
        "{name}: vtium-config does not install this file as a system font. The font helper gave no description of the file"
    )
}

/// Why apply's check cannot run: no folder name is free in `base`.
pub fn no_free_check_directory(base: impl Display) -> String {
    format!("no free folder name for the check in {base}")
}

/// Why apply refuses a folder at `path` that it did not make.
pub fn not_made_here(path: impl Display) -> String {
    format!("{path} is not a folder that this process made")
}

/// Why `apply` refuses a draft that asks for a live trial's grant and
/// holds anything else, or asks for more than one trial or more font
/// files than a grant names.
pub const GRANT_ALONE: &str = "a draft that asks for a live trial's grant holds only that grant: one live trial, and at most 64 font files.";

/// Why `apply` refuses a grant for `tty`, which names no VT.
pub fn grant_no_vt(tty: &str) -> String {
    format!(
        "{tty} is not the name of a VT, such as tty3. vtium-config can grant a live trial only on a VT."
    )
}

/// Why `apply` refuses a grant for the font `font`: it is not the name of
/// a font set or a plain font file's path, or a font file it names is not
/// among the files it grants.
pub fn grant_bad_font(font: &str) -> String {
    format!(
        "{font} is not the name of a font set or a font file that the grant names. vtium-config cannot grant a live trial of {font}."
    )
}

/// Why `apply` refuses a grant of the font file `path`, which the line
/// `-{off}` of the batch file turns off.
pub fn grant_turned_off(path: &str, off: &str) -> String {
    format!(
        "The line -{off} of batch.conf turns off {path}. root grants no live trial of that font."
    )
}

/// Why `apply` wrote no grant: this build of vtium-config has no folder
/// of the VTs' run directories, as a test build that names none.
pub const NO_RUN_DIR: &str = "vtium-config wrote no grant. This build of vtium-config knows no folder for the control socket of vtium.";

/// Why `apply` wrote no grant at `path`, with the error `e`.
pub fn grant_not_written(path: &str, e: &dyn Display) -> String {
    format!("{path}: vtium-config could not write the grant of the live trial: {e}")
}

/// Why `apply` writes no grant into a VT's run directory, and stages no
/// trial in its `trial/` folder, where another user owns it or others can
/// write it.
pub const GRANT_FOLDER_UNSAFE: &str = "a user other than root can write to the folder.";

/// Why `apply` staged no configuration to try in the folder `path`, with
/// the error `e`; nothing was installed.
pub fn trial_not_staged(path: impl Display, e: impl Display) -> String {
    format!("{path}: vtium-config could not prepare the configuration for the live trial: {e}")
}

/// What `apply` says when the installed file at `path`, which the draft
/// does not write, is one vtium does not read: the trial's candidate
/// leaves it out, as vtium leaves it out, for `why`, said in vtium's own
/// words with the command that mends the file.
pub fn trial_without(path: impl Display, why: impl Display) -> String {
    format!(
        "The live trial leaves out the installed {path}, because vtium does not read that file: {why}"
    )
}

/// Why vtium does not read an installed vtium.conf that is not a regular
/// file it can read, which [`trial_without`] says.
pub const NOT_READABLE: &str = "the file is not a regular file that vtium can read.";

/// What `apply` says once it has asked the vtium on VT `vt` to try the
/// new configuration, while that VT is not on screen: the trial's
/// countdown starts once the VT is shown.
pub fn trial_switch(vt: u16) -> String {
    format!(
        "Switch to VT {vt} to try the new configuration there. Press Ctrl-C here to stop the live trial and install nothing."
    )
}

/// What `apply` says once the vtium on VT `vt` shows the trial: the
/// person has `seconds` to keep it.
pub fn trial_shown(vt: u16, seconds: u64) -> String {
    format!(
        "VT {vt} runs the new configuration. Press k there within {seconds} s to keep the new configuration. Any other key, or no key, puts back the configuration that VT {vt} ran before."
    )
}

/// What `apply` says each second of the trial's countdown: `seconds`
/// are left to press k.
pub fn trial_left(seconds: u64) -> String {
    format!("{seconds} s left to press k.")
}

/// What `apply` says when the vtium on VT `vt` does not know the trial,
/// as a vtium older than it: the install goes on without a trial.
pub fn trial_older(vt: u16) -> String {
    format!(
        "vtium-config installs the new configuration without a live trial. vtium on VT {vt} is too old for a live trial."
    )
}

/// What `apply` says when the vtium on VT `vt` answered `installed` with
/// `error reverted`: it went back before the install ended, as the
/// trial's time ran out, and the reload that follows has it run the
/// installed configuration.
pub fn trial_back_before_installed(vt: u16) -> String {
    format!(
        "vtium restored the previous configuration on VT {vt} before installation finished. vtium now reloads the installed configuration."
    )
}

/// What `apply` says when no vtium with a control socket runs: the
/// install goes on without a trial.
pub const TRIAL_NO_CONSOLE: &str = "vtium-config installs the new configuration without a live trial. No vtium with a control socket runs.";

/// Why `apply` installed nothing when the connection to the vtium on VT
/// `vt` closed during the trial, as when vtium stopped.
pub fn trial_closed(vt: u16) -> String {
    format!(
        "The live trial on VT {vt} ended without k. The connection to vtium on VT {vt} closed. vtium on VT {vt} runs its earlier configuration again."
    )
}

/// Why `apply` installed nothing when Ctrl-C, or a signal that ends it,
/// stopped the trial on VT `vt`.
pub fn trial_stopped(vt: u16) -> String {
    format!(
        "The live trial on VT {vt} ended before you pressed [k]. vtium on VT {vt} restored the previous configuration."
    )
}

/// What `apply` says when a file could not be written after k kept the
/// trial on VT `vt`: the vtium there goes back, so it never runs a
/// configuration that `/etc/vtium` does not hold.
pub fn trial_not_installed(vt: u16) -> String {
    format!(
        "vtium-config could not write one of the new configuration files. vtium restored the previous configuration on VT {vt}."
    )
}

/// Why `apply` installed nothing after k kept the trial on VT `vt`: the
/// file at `path` changed while the trial ran, so the vtium there went
/// back, and nothing was written over that change.
pub fn changed_during_trial(path: impl Display, vt: u16) -> String {
    format!(
        "{path} {CHANGED}, during the live trial on VT {vt}. vtium restored the previous configuration on VT {vt}, and vtium-config wrote nothing."
    )
}

/// What `apply` says when a file it removes after k kept the trial on VT
/// `vt` could not be removed, once the new vtium.conf and batch file were
/// written: the trial stays kept, since `/etc/vtium` holds the new
/// configuration, and the line before it names the file.
pub fn trial_kept_not_all_removed(vt: u16) -> String {
    format!(
        "vtium on VT {vt} keeps the new configuration, which /etc/vtium holds. A file that the install removes is still there, as the line above says."
    )
}

// A live trial of a route, which vtium keeps on k and takes back otherwise.

/// What `apply` says once it has asked the vtium on VT `vt` for a live
/// trial of the route, while that VT is not on screen: the live trial's
/// 10 s start once the VT is shown.
pub fn preview_switch(vt: u16) -> String {
    format!(
        "Switch to VT {vt} to see the live trial of the route there. Press Ctrl-C here to stop the live trial and drop the route."
    )
}

/// What `apply` says when `k` was pressed during the live trial on VT
/// `vt`: vtium keeps the route in the running session, and vtium-config
/// keeps the route among the unsaved changes.
pub fn preview_kept(vt: u16) -> String {
    format!(
        "vtium-config keeps the route among your unsaved changes. You pressed k during the live trial on VT {vt}. VT {vt} runs the route until vtium reads its configuration again."
    )
}

/// Why the route is not kept when the live trial on VT `vt` ended on
/// another key or on none.
pub fn preview_reverted(vt: u16) -> String {
    format!(
        "vtium-config does not keep the route. The live trial on VT {vt} ended without k. VT {vt} runs its earlier configuration again."
    )
}

/// Why the route is not kept when the connection to the vtium on VT `vt`
/// closed during the live trial, as when vtium stopped.
pub fn preview_closed(vt: u16) -> String {
    format!(
        "vtium-config does not keep the route. The live trial on VT {vt} ended without k. The connection to vtium on VT {vt} closed."
    )
}

/// Why the route is not kept when Ctrl-C, or a signal that ends `apply`,
/// stopped the live trial on VT `vt`.
pub fn preview_stopped(vt: u16) -> String {
    format!(
        "vtium-config does not keep the route. The live trial on VT {vt} stopped before you pressed k. VT {vt} runs its earlier configuration again."
    )
}

/// Why nothing was tried when the vtium on VT `vt` does not know the live
/// trial of a route, as a vtium older than it.
pub fn preview_older(vt: u16) -> String {
    format!(
        "vtium-config does not keep the route. vtium on VT {vt} is too old for the live trial of a route. That vtium showed nothing."
    )
}

/// Why nothing was tried when no vtium with a control socket runs.
pub const PREVIEW_NO_CONSOLE: &str = "vtium-config does not keep the route. No vtium with a control socket runs to show the live trial.";

/// Why `apply` refuses a live trial whose draft writes neither vtium.conf
/// nor the batch file: a running vtium reads nothing else to try.
pub const PREVIEW_NOTHING: &str = "this draft holds neither vtium.conf nor the batch file. A live trial of a route tries only those two files.";

/// Why there is nothing to try when the configuration with the route
/// applied is what is installed already, and changes nothing else.
pub const PREVIEW_INSTALLED: &str = "The configuration with this route is the installed configuration already. A live trial would change nothing.";
