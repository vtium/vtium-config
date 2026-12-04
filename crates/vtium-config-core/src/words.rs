//! What the files at vtium-config-core's root say: the command line's
//! error lines, the drafts and their install, the start of vtium on its
//! VTs, `vtium-config flow`, the font files `fonts --files` lists, the
//! font helper's failures, `use-frit`, `library`, the options in the
//! usage and `--help about`, and what a proportional font looks like in
//! the console's grid. The TUI shows many of them too. The words of
//! `--help`, `apply`, the flow's commands and the font commands are in
//! the words.rs of help/, apply/, flowcli/ and commands/.
//!
//! References:
//! - ADR-1514 D1, D2: each text lives beside the code that shows it, as a
//!   constant, or a function whose arguments are named inside its text,
//!   with a comment that says what it is for and where it shows.

use std::fmt::Display;

/// Why vtium.conf cannot take an edit.
pub fn conf_edit(e: &vtium_settings::ConfEdit) -> String {
    match e {
        vtium_settings::ConfEdit::BadKey(key) => format!(
            "There is no setting named {key:?}. A setting's name uses lowercase letters, digits and -."
        ),
        vtium_settings::ConfEdit::BadValue { key, value } => format!(
            "{key} cannot be set to {value:?}: vtium would read it back as a different value."
        ),
    }
}

/// Install's question: what the install changes, the lines of vtium.conf
/// added and removed, then the `batch` changes to the active resources and
/// the `frits` font sets it writes or removes. A draft that changes no line
/// of vtium.conf names only what else it installs.
fn install_question(added: usize, removed: usize, batch: usize, frits: usize) -> String {
    let mut parts = Vec::new();
    if (added, removed) != (0, 0) || (batch, frits) == (0, 0) {
        parts.push(lines(added, removed));
    }
    if batch > 0 {
        parts.push(crate::batch::resource_changes(batch));
    }
    match frits {
        0 => {}
        1 => parts.push("1 font set".to_owned()),
        n => parts.push(format!("{n} font sets")),
    }
    let counted = match parts.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => {
            let rest = rest.join(", ");
            format!("{rest}, and {last}")
        }
        None => String::new(),
    };
    format!("Install the draft? {counted}.")
}

/// The first half of Install's question for a draft that wires no
/// complete route, and of the refusal without a terminal (ADR-1403 D7,
/// D8).
const NO_ROUTE: &str = "This draft has no complete path: no connected display is sent to a head that a connected keyboard reaches.";

/// What `vtium config install` says, with no terminal to ask and no
/// `--force`, of a draft that wires no complete route (ADR-1403 D8).
pub fn no_route_force() -> String {
    format!("{NO_ROUTE} To install it anyway, run vtium config install --force.")
}

/// What `vtium config install` says when the person answers no.
pub const NO_ROUTE_NOT_INSTALLED: &str =
    "Nothing installed: you answered no. The draft keeps your changes.";

/// Install's question for a draft whose only problem is that it wires no
/// complete route (ADR-1403 D7).
pub fn no_route_question(added: usize, removed: usize, batch: usize, frits: usize) -> String {
    let install = install_question(added, removed, batch, frits);
    let counted = install
        .strip_prefix("Install the draft? ")
        .unwrap_or(&install);
    format!(
        "{NO_ROUTE} After the install, nobody at this machine may be able to type into vtium. Install it anyway? {counted}"
    )
}

/// The TUI's message after an install of the draft `name` that started
/// or restarted no vtium, and that no vtium reloaded.
pub fn installed(name: &str) -> String {
    format!("Installed draft {name}. The console uses it after vtium restarts.")
}

/// The TUI's message after an install of the draft `name` that the vtium
/// on each of the VTs `vts` reloaded, and that started or restarted no
/// vtium.
pub fn installed_reloaded(name: &str, vts: &[u16]) -> String {
    let on = vt_list(vts);
    format!("Installed draft {name}. vtium applied it now on {on}, and the sessions keep running.")
}

/// What `apply` says, as root, before it starts vtium and restarts it
/// where a change waits for a restart, because the person answered yes
/// to Save's question in the TUI.
pub const RESTART_CHOSEN: &str = "You chose before saving to start vtium and to restart it where a change waits for a restart, so vtium-config does that now.";

/// What `apply` says, as root, when the person answered no to Save's
/// question in the TUI.
pub const RESTART_DECLINED: &str = "You chose before saving not to start or restart vtium.";

/// `3 lines added, 1 removed`.
fn lines(added: usize, removed: usize) -> String {
    lines_changed(added, removed)
}

/// The command line's note on a look that no head uses: it changes
/// nothing on screen, and the command that gives it to `head`, the first
/// head vtium runs for the draft. A draft with no head at all gets the
/// commands that make a head with the look and send the displays to it.
pub fn no_head_uses(look: &str, head: Option<&str>) -> String {
    match head {
        Some(head) => format!(
            "No head uses look {look}, so it changes nothing on screen. To use it, run vtium config head set {head} --look {look}."
        ),
        None => format!(
            "No head uses look {look}, so it changes nothing on screen. The draft has no head yet. To use the look, run vtium config head add console --look {look}, then vtium config rule add 'display * -> console'."
        ),
    }
}

/// What `vtium config history` and `restore` say when no install has
/// replaced a vtium.conf yet.
pub const NO_HISTORY: &str =
    "Nothing to restore: no install has replaced a vtium.conf yet, so there is no earlier file.";

/// The check a font of the person's own fails, where the Fonts tab, the
/// font's detail, `[F1]` and `vtium config active` give why vtium does not
/// use the font: `path` is the font's file.
pub fn own_folder(path: &str) -> String {
    format!(
        "{path} is in your own folder. vtium uses a font from there once you install it as a system font."
    )
}

/// Why Save installs nothing when a font of the person's own that the
/// draft installs as a system font cannot be installed now: `why` is the
/// reason, which names the file.
pub fn install_refused(why: &str) -> String {
    format!("nothing installed: {why} The draft keeps your changes.")
}

