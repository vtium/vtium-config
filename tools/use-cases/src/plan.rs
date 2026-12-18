//! A case's plan: the machine's files written out in full, the steps as
//! macro lines, checks that the screen offers a key with its label, shell
//! commands and restarts of vtium, a program's request for a grid, an
//! edit of vtium.conf in another editor, the checks at the step each follows,
//! and the points a person must look at. A macro line in a plan acts: the
//! plan makes no check of the case a macro step, and the runner judges
//! each check. A played macro's `Expect At` lines pass through as points
//! the player waits for.

use std::path::Path;

use crate::case::{Case, Device, Draft, Entry, Kind};
use crate::check::Check;
use crate::step::Step;

/// Where the machine's root lies. A case names its files under `ROOT`:
/// `ROOT/etc` is vtium's folder of configuration, and the rest of `ROOT`
/// is a folder of root's own for the fonts and other files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Root {
    /// What `ROOT/etc` names: `/etc/vtium` in tier 3's guest.
    pub etc: String,
    /// What the rest of `ROOT` names.
    pub rest: String,
}

/// A case's plan, which both runners play.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// The case's name, such as `looks/create-a-new-look`.
    pub case: String,
    pub kind: Kind,
    pub title: String,
    pub waits_for: Option<String>,
    pub terminal: (u16, u16),
    pub head: String,
    /// Whether vtium-config runs away from the console, as the case's
    /// `session away` says: in a terminal that is no console of vtium.
    pub away: bool,
    /// The machine's files, by their full path, with their text: the
    /// case's files and frits, and its fonts written in BDF.
    pub files: Vec<(String, String)>,
    pub draft: Draft,
    pub devices: Vec<Device>,
    /// Where the case starts: at the shell, or in vtium-config.
    pub starts: Start,
    /// The checks at the start, before the first step.
    pub start: Vec<PlanCheck>,
    pub steps: Vec<PlanStep>,
}

/// Where a case starts. A task done at the shell starts there, with no
/// vtium-config open. A runner opens vtium-config before the first step
/// only for a case whose first step is in the TUI, so the step plays on
/// the screen vtium-config opened on. A later step in the TUI opens
/// vtium-config where it does not run, as the person would start it
/// again.
///
/// References:
/// - ADR-1518 D3: the runner reads the screen vtium-config opened on
///   before the first step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    /// At the shell: the first step runs a command, restarts vtium or
    /// logs out of the console.
    Shell,
    /// In vtium-config, open on its first screen: the first step presses
    /// a key or plays a macro line.
    Tui,
}

impl Start {
    /// Where a case whose first step does `first` starts.
    fn of(first: Option<&Action>) -> Start {
        match first {
            Some(Action::Offered { .. } | Action::Macro(_)) => Start::Tui,
            _ => Start::Shell,
        }
    }

    /// The word the plan writes for it: `shell` or `tui`.
    pub fn word(self) -> &'static str {
        match self {
            Start::Shell => "shell",
            Start::Tui => "tui",
        }
    }
}

/// One step of a plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanStep {
    /// The step's number in the case.
    pub number: usize,
    /// The step's line in the case file.
    pub line: usize,
    /// The step's sentence, as the case words it.
    pub sentence: String,
    /// What the runner does for the step, in order.
    pub actions: Vec<Action>,
    /// The checks after the step.
    pub checks: Vec<PlanCheck>,
    /// What a person should see after the step, for the picture page.
    pub look_for: Vec<String>,
}

