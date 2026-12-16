//! What a macro's errors say: the message for each line that does not
//! parse, which `vtium config tui --macro FILE` prints after the file's
//! name and the line's number, and the key path and failure report that
//! name a step that failed. The macro's own syntax, its step names and
//! key names, stays in the code that reads and writes it.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - ADR-1208 D2: the error that names the line and what the line should
//!   hold.
//! - ADR-1208 D6: the failure report and its keys from the start.
//! - ADR-1518 D1: the five steps that left the grammar, refused with
//!   their line and a sentence saying that an expected result belongs in
//!   an acceptance test case.

use std::fmt;

use crate::bounds::{COUNT_MAX, LABEL_MAX, LINE_MAX, NAME_MAX, STEPS_MAX, TYPE_MAX};

/// What a step can be, which ends each message about a word that is not
/// a step.
const STEPS: &str =
    "A step is a key, Type, Click, Choose, Erase, Expect, Sleep, Screenshot or Set Live.";

/// What a key can be, which ends each message about a word that is not
/// a key.
const KEYS: &str = "A key is Enter, Escape, Tab, Space, Backspace, Delete, an arrow, PageUp, PageDown, Home, End, F1 to F12, or one character.";

/// An error with the number of its line, as `line 3: Clik is not a
/// step. …`, written into `f`.
pub fn at_line(f: &mut fmt::Formatter<'_>, line: usize, message: &str) -> fmt::Result {
    write!(f, "line {line}: {message}")
}

/// A line of a stream that cannot be read, with the reader's error `e`.
pub fn line_unreadable(e: &std::io::Error) -> String {
    format!("vtium-config cannot read this line: {e}.")
}

/// A line longer than a line may hold.
pub fn line_too_long() -> String {
    format!("This line is longer than {LINE_MAX} bytes, the most a line holds.")
}

/// A line whose bytes are not UTF-8.
pub const LINE_NOT_UTF8: &str = "This line is not UTF-8 text.";

/// A line that holds a control character other than a tab.
pub const LINE_HOLDS_CONTROL: &str = "This line holds a control character other than a tab.";

/// A macro file larger than a macro may be, `mib` mebibytes.
pub fn macro_too_large(mib: usize) -> String {
    format!("The macro is larger than {mib} MiB, the most a macro holds.")
}

/// A macro with more lines than a macro may hold.
pub fn macro_too_long() -> String {
    format!("The macro has more than {STEPS_MAX} lines, the most a macro holds.")
}

/// A `Set Live` after a step that acts.
pub const SET_LIVE_FIRST: &str =
    "Set Live must be the first step. Only comments and blank lines may come before Set Live.";

/// A `Screenshot` whose name `name` the Screenshot on line `first`
/// already used.
pub fn screenshot_name_used(name: &str, first: usize) -> String {
    format!(
        "Screenshot {name} uses the name of the Screenshot on line {first}. The second file would overwrite the first. Choose another name."
    )
}

/// A comment that cannot be kept as a comment.
pub const COMMENT_UNREADABLE: &str = "vtium-config cannot read this comment.";

/// A `Type` with no text in quotes after it.
pub const TYPE_NEEDS_QUOTES: &str = "Type needs its text in quotes, as in Type \"cullet\".";

/// A `Type` whose text holds a tab.
pub const TYPE_HOLDS_TAB: &str =
    "The text after Type holds a tab. Press Tab as a key step instead.";

/// A `Type` whose text is longer than one step types.
pub fn type_too_long() -> String {
    format!("The text after Type is longer than {TYPE_MAX} characters, the most one step types.")
}

/// A `Type` whose text holds a character no key types.
pub const TYPE_UNTYPABLE: &str = "The text after Type holds a character that no key types.";

/// What the messages about a quoted text call the text after `Type`.
pub const QUOTED_TEXT: &str = "text";

/// What the messages about a quoted text call the label after `Click`
/// and `Choose`.
pub const QUOTED_LABEL: &str = "label";

/// A `Click Mouse` with no label in quotes after it.
pub const CLICK_MOUSE_NEEDS_LABEL: &str =
    "Click Mouse needs a label in quotes, as in Click Mouse \"Save\".";

