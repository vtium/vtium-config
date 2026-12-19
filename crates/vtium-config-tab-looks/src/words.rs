//! What the Looks tab says on screen. Each string follows the rules for
//! strings on screen: the topic first, the reader's words, one line where
//! a paragraph was, and every key to press in brackets.
//!
//! The words of the tab's forms and questions are in `forms/words.rs`,
//! and those of the color scheme editor in `schemes/words.rs`.
//!
//! References:
//! - crates/AGENTS.md, "Strings on screen", rules 1 to 9.
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - ADR-1403 D11, "One set of marks for a font": the marks' words.

use crate::list::Group;

/// The tab's name on the top row.
pub const LOOKS: &str = "Looks";

/// A group's heading in the list.
pub fn group(g: Group) -> &'static str {
    match g {
        Group::Looks => "Looks",
        Group::Section => PARTS,
        Group::FontSets => "Font sets",
        Group::Schemes => "Color schemes",
        Group::Pointers => "Pointer themes",
    }
}

/// `[u]` on an item of the list that is not a look: Use acts on a look,
/// and a font set reaches the console only through a look.
pub const USE_A_LOOK: &str =
    "Use acts only on a look. Highlight a look under Looks, then press [u].";

/// `[n]`'s label on the bar while a look is highlighted in the list.
pub const NEW_LOOK: &str = "New look";

/// `[n]`'s label on the bar while a font set is highlighted in the list.
pub const NEW_FONT_SET: &str = "New font set";

/// The pointer theme of vtium's own pictures.
pub const POINTER_OWN: &str = "vtium's own pictures";

/// A font set the document removes, which Save removes.
pub const REMOVED_AT_SAVE: &str = "removed at the next save";

/// A font set or a color scheme only the document adds.
pub const NEW_NOT_SAVED: &str = "new, not saved";

/// A color scheme of the person's own whose colors the document changes.
pub const CHANGED_NOT_SAVED: &str = "changed, not saved";

/// The label of the card's line that names the look.
pub const LINE_NAME: &str = "Name";

/// The label of the card's line that picks the look's font set.
pub const LINE_FONT_SET: &str = "Font set";

/// The label of the card's line that names the look's font, and opens
/// the font picker.
pub const LINE_FONT: &str = "Text font";

/// The card's line that opens the font set, the pointer theme, the
/// smallest cell and the fonts by role, and closes them again.
pub const MORE_DETAILS: &str = "More details";

/// The mark before More details while the lines after it are closed.
pub const CLOSED_MARK: &str = "▸";

/// The mark before More details, and before the closed section of the
/// list, while the lines after it are open.
pub const OPEN_MARK: &str = "▾";

/// The closed section at the end of the list, which holds the font sets,
/// the color schemes and the pointer themes, the parts a look is made of.
pub const PARTS: &str = "Font sets and pointer themes";

/// The mark beside the look that this console draws, in the list.
pub const THIS_CONSOLE: &str = "this console";

/// A look's size and font, under its name in the list, as `16 pt mono`.
/// The size comes first, so the line never begins with a font's name,
/// which a font set's row may also have.
pub fn size_and_font(points: u32, font: &str) -> String {
    match points {
        0 => format!("automatic size, {font}"),
        n => format!("{n} pt {font}"),
    }
}

/// The font picker's title, over its search line.
pub fn picker_title(look: &str) -> String {
    format!("Choose a font set for {look}")
}

/// The current look shares its set with other looks.
pub const COPY_SHARED: &str =
    "Other looks use this set. Keeping the changes makes a copy for this look.";

/// A look can use a built-in font with no editable font set.
pub const CHOOSE_SET: &str = "Choose a font set to edit its roles.";

/// The label of the font picker's search line, before the name typed.
pub const PICKER_SEARCH: &str = "Name";

/// The font picker can show more matches as the font helper answers.
pub const READING_FONTS: &str = "Reading fonts…";

/// Where to find fonts the look cannot use yet.
pub const NO_READY_FONT: &str = "No match. Activate a font in Fonts.";

/// The visibility switch in the font picker and the role lists.
pub fn visibility(show_all: bool) -> &'static str {
    if show_all {
        "[Ctrl+A] Exclude hidden"
    } else {
        "[Ctrl+A] Show all"
    }
}

