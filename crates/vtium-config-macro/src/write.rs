//! The canonical text of a macro: one line for each step, each followed by
//! a newline. The parser reads this text back into the same macro.
//!
//! The canonical line drops the spaces around a step's words, writes one
//! space between them, writes the modifiers in the order Ctrl, Alt,
//! Shift, with `R` before a right-hand one and nothing before a left-hand
//! one, writes `Escape` for `Esc` and no count of 1, writes a pause in
//! seconds when it is whole seconds, and puts a text in double quotes
//! unless it holds one, then in single quotes unless it holds one, and
//! otherwise in backticks.

use std::fmt;

use crate::{Expectation, Key, KeyPress, KeyStep, Macro, QUOTES, Side, Step};

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Key::Char(c) = self {
            return write!(f, "{}", c.get());
        }
        let name = Key::NAMED
            .iter()
            .find(|(_, k)| k == self)
            .map_or("", |(name, _)| name);
        f.write_str(name)
    }
}

impl fmt::Display for KeyPress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mods = self.mods;
        for (side, name) in [
            (mods.ctrl_side(), "Ctrl"),
            (mods.alt_side(), "Alt"),
            (mods.shift_side(), "Shift"),
        ] {
            match side {
                None => {}
                Some(Side::Left) => write!(f, "{name}+")?,
                Some(Side::Right) => write!(f, "R{name}+")?,
            }
        }
        write!(f, "{}", self.key)
    }
}

impl fmt::Display for KeyStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.press())?;
        match self.count().get() {
            1 => Ok(()),
            n => write!(f, " {n}"),
        }
    }
}

/// A text between the first kind of quote it does not hold. A text or a
/// label never holds all three kinds.
fn quoted(f: &mut fmt::Formatter<'_>, s: &str) -> fmt::Result {
    let q = QUOTES.into_iter().find(|&q| !s.contains(q)).unwrap_or('"');
    write!(f, "{q}{s}{q}")
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Step::Key(k) => write!(f, "{k}"),
            Step::Type(t) => {
                f.write_str("Type ")?;
                quoted(f, t.as_str())
            }
            Step::Click(l) => {
                f.write_str("Click ")?;
                quoted(f, l.as_str())
            }
            Step::ClickMouse(l) => {
                f.write_str("Click Mouse ")?; // not on screen: a step in the macro's own syntax
                quoted(f, l.as_str())
            }
            Step::Choose(l) => {
                f.write_str("Choose ")?;
                quoted(f, l.as_str())
            }
            Step::ChooseFor { value, field } => {
                f.write_str("Choose ")?;
                quoted(f, value.as_str())?;
                f.write_str(" For ")?;
                quoted(f, field.as_str())
            }
            Step::Erase => f.write_str("Erase"),
            Step::Expect(e) => match e {
                Expectation::Shows(l) => {
                    f.write_str("Expect ")?;
                    quoted(f, l.as_str())
                }
                Expectation::ShowsNot(l) => {
                    f.write_str("Expect Not ")?; // not on screen: a step in the macro's own syntax
                    quoted(f, l.as_str())
                }
                Expectation::At(n) => write!(f, "Expect At {}", n.as_str()), // not on screen: a step in the macro's own syntax
                Expectation::Saved => f.write_str("Expect Saved"), // not on screen: a step in the macro's own syntax
                Expectation::Unsaved => f.write_str("Expect Unsaved"), // not on screen: a step in the macro's own syntax
                Expectation::Exited(n) => write!(f, "Expect Exited {n}"), // not on screen: a step in the macro's own syntax
            },
            Step::Sleep(p) => match p.millis() {
                ms if ms % 1000 == 0 => write!(f, "Sleep {}s", ms / 1000), // not on screen: a step in the macro's own syntax
                ms => write!(f, "Sleep {ms}ms"), // not on screen: a step in the macro's own syntax
            },
            Step::Screenshot(n) => write!(f, "Screenshot {}", n.as_str()), // not on screen: a step in the macro's own syntax
            Step::SetLive => f.write_str("Set Live"), // not on screen: a step in the macro's own syntax
            Step::Comment(c) => write!(f, "#{}", c.as_str()),
            Step::Blank => Ok(()),
        }
    }
}

impl fmt::Display for Macro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for step in self.steps() {
            writeln!(f, "{step}")?;
        }
        Ok(())
    }
}