/// Why Save installs nothing when a font of the person's own would now go
/// to `now`, not to `then`, the path where the draft installs and
/// activates it: `source` is the font's file.
pub fn install_moved(source: &str, then: &str, now: &str) -> String {
    format!(
        "nothing installed: the draft installs {source} as {then}, and the install would now write {now}. Undo the install, and install the font again."
    )
}

// The command line's error lines, which every command shares

/// An error on the command line: the program's name, then why.
pub fn program_error(why: &str) -> String {
    format!("vtium-config: {why}")
}

/// The line under a usage error that points to the usage.
pub const TRY_HELP: &str = "Try vtium-config --help.";

// The font helper, which describes fonts and draws the previews
// (discover.rs, specimen.rs)

/// Why a font helper's answer is missing: it stopped without one.
pub const HELPER_STOPPED: &str = "the font helper stopped without answering";

/// Why a font helper's answer is refused: it is larger than any answer
/// may be.
pub const HELPER_SENT_TOO_MUCH: &str = "the font helper sent too much";

/// Why a font helper's answer is refused: it ends before its length says.
pub const HELPER_CUT_SHORT: &str = "the font helper's answer was cut short";

/// Why a request did not reach the font helper: writing to it failed.
pub fn helper_failed_to_write(e: impl Display) -> String {
    format!("the font helper: {e}")
}

/// Why the font helper did not start: `program` is the program run.
pub fn cannot_start_helper(program: impl Display, e: impl Display) -> String {
    format!("cannot start the font helper {program}: {e}")
}

/// Why vtium-config stops a font helper whose account it cannot check.
pub fn helper_ids_unreadable(e: impl Display) -> String {
    format!("vtium-config cannot read the font helper's ids: {e}")
}

/// Why vtium-config stops a font helper it has no pipes to.
pub const HELPER_UNREACHABLE: &str = "vtium-config cannot reach the font helper through its pipes";

/// Why vtium-config stops a font helper whose status lacks the line
/// `key`.
pub fn helper_status_lacks(key: &str) -> String {
    format!("the font helper's status has no {key} line")
}

/// Why vtium-config stops a font helper whose status line `key` it cannot
/// read.
pub fn helper_status_unreadable(key: &str) -> String {
    format!("the font helper's {key} line does not read")
}

/// Why vtium-config stops a font helper that runs as other users than
/// `uid`.
pub fn helper_uids(uids: &[u32], uid: u32) -> String {
    format!(
        "the font helper runs as uids {uids:?}, not as {uid} alone, the account vtium-config started it as"
    )
}

/// Why vtium-config stops a font helper that runs with other groups than
/// `gid`.
pub fn helper_gids(gids: &[u32], gid: u32) -> String {
    format!(
        "the font helper runs with gids {gids:?}, not with {gid} alone, the account vtium-config started it as"
    )
}

/// Why vtium-config stops a font helper that holds supplementary groups.
pub fn helper_groups(groups: &[u32], uid: u32) -> String {
    format!(
        "the font helper holds the supplementary groups {groups:?}, which vtium-config could not drop as it started it as uid {uid}"
    )
}

/// Why a font helper's answer is missing: it took longer than vtium-config
/// waits.
pub const HELPER_TOO_SLOW: &str = "the font helper did not answer in time";

/// Why a font helper's request failed: the helper says why.
pub fn helper_failed(why: impl Display) -> String {
    format!("the font helper failed: {why}")
}

/// Why a font helper's answer is refused: it is not one the request asks
/// for.
pub const HELPER_UNEXPECTED: &str = "the font helper sent an unexpected answer";

/// Why a font helper's answer is refused: its frame is of a kind
/// vtium-config does not know.
pub fn helper_frame_kind(kind: u32) -> String {
    format!("the font helper sent a frame of kind {kind}")
}

/// Why a preview has no glyphs: the helper's frame of glyphs lacks the
/// band before them.
pub const GLYPHS_WITHOUT_BAND: &str = "glyphs without their band";

/// Why a preview has no account of how its glyphs were made.
pub const HELPER_MADE_UNREADABLE: &str = "the font helper's account of its glyphs does not read";

/// Why a preview shows nothing: the helper drew no glyph.
pub const HELPER_DREW_NOTHING: &str = "the font helper drew nothing";

/// The name a color map's look is read under, which a failure to read it
/// names.
pub const COLOR_MAP: &str = "color map";

/// Why a size has no picture: the font has no cell at that size, or its
/// cell is taller than the room the specimen is asked for.
pub const TOO_LARGE_FOR_PREVIEW: &str = "this size is larger than the preview area";

/// Why the Effects tab's picture is not drawn through a vtlook's spatial
/// filters: the picture the font helper drew holds another count of
/// pixels than its width and height give.
pub const PICTURE_NOT_ITS_AREA: &str = "the picture's pixels do not fill its width and height";

/// Why the picture of the console has none: the preview area cannot show
/// one line of its text at the font's cell, and a sliver of a line would
/// not show the font.
pub const NO_LINE_FITS: &str = "the preview area is too small to show one line of text at this size. Make this terminal larger, or choose a smaller size.";

// discover.rs: the font files `fonts --files` and the Fonts tab find

/// Where kbd's console fonts are, as a font file's place.
pub const CONSOLE_FONTS: &str = "console fonts";

/// The person's own font folder, as a font file's place.
pub const YOUR_FOLDER: &str = "your folder";

/// A font of the person's own that a package installed too, byte for
/// byte, at `of`.
pub fn package_same_file(of: &str) -> String {
    format!("a package installed the same file as {of}")
}

/// A font of the person's own whose name a package installed too, at
/// `of`, which may be newer.
pub fn package_same_name(of: &str) -> String {
    format!("a package installed a font file of the same name, {of}")
}

/// Why a font file has no family: the font helper found no face in it.
pub const NO_FACE: &str = "the font helper found no face in it";

/// A font file's family and version, in `fonts --files` and the file's
/// detail.
pub fn family_version(family: &str, version: &str) -> String {
    format!("{family}, version {version}")
}

/// A font file's family, when the file states no version.
pub fn family_no_version(family: &str) -> String {
    format!("{family}, no version stated")
}