/// No visible family matches while some active fonts are hidden.
pub const NO_VISIBLE_FONT: &str = "No visible match.";

/// The keys of the font picker, beside its list.
pub const PICKER_KEYS: &str = "Type a name to search. [Enter] selects a matching set. To change one role, press [Esc] then [e].";

/// The title of the box beside the font picker's list, over the sample
/// of the highlighted font where this terminal shows pictures.
pub const FONT_PICTURE_TITLE: &str = "drawn with this font";

/// What the section's line is, in Find's list.
pub const KIND_SECTION: &str = "section";

/// The hint at the end of the line Used by on a look's card, where the
/// console draws another look: Enter on the line makes this look the
/// console's look in the draft, and Save installs it.
pub const MAKE_CONSOLE_S: &str = "[Enter] Make it the console's look";

/// The hint at the end of the line Used by on a look's card, where vtium
/// can draw the look's trial: Use tries the look on the console now.
pub const TRY_NOW: &str = "[u] Try it now";

/// The hint at the end of the line Used by on a look's card, in a
/// terminal that is no vtium console: only vtium's console draws a
/// trial.
pub const TRY_NEEDS_CONSOLE: &str = "Trying a look needs vtium's console.";

/// What the message line says once Enter on the line Used by made the
/// look `look` the look of the console's display group `head`, in the
/// draft: Save installs it.
pub fn made_console_s(look: &str, head: &str) -> String {
    let changed = vtium_config_core::using::words::changed(look, head);
    format!("{changed} [Ctrl+S] Save installs it.")
}

/// What the message line says on Enter on the line Used by of the look
/// `look`, which the console's display group already draws.
pub fn console_s_already(look: &str) -> String {
    format!("The console's display group already uses {look}.")
}

/// What the message line says on Enter on the line Used by where the
/// configuration has several display groups and none is known to be the
/// console's.
pub const NO_CONSOLE_GROUP: &str = "vtium-config cannot tell which display group is the console's. Give the look to one on the Flow tab's card.";

/// The label of the card's line that picks the look's font size.
pub const LINE_SIZE: &str = "Size";

/// The label of the card's line that picks the look's color scheme.
pub const LINE_PALETTE: &str = "Color scheme";

/// The label of the card's line that picks the look's vtlook, the file
/// that lists the effects the look draws with.
pub const LINE_VTLOOK: &str = "Effects";

/// The label of the card's line that picks the look's pointer theme.
pub const LINE_POINTER: &str = "Pointer theme";

/// The label of the card's line that sets the smallest character cell the
/// look's font may draw in, its `min-cell`.
pub const LINE_MIN_CELL: &str = "Smallest cell";

/// The label of the card's line that says whether the look's fonts are
/// active.
pub const LINE_FONTS: &str = "Fonts";

/// The mark at the right of the highlighted line that Left and Right step.
pub const STEPS: &str = "◂ ▸";

/// The line under the card about when a size applies: at the console, a
/// Save reloads the running consoles, which take a new size at once.
pub const SIZE_APPLIES: &str = "Save gives the consoles a new size at once.";

/// The line under the card about when a size applies away from the
/// console, as over ssh: Save installs with no trial and leaves the
/// running sessions as they are, so each VT takes a new size at its next
/// login.
pub const SIZE_NEXT_LOGIN: &str = "The next login on each VT takes a new size.";

/// The heading of a look's fonts.
pub const FONTS_BY_ROLE: &str = "Fonts by role";

/// A source's job, independent of its file name and layer name.
pub fn role(place: vtium_config_core::fontset::roles::Place) -> &'static str {
    use vtium_config_core::fontset::{
        SetRole,
        roles::{Place, Style},
    };
    match place {
        // The detail column is fourteen cells wide.
        Place::Role(SetRole::Symbols) => "Symbols",
        Place::Role(role) => vtium_config_core::fontset::words::role_name(role),
        Place::Styled(Style::Bold) => "Bold",
        Place::Styled(Style::Italic) => "Italic",
        Place::Styled(Style::BoldItalic) => "Bold italic",
        Place::Extra => "Additional",
    }
}

