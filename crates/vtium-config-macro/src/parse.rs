//! The parser: text to a [`Macro`], one line at a time, stopping at the
//! first line that does not parse.
//!
//! Each line is read on its own. A line may have spaces and tabs around
//! its words, and may end with a carriage return before its newline. The
//! first line may start with a byte-order mark. Step names, key names and
//! modifiers are spelled with a capital letter, as VHS spells them, and a
//! word in another case is refused with the right spelling.

use std::collections::BTreeMap;
use std::fmt;
use std::io::{BufRead, Read};

use crate::bounds::{FILE_MAX, LABEL_MAX, LINE_MAX, SLEEP_MAX, STEPS_MAX, TYPE_MAX};
use crate::{
    Character, Comment, Count, Expectation, Key, KeyPress, KeyStep, Label, Macro, Mods, Name, Node,
    Pause, QUOTES, Step, Text, words,
};

/// The first error in a macro: the number of its line, counted from 1,
/// and one sentence or two saying what the line should hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    line: usize,
    message: String,
}

impl Error {
    pub(crate) fn new(line: usize, message: impl Into<String>) -> Error {
        Error {
            line,
            message: message.into(),
        }
    }

    /// The number of the line, counted from 1.
    pub fn line(&self) -> usize {
        self.line
    }

    /// What is wrong with the line and what it should hold, without the
    /// line's number.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// The error with the macro's file name, as
    /// `cullet-11.vtmacro:7: Clik is not a step. ...`.
    pub fn in_file<'a>(&'a self, file: &'a str) -> impl fmt::Display + 'a {
        InFile { file, error: self }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        words::at_line(f, self.line, &self.message)
    }
}

impl std::error::Error for Error {}

struct InFile<'a> {
    file: &'a str,
    error: &'a Error,
}

impl fmt::Display for InFile<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}: {}",
            self.file, self.error.line, self.error.message
        )
    }
}

/// The most bytes [`Parser::read`] takes for one line: the line, a
/// byte-order mark, a carriage return and the newline. A line that reaches
/// it without a newline is too long, and the bytes after it stay unread.
const READ_MAX: usize = LINE_MAX.saturating_add("\u{feff}\r\n".len());

/// Reads a macro one line at a time, as `--macro -` reads lines from
/// standard input as they arrive. It counts the lines, so each line is
/// checked against the step count, and it checks that `Set Live` comes
/// before any step that acts and that no two screenshots share a name.
///
/// A stream is bounded by [`STEPS_MAX`] lines of [`LINE_MAX`] bytes,
/// and not by a file's [`FILE_MAX`], because the parser keeps only one
/// line of it at a time.
///
/// References:
/// - ADR-1208 D1: the step count and the line length bound `--macro -`.
/// - ADR-1208 D2: Set Live first, and each screenshot's name used once.
#[derive(Clone, Debug, Default)]
pub struct Parser {
    lines: usize,
    /// The bytes read so far, counted only for a file.
    bytes: Option<usize>,
    acted: bool,
    /// Each screenshot's name, with the line that used it.
    names: BTreeMap<String, usize>,
    /// Set by [`Parser::read`] at its first error, after which the stream
    /// ends.
    stopped: bool,
}

impl Parser {
    /// A parser at the start of a stream.
    pub fn new() -> Parser {
        Parser::default()
    }

    /// A parser at the start of a file, which also holds the macro to
    /// [`FILE_MAX`] bytes.
    pub(crate) fn file() -> Parser {
        Parser {
            bytes: Some(0),
            ..Parser::default()
        }
    }

