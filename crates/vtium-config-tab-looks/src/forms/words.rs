//! What the Looks tab's forms and questions say on screen: the new look,
//! the new font set's form and its roles' lists, the form on a font set
//! that Edit opens, a font set's Copy and Rename, the removal of a font
//! set, and the questions before a look is deleted or something a look
//! uses is deactivated. Each string follows the rules for strings on
//! screen: the topic first, the reader's words, one line where a paragraph
//! was, and every key to press in brackets.
//!
//! References:
//! - crates/AGENTS.md, "Strings on screen", rules 1 to 9.
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

// A font set's copy, rename and edit say what the commands of the same
// actions say, so their words live beside the code in vtium-config-core.
pub use vtium_config_core::fontset::words::{
    BAD_NAME, cannot_edit_removed_set, cannot_rename_shipped_set, does_not_read, edited,
    no_such_set, replaces_binary, set_copied, set_renamed, set_taken,
};
/// The name a new look takes before the person types one, and the base of
/// the next free name after it.
pub const NEW_LOOK_NAME: &str = "new-look";

/// The name of the change that makes a look.
pub fn look_made(name: &str) -> String {
    format!("make the look {name}")
}

/// What the message line says once `n` has made a look.
pub fn type_look_name(name: &str) -> String {
    format!("New look {name}. Type a name in its place, or press [Enter] to keep it.")
}

/// The question before `r` deletes the look `name`, which names the
/// display groups that draw it. Those display groups then draw the
/// built-in look `default`.
pub fn delete_question(name: &str, terminals: &[String]) -> String {
    match terminals {
        [] => format!("Delete the look {name}? No display shows this look."),
        [one] => {
            format!("Delete the look {name}? The display group {one} then uses the default look.")
        }
        many => {
            let names = many.join(", ");
            format!("Delete the look {name}? The display groups {names} then use the default look.")
        }
    }
}

/// The question before Esc throws away the changes in the font set form:
/// a new font set's, or those to the font set `editing` that Edit opened.
pub fn throw_away(editing: Option<&str>) -> String {
    match editing {
        None => "Throw away the new font set?".to_owned(),
        Some(name) => format!("Throw away your changes to the font set {name}?"),
    }
}

/// `r` on the built-in look `name`, which vtium-config never deletes.
pub fn cannot_delete_built_in(name: &str) -> String {
    format!("You cannot delete {name}, which is built into vtium. [c] copies it.")
}

/// The name of the change that deletes a look.
pub fn look_deleted(name: &str) -> String {
    format!("delete the look {name}")
}

/// The question before Space deactivates the color scheme or pointer
/// theme `name`, which the looks `looks` use. A `None` among them is
/// vtium.conf's top level, which every look that names no other draws.
pub fn deactivate_question(name: &str, looks: &[Option<String>]) -> String {
    let named: Vec<&str> = looks.iter().filter_map(Option::as_deref).collect();
    if looks.iter().any(Option::is_none) {
        return format!(
            "Deactivate {name}? After Save, each look that takes its choice from vtium.conf draws without {name}."
        );
    }
    match named.as_slice() {
        [one] => format!("Deactivate {name}? After Save, the look {one} draws without it."),
        many => {
            let names = many.join(", ");
            format!("Deactivate {name}? After Save, the looks {names} draw without it.")
        }
    }
}

/// The name of the change `r` makes when it marks a font set for
/// removal, which the message line and Undo show.
pub fn remove_name(name: &str) -> String {
    format!("remove the font set {name}")
}

/// The name of the change `r` makes when it takes a font set's mark for
/// removal back.
pub fn keep_name(name: &str) -> String {
    format!("keep the font set {name}")
}

/// What the message line says after `r` on a font set.
pub fn removal_marked(name: &str) -> String {
    format!("Save removes the font set {name}. [r] again cancels the removal.")
}

/// What the message line says after `r` takes a font set's mark for
/// removal back.
pub fn removal_taken_back(name: &str) -> String {
    format!("Canceled removal of font set {name}. Saving will keep it.")
}

/// What the message line says after `r` on a font set only the
/// configuration adds, which takes it back out.
pub fn new_set_taken_back(name: &str) -> String {
    format!("Removed the new font set {name} from the configuration.")
}