/// What a runner does for a step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// A check that the screen offers a key with a label, as the action
    /// bar shows it, `[KEY] Label`: the runner reads the latest screen the
    /// player wrote and fails the step, naming the key and the label, when
    /// the screen's words, read with one space between each, do not hold
    /// it. The step's next action presses the key.
    Offered {
        /// The key as the bar shows it, such as `Ctrl+S`.
        key: String,
        /// The label as the bar shows it, with a capital, such as `Save`.
        label: String,
    },
    /// A line of a macro, which the player plays in the TUI.
    Macro(String),
    /// A command, which the session's shell runs as the person.
    Command(String),
    /// A restart of vtium, which then reads the installed files again.
    Restart,
    /// The session on the console ends, as the person logs out, and a new
    /// login starts there. vtium reads the installed files again first
    /// where a Save away from the console told it they wait for the next
    /// session.
    Login,
    /// A program on the console asks for a grid of `cols` columns and
    /// `rows` rows: it writes XTWINOPS 8, `CSI 8 ; ROWS ; COLS t`, on the
    /// console's terminal, which vtium grants only while
    /// `allow-window-ops` is on.
    Grid { cols: u16, rows: u16 },
    /// Another editor saves the file at `path`, the installed vtium.conf,
    /// with `text`, while vtium-config holds what it shows. On a real
    /// machine root owns the file, so the editor runs as root.
    Edit { path: String, text: String },
    /// The text the person leaves in their editor when the next key runs
    /// it from vtium-config on vtium.conf: the runner has the editor save
    /// the file it is given with `text`, as a person edits it and quits.
    Editor { text: String },
    /// A wait until the console shows the trial of the new configuration
    /// that a Save or an Install in the step before started: vtium has
    /// drawn the trial's countdown, and the screen vtium-config drew says
    /// that the console runs the new configuration (ADR-1401 D12).
    Trial,
    /// A key pressed on the console's keyboard, as the case names it, such
    /// as `k`: vtium reads it itself, so it answers a trial, and it reaches
    /// no session while the trial runs.
    Console(String),
}

impl Action {
    /// Whether the action happens at the console's keyboard, not in
    /// vtium-config or at the shell.
    pub fn on_console(&self) -> bool {
        matches!(self, Action::Trial | Action::Console(_))
    }
}

/// A check in a plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanCheck {
    /// The check's line in the case file, 0 for a check the plan adds.
    pub line: usize,
    /// The name of the point it belongs to, from the case's `at` line.
    pub at: String,
    /// The words after `check`, with `ROOT` replaced, in the check's one
    /// form: its words one space apart, however the case spaced them, so
    /// each runner reads the same text. Tier 3's runner matches the whole
    /// text of some checks, where the stand-in runner reads the words.
    pub text: String,
    pub check: Check,
}

impl Root {
    /// Where the file at `path` under the machine's root lies.
    fn resolve(&self, path: &str) -> String {
        let etc = self.etc.trim_end_matches('/');
        let rest = self.rest.trim_end_matches('/');
        match path.strip_prefix("etc") {
            Some("") => etc.to_owned(),
            Some(under) if under.starts_with('/') => format!("{etc}{under}"),
            _ => format!("{rest}/{path}"),
        }
    }

    /// `text` with each `ROOT` replaced by the folder it names: `ROOT/etc`
    /// by vtium's folder of configuration, and any other `ROOT` by the
    /// rest of the root. A word that only begins with ROOT, such as
    /// ROOTS, stays as it is.
    fn substitute(&self, text: &str) -> String {
        let word = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
        let etc = self.etc.trim_end_matches('/');
        let rest = self.rest.trim_end_matches('/');
        let mut out = String::with_capacity(text.len());
        let mut tail = text;
        while let Some(at) = tail.find("ROOT") {
            let (before, from) = tail.split_at(at);
            out.push_str(before);
            let after = &from[4..];
            let glued = before.chars().next_back().is_some_and(word)
                || after.chars().next().is_some_and(word);
            if glued {
                out.push_str("ROOT");
                tail = after;
            } else if let Some(under) = after
                .strip_prefix("/etc")
                .filter(|u| !u.chars().next().is_some_and(word))
            {
                out.push_str(etc);
                tail = under;
            } else {
                out.push_str(rest);
                tail = after;
            }
        }
        out.push_str(tail);
        out
    }

    /// Whether both folders are full paths that do not climb with `..`.
    fn is_full(&self) -> bool {
        [&self.etc, &self.rest].iter().all(|p| {
            let path = Path::new(p.as_str());
            path.is_absolute()
                && path.components().all(|c| {
                    matches!(
                        c,
                        std::path::Component::RootDir | std::path::Component::Normal(_)
                    )
                })
        })
    }
}

