//! The checks of a case: what must hold after a step, each on a line
//! `check ...`, such as `check console draws mono` or
//! `check draft look big font-name mono`.

/// One check, as its line says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Check {
    /// `screen shows "TEXT"` or `screen lacks "TEXT"`: the screen
    /// vtium-config drew, read with one space between each word.
    Screen { shows: bool, text: String },
    /// `said shows "TEXT"` or `said lacks "TEXT"`: what the case's
    /// commands printed.
    Said { shows: bool, text: String },
    /// A check of the installed files or the draft, which [`judge`]
    /// judges.
    ///
    /// [`judge`]: crate::judge
    File(FileCheck),
    /// `console FACT VALUE`: a fact of the console, such as the font set
    /// it draws or its grid.
    Console { fact: Fact, value: String },
    /// `console received "TEXT"` or `console never-received "TEXT"`: the
    /// bytes vtium-config sent the console, with `\e` read as ESC. Only
    /// the stand-in runner can read them.
    Received { has: bool, text: String },
    /// `exited STATUS`: vtium-config's exit status, or `None` for
    /// `exited no`, while it still runs.
    Exited(Option<u8>),
    /// `field "LABEL" shows "VALUE"`: the value of the field that the
    /// line labelled LABEL shows, as the player finds it on the latest
    /// screen and writes it to the step's fields file, without the marks
    /// the view draws beside it, such as the ◂ ▸ of a highlighted line.
    Field { label: String, value: String },
    /// `changes wait to be saved` or `no change waits to be saved`: the top
    /// row's count of the changes not saved, which lies outside the
    /// viewer, so a field cannot read it. `true` when changes wait.
    Waiting(bool),
    /// `command exited STATUS`: the exit status of the last command the
    /// case ran.
    CommandExited(u8),
    /// `the screen matches its baseline`: the whole screen after the step,
    /// masked, is the case's state baseline for that step, which
    /// [`crate::baselines`] keeps. Only the stand-in runner judges it.
    Baseline,
    /// `nothing changed`: the draft, the installed files and the console
    /// are as they were at the start. Every "Check if" case ends with it.
    Unchanged,
}

/// A fact of the console that a `console` check reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fact {
    /// `font`: the font set the console was last asked for.
    Font,
    /// `draws`: the font set the console draws.
    Draws,
    /// `fell-back`: `yes` when the console draws the built-in font in
    /// place of the set it was asked for, else `no`.
    FellBack,
    /// `cell`: the console's character cell, `WxH` in pixels.
    Cell,
    /// `grid`: the console's grid, `COLSxROWS`.
    Grid,
    /// `palette`: the name of the console's sixteen colors.
    Palette,
    /// `runs`: a display group that the configuration the console runs
    /// declares, by its name, as after the live trial of a route that `k`
    /// kept.
    Runs,
}

/// A check of the files under /etc/vtium or of the person's draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileCheck {
    /// `draft has "TEXT"`, `installed lacks "TEXT"`: the file holds the
    /// text, or does not.
    Text {
        file: Which,
        has: bool,
        text: String,
    },
    /// `draft head NAME KEY VALUE`, `installed look NAME KEY VALUE`: the
    /// value of a key on a head, or in a look's section.
    Value {
        file: Which,
        section: Section,
        key: String,
        value: String,
    },
    /// `draft display NAME reaches PLACE`, `draft input NAME reaches PLACE`:
    /// where vtium puts the device under the file's rules, the head it
    /// reaches or `roams`, `ignored` or `off`.
    Reaches {
        file: Which,
        /// `true` for an `input` check, `false` for a `display` check. The
        /// judge reads the same rules for both; the check's text keeps
        /// the word.
        input: bool,
        device: String,
        place: String,
    },
}

/// The file a check reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    /// `draft`: the person's draft, as Save last wrote it.
    Draft,
    /// `installed`: the installed vtium.conf.
    Installed,
    /// `batch`: the installed batch.conf, the list of active resources.
    Batch,
}

/// The section a value check reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Section {
    /// `head NAME`: the value vtium takes for the key on the head, through
    /// the head's own section, its look's and the top level. The key
    /// `look` reads the head's own section alone.
    Head(String),
    /// `look NAME`: the value the section `[look NAME]` sets.
    Look(String),
}