/// Why `r` cannot remove a font set that ships with vtium, on the message
/// line. F1 opens the refusal of `remove-frit`, which names the set's file.
pub fn cannot_remove_shipped_set(name: &str) -> String {
    format!("Cannot remove {name}, which comes with vtium. [F1] Details")
}

/// Why `r` cannot remove a font set that is neither installed nor added.
pub fn cannot_remove(name: &str) -> String {
    format!("Nothing to remove: no font set named {name} is installed or added.")
}

/// The form's title.
pub const FORM_TITLE: &str = "New font set";

/// The section for fonts that add characters the text font lacks.
pub const ADDITIONAL_FONTS: &str = "Additional fonts";

/// The section for choosing how the console draws six character ranges.
pub const DRAWING: &str = "Drawing";

/// The heading above the four text styles.
pub const FIELD_TEXT: &str = "Text font";

/// The line under the title of the font set form opened on a look.
pub fn for_look(look: &str) -> String {
    format!("The look {look} will use this new font set.")
}

/// The row for drawing block elements.
pub const FIELD_BLOCKS: &str = "Block elements";

/// The row for drawing Symbols for Legacy Computing.
pub const FIELD_LEGACY: &str = "Legacy computing";

/// The label of the form's row for where box drawing comes from.
pub const FIELD_BOX: &str = "Box drawing";

/// The label of the form's row for the font set's name, its last field.
pub const FIELD_NAME: &str = "Name";

/// The form's last row, which adds the font set.
pub const ADD: &str = "Add this font set";

/// The hint beside Additional fonts, in the order vtium tries them.
pub const ROW_ORDER: &str = "Each font adds characters the ones above lack.";

/// The warning beside Text font when the regular face is proportional.
pub const PROPORTIONAL: &str = "Proportional: text in this font may look uneven.";

/// A style that vtium makes from the regular glyph.
pub const SYNTHETIC: &str = "Synthetic (from regular)";

/// A character group with no font of its own.
pub const NO_EXTRA_FONT: &str = "No extra font";

/// The required text font before the person chooses one.
pub const CHOOSE_TEXT: &str = "Choose a font";

/// The fallback row and list when the set has no extra fallback font.
pub const LEAVE_EMPTY: &str = "None";

/// The last choice of a role's list, which lets the person type a font.
pub const OTHER: &str = "Other…";

/// A font built into vtium, beside its name in the text font's list.
pub const BUILT_IN: &str = "built in";

/// The note beside an active font in a role's list that the font helper
/// has not described yet, such as a file found by Read fonts again a
/// moment ago, so the list cannot yet say which roles it fits.
pub const WAITING: &str = "no description from the font helper yet";

/// The drawing row and its list when the range follows the set.
pub fn inherited(source: &str) -> String {
    format!("{source} (inherited)")
}

/// A range left to the console configuration.
pub fn configured(source: &str) -> String {
    format!("{source} (from vtium.conf)")
}

/// A choice the set keeps even when the configuration overrides it.
pub fn overridden(choice: &str, actual: &str) -> String {
    format!("{choice} · vtium.conf uses {actual}")
}

/// The drawing choice that uses vtium's built-in shapes.
pub const BOX_OWN: &str = "vtium sprites";

/// The drawing choice that uses the fonts in this set.
pub const BOX_FONT: &str = "Font set";

/// The drawing choice that lets vtium fill in missing characters.
pub const BOX_AUTO: &str = "Auto";

/// What the message line says while a font is typed after Other….
pub const TYPE_FONT: &str = "Type a family, such as JetBrains Mono, or the spelling of a font set file, such as kbd:ter-v16n.";

/// What the message line says while the name is typed.
pub const TYPE_NAME: &str = "Type a name in its place, or press [Enter] to keep it: up to 64 letters, digits, '.', '_', '+' or '-'.";

/// The action bar's label for Enter on the name, which Enter lets the
/// person type.
pub const ENTER_ON_NAME: &str = "Type name";

/// Why the form cannot add the font set.
pub const NEEDS_TEXT: &str =
    "A font set needs a regular face. [Enter] on Regular lists the choices.";

/// The comment on the first line of the font set the form writes.
pub fn made_by_form(name: &str) -> String {
    format!("{name}: made by vtium-config's new font set form")
}

/// The name of the change that adds a font set.
pub fn added(name: &str) -> String {
    format!("add the font set {name}")
}