impl Plan {
    /// The plan of `case` on a machine whose root lies at `root`.
    pub fn of(case: &Case, root: &Root) -> Result<Plan, String> {
        if !root.is_full() {
            return Err(format!(
                "the root's folders {} and {} must each be a full path",
                root.etc, root.rest
            ));
        }
        let name = &case.name;
        let mut files: Vec<(String, String)> = case
            .files
            .iter()
            .map(|(path, text)| (root.resolve(path), root.substitute(text)))
            .collect();
        files.extend(
            case.fonts
                .iter()
                .map(|(path, cell)| (root.resolve(path), bdf(*cell))),
        );
        let draft = match &case.draft {
            Draft::FromInstalled => Draft::FromInstalled,
            Draft::Text(text) => Draft::Text(root.substitute(text)),
        };
        let mut start = Vec::new();
        let mut steps: Vec<PlanStep> = Vec::new();
        // the name of the point the next checks belong to, which a step
        // ends
        let mut at: Option<String> = None;
        for line in &case.lines {
            let fail = |why: &str| format!("{name}:{}: {why}", line.number);
            match &line.entry {
                Entry::Step {
                    number,
                    sentence,
                    step,
                } => {
                    at = None;
                    let actions = actions(step, root, &case.macros).map_err(|e| fail(&e))?;
                    if actions.first().is_some_and(Action::on_console) {
                        ends_a_save(steps.last()).map_err(|e| fail(&e))?;
                    }
                    steps.push(PlanStep {
                        number: *number,
                        line: line.number,
                        sentence: sentence.clone(),
                        actions,
                        checks: Vec::new(),
                        look_for: Vec::new(),
                    });
                }
                Entry::At(name) => at = Some(name.clone()),
                Entry::Check { text, .. } => {
                    let check = Check::parse(&root.substitute(text)).map_err(|e| fail(&e))?;
                    let check = PlanCheck {
                        line: line.number,
                        at: at.clone().unwrap_or_else(|| match steps.last() {
                            Some(s) => format!("after step {}", s.number),
                            None => "the start".to_owned(),
                        }),
                        text: check.to_string(),
                        check,
                    };
                    match steps.last_mut() {
                        Some(s) => s.checks.push(check),
                        None => start.push(check),
                    }
                }
                Entry::LookFor(text) => {
                    let step = steps
                        .last_mut()
                        .ok_or_else(|| fail("a look-for line follows a step"))?;
                    step.look_for.push(text.clone());
                }
                Entry::Note(_) => {}
            }
        }
        // a lookup changes nothing, whatever its own checks say
        if case.kind == Kind::CheckIf {
            let last = steps
                .last_mut()
                .ok_or_else(|| format!("{name}: a case needs numbered steps"))?;
            last.checks.push(PlanCheck {
                line: 0,
                at: "the end, against the start".to_owned(),
                text: "nothing changed".to_owned(),
                check: Check::Unchanged,
            });
        }
        let starts = Start::of(steps.first().and_then(|s| s.actions.first()));
        Ok(Plan {
            case: name.clone(),
            kind: case.kind,
            title: case.title.clone(),
            waits_for: case.waits_for.clone(),
            terminal: case.terminal,
            head: case.head.clone(),
            away: case.away,
            files,
            draft,
            devices: case.devices.clone(),
            starts,
            start,
            steps,
        })
    }