    /// Reads the next line from `r` into its step, or `None` once the
    /// stream has ended. It reads at most one line, and no more than a line
    /// can hold, so a line too long fails without the rest of it being
    /// read. After an error the stream ends, and the next call gives
    /// `None`.
    pub fn read<R: BufRead>(&mut self, r: &mut R) -> Option<Result<Step, Error>> {
        if self.stopped {
            return None;
        }
        let mut buf = Vec::new();
        let read = r
            .by_ref()
            .take(u64::try_from(READ_MAX).unwrap_or(u64::MAX))
            .read_until(b'\n', &mut buf);
        let step = match read {
            Ok(0) => return None,
            Ok(_) => {
                let raw = buf.strip_suffix(b"\n").unwrap_or(&buf);
                self.line(raw)
            }
            Err(e) => {
                let n = self.lines.saturating_add(1);
                Err(Error::new(n, words::line_unreadable(&e)))
            }
        };
        self.stopped = step.is_err();
        Some(step)
    }

    /// Reads the next line, given without its newline, into its step.
    pub fn line(&mut self, raw: &[u8]) -> Result<Step, Error> {
        let n = self.count(raw.len())?;
        let raw = if n == 1 {
            raw.strip_prefix("\u{feff}".as_bytes()).unwrap_or(raw)
        } else {
            raw
        };
        let raw = raw.strip_suffix(b"\r").unwrap_or(raw);
        if raw.len() > LINE_MAX {
            return Err(Error::new(n, words::line_too_long()));
        }
        let text = std::str::from_utf8(raw).map_err(|_| Error::new(n, words::LINE_NOT_UTF8))?;
        if text.chars().any(|c| c.is_control() && c != '\t') {
            return Err(Error::new(n, words::LINE_HOLDS_CONTROL));
        }
        let step = step(text).map_err(|m| Error::new(n, m))?;
        self.check(n, &step)?;
        Ok(step)
    }

    /// Takes a step that is already built, as [`Macro::new`] does, and
    /// checks it as if its canonical line had been read.
    pub(crate) fn accept(&mut self, step: &Step) -> Result<(), Error> {
        let len = step.to_string().len();
        let n = self.count(len)?;
        if len > LINE_MAX {
            return Err(Error::new(n, words::line_too_long()));
        }
        self.check(n, step)
    }

    /// Counts one more line of `len` bytes and its newline, and returns
    /// its number.
    fn count(&mut self, len: usize) -> Result<usize, Error> {
        let n = self.lines.saturating_add(1);
        self.lines = n;
        self.bytes = self.bytes.map(|b| b.saturating_add(len).saturating_add(1));
        if self.bytes.is_some_and(|b| b > FILE_MAX) {
            let mib = FILE_MAX / (1024 * 1024);
            return Err(Error::new(n, words::macro_too_large(mib)));
        }
        if n > STEPS_MAX {
            return Err(Error::new(n, words::macro_too_long()));
        }
        Ok(n)
    }

    /// Checks what a line cannot know alone: that `Set Live` comes before
    /// any step that acts, and that a screenshot's name is new.
    fn check(&mut self, n: usize, step: &Step) -> Result<(), Error> {
        if *step == Step::SetLive && self.acted {
            return Err(Error::new(n, words::SET_LIVE_FIRST));
        }
        if let Step::Screenshot(name) = step {
            if let Some(first) = self.names.get(name.as_str()) {
                return Err(Error::new(
                    n,
                    words::screenshot_name_used(name.as_str(), *first),
                ));
            }
            self.names.insert(name.as_str().to_owned(), n);
        }
        self.acted |= step.acts();
        Ok(())
    }
}

/// Reads a macro's text, stopping at the first line that does not parse.
pub fn parse(text: &str) -> Result<Macro, Error> {
    parse_bytes(text.as_bytes())
}

/// Reads a macro from bytes, which need not be UTF-8: a line that is not
/// UTF-8 is an error on that line. The bound on the macro's size counts a
/// newline after each line, the last one included.
pub fn parse_bytes(data: &[u8]) -> Result<Macro, Error> {
    // Bytes past the bound are never read: the line that reaches past it
    // fails on the size alone.
    let data = data.get(..FILE_MAX.saturating_add(1)).unwrap_or(data);
    if data.is_empty() {
        return Ok(Macro::default());
    }
    let body = data.strip_suffix(b"\n").unwrap_or(data);
    let mut parser = Parser::file();
    let mut steps = Vec::new();
    for line in body.split(|&b| b == b'\n') {
        steps.push(parser.line(line)?);
    }
    Ok(Macro { steps })
}