/// How a font set names a font, as a row shows it: a family by its name
/// and a file by its path, with the kind before the colon left out.
pub fn named(spelling: &str) -> String {
    let rest = spelling.split_once(':').map_or(spelling, |(_, r)| r);
    vtium_config_widgets::canvas::printable(rest.trim())
}

/// Every font is active.
pub const ALL_ACTIVE: &str = "● all active";

/// How many of a look's fonts are not active, beside the card.
pub fn fonts_not_active(n: usize) -> String {
    match n {
        1 => "1 font not active".to_owned(),
        n => format!("{n} fonts not active"),
    }
}

/// How many of a look's or a font set's fonts are not on this machine at
/// all, beside its name in the list and on the card.
pub fn fonts_missing(n: usize) -> String {
    match n {
        1 => "1 font missing".to_owned(),
        n => format!("{n} fonts missing"),
    }
}

/// How many of a look's fonts are missing and how many more are not
/// active, beside its name in the list and on the card.
pub fn missing_and_not_active(missing: usize, rest: usize) -> String {
    let missing = fonts_missing(missing);
    format!("{missing}, {rest} not active")
}

/// The card's line that offers Activate.
pub fn activate_line(n: usize) -> String {
    let not_active = fonts_not_active(n);
    format!("{not_active} · [A] Activate")
}

/// Under the card beside the list, where Enter shows which fonts.
pub const ENTER_FOR_WHICH: &str = "[Enter] says which and why";

/// Beside a font that is missing or fails the trust rule.
pub const SAYS_WHY: &str = "[Enter] Details";

/// Beside a font that Activate activates.
pub const ACTIVATES_IT: &str = "[A] activates the font";

/// The card's line where its font set names no font file.
pub const NO_FONT_FILES: &str = "This font set lists no font files that vtium-config can check.";

/// The card's line for a font built into vtium.
pub fn built_in_text(name: &str) -> String {
    let role =
        vtium_config_core::fontset::words::role_name(vtium_config_core::fontset::SetRole::Text);
    format!("{role}  vtium's built-in font {name}  ● always active")
}

/// The title of what a look still misses.
pub fn misses_title(look: &str) -> String {
    format!("{look} › What the look still misses")
}

/// One line of what a look misses.
pub fn miss(role: &str, font: &str, why: &str) -> String {
    format!("{role}: {font} {why}")
}

/// Why a font that is installed and trusted is not active.
pub const MISS_NOT_ACTIVE: &str = "is installed but ○ not active. [A] activates the font.";

/// Why a font turned off on purpose stays off.
pub const MISS_TURNED_OFF: &str = "is ○ turned off on purpose. Activate leaves the font off. [Space] on the Fonts tab turns the font on.";

/// Why a font that is not installed is missing.
pub const MISS_NOT_INSTALLED: &str = "is ✗ missing: the font is not installed.";

/// Why a font that fails the trust rule is never activated.
pub fn miss_trust(check: &str) -> String {
    format!(
        "is ○ not active and fails the trust rule. vtium never activates a font that fails the trust rule. {check}"
    )
}

/// A look that misses no font.
pub const MISSES_NOTHING: &str = "Every font of this look is active.";

/// What `[A]` does on the screen of what a look misses.
pub fn activate_hint(n: usize) -> String {
    match n {
        1 => "[A] activates the 1 font that vtium-config can activate.".to_owned(),
        n => format!("[A] activates the {n} fonts that vtium-config can activate."),
    }
}

/// A size in points.
pub fn points(n: u32) -> String {
    format!("{n} pt")
}

/// A size in the size list of a look's card, with the character cell a
/// bitmap font draws at that size beside it, and the grid that cell gives
/// on the first display, where one is connected. `size` comes padded, so
/// the cells of every size stand in one column.
pub fn size_with_cell(size: &str, cell: (u32, u32), grid: Option<(u32, u32)>) -> String {
    let (w, h) = cell;
    match grid {
        Some((cols, rows)) => {
            format!("{size}  {w}×{h} px character cells, {cols}×{rows} characters")
        }
        None => format!("{size}  {w}×{h} px character cells"),
    }
}