/// A `Click` with no label in quotes after it.
pub const CLICK_NEEDS_LABEL: &str = "Click needs a label in quotes, as in Click \"Save\".";

/// What the messages about a quoted text call the field after `For` in
/// `Choose "VALUE" For "FIELD"`.
pub const QUOTED_FIELD: &str = "field";

/// A `Choose` with no label in quotes after it.
pub const CHOOSE_NEEDS_LABEL: &str = "Choose needs a label in quotes, as in Choose \"New look\".";

/// A `Choose` whose label is followed by words other than `For` and a
/// field.
pub const CHOOSE_TAKES: &str = "After its label, Choose takes only For and a field in quotes, as in Choose \"mono\" For \"Font set\".";

/// A `Choose … For` with no field in quotes after `For`.
pub const FOR_NEEDS_FIELD: &str =
    "For needs a field in quotes, as in Choose \"mono\" For \"Font set\".";

/// An `Erase` with something after it.
pub const ERASE_TAKES_NOTHING: &str = "Nothing may follow Erase.";

/// A `Screenshot` with no name, or a name a file cannot have.
pub fn screenshot_needs_name() -> String {
    format!(
        "Screenshot needs a name for its file, as in Screenshot after-save. A name holds up to {NAME_MAX} letters, digits, -, _ and . characters. A name does not start with a dot."
    )
}

/// A `Screenshot` named `name`, the name of a file that debug mode
/// writes.
pub fn screenshot_name_reserved(name: &str) -> String {
    format!("Screenshot {name} would overwrite a file that debug mode writes. Choose another name.")
}

/// A `Set` with anything but `Live` after it.
pub const SET_TAKES_ONLY_LIVE: &str = "Set takes only Live in a macro, as in Set Live.";

/// A key step with something other than a count after the key.
pub fn key_count() -> String {
    format!("A key takes only a count from 1 to {COUNT_MAX} after it, as in Down 3.")
}

/// A step written with VHS's speed after it, as `Type@500ms`: `word` as
/// written, `name` the step without it and `speed` the speed.
pub fn step_speed(word: &str, name: &str, speed: &str) -> String {
    format!(
        "{word} gives the step a speed. A macro sets no speed for a step. The player sets its own pace. Write {name} without @{speed}."
    )
}

/// A quoted `what`, a text or a label, after `step` with no closing
/// quote.
pub fn no_closing_quote(what: &str, step: &str) -> String {
    format!("The {what} after {step} has no closing quote.")
}

/// Words after the closing quote of `step`'s text.
pub fn only_quoted_text(step: &str) -> String {
    format!("Only the text in quotes may follow {step}.")
}

/// An empty quoted `what` after `step`.
pub fn quoted_empty(what: &str, step: &str) -> String {
    format!("The {what} after {step} is empty.")
}

/// A `what` after `step` that the player looks for on the screen and
/// that holds a tab.
pub fn label_holds_tab(what: &str, step: &str) -> String {
    format!("The {what} after {step} holds a tab. Write the words with one space between each.")
}

/// A `what` after `step` longer than a label may be.
pub fn label_too_long(what: &str, step: &str) -> String {
    format!(
        "The {what} after {step} is longer than {LABEL_MAX} characters, the most a label holds."
    )
}

/// A `what` after `step` with spaces the screen never shows.
pub fn label_spacing(what: &str, step: &str) -> String {
    format!(
        "The {what} after {step} has a space at its start or end, or two spaces in a row. The {what} never matches the screen. The player reads the screen with one space between words."
    )
}

/// An `Expect At` with no place, or a place the TUI cannot have.
pub fn expect_at_needs_place() -> String {
    format!(
        "Expect At needs a place in vtium-config, as in Expect At looks.look. A place is lowercase words with dots between them, at most {NAME_MAX} bytes."
    )
}

/// An `Expect` with neither `At` and a place nor one of the checks that
/// left the grammar after it.
pub const EXPECT_TAKES: &str = "Expect takes only At and a place, as in Expect At looks.look.";