/// The spaces and tabs that separate the words of a line.
const SPACE: [char; 2] = [' ', '\t'];

/// The names that begin a step other than a key.
const STEP_NAMES: [&str; 8] = [
    "Type",
    "Click",
    "Choose",
    "Erase",
    "Expect",
    "Sleep",
    "Screenshot",
    "Set",
];

/// The steps of VHS's tapes that macros do not have.
const VHS_STEPS: [&str; 9] = [
    "Output", "Require", "Hide", "Show", "Wait", "Source", "Env", "Copy", "Paste",
];

/// The keys of VHS's tapes that macros do not have.
const VHS_KEYS: [&str; 1] = ["Insert"];

/// A modifier a key takes, the modifier it holds, and whether it is the
/// right-hand key. A plain `Ctrl`, `Alt` or `Shift` is the left-hand key,
/// as `LCtrl`, `LAlt` and `LShift` are.
const MODS: [(&str, &str, bool); 9] = [
    ("Ctrl", "Ctrl", false),
    ("Alt", "Alt", false),
    ("Shift", "Shift", false),
    ("LCtrl", "Ctrl", false),
    ("LAlt", "Alt", false),
    ("LShift", "Shift", false),
    ("RCtrl", "Ctrl", true),
    ("RAlt", "Alt", true),
    ("RShift", "Shift", true),
];

/// The words of the modifiers.
fn mod_words() -> impl Iterator<Item = &'static str> {
    MODS.iter().map(|(word, _, _)| *word)
}

/// The first word of a line and the words after it.
fn split_word(s: &str) -> (&str, &str) {
    match s.split_once(SPACE) {
        Some((word, rest)) => (word, rest.trim_start_matches(SPACE)),
        None => (s, ""),
    }
}

/// A word as a message quotes it, cut to 32 characters so the message
/// stays one short line.
fn shown(word: &str) -> String {
    match word.char_indices().nth(32) {
        Some((i, _)) => format!("{}…", word.get(..i).unwrap_or(word)),
        None => word.to_owned(),
    }
}

/// A number written in decimal digits alone, with no sign, or `None`.
/// Digits past what a `u64` holds read as `u64::MAX`.
fn digits(s: &str) -> Option<u64> {
    (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().unwrap_or(u64::MAX))
}

/// One line, with its control characters already refused, as a step.
fn step(line: &str) -> Result<Step, String> {
    let text = line.trim_start_matches(SPACE);
    if let Some(comment) = text.strip_prefix('#') {
        return Comment::new(comment)
            .map(Step::Comment)
            .ok_or_else(|| words::COMMENT_UNREADABLE.to_owned());
    }
    let text = text.trim_end_matches(SPACE);
    if text.is_empty() {
        return Ok(Step::Blank);
    }
    let (word, rest) = split_word(text);
    match word {
        "Type" => {
            let text = quoted(rest, "Type", words::TYPE_NEEDS_QUOTES, words::QUOTED_TEXT)?;
            let len = text.chars().count();
            if text.contains('\t') {
                Err(words::TYPE_HOLDS_TAB.to_owned())
            } else if len > TYPE_MAX {
                Err(words::type_too_long())
            } else {
                Text::new(text)
                    .map(Step::Type)
                    .ok_or_else(|| words::TYPE_UNTYPABLE.to_owned())
            }
        }
        "Click" => match split_word(rest) {
            ("Mouse", rest) => label(
                rest,
                "Click Mouse", // not on screen: a step's name in the macro's syntax
                words::CLICK_MOUSE_NEEDS_LABEL,
                words::QUOTED_LABEL,
            )
            .map(Step::ClickMouse),
            _ => {
                label(rest, "Click", words::CLICK_NEEDS_LABEL, words::QUOTED_LABEL).map(Step::Click)
            }
        },
        "Choose" => choose(rest),
        "Erase" if rest.is_empty() => Ok(Step::Erase),
        "Erase" => Err(words::ERASE_TAKES_NOTHING.to_owned()),
        "Expect" => expect(rest).map(Step::Expect),
        "Sleep" => sleep(rest).map(Step::Sleep),
        "Screenshot" => {
            if !Name::plain(rest) {
                return Err(words::screenshot_needs_name());
            }
            Name::new(rest)
                .map(Step::Screenshot)
                .ok_or_else(|| words::screenshot_name_reserved(rest))
        }
        "Set" if rest == "Live" => Ok(Step::SetLive),
        "Set" => Err(words::SET_TAKES_ONLY_LIVE.to_owned()),
        _ => {
            let press =
                parse_key(word).map_err(|e| pace(word).unwrap_or_else(|| e.message(word)))?;
            let count = match rest {
                "" => Some(Count::ONE),
                _ => digits(rest)
                    .and_then(|n| u8::try_from(n).ok())
                    .and_then(Count::new),
            };
            let count = count.ok_or_else(words::key_count)?;
            KeyStep::new(press, count)
                .map(Step::Key)
                .map_err(|u| u.message(&shown(word)))
        }
    }
}

