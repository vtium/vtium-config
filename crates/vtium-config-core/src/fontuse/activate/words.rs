//! The words of Activate needed fonts wherever it shows: the change's name,
//! the message after it, the action bar's button and its full name in
//! the More menu, the Fonts list's first item and the
//! Problems list's warning line.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

/// "1 font" or "N fonts".
fn fonts(n: usize) -> String {
    match n {
        1 => "1 font".to_owned(),
        n => format!("{n} fonts"),
    }
}

/// The change's name, which Undo and the File menu show.
pub fn step(n: usize) -> String {
    format!("Activate needed fonts ({n})")
}

/// How the message starts after the action activated `n` fonts.
pub fn activated(n: usize) -> String {
    let fonts = fonts(n);
    format!("Activated {fonts} that the configuration uses.")
}

/// How the message ends when it says nothing more.
pub const UNDO: &str = "Press [Ctrl+Z] to undo.";

/// How the message starts when no font waits to be activated.
pub const NOTHING: &str = "Nothing to activate.";

/// The message when every font the configuration uses is active.
pub const ALL_ACTIVE: &str = "Every font that the configuration uses is active.";

/// What the message adds for `n` fonts turned off on purpose.
pub fn stays_off(n: usize) -> String {
    match n {
        1 => "1 font stays off on purpose.".to_owned(),
        n => format!("{n} fonts stay off on purpose."),
    }
}

/// What the message adds for `n` fonts it cannot activate, `more`
/// where it activated others.
pub fn cannot(n: usize, more: bool) -> String {
    if more {
        format!("Cannot activate: {n} more ([F1]).")
    } else {
        format!("Cannot activate: {n} ([F1]).")
    }
}

/// The line behind `[F1]` on the fonts in the person's home folder,
/// `fonts` by name, which the action cannot activate.
pub fn in_home(fonts: &str) -> String {
    let any = super::super::words::HOME_ANY;
    format!("In your home folder: {fonts}. {any}")
}

/// The message after the action activated `n` fonts, left `off`
/// turned off on purpose, and could not activate `cannot`.
pub fn both(n: usize, off: usize, cannot: usize) -> String {
    let lead = match n {
        0 => NOTHING.to_owned(),
        n => {
            let fonts = fonts(n);
            format!("Activated {fonts}.")
        }
    };
    let off = stays_off(off);
    let cannot = self::cannot(cannot, false);
    format!("{lead} {off} {cannot}")
}

/// The action bar's button, `[A] Activate needed (3)`, by its label,
/// shorter than the action's full name so the bar has room for the Fonts
/// tab's other buttons at 100 columns.
pub fn bar(n: usize) -> String {
    format!("Activate needed ({n})")
}

/// The button's full name, which the More menu shows when the bar has no
/// room for the button.
pub fn button(n: usize) -> String {
    format!("Activate needed fonts ({n})")
}

/// The Fonts list's first item.
pub fn item(n: usize) -> String {
    format!("Activate needed fonts ({n})")
}