/// Why a font file has no family: the font helper cannot read it.
pub fn helper_cannot_read(why: &str) -> String {
    format!("the font helper cannot read it: {why}")
}

/// A font file's line: its path, its size, when it changed and its
/// family.
pub fn file_facts(path: &str, size: u64, changed: &str, font: &str) -> String {
    format!("{path}: {size} bytes, changed {changed} UTC, {font}")
}

/// The state of a font of the person's own, which vtium does not use
/// until it is a system font.
pub const NOT_USABLE: &str = "not usable: install it as a system font first";

/// The trust column of a font file that passes vtium's trust rule.
pub const PASSES_TRUST: &str = "passes the trust rule";

/// Why a font file has no faces in `fonts --files`: the font helper cannot
/// describe it.
pub fn helper_cannot_describe(why: &str) -> String {
    format!("the font helper cannot describe it: {why}")
}

/// After a font file's first face, how many more it holds.
pub fn more_faces(n: usize) -> String {
    format!("and {n} more faces")
}

/// The sizes of a face drawn from outlines alone.
pub const OUTLINE: &str = "outline, any size";

/// The sizes of a face drawn from outlines that also has bitmaps, at
/// `sizes`.
pub fn outline_and_bitmaps(sizes: &str) -> String {
    format!("outline, any size, bitmaps {sizes}")
}

/// The sizes of a face of bitmaps alone, at `sizes`.
pub fn bitmaps(sizes: &str) -> String {
    format!("bitmap {sizes}")
}

// switch.rs: `use-frit` and the font set directory

/// Why vtium-config cannot find the font sets: vtium.conf at `file` sets
/// `key` to `value`, which is not an absolute path.
pub fn frits_not_absolute(
    file: impl Display,
    key: &str,
    value: &str,
    not_absolute: &str,
) -> String {
    format!(
        "{file}: {key}={value:?}: {not_absolute}, so vtium-config cannot find the font sets. Set {key} to an absolute path, or name the directory with --frits."
    )
}

/// Why vtium-config cannot tell whether vtium's catalog holds a font set
/// named `name`: the catalog folder is a link.
pub fn catalog_linked(folder: impl Display, name: &str) -> String {
    format!(
        "The catalog folder {folder} is a symbolic link. vtium-config does not follow the link, so it cannot tell whether vtium's catalog already holds a font set named {name}. Replace the link with the folder it points to."
    )
}

/// Why a font set of the person's own cannot be named `name`: vtium's
/// catalog has one at `path`.
pub fn in_catalog(name: &str, path: impl Display) -> String {
    format!(
        "The font set {name} is already installed as {path}, a set of vtium's catalog. Give your font set another name."
    )
}

/// `use-frit`'s usage error.
pub const USE_FRIT_TAKES_ONE: &str = "use-frit takes one font set's name";

/// Why `use-frit` finds no font set named `name`: the `folder` the font
/// sets are in, and the `built_in` fonts.
pub fn no_font_set_here(name: &str, folder: impl Display, built_in: &[&str]) -> String {
    let built_in = built_in.join(" and ");
    format!(
        "there is no font set named {name}: font sets are in {folder}, and the built-in fonts are {built_in}"
    )
}

/// Why `use-frit` cannot run outside a vtium console.
pub fn use_frit_needs_console(e: impl Display) -> String {
    format!("use-frit must run in a vtium console: /dev/tty: {e}")
}

/// `use-frit`'s line when this terminal is not a vtium console: the
/// status, the font set and why, separated by tabs.
pub fn use_frit_not_a_console(name: &str) -> String {
    format!("failed\t{name}\tthis terminal is not a vtium console, so nothing was sent")
}

/// `use-frit`'s line when the console kept its font `kept`.
pub fn use_frit_kept(name: &str, kept: impl Display) -> String {
    format!("failed\t{name}\tthe console kept font {kept}; its log says why")
}

/// `use-frit`'s line when the console does not reply.
pub fn use_frit_no_reply(name: &str) -> String {
    format!("failed\t{name}\tno reply: allow-font-ops is off in this console")
}

// store.rs: where the drafts are kept

/// Why `name` cannot be a draft's name.
pub fn bad_draft_name(name: &str) -> String {
    format!(
        "{name:?} cannot be a draft's name: a name has 1 to 64 letters, digits, '.', '_', '+' or '-', and cannot start with '.' or '-'"
    )
}

/// Why a draft's font set change cannot name the built-in font `name`.
pub fn built_in_not_set(name: &str) -> String {
    format!("{name} is a built-in font, not a font set")
}

/// Why `name` cannot be a font set's name.
pub fn bad_font_set_name(name: &str) -> String {
    format!("{name:?} is not a name a font set can have")
}

/// Why a draft's font set is refused: it is larger than `max` bytes.
pub fn font_set_too_large(max: impl Display) -> String {
    format!("this font set is larger than {max} bytes")
}

/// Why a draft's font set is refused: it is not UTF-8 text.
pub const FONT_SET_NOT_UTF8: &str = "this font set is not UTF-8 text";

/// Why vtium-config keeps no draft for root.
pub const NO_HOME_FOR_ROOT: &str = "vtium-config has nowhere to keep root's draft: the password database gives root no home directory";

/// Why vtium-config keeps no drafts: neither `xdg` nor HOME is set.
pub fn no_home(xdg: &str) -> String {
    format!("vtium-config has nowhere to keep its drafts: neither {xdg} nor HOME is set")
}

/// Why vtium-config refuses, under cargo, the real user's store under
/// `home`.
pub fn real_store_under_cargo(home: impl Display) -> String {
    format!(
        "run under cargo, vtium-config refuses the real user's store under {home}: a test sets HOME, XDG_CONFIG_HOME and XDG_STATE_HOME to a directory of its own"
    )
}

/// Why a file in a draft's font set folder is refused: it is not a regular
/// file.
pub const NOT_A_REGULAR_CHANGE: &str = "this is not a regular file, so it is not a font set change";

/// Why a file in a draft's font set folder is refused: its name is not a
/// font set change's.
pub const NOT_A_CHANGE: &str = "this file is not a font set change. A draft's font set folder holds only NAME.vtfrit and NAME.removed files.";

