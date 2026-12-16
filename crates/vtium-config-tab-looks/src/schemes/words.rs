//! What the color scheme editor says on screen: its title, the names of
//! the colors it sets, the choices of a color's list box, the line under
//! the colors, the message line while a color is typed, and the names of
//! the changes Undo names. Each string follows the rules for strings on
//! screen: the topic first, the reader's words, one line where a
//! paragraph was, and every key to press in brackets.
//!
//! References:
//! - crates/AGENTS.md, "Strings on screen", rules 1 to 9.
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// The editor's title, over the colors of the scheme `name`.
pub fn title(name: &str) -> String {
    format!("Color scheme {name} › Edit")
}

/// The heading over the sixteen colors.
pub const SIXTEEN: &str = "The 16 colors";

/// The name of each of the sixteen colors, by its number, as programs
/// ask for it with the SGR codes 30 to 37 and 90 to 97. Code and tests
/// reach a name through [`name`].
const NAMES: [&str; 16] = [
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "white",
    "bright black",
    "bright red",
    "bright green",
    "bright yellow",
    "bright blue",
    "bright magenta",
    "bright cyan",
    "bright white",
];

/// The name of the color numbered `n`, `color N` past the sixteen.
pub fn name(n: u8) -> String {
    NAMES
        .get(usize::from(n))
        .map_or_else(|| format!("color {n}"), |s| (*s).to_owned())
}

/// The label of the scheme's foreground color, past the sixteen.
pub const FOREGROUND: &str = "Foreground";

/// The label of the scheme's background color.
pub const BACKGROUND: &str = "Background";

/// The label of the scheme's cursor color.
pub const CURSOR: &str = "Cursor";

/// The label of the scheme's selection color.
pub const SELECTION: &str = "Selection";

/// The value of a cursor or selection color that the scheme leaves
/// unset, beside its label.
pub const NOT_SET: &str = "not set";

/// The line under the colors while the cursor color is unset, which says
/// what the console draws instead.
pub const CURSOR_NOT_SET: &str =
    "No cursor color is set. The cursor inverts the colors of the character under the cursor.";

/// The line under the colors while the selection color is unset.
pub const SELECTION_NOT_SET: &str =
    "No selection color is set. Selected text shows in inverse colors.";

/// The first choice of a color's list box, which lets the person type
/// the color.
pub const TYPE_CHOICE: &str = "Type a color as #rrggbb…";

/// The last choice of the cursor's and the selection's list box, which
/// leaves the color unset.
pub const UNSET_CHOICE: &str = "Not set: shown inverted";

/// A choice of the list box that copies the scheme's color numbered `n`,
/// whose value is `hex`.
pub fn named_choice(n: u8, hex: &str) -> String {
    let name = name(n);
    format!("{n:>2} {name:<14} {hex}")
}

/// What the message line says while a color is typed.
pub fn type_color(what: &str) -> String {
    format!("Type the {what} color as # and six hex digits, then press [Enter].")
}

/// Why a typed color is refused, while it stays typed.
pub fn not_a_color(typed: &str) -> String {
    format!("{typed:?} is not a color. Type # and six hex digits, as #1e90ff.")
}

/// What a color is called in the names of changes and on the message
/// line: `red` for color 1, `foreground`, `cursor`, `selection`.
pub fn what(label: &str) -> String {
    label.to_lowercase()
}

/// The name of the change that sets the scheme `scheme`'s color `what`
/// to `hex`.
pub fn color_set(scheme: &str, what: &str, hex: &str) -> String {
    format!("set {scheme}'s {what} color to {hex}")
}

/// The name of the change that leaves the scheme `scheme`'s color `what`
/// unset.
pub fn color_unset(scheme: &str, what: &str) -> String {
    format!("unset {scheme}'s {what} color")
}

/// The first line of a scheme that the editor writes where its text has
/// no comment at its head.
pub fn edited_comment(scheme: &str) -> String {
    format!("{scheme}: a color scheme edited with vtium-config")
}

/// Why the editor does not open on a scheme the document removes.
pub fn cannot_edit_removed(name: &str) -> String {
    format!("You cannot edit {name}: Save removes the scheme. [r] cancels the removal.")
}

/// The editor's line once its scheme is gone, as after an undo.
pub fn scheme_gone(name: &str) -> String {
    format!("The color scheme {name} is no longer in the configuration. Press [Esc] to go back.")
}