/// The message for a step's name with VHS's speed after it, as in
/// `Type@500ms`, or `None` for a word that is not one.
fn pace(word: &str) -> Option<String> {
    let (name, speed) = word.split_once('@')?;
    let step = STEP_NAMES.contains(&name);
    let named = !name.is_empty() && !speed.is_empty() && (step || parse_key(name).is_ok());
    named.then(|| words::step_speed(&shown(word), &shown(name), &shown(speed)))
}

/// The text between the quotes after a step's name. `missing` is the
/// message for words with no quote, and `what` names the text in the
/// other messages.
fn quoted<'a>(rest: &'a str, step: &str, missing: &str, what: &str) -> Result<&'a str, String> {
    let (text, after) = quoted_then(rest, step, missing, what)?;
    if !after.is_empty() {
        return Err(words::only_quoted_text(step));
    }
    Ok(text)
}

/// The text between the quotes after a step's name, and the words after
/// the closing quote, as [`quoted`] reads them.
fn quoted_then<'a>(
    rest: &'a str,
    step: &str,
    missing: &str,
    what: &str,
) -> Result<(&'a str, &'a str), String> {
    let mut chars = rest.chars();
    let q = match chars.next() {
        Some(q) if QUOTES.contains(&q) => q,
        _ => return Err(missing.to_owned()),
    };
    let (text, after) = chars
        .as_str()
        .split_once(q)
        .ok_or_else(|| words::no_closing_quote(what, step))?;
    if text.is_empty() {
        return Err(words::quoted_empty(what, step));
    }
    Ok((text, after.trim_start_matches(SPACE)))
}

/// The words after `Choose`: a label in quotes, and then either nothing
/// or `For` and a field in quotes.
fn choose(rest: &str) -> Result<Step, String> {
    let (text, after) = quoted_then(
        rest,
        "Choose",
        words::CHOOSE_NEEDS_LABEL,
        words::QUOTED_LABEL,
    )?;
    let value = checked(text, "Choose", words::QUOTED_LABEL)?;
    if after.is_empty() {
        return Ok(Step::Choose(value));
    }
    match split_word(after) {
        ("For", rest) => {
            let field = label(rest, "For", words::FOR_NEEDS_FIELD, words::QUOTED_FIELD)?;
            Ok(Step::ChooseFor { value, field })
        }
        _ => Err(words::CHOOSE_TAKES.to_owned()),
    }
}

/// A label or a text that the player looks for on the screen.
fn label(rest: &str, step: &str, missing: &str, what: &str) -> Result<Label, String> {
    checked(quoted(rest, step, missing, what)?, step, what)
}

