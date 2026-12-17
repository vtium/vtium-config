//! A case as its file reads: its kind and title, the help's prose, then
//! its three parts in Gherkin's structure: the machine it runs on under
//! `Given`, its steps under `When`, and its checks under `Then`.
//!
//! References:
//! - ADR-1518 D2: an acceptance test case in three parts, preconditions,
//!   steps and expected results, in vtium's own file type.

use std::path::Path;

use crate::check::Check;
use crate::step::Step;

/// One case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    /// The case's folder and file name without `.case`, such as
    /// `looks/create-a-new-look`.
    pub name: String,
    pub kind: Kind,
    /// The task in the person's words: "How do I create a new look?".
    pub title: String,
    /// The paragraphs of the help page before the steps.
    pub intro: Vec<String>,
    /// The related pages: other cases by name, or pages of the repository
    /// by their path, ending in `.md`.
    pub see: Vec<String>,
    /// The defect that makes the case fail today, which both runners then
    /// report as expected to fail.
    pub waits_for: Option<String>,
    /// The terminal's size, columns and rows, 100×30 unless the case says.
    pub terminal: (u16, u16),
    /// The head the console runs, `console` unless the case says.
    pub head: String,
    /// Whether vtium-config runs away from the console, in a terminal that
    /// is no console of vtium, as in tmux or over ssh: `session away`.
    /// It runs on the console unless the case says.
    pub away: bool,
    /// The machine's files, by their path under the machine's root, with
    /// their text. A `frit NAME` line is the file `etc/fonts/NAME.vtfrit`.
    pub files: Vec<(String, String)>,
    /// The bitmap fonts, by their path under the root, with their cell.
    pub fonts: Vec<(String, (u8, u8))>,
    /// The displays and input devices connected to the machine.
    pub devices: Vec<Device>,
    pub draft: Draft,
    /// The lines of the steps and the checks, `When` and `Then`, in order.
    pub lines: Vec<Line>,
    /// The macros the case's `Play the macro` steps play, by name, with
    /// their text, as [`Case::read_macros`] reads them from a checkout.
    pub macros: Vec<(String, String)>,
}

/// The folders under the top of the repository where `Play the macro
/// NAME.` finds `NAME.vtmacro`: the fixes that vtium-config offers for a
/// problem, and the macros of the scenario tests. A name must name a file
/// of exactly one of them. The player's own test macros, the macro
/// format's fuzz seeds, the review book's chapters and the how-to guide's
/// tapes test the player, the format or a page, and are not played by a
/// case.
pub const MACRO_FOLDERS: [&str; 2] = [
    "crates/vtium-config-core/src/fixes",
    "crates/vtium-config/tests/scenarios/macros",
];

/// The three kinds of task a case can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `how-do-i`: the steps of a task. Its title begins "How do I".
    HowDoI,
    /// `i-want-to`: a goal, and the steps that reach it. Its title begins
    /// "I want to".
    IWantTo,
    /// `check-if`: a lookup that changes nothing. Its title begins "Check
    /// if".
    CheckIf,
}

impl Kind {
    /// The word of the `kind` line.
    pub fn word(self) -> &'static str {
        match self {
            Kind::HowDoI => "how-do-i",
            Kind::IWantTo => "i-want-to",
            Kind::CheckIf => "check-if",
        }
    }
}

/// A display or an input device that a case connects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    /// A display's connector, or an input's name, which checks name it by.
    pub name: String,
    /// The words after `device`, as the case wrote them.
    pub spec: String,
    /// What vtium reads of the device to match it against a rule.
    pub identity: vtium_settings::Identity,
}

/// The path of the card every case's displays sit on, unless a case says
/// its card has none: the PCI address of tier 3's guest's virtio-vga, which
/// the stand-in machine's card takes too, so a rule naming a connector
/// (`connector:pci-0000:00:01.0/HDMI-A-1`) means the same on both.
pub const CARD: &str = "pci-0000:00:01.0";

/// What a `device display` line ends with for a display whose card has no
/// path, such as a virtual card: without a udev daemon, vtium can then tell
/// the display apart only by its monitor's EDID.
pub const NO_PATH: &str = "on a card with no path";