    /// Writes the plan into the folder `dir`: `plan.tsv`, the machine's
    /// files under `machine/` at their full paths, the draft's text in
    /// `draft` when the case gives one, and the new text of each edit in
    /// another editor, or of each edit as text, in `edits/N`, N being its
    /// step's number.
    pub fn write(&self, dir: &Path) -> Result<(), String> {
        let fail = |what: &Path, e: std::io::Error| format!("{}: {e}", what.display());
        let mut rows: Vec<Vec<String>> = Vec::new();
        let mut row = |fields: &[&str]| rows.push(fields.iter().map(|f| (*f).to_owned()).collect());
        row(&["plan", "1"]);
        row(&["case", &self.case]);
        row(&["kind", self.kind.word()]);
        row(&["title", &self.title]);
        if let Some(waits) = &self.waits_for {
            row(&["waits-for", waits]);
        }
        row(&[
            "terminal",
            &format!("{}x{}", self.terminal.0, self.terminal.1),
        ]);
        row(&["head", &self.head]);
        if self.away {
            row(&["session", "away"]);
        }
        row(&["starts", self.starts.word()]);
        for (path, _) in &self.files {
            row(&["file", path]);
        }
        for device in &self.devices {
            row(&["device", &device.spec]);
        }
        row(&[
            "draft",
            match self.draft {
                Draft::FromInstalled => "from-installed",
                Draft::Text(_) => "draft",
            },
        ]);
        let check = |row: &mut dyn FnMut(&[&str]), step: &str, c: &PlanCheck| {
            row(&["check", step, &c.line.to_string(), &c.at, &c.text]);
        };
        for c in &self.start {
            check(&mut row, "0", c);
        }
        for step in &self.steps {
            let n = step.number.to_string();
            row(&["step", &n, &step.line.to_string(), &step.sentence]);
            for action in &step.actions {
                match action {
                    Action::Offered { key, label } => row(&["offered", &n, key, label]),
                    Action::Macro(line) => row(&["macro", &n, line]),
                    Action::Command(command) => row(&["command", &n, command]),
                    Action::Restart => row(&["restart", &n]),
                    Action::Login => row(&["login", &n]),
                    Action::Grid { cols, rows } => row(&["grid", &n, &format!("{cols}x{rows}")]),
                    // the text, which spans lines, goes in a file of its own
                    Action::Edit { path, .. } => row(&["edit", &n, path]),
                    Action::Editor { .. } => row(&["editor", &n]),
                    Action::Trial => row(&["trial", &n]),
                    Action::Console(key) => row(&["console", &n, key]),
                }
            }
            for c in &step.checks {
                check(&mut row, &n, c);
            }
            for text in &step.look_for {
                row(&["look-for", &n, text]);
            }
        }
        let mut tsv = String::new();
        for fields in &rows {
            if let Some(bad) = fields.iter().find(|f| f.contains(['\t', '\n', '\r'])) {
                return Err(format!(
                    "{}: {bad:?} holds a tab or a line break, which a plan cannot",
                    self.case
                ));
            }
            tsv.push_str(&fields.join("\t"));
            tsv.push('\n');
        }
        // the plan's own files go, so no file of an earlier plan stays
        let machine = dir.join("machine");
        let edits = dir.join("edits");
        for old in [&machine, &edits, &dir.join("draft"), &dir.join("plan.tsv")] {
            let gone = if old.is_dir() {
                std::fs::remove_dir_all(old)
            } else {
                std::fs::remove_file(old)
            };
            match gone {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(fail(old, e)),
                _ => {}
            }
        }
        for (path, text) in &self.files {
            let to = machine.join(path.trim_start_matches('/'));
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent).map_err(|e| fail(parent, e))?;
            }
            std::fs::write(&to, text).map_err(|e| fail(&to, e))?;
        }
        std::fs::create_dir_all(dir).map_err(|e| fail(dir, e))?;
        if let Draft::Text(text) = &self.draft {
            let to = dir.join("draft");
            std::fs::write(&to, text).map_err(|e| fail(&to, e))?;
        }
        for step in &self.steps {
            for action in &step.actions {
                if let Action::Edit { text, .. } | Action::Editor { text } = action {
                    std::fs::create_dir_all(&edits).map_err(|e| fail(&edits, e))?;
                    let to = edits.join(step.number.to_string());
                    std::fs::write(&to, text).map_err(|e| fail(&to, e))?;
                }
            }
        }
        let to = dir.join("plan.tsv");
        std::fs::write(&to, tsv).map_err(|e| fail(&to, e))
    }
}

/// Whether a step whose actions start on the console may follow `before`:
/// a Save or an Install in `before` tries the new configuration on the
/// console and goes on until the console's key ends the trial, so
/// `before` ends with a macro line or a command, and has no checks, which
/// would read a moment in the middle of the trial.
///
/// References:
/// - ADR-1401 D12: the trial, which only a key at the machine keeps.
/// - ADR-1516, its note of 2026-12-08: a case keeps a trial through a step
///   of its own.
fn ends_a_save(before: Option<&PlanStep>) -> Result<(), String> {
    let Some(before) = before.filter(|b| {
        matches!(
            b.actions.last(),
            Some(Action::Macro(_) | Action::Command(_))
        )
    }) else {
        return Err(
            "a key on the console follows a step that saves or installs, whose trial it answers"
                .to_owned(),
        );
    };
    match before.checks.first() {
        Some(c) => Err(format!(
            "the check on line {} reads a moment in the middle of a trial: step {} goes on until the key on the console ends it, so its checks follow the key",
            c.line, before.number
        )),
        None => Ok(()),
    }
}

