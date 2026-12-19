//! The rebuilt TUI with stand-ins around it, so the walk drives it with no
//! terminal, no pty and no files. [`Sim`] holds vtium-config-tui's [`App`]
//! with the six tab crates' tabs, a stand-in for the terminal it runs in,
//! and a stand-in for the machine the loop reads and saves through. Each
//! key goes to [`App::event`], and every effect the key causes is answered
//! at once, the way the loop in vtium-config-tui's `port` module answers
//! it. So the state after [`Sim::press`] is the state the TUI rests in
//! once the key's work is done.
//!
//! The App holds its tabs as trait objects and its document over a desk
//! kept in memory, so it cannot be cloned. A walk reaches a state again by
//! starting a new TUI and pressing the keys that reach it.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use ratatui_core::backend::TestBackend;
use ratatui_core::buffer::Buffer;
use ratatui_core::terminal::Terminal;
use vtium_config_core::apply::Placement;
use vtium_config_core::document::{Content, Installed};
use vtium_config_core::draft::{After, Plan};
use vtium_config_core::fixture;
use vtium_config_core::flowmodel::Present;
use vtium_config_core::ui::{Effect, Op, Shared};
use vtium_config_core::vts::{Applied, Outcome, Question};
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{App, Event, Size};
use vtium_config_tui::editor::Edited;
use vtium_config_tui::live::machine::{Readied, Ready};
use vtium_config_tui::save::{Came, Saved, Step};
use vtium_config_widgets::keys::{Button, Key, Mouse, Reply};

/// The kinds of terminal the TUI tells apart (ADR-1201 D4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Term {
    /// A vtium console that switches fonts: OSC 50 works.
    Vtium,
    /// A vtium console with `allow-font-ops` off, which leaves OSC 50's
    /// query unanswered.
    OpsOff,
    /// Any other terminal, which answers DA1 alone.
    Other,
}

impl Term {
    pub const ALL: [Term; 3] = [Term::Vtium, Term::OpsOff, Term::Other];

    pub fn name(self) -> &'static str {
        match self {
            Term::Vtium => "vtium",
            Term::OpsOff => "ops-off",
            Term::Other => "other",
        }
    }
}

/// The machine the TUI runs on, from vtium-config-core's fixtures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Machine {
    /// The screen map's machine: two displays, a keyboard and a power
    /// button, and the configuration workstation with one change not
    /// saved.
    Map,
    /// The large machine: ten cards of four displays, sixty inputs,
    /// twelve configurations and thirty versions.
    Large,
}

impl Machine {
    pub const BOTH: [Machine; 2] = [Machine::Map, Machine::Large];

    pub fn name(self) -> &'static str {
        match self {
            Machine::Map => "map",
            Machine::Large => "large",
        }
    }

    /// The shared state at start, with what `vtium check-config` finds in
    /// the open configuration, as the loop records it after its first
    /// check, in a session of the console's terminal, which `VTIUM_HEAD`
    /// names: the terminal of the first display.
    pub fn shared(self) -> Shared {
        let mut shared = match self {
            Machine::Map => fixture::padnoir::shared(),
            Machine::Large => fixture::large::shared(),
        };
        shared.machine.head = Some(
            match self {
                Machine::Map => "desk",
                Machine::Large => "gpu0",
            }
            .to_owned(),
        );
        match self {
            Machine::Map => fixture::padnoir::checked(&mut shared),
            Machine::Large => fixture::large::checked(&mut shared),
        }
        shared
    }

    fn present(self) -> Present {
        match self {
            Machine::Map => fixture::padnoir::present(),
            Machine::Large => fixture::large::present(),
        }
    }
}

/// The font the stand-in console draws when the TUI starts.
pub const START_FONT: &str = "vtium-builtin";

/// The six tabs, in the top row's order, each from its own crate, as the
/// binary builds them for the shell (ADR-1206 D9).
pub fn tabs(color: bool) -> Vec<BoxTab> {
    vec![
        Box::new(vtium_config_tab_fonts::Fonts::new(color)),
        Box::new(vtium_config_tab_effects::Effects::new(color)),
        Box::new(vtium_config_tab_looks::Looks::new(color)),
        Box::new(vtium_config_tab_flow::FlowTab::new(color)),
        Box::new(vtium_config_tab_settings::Settings::new(color)),
        Box::new(vtium_config_tab_help::HelpTab::new(color)),
    ]
}

/// Where a click lands, found on the screen at the moment of the click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// The name of the tab at this place in the top row.
    Tab(usize),
    /// The File menu's name in the top row.
    File,
    /// The top row's count of changes not saved.
    Facts,
    /// The first button of the action bar.
    Button,
    /// A row of the viewer, the fourth.
    Row,
    /// The right edge of the screen's middle row, outside any menu.
    Outside,
}

/// One thing the person does: a key, a click, the wheel, or the terminal
/// resized.
#[derive(Clone, Copy, Debug)]
pub enum Press {
    Key(Key),
    Click(Spot),
    Wheel(bool),
    Resize(u16, u16),
}

/// What one key did, beyond the state it left.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Did {
    /// What the key caused, the answers' effects included, each as a short
    /// word: `change` for a change to the configuration, `install` for
    /// Save's privileged step, `check`, `prepare`, `switch`, `exit 0`.
    pub effects: Vec<String>,
    /// The TUI exited, with this status.
    pub exit: Option<u8>,
}

/// The stand-in machine: what is installed, and how often Save ran.
#[derive(Debug)]
pub struct Bench {
    pub installed: Installed,
    pub present: Present,
    pub saves: usize,
}

/// The TUI with its stand-ins.
pub struct Sim {
    pub app: App,
    pub term: Term,
    pub bench: Bench,
    /// The font the stand-in console draws.
    pub console_font: String,
    /// The last trial of a look the stand-in console ran, as its `trial:?`
    /// reports it after `trial:`, such as `running:big`.
    pub console_trial: Option<String>,
    /// The look of the trial that runs, and the font it draws, `None`
    /// where it names none, until a key in the banner answers the trial
    /// ([`Sim::banner`]).
    pub console_look: Option<(String, Option<String>)>,
    /// Mouse reporting as the terminal has it: on from the start, as the
    /// port turns it on, and off once the TUI leaves.
    pub mouse: bool,
    /// The TUI exited, with this status.
    pub exited: Option<u8>,
    /// Save answers as on a macro's scratch copy, where it installs the
    /// document as it stands, in place of the stand-in privileged step.
    pub scratch_copy: bool,
}

/// The most effects one key may cause before the walk calls it a loop.
const CASCADE_MAX: usize = 256;

impl Sim {
    /// The TUI at its start in `term`, at `cols` by `rows`, on `machine`,
    /// drawn in color.
    pub fn start(term: Term, machine: Machine, cols: u16, rows: u16) -> Sim {
        Sim::start_in(term, machine, cols, rows, true)
    }

    /// [`Sim::start`], drawn in color where `color` holds and without it,
    /// as under `NO_COLOR`, where it does not.
    pub fn start_in(term: Term, machine: Machine, cols: u16, rows: u16, color: bool) -> Sim {
        Sim::start_on(term, machine, machine.shared(), cols, rows, color)
    }

    /// [`Sim::start_in`] with `shared` in place of `machine`'s own, as a
    /// macro's test starts from the fixture with its change saved.
    pub fn start_on(
        term: Term,
        machine: Machine,
        shared: Shared,
        cols: u16,
        rows: u16,
        color: bool,
    ) -> Sim {
        let installed = shared.document().installed().clone();
        let size = Size::grid(cols, rows);
        let app = App::new(tabs(color), shared, size, color);
        let mut sim = Sim {
            app,
            term,
            bench: Bench {
                installed,
                present: machine.present(),
                saves: 0,
            },
            console_font: START_FONT.to_owned(),
            console_trial: None,
            console_look: None,
            mouse: true,
            exited: None,
            scratch_copy: false,
        };
        // the loop hands the App the screen's size before anything else,
        // and the stand-in terminal answers the questions at start
        let mut did = Did::default();
        sim.event(Event::Resize(size), &mut did);
        sim
    }