/// The text between a label's quotes, checked as a label: no tab, no
/// more than [`LABEL_MAX`] characters, and one space between words.
fn checked(text: &str, step: &str, what: &str) -> Result<Label, String> {
    if text.contains('\t') {
        return Err(words::label_holds_tab(what, step));
    }
    if text.chars().count() > LABEL_MAX {
        return Err(words::label_too_long(what, step));
    }
    Label::new(text).ok_or_else(|| words::label_spacing(what, step))
}

/// The words after `Expect`: `At` and a place. The five steps that
/// checked the screen or the TUI's state left the grammar, and each is
/// refused with its form and a sentence saying that a check belongs in an
/// acceptance test case, whatever words follow it.
///
/// References:
/// - ADR-1518 D1: a macro acts, with `Expect At` its one check, and the
///   parser refuses the five steps that leave.
fn expect(rest: &str) -> Result<Expectation, String> {
    let (word, place) = split_word(rest);
    let left = if rest.starts_with(QUOTES) {
        Some("Expect \"TEXT\"") // not on screen: a step's form in the macro's syntax
    } else {
        match word {
            "Not" => Some("Expect Not \"TEXT\""), // not on screen: a step's form in the macro's syntax
            "Saved" => Some("Expect Saved"), // not on screen: a step's form in the macro's syntax
            "Unsaved" => Some("Expect Unsaved"), // not on screen: a step's form in the macro's syntax
            "Exited" => Some("Expect Exited N"), // not on screen: a step's form in the macro's syntax
            _ => None,
        }
    };
    if let Some(step) = left {
        return Err(words::check_in_a_case(step));
    }
    match word {
        "At" => Node::new(place)
            .map(Expectation::At)
            .ok_or_else(words::expect_at_needs_place),
        _ => Err(words::EXPECT_TAKES.to_owned()),
    }
}

/// The words after `Sleep`: a whole number of milliseconds, as in
/// `500ms`, or a number of seconds, as in `2s`, `0.5s` or a bare `2` or
/// `0.5` as VHS reads it. A number of seconds has at most three digits
/// after its point, because a pause counts whole milliseconds.
fn sleep(rest: &str) -> Result<Pause, String> {
    let form = || words::SLEEP_TAKES.to_owned();
    let ms = match rest.strip_suffix("ms") {
        Some(n) => digits(n).ok_or_else(form)?,
        None => {
            let seconds = rest.strip_suffix('s').unwrap_or(rest);
            let (whole, frac) = seconds.split_once('.').unwrap_or((seconds, "000"));
            let whole = digits(whole).ok_or_else(form)?;
            let frac_ms = digits(frac).ok_or_else(form)?;
            if frac.len() > 3 {
                return Err(words::SLEEP_TOO_FINE.to_owned());
            }
            // "5" after the point is 500 ms, "25" is 250 ms.
            let scale = match frac.len() {
                1 => 100,
                2 => 10,
                _ => 1,
            };
            whole
                .saturating_mul(1000)
                .saturating_add(frac_ms.saturating_mul(scale))
        }
    };
    if ms == 0 {
        return Err(words::SLEEP_NO_TIME.to_owned());
    }
    u32::try_from(ms)
        .ok()
        .and_then(Pause::from_millis)
        .ok_or_else(|| words::sleep_too_long(SLEEP_MAX.as_secs()))
}