/// `s` as a label of a macro step, which the macro format checks.
fn label(s: &str) -> Result<vtium_config_macro::Label, String> {
    vtium_config_macro::Label::new(s).ok_or_else(|| {
        format!("{s:?} cannot be a label of a macro: a label is 1 to 256 characters with one space between words")
    })
}

/// What the runner does for `step`, `macros` being the macros the case
/// plays, by name, with their text.
///
/// References:
/// - ADR-1516 D3: the table of what each sentence becomes.
/// - ADR-1518 D3: a `Press` step that names a label checks the label in
///   the runner, which plays the key only when the screen offers it, and
///   a step plays a macro by its name.
fn actions(step: &Step, root: &Root, macros: &[(String, String)]) -> Result<Vec<Action>, String> {
    use vtium_config_macro::{Pause, Step as Macro, Text};
    let line = |m: Macro| Action::Macro(m.to_string());
    Ok(match step {
        Step::Tab(name) => vec![line(Macro::Click(label(name)?))],
        Step::Choose(l) => vec![line(Macro::Choose(label(l)?))],
        Step::Highlight(l) => vec![line(Macro::Click(label(l)?))],
        // the keys bring the box into sight, and the mouse clicks it
        Step::Pick(l) => vec![
            line(Macro::Click(label(l)?)),
            line(Macro::ClickMouse(label(l)?)),
        ],
        Step::Set { field, value } => vec![line(Macro::ChooseFor {
            value: label(value)?,
            field: label(field)?,
        })],
        Step::Erase => vec![line(Macro::Erase)],
        Step::Type(text) => {
            let text =
                Text::new(text).ok_or_else(|| format!("{text:?} cannot be typed by a macro"))?;
            vec![line(Macro::Type(text))]
        }
        Step::Press { key, label: shown } => {
            let mut out = Vec::new();
            if let Some(shown) = shown {
                // the action bar shows a key in brackets, its label
                // capitalized: [y] Yes
                let mut chars = shown.chars();
                let capital: String = chars
                    .next()
                    .map(|c| c.to_uppercase().chain(chars).collect())
                    .unwrap_or_default();
                let key = key.replace('-', "+");
                // the runner reads the screen's words with one space
                // between each, as the macro format reads a label
                label(&format!("[{key}] {capital}"))?;
                out.push(Action::Offered {
                    key,
                    label: capital,
                });
            }
            out.push(line(press(key)?));
            out
        }
        Step::Wait(seconds) => {
            let pause = Pause::from_millis(u32::from(*seconds) * 1000)
                .ok_or_else(|| format!("a wait of {seconds} s is longer than a macro's pause"))?;
            vec![line(Macro::Sleep(pause))]
        }
        // a key on the console answers the trial the step before started,
        // so it waits until the console shows it, as a person does
        Step::Console { key, .. } => vec![Action::Trial, Action::Console(key.clone())],
        Step::Run(command) => vec![Action::Command(root.substitute(command))],
        Step::Restart => vec![Action::Restart],
        Step::Login => vec![Action::Login],
        Step::Grid { cols, rows } => vec![Action::Grid {
            cols: *cols,
            rows: *rows,
        }],
        Step::Edit(text) => vec![Action::Edit {
            path: root.resolve("etc/vtium.conf"),
            text: root.substitute(text),
        }],
        // the label check, then the editor's text, then the key that runs
        // the editor
        Step::EditAsText { key, text } => {
            let key = key.replace('-', "+");
            let shown = "Edit as text".to_owned();
            label(&format!("[{key}] {shown}"))?;
            vec![
                Action::Offered {
                    key: key.clone(),
                    label: shown,
                },
                Action::Editor {
                    text: root.substitute(text),
                },
                line(press(&key)?),
            ]
        }
        Step::Play(name) => {
            let (_, text) = macros.iter().find(|(n, _)| n == name).ok_or_else(|| {
                format!("the macro {name} was not read: a case reads its macros from a checkout")
            })?;
            played(name, text)?
        }
    })
}