    /// The TUI started as `start` says, after `keys`, by the alphabet's
    /// names.
    pub fn reach(start: (Term, Machine, u16, u16), keys: &[&str]) -> Sim {
        let (term, machine, cols, rows) = start;
        let mut sim = Sim::start(term, machine, cols, rows);
        for k in keys {
            sim.press(super::explore::press_of(k));
        }
        sim
    }

    /// Does `press` and answers everything it causes.
    pub fn press(&mut self, press: Press) -> Did {
        let mut did = Did::default();
        if self.exited.is_some() {
            return did;
        }
        let before = self.app.shared().document().content().clone();
        let event = match press {
            Press::Key(key) => Some(Event::Key(key)),
            Press::Click(spot) => self.spot(spot).map(|(col, row)| {
                Event::Mouse(Mouse {
                    button: Button::Press(0),
                    col,
                    row,
                })
            }),
            Press::Wheel(up) => {
                let size = self.app.size();
                Some(Event::Mouse(Mouse {
                    button: if up {
                        Button::WheelUp
                    } else {
                        Button::WheelDown
                    },
                    col: usize::from(size.cols / 2),
                    row: usize::from(size.rows / 2),
                }))
            }
            Press::Resize(cols, rows) => Some(Event::Resize(Size::grid(cols, rows))),
        };
        if let Some(event) = event {
            self.event(event, &mut did);
        }
        // the wait for the console's reply ends once the TUI is leaving
        if self.exited.is_none() && self.app.leaving().is_some() {
            self.event(Event::Timeout, &mut did);
        }
        if *self.app.shared().document().content() != before {
            did.effects.insert(0, "change".to_owned());
        }
        did
    }

    /// The cell a click on `spot` lands on, read from the screen; `None`
    /// where the screen shows no such place, so the click is not made.
    fn spot(&self, spot: Spot) -> Option<(usize, usize)> {
        let rows = rows(&self.draw());
        let size = self.app.size();
        let top = rows.first()?;
        let find = |row: &str, needle: &str| row.find(needle).map(|at| row[..at].chars().count());
        match spot {
            Spot::Tab(i) => {
                let name = self.app.tabs().get(i)?.name();
                Some((find(top, name)?, 0))
            }
            Spot::File => Some((find(top, "File")?, 0)),
            Spot::Facts => Some((find(top, "not saved")?, 0)),
            Spot::Button => {
                let bar = rows.last()?;
                Some((
                    find(bar, "[")?.saturating_add(1),
                    rows.len().saturating_sub(1),
                ))
            }
            Spot::Row => Some((4, 4)),
            Spot::Outside => Some((
                usize::from(size.cols.saturating_sub(1)),
                usize::from(size.rows / 2),
            )),
        }
    }

    /// Hands the TUI `event`, as a macro's player hands it a step, and
    /// answers everything it causes.
    pub fn hand(&mut self, event: Event) -> Did {
        let mut did = Did::default();
        self.event(event, &mut did);
        did
    }

    fn event(&mut self, event: Event, did: &mut Did) {
        let out = self.app.event(event);
        self.answer(out, did);
    }

    /// `key` pressed in the banner of the trial of a look that the
    /// stand-in console runs: `k` keeps the look, so the console draws its
    /// font, and any other key puts the console back. Then the wait
    /// vtium-config asked for ends, so it asks how the trial went. With no
    /// trial running, the key reaches no banner.
    pub fn banner(&mut self, key: &str) -> Did {
        let mut did = Did::default();
        let Some((look, font)) = self.console_look.take() else {
            return did;
        };
        if key == "k" {
            self.console_trial = Some(format!("kept:{look}"));
            if let Some(font) = font {
                self.console_font = font;
            }
        } else {
            self.console_trial = Some(format!("reverted:{look}"));
        }
        self.event(Event::Timeout, &mut did);
        did
    }

    /// Answers `effects`, and the effects the answers cause, in order, as
    /// the port's loop does.
    fn answer(&mut self, effects: Vec<Effect>, did: &mut Did) {
        let mut queue: VecDeque<Effect> = effects.into();
        let mut n = 0usize;
        while let Some(effect) = queue.pop_front() {
            n = n.saturating_add(1);
            assert!(n < CASCADE_MAX, "one key caused {n} effects: {did:?}");
            if self.exited.is_some() {
                break;
            }
            let event = match effect {
                Effect::Write(bytes) | Effect::Trial { bytes, .. } => {
                    for reply in self.terminal(&bytes, did) {
                        queue.extend(self.app.event(Event::Reply(reply)));
                    }
                    continue;
                }
                Effect::Exit(status) => {
                    did.effects.push(format!("exit {status}"));
                    did.exit = Some(status);
                    self.exited = Some(status);
                    // the port turns mouse reporting off as it leaves
                    self.mouse = false;
                    continue;
                }
                Effect::Desk(Op::Devices) => {
                    did.effects.push("devices".into());
                    Event::Devices(Some(self.bench.present.clone()))
                }
                Effect::Desk(Op::SystemFont { name, paths }) => {
                    did.effects.push("system font".into());
                    Event::FontReady(Ok(Readied {
                        name,
                        fonts: paths.iter().map(|p| ready(p)).collect(),
                    }))
                }
                // the simulated machine has no root step, so it runs no
                // Flow's preview of a path
                Effect::Preview { .. } => {
                    did.effects.push("preview".into());
                    Event::Previewed(Err("no root here".to_owned()))
                }
                Effect::Desk(Op::Prepare) => {
                    did.effects.push("prepare".into());
                    Event::Save(Came::Read(Ok(self.bench.installed.clone())))
                }
                Effect::Install(plan) => {
                    did.effects.push("install".into());
                    // the system's file: the step reads where vtium runs
                    // and asks first, and saves nothing yet
                    if plan.after == After::Caller && !self.scratch_copy {
                        Event::Save(Came::Saved(Ok(Saved {
                            installed: self.bench.installed.clone(),
                            said: String::new(),
                            step: Step::Asks(question()),
                        })))
                    } else {
                        self.bench.saves = self.bench.saves.saturating_add(1);
                        let installed = if self.scratch_copy {
                            let content = self.app.shared().document().content();
                            vtium_config_tui::player::scratch::would_install(
                                &self.bench.installed,
                                content,
                            )
                        } else {
                            installed_after(&self.bench.installed, &plan)
                        };
                        self.bench.installed = installed.clone();
                        let mut saved =
                            Saved::done(installed, "vtium-config apply: installed.".into());
                        saved.step = Step::Done(outcome(plan.after));
                        Event::Save(Came::Saved(Ok(saved)))
                    }
                }
                // the stand-in editor saves the copy with one line more,
                // which the check passes
                Effect::Editor { text, .. } => {
                    did.effects.push("editor".into());
                    Event::Edited(Ok(Edited {
                        text: format!("{text}# edited as text\n"),
                        problems: Vec::new(),
                        count: 0,
                    }))
                }
                Effect::Desk(Op::Check) => {
                    did.effects.push("check".into());
                    continue;
                }
                Effect::Desk(Op::ForgetSudo) => Event::Sudo(false),
                Effect::Desk(Op::Versions) => {
                    did.effects.push("history".into());
                    continue;
                }
                // the stand-in machine keeps no batch, so the reads the
                // fixture gave at start stand
                Effect::Desk(Op::Fonts) => {
                    did.effects.push("fonts".into());
                    continue;
                }
                // the previews and the font helper's answers are effects
                // the loop does not perform yet, as the port's loop does
                // not; a wait ends only when the walk says so
                Effect::Wait(_)
                | Effect::Specimen { .. }
                | Effect::Cell { .. }
                | Effect::Picture(_)
                | Effect::ScreenPicture(_)
                | Effect::Summary { .. }
                | Effect::Sources(_)
                | Effect::Describe(_)
                | Effect::Pointers { .. } => continue,
            };
            queue.extend(self.app.event(event));
        }
    }

