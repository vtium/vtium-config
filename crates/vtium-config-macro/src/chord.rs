//! The key a key step presses, judged by the bytes a terminal sends for
//! it. A macro may press any Ctrl or Alt chord, with each modifier on
//! either side. A terminal sends Ctrl and a letter as one control byte,
//! and four of those bytes belong to another key: Ctrl+I is the tab byte,
//! Ctrl+M the carriage return, Ctrl+H the backspace byte and Ctrl+[ ESC.
//! A step takes those chords as the key that shares the byte, so the
//! canonical text writes `Tab` for `Ctrl+I`.
//!
//! Only a `#` with no modifier is refused, because a line that starts
//! with `#` is a comment, so a key step of it would write a line that
//! reads back as one. A macro types it with `Type "#"`.
//!
//! The crate knows nothing of the TUI, so it refuses no chord for its
//! bytes. The player in vtium-config runs every key through the TUI's own
//! reader and refuses a key that the reader does not make from the bytes,
//! such as Alt+[, whose ESC [ opens a control sequence.
//!
//! References:
//! - ADR-1208 D2: a macro may press any Ctrl and Alt chord, and a
//!   modifier is the left-hand key unless the macro names the side.
//! - ADR-1208 D3: a key reaches the TUI as a terminal sends it, so
//!   Ctrl+I, Ctrl+M, Ctrl+H and Ctrl+[ arrive as Tab, Enter, Backspace and
//!   Escape, and the player refuses what the TUI's reader cannot make.

use crate::{Key, KeyPress, Mods};

/// Why a key step cannot press a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unpressable {
    /// `#` with no modifier, which a line of a macro reads as a comment. A
    /// macro types it with `Type "#"`.
    Hash,
}

impl Unpressable {
    /// The message for a key step written as `written`, which says how a
    /// macro types the key instead.
    pub fn message(self, _written: &str) -> String {
        match self {
            Unpressable::Hash => "Type # with Type \"#\".".to_owned(),
        }
    }
}

/// Ctrl with each character that a terminal sends as the byte of another
/// key, and that key: Ctrl+I is the tab byte, Ctrl+M the carriage return,
/// Ctrl+H the backspace byte, and Ctrl+[ ESC. A terminal sends Ctrl and a
/// letter the same way in either case.
const SAME_BYTE: [(char, Key); 7] = [
    ('I', Key::Tab),
    ('i', Key::Tab),
    ('M', Key::Enter),
    ('m', Key::Enter),
    ('H', Key::Backspace),
    ('h', Key::Backspace),
    ('[', Key::Escape),
];

/// The key a terminal sends for a chord, as the TUI would get it: the
/// chord itself, or the key that shares its byte. Ctrl on either side
/// sends the same byte, so `RCtrl+I` is Tab as `Ctrl+I` is.
pub(crate) fn as_sent(press: KeyPress) -> Result<KeyPress, Unpressable> {
    let Key::Char(c) = press.key else {
        return Ok(press);
    };
    let c = c.get();
    let ctrl_only = Mods {
        ctrl: true,
        ..Mods::NONE
    };
    if press.mods.on_the_left() == ctrl_only
        && let Some((_, key)) = SAME_BYTE.iter().find(|(k, _)| *k == c)
    {
        return Ok(KeyPress::plain(*key));
    }
    if press.mods.is_empty() && c == '#' {
        return Err(Unpressable::Hash);
    }
    Ok(press)
}