/// Why a draft's font set folder at `dir` is refused: it both adds and
/// removes the font set `font_set`.
pub fn adds_and_removes(dir: impl Display, font_set: &str) -> String {
    format!("{dir}: the folder both adds and removes the font set {font_set}")
}

/// Why a draft cannot be renamed or made to `name`: a draft of that name
/// exists.
pub fn draft_exists(name: &str) -> String {
    format!("a draft named {name} already exists, and vtium-config never overwrites a draft")
}

// ops.rs: the edits the commands and the TUI make to the draft

/// Why a rule that is not written as `KIND MATCH -> TARGET` cannot be
/// changed by parts.
pub fn rule_not_plain(number: usize) -> String {
    format!(
        "rule {number} is not written as KIND MATCH -> TARGET, so only rule set {number} 'KIND MATCH -> TARGET' or rule rm {number} can change it"
    )
}

/// Why vtium-config cannot unset `key` in a section.
pub fn cannot_unset(key: &str) -> String {
    format!("vtium-config cannot unset {key} in this section. Remove its line by hand.")
}

/// Why a look cannot be removed: the head `head` uses it.
pub fn head_uses_look(head: &str, look: &str) -> String {
    format!(
        "Head {head} uses look {look}. Switch it to another look first, or pass --force to switch it to the default look."
    )
}

/// Why a look cannot be removed: the heads `heads`, separated by commas,
/// use it.
pub fn heads_use_look(heads: &str, look: &str) -> String {
    format!(
        "Heads {heads} use look {look}. Switch them to another look first, or pass --force to switch them to the default look."
    )
}

// drafts.rs: the draft against the installed file, and installing it

/// The state of a draft that is the installed file, on the state line and
/// the status line.
pub const SAME_AS_INSTALLED: &str = "same as installed";

/// The state of a draft made from an installed file that has changed
/// since.
pub const MADE_BEFORE_CHANGE: &str = "made before the installed file changed";

/// How many lines a draft adds and removes, as `3 lines added, 1 removed`,
/// on the state line and in the confirmations.
pub fn lines_changed(added: usize, removed: usize) -> String {
    match (added, removed) {
        (0, 0) => "no lines changed".to_owned(),
        (1, 0) => "1 line added".to_owned(),
        (added, 0) => format!("{added} lines added"),
        (0, 1) => "1 line removed".to_owned(),
        (0, removed) => format!("{removed} lines removed"),
        (1, removed) => format!("1 line added, {removed} removed"),
        (added, removed) => format!("{added} lines added, {removed} removed"),
    }
}

/// The head of a change in `vtium-config diff`: the line of the draft it
/// is on.
pub fn hunk(line: usize) -> String {
    format!("@@ line {line}")
}

/// Why a command finds no draft of the name it was given.
pub fn no_draft(name: &str) -> String {
    format!("there is no draft named {name}")
}

/// Why an install cannot replace a vtium.conf that fails its ownership
/// check: `why` says what is wrong with it, and `e` why it cannot be read.
pub fn cannot_replace(why: &str, e: impl Display) -> String {
    format!(
        "{why} vtium-config cannot replace the file: {e}. Remove it as root, and the install then writes a new one."
    )
}

/// Why the install's check of the draft did not run: `vtium` is the vtium
/// binary it runs.
pub fn check_could_not_run(vtium: impl Display, e: impl Display) -> String {
    format!("the check could not run: {vtium}: {e}")
}

/// Why `install` installs nothing: the installed file at `path` changed
/// after the draft was made from it, and the commands that settle it.
pub fn changed_since_draft(path: impl Display, name: &str) -> String {
    format!(
        "Nothing installed: {path} changed after draft {name} was made from it. Run vtium config update to bring that change into the draft, vtium config install --overwrite to install the draft over it, or vtium config revert to start again from the installed file."
    )
}

/// Why an install installs nothing: the draft removes the font set at
/// `path`, which `by` still uses.
pub fn not_removed_in_use(path: impl Display, by: &str) -> String {
    format!("nothing installed: {path} is not removed: {by} uses it. The draft keeps your changes.")
}

/// Why an install installs nothing: the draft's font set folder holds
/// files it cannot install.
pub fn font_set_folder_refused(name: &str) -> String {
    format!(
        "nothing installed: the font set folder of draft {name} holds files that are no font set change, or font sets that cannot be read. The draft keeps your changes."
    )
}

/// Why an install installs nothing: the draft holds a color scheme change
/// it cannot install.
pub fn scheme_refused(name: &str) -> String {
    format!(
        "nothing installed: draft {name} holds a color scheme change that cannot be installed. The draft keeps your changes."
    )
}

/// Why an install installs nothing: vtium check-config finds problems in
/// the draft.
pub fn check_found_problems(name: &str) -> String {
    format!(
        "nothing installed: the check found problems in draft {name}. The draft keeps your changes."
    )
}

/// What an install says of an installed batch.conf it cannot keep: `why`
/// says what is wrong with it.
pub fn batch_replaced(why: &str, name: &str) -> String {
    format!(
        "{why} The install replaces it with the list of a fresh install and the changes of draft {name}."
    )
}

/// What `install` says of a draft that changes nothing.
pub fn nothing_to_install(name: &str) -> String {
    format!("Nothing to install: draft {name} is the same as the installed vtium.conf.")
}

/// Why an install as root fails: the file at `path` was not written.
pub fn not_written(path: impl Display) -> String {
    format!("{path} could not be written")
}

/// Why `install` cannot run the privileged step through sudo: `shown` is
/// the command.
pub fn cannot_run_sudo(shown: &str, e: impl Display) -> String {
    format!("cannot run {shown}: {e}. Run vtium config install as root, or install sudo.")
}

/// What an install says of the earlier vtium.conf it kept, at `path`.
pub fn kept(path: impl Display) -> String {
    format!("kept {path}")
}

/// What an install as root says once it installed the draft.
pub fn installed_draft(name: &str) -> String {
    format!("installed draft {name}")
}