    /// The stand-in terminal reads `bytes`: it follows mouse reporting,
    /// and answers the TUI's queries in the order they come, as every
    /// terminal of the VT100 line does. XTVERSION gets the terminal's name
    /// from a vtium console. A vtium console that switches fonts takes
    /// each OSC 50 switch and answers each OSC 50 query with the font it
    /// draws. A vtium console takes the request for the trial of a look
    /// whether it switches fonts or not, and answers the trial's query
    /// with how the last trial went, as `running` until a key in its
    /// banner answers it ([`Sim::banner`]). Before any trial of a look, a
    /// console with font operations off leaves that query unanswered. DA1
    /// gets its reply in every terminal.
    fn terminal(&mut self, bytes: &[u8], did: &mut Did) -> Vec<Reply> {
        let text = String::from_utf8_lossy(bytes);
        if text.contains("\x1b[?1000l") {
            self.mouse = false;
            did.effects.push("mouse off".into());
        }
        if text.contains("\x1b[?1000h") {
            self.mouse = true;
            did.effects.push("mouse on".into());
        }
        let mut replies = Vec::new();
        let mut rest = text.as_ref();
        while let Some(at) = rest.find('\x1b') {
            rest = &rest[at..];
            if let Some(after) = rest.strip_prefix("\x1b[>q") {
                if self.term != Term::Other {
                    replies.push(Reply::Version("vtium(0.1.0)".into()));
                }
                rest = after;
            } else if let Some(after) = rest.strip_prefix("\x1b[c") {
                replies.push(Reply::Attributes);
                rest = after;
            } else if let Some(osc) = rest.strip_prefix("\x1b]50;") {
                let Some((name, after)) = osc.split_once("\x1b\\") else {
                    break;
                };
                rest = after;
                if name == "?" {
                    if self.term == Term::Vtium {
                        replies.push(Reply::Font(self.console_font.clone()));
                    }
                    continue;
                }
                if name == "trial:?" {
                    // vtium answers only once it has said how a trial of a
                    // look went, with font operations on or off
                    if self.term != Term::Other
                        && let Some(ran) = &self.console_trial
                    {
                        replies.push(Reply::Font(format!("trial:{ran}")));
                    }
                    continue;
                }
                if let Some(text) = name.strip_prefix("trial:look:") {
                    did.effects.push("trial".into());
                    if self.term != Term::Other {
                        let look = look_of(text);
                        self.console_trial = look.as_ref().map(|(l, _)| format!("running:{l}"));
                        self.console_look = look;
                    }
                    continue;
                }
                did.effects.push("switch".into());
                if self.term == Term::Vtium {
                    self.console_font = name.to_owned();
                }
            } else if let Some(apc) = rest.strip_prefix("\x1b_") {
                // a kitty graphics query, which no stand-in answers
                rest = apc.split_once("\x1b\\").map_or("", |(_, after)| after);
            } else {
                rest = &rest[1..];
            }
        }
        replies
    }

    /// The screen as ratatui's buffer.
    pub fn draw(&self) -> Buffer {
        draw(&self.app)
    }

    /// The screen as text, one line per row.
    pub fn screen(&self) -> Vec<String> {
        rows(&self.draw())
    }

    /// Whether the screen shows `text`, read with one space between each
    /// word, so a text that wraps across rows still reads as one.
    pub fn shows(&self, text: &str) -> bool {
        self.screen()
            .iter()
            .flat_map(|r| r.split_whitespace())
            .collect::<Vec<_>>()
            .join(" ")
            .contains(text)
    }

    /// What the desk keeps as the open configuration's draft.
    pub fn draft(&self) -> Option<Content> {
        let shared = self.app.shared();
        let name = shared.document().name();
        shared.documents.desk().read(name).ok().flatten()
    }
}

/// The font file `source` readied as a system font, as the machine's
/// check finds it: a new file in the system's fonts folder.
fn ready(source: &Path) -> Ready {
    let file = source.file_name().map(PathBuf::from).unwrap_or_default();
    let target = PathBuf::from("/usr/local/share/fonts").join(file);
    Ready {
        source: source.to_owned(),
        target,
        placement: Placement::New,
    }
}

/// What is installed after the privileged step installs `plan` over
/// `installed`: its vtium.conf, its font sets and its removals.
fn installed_after(installed: &Installed, plan: &Plan) -> Installed {
    let mut after = installed.clone();
    let stem = |p: &Path| p.file_stem().map(|s| s.to_string_lossy().into_owned());
    for file in &plan.files {
        if file.path.file_name().is_some_and(|n| n == "vtium.conf") {
            after.text = Some(file.new.clone());
        } else if file.path.extension().is_some_and(|e| e == "vtfrit")
            && let Some(name) = stem(&file.path)
        {
            after.frits.insert(name, file.new.clone().into_bytes());
        }
    }
    for removal in &plan.removals {
        if let Some(name) = stem(&removal.path) {
            after.frits.remove(&name);
        }
    }
    after
}

/// The screen `app` draws, as ratatui's buffer.
pub fn draw(app: &App) -> Buffer {
    let size = app.size();
    let mut terminal = match Terminal::new(TestBackend::new(size.cols, size.rows)) {
        Ok(t) => t,
        Err(e) => panic!("a test terminal: {e}"),
    };
    if let Err(e) = terminal.draw(|f| vtium_config_tui::view::draw(app, f)) {
        panic!("a frame: {e}");
    }
    terminal.backend().buffer().clone()
}

/// Each row of `buf` as text, one symbol for each cell, so a wide
/// character's second cell adds nothing.
pub fn rows(buf: &Buffer) -> Vec<String> {
    let a = buf.area;
    (a.y..a.bottom())
        .map(|y| {
            let mut row = String::new();
            // a symbol two cells wide, such as 中 or கொ, hides the cell
            // after it, which the row leaves out
            let mut hidden = 0;
            for x in a.x..a.right() {
                if hidden > 0 {
                    hidden -= 1;
                    continue;
                }
                let symbol = buf.cell((x, y)).map_or(" ", |c| c.symbol());
                hidden = width(symbol).saturating_sub(1);
                row.push_str(symbol);
            }
            row
        })
        .collect()
}

/// The cells `s` takes, as ratatui measures it.
pub fn width(s: &str) -> usize {
    ratatui_core::text::Span::raw(s).width()
}

/// The highlighted row of the viewer: the first row under the top row,
/// above the action bar, that holds a letter in reverse video, with the
/// first and last column of its reversed cells.
fn highlight(buf: &Buffer) -> Option<(u16, u16, u16)> {
    use ratatui_core::style::Modifier;
    let a = buf.area;
    let reversed = |x: u16, y: u16| {
        buf.cell((x, y))
            .is_some_and(|c| c.modifier.contains(Modifier::REVERSED))
    };
    (a.y.saturating_add(1)..a.bottom().saturating_sub(1)).find_map(|y| {
        let lit = (a.x..a.right()).any(|x| {
            reversed(x, y)
                && buf
                    .cell((x, y))
                    .is_some_and(|c| c.symbol().chars().any(char::is_alphanumeric))
        });
        let first = (a.x..a.right()).find(|&x| reversed(x, y))?;
        let last = (a.x..a.right()).rev().find(|&x| reversed(x, y))?;
        lit.then_some((y, first, last))
    })
}

/// The text of the viewer's highlighted row, from its first reversed
/// cell to its last; empty where the screen highlights nothing.
pub fn highlighted(buf: &Buffer) -> String {
    highlight(buf).map_or_else(String::new, |(y, from, to)| span(buf, y, from, to))
}

/// The text of the cells of row `y` from column `from` to `to`.
fn span(buf: &Buffer, y: u16, from: u16, to: u16) -> String {
    (from..=to)
        .map(|x| buf.cell((x, y)).map_or(" ", |c| c.symbol()))
        .collect()
}

