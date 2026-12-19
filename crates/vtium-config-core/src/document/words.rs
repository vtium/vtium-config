//! The words of a document's refusals, of its undo and redo, which the
//! message line shows, and of the edits of vtium.conf that no command of
//! vtium config makes, which a step's command shows in their place.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// Why a font set cannot take a built-in font's name.
pub fn built_in(set: &str) -> String {
    format!("{set} is a built-in font, not a font set.")
}

/// Why a font set cannot have the name `set`.
pub fn bad_name(set: &str) -> String {
    format!(
        "{set:?} cannot be a font set's name. A font set's name holds only letters, digits, ., _, + and -."
    )
}

/// Why the font set `set` cannot be removed.
pub fn nothing_to_remove(set: &str) -> String {
    format!("No font set named {set} is installed or added, so there is nothing to remove.")
}

/// A step's name as a sentence of its own, with the period that ends
/// one: a name in the words of Save's review already ends with one, and a
/// name such as `copy the look default into default-2` gains it.
fn sentence(step: &str) -> String {
    if step.ends_with('.') {
        step.to_owned()
    } else {
        format!("{step}.")
    }
}

/// What Ctrl+Z did, on the message line: the change it took back, named
/// as Save's review names it, such as "Undone: The look big uses mono at
/// 24 pt.".
pub fn undid(step: &str) -> String {
    let step = sentence(step);
    format!("Undone: {step} [Ctrl+Y] redoes it.")
}

/// What Ctrl+Y did, on the message line.
pub fn redid(step: &str) -> String {
    let step = sentence(step);
    format!("Redone: {step} [Ctrl+Z] undoes it.")
}

/// What `vtium-config undo` did, which it prints: the message line's
/// words, with the command that makes the step again.
pub fn undid_command(step: &str) -> String {
    let step = sentence(step);
    format!("Undone: {step} vtium-config redo makes it again.")
}

/// What `vtium-config redo` did, which it prints.
pub fn redid_command(step: &str) -> String {
    let step = sentence(step);
    format!("Redone: {step} vtium-config undo takes it back.")
}

/// Undo or Redo, in the TUI or on the command line, where the draft
/// changed outside vtium-config after the last step that its undo steps
/// keep, as an editor changes it.
pub const STEPS_UNMATCHED: &str = "The draft changed outside vtium-config after its last undo step, so vtium-config does not replay its steps. The draft stays as it is.";

/// Undo or Redo where the undo steps beside the draft cannot be read:
/// `why` says why.
pub fn steps_unread(why: &str) -> String {
    format!(
        "vtium-config cannot read the undo steps of the draft, so it does not replay them. The draft stays as it is. {why}"
    )
}

/// Why the steps file beside a draft cannot be read: it is of another
/// form, or cut short.
pub const STEPS_UNREADABLE: &str =
    "The file of undo steps is cut short or has a form that this vtium-config does not read.";

/// Ctrl+Z with nothing to undo.
pub const NOTHING_TO_UNDO: &str = "Nothing to undo.";

/// Ctrl+Y with nothing to redo.
pub const NOTHING_TO_REDO: &str = "Nothing to redo.";

/// The command of a step that adds a look with a vtlook, on the line after
/// the `vtium config look add` command, since no command sets a vtlook.
pub fn wrote_vtlook(vtlook: &str, look: &str) -> String {
    format!("vtium-config wrote vtlook = {vtlook} into [look {look}]")
}

/// The command of a step that writes the `[labels]` section, which no
/// command of `vtium config` writes.
pub const WROTE_LABELS: &str = "vtium-config wrote the [labels] section";

/// The name of a step that an undo took back past the saved document,
/// once a new change drops it, as the question before quitting names each
/// change not saved: `step` is the step's own name.
pub fn taken_back(step: &str) -> String {
    let step = sentence(step);
    format!("Taken back: {step}")
}

/// The name of a change not saved that the document opened with: a line
/// of vtium.conf, `line`, that the draft adds or changes in the section
/// `section`.
pub fn line_set(line: &str, section: &str) -> String {
    format!("{line} in [{section}]")
}

/// The same for a line `line` at the top of vtium.conf, before any
/// section.
pub fn line_set_top(line: &str) -> String {
    format!("{line} in vtium.conf")
}

/// The name of a change not saved that the document opened with: a line
/// of vtium.conf, `line`, that the draft removes from the section
/// `section`.
pub fn line_removed(line: &str, section: &str) -> String {
    format!("{line} removed from [{section}]")
}

/// The same for a line `line` that the draft removes from the top of
/// vtium.conf, before any section.
pub fn line_removed_top(line: &str) -> String {
    format!("{line} removed from vtium.conf")
}

/// The name of a change not saved that the document opened with: the
/// font set `set`, which the draft adds, replaces or removes, as `verb`
/// says.
pub fn font_set_changed(verb: &str, set: &str) -> String {
    format!("{verb} the font set {set}")
}

/// The same for the color scheme `scheme`.
pub fn scheme_changed(verb: &str, scheme: &str) -> String {
    format!("{verb} the color scheme {scheme}")
}

/// The same for a resource at `path` that the draft activates or
/// deactivates, as `verb` says.
pub fn resource_changed(verb: &str, path: &str) -> String {
    format!("{verb} {path}")
}

/// The name of a step that a command made where vtium-config cannot name
/// what changed: the command, `command`, as it was typed after
/// vtium-config.
pub fn command_change(command: &str) -> String {
    format!("vtium-config {command}")
}

