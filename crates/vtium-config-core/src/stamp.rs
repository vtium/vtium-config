//! Stamps: a number that is new each time a value changes, so a reader
//! that keeps what it worked out from the value knows when to work it out
//! again by comparing two numbers, without comparing the values.
//!
//! The counter is one for the whole program, so two values never share a
//! stamp, even where one replaces the other, as a new list of fonts found
//! replaces the old one. A stamp prints without its number, so two values
//! built the same way print the same, as the fixtures' tests compare
//! them.
//!
//! References:
//! - ADR-1206 D2, its note of 2026-11-28: one step of update recomputes the font states whenever what they judge from changes.

use std::sync::atomic::{AtomicU64, Ordering};

/// The last stamp handed out.
static LAST: AtomicU64 = AtomicU64::new(0);

/// One stamp: equal only to itself and its copies.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Stamp(u64);

/// A stamp prints as its name alone.
impl std::fmt::Debug for Stamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Stamp")
    }
}

/// A stamp no value has had before in this program.
pub fn next() -> Stamp {
    Stamp(LAST.fetch_add(1, Ordering::Relaxed).wrapping_add(1))
}