/// The group the highlighted item belongs to, as the screen heads it:
/// the first word of the nearest row above the highlighted row, in its
/// columns, that starts further left, such as `Font` of `Font sets` over
/// a font set. Only the first word counts, so a count beside a heading,
/// or the name of the terminal a card heads, does not tell two states
/// apart. Where no row is highlighted, the column heading over the box
/// drawn in heavy lines, which is how the Flow tab highlights, as
/// `TERMINALS`. Where the list has scrolled its heading off the screen,
/// the next heading below with a `^` before it, as `^Color` for the font
/// sets over Color schemes. A row with no heading over or under it, as a
/// filter line, is named by its own first word after a `=`, as `=Show:`.
/// Empty where the screen highlights nothing.
pub fn group(buf: &Buffer) -> String {
    // a tree's row starts with its mark, ▸ or ▾, before its first word
    let first_word = |text: &str| {
        text.split_whitespace()
            .find(|w| w.chars().any(char::is_alphanumeric))
            .unwrap_or_default()
            .to_owned()
    };
    let Some((y, from, to)) = highlight(buf) else {
        return heavy_box_heading(buf).unwrap_or_default();
    };
    // the highlighted row's column starts after the nearest rule of
    // panes to its left, so its indent and a heading's are measured alike
    let left = (buf.area.x..from)
        .rev()
        .find(|&x| buf.cell((x, y)).is_some_and(|c| c.symbol() == "│"))
        .map_or(buf.area.x, |x| x.saturating_add(1));
    let indent = |text: &str| text.chars().take_while(|c| *c == ' ').count();
    let selected = span(buf, y, left, to);
    let own = indent(&selected);
    // The four organization headers share their first word. Match the
    // longer labels first because the shorter ones can be prefixes.
    if matches!(own, 1 | 3 | 5 | 7) {
        use vtium_config_tab_fonts::list::Organization::{
            Family, FamilyScript, Script, ScriptFamily,
        };
        use vtium_config_tab_fonts::words;
        let top = buf.area.y.saturating_add(2);
        let header = span(buf, top, left, to);
        let mode = [FamilyScript, ScriptFamily, Family, Script]
            .into_iter()
            .find(|&mode| {
                [false, true]
                    .into_iter()
                    .any(|compact| header.starts_with(words::heading(mode, compact)))
            });
        if let Some(mode) = mode {
            if y == top {
                return format!("={mode:?}");
            }
            // Keep the order through Activate needed fonts. Otherwise
            // the walk merges all four paths before their first group.
            // Right descends only from an open heading. Share each
            // family across the groups that contain it.
            let row = selected.trim_start();
            let label = first_word(row);
            let open = if row.starts_with('▾') { "▾" } else { "" };
            return match own {
                1 => format!("={mode:?}/{open}{label}"),
                3 if row.starts_with(['▸', '▾']) => format!("=/{open}{label}"),
                _ => format!("={label}"),
            };
        }
    }
    // the nearest row in `rows` that starts further left, until a rule or
    // a box's edge; a list box's edge starts at the column of its rule,
    // and its bottom edge can begin with words, such as `↓ 3 more`, so
    // the row under it, such as the message row, is never its heading
    let edge = |r: u16| {
        left.checked_sub(1)
            .filter(|&x| x >= buf.area.x)
            .and_then(|x| buf.cell((x, r)))
            .is_some_and(|c| c.symbol().starts_with(CORNERS))
    };
    let heading = |rows: &mut dyn Iterator<Item = u16>| -> Option<String> {
        for r in rows {
            if edge(r) {
                return None;
            }
            let text = span(buf, r, left, to);
            let trimmed = text.trim();
            if trimmed.is_empty() {
                continue;
            }
            if trimmed.starts_with(BOX) {
                return None;
            }
            if indent(&text) < own {
                return Some(first_word(trimmed));
            }
        }
        None
    };
    let top = buf.area.y.saturating_add(1);
    let bottom = buf.area.bottom().saturating_sub(1);
    if let Some(h) = heading(&mut (top..y).rev()) {
        return h;
    }
    // a list scrolled past its heading: the group before the next heading
    if let Some(h) = heading(&mut (y.saturating_add(1)..bottom)) {
        return format!("^{h}");
    }
    // a row with no heading over or under it, as a filter line, by its
    // own first word
    format!("={}", first_word(span(buf, y, left, to).trim()))
}

/// Whether `word` is a heading's word in capitals, as `DISPLAYS`.
fn capitals(word: &str) -> bool {
    word.chars().count() > 1 && word.chars().all(|c| c.is_ascii_uppercase() || c == '\'')
}

/// The characters that start a row of a box or a rule, where the search
/// for a heading stops.
const BOX: [char; 8] = ['─', '┌', '└', '│', '┏', '┗', '╔', '╚'];

/// The corners of a box, which start its top and bottom edges in the
/// column of its rule.
const CORNERS: [char; 6] = ['┌', '└', '┏', '┗', '╔', '╚'];

/// The heading over the box drawn in heavy lines: the nearest row above
/// the box, in its first columns, whose first word is in capitals, such
/// as `DISPLAYS`, skipping the rows of other boxes. Under a rule, the
/// section's own heading at the left of the row under the rule, with the
/// box's first word, as `NEW Terminal` for NEW PATH's terminal box. `None`
/// where the screen draws no such box.
fn heavy_box_heading(buf: &Buffer) -> Option<String> {
    let a = buf.area;
    let (x, y) = (a.y..a.bottom()).find_map(|y| {
        (a.x..a.right())
            .find(|&x| buf.cell((x, y)).is_some_and(|c| c.symbol() == "┏"))
            .map(|x| (x, y))
    })?;
    let to = x.saturating_add(12).min(a.right().saturating_sub(1));
    for above in (a.y.saturating_add(1)..y).rev() {
        let text = span(buf, above, x, to);
        let trimmed = text.trim_start();
        if trimmed.starts_with('─') && trimmed.trim_end().chars().all(|c| c == '─') {
            let under = span(
                buf,
                above.saturating_add(1),
                a.x,
                a.right().saturating_sub(1),
            );
            let section = under.split_whitespace().next().unwrap_or_default();
            if !capitals(section) {
                return None;
            }
            // a plain word that names the box's kind, as `Terminal`, and
            // not a device's name
            let below = y.checked_add(1)?;
            let end = (x.saturating_add(1)..a.right())
                .find(|&e| buf.cell((e, below)).is_some_and(|c| c.symbol() == "┃"))?;
            let title = span(buf, below, x.saturating_add(1), end.saturating_sub(1));
            let first = title.split_whitespace().next().unwrap_or_default();
            let mut letters = first.chars();
            let plain = letters.next().is_some_and(|c| c.is_ascii_uppercase())
                && letters.clone().count() > 2
                && letters.all(|c| c.is_ascii_lowercase());
            return Some(if plain {
                format!("{section} {first}")
            } else {
                section.to_owned()
            });
        }
        let word = trimmed.split_whitespace().next().unwrap_or_default();
        if capitals(word) {
            return Some(word.to_owned());
        }
    }
    None
}

/// The stand-in machine's answer to where vtium runs, before Save saves
/// the system's file: a vtium older than the reload runs on VTs 2 to 6,
/// and a head names VT 12, where a getty runs.
pub fn question() -> Question {
    Question {
        enable: vec![(12, vec!["side".to_owned()])],
        start: vec![12],
        restart: vec![2, 3, 4, 5, 6],
        ends: vec![(12, "getty@tty12".to_owned())],
        keys: Vec::new(),
        cannot_reload: vec![2, 3, 4, 5, 6],
        reload: Vec::new(),
    }
}

/// What became of the VTs after the stand-in's save, as the answer
/// `after` chose: started and restarted after a yes, nothing after a no.
pub fn outcome(after: After) -> Option<Outcome> {
    let applied = match after {
        After::Caller => return None,
        After::Restart => Applied::Done(vec![2, 3, 4, 5, 6, 12]),
        After::Enable => Applied::Declined,
    };
    Some(Outcome {
        refused: Vec::new(),
        applied,
        unread: false,
        reloaded: Default::default(),
        trial: None,
    })
}