impl Check {
    /// The check that the words after `check` say.
    pub fn parse(rest: &str) -> Result<Check, String> {
        let words: Vec<&str> = rest.split_whitespace().collect();
        let file = |w: &str| match w {
            "draft" => Ok(Which::Draft),
            "installed" => Ok(Which::Installed),
            "batch" => Ok(Which::Batch),
            _ => Err(format!("{w} is not draft, installed or batch")),
        };
        Ok(match words.as_slice() {
            ["screen", verb @ ("shows" | "lacks"), ..] => Check::Screen {
                shows: *verb == "shows",
                text: quoted(rest)?,
            },
            ["said", verb @ ("shows" | "lacks"), ..] => Check::Said {
                shows: *verb == "shows",
                text: quoted(rest)?,
            },
            ["console", verb @ ("received" | "never-received"), ..] => Check::Received {
                has: *verb == "received",
                text: quoted(rest)?,
            },
            ["console", fact, value] if fact_of(fact).is_some() => {
                let fact = fact_of(fact).ok_or("a fact")?;
                let pair = |value: &str| {
                    value
                        .split_once('x')
                        .is_some_and(|(a, b)| a.parse::<u16>().is_ok() && b.parse::<u16>().is_ok())
                };
                match fact {
                    Fact::Cell if !pair(value) => return Err("console cell WxH".to_owned()),
                    Fact::Grid if !pair(value) => return Err("console grid COLSxROWS".to_owned()),
                    Fact::FellBack if !matches!(*value, "yes" | "no") => {
                        return Err("console fell-back yes or no".to_owned());
                    }
                    _ => {}
                }
                Check::Console {
                    fact,
                    value: (*value).to_owned(),
                }
            }
            ["exited", status] => Check::Exited(match *status {
                "no" => None,
                n => Some(
                    n.parse()
                        .map_err(|_| "exited takes a status, 0 to 255, or no")?,
                ),
            }),
            ["nothing", "changed"] => Check::Unchanged,
            ["field", ..] => field(rest)?,
            ["changes", "wait", "to", "be", "saved"] => Check::Waiting(true),
            ["no", "change", "waits", "to", "be", "saved"] => Check::Waiting(false),
            ["the", "screen", "matches", "its", "baseline"] => Check::Baseline,
            ["command", "exited", status] => Check::CommandExited(
                status
                    .parse()
                    .map_err(|_| "command exited takes a status, 0 to 255")?,
            ),
            [f, verb @ ("has" | "lacks"), ..] => Check::File(FileCheck::Text {
                file: file(f)?,
                has: *verb == "has",
                text: quoted(rest)?,
            }),
            [f, kind @ ("display" | "input"), ..] => {
                // a device's name may hold spaces: the words up to "reaches"
                let at = words
                    .iter()
                    .position(|w| *w == "reaches")
                    .ok_or_else(|| format!("{f} {kind} NAME reaches PLACE"))?;
                let device = words.get(2..at).unwrap_or_default().join(" ");
                let place = words.get(at + 1..).unwrap_or_default().join(" ");
                if device.is_empty() || place.is_empty() {
                    return Err(format!(
                        "{f} {kind} NAME reaches PLACE names a device and a place"
                    ));
                }
                Check::File(FileCheck::Reaches {
                    file: file(f)?,
                    input: *kind == "input",
                    device,
                    place,
                })
            }
            [f, kind @ ("head" | "look"), ..] if words.len() >= 5 => {
                // a look's name may hold spaces: the key and the value are
                // the last two words
                let n = words.len();
                let name = words.get(2..n - 2).unwrap_or_default().join(" ");
                let section = if *kind == "head" {
                    Section::Head(name)
                } else {
                    Section::Look(name)
                };
                Check::File(FileCheck::Value {
                    file: file(f)?,
                    section,
                    key: words.get(n - 2).copied().unwrap_or_default().to_owned(),
                    value: words.get(n - 1).copied().unwrap_or_default().to_owned(),
                })
            }
            _ => return Err(format!("an unknown check: {rest}")),
        })
    }
}

