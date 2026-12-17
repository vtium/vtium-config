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

/// What Ctrl+Z did, on the message line.
pub fn undid(step: &str) -> String {
    format!("Undid {step}. [Ctrl+Y] redoes it.")
}

/// What Ctrl+Y did, on the message line.
pub fn redid(step: &str) -> String {
    format!("Redid {step}. [Ctrl+Z] undoes it.")
}

/// What `vtium-config undo` did, which it prints: the message line's
/// words, with the command that makes the step again.
pub fn undid_command(step: &str) -> String {
    format!("Undid {step}. vtium-config redo makes it again.")
}

/// What `vtium-config redo` did, which it prints.
pub fn redid_command(step: &str) -> String {
    format!("Redid {step}. vtium-config undo takes it back.")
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
    format!("{step}, taken back")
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

/// The same for the font at `path`, which the draft installs as a system
/// font.
pub fn system_font(path: &str) -> String {
    format!("install {path} as a system font")
}

/// The name of a step that a command made where vtium-config cannot name
/// what changed: the command, `command`, as it was typed after
/// vtium-config.
pub fn command_change(command: &str) -> String {
    format!("vtium-config {command}")
}