/// The look whose trial the request's base64 `text` asks for, and the
/// font set its section names, `None` where it names none: the request
/// carries one `[look NAME]` section of vtium.conf, and the font set it
/// names where that set exists only in the draft. `None` where the text
/// holds no look.
fn look_of(text: &str) -> Option<(String, Option<String>)> {
    let decoded = String::from_utf8(base64_decode(text)?).ok()?;
    let (decoded, _) = vtium_settings::trial::split(&decoded)?;
    let config = vtium_settings::sections(decoded.as_bytes())?.parsed.config;
    let look = config.looks.into_iter().next()?;
    let font = look
        .settings
        .iter()
        .find(|s| s.key.name == "font-name")
        .map(|s| s.value.clone());
    Some((look.name, font))
}

/// The bytes of the base64 `text` (RFC 4648, section 4), `None` where it
/// is not base64.
pub fn base64_decode(text: &str) -> Option<Vec<u8>> {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut bits = 0u32;
    let mut held = 0u32;
    let mut out = Vec::new();
    for b in text.trim_end_matches('=').bytes() {
        let v = ALPHABET.iter().position(|&a| a == b)?;
        bits = (bits << 6) | u32::try_from(v).ok()?;
        held += 6;
        if held >= 8 {
            held -= 8;
            out.push(u8::try_from((bits >> held) & 0xff).ok()?);
        }
    }
    Some(out)
}

/// The font set a stand-in [`Console`] draws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Drawn {
    /// The set it was asked for, or a built-in font asked for by name.
    Set(String),
    /// The built-in font, in place of a set it cannot draw, and why.
    Fallback(String),
}

/// The built-in fonts a vtium console draws with no font set file, by
/// name, with their character cells.
const BUILT_IN: [(&str, (u32, u32)); 3] = [
    ("vtium-builtin", (8, 16)),
    ("unifont", (8, 16)),
    ("unscii-8", (8, 8)),
];

/// The font a console draws when a set fails it, and when vtium.conf
/// names none.
pub const BUILT_IN_FONT: &str = "vtium-builtin";

/// The density the stand-in console takes its display at where vtium.conf
/// states none in `display-dpi`, since its display reports no physical
/// size: the density vtium assumes then.
const DPI: f64 = 96.0;

/// How long the countdown of the trial of a look runs on the stand-in
/// console before it goes back by itself, as vtium's own count.
pub const COUNT: std::time::Duration = std::time::Duration::from_secs(10);

/// When the countdown of a trial of a look starts on the stand-in
/// console. vtium counts the countdown in time, and a case that lets the
/// banner run out waits for it as a person does.
#[expect(
    clippy::disallowed_methods,
    reason = "the stand-in console counts its trial's countdown in time, as vtium does"
)]
fn trial_started() -> std::time::Instant {
    std::time::Instant::now()
}

/// The trial of a look on the stand-in console.
struct LookTrial {
    look: String,
    /// The look's section as the request gave it, which a kept look lays
    /// over each vtium.conf the console reads.
    text: String,
    /// The font set the request carried, its name and lines, which the
    /// trial and the kept look draw in place of the frits' directory's.
    carried: Option<(String, String)>,
    /// When its countdown started.
    started: std::time::Instant,
    /// The font, its size in points and the palette the console drew
    /// before, which going back puts back.
    before: (String, u32, String),
    /// Whether `k` kept the look, which then stays until a restart.
    kept: bool,
}

/// The stand-in vtium console of the use cases. On the far side of the
/// pty that vtium-config runs on, it reads every byte the TUI writes
/// through vtium-term, the real console's own terminal, which answers
/// XTVERSION, DA1 and OSC 50's queries and parses OSC 50's switches,
/// XTWINOPS 8's grid requests and the palette's OSC 4 and OSC 104. It
/// follows the real console's rules for what each request does:
///
/// - OSC 50 switches, and its query answers, only while the installed
///   vtium.conf the console started from leaves `allow-font-ops` on. A
///   switch to a font set whose font files are missing, or that the
///   batch does not list as active, draws the built-in font.
/// - The trial of a look, and a look it kept, also draw a font file that
///   the batch does not list, in one of the installed vtium.conf's font
///   folders, where root has not turned it off: no `-` line names it or
///   a folder above it, and no list root turned off names it. Every font
///   file of the stand-in machine is installed for everyone.
/// - The trial of a look draws the font set its request carries, where
///   the look names it, in place of the set of that name in the frits'
///   directory, and judges that set's fonts by the same rule.
/// - The cell is the cell of the font set it draws, its first bitmap
///   font's as the font helper's own reader reads it, taken at the
///   largest whole multiple that the size in points reaches, at the
///   density `display-dpi` states, else at 96 DPI.
/// - A grid request works only while `allow-window-ops` is on, and gets
///   the largest grid the display holds in the current cell.
/// - OSC 4 makes the palette `custom`, and OSC 104 puts back the one
///   vtium.conf names.
/// - A restart reads the installed vtium.conf again through
///   vtium-settings' own reading of a head's keys.
/// - A reload, and the trial of a Save's candidate, set the switches of
///   font and window operations from the file at once, as the key table
///   says of `allow-font-ops` and `allow-window-ops`.
///
/// The display is the case's terminal in the cell of the font the
/// console starts with, so the console's grid at start is the
/// terminal's. The pty keeps the terminal's size whatever grid the
/// console holds, so the TUI goes on drawing at the size the case
/// names.
///
/// References:
/// - ADR-1516 D9: the stand-in console refuses what the real console
///   refuses.
/// - ADR-1516 D4: the facts a case checks of the console.
pub struct Console {
    /// vtium's folder of configuration, `/etc/vtium` on a real machine.
    etc: PathBuf,
    /// The head the console runs.
    head: String,
    term: vtium_term::Terminal,
    /// The display's size in pixels.
    display: (u32, u32),
    /// The font set the console was last asked for.
    pub asked: String,
    pub drawn: Drawn,
    /// The size the font is drawn at in points, 0 for the font's own
    /// cell.
    points: u32,
    /// The density points convert at: `display-dpi`, else [`DPI`].
    dpi: f64,
    /// The trial of a look that runs, until a key or the end of its
    /// countdown ends it.
    trial: Option<LookTrial>,
    pub cell: (u32, u32),
    pub grid: (u32, u32),
    /// The palette vtium.conf names for the head.
    palette: String,
    /// The display groups the vtium.conf the console runs declares, by
    /// their names: the installed one, or the candidate of a trial or a
    /// kept preview.
    groups: Vec<String>,
    /// The terminal's colors as vtium.conf leaves them, which a program's
    /// OSC 4 changes and OSC 104 puts back.
    colors: vtium_term::Palette,
    /// Every byte the TUI wrote, the NULs of [`Console::read`] aside.
    pub received: Vec<u8>,
    /// What the console did, a line for each switch, grid request and
    /// restart, as its log would say.
    pub log: Vec<String>,
}

impl Console {
    /// The console of the head `head` as it starts on the machine whose
    /// configuration lies in `etc`, on a display that holds `terminal`
    /// in the cell of the font it starts with.
    pub fn start(etc: &Path, head: &str, terminal: (u16, u16)) -> Console {
        let (cols, rows) = terminal;
        let mut term = vtium_term::Terminal::new(usize::from(cols), usize::from(rows), 0);
        term.set_version("vtium(0.1.0)")
            .unwrap_or_else(|e| panic!("a version: {e:?}"));
        let colors = term.palette().clone();
        let mut console = Console {
            etc: etc.to_owned(),
            head: head.to_owned(),
            term,
            display: (0, 0),
            asked: String::new(),
            drawn: Drawn::Set(BUILT_IN_FONT.to_owned()),
            points: 0,
            dpi: DPI,
            trial: None,
            cell: (8, 16),
            grid: (u32::from(cols), u32::from(rows)),
            palette: String::new(),
            groups: Vec::new(),
            colors,
            received: Vec::new(),
            log: Vec::new(),
        };
        console.configure();
        console.display = (
            u32::from(cols).saturating_mul(console.cell.0),
            u32::from(rows).saturating_mul(console.cell.1),
        );
        console.grid = console.fits();
        console
    }

