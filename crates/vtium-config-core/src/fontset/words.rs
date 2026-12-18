//! The words of a font set's copy, rename and edit, which the Looks tab's
//! `c`, `F2` and the form's last row say as `vtium-config copy-frit`,
//! `rename-frit` and `edit-frit` say them, and of a name a font set
//! cannot have.

/// A font role in the Fonts tab's list and the Looks tab's set editor.
pub fn role_name(role: super::SetRole) -> &'static str {
    use super::SetRole;
    match role {
        SetRole::Text => "Regular",
        SetRole::Scripts => "Scripts",
        SetRole::Symbols => "Symbols and icons",
        SetRole::Emoji => "Emoji",
        SetRole::Fallback => "Fallback",
    }
}

/// Why a font set cannot take a name: the name breaks the rule of a font
/// set's name, or a built-in font has it.
pub const BAD_NAME: &str = "A font set's name has 1 to 64 letters, digits, '.', '_', '+' or '-', and differs from each built-in font's name.";

/// Why a font set cannot take the name `name`, which a font set has
/// already.
pub fn set_taken(name: &str) -> String {
    format!("A font set named {name} exists already. Type another name.")
}

/// Why a font set cannot replace the installed set `name`, whose file is
/// not text.
pub fn replaces_binary(name: &str) -> String {
    format!("A new font set cannot replace {name}.vtfrit: the installed file is not text.")
}

/// Why a font set's text cannot go into the configuration: vtium's reader
/// refuses it, for the reason `why`.
pub fn does_not_read(why: &str) -> String {
    format!("vtium cannot read this font set: {why}")
}

/// Why the font set `name` cannot be copied, renamed or changed: the
/// configuration has no text of that name.
pub fn no_such_set(name: &str) -> String {
    format!("You cannot change {name}: vtium-config cannot read the font set.")
}

/// Why a font set that the next save removes cannot be changed.
pub fn cannot_edit_removed_set(name: &str) -> String {
    format!("You cannot edit {name}: Save removes the font set.")
}

/// Why a font set that the next save removes cannot be renamed.
pub fn cannot_rename_removed_set(name: &str) -> String {
    format!("You cannot rename {name}: Save removes the font set.")
}

/// Why a font set that ships with vtium cannot be renamed.
pub fn cannot_rename_shipped_set(name: &str) -> String {
    format!("You cannot rename {name}, which ships with vtium. Copy it to make your own.")
}

/// Why a font set that ships with vtium cannot be changed in place.
pub fn cannot_edit_shipped_set(name: &str) -> String {
    format!("You cannot change {name}, which ships with vtium. Copy it to make your own.")
}

/// The name of the change that copies a font set.
pub fn set_copied(from: &str, name: &str) -> String {
    format!("copy the font set {from} as {name}")
}

/// The name of the change that renames a font set.
pub fn set_renamed(old: &str, new: &str) -> String {
    format!("rename the font set {old} to {new}")
}

/// The name of the change that writes an edited font set.
pub fn edited(name: &str) -> String {
    format!("edit the font set {name}")
}

/// What the message line and `copy-frit` say once a font set's copy is
/// made.
pub fn copied(from: &str, name: &str) -> String {
    format!("The font set {name} is a copy of {from}.")
}

/// What the message line and `rename-frit` say once a font set is
/// renamed.
pub fn renamed(old: &str, new: &str) -> String {
    format!("The font set {old} is now {new}.")
}

/// What the message line and `edit-frit` say once a font set's changed
/// text is in the configuration.
pub fn changed(name: &str) -> String {
    format!("The font set {name} is changed.")
}

/// What the form's last row and `edit-frit` say when the font set `name`
/// is left as it was, which writes nothing.
pub fn unchanged(name: &str) -> String {
    format!("Font set {name} is unchanged. No files written.")
}

/// Why `edit-frit` cannot put the font `font` into a font set: no active
/// font has that name, as the font set form offers only active fonts.
pub fn not_active(font: &str) -> String {
    format!(
        "The font {font} is not active, so a font set cannot use it. Name an active font by its family or its file, or activate the font first with vtium-config activate."
    )
}

/// Why `edit-frit` cannot put a font built into vtium into a role other
/// than the text font.
pub const BUILT_IN_TEXT_ONLY: &str =
    "A font built into vtium can only be the text font of a font set.";

/// Why `edit-frit` cannot leave a font set's text font empty.
pub const NEEDS_TEXT: &str =
    "A font set needs a text font. --text takes the name of an active font.";