/// A step that checks the screen or the TUI's state, `step` its form as
/// the grammar wrote it, such as `Expect Saved`: one of the five steps
/// that left the grammar, because a macro acts and an acceptance test
/// case checks.
pub fn check_in_a_case(step: &str) -> String {
    format!(
        "{step} is an expected result. Write expected results in an acceptance test case. A macro only acts. A macro holds one expected result: Expect At and a place, as in Expect At looks.look."
    )
}

/// A `Sleep` with no pause in a form it takes.
pub const SLEEP_TAKES: &str = "Sleep takes a number of seconds or a whole number of milliseconds, as in Sleep 2, Sleep 0.5s or Sleep 500ms.";

/// A `Sleep` with more than three digits after its point.
pub const SLEEP_TOO_FINE: &str = "This Sleep is finer than a millisecond. Write at most three digits after the point, as in Sleep 0.25.";

/// A `Sleep` of no time.
pub const SLEEP_NO_TIME: &str = "This Sleep lasts no time. A Sleep lasts at least 1 ms.";

/// A `Sleep` longer than a macro waits, `seconds` the longest.
pub fn sleep_too_long(seconds: u64) -> String {
    format!("This Sleep lasts longer than {seconds} seconds, the longest a macro waits.")
}

/// A chord `word` that names the modifier `modifier` twice, each time
/// with no side.
pub fn modifier_twice(word: &str, modifier: &str) -> String {
    format!("{word} names {modifier} more than once.")
}

/// A chord `word` that names the modifier `modifier` twice, once with
/// its side.
pub fn modifier_twice_sided(word: &str, modifier: &str) -> String {
    format!(
        "{word} names {modifier} more than once. A chord holds {modifier} once, on the left or the right."
    )
}

/// A chord `word` that ends with a `+`.
pub fn no_key_after_plus(word: &str) -> String {
    format!("{word} has no key after its last +. Write a key after the +, as in Ctrl+S.")
}

/// A modifier `word` written in the wrong case, `right` its spelling.
pub fn modifier_capitals(word: &str, right: &str) -> String {
    format!("{word} is not a modifier. Write a modifier with its capitals, as in {right}.")
}

/// A word `word` before a `+` that is no modifier.
pub fn not_a_modifier(word: &str) -> String {
    format!(
        "{word} is not a modifier. The modifiers are Ctrl, Alt and Shift, as in Ctrl+S. RCtrl, RAlt and RShift name the right-hand keys."
    )
}

/// A modifier `word` with no key after it.
pub fn modifier_alone(word: &str) -> String {
    format!("{word} is a modifier. Write a key after {word}, as in Ctrl+S.")
}

/// A key `key` of VHS's tapes that macros do not press.
pub fn key_not_pressable(key: &str) -> String {
    format!("A macro cannot press {key}. {KEYS}")
}

/// A word `key` after the modifiers that is not a key.
pub fn not_a_key(key: &str) -> String {
    format!("{key} is not a key. {KEYS}")
}

/// A step `word` of VHS's tapes that macros do not have.
pub fn vhs_step(word: &str) -> String {
    format!("{word} is a step of VHS's tapes, not of macros. {STEPS}")
}

/// A step or key name `word` written in the wrong case, `right` its
/// spelling.
pub fn step_capitals(word: &str, right: &str) -> String {
    format!("{word} is not a step. Steps and key names start with a capital letter, as in {right}.")
}

/// A word `word` that is neither a step nor a key.
pub fn not_a_step(word: &str) -> String {
    format!("{word} is not a step. {STEPS}")
}

/// A `#` alone as a key step, which a line reads as a comment.
pub const TYPE_HASH: &str = "Type # with Type \"#\".";

/// A word `word` of a key path's text that is not a key.
pub fn not_in_key_path(word: &str) -> String {
    format!("{word} is not a key in a key path.")
}

/// The failure report's second line, `keys` every key pressed from the
/// start.
pub fn keys_from_start(keys: &str) -> String {
    format!("Keys from the start: {keys}")
}

/// The keys from the start in the failure report, when no key was
/// pressed yet.
pub const NO_KEY_YET: &str = "none.";
