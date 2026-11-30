//! The words of Activate needed fonts wherever it shows: the change's name,
//! the message after it, the action bar's button and its full name in
//! the More menu, the Fonts list's first item, a look's mark and the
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
    format!("Activated {fonts} the configuration uses.")
}

/// How the message ends when it says nothing more.
pub const UNDO: &str = "[Ctrl+Z] undoes it.";

/// How the message starts when no font waits to be activated.
pub const NOTHING: &str = "Nothing to activate.";

/// The message when every font the configuration uses is active.
pub const ALL_ACTIVE: &str = "Every font the configuration uses is active.";

/// What the message adds for `n` fonts turned off on purpose.
pub fn stays_off(n: usize) -> String {
    match n {
        1 => "1 turned off on purpose stays off.".to_owned(),
        n => format!("{n} turned off on purpose stay off."),
    }
}

/// What the message adds for `n` fonts it cannot activate, `more`
/// where it activated others.
pub fn cannot(n: usize, more: bool) -> String {
    if more {
        format!("{n} more cannot be activated ([F1]).")
    } else {
        format!("{n} cannot be activated ([F1]).")
    }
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
    if off == 1 {
        format!("{lead} {off} stays off on purpose, and {cannot} cannot be activated ([F1]).")
    } else {
        format!("{lead} {off} stay off on purpose, and {cannot} cannot be activated ([F1]).")
    }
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

/// A look's mark beside its name, as in `My-Look · 2 fonts not
/// active`.
pub fn not_active(n: usize) -> String {
    let fonts = fonts(n);
    format!("{fonts} not active")
}

/// The Problems list's warning line.
pub fn problem(n: usize) -> String {
    match n {
        1 => "1 font the configuration uses is not active".to_owned(),
        n => format!("{n} fonts the configuration uses are not active"),
    }
}