    /// vtium restarts: it reads the installed vtium.conf again, draws the
    /// font it names at its size and the palette it names, and takes or
    /// refuses the requests as the file now says. The session on the pty
    /// outlives the restart.
    pub fn restart(&mut self) {
        self.log.push("restart".to_owned());
        self.read_installed();
    }

    /// The session on the console ends, as the person logs out, and a new
    /// login starts. Where `waits`, the installed vtium.conf waits for the
    /// next session, as a Save away from the console leaves it, so vtium
    /// reads it as at a restart before the login starts. Otherwise the
    /// console draws on as it did.
    pub fn login(&mut self, waits: bool) {
        self.log.push("login".to_owned());
        if waits {
            self.read_installed();
        }
    }

    /// vtium reads the installed vtium.conf as at its start.
    fn read_installed(&mut self) {
        // the palette goes back to the configured one, as for OSC 104
        let _ = self.term.input(b"\x1b]104\x1b\\");
        let _ = self.term.take_replies();
        // a new start drops the look a trial kept
        self.trial = None;
        self.configure();
        self.grid = self.fits();
    }

    /// vtium reloads the vtium.conf whose text is `text`: the installed
    /// file at a reload, or a Save's candidate while its trial runs. The
    /// key table applies `allow-font-ops` and `allow-window-ops` at a
    /// reload, so the console takes or refuses the requests as `text`
    /// says from now on. The font, its size and the palette stay as they
    /// are until a restart or a program's own request.
    ///
    /// References:
    /// - ADR-1406 D3: a key whose class applies at once reaches every
    ///   console at a reload.
    pub fn reload(&mut self, text: &str) {
        self.log.push("reload".to_owned());
        self.switches(text);
        self.groups = groups(text);
    }

    /// Sets the switches of font and window operations as the head reads
    /// them in the vtium.conf whose text is `text`.
    fn switches(&mut self, text: &str) {
        // a switch is on as its name alone and off as `no-NAME`: the
        // head's section, else its look's, else the top level's line
        let on = |key: &str, default: bool| {
            section_value(text, &self.head, key)
                .map(|v| !matches!(v.as_str(), "false" | "off" | "no" | "0"))
                .or_else(|| vtium_settings::switch(text, key))
                .unwrap_or(default)
        };
        self.term.set_font_ops(on("allow-font-ops", true));
        self.term.set_window_ops(on("allow-window-ops", false));
    }

    /// Reads the installed vtium.conf for the head: its font, size,
    /// palette and the switches of font and window operations.
    fn configure(&mut self) {
        let text = std::fs::read_to_string(self.etc.join("vtium.conf")).unwrap_or_default();
        self.switches(&text);
        self.groups = groups(&text);
        let value = |key: &str| head_value(&text, &self.head, key);
        self.palette = value("palette").unwrap_or_else(|| "legacy".to_owned());
        self.colors = self.term.palette().clone();
        let font = value("font-name").unwrap_or_else(|| BUILT_IN_FONT.to_owned());
        self.points = value("font-size").and_then(|s| s.parse().ok()).unwrap_or(0);
        // vtium converts points at `display-dpi` before any density its
        // displays report
        self.dpi = value("display-dpi")
            .and_then(|s| s.parse::<u32>().ok())
            .filter(|&d| d > 0)
            .map_or(DPI, f64::from);
        self.switch_to(&font, "vtium.conf at a start");
    }

    /// The console draws `name` at the size it holds: the set, or the
    /// built-in font where the set cannot be drawn, in its cell.
    fn switch_to(&mut self, name: &str, why: &str) {
        self.asked = name.to_owned();
        let carried = self.trial.as_ref().and_then(|t| t.carried.as_ref());
        let carried = carried.map(|(n, lines)| (n.as_str(), lines.as_str()));
        let (drawn, own) = drawable(&self.etc, name, self.trial.is_some(), carried);
        let factor = if self.points == 0 {
            1
        } else {
            (points_to_pixels(self.points, self.dpi) / own.1.max(1)).max(1)
        };
        self.cell = (own.0.saturating_mul(factor), own.1.saturating_mul(factor));
        let shown = match &drawn {
            Drawn::Set(set) => set.clone(),
            Drawn::Fallback(_) => BUILT_IN_FONT.to_owned(),
        };
        // the query names the font the console draws
        let _ = self.term.set_font_name(&shown);
        self.log.push(format!(
            "OSC 50 from {why}: {name} drawn as {drawn:?} at {} pt, cell {}x{}",
            self.points, self.cell.0, self.cell.1
        ));
        self.drawn = drawn;
    }

    /// The largest grid the display holds in the current cell.
    fn fits(&self) -> (u32, u32) {
        (
            self.display.0 / self.cell.0.max(1),
            self.display.1 / self.cell.1.max(1),
        )
    }

    /// Reads what the TUI wrote, and returns the replies that go back.
    /// A NUL is the runner's mark, which the TUI never writes: the
    /// console drops it and counts it in the returned count.
    pub fn read(&mut self, bytes: &[u8]) -> (Vec<u8>, usize) {
        self.settle();
        let marks = bytes.iter().filter(|&&b| b == 0).count();
        let kept: Vec<u8> = bytes.iter().copied().filter(|&b| b != 0).collect();
        self.received.extend_from_slice(&kept);
        let mut rest = &kept[..];
        while !rest.is_empty() {
            let taken = self.term.input(rest).max(1).min(rest.len());
            if let Some(name) = self.term.take_font_request() {
                self.font_request(&name);
            }
            if let Some(request) = self.term.take_grid_request() {
                self.grid_request(request);
            }
            if let Some(text) = self.term.take_look_trial() {
                self.look_trial(&text);
            }
            rest = &rest[taken..];
        }
        (self.term.take_replies(), marks)
    }

    /// A program's plain OSC 50 switch to the font `name`, which the
    /// terminal takes only under `allow-font-ops`.
    fn font_request(&mut self, name: &str) {
        self.switch_to(name, "a program");
        self.grid = self.fits();
    }