impl Device {
    /// The device that the words after `device` describe:
    /// `display CONNECTOR [MAKER:PRODUCT:SERIAL] [on a card with no path]`,
    /// its card at [`CARD`] unless it has no path, or
    /// `keyboard VENDOR:PRODUCT NAME` or `mouse VENDOR:PRODUCT NAME`, the
    /// numbers in hex.
    pub fn parse(spec: &str) -> Result<Device, String> {
        use vtium_settings::{Class, Edid, Identity};
        let hex = |s: &str| u16::from_str_radix(s, 16).map_err(|_| format!("{s} is not hex"));
        let (kind, rest) = spec.split_once(' ').unwrap_or((spec, ""));
        let rest = rest.trim();
        if kind == "display" {
            let (rest, no_path) = match rest.strip_suffix(NO_PATH) {
                Some(before) => (before.trim_end(), true),
                None => (rest, false),
            };
            let mut words = rest.split_whitespace();
            let connector = words.next().ok_or(
                "device display CONNECTOR [MAKER:PRODUCT:SERIAL] [on a card with no path]",
            )?;
            let mut identity = Identity::display();
            identity.connector = Some(connector.to_owned());
            identity.card = (!no_path).then(|| CARD.to_owned());
            if let Some(edid) = words.next() {
                let mut parts = edid.splitn(3, ':');
                let (Some(maker), Some(product), Some(serial)) =
                    (parts.next(), parts.next(), parts.next())
                else {
                    return Err("a monitor's EDID reads MAKER:PRODUCT:SERIAL".to_owned());
                };
                identity.edid = Some(Edid {
                    maker: maker.to_owned(),
                    product: hex(product.trim_start_matches("0x"))?,
                    serial: serial.to_owned(),
                });
            }
            if let Some(extra) = words.next() {
                return Err(format!(
                    "{extra} follows the EDID: a display line ends with its EDID or with {NO_PATH}"
                ));
            }
            return Ok(Device {
                name: connector.to_owned(),
                spec: spec.to_owned(),
                identity,
            });
        }
        let class = match kind {
            "keyboard" => Class::Keyboard,
            "mouse" => Class::Mouse,
            _ => return Err(format!("{kind} is not display, keyboard or mouse")),
        };
        let form = || {
            format!("device {kind} VENDOR:PRODUCT [path:PATH] [serial:VENDOR:PRODUCT:SERIAL] NAME")
        };
        let (id, mut rest) = rest.split_once(' ').ok_or_else(form)?;
        let (vendor, product) = id
            .split_once(':')
            .ok_or("an input's id reads VENDOR:PRODUCT")?;
        let mut identity = Identity::input().with_class(class);
        if class == Class::Keyboard {
            // a keyboard has keys too, as the kernel's input_id rule says
            identity = identity.with_class(Class::Key);
        }
        identity.id = Some((hex(vendor)?, hex(product)?));
        // the keys udev gives the device, before its name: its ID_PATH, and
        // its USB serial as vtium reads it, ID_VENDOR_ID, ID_MODEL_ID and
        // ID_SERIAL_SHORT
        loop {
            let (word, after) = rest.trim_start().split_once(' ').unwrap_or((rest, ""));
            if let Some(path) = word.strip_prefix("path:") {
                if path.is_empty() {
                    return Err("path: names udev's ID_PATH of the device".to_owned());
                }
                identity.path = Some(path.to_owned());
            } else if let Some(serial) = word.strip_prefix("serial:") {
                let mut parts = serial.splitn(3, ':');
                let (Some(v), Some(p), Some(s)) = (parts.next(), parts.next(), parts.next()) else {
                    return Err("a USB serial reads serial:VENDOR:PRODUCT:SERIAL".to_owned());
                };
                if s.is_empty() {
                    return Err("a USB serial reads serial:VENDOR:PRODUCT:SERIAL".to_owned());
                }
                identity.serial = Some(vtium_settings::UsbSerial {
                    vendor: hex(v)?,
                    product: hex(p)?,
                    serial: s.to_owned(),
                });
            } else {
                break;
            }
            rest = after;
        }
        let name = rest.trim();
        if name.is_empty() {
            return Err(form());
        }
        identity.name = Some(name.to_owned());
        Ok(Device {
            name: name.to_owned(),
            spec: spec.to_owned(),
            identity,
        })
    }
}