/// F1's text on the form, one line of the sheet each: what a font set
/// is and what each role holds. An empty line is a blank line between
/// paragraphs.
pub const ABOUT_FONT_SETS: [&str; 12] = [
    "A font set can mix bitmap and outline fonts. Later fonts add the characters that earlier fonts lack. No extra font leaves that job to the fonts already in the set.",
    "",
    "Regular: the main text font in any writing system. The first choice fills in active styles from the same family. You can change each style separately.",
    "For a synthetic style, vtium thickens the regular letter for bold, slants it for italic and does both for bold italic. The same rule applies to letters a chosen style lacks.",
    "Scripts: pick one or more fonts for other writing systems, such as Arabic or Han. Pick a font again to remove it.",
    "Symbols and icons: for example, a Nerd Fonts or Powerline font for shell prompts.",
    "Emoji: a font for emoji, such as a color emoji font.",
    "Fallback: the last font in the set.",
    "Box drawing: choose how vtium draws boxes. Each of the next five rows controls another range of characters.",
    "An inherited range follows the font set. By default, vtium draws its own shapes (sprites). Auto uses sprites only for missing characters. None shows the missing character marker for the whole group. A setting in vtium.conf takes priority.",
    "",
    "Each list puts active fonts suited to the role first. Other… lets you type a family or file. [Enter] on Name lets you name a new set. Save installs the set.",
];

/// F1's heading over a choice's own facts.
pub const THIS_CHOICE: &str = "The highlighted choice:";

/// The name a new color scheme is offered before the person types one,
/// and the base of the next free name after it.
pub const NEW_SCHEME_NAME: &str = "new-scheme";

pub use vtium_config_core::schemes::words::{
    made_from, not_text, scheme_copied, scheme_kept, scheme_made, scheme_removed, scheme_renamed,
    scheme_taken,
};

/// What the message line says while a name is typed.
pub const TYPE_NEW_SCHEME: &str =
    "Type the new scheme's name, then press [Enter]. The colors come from legacy.";

/// What the message line says while the name of a copy is typed.
pub fn type_copy(from: &str) -> String {
    format!("Type a name for the copy of {from}, then press [Enter].")
}

/// What the message line says while the look `old`'s new name is typed.
pub fn type_look_rename(old: &str) -> String {
    format!("Type a new name and press [Enter]. Display groups that use {old} follow the rename.")
}

/// What the message line says while a scheme's new name is typed.
pub fn type_rename(old: &str) -> String {
    format!("Type a new name and press [Enter]. Looks that use {old} follow the rename.")
}

/// What the message line says when Edit on a built-in or shipped scheme
/// makes a copy first.
pub fn edit_copies(from: &str, built_in: bool) -> String {
    let what = if built_in {
        "is built into vtium"
    } else {
        "ships with vtium"
    };
    format!("{from} {what}. Edit makes your own copy. Type the copy's name.")
}

/// Why a scheme cannot be copied.
pub fn cannot_copy(name: &str) -> String {
    format!("Cannot read or copy {name}. [Enter] Details")
}

/// Why a built-in or shipped scheme cannot be renamed.
pub fn cannot_rename(name: &str, built_in: bool) -> String {
    if built_in {
        format!("You cannot rename {name}, which is built in. [c] copies it.")
    } else {
        format!("You cannot rename {name}, which ships with vtium. [c] copies it.")
    }
}

/// Why a scheme that is removed at the next save cannot be renamed.
pub fn cannot_rename_removed(name: &str) -> String {
    format!("You cannot rename {name}: Save removes the scheme. [r] cancels the removal.")
}

/// Why a built-in or shipped scheme cannot be removed.
pub fn cannot_remove_scheme(name: &str, built_in: bool) -> String {
    if built_in {
        format!("You cannot remove {name}, which is built into vtium.")
    } else {
        format!("You cannot remove {name}, which ships with vtium. [Space] deactivates it.")
    }
}

/// The question before Remove takes the scheme `name` away, naming the
/// looks that use it: `None` among them is vtium.conf's top level.
pub fn remove_scheme_question(name: &str, users: &[Option<String>]) -> String {
    let looks: Vec<&str> = users.iter().filter_map(Option::as_deref).collect();
    let top = users.iter().any(Option::is_none);
    let question = format!("Remove the scheme {name}?");
    match (top, looks.as_slice()) {
        (false, []) => format!("{question} No look uses the scheme."),
        (false, [one]) => {
            format!("{question} The look {one} then uses vtium.conf's scheme.")
        }
        (false, many) => {
            let names = many.join(", ");
            format!("{question} The looks {names} then use vtium.conf's scheme.")
        }
        (true, []) => {
            format!("{question} vtium.conf uses the scheme. vtium then draws with legacy.")
        }
        (true, many) => {
            let names = many.join(", ");
            format!(
                "{question} vtium.conf and the looks {names} use the scheme. All then draw with legacy."
            )
        }
    }
}