/// A size in the size list of a look's card whose character cell is
/// smaller than the look's smallest cell, its `min-cell` (`min`), so
/// vtium draws the look's text at that size in the next font of the
/// look's chain, and the grid is that font's. `size` comes padded, as in
/// [`size_with_cell`].
pub fn size_under_min_cell(size: &str, cell: (u32, u32), min: (u32, u32)) -> String {
    let ((w, h), (min_w, min_h)) = (cell, min);
    format!(
        "{size}  {w}×{h} px character cells, smaller than the smallest cell {min_w}×{min_h}, so another font draws this size"
    )
}

/// A size of 0, which vtium picks for each display.
pub const AUTOMATIC: &str = "automatic";

/// A value vtium.conf leaves unset.
pub const NONE: &str = "none";

/// The choice, and the line, that leave the look's key to the value
/// `value` that vtium.conf gives every look.
pub fn from_conf(value: &str) -> String {
    format!("same as every look: {value}")
}

/// A value the look sets that the usual choices lack.
pub fn own_choice(value: &str) -> String {
    format!("{value}, the look's own")
}

/// A font built into vtium, as a choice.
pub fn built_in_font(name: &str) -> String {
    format!("{name}, built in")
}

/// The built-in vtlook.
pub const NO_FILTER: &str = "No filter";

/// A vtlook that does not read, as a choice.
pub fn does_not_read(name: &str) -> String {
    format!("{name}, does not read")
}

pub use vtium_config_core::look::words::change_name;

/// The name of the change that renames a look.
pub fn renamed(old: &str, new: &str) -> String {
    format!("look {old} renamed {new}")
}

/// The card's title line when its look is gone, as after an undo.
pub fn look_gone(name: &str) -> String {
    format!("The look {name} is no longer in the configuration. Press [Esc] to go back.")
}

/// The display groups that draw a look, after the label Used by on the
/// look's card and beside the list.
pub fn display_groups(groups: &[String]) -> String {
    match groups {
        [] => "no display group".to_owned(),
        many => many.join(", "),
    }
}

/// What uses a font set, in its detail and in Find's list: `top` says
/// whether vtium.conf's top-level settings name it, and `looks` are the
/// looks that draw it.
pub fn used_by(top: bool, looks: &[String]) -> String {
    match (top, looks) {
        (false, []) => "used by no look".to_owned(),
        (false, many) => {
            let names = many.join(", ");
            format!("used by {names}")
        }
        (true, []) => "used by vtium.conf's top-level settings".to_owned(),
        (true, many) => {
            let names = many.join(", ");
            format!("used by vtium.conf's top-level settings and {names}")
        }
    }
}

/// The looks that use a resource, after its label.
pub fn looks(looks: &[String]) -> String {
    match looks {
        [] => "no look".to_owned(),
        many => many.join(", "),
    }
}

/// A user of a resource: a look by its name, or vtium.conf's top level.
pub fn user(look: Option<&str>) -> String {
    look.map_or_else(|| "vtium.conf".to_owned(), str::to_owned)
}

/// The preview's title under the card where this terminal shows no
/// pictures: in a vtium console, over the console's own text in its
/// current font.
pub const SAMPLE_TITLE: &str = "drawn in the console's current font";

/// The preview's title under a look's card while it holds the picture of
/// the sample drawn with the look.
pub const LOOK_PICTURE_TITLE: &str = "drawn with this look";

/// The current page and the next one on a look or font set.
pub fn page_title(article: vtium_config_core::preview::Article, drawn: &str) -> String {
    use vtium_config_core::preview::Article;
    match article {
        Article::Standard | Article::Matched { .. } => format!("1/4  {drawn}  [s] Styles"),
        Article::Styles => "2/4  Text styles and controls  [s] Symbols".to_owned(),
        Article::Symbols => "3/4  Symbols  [s] Writing systems".to_owned(),
        Article::Scripts => "4/4  Writing systems  [s] Shell".to_owned(),
    }
}

/// The preview's title under a font set's facts while it holds the
/// picture of the sample drawn with the font set.
pub const SET_PICTURE_TITLE: &str = "drawn with this font set";