/// How the person's draft starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Draft {
    /// As a copy of the installed vtium.conf, with no `draft` line or with
    /// `draft from-installed`.
    FromInstalled,
    /// With the text of the indented lines under `draft`.
    Text(String),
}

/// One line of the steps or the checks, with its line number in the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub number: usize,
    pub entry: Entry,
}

/// What a line of the steps or the checks says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    /// A numbered step: its number, its sentence and the step it says.
    Step {
        number: usize,
        sentence: String,
        step: Step,
    },
    /// `at NAME`: the name of the point that the checks below belong to.
    At(String),
    /// `check ...`: the words after `check`, and the check they say.
    Check { text: String, check: Check },
    /// `note TEXT`: a paragraph of the help page after the step above.
    Note(String),
    /// `look-for TEXT`: what a person should see after the step above,
    /// which the maintainer judges from a picture.
    LookFor(String),
}

/// The three parts of a case, in Gherkin's structure, and the case's head
/// before them. Each part begins with a line that holds only its heading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    /// Before `Given`: the kind, the title and the help's prose.
    Head,
    /// `Given`, the preconditions: the machine before the first step.
    Given,
    /// `When`, steps: what the person does, in order.
    When,
    /// `Then`, expected results: the checks after the steps above it, or
    /// at the start when it follows `Given`.
    Then,
}

impl Part {
    /// The part whose heading `line` is.
    fn heading(line: &str) -> Option<Part> {
        match line {
            "Given" => Some(Part::Given),
            "When" => Some(Part::When),
            "Then" => Some(Part::Then),
            _ => None,
        }
    }

    /// The part a line that begins with `verb` belongs to, other than a
    /// numbered step, which belongs under `When`.
    fn of(verb: &str) -> Option<Part> {
        Some(match verb {
            "kind" | "title" | "intro" | "see" | "waits-for" => Part::Head,
            "terminal" | "head" | "session" | "file" | "frit" | "font" | "device" | "draft" => {
                Part::Given
            }
            "note" => Part::When,
            "at" | "check" | "look-for" => Part::Then,
            _ => return None,
        })
    }

    /// Where the lines of this part go, for the message of one that is
    /// elsewhere.
    fn place(self) -> &'static str {
        match self {
            Part::Head => "come before Given",
            Part::Given => "belong under Given",
            Part::When => "belong under When",
            Part::Then => "belong under Then",
        }
    }
}