/// Why an install is not complete although its files are written: the
/// installed vtium.conf at `path` is the new one, and `why` says which
/// record after it failed, the file it replaced in History, the draft's
/// base or the changes the draft still holds. `vtium config install`
/// fails with it, and the TUI's Save shows it beside "Saved".
pub fn unrecorded(path: impl Display, why: &str) -> String {
    format!(
        "{path} is installed, but vtium-config could not record the install in History and the draft: {why}"
    )
}

/// The note an install gives when the draft removes a font set that no
/// installed font set is.
pub fn removes_nothing(name: &str, font_set: &str) -> String {
    format!(
        "Draft {name} removes the font set {font_set}, but no installed font set is named {font_set}, so the removal removes nothing."
    )
}

/// How many font set changes wait beside a draft, on the state line.
pub fn font_set_changes(n: usize) -> String {
    match n {
        1 => "1 font set change".to_owned(),
        n => format!("{n} font set changes"),
    }
}

/// Why an install runs nothing: it was given no command to run.
pub const NO_INSTALL_COMMAND: &str = "no command to install with";

/// Why an install installs nothing: sudo refused to run the privileged
/// step.
pub const SUDO_REFUSED: &str = "Nothing installed: sudo refused to run vtium-config apply. The draft keeps your changes. Run vtium config install again, or run it as root.";

/// Why an install installs nothing: the installed vtium.conf changed while
/// it ran.
pub const CHANGED_DURING_INSTALL: &str =
    "nothing installed: the installed vtium.conf changed during the install";

/// Why an install failed: the privileged step could not write every file,
/// and its lines above name each.
pub const NOT_EVERY_FILE_WRITTEN: &str =
    "apply could not write every file; the lines above name each one";

/// Why `vtium config install` installed nothing when the trial on VT
/// `vt` went back, as Save's last screen says it.
pub fn trial_went_back(vt: u16) -> String {
    format!(
        "the trial on VT {vt} went back, so nothing was installed; the draft keeps your changes"
    )
}

/// Why `vtium config install` installed nothing when the vtium the trial
/// ran on refused it, as Save's last screen says it: `why`, the answer in
/// words ([`trial_said`]).
pub fn trial_refused(why: &str) -> String {
    format!("nothing was installed, and the draft keeps your changes. {why}")
}

/// Why an install installs nothing: the privileged step refused the draft.
pub const APPLY_REFUSED: &str = "apply refused the draft; the draft keeps your changes";

// vts.rs: enabling vtium on the VTs its heads name, and starting it there

/// VT numbers as a person reads them: "VT 4", "VTs 4 and 5", or "VTs 2,
/// 3, and 5".
fn vt_list(vts: &[u16]) -> String {
    match vts {
        [] => String::new(),
        [n] => format!("VT {n}"),
        [a, b] => format!("VTs {a} and {b}"),
        [first @ .., last] => {
            let first: Vec<String> = first.iter().map(u16::to_string).collect();
            let first = first.join(", ");
            format!("VTs {first}, and {last}")
        }
    }
}

/// Heads' names as a person reads them: "head a", "heads a and b".
fn head_list(heads: &[String]) -> String {
    match heads {
        [] => String::new(),
        [one] => format!("head {one}"),
        [a, b] => format!("heads {a} and {b}"),
        [first @ .., last] => {
            let first = first.join(", ");
            format!("heads {first}, and {last}")
        }
    }
}

/// Capitalizes the first letter of `text`.
fn first_up(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |c| {
        c.to_uppercase().chain(chars).collect::<String>()
    })
}

/// What `vtium console status` failing means.
pub const STATUS_UNREADABLE: &str = "vtium-config cannot tell where vtium runs, because vtium console status failed. So vtium-config enables vtium on no VT, and starts or restarts nothing. The new vtium.conf applies on each VT when vtium next starts there. This is the command and what it printed:";

/// What a head is, said before the VTs a head names where vtium is not
/// enabled.
pub const WHAT_A_HEAD_IS: &str = "A head is a terminal for one or more displays. A head with a vt line appears only on the VTs that line names, and only where vtium is enabled.";

/// A VT the heads `heads` name, where vtium is not enabled.
pub fn not_enabled(vt: u16, heads: &[String]) -> String {
    let named = first_up(&head_list(heads));
    match heads.len() {
        1 => format!("{named} runs on VT {vt}, but vtium is not enabled there."),
        _ => format!("{named} run on VT {vt}, but vtium is not enabled there."),
    }
}

/// The mode vtium-config enables vtium in, and why.
pub fn mode_chosen(mode: crate::vts::Mode, chosen: crate::vts::Chosen) -> String {
    use crate::vts::{Chosen, Mode};
    let mode = match mode {
        Mode::Direct => "direct mode",
        Mode::Seat | Mode::SeatSplit => "seat mode",
    };
    match chosen {
        Chosen::Shared => format!(
            "vtium-config enables vtium there in {mode}, the mode vtium uses on the VTs it is enabled on now:"
        ),
        Chosen::NoVt => format!(
            "vtium-config enables vtium there in {mode}, because vtium is not enabled on any VT yet:"
        ),
        Chosen::Mixed => format!(
            "vtium-config enables vtium there in {mode}, because vtium uses direct mode on some VTs and seat mode on others:"
        ),
    }
}

/// What vtium-config says when `vtium console` does not enable vtium on
/// VT `vt`; `command` is the command that tries again.
pub fn not_enabled_refused(vt: u16, heads: &[String], command: &str) -> String {
    let named = first_up(&head_list(heads));
    format!(
        "vtium console did not enable vtium on VT {vt}, and the lines above say why. {named} does not appear until VT {vt} is free and vtium is enabled there. The new vtium.conf is installed all the same. Once VT {vt} is free, run: {command}"
    )
}

/// A command that could not start: `program` is its program.
pub fn cannot_run(program: &str, e: impl Display) -> String {
    format!("vtium-config cannot run {program}: {e}.")
}

