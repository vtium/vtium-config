//! The type a problem's fix is, which the shared state names. This crate
//! sits below the crate that keeps the fixes table, so
//! [`crate::tab::Tab`] cannot name a fix's type itself: the shared state
//! implements [`Fixes`] once, and every tab's [`crate::tab::Tab::fix`]
//! returns that type.
//!
//! References:
//! - ADR-1206 D9: the trait names the shared state's types through its
//!   type parameters, and its methods have defaults.
//! - ADR-1403 D11, "Problems and their fixes": a screen that shows a
//!   problem offers `[f] Fix`, which plays the problem's fix from the
//!   fixes table.

/// The rows of `[f] Fix` on the screens of a tab that can show a problem:
/// a look's card, a font set's detail and a setting's row. The action bar
/// offers them only while [`crate::tab::Tab::fix`] answers a fix.
pub const FIX_ROWS: [&str; 3] = [
    "f.layer.look",
    "f.layer.font-set",
    "f.layer.settings-section",
];

/// The shared state's type for a problem's fix.
pub trait Fixes {
    /// A problem's fix, such as a row of the fixes table and the look it
    /// names.
    type Fix;
}