impl Case {
    /// Reads the case named `name` from its file's text. A line that does
    /// not read fails the case with `name:LINE:` and what the line should
    /// hold.
    ///
    /// The case's head comes first, then its three parts. `Given` comes
    /// once, before the first `When`. Each `When` holds one step or more,
    /// with their notes, and a `Then` may follow it. A `Then` may also
    /// follow `Given`, for the checks at the start.
    pub fn parse(name: &str, text: &str) -> Result<Case, String> {
        let mut case = Case {
            name: name.to_owned(),
            kind: Kind::HowDoI,
            title: String::new(),
            intro: Vec::new(),
            see: Vec::new(),
            waits_for: None,
            terminal: (100, 30),
            head: "console".to_owned(),
            away: false,
            files: Vec::new(),
            fonts: Vec::new(),
            devices: Vec::new(),
            draft: Draft::FromInstalled,
            lines: Vec::new(),
            macros: Vec::new(),
        };
        // the block an indented line belongs to: a file's text, the
        // draft's, or the new text of an edit in another editor, by the
        // index of its step's line
        enum Block {
            None,
            File(usize),
            Draft,
            Edit(usize),
        }
        let mut block = Block::None;
        let mut kind = None;
        let mut part = Part::Head;
        let mut steps = 0usize;
        // the line of the latest When, and the steps under it
        let mut when = (0usize, 0usize);
        for (n, line) in text.lines().enumerate() {
            let n = n + 1;
            let fail = |why: &str| format!("{name}:{n}: {why}");
            // the plan writes its fields tab-separated
            if line.contains('\t') {
                return Err(fail("a case holds no tab; indent with four spaces"));
            }
            if let Some(body) = line.strip_prefix("    ") {
                let text = match block {
                    Block::File(i) => case.files.get_mut(i).map(|(_, t)| t),
                    Block::Draft => match &mut case.draft {
                        Draft::Text(t) => Some(t),
                        Draft::FromInstalled => None,
                    },
                    Block::Edit(i) => match case.lines.get_mut(i).map(|l| &mut l.entry) {
                        Some(Entry::Step {
                            step: Step::Edit(t) | Step::EditAsText { text: t, .. },
                            ..
                        }) => Some(t),
                        _ => None,
                    },
                    Block::None => None,
                };
                let text = text.ok_or_else(|| {
                    fail("an indented line belongs under a file, frit or draft line, an edit in another editor, or an edit as text")
                })?;
                text.push_str(body);
                text.push('\n');
                continue;
            }
            block = Block::None;
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(next) = Part::heading(line) {
                let ok = match next {
                    Part::Given => part == Part::Head,
                    Part::When => matches!(part, Part::Given | Part::Then),
                    Part::Then => part == Part::Given || part == Part::When && when.1 > 0,
                    Part::Head => false,
                };
                if !ok {
                    return Err(fail(match next {
                        Part::Given => "Given comes once, after the case's head",
                        Part::When if part == Part::When => {
                            "a When follows Given or a Then; the steps of one When go under one heading"
                        }
                        Part::When => "When follows Given",
                        _ if part == Part::When => "a When holds a numbered step before its Then",
                        _ => "Then follows Given or a When",
                    }));
                }
                if next == Part::When {
                    when = (n, 0);
                }
                part = next;
                continue;
            }
            // a numbered step: "3. Choose New."
            if let Some((num, sentence)) = line.split_once(". ")
                && let Ok(num) = num.parse::<usize>()
            {
                if part != Part::When {
                    return Err(fail("a numbered step belongs under When"));
                }
                steps += 1;
                when.1 += 1;
                if num != steps {
                    return Err(fail(&format!("step {num} should be step {steps}")));
                }
                let sentence = sentence.trim();
                let step = Step::parse(sentence).map_err(|e| fail(&e))?;
                if matches!(step, Step::Edit(_) | Step::EditAsText { .. }) {
                    block = Block::Edit(case.lines.len());
                }
                case.lines.push(Line {
                    number: n,
                    entry: Entry::Step {
                        number: num,
                        sentence: sentence.to_owned(),
                        step,
                    },
                });
                continue;
            }
            let (verb, rest) = line.split_once(' ').unwrap_or((line, ""));
            let rest = rest.trim();
            let Some(own) = Part::of(verb) else {
                return Err(fail(&format!("an unknown line {verb}")));
            };
            if own != part {
                return Err(fail(&format!("{verb} lines {}", own.place())));
            }
            match verb {
                "kind" => {
                    if kind.is_some() {
                        return Err(fail("a case has one kind line"));
                    }
                    kind = Some(match rest {
                        "how-do-i" => Kind::HowDoI,
                        "i-want-to" => Kind::IWantTo,
                        "check-if" => Kind::CheckIf,
                        _ => return Err(fail("kind how-do-i, i-want-to or check-if")),
                    });
                }
                "title" => rest.clone_into(&mut case.title),
                "intro" => case.intro.push(rest.to_owned()),
                "see" => case.see.push(rest.to_owned()),
                "waits-for" => case.waits_for = Some(rest.to_owned()),
                "terminal" => {
                    case.terminal = size(rest).ok_or_else(|| fail("terminal COLSxROWS"))?;
                }
                "head" => rest.clone_into(&mut case.head),
                "session" => {
                    case.away = match rest {
                        "console" => false,
                        "away" => true,
                        _ => return Err(fail("session console, or session away")),
                    };
                }
                "file" => {
                    case.files
                        .push((under_root(rest).map_err(|e| fail(&e))?, String::new()));
                    block = Block::File(case.files.len() - 1);
                }
                "frit" => {
                    let path =
                        under_root(&format!("etc/fonts/{rest}.vtfrit")).map_err(|e| fail(&e))?;
                    case.files.push((path, String::new()));
                    block = Block::File(case.files.len() - 1);
                }
                "font" => {
                    let (path, cell) = rest.split_once(' ').ok_or_else(|| fail("font PATH WxH"))?;
                    let (w, h) = size(cell).ok_or_else(|| fail("a font's cell reads WxH"))?;
                    let (Ok(w @ 1..=64), Ok(h @ 3..=255)) = (u8::try_from(w), u8::try_from(h))
                    else {
                        return Err(fail(
                            "a font's cell is 1 to 64 pixels wide and 3 to 255 high",
                        ));
                    };
                    case.fonts
                        .push((under_root(path).map_err(|e| fail(&e))?, (w, h)));
                }
                "device" => case
                    .devices
                    .push(Device::parse(rest).map_err(|e| fail(&e))?),
                "draft" => match rest {
                    "from-installed" => case.draft = Draft::FromInstalled,
                    "" => {
                        case.draft = Draft::Text(String::new());
                        block = Block::Draft;
                    }
                    _ => {
                        return Err(fail(
                            "draft from-installed, or draft with the text indented below",
                        ));
                    }
                },
                "at" => case.lines.push(Line {
                    number: n,
                    entry: Entry::At(rest.to_owned()),
                }),
                "check" => {
                    let check = Check::parse(rest).map_err(|e| fail(&e))?;
                    case.lines.push(Line {
                        number: n,
                        entry: Entry::Check {
                            text: rest.to_owned(),
                            check,
                        },
                    });
                }
                _ => {
                    // a note follows a step of its When, and what a person
                    // should see follows a step
                    let after = if verb == "note" { when.1 } else { steps };
                    if after == 0 {
                        return Err(fail(&format!("a {verb} line follows a step")));
                    }
                    let entry = if verb == "note" {
                        Entry::Note(rest.to_owned())
                    } else {
                        Entry::LookFor(rest.to_owned())
                    };
                    case.lines.push(Line { number: n, entry });
                }
            }
        }
        case.kind = kind.ok_or_else(|| format!("{name}: a case needs a kind line"))?;
        let opening = match case.kind {
            Kind::HowDoI => "How do I ",
            Kind::IWantTo => "I want to ",
            Kind::CheckIf => "Check if ",
        };
        if !case.title.starts_with(opening) {
            return Err(format!(
                "{name}: the title of a {} case begins {opening:?}",
                case.kind.word()
            ));
        }
        if steps == 0 {
            return Err(format!("{name}: a case needs numbered steps, under When"));
        }
        if part == Part::When && when.1 == 0 {
            return Err(format!("{name}:{}: a When holds a numbered step", when.0));
        }
        // an edit in another editor saves a file, so it needs its text
        if let Some(edit) = case
            .lines
            .iter()
            .find(|l| matches!(&l.entry, Entry::Step { step: Step::Edit(t), .. } if t.is_empty()))
        {
            return Err(format!(
                "{name}:{}: an edit in another editor holds vtium.conf's new text, indented below it",
                edit.number
            ));
        }
        // so does an edit as text, which the person's editor saves
        if let Some(edit) = case.lines.iter().find(|l| {
            matches!(&l.entry, Entry::Step { step: Step::EditAsText { text, .. }, .. } if text.is_empty())
        }) {
            return Err(format!(
                "{name}:{}: an edit as text holds the text the person leaves in the editor, indented below it",
                edit.number
            ));
        }
        Ok(case)
    }