/// What the reload on VT `vt` did, `reload`, a line each: that it
/// applied the new files, then each change that waits for the next session
/// or for a head's sessions to end; or why it applied nothing. A change
/// that waits for a restart goes in the question that offers the restart
/// ([`restart_because`]).
pub fn reload_said(vt: u16, reload: &crate::vts::Reload) -> Vec<String> {
    use crate::vts::{Reload, Waiting};
    use vtium_settings::control::{Answer, Reason};
    let answer = match reload {
        Reload::Unanswered => {
            return vec![format!(
                "The vtium on VT {vt} gave no answer to the request to reload, so vtium-config cannot tell whether it applied the new files. vtium's log says what happened."
            )];
        }
        Reload::Answered(answer) => answer,
    };
    let line = match answer {
        Answer::Ok(waits) => {
            let waiting = Waiting::of(waits);
            let mut lines = vec![format!(
                "The vtium on VT {vt} reloaded the new files, and its sessions keep running."
            )];
            if !waiting.next_session.is_empty() {
                let keys = key_list(&waiting.next_session);
                lines.push(format!(
                    "On VT {vt}, the change to {keys} takes effect at each console's next session."
                ));
            }
            for head in waiting.sessions_end {
                lines.push(format!(
                    "On VT {vt}, the head {head} keeps its running configuration until its last session ends."
                ));
            }
            for item in waiting.other {
                lines.push(format!("The vtium on VT {vt} also answered {item}."));
            }
            return lines;
        }
        Answer::NotApplied(Reason::Invalid) => format!(
            "The vtium on VT {vt} did not reload, because vtium.conf has an error that drops part of it. It keeps its running configuration, and vtium check-config names the error."
        ),
        Answer::NotApplied(Reason::Untrusted) => format!(
            "The vtium on VT {vt} did not reload, because it cannot read vtium.conf or does not trust it. It keeps its running configuration, and vtium check-config says why."
        ),
        Answer::NotApplied(Reason::Missing) => format!(
            "The vtium on VT {vt} did not reload, because there is no vtium.conf. It keeps its running configuration."
        ),
        Answer::NotApplied(Reason::ClosedPolicy) => format!(
            "The vtium on VT {vt} did not reload, because vtium.conf states an open policy while a closed one runs. It keeps its running configuration."
        ),
        Answer::TrialRunning => format!(
            "The vtium on VT {vt} did not reload, because a trial of a configuration runs there. Install again once the trial ends."
        ),
        Answer::NotAllowed => format!(
            "The vtium on VT {vt} refused to reload. It takes the request from root, from the user it runs as, and from a user logged in on one of its consoles."
        ),
        Answer::UnknownRequest => {
            format!("The vtium on VT {vt} does not know the request to reload.")
        }
        Answer::Kept
        | Answer::NoCandidate
        | Answer::CandidateInvalid
        | Answer::NoTrial
        | Answer::NoSupervisor
        | Answer::Reverted => trial_said(vt, answer),
        Answer::NotApplied(Reason::Other(_)) | Answer::Other(_) => {
            format!("The vtium on VT {vt} answered the request to reload: {answer}")
        }
    };
    vec![line]
}

/// What the vtium on VT `vt` said, `answer`, about a trial of a
/// configuration: that a person kept it, that it went back, or why it
/// did not start or revert one. An answer that says nothing about a
/// trial is shown as vtium sent it.
pub fn trial_said(vt: u16, answer: &vtium_settings::control::Answer) -> String {
    use vtium_settings::control::Answer;
    match answer {
        Answer::Kept => format!(
            "The vtium on VT {vt} keeps the new configuration, because k was pressed at the machine."
        ),
        Answer::Reverted => format!(
            "The vtium on VT {vt} went back to the configuration it ran before, because a key other than k was pressed or none was pressed in time."
        ),
        Answer::NoCandidate => format!(
            "The vtium on VT {vt} found no configuration to try that it trusts: none is staged, or a user other than root can change it. It changed nothing."
        ),
        Answer::CandidateInvalid => format!(
            "The vtium on VT {vt} did not try the new configuration, because it has an error or states an open policy while a closed one runs. It keeps its running configuration."
        ),
        Answer::TrialRunning => format!(
            "A trial of a configuration already runs on VT {vt}, so vtium did not start another. Try again once it ends."
        ),
        Answer::NoTrial => {
            format!("No trial of a configuration runs on VT {vt}, so there was nothing to revert.")
        }
        Answer::NoSupervisor => format!(
            "The vtium on VT {vt} did not try the new configuration. It states a closed policy, so only a restart of vtium could go back to the open one that runs, and vtium found no service manager that would start it again. A service manager that vtium does not know by name counts as none."
        ),
        Answer::Ok(_)
        | Answer::NotApplied(_)
        | Answer::NotAllowed
        | Answer::UnknownRequest
        | Answer::Other(_) => format!("The vtium on VT {vt} answered: {answer}"),
    }
}

/// Why a restart is what applies the new file on VT `vt`, whose vtium
/// can reload, from what became of its reload, `reload`: the start of the
/// question that offers the restart.
pub fn restart_because(vt: u16, reload: &crate::vts::Reload) -> String {
    use crate::vts::Reload;
    use vtium_settings::control::{Answer, Reason};
    match reload {
        Reload::Answered(answer @ Answer::Ok(_)) => {
            let keys = key_list(&answer.restart_keys());
            format!("On VT {vt}, the change to {keys} takes effect only when vtium restarts.")
        }
        Reload::Answered(Answer::NotApplied(Reason::ClosedPolicy)) => format!(
            "On VT {vt}, only a restart of vtium moves from the closed policy that runs to the open one the new file states."
        ),
        Reload::Answered(_) | Reload::Unanswered => {
            format!("On VT {vt}, only a restart makes sure that vtium runs with the new file.")
        }
    }
}

/// Why a restart is what applies the new file on the VTs `vts`, whose
/// vtium is older than the reload: the start of the question that offers
/// the restart.
pub fn restart_old(vts: &[u16]) -> String {
    let on = vt_list(vts);
    format!("The vtium on {on} cannot reload, so only a restart applies the new file there.")
}

/// Keys as a person reads them: "login", "login and term", or "login,
/// term, and vt".
fn key_list(keys: &[&str]) -> String {
    match keys {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [a, b] => format!("{a} and {b}"),
        [first @ .., last] => {
            let first = first.join(", ");
            format!("{first}, and {last}")
        }
    }
}