    /// A program asked for the trial of the look in the vtium.conf `text`,
    /// with the font set the text carries after it. The console refuses
    /// it while another trial runs, where `text` holds no look or carries
    /// a set the look does not name, and where it cannot draw the look's
    /// font set or effect from the installed files and the carried set.
    /// Otherwise it draws the look at once and the trial runs.
    fn look_trial(&mut self, text: &str) {
        use vtium_term::TrialOutcome;
        let Some((text, carried)) = vtium_settings::trial::split(text) else {
            self.told(TrialOutcome::Invalid, "", "a font set with no name");
            return;
        };
        let look = vtium_settings::sections(text.as_bytes())
            .and_then(|r| r.parsed.config.looks.into_iter().next());
        let Some(look) = look else {
            self.told(TrialOutcome::Invalid, "", "a text that holds no look");
            return;
        };
        let name = look.name.clone();
        if self.trial.is_some() {
            self.told(TrialOutcome::Busy, &name, "another trial runs");
            return;
        }
        let key = |k: &str| {
            look.settings
                .iter()
                .find(|s| s.key.name == k)
                .map(|s| s.value.clone())
        };
        let font = key("font-name");
        let named = |c: &vtium_settings::trial::Carried<'_>| {
            font.as_deref() == Some(c.name) && vtium_font_helper::frit::valid_name(c.name)
        };
        if carried.as_ref().is_some_and(|c| !named(c)) {
            self.told(
                TrialOutcome::Invalid,
                &name,
                "a font set the look does not name",
            );
            return;
        }
        let carried = carried.map(|c| (c.name.to_owned(), c.text.to_owned()));
        let lines = carried.as_ref().map(|(n, t)| (n.as_str(), t.as_str()));
        if let Some(font) = &font
            && let (Drawn::Fallback(why), _) = drawable(&self.etc, font, true, lines)
        {
            self.told(TrialOutcome::Inactive, &name, &why);
            return;
        }
        if let Some(vtlook) = &look.vtlook
            && !self
                .etc
                .join("looks")
                .join(format!("{vtlook}.vtlook"))
                .is_file()
        {
            self.told(
                TrialOutcome::Inactive,
                &name,
                &format!("no vtlook {vtlook}"),
            );
            return;
        }
        self.trial = Some(LookTrial {
            look: name.clone(),
            text: text.to_owned(),
            carried,
            started: trial_started(),
            before: (self.asked.clone(), self.points, self.palette.clone()),
            kept: false,
        });
        if let Some(points) = key("font-size").and_then(|v| v.parse().ok()) {
            self.points = points;
        }
        if let Some(palette) = key("palette") {
            self.palette = palette;
        }
        let font = font.unwrap_or_else(|| self.asked.clone());
        self.switch_to(&font, "the trial of a look");
        self.grid = self.fits();
        self.told(TrialOutcome::Running, &name, "its banner counts down");
    }

    /// Says how the trial of the look `look` goes, as `trial:?` reports
    /// it, and logs it with `why`.
    fn told(&mut self, outcome: vtium_term::TrialOutcome, look: &str, why: &str) {
        let _ = self.term.set_trial_outcome(outcome, look);
        self.log.push(format!(
            "trial of the look {look:?}: {}, {why}",
            outcome.word()
        ));
    }

    /// Whether the console runs every change of the vtium.conf
    /// `candidate` already, where `installed` is the vtium.conf it read:
    /// the console's answer `runs` to the trial of a Save's candidate.
    /// The real console lays the look its session kept over both files,
    /// under a section of its own for its head, and finds the same heads,
    /// rules, labels and policy, and every key set alike apart from those
    /// of looks no head draws. The stand-in decides the same way.
    ///
    /// References:
    /// - The UI spec's rules on every screen, rule 5: Save installs with no trial when the session already runs every change.
    /// - ADR-1516 D9: the stand-in console refuses what the real console refuses.
    pub fn runs_already(&mut self, installed: &str, candidate: &str) -> bool {
        self.settle();
        let kept = self
            .trial
            .as_ref()
            .filter(|t| t.kept)
            .map(|t| t.text.clone());
        let laid = |text: &str| match &kept {
            Some(look) => lay_look(text, &self.head, look),
            None => Some(text.to_owned()),
        };
        let (Some(old), Some(new)) = (laid(installed), laid(candidate)) else {
            return false;
        };
        let (Ok(a), Ok(b)) = (vtium_settings::parse(&old), vtium_settings::parse(&new)) else {
            return false;
        };
        let (a, b) = (a.config, b.config);
        let drawn = |name: &str| a.heads.iter().chain(&b.heads).any(|h| h.look == name);
        shape(&a) == shape(&b)
            && vtium_settings::keys::reload::changes(old.as_bytes(), new.as_bytes())
                .iter()
                .all(|c| {
                    matches!(&c.place, vtium_settings::keys::reload::Place::Look(name) if !drawn(name))
                })
    }

    /// Whether the trial of a look runs, so a key on the console answers
    /// it.
    pub fn trial_runs(&mut self) -> bool {
        self.settle();
        self.trial.as_ref().is_some_and(|t| !t.kept)
    }

    /// `key` pressed on the console's keyboard while the trial of a look
    /// runs: `k` keeps the look, and any other key puts back what the
    /// console drew before.
    pub fn press(&mut self, key: &str) {
        self.settle();
        let Some(t) = self.trial.as_mut().filter(|t| !t.kept) else {
            return;
        };
        if key == "k" || key == "K" {
            t.kept = true;
            let look = t.look.clone();
            self.told(vtium_term::TrialOutcome::Kept, &look, "k kept it");
        } else {
            self.back(
                vtium_term::TrialOutcome::Reverted,
                &format!("{key} went back"),
            );
        }
    }

    /// Ends a trial of a look whose countdown ran out with no key.
    fn settle(&mut self) {
        if self
            .trial
            .as_ref()
            .is_some_and(|t| !t.kept && t.started.elapsed() >= COUNT)
        {
            self.back(vtium_term::TrialOutcome::TimedOut, "no key came");
        }
    }

    /// Puts back what the console drew before the trial of a look, and
    /// says how the trial went.
    fn back(&mut self, outcome: vtium_term::TrialOutcome, why: &str) {
        let Some(t) = self.trial.take() else {
            return;
        };
        let (font, points, palette) = t.before;
        self.points = points;
        self.palette = palette;
        self.switch_to(&font, "the end of the trial of a look");
        self.grid = self.fits();
        self.told(outcome, &t.look, why);
    }

    fn grid_request(&mut self, request: vtium_term::GridRequest) {
        use vtium_term::Extent;
        let fit = self.fits();
        let side = |e: Extent, now: u32, most: u32| match e {
            Extent::Keep => now,
            Extent::Display => most,
            Extent::Cells(n) => u32::try_from(n).unwrap_or(u32::MAX).min(most),
        };
        self.grid = (
            side(request.cols, self.grid.0, fit.0),
            side(request.rows, self.grid.1, fit.1),
        );
        self.log.push(format!(
            "grid request {request:?}: grid {}x{}",
            self.grid.0, self.grid.1
        ));
    }

    /// The fact a `console` check reads, in the check's own words, once a
    /// trial whose countdown ran out has gone back.
    pub fn fact(&mut self, fact: vtium_use_cases::Fact) -> String {
        self.settle();
        use vtium_use_cases::Fact;
        match fact {
            Fact::Font => self.asked.clone(),
            Fact::Draws => match &self.drawn {
                Drawn::Set(set) => set.clone(),
                Drawn::Fallback(_) => BUILT_IN_FONT.to_owned(),
            },
            Fact::FellBack => if matches!(self.drawn, Drawn::Fallback(_)) {
                "yes"
            } else {
                "no"
            }
            .to_owned(),
            Fact::Cell => format!("{}x{}", self.cell.0, self.cell.1),
            Fact::Grid => format!("{}x{}", self.grid.0, self.grid.1),
            Fact::Palette => {
                if *self.term.palette() == self.colors {
                    self.palette.clone()
                } else {
                    "custom".to_owned()
                }
            }
            Fact::Runs => self.groups.join(" "),
        }
    }

    /// The text the terminal shows, a line a row, each row's end trimmed:
    /// the screen vtium-config drew last, as a person sees it.
    pub fn text(&self) -> String {
        let s = self.term.screen();
        (0..s.rows())
            .filter_map(|r| s.line(r))
            .map(|line| {
                let text: String = line
                    .cells()
                    .iter()
                    .map(|&c| match line.glyph(c) {
                        vtium_term::Glyph::Char(ch) => ch.to_string(),
                        vtium_term::Glyph::Cluster(s) => s.to_owned(),
                        vtium_term::Glyph::Empty => " ".to_owned(),
                    })
                    .collect();
                format!("{}\n", text.trim_end())
            })
            .collect()
    }

    /// Every fact at once, which a case that changes nothing compares
    /// with the start.
    pub fn facts(&mut self) -> String {
        use vtium_use_cases::Fact;
        [
            Fact::Font,
            Fact::Draws,
            Fact::Cell,
            Fact::Grid,
            Fact::Palette,
        ]
        .into_iter()
        .map(|f| self.fact(f))
        .collect::<Vec<_>>()
        .join(" ")
    }
}

/// The display groups the vtium.conf `text` declares, by their names, as
/// vtium runs it: a file that declares none runs the compiled-in flow,
/// whose one display group is `console`.
fn groups(text: &str) -> Vec<String> {
    let heads: Vec<String> = vtium_settings::parse(text)
        .map(|p| p.config.heads.into_iter().map(|h| h.name).collect())
        .unwrap_or_default();
    if heads.is_empty() {
        vec!["console".to_owned()]
    } else {
        heads
    }
}

/// The pixel height of `points` at the density `dpi`, to the nearest
/// pixel, as vtium's own conversion rounds it.
fn points_to_pixels(points: u32, dpi: f64) -> u32 {
    let pixels = (f64::from(points) * dpi / 72.0).round();
    if pixels >= 1.0 && pixels < f64::from(u32::MAX) {
        // held inside u32's range just above
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "held inside u32's range"
        )]
        let p = pixels as u32;
        p
    } else {
        1
    }
}