/// The check in its one form, which [`Check::parse`] reads back as the
/// same check: its words one space apart, a quoted text as the case wrote
/// it, and ESC written `\e`. The reader writes each check into a plan in
/// this form, so both runners read the same text.
impl std::fmt::Display for Check {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let verb = |yes: bool, a: &'static str, b: &'static str| if yes { a } else { b };
        let text = |t: &str| t.replace('\x1b', "\\e");
        match self {
            Check::Screen { shows, text: t } => {
                write!(
                    f,
                    "screen {} \"{}\"",
                    verb(*shows, "shows", "lacks"),
                    text(t)
                )
            }
            Check::Said { shows, text: t } => {
                write!(f, "said {} \"{}\"", verb(*shows, "shows", "lacks"), text(t))
            }
            Check::Received { has, text: t } => write!(
                f,
                "console {} \"{}\"",
                verb(*has, "received", "never-received"),
                text(t)
            ),
            Check::Console { fact, value } => write!(f, "console {} {value}", fact.word()),
            Check::Exited(Some(n)) => write!(f, "exited {n}"),
            Check::Exited(None) => f.write_str("exited no"),
            Check::Field { label, value } => write!(f, "field \"{label}\" shows \"{value}\""),
            Check::Waiting(true) => f.write_str("changes wait to be saved"),
            Check::Waiting(false) => f.write_str("no change waits to be saved"),
            Check::CommandExited(n) => write!(f, "command exited {n}"),
            Check::Baseline => f.write_str("the screen matches its baseline"),
            Check::Unchanged => f.write_str("nothing changed"),
            Check::File(FileCheck::Text { file, has, text: t }) => write!(
                f,
                "{} {} \"{}\"",
                file.word(),
                verb(*has, "has", "lacks"),
                text(t)
            ),
            Check::File(FileCheck::Value {
                file,
                section,
                key,
                value,
            }) => {
                let (kind, name) = match section {
                    Section::Head(name) => ("head", name),
                    Section::Look(name) => ("look", name),
                };
                write!(f, "{} {kind} {name} {key} {value}", file.word())
            }
            Check::File(FileCheck::Reaches {
                file,
                input,
                device,
                place,
            }) => write!(
                f,
                "{} {} {device} reaches {place}",
                file.word(),
                verb(*input, "input", "display")
            ),
        }
    }
}

impl Which {
    /// The word a check names the file by.
    fn word(self) -> &'static str {
        match self {
            Which::Draft => "draft",
            Which::Installed => "installed",
            Which::Batch => "batch",
        }
    }
}

impl Fact {
    /// The word a `console` check names the fact by.
    fn word(self) -> &'static str {
        match self {
            Fact::Font => "font",
            Fact::Draws => "draws",
            Fact::FellBack => "fell-back",
            Fact::Cell => "cell",
            Fact::Grid => "grid",
            Fact::Palette => "palette",
            Fact::Runs => "runs",
        }
    }

    /// Whether `got`, what a runner read of the fact from the console,
    /// holds the check's `value`: for `runs` one of the display groups
    /// `got` names, one a word, and for every other fact the whole of
    /// `got`.
    pub fn holds(self, got: &str, value: &str) -> bool {
        match self {
            Fact::Runs => got.split_whitespace().any(|name| name == value),
            _ => got == value,
        }
    }
}

/// The check `field "LABEL" shows "VALUE"`, `rest` being the words after
/// `check`. The label and the value each stand in double quotes, and
/// neither holds one. The value may be empty, `""`, as a line being typed
/// shows before any text is typed.
fn field(rest: &str) -> Result<Check, String> {
    const FORM: &str = "field \"LABEL\" shows \"VALUE\"";
    let quoted = |s: &str| -> Option<(String, String)> {
        let inner = s.strip_prefix('"')?;
        let (text, after) = inner.split_once('"')?;
        Some((text.to_owned(), after.to_owned()))
    };
    let after = rest
        .trim()
        .strip_prefix("field ")
        .ok_or_else(|| FORM.to_owned())?;
    let (label, after) = quoted(after.trim_start())
        .filter(|(label, _)| !label.trim().is_empty())
        .ok_or_else(|| FORM.to_owned())?;
    let after = after
        .trim_start()
        .strip_prefix("shows ")
        .ok_or_else(|| FORM.to_owned())?;
    let (value, after) = quoted(after.trim_start()).ok_or_else(|| FORM.to_owned())?;
    if !after.trim().is_empty() {
        return Err(format!("{FORM}, with nothing after the value"));
    }
    Ok(Check::Field { label, value })
}

/// The fact a `console` check names.
fn fact_of(word: &str) -> Option<Fact> {
    Some(match word {
        "font" => Fact::Font,
        "draws" => Fact::Draws,
        "fell-back" => Fact::FellBack,
        "cell" => Fact::Cell,
        "grid" => Fact::Grid,
        "palette" => Fact::Palette,
        "runs" => Fact::Runs,
        _ => return None,
    })
}

/// The text between the first and the last double quote of `s`, with
/// `\e` read as ESC.
fn quoted(s: &str) -> Result<String, String> {
    let a = s.find('"').ok_or("a check of a text needs a quoted text")?;
    let b = s
        .rfind('"')
        .filter(|b| *b > a)
        .ok_or("the quoted text needs a closing quote")?;
    let text = s.get(a + 1..b).unwrap_or_default();
    if text.is_empty() {
        return Err("the quoted text is empty".to_owned());
    }
    Ok(text.replace("\\e", "\x1b"))
}
