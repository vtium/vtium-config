//! The versions of the document: the installed file it started from, the
//! installed file as it is now, and the versions installed before. These
//! are the functions behind Save's screen for a file changed on disk,
//! File › Revert to saved, File › History and File › Show changes; the
//! shell's screens call them.
//!
//! - [`base`] tells whether the installed file changed on disk since the
//!   document's base, and finds a base's text in the installed history.
//! - [`merge`] is Update's three-way merge, with the places both sides
//!   changed for the person to settle one at a time.
//! - [`overwrite`], [`revert`] and [`history`] build Overwrite's, Revert
//!   to saved's and Use this snapshot's changes, and History's View
//!   changes.
//! - [`diff`] gives the hunks Show changes shows, with the words that
//!   changed inside a line.
//! - [`command`] holds the command line's forms: `vtium config update`,
//!   `install --overwrite` and `draft rename`.
//!
//! Every change built here is a [`crate::document::Change`], so it passes
//! the document's one change function and is one step of the undo
//! history, which keeps the base from before it.
//!
//! References:
//! - ADR-1403 D8, "When the installed file changed on disk": Update, Overwrite and Revert, and the command line's forms of them.
//! - ADR-1403 D11, "One flow for every change": Revert to saved and History.
//! - ADR-1403 D11, "Show changes and Edit as text": the diff.
//! - ADR-1403 D11, "Undo and redo": Update, Overwrite, Revert, Revert to saved and a version from History are one step each.

pub mod base;
pub mod command;
pub mod diff;
pub mod history;
pub mod merge;
pub mod overwrite;
pub mod revert;
pub mod words;