    /// Reads the macro of each `Play the macro NAME.` step from the
    /// checkout whose top is `repo`: the file `NAME.vtmacro` in one of
    /// [`MACRO_FOLDERS`]. A name that no folder holds, or that two hold,
    /// fails the case at the step's line, naming the name and the folders.
    pub fn read_macros(&mut self, repo: &Path) -> Result<(), String> {
        for line in &self.lines {
            let Entry::Step {
                step: Step::Play(name),
                ..
            } = &line.entry
            else {
                continue;
            };
            if self.macros.iter().any(|(n, _)| n == name) {
                continue;
            }
            let fail = |why: String| format!("{}:{}: {why}", self.name, line.number);
            let found: Vec<std::path::PathBuf> = MACRO_FOLDERS
                .iter()
                .map(|folder| repo.join(folder).join(format!("{name}.vtmacro")))
                .filter(|path| path.is_file())
                .collect();
            let path = match found.as_slice() {
                [path] => path,
                [] => {
                    return Err(fail(format!(
                        "no macro is named {name}: none of {} holds {name}.vtmacro",
                        MACRO_FOLDERS.join(" and ")
                    )));
                }
                _ => {
                    return Err(fail(format!(
                        "the macro {name} is ambiguous: both {} hold {name}.vtmacro",
                        MACRO_FOLDERS.join(" and ")
                    )));
                }
            };
            let text = std::fs::read_to_string(path)
                .map_err(|e| fail(format!("{}: {e}", path.display())))?;
            self.macros.push((name.clone(), text));
        }
        Ok(())
    }
}