/// What a console on the machine whose configuration lies in `etc` draws
/// for the font `name`, and the cell its font has of its own: a built-in
/// font by its name; else the font set `carried`, its name and lines, that
/// the trial of a look carries, where it bears the name, or else the font
/// set `etc/fonts/NAME.vtfrit`, whose every font file exists and is
/// active, or for the trial of a look, `tried`, is one vtium's trial draws
/// though the batch does not list it; else the built-in font, with the
/// reason. A carried set is read as a set file, with its layers from the
/// frits' directory: the console writes it to `etc/run/trial` to read it.
///
/// The batch is read as vtium reads it, batch.conf with the packages' and
/// root's lists ([`machine_batch`]). A trial draws a file the batch does
/// not list where vtium's trial does: in one of the font folders of the
/// installed vtium.conf, `font-paths` or else the system font folders, and
/// not turned off by a `-` line for the file or a folder above it, or by
/// root's entry that turns off a package's list that names it. Every font
/// file of the stand-in machine is installed for everyone.
///
/// References:
/// - The UI spec's fonts and looks page, decision 1 (docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md): Use draws a font that is installed for everyone and trusted but not active yet.
/// - ADR-1205 D4: a `-` line turns a file and the folders below it off, and a list root turned off is turned off on purpose.
fn drawable(
    etc: &Path,
    name: &str,
    tried: bool,
    carried: Option<(&str, &str)>,
) -> (Drawn, (u32, u32)) {
    if let Some((_, cell)) = BUILT_IN.iter().find(|(n, _)| *n == name) {
        return (Drawn::Set(name.to_owned()), *cell);
    }
    let fallback = |why: String| (Drawn::Fallback(why), (8, 16));
    let file = format!("{name}.vtfrit");
    let path = match carried.filter(|(n, _)| *n == name) {
        Some((_, lines)) => {
            let dir = etc.join("run/trial");
            let written =
                std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(dir.join(&file), lines));
            if let Err(e) = written {
                return fallback(format!("the carried set {name}: {e}"));
            }
            dir.join(&file)
        }
        None => etc.join("fonts").join(&file),
    };
    let layers = etc.join("fonts").join("layers");
    let frit = match vtium_font_helper::frit::Frit::load_in(&path, &layers) {
        Ok(frit) => frit,
        Err(e) => return fallback(format!("{}: {e}", path.display())),
    };
    let machine = etc.parent().and_then(Path::parent).unwrap_or(etc);
    let batch = machine_batch(etc, machine);
    let folders = machine_folders(etc, machine);
    let off = |p: &Path| p.ancestors().any(|a| batch.turns_off(a)) || batch.masked_by(p).is_some();
    let active = |p: &Path| {
        batch.holds(p) || (tried && vtium_settings::fontpath::inside(p, &folders) && !off(p))
    };
    let mut own = frit.cell.map(|c| (c.width, c.height));
    for source in &frit.sources {
        use vtium_font_helper::frit::Origin;
        let file = match &source.origin {
            Origin::Bdf(p) | Origin::File(p) | Origin::Hex(p) | Origin::Outline(p) => p,
            _ => continue,
        };
        if !active(file) {
            return fallback(format!("{} is not active", file.display()));
        }
        let Ok(bytes) = std::fs::read(file) else {
            return fallback(format!("{} is missing", file.display()));
        };
        if own.is_none()
            && let Origin::Bdf(_) = source.origin
        {
            match vtium_font_helper::bdf::font(&bytes) {
                Ok(font) => own = Some((font.cell.width, font.cell.height)),
                Err(e) => return fallback(format!("{}: {e:?}", file.display())),
            }
        }
    }
    match own {
        Some(cell) => (Drawn::Set(name.to_owned()), cell),
        None => fallback(format!("{name} has no bitmap font that sets its cell")),
    }
}

/// The batch of the machine whose configuration lies in `etc`, under the
/// machine's root folder `machine`, as vtium reads it: batch.conf, the
/// package's lists in `usr/share/vtium/batch.d` and root's in
/// `etc/batch.d`, under the trust rule of the user the test runs as.
fn machine_batch(etc: &Path, machine: &Path) -> vtium_settings::batch::Batch {
    use std::os::unix::fs::MetadataExt;
    let places = vtium_settings::batch::Places {
        file: etc.join("batch.conf"),
        vconsole_conf: PathBuf::from("/dev/null"),
        cmdline: PathBuf::from("/dev/null"),
        fonts: machine.join("usr/share/vtium/fonts"),
        console_font_folders: Vec::new(),
        ..vtium_settings::batch::Places::system()
    };
    let uid = std::fs::metadata(etc).map_or(0, |m| m.uid());
    let trust = vtium_settings::Trust::owner(uid).below(machine);
    vtium_settings::batch::Batch::system(&places, &trust).batch
}

/// The font folders of the installed vtium.conf in `etc`, as vtium finds
/// a font file the batch does not list: the folders its `font-paths`
/// names, else the system font folders, each of those under the machine's
/// root folder `machine`.
fn machine_folders(etc: &Path, machine: &Path) -> Vec<PathBuf> {
    use vtium_settings::fontpath;
    let text = std::fs::read_to_string(etc.join("vtium.conf")).unwrap_or_default();
    let font_paths = vtium_settings::setting(&text, "font-paths");
    let system = fontpath::folders(None);
    fontpath::folders(font_paths.as_deref())
        .into_iter()
        .map(|folder| match folder.strip_prefix("/") {
            Ok(rest) if system.contains(&folder) => machine.join(rest),
            _ => folder,
        })
        .collect()
}

/// The value vtium takes for `key` on the head `head` when it runs the
/// vtium.conf `text`: the head's own section, else its look's, else the
/// top level's, as vtium-settings reads them.
/// `text`, a vtium.conf, with the look in the section `look` laid under
/// the section `trial.HEAD` and given to the head `head`, as the real
/// console lays a look a session kept; `None` where it has no place.
fn lay_look(text: &str, head: &str, look: &str) -> Option<String> {
    use vtium_settings::{Of, SectionEdit, add_section, remove_section, set_key};
    let look = vtium_settings::sections(look.as_bytes())?
        .parsed
        .config
        .looks
        .into_iter()
        .next()?;
    let section = format!("trial.{head}");
    let of = Of::Look(&section);
    let mut text = match remove_section(text, of) {
        Ok(text) => text,
        Err(SectionEdit::NoSection(_)) => text.to_owned(),
        Err(_) => return None,
    };
    text = add_section(&text, of).ok()?;
    for setting in &look.settings {
        text = set_key(&text, of, setting.key.name, Some(&setting.value)).ok()?;
    }
    if let Some(vtlook) = &look.vtlook {
        text = set_key(&text, of, "vtlook", Some(vtlook)).ok()?;
    }
    set_key(&text, Of::Head(head), "look", Some(&section)).ok()
}

/// `config` with the looks, the heads' keys and every line number left
/// out: what declares its heads, rules, labels and policy.
fn shape(config: &vtium_settings::Config) -> vtium_settings::Config {
    let mut shape = config.clone();
    shape.looks.clear();
    for head in &mut shape.heads {
        head.line = 0;
        head.look_line = 0;
        head.consoles_line = 0;
        head.settings.clear();
    }
    for rule in shape
        .rules
        .iter_mut()
        .chain(shape.tail.iter_mut().flatten())
    {
        rule.line = 0;
    }
    for label in &mut shape.labels {
        label.line = 0;
    }
    shape
}

fn head_value(text: &str, head: &str, key: &str) -> Option<String> {
    section_value(text, head, key).or_else(|| vtium_settings::setting(text, key))
}

/// The value the head `head`'s own section, or its look's, sets for
/// `key` in the vtium.conf `text`, as vtium-settings reads the sections.
fn section_value(text: &str, head: &str, key: &str) -> Option<String> {
    let config = vtium_settings::sections(text.as_bytes()).map(|r| r.parsed.config)?;
    let h = config.head(head)?;
    config
        .settings(h)
        .into_iter()
        .find(|(_, s)| s.key.name == key)
        .map(|(_, s)| s.value.clone())
}
