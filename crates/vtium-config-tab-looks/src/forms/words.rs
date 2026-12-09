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

/// The name a new look takes before the person types one, and the base of
/// the next free name after it.
pub const NEW_LOOK_NAME: &str = "new-look";

/// The name of the change that makes a look.
pub fn look_made(name: &str) -> String {
    format!("make the look {name}")
}

/// What the message line says once `n` has made a look.
pub fn type_look_name(name: &str) -> String {
    format!("Made the look {name}. Type its name, then press [Enter].")
}

/// The question before `r` deletes the look `name`, which names the
/// terminals that draw it. Those terminals then draw the built-in look
/// `default`.
pub fn delete_question(name: &str, terminals: &[String]) -> String {
    match terminals {
        [] => format!("Delete the look {name}? No terminal uses it."),
        [one] => format!("Delete the look {name}? The terminal {one} then takes the default look."),
        many => {
            let names = many.join(", ");
            format!("Delete the look {name}? The terminals {names} then take the default look.")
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
    format!(
        "The look {name} is built into vtium, so it stays. [c] makes a look of your own from it."
    )
}

/// The name of the change that copies the look `from` into the look
/// `name`.
pub fn look_copied(from: &str, name: &str) -> String {
    format!("copy the look {from} into {name}")
}

/// What the message line says once `c` has copied the look `from` into
/// the look `name`.
pub fn type_copy_name(from: &str, name: &str) -> String {
    format!("Copied the look {from} into {name}. Type its name, then press [Enter].")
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
            "Deactivate {name}? vtium.conf names it, and looks that name no other draw without it."
        );
    }
    match named.as_slice() {
        [one] => format!("Deactivate {name}? The look {one} draws without it once saved."),
        many => {
            let names = many.join(", ");
            format!("Deactivate {name}? The looks {names} draw without it once saved.")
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
    format!("Font set {name} is removed at the next save. [r] again takes the mark back.")
}

/// What the message line says after `r` takes a font set's mark for
/// removal back.
pub fn removal_taken_back(name: &str) -> String {
    format!("Font set {name} stays: the mark for removal is taken back.")
}

/// What the message line says after `r` on a font set only the
/// configuration adds, which takes it back out.
pub fn new_set_taken_back(name: &str) -> String {
    format!("The new font set {name} is taken back out of the configuration.")
}

/// Why `r` cannot remove a font set that ships with vtium, on the message
/// line. F1 opens the refusal of `remove-frit`, which names the set's file.
pub fn cannot_remove_shipped_set(name: &str) -> String {
    format!("{name} ships with vtium, so it cannot be removed. [F1] says more.")
}

/// Why `r` cannot remove a font set that is neither installed nor added.
pub fn cannot_remove(name: &str) -> String {
    format!("No font set named {name} is installed or added, so there is nothing to remove.")
}

/// The form's title.
pub const FORM_TITLE: &str = "New font set";

/// The label of the form's row for the text font, its first.
pub const FIELD_TEXT: &str = "Text font";

/// The label of the form's row for where box drawing comes from.
pub const FIELD_BOX: &str = "Box drawing";

/// The label of the form's row for the fonts of other writing systems.
pub const FIELD_SCRIPTS: &str = "Scripts";

/// The label of the form's row for a font of symbols and icons.
pub const FIELD_SYMBOLS: &str = "Symbols and icons";

/// The label of the form's row for a color emoji font.
pub const FIELD_EMOJI: &str = "Emoji";

/// The label of the form's row for the font tried last.
pub const FIELD_FALLBACK: &str = "Fallback";

/// The label of the form's row for the font set's name, its last field.
pub const FIELD_NAME: &str = "Name";

/// The form's last row, which adds the font set.
pub const ADD: &str = "Add this font set";

/// The one line under the form.
pub const ROW_ORDER: &str =
    "vtium tries the fonts in row order; each one supplies what those above lack.";

/// A role that holds nothing.
pub const NONE_CHOSEN: &str = "none";

/// The first choice of a role's list, which leaves the role empty.
pub const LEAVE_EMPTY: &str = "None";

/// The last choice of a role's list, which lets the person type a font.
pub const OTHER: &str = "Other…";

/// A font built into vtium, beside its name in the text font's list.
pub const BUILT_IN: &str = "built in";

/// The note beside an active font in a role's list that the font helper
/// has not described yet, such as a file found by Read fonts again a
/// moment ago, so the list cannot yet say which roles it fits.
pub const WAITING: &str = "waiting for the font helper's description";

/// Where box drawing comes from while the font set has no
/// `glyph-source-box=` line, on the form's Box drawing row and in its
/// list.
pub const BOX_DEFAULT: &str = "vtium's own lines, unless the text font has them all";

/// Where box drawing comes from with `glyph-source-box=sprites`.
pub const BOX_OWN: &str = "vtium's own lines";

/// Where box drawing comes from with `glyph-source-box=font`.
pub const BOX_FONT: &str = "the text font's own lines";

/// Where box drawing comes from with `glyph-source-box=auto`.
pub const BOX_AUTO: &str = "the text font's own lines, and vtium's where the font lacks one";

/// The name row while the person has typed no name.
pub fn name_from(made: &str) -> String {
    if made.is_empty() {
        "made from the text font".to_owned()
    } else {
        format!("{made}, made from the text font")
    }
}

/// The text font's pick, with the bold and italic faces it brings, as
/// `Mono with bold, italic`.
pub fn with_styles(face: &str, styles: &[&str]) -> String {
    if styles.is_empty() {
        face.to_owned()
    } else {
        let styles = styles.join(", ");
        format!("{face} with {styles}")
    }
}

/// What the message line says while a font is typed after Other….
pub const TYPE_FONT: &str = "Type a family, such as JetBrains Mono, or a font set file's name for it, such as kbd:ter-v16n.";

/// What the message line says while the name is typed.
pub const TYPE_NAME: &str =
    "Type the font set's name: letters, digits, '.', '_', '+' or '-', up to 64 of them.";

/// The action bar's label for Enter on the name, which Enter lets the
/// person type.
pub const ENTER_ON_NAME: &str = "Type name";

/// Why the form cannot add the font set.
pub const NEEDS_TEXT: &str = "A font set needs a text font. [Enter] on Text font lists them.";

/// Why the form cannot add a font set whose typed name vtium does not
/// take.
pub const BAD_NAME: &str = "A font set's name has 1 to 64 letters, digits, '.', '_', '+' or '-', and is not a built-in font's.";

/// Why the form cannot add a font set over an installed one of the same
/// name whose file is not text.
pub fn replaces_binary(name: &str) -> String {
    format!("The installed {name}.vtfrit is not text, so a new font set cannot replace it.")
}

/// Why the form cannot add a font set its picks make that vtium does not
/// read.
pub fn does_not_read(why: &str) -> String {
    format!("This font set does not read: {why}")
}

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
pub const ABOUT_FONT_SETS: [&str; 11] = [
    "A font set names a font for each role, and vtium tries the roles in row order: each later font supplies the characters the fonts before it lack.",
    "",
    "Text font: the monospaced font most text draws in. Its bold and italic faces come with it where they are active.",
    "Box drawing: where the lines of boxes and tables come from.",
    "Scripts: fonts for writing systems the text font lacks, such as Arabic or Han. A font set can hold several.",
    "Symbols and icons: a Nerd Fonts or Powerline font for the icons that shell prompts draw.",
    "Emoji: a color emoji font.",
    "Fallback: any font, tried last for what the others lack.",
    "Name: the font set's name. Left empty, it is made from the text font.",
    "",
    "A role's list offers only the active fonts that can fill it. To use another font, activate it in the Fonts tab, or pick Other… and type its family. Add this font set puts the font set into the configuration as one change, and Save installs it.",
];

/// F1's heading over a choice's own facts.
pub const THIS_CHOICE: &str = "The highlighted choice:";

/// The name a new color scheme is offered before the person types one,
/// and the base of the next free name after it.
pub const NEW_SCHEME_NAME: &str = "new-scheme";

/// The name a copy of the scheme, the font set or the look `from` is
/// offered, and the base of the next free name after it.
pub fn copy_name(from: &str) -> String {
    format!("{from}-copy")
}

/// The comment on the first line of a scheme New or Copy writes.
pub fn made_from(name: &str, from: &str) -> String {
    format!("{name}: made by vtium-config from the colors of {from}")
}

/// What the message line says while a name is typed.
pub const TYPE_NEW_SCHEME: &str =
    "Type the new color scheme's name, then [Enter]. It starts with legacy's colors.";

/// What the message line says while the name of a copy is typed.
pub fn type_copy(from: &str) -> String {
    format!("Type a name for the copy of {from}, then press [Enter].")
}

/// What the message line says while a scheme's new name is typed.
pub fn type_rename(old: &str) -> String {
    format!("Type the new name of {old}, then press [Enter]. Looks that name it follow.")
}

/// What the message line says when Edit on a built-in or shipped scheme
/// makes a copy first.
pub fn edit_copies(from: &str, built_in: bool) -> String {
    let what = if built_in {
        "is built into vtium"
    } else {
        "ships with vtium"
    };
    format!("{from} {what}, so Edit makes a copy of your own. Type its name.")
}

/// Why a typed name cannot name a new scheme.
pub fn scheme_taken(name: &str) -> String {
    format!("A color scheme named {name} exists already. Type another name.")
}

/// Why a scheme cannot be copied.
pub fn cannot_copy(name: &str) -> String {
    format!("{name} does not read, so it cannot be copied ([Enter] says why).")
}

/// Why a built-in or shipped scheme cannot be renamed.
pub fn cannot_rename(name: &str, built_in: bool) -> String {
    if built_in {
        format!("{name} is built in, so it cannot be renamed. [c] makes your own copy.")
    } else {
        format!("{name} ships with vtium, so it cannot be renamed. [c] makes your own copy.")
    }
}

/// Why a scheme that is removed at the next save cannot be renamed.
pub fn cannot_rename_removed(name: &str) -> String {
    format!("{name} is removed at the next save, so it cannot be renamed. [r] keeps it.")
}

/// Why a built-in or shipped scheme cannot be removed.
pub fn cannot_remove_scheme(name: &str, built_in: bool) -> String {
    if built_in {
        format!("{name} is built into vtium, so it cannot be removed.")
    } else {
        format!("{name} ships with vtium, so it cannot be removed. [Space] deactivates it.")
    }
}

/// Why a scheme of the person's own whose file is not text cannot be
/// renamed.
pub fn not_text(name: &str) -> String {
    format!("{name}.palette is not text, so it cannot be renamed.")
}

/// The question before Remove takes the scheme `name` away, naming the
/// looks that use it: `None` among them is vtium.conf's top level.
pub fn remove_scheme_question(name: &str, users: &[Option<String>]) -> String {
    let looks: Vec<&str> = users.iter().filter_map(Option::as_deref).collect();
    let top = users.iter().any(Option::is_none);
    let head = format!("Remove the color scheme {name}?");
    match (top, looks.as_slice()) {
        (false, []) => format!("{head} No look uses it."),
        (false, [one]) => format!("{head} The look {one} then takes vtium.conf's."),
        (false, many) => {
            let names = many.join(", ");
            format!("{head} The looks {names} then take vtium.conf's.")
        }
        (true, []) => format!("{head} vtium.conf uses it, and then draws legacy."),
        (true, many) => {
            let names = many.join(", ");
            format!("{head} vtium.conf and {names} use it, and then draw legacy.")
        }
    }
}

/// The name of the change that makes a color scheme, which the message
/// line and Undo show.
pub fn scheme_made(name: &str) -> String {
    format!("make the color scheme {name}")
}

/// The name of the change that copies a color scheme.
pub fn scheme_copied(from: &str, name: &str) -> String {
    format!("copy the color scheme {from} as {name}")
}

/// The name of the change that renames a color scheme.
pub fn scheme_renamed(old: &str, new: &str) -> String {
    format!("color scheme {old} renamed {new}")
}

/// The name of the change that marks a color scheme for removal.
pub fn scheme_removed(name: &str) -> String {
    format!("remove the color scheme {name}")
}

/// The name of the change that takes a color scheme's mark for removal
/// back.
pub fn scheme_kept(name: &str) -> String {
    format!("keep the color scheme {name}")
}

/// What the message line says after Remove takes a mark back.
pub fn scheme_removal_taken_back(name: &str) -> String {
    format!("Color scheme {name} stays: the mark for removal is taken back.")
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
pub const FOLLOW_LABEL: &str = "Follows it";

/// The naming pane's one line of keys.
pub const NAMING_KEYS: &str = "[Enter] keeps it, as one change. [Esc] cancels.";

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
pub const NAME_ON_EDIT: &str = "The form keeps the font set's name. [F2] in the list renames it.";

/// What the message line says when the form on a font set of your own
/// closes on its last row with nothing changed, which writes nothing.
pub fn set_unchanged(name: &str) -> String {
    format!("Nothing changed in font set {name}, so nothing is written.")
}

/// The name of the change that writes an edited font set.
pub fn edited(name: &str) -> String {
    format!("edit the font set {name}")
}

/// The note beside a proportional font in the text font's list: its file,
/// and that its text looks uneven.
pub fn proportional_note(file: &str) -> String {
    format!("{file} · proportional")
}

/// How the form shows a layer of the font sets' directory that an edited
/// set names.
pub fn layer_shown(layer: &str) -> String {
    format!("the layer {layer}")
}

/// Why the font set `name` cannot be copied, edited or handed a font:
/// the document has no text of that name.
pub fn no_such_set(name: &str) -> String {
    format!("The font set {name} cannot be read here, so it cannot be changed.")
}

/// What the message line says when Edit, or a font added from the Fonts
/// tab, opens the form on a font set that ships with vtium, which the
/// form copies.
pub fn edit_copies_set(name: &str) -> String {
    format!(
        "{name} ships with vtium, so the form makes a copy of your own. [Enter] on its last row adds it."
    )
}

/// What the message line says when the Fonts tab hands the form a font
/// that the role's list does not offer.
pub const NOT_OFFERED: &str = "The form does not offer that font for this role: it is not active, or the font helper has not described it yet.";

/// What the message line says when the Fonts tab hands over a font for
/// another font set while the open font set form holds changes, which the
/// form keeps.
pub const FORM_HOLDS_CHANGES: &str =
    "The font set form holds changes. [Esc] drops them, then add the font again.";

/// Why a typed name cannot name a font set the configuration adds.
pub fn set_taken(name: &str) -> String {
    format!("A font set named {name} exists already. Type another name.")
}

/// Why a font set that the next save removes cannot be edited.
pub fn cannot_edit_removed_set(name: &str) -> String {
    format!("{name} is removed at the next save, so it cannot be edited. [r] keeps it.")
}

/// Why a font set that ships with vtium cannot be renamed.
pub fn cannot_rename_shipped_set(name: &str) -> String {
    format!("{name} ships with vtium, so it cannot be renamed. [c] makes your own copy.")
}

/// The name of the change that copies a font set.
pub fn set_copied(from: &str, name: &str) -> String {
    format!("copy the font set {from} as {name}")
}

/// The name of the change that renames a font set.
pub fn set_renamed(old: &str, new: &str) -> String {
    format!("rename the font set {old} to {new}")
}

/// The naming pane's label of the font set a copy is made from.
pub const SET_FROM_LABEL: &str = "Copies";

/// What the message line says when Edit or Rename is pressed on a look,
/// since they act on a font set.
pub const SET_KEYS_ON_LOOK: &str = "[e] and [F2] act on a font set. [Enter] edits a look.";