/// Why a word is not a key.
pub(crate) enum KeyError {
    /// The same modifier twice, and whether a side was named either time.
    Twice(&'static str, bool),
    /// Modifiers and no key after them.
    NoKey,
    /// A word before a `+` that is not a modifier.
    NotModifier(String),
    /// A modifier on its own.
    Modifier,
    /// A word after the modifiers that is not a key.
    NotKey(String),
    /// A word with no modifier that is neither a key nor a step.
    NotStep,
}

impl KeyError {
    /// The message for `word`, the whole word on the line.
    pub(crate) fn message(&self, word: &str) -> String {
        let w = shown(word);
        match self {
            KeyError::Twice(m, false) => words::modifier_twice(&w, m),
            KeyError::Twice(m, true) => words::modifier_twice_sided(&w, m),
            KeyError::NoKey => words::no_key_after_plus(&w),
            KeyError::NotModifier(m) => match mod_words().find(|w| w.eq_ignore_ascii_case(m)) {
                Some(right) => words::modifier_capitals(&shown(m), right),
                None => words::not_a_modifier(&shown(m)),
            },
            KeyError::Modifier => words::modifier_alone(&w),
            KeyError::NotKey(k) if VHS_KEYS.contains(&k.as_str()) => words::key_not_pressable(k),
            KeyError::NotKey(k) => words::not_a_key(&shown(k)),
            KeyError::NotStep => not_step(word),
        }
    }
}

/// The message for a word with no modifier that is neither a key nor a
/// step.
fn not_step(word: &str) -> String {
    let w = shown(word);
    if VHS_STEPS.contains(&word) {
        return words::vhs_step(&w);
    }
    if VHS_KEYS.contains(&word) {
        return words::key_not_pressable(&w);
    }
    let names = STEP_NAMES
        .into_iter()
        .chain(Key::NAMED.iter().map(|(name, _)| *name))
        .chain(["Esc"])
        .chain(mod_words());
    match names
        .into_iter()
        .find(|name| name.eq_ignore_ascii_case(word))
    {
        Some(right) => words::step_capitals(&w, right),
        None => words::not_a_step(&w),
    }
}

/// A key with its modifiers, as in `Alt+Shift+L`, `RCtrl+S`, `Enter` or
/// `q`. The key after the last modifier is a key name or one character, so
/// `Ctrl++` is Ctrl and `+`. A chord holds each modifier once, on one side,
/// so `RCtrl+Ctrl+S` names Ctrl twice.
pub(crate) fn parse_key(word: &str) -> Result<KeyPress, KeyError> {
    let mut mods = Mods::NONE;
    let mut rest = word;
    // Whether the macro wrote each modifier with its side, for the message
    // about one written twice.
    let mut sided = [false; 3];
    while let Some((written, name, right, after)) = MODS.iter().find_map(|&(w, name, right)| {
        rest.strip_prefix(w)
            .and_then(|r| r.strip_prefix('+'))
            .map(|r| (w, name, right, r))
    }) {
        let [sided_ctrl, sided_alt, sided_shift] = &mut sided;
        let (held, on_right, sided) = match name {
            "Ctrl" => (&mut mods.ctrl, &mut mods.right_ctrl, sided_ctrl),
            "Alt" => (&mut mods.alt, &mut mods.right_alt, sided_alt),
            _ => (&mut mods.shift, &mut mods.right_shift, sided_shift),
        };
        *sided |= written != name;
        if *held {
            return Err(KeyError::Twice(name, *sided));
        }
        *held = true;
        *on_right = right;
        rest = after;
    }
    if rest.is_empty() {
        return Err(KeyError::NoKey);
    }
    if let Some(key) = named(rest) {
        return Ok(KeyPress { mods, key });
    }
    let mut chars = rest.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        return Character::new(c)
            .map(|c| KeyPress {
                mods,
                key: Key::Char(c),
            })
            .ok_or_else(|| KeyError::NotKey(rest.to_owned()));
    }
    if let Some((before, _)) = rest
        .split_once('+')
        .filter(|(before, _)| !before.is_empty())
    {
        return Err(KeyError::NotModifier(before.to_owned()));
    }
    if mods.is_empty() {
        return Err(if mod_words().any(|w| w == rest) {
            KeyError::Modifier
        } else {
            KeyError::NotStep
        });
    }
    Err(KeyError::NotKey(rest.to_owned()))
}

/// The key a name names, `Esc` included.
fn named(name: &str) -> Option<Key> {
    match name {
        "Esc" => Some(Key::Escape),
        _ => Key::NAMED.iter().find(|(n, _)| *n == name).map(|(_, k)| *k),
    }
}