/// The naming pane's title while a new color scheme is named.
pub const NEW_SCHEME_TITLE: &str = "New color scheme";

/// The naming pane's title while a copy of a scheme is named.
pub fn copy_title(from: &str) -> String {
    format!("Copy of {from}")
}

/// The naming pane's title while a scheme is renamed.
pub fn rename_title(old: &str) -> String {
    format!("Rename {old}")
}

/// The naming pane's label of the name being typed.
pub const NAME_LABEL: &str = "Name";

/// The naming pane's label of the scheme a new or copied scheme takes
/// its colors from.
pub const FROM_LABEL: &str = "Colors from";

/// The naming pane's label of the looks that follow a renamed scheme.
pub const FOLLOW_LABEL: &str = "Used by";

/// The naming pane's one line of keys.
pub const NAMING_KEYS: &str = "[Enter] keeps the name as one change. [Esc] cancels.";

/// The title of the form while it edits the font set `name`.
pub fn edit_title(name: &str) -> String {
    format!("Edit the font set {name}")
}

/// The line under the title of the form while it edits a font set in
/// place: what uses the set, which the edit changes. `top` says whether
/// vtium.conf's top-level `font-name` names the set, which a terminal
/// draws with when vtium.conf has no look of its look's name, and `looks`
/// are the looks that draw the set.
pub fn used_by_set(top: bool, looks: &[String]) -> String {
    match (top, looks) {
        (false, []) => "Used by no look.".to_owned(),
        (false, [one]) => format!("Used by 1 look: {one}."),
        (false, many) => {
            let n = many.len();
            let names = many.join(", ");
            format!("Used by {n} looks: {names}.")
        }
        (true, []) => "Used by vtium.conf's top-level settings.".to_owned(),
        (true, [one]) => format!("Used by vtium.conf's top-level settings and 1 look: {one}."),
        (true, many) => {
            let n = many.len();
            let names = many.join(", ");
            format!("Used by vtium.conf's top-level settings and {n} looks: {names}.")
        }
    }
}

/// The form's last row while it edits a font set in place.
pub const KEEP_EDIT: &str = "Keep the changes";

/// What the message line says on the name of a font set the form edits,
/// which stays as it is.
pub const NAME_ON_EDIT: &str =
    "The form keeps the font set's name. [F2] in the list renames the font set.";

/// File properties and whether any look or the top level uses this file.
pub fn font_note(face: &vtium_font_helper::describe::Face, used: bool) -> String {
    let kind = vtium_config_core::found::words::drawn(face.outline, face.monospaced);
    if used {
        format!("In use · {kind}")
    } else {
        kind
    }
}

/// How the form shows a layer of the font sets' directory that an edited
/// set names.
pub fn layer_shown(layer: &str) -> String {
    format!("the layer {layer}")
}

/// What the message line says when Edit, or a font added from the Fonts
/// tab, opens the form on a font set that ships with vtium, which the
/// form copies.
pub fn edit_copies_set(name: &str) -> String {
    format!(
        "{name} ships with vtium. The form makes your own copy. [Enter] on the last row adds the copy."
    )
}

/// What the message line says when the Fonts tab hands the form a font
/// that the role's list does not offer.
pub const NOT_OFFERED: &str = "The form does not offer that font for this role. The font is not active, or the font helper has no description of the font yet.";

/// What the message line says when the Fonts tab hands over a font for
/// another font set while the open font set form holds changes, which the
/// form keeps.
pub const FORM_HOLDS_CHANGES: &str =
    "The font set form holds changes. Press [Esc] to drop the changes, then add the font again.";

/// The naming pane's label of the font set a copy is made from.
pub const SET_FROM_LABEL: &str = "Copies";

/// What the message line says when Edit is pressed on a look, since it
/// acts on a font set.
pub const EDIT_ON_LOOK: &str = "[e] acts on a font set. [Enter] edits a look.";