/// Save's review and the question before quitting, a line of what saving
/// changes: the look `look` draws the font `font` at `size` points.
pub fn look_uses_at(look: &str, font: &str, size: &str) -> String {
    format!("The look {look} uses {font} at {size} pt.")
}

/// The same for a look whose size neither it nor vtium.conf sets.
pub fn look_uses(look: &str, font: &str) -> String {
    format!("The look {look} uses {font}.")
}

/// The same for a look whose font neither it nor vtium.conf names, drawn
/// at `size` points.
pub fn look_at(look: &str, size: &str) -> String {
    format!("The look {look} draws its font at {size} pt.")
}

/// The same for a new look that sets nothing of its own.
pub fn look_new(look: &str) -> String {
    format!("The look {look} is new.")
}

/// The same for the look `look`, which the change removes.
pub fn look_removed(look: &str) -> String {
    format!("The look {look} is removed.")
}

/// The same for the look `look`, which draws with the color scheme
/// `scheme`.
pub fn look_scheme(look: &str, scheme: &str) -> String {
    format!("The look {look} uses the color scheme {scheme}.")
}

/// The same for another key `key` of the look `look`, set to `value`.
pub fn look_sets(look: &str, key: &str, value: &str) -> String {
    format!("The look {look} sets {key} to {value}.")
}

/// The same for a key `key` that the look `look` no longer sets.
pub fn look_unsets(look: &str, key: &str) -> String {
    format!("The look {look} no longer sets {key}.")
}

/// The same for the display group `group`, which now uses the look
/// `look`.
pub fn group_uses(group: &str, look: &str) -> String {
    format!("Display group {group} uses {look}.")
}

/// The same for the display group `group`, which the change adds.
pub fn group_new(group: &str) -> String {
    format!("Display group {group} is new.")
}

/// The same for the display group `group`, which the change removes.
pub fn group_removed(group: &str) -> String {
    format!("Display group {group} is removed.")
}

/// The same for another key `key` of the display group `group`, set to
/// `value`.
pub fn group_sets(group: &str, key: &str, value: &str) -> String {
    format!("Display group {group} sets {key} to {value}.")
}

/// The same for a key `key` that the display group `group` no longer
/// sets.
pub fn group_unsets(group: &str, key: &str) -> String {
    format!("Display group {group} no longer sets {key}.")
}

/// The same for the setting `key` at the top of vtium.conf, set to
/// `value`.
pub fn setting_is(key: &str, value: &str) -> String {
    format!("The setting {key} is {value}.")
}

/// The same for a line `key` at the top of vtium.conf that sets no
/// value, a setting that is on where its line stands.
pub fn setting_on(key: &str) -> String {
    format!("The setting {key} is on.")
}

/// The same for a line `key` of the look `look` that sets no value.
pub fn look_flag(look: &str, key: &str) -> String {
    format!("The look {look} sets {key}.")
}

/// The same for a line `key` of the display group `group` that sets no
/// value.
pub fn group_flag(group: &str, key: &str) -> String {
    format!("Display group {group} sets {key}.")
}

/// The same for the setting `key`, which vtium.conf no longer sets.
pub fn setting_removed(key: &str) -> String {
    format!("The setting {key} goes back to its default.")
}

/// The same for a section of another kind, such as `rules`, whose lines
/// change, or a section whose lines change in a way no key's sentence
/// names, such as two rules swapped: Whole file shows them.
pub fn section_changed(section: &str) -> String {
    format!("The section [{section}] changes.")
}

/// The same for the lines before the first section, where they change in
/// a way no key's sentence names, such as a key set twice that loses a
/// line.
pub const TOP_CHANGED: &str = "The settings at the top of vtium.conf change.";

/// Save's review and the question before quitting, the line that counts
/// the `n` resources of the kind `kind`, such as "font", that saving
/// activates.
pub fn activations(n: usize, kind: &str) -> String {
    match n {
        1 => format!("1 {kind} activation"),
        n => format!("{n} {kind} activations"),
    }
}

/// The same for the `n` resources of the kind `kind` that saving
/// deactivates.
pub fn deactivations(n: usize, kind: &str) -> String {
    match n {
        1 => format!("1 {kind} deactivation"),
        n => format!("{n} {kind} deactivations"),
    }
}

/// Save's review and the question before quitting, the part of the line
/// that counts the files Save installs: the `n` font sets it adds,
/// replaces or removes.
pub fn font_sets(n: usize) -> String {
    match n {
        1 => "1 font set".to_owned(),
        n => format!("{n} font sets"),
    }
}

/// Save's review and the question before quitting, the line that counts
/// the files Save removes, `files`, such as "1 font set".
pub fn removes(files: &str) -> String {
    format!("Removes {files}")
}

/// The same for the `n` color schemes.
pub fn schemes(n: usize) -> String {
    match n {
        1 => "1 color scheme".to_owned(),
        n => format!("{n} color schemes"),
    }
}

/// The same for the `n` fonts of the person's own that Save installs for
/// everyone.
pub fn system_fonts(n: usize) -> String {
    match n {
        1 => "1 font installed for everyone".to_owned(),
        n => format!("{n} fonts installed for everyone"),
    }
}

/// Two personal fonts share a file name in the system folder.
pub fn copy_conflict(target: &std::path::Path) -> String {
    let target = target.display();
    format!("Two fonts would use the same file. Choose one for {target}.")
}