/// `COLSxROWS` or `WxH` as two numbers.
fn size(s: &str) -> Option<(u16, u16)> {
    let (a, b) = s.split_once('x')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

/// A path under the machine's root, which neither starts at `/` nor
/// climbs out with `..`.
fn under_root(path: &str) -> Result<String, String> {
    let ok = !path.is_empty()
        && Path::new(path)
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)));
    if ok {
        Ok(path.to_owned())
    } else {
        Err(format!(
            "{path} is not a path under the root, such as etc/vtium.conf"
        ))
    }
}

/// Reads every case under `cases`, a folder for each type of task, sorted
/// by name. `repo` is the top of the repository, where a `see` line's page
/// and a played macro live. A `see` line must name a case of the folder or
/// a page that exists, and each case reads the macros it plays
/// ([`Case::read_macros`]).
pub fn read_all(cases: &Path, repo: &Path) -> Result<Vec<Case>, String> {
    let list = |dir: &Path| -> Result<Vec<std::path::PathBuf>, String> {
        let mut paths = std::fs::read_dir(dir)
            .and_then(|entries| {
                entries
                    .map(|e| e.map(|e| e.path()))
                    .collect::<Result<Vec<_>, _>>()
            })
            .map_err(|e| format!("{}: {e}", dir.display()))?;
        paths.sort();
        Ok(paths)
    };
    let mut found = Vec::new();
    for folder in list(cases)? {
        if !folder.is_dir() {
            if folder.extension().is_some_and(|x| x == "case") {
                return Err(format!(
                    "{} is not in a folder: each case lives in the folder of its type of task",
                    folder.display()
                ));
            }
            continue;
        }
        for path in list(&folder)? {
            if path.extension().is_none_or(|x| x != "case") {
                continue;
            }
            let (Some(folder), Some(stem)) = (
                folder.file_name().and_then(|f| f.to_str()),
                path.file_stem().and_then(|f| f.to_str()),
            ) else {
                return Err(format!("{} is not named in UTF-8", path.display()));
            };
            let text =
                std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let mut case = Case::parse(&format!("{folder}/{stem}"), &text)?;
            case.read_macros(repo)?;
            found.push((case, text));
        }
    }
    found.sort_by(|(a, _), (b, _)| a.name.cmp(&b.name));
    let names: Vec<&str> = found.iter().map(|(c, _)| c.name.as_str()).collect();
    for (case, text) in &found {
        for (n, line) in text.lines().enumerate() {
            let Some(target) = line.trim().strip_prefix("see ") else {
                continue;
            };
            let target = target.trim();
            let exists = if target.ends_with(".md") {
                under_root(target).is_ok() && repo.join(target).is_file()
            } else {
                names.contains(&target)
            };
            if !exists {
                return Err(format!(
                    "{}:{}: see {target}: no such case or page",
                    case.name,
                    n + 1
                ));
            }
        }
    }
    Ok(found.into_iter().map(|(c, _)| c).collect())
}