/// The start of the question that offers a restart: what a restart does
/// to the sessions on a VT.
pub const RESTART_KEEPS_SESSIONS: &str = "A restart keeps the sessions on a VT running, because systemd holds their terminals open while vtium starts again. Each screen is cleared and drawn again, and its scrollback is lost.";

/// What starting vtium on VT `vt` stops, in the question that offers it:
/// `other` is what runs there now.
pub fn start_stops(vt: u16, other: &str) -> String {
    format!("Starting vtium on VT {vt} stops what runs there now, {other}, and ends its sessions.")
}

/// The question that offers to start vtium on the VTs `start` and to
/// restart it on the VTs `restart`.
pub fn start_and_restart(start: &[u16], restart: &[u16]) -> String {
    let (start, restart) = (vt_list(start), vt_list(restart));
    format!("Start vtium on {start}, and restart it on {restart}?")
}

/// The question that offers to start vtium on the VTs `start`.
pub fn start_on(start: &[u16]) -> String {
    let start = vt_list(start);
    format!("Start vtium on {start}?")
}

/// The question that offers to restart vtium on the VTs `restart`.
pub fn restart_on(restart: &[u16]) -> String {
    let restart = vt_list(restart);
    format!("Restart vtium on {restart}?")
}

/// What vtium-config says when the person answers no.
pub const NOT_RESTARTED: &str = "Nothing was started or restarted.";

/// The line over the commands that apply the new file later, one a line.
pub const LATER: &str = "To apply the new vtium.conf now, run:";

/// What vtium-config says when `systemctl` fails.
pub const SYSTEMCTL_FAILED: &str =
    "systemctl failed, and the lines above say why. The new vtium.conf is installed all the same.";

/// What vtium-config says once vtium started or restarted on `vts`.
pub fn running_on(vts: &[u16]) -> String {
    let vts = vt_list(vts);
    format!("vtium now runs with the new vtium.conf on {vts}.")
}

/// The TUI's message after an install of the draft `name` that started or
/// restarted vtium on `vts`.
pub fn installed_running(name: &str, vts: &[u16]) -> String {
    let vts = vt_list(vts);
    format!("Installed draft {name}. vtium now runs with it on {vts}.")
}

/// The TUI's message after an install of the draft `name` where systemctl
/// failed.
pub fn installed_systemctl_failed(name: &str) -> String {
    format!(
        "Installed draft {name}, but systemctl could not start or restart vtium on every VT. Run vtium console status to see where vtium runs."
    )
}

/// What the TUI's message adds for each VT `vt` where vtium is not enabled
/// and the heads `heads` do not appear.
pub fn not_enabled_so_absent(vt: u16, heads: &[String]) -> String {
    let named = head_list(heads);
    format!("vtium is not enabled on VT {vt}, so {named} does not appear there.")
}

// flowmodel.rs: the Flow view's rules and `vtium-config flow`

/// A rule's state when vtium check-config gives no reason why vtium
/// ignores it.
pub const RULE_IGNORED: &str = "vtium ignores this rule";

/// The state of a display rule whose general selector matches no
/// connected display.
pub const NO_DISPLAY_MATCHES: &str = "matches no connected display";

/// The state of an input rule whose general selector matches no connected
/// device.
pub const NO_DEVICE_MATCHES: &str = "matches no connected device";

/// The state of a rule that names one device, and of that device in
/// `vtium-config flow`, when it is not connected.
pub const NOT_CONNECTED: &str = "in a rule, not connected";

/// The state of a rule that an earlier rule `n` shadows, numbered from 1.
pub fn matches_first(n: usize) -> String {
    format!("rule {n} matches first")
}

/// The state of a rule that needs udev's database, which this machine
/// lacks.
pub const NEEDS_UDEV: &str = "needs udev";

/// The mark after a rule's state when the head it sends to does not exist.
pub const HEAD_NOT_FOUND: &str = "! head not found";

/// How many problems vtium check-config finds in the draft, on the state
/// line.
pub fn problems(n: usize) -> String {
    match n {
        0 => "no problems".to_owned(),
        1 => "1 problem".to_owned(),
        n => format!("{n} problems"),
    }
}

/// The state line `vtium-config flow` starts with: the draft's name, how
/// it differs from the installed vtium.conf and what waits beside it, and
/// its [`problems`].
pub fn state_line(name: &str, differs: &str, problems: &str) -> String {
    format!("draft {name}: {differs} · {problems}")
}

/// Where `vtium-config flow` says a device goes: the rule `n` that sends
/// it, numbered from 1.
pub fn sent_by_rule(n: usize) -> String {
    format!("-> rule {n}")
}

/// Where `vtium-config flow` says a device goes when no rule matches it:
/// the input policy.
pub fn sent_by_policy(policy: &str) -> String {
    format!("-> policy {policy}")
}

/// The heading over the display rules in `vtium-config flow`.
pub const DISPLAY_RULES: &str = "display rules";

/// A head's line in `vtium-config flow`: its name, its [`consoles`] and
/// its look.
pub fn head_line(name: &str, consoles: &str, look: &str) -> String {
    format!("{name}: {consoles}, look {look}")
}

/// How many consoles a head has, in `vtium-config flow`.
pub fn consoles(n: u32) -> String {
    match n {
        1 => "1 console".to_owned(),
        n => format!("{n} consoles"),
    }
}

/// A look's font size in `vtium-config flow`, in points.
pub fn points(n: u32) -> String {
    format!("{n} pt")
}

/// What `vtium-config flow` says of a look that names no font set and no
/// size, so that it uses the font set at the top of vtium.conf.
pub const TOP_FONT_SET: &str = "the font set at the top of vtium.conf";

/// The note `vtium-config flow` puts after a look that no head uses.
pub const NO_HEAD_USES_IT: &str = "no head uses it";

/// The heading over the input rules in `vtium-config flow`.
pub const INPUT_RULES: &str = "input rules";

/// The heading over the input devices in `vtium-config flow`.
pub const INPUT_DEVICES: &str = "input devices";

