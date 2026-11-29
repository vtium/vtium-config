//! A terminal with no screen that answers the TUI's questions as a vtium
//! console does, so vtium-config takes this terminal for a vtium console
//! and Use applies a look to it. It answers XTVERSION with vtium's name, the query
//! of OSC 50 with the font it shows, and DA1 as a VT220 with ANSI color;
//! it takes OSC 50's font switch as the font it then shows. Everything
//! else it hands to the headless port it wraps, as a macro's run with no
//! terminal plays.
//!
//! References:
//! - ADR-1201 D4, "Finding out what the terminal is": the questions the
//!   TUI asks at start, whose answers settle whether this terminal is a
//!   vtium console.

use std::io;
use std::time::Duration;

use vtium_config_tui::app::Size;
use vtium_config_tui::live::helper::Waker;
use vtium_config_tui::player::headless::Headless;
use vtium_config_tui::port::{Port, Wake};

/// XTVERSION's question.
const XTVERSION: &[u8] = b"\x1b[>q";
/// OSC 50's question of the font shown.
const FONT_QUERY: &[u8] = b"\x1b]50;?\x1b\\";
/// OSC 50's start, which a font switch follows.
const FONT_SET: &[u8] = b"\x1b]50;";
/// DA1's question.
const DA1: &[u8] = b"\x1b[c";
/// The string terminator that ends an OSC.
const ST: &[u8] = b"\x1b\\";

/// The headless port, answering as a vtium console that shows `font`.
pub struct VtiumConsole {
    inner: Headless,
    font: String,
    /// The answers not yet handed to the TUI.
    answers: Vec<u8>,
}

impl VtiumConsole {
    /// A console of `size` that shows `font` at start.
    pub fn new(size: Size, font: &str) -> VtiumConsole {
        VtiumConsole {
            inner: Headless::at(size),
            font: font.to_owned(),
            answers: Vec::new(),
        }
    }

    /// The font the console shows now.
    pub fn font(&self) -> &str {
        &self.font
    }

    /// Reads what the TUI wrote, answers each question the console knows,
    /// and takes each font switch.
    fn hear(&mut self, mut bytes: &[u8]) {
        while !bytes.is_empty() {
            if let Some(rest) = bytes.strip_prefix(XTVERSION) {
                let version = env!("CARGO_PKG_VERSION");
                self.answers
                    .extend_from_slice(format!("\x1bP>|vtium({version})\x1b\\").as_bytes());
                bytes = rest;
            } else if let Some(rest) = bytes.strip_prefix(FONT_QUERY) {
                self.answers
                    .extend_from_slice(format!("\x1b]50;{}\x1b\\", self.font).as_bytes());
                bytes = rest;
            } else if let Some(rest) = bytes.strip_prefix(FONT_SET)
                && let Some(end) = rest.windows(ST.len()).position(|w| w == ST)
            {
                let (name, after) = rest.split_at(end);
                self.font = String::from_utf8_lossy(name).into_owned();
                bytes = after.get(ST.len()..).unwrap_or_default();
            } else if let Some(rest) = bytes.strip_prefix(DA1) {
                self.answers.extend_from_slice(b"\x1b[?62;22c");
                bytes = rest;
            } else {
                bytes = bytes.get(1..).unwrap_or_default();
            }
        }
    }
}

impl Port for VtiumConsole {
    fn size(&mut self) -> Size {
        self.inner.size()
    }

    fn write(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.hear(bytes);
        self.inner.write(bytes)
    }

    fn arm(&mut self, after: Duration) {
        self.inner.arm(after);
    }

    fn wait(&mut self) -> io::Result<Vec<Wake>> {
        if !self.answers.is_empty() {
            return Ok(vec![Wake::Bytes(std::mem::take(&mut self.answers))]);
        }
        self.inner.wait()
    }

    fn pending(&mut self, within: Duration) -> io::Result<bool> {
        if !self.answers.is_empty() {
            return Ok(true);
        }
        self.inner.pending(within)
    }

    fn step_aside(&mut self, aside: &mut dyn FnMut() -> io::Result<()>) -> io::Result<()> {
        self.inner.step_aside(aside)
    }

    fn arm_step(&mut self, after: Duration) -> bool {
        self.inner.arm_step(after)
    }

    fn waker(&mut self) -> Option<Waker> {
        self.inner.waker()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_answers_as_a_vtium_console_and_takes_a_font_switch() {
        let mut c = VtiumConsole::new(Size::grid(100, 30), "cullet-mono");
        c.hear(b"\x1b[>q\x1b]50;?\x1b\\\x1b[c");
        let said = String::from_utf8_lossy(&c.answers).into_owned();
        assert!(said.starts_with("\x1bP>|vtium("), "{said:?}");
        assert!(said.contains("\x1b]50;cullet-mono\x1b\\"), "{said:?}");
        assert!(said.ends_with("\x1b[?62;22c"), "{said:?}");
        c.hear(b"x\x1b]50;unifont\x1b\\y");
        assert_eq!(c.font(), "unifont");
    }
}