/// The macro lines that play the macro `name` whose text is `text`: each
/// of its steps that acts, as the macro format writes it, so the plan
/// carries the macro as it stands and the runner plays its lines as it
/// plays any other. A runner plays live from its first line, so the
/// macro's own `Set Live` is left out. A fix whose text holds a
/// placeholder, such as `{look}`, is refused: vtium-config fills it from
/// the problem the fix answers, and no case plays such a fix yet.
///
/// References:
/// - ADR-1518 D3: a step plays a macro file by its name, so a macro that a
///   fix, a help page or a demonstration plays is tested as it stands.
/// - ADR-1208 D11: a fix's placeholder, which its problem fills.
fn played(name: &str, text: &str) -> Result<Vec<Action>, String> {
    use vtium_config_macro::Step as Macro;
    let parsed = vtium_config_macro::parse(text)
        .map_err(|e| format!("the macro {name} does not parse: {e}"))?;
    let mut out = Vec::new();
    for step in parsed.steps() {
        if !step.acts() || matches!(step, Macro::SetLive) {
            continue;
        }
        let line = step.to_string();
        if let Some(at) = placeholder(&line) {
            return Err(format!(
                "the macro {name} holds the placeholder {at}, which vtium-config fills from the problem a fix answers; a case cannot fill it"
            ));
        }
        out.push(Action::Macro(line));
    }
    if out.is_empty() {
        return Err(format!("the macro {name} has no step that acts"));
    }
    Ok(out)
}

/// The first placeholder in a macro line, a name of lowercase letters and
/// hyphens in braces, as a fix writes `{look}` or `{font-set}`.
fn placeholder(line: &str) -> Option<&str> {
    let mut rest = line;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        if let Some(close) = after.find('}') {
            let inner = &after[..close];
            if !inner.is_empty() && inner.chars().all(|c| c.is_ascii_lowercase() || c == '-') {
                return Some(&rest[open..open + close + 2]);
            }
        }
        rest = after;
    }
    None
}

/// The macro step that presses the key a case names, such as `Esc`, `y`,
/// `PgDn` or `Ctrl-C`. The macro format's own parser reads the key, so a
/// key that a macro cannot press fails here.
fn press(key: &str) -> Result<vtium_config_macro::Step, String> {
    let name = match key {
        "PgUp" => "PageUp".to_owned(),
        "PgDn" => "PageDown".to_owned(),
        k if k.chars().count() > 1 => k.replace('-', "+"),
        k => k.to_owned(),
    };
    let not = |why: String| format!("a macro cannot press {key}: {why}");
    let parsed = vtium_config_macro::parse(&name).map_err(|e| not(e.message().to_owned()))?;
    match parsed.steps() {
        [step @ vtium_config_macro::Step::Key(_)] => Ok(step.clone()),
        _ => Err(not("it is not a key".to_owned())),
    }
}

/// A bitmap font in BDF whose cell is `w` by `h` pixels and whose
/// printable ASCII characters are each a box, so every glyph has ink.
fn bdf((w, h): (u8, u8)) -> String {
    let (w, h) = (u32::from(w), u32::from(h));
    // each row is whole bytes, the glyph's pixels in its high bits
    let bits = w.div_ceil(8) * 8;
    let digits = (bits / 4) as usize;
    let pixel = |x: u32| 1u64 << (bits - 1 - x);
    let full = format!("{:0digits$X}", (0..w).map(pixel).sum::<u64>());
    let edge = format!("{:0digits$X}", pixel(0) | pixel(w - 1));
    let mut out = format!(
        "STARTFONT 2.1\nFONT -vtium-usecase-medium-r-normal--{h}-{h}0-75-75-c-{w}0-iso10646-1\nSIZE {h} 75 75\nFONTBOUNDINGBOX {w} {h} 0 -2\nSTARTPROPERTIES 2\nFONT_ASCENT {}\nFONT_DESCENT 2\nENDPROPERTIES\nCHARS 95\n",
        h - 2
    );
    for c in 32u32..127 {
        out.push_str(&format!(
            "STARTCHAR U+{c:04X}\nENCODING {c}\nSWIDTH 500 0\nDWIDTH {w} 0\nBBX {w} {h} 0 -2\nBITMAP\n"
        ));
        for row in 0..h {
            out.push_str(if row == 0 || row == h - 1 {
                &full
            } else {
                &edge
            });
            out.push('\n');
        }
        out.push_str("ENDCHAR\n");
    }
    out.push_str("ENDFONT\n");
    out
}