/// A font that the draft's font sets need and this machine lacks, on a
/// line of its own at the end of `vtium-config flow`.
pub fn missing(font: &str) -> String {
    format!("missing: {font}")
}

// fontlist.rs

/// Why a font set cannot be read, when the problem is on one of its lines:
/// the Fonts list and `vtium-config fonts` show it as the font set's state.
pub fn line_why(line: usize, why: &str) -> String {
    format!("line {line}: {why}")
}

// flow.rs

/// A display or input rule's name in the Flow view's list of tags and on
/// the route card, numbered from 1.
pub fn rule_number(n: usize) -> String {
    format!("rule {n}")
}

/// The input policy's name in the Flow view's list of tags and on the
/// route card.
pub fn policy(policy: &str) -> String {
    format!("policy {policy}")
}

// places.rs

/// Why vtium-config does not read a file larger than `limit` bytes.
pub fn too_large(path: &str, limit: u64) -> String {
    format!("{path} is too large: the limit is {limit} bytes")
}

/// Why vtium-config does not read a file that is not UTF-8 text.
pub fn not_utf8(path: &str) -> String {
    format!("{path} is not UTF-8 text")
}

// banner.rs

/// What the program is and does, which `--help about` ends with.
pub const PURPOSE: &str = "vtium-config sets up the vtium console: its fonts and font sets, its settings and heads, checked before they are saved.";

/// `--help about`'s first line where the banner cannot be drawn: the
/// program's name and its version.
pub fn name_version(version: &str) -> String {
    format!("vtium-config {version}")
}

/// The tagline under the banner's art in a wide terminal, before the
/// version.
pub const TAGLINE_WIDE: &str = "fonts and settings for the vtium console";

/// The tagline under the banner's art in a narrow terminal, before the
/// version.
pub const TAGLINE_NARROW: &str = "the console's fonts";

// library.rs

/// Why `library add` copies nothing: the draft has no look or head of that
/// name.
pub fn no_section_to_copy(name: &str) -> String {
    format!("there is no section named {name} to copy")
}

/// A saved look in `library list`, as `library take` and `library rm` name
/// it.
pub fn library_look(name: &str) -> String {
    format!("look {name}")
}

/// A saved head in `library list`, as `library take` and `library rm` name
/// it.
pub fn library_head(name: &str) -> String {
    format!("head {name}")
}

/// A saved rule in `library list`: its number, a tab, and the rule as
/// vtium.conf writes it.
pub fn library_rule(n: usize, rule: &str) -> String {
    format!("rule {n}\t{rule}")
}

// options.rs: the options that take a value, in the usage and vtium-config(1)

/// What `--configdir` names, beside it in the usage and vtium-config(1).
pub const CONFIGDIR_DOES: &str = "the directory of vtium.conf, instead of /etc/vtium";

/// What `--frits` names, beside it in the usage and vtium-config(1).
pub const FRITS_DOES: &str = "the font set directory, instead of the one font-frits names";

/// What `--sudo` names, beside it in the usage and vtium-config(1).
pub const SUDO_DOES: &str = "the program that runs apply as root, instead of sudo";

/// What `--vtium` names, beside it in the usage and vtium-config(1).
pub const VTIUM_DOES: &str = "the vtium binary apply checks files with, instead of /usr/bin/vtium";

/// What `--kbd-dir` names, beside it in the usage and vtium-config(1).
pub const KBD_DIR_DOES: &str = "a kbd data directory, instead of the built-in list (repeatable)";

/// What `--font-dir` names, beside it in the usage and vtium-config(1).
pub const FONT_DIR_DOES: &str =
    "an outline font directory, instead of the built-in list (repeatable)";

/// What `--vconsole-conf` names, beside it in the usage and vtium-config(1).
pub const VCONSOLE_CONF_DOES: &str = "vconsole.conf, instead of /etc/vconsole.conf";

/// What `--kernel-cmdline` names, beside it in the usage and vtium-config(1).
pub const KERNEL_CMDLINE_DOES: &str = "the kernel command line, instead of /proc/cmdline";

/// What `--sys` names, beside it in the usage and vtium-config(1).
pub const SYS_DOES: &str = "sysfs, where displays and input devices are read, instead of /sys";

/// What `--udev-data` names, beside it in the usage and vtium-config(1).
pub const UDEV_DATA_DOES: &str = "udev's database, instead of /run/udev/data";

/// What `--helper` names, beside it in the usage and vtium-config(1).
pub const HELPER_DOES: &str =
    "the font helper to start, instead of vtium-font-helper beside this program";

/// What `--root` names, beside it in the usage and vtium-config(1).
pub const ROOT_DOES: &str = "the root directory report reads the machine under, instead of /";

/// Why the command cannot read the draft under `dir`.
pub fn draft_under(dir: impl Display, e: impl Display) -> String {
    format!("the draft under {dir}: {e}")
}

/// What the Fonts tab's facts and detail say of a proportional font, and
/// the form for a font set when one fills its text role: the console
/// draws such a font in its grid, so the text looks uneven.
pub const PROPORTIONAL: &str = "Proportional: the console draws each character in its grid cell, so text in this font looks uneven.";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vts::Reload;
    use vtium_settings::control::{ANSWERS, Answer};

    // Each answer the control socket's protocol knows has a sentence of
    // its own on the command line, and none is shown as it came. The
    // answers about a trial have theirs where a trial's outcome is said.
    #[test]
    fn each_answer_the_protocol_knows_is_said_in_words() {
        for line in ANSWERS {
            let answer = Answer::parse(line);
            let as_it_came = Answer::Other((*line).to_owned());
            assert_ne!(
                reload_said(2, &Reload::Answered(answer.clone())),
                reload_said(2, &Reload::Answered(as_it_came.clone())),
                "{line}"
            );
            if !matches!(
                answer,
                Answer::Ok(_) | Answer::NotApplied(_) | Answer::NotAllowed | Answer::UnknownRequest
            ) {
                assert_ne!(trial_said(2, &answer), trial_said(2, &as_it_came), "{line}");
            }
        }
    }
}