/// The preview's title under the card while it holds a picture of the
/// console, which the shell draws there.
pub const PICTURE_TITLE: &str = "picture of the console";

/// The title of a pointer theme's box of its pointers, drawn at `size`
/// pixels.
pub fn pointers_title(size: u32) -> String {
    format!("pointer sample · {size} px on the console")
}

/// Each shape a pointer theme's box names where this terminal shows no
/// pictures, after the shape's word: where the console shows it.
pub const POINTER_SHAPES: [&str; 5] = [
    "the usual pointer",
    "over text that you can select",
    "over a link or a button",
    "while a program is busy",
    "over an edge that you can drag sideways",
];

/// The title of a color scheme's box of colors.
pub fn colors_title(title: &str) -> String {
    let name = title.trim_start_matches("Color scheme ");
    format!("{name}'s colors")
}

/// A scheme's foreground and background.
pub fn fg_bg(fg: &str, bg: &str) -> String {
    format!("foreground {fg}, background {bg}")
}

/// The heading of a scheme's colors.
pub const COLORS_HEADING: &str = "16 colors, then foreground and background";

/// The mark of a resource built into vtium, which is always active.
pub const ALWAYS_ACTIVE: &str = "● always active";

/// After a resource's mark, for a resource that passes the trust rule.
pub const TRUSTED: &str = " · trusted";

/// The label of a detail's file.
pub const FILE: &str = "File";

/// The label of a detail's folder.
pub const FOLDER: &str = "Folder";

/// The label of a detail's state: active or not, and why.
pub const STATE: &str = "State";

/// The label of whether a detail's resource passes the trust rule.
pub const TRUST: &str = "Trust";

/// The label of the looks that use a detail's resource.
pub const USED_BY: &str = "Used by";

/// A scheme built into vtium, after its label; and the mark beside a
/// look built into vtium in the list, while no section adjusts it.
pub const BUILT_IN: &str = "built in";

/// The mark beside a look built into vtium in the list, while a
/// `[look NAME]` section of the configuration sets keys on top of it.
pub const BUILT_IN_ADJUSTED: &str = "built in, adjusted";

/// The CJK layers `layers`, in their order, as the words of the
/// partial-stack mark and note list them: `a`, `a and b`, or `a, b, and c`.
fn listed(layers: &[String]) -> String {
    match layers {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a} and {b}"),
        [rest @ .., last] => format!("{rest}, and {last}", rest = rest.join(", ")),
    }
}

/// The mark beside a look in the list whose font set names the CJK
/// layers `layers` with no `unifont` layer after them.
pub fn partial_mark(layers: &[String]) -> String {
    let layers = listed(layers);
    format!("{layers} without unifont")
}

/// What F1 on a look says of its font set, whose CJK layers `layers`, in
/// its order, have no `unifont` layer after them: what the look then
/// draws, and that adding `unifont` after the last of them completes it,
/// in the words of `vtium check-config`'s note.
pub fn partial_stack(layers: &[String]) -> String {
    let named = listed(layers);
    let last = layers.last().map(String::as_str).unwrap_or_default();
    let layer = match layers {
        [_] => "layer",
        _ => "layers",
    };
    format!(
        "The font set names the {layer} {named} and no unifont layer after {last}. Han, kana and Hangul then draw as hollow boxes where {named} cannot draw them. Add the layer unifont after {last} to complete the font set. vtium still installs and draws the look."
    )
}

/// A built-in look's font set line where no section names a font: the
/// fonts vtium compiles in for it, `fonts`, in the order it tries them.
pub fn chain_shown(fonts: &str) -> String {
    format!("{fonts}, built in")
}

/// What goes between two fonts of a built-in look's chain on its font
/// set line.
pub const CHAIN_THEN: &str = ", then ";

/// A built-in look's smallest cell line where no section sets one: the
/// cell, `cell`, that vtium compiles in for its first font.
pub fn cell_built_in(cell: &str) -> String {
    format!("{cell}, built in")
}

/// The smallest cell line's value, and its first choice, where the look
/// states none: every character cell is large enough.
pub const CELL_ANY: &str = "any";

