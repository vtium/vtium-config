//! What the search row says on screen: the help on the pattern's syntax
//! at the row's right, where it has room.
//!
//! References:
//! - ADR-1403 D11, "Search, on ?": the row and its help.

/// The help on the pattern's syntax, which every search row shows where
/// it has room, before the fields a tab's search reads.
pub const SYNTAX: &str = "^start  $end  *anywhere · case ignored";