/// What the message line says while the smallest cell is typed.
pub const TYPE_CELL: &str = "Type any, or the smallest character cell as WIDTHxHEIGHT in pixels, such as 8x16, then press [Enter].";

/// Why a typed smallest cell is refused, while it stays typed.
pub fn not_a_cell(typed: &str) -> String {
    format!(
        "{typed:?} is not a character cell. Type any, or a width and a height in pixels, such as 8x16."
    )
}

/// Enter on a built-in look's name, which stays as it is.
pub fn cannot_rename_built_in(name: &str) -> String {
    format!("You cannot rename {name}, which is built into vtium. [c] copies it.")
}

/// Why the look `own` cannot take the name `name`, which another look
/// has.
pub fn another_look_has(name: &str, own: &str) -> String {
    format!("Another look is named {name}. Type another name, or press [Esc] to keep {own}.")
}

pub use vtium_config_core::look::words::name_is_built_in;

/// A pointer theme's folder, activated with every file in it.
pub const WHOLE_FOLDER: &str =
    "          each file in the folder is active while the folder is active";

/// A resource that fails the trust rule.
pub const FAILS_COUNTS_MISSING: &str = "vtium treats a theme that fails the trust rule as missing.";

/// The title of a font set's detail.
pub fn font_set_title(name: &str) -> String {
    format!("Font set {name}")
}

/// The title of a color scheme's detail, which `colors_title` reads the
/// scheme's name back from.
pub fn scheme_title(name: &str) -> String {
    format!("Color scheme {name}")
}

/// The title of a pointer theme's detail.
pub fn pointer_title(name: &str) -> String {
    format!("Pointer theme {name}")
}

/// A font set the console reads.
pub const READS: &str = "The console reads this font set without errors.";

/// Why a font set or a scheme does not read.
pub fn does_not_read_why(why: &str) -> String {
    format!("Not readable: {why}")
}

/// A font set that the document neither has nor adds.
pub const NO_SUCH_SET: &str = "No font set with this name is installed or added to the draft.";

/// A font set no look uses, whose fonts the walk did not reach.
pub const NOT_CHECKED: &str =
    "  vtium-config does not check these fonts. No look uses this font set.";

/// The heading of what a font set still misses.
pub const STILL_MISSES: &str = "What the font set still misses";

/// Space on a built-in scheme.
pub fn always_active(name: &str) -> String {
    format!("{name} is built in and always active.")
}

/// Space on a resource vtium cannot use.
pub fn cannot_activate(name: &str) -> String {
    format!("You cannot activate {name}: the file fails the trust rule ([F1]).")
}

/// The name of the change Space makes when it activates a resource,
/// which the message line and Undo show.
pub fn activated(name: &str) -> String {
    format!("activate {name}")
}

/// The name of the change Space makes when it deactivates a resource,
/// and of the one a removal's question makes.
pub fn deactivated(name: &str) -> String {
    format!("deactivate {name}")
}

/// What Find says a look is.
pub const KIND_LOOK: &str = "look";

/// What Find says a font set is.
pub const KIND_FONT_SET: &str = "font set";

/// What Find says a color scheme is.
pub const KIND_SCHEME: &str = "color scheme";

/// What Find says a pointer theme is.
pub const KIND_POINTER: &str = "pointer theme";

/// The list's right when the filter matches nothing.
pub fn no_match(entry: &str) -> String {
    format!("Nothing matches {entry}.")
}

/// F1's heading of a line's choices.
pub const ITS_CHOICES: &str = "Choices:";

/// `w`'s question, before it lets programs resize the grid. It names the
/// switch by the Settings tab's title for its group, Fonts and text ›
/// Text area size set by programs, and by its key.
pub const WINDOW_OPS_QUESTION: &str = "Turn on Text area size set by programs? The switch sets allow-window-ops = on. A program can then set the rows and columns of the console. The font size changes to match.";

/// What `w` says on the message line where the document already lets
/// programs resize the grid.
pub const WINDOW_OPS_ON: &str =
    "Text area size set by programs is already on: allow-window-ops = on.";

/// The name of the change `w`'s yes makes.
pub const WINDOW_OPS_STEP: &str = "allow-window-ops = on";
