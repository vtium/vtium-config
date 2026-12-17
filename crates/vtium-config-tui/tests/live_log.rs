//! A macro's live run logs each real command before it acts: Use's
//! request for the trial of a look, and Save's privileged step with the install
//! bundle's folder. Install as a system font runs no command of its own:
//! it is a change of the document, which Save installs. A command that cannot be logged
//! does not act, and its step fails.
//!
//! Each test plays a live macro through the loop the binary runs, on the
//! screen map's machine and the large machine, at 100×30 and 80×25. A
//! stand-in console answers the TUI's questions as a vtium console does,
//! records each font switch and each request for the trial of a look it
//! takes, and keeps each look it tries, and a stand-in machine records
//! each install and save, in one list with the log's lines, so the order
//! shows that each line comes before what it logs.
//!
//! References:
//! - ADR-1208 D5, "A live run says what it does": each real command is
//!   logged before it runs, naming the macro, its line and the command,
//!   and one that cannot be logged does not run.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use ratatui_core::layout::Rect;
use ratatui_core::terminal::Frame;
use vtium_config_core::apply::Placement;
use vtium_config_core::document::{self, Edit, Installed};
use vtium_config_core::draft::Plan;
use vtium_config_core::flowmodel::Present;
use vtium_config_core::ui::{Action, Change, Command, Shared};
use vtium_config_macro::parse;
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{App, Size};
use vtium_config_tui::live::machine::{Machine as Loop, Ready};
use vtium_config_tui::player::{Log, Options, Outcome, Pace, Player};
use vtium_config_tui::port::{self, Port, Wake};
use vtium_config_tui::save::Saved;
use vtium_config_widgets::tab::Tab;

use common::{Machine, SIZES};

/// What the stand-in console, the stand-in machine and the log did, in
/// order.
type Did = Rc<RefCell<Vec<String>>>;

/// The font the stand-in console draws when the TUI starts.
const START: &str = "terminus";

/// The person's own font file, which Install as a system font copies.
const OWN: &str = "/home/user/.local/share/fonts/Mine-Regular.ttf";

/// The install bundle's folder the stand-in machine names for Save.
const BUNDLE: &str = "/var/tmp/vtium-config-bundle-4242";

/// The macro: Use a look, which the saved configuration already gives
/// the console's display group, and which the stand-in console's banner
/// keeps, Install as a system font, then a
/// change and Save. The comments keep the steps' lines apart from the line
/// numbers of the file, as a macro's own comments do. On the screen map's
/// machine, the look's font set proof names JetBrains Mono, which the
/// machine lacks, so Use asks first and the Enter on line 4 answers it;
/// the large machine's looks name a font set it does not hold, which
/// asks nothing, and its line 4 is empty.
fn macro_on(machine: Machine) -> String {
    let answer = if machine == Machine::Map { "Enter" } else { "" };
    format!(
        "\
# Use, Install as a system font, and Save, in a live run.
Set Live
u
{answer}
# vtium's banner keeps the look.
Alt+N
Alt+A
i
y
Space
Ctrl+S
Enter
"
    )
}

/// The line of [`macro_on`] whose key makes Use go on and log its request:
/// the Enter that answers the question on the screen map's machine, `u`
/// on the large one.
fn use_line(machine: Machine) -> usize {
    if machine == Machine::Map { 4 } else { 3 }
}

/// The macro's name, as the log's lines give it.
const FILE: &str = "live-log.vtmacro";

/// The first tab, the Looks tab's stand-in: `u` uses the document's first
/// look.
struct Looks;

impl Tab<Shared, Action, Command> for Looks {
    fn name(&self) -> &'static str {
        "Looks"
    }

    fn letter(&self) -> char {
        'l'
    }

    fn node(&self) -> &'static str {
        "looks"
    }

    fn draw(&self, _shared: &Shared, _frame: &mut Frame<'_>, _area: Rect) {}

    fn update(&mut self, shared: &Shared, action: Action) -> Vec<Command> {
        match action.row {
            "u.view.looks" => first_look(shared)
                .map(|(look, _)| vec![Command::Change(Change::Use(look))])
                .unwrap_or_default(),
            _ => Vec::new(),
        }
    }
}

/// The document's first look, and its size in points.
fn first_look(shared: &Shared) -> Option<(String, u32)> {
    vtium_config_core::flowmodel::build(shared.document().text(), &shared.present, None)
        .looks
        .first()
        .map(|l| (l.name.clone(), l.points))
}

/// The second tab: a font of the person's own, which Space marks in the
/// document.
struct Fonts;

impl Tab<Shared, Action, Command> for Fonts {
    fn name(&self) -> &'static str {
        "Fonts"
    }

    fn letter(&self) -> char {
        'n'
    }

    fn node(&self) -> &'static str {
        "fonts"
    }

    fn draw(&self, _shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
        frame.buffer_mut().set_stringn(
            area.x,
            area.y,
            "  Mine-Regular.ttf",
            usize::from(area.width),
            ratatui_core::style::Style::default(),
        );
    }

    fn update(&mut self, shared: &Shared, action: Action) -> Vec<Command> {
        match action.row {
            "space.view.fonts" => {
                let text = format!("{}# marked\n", shared.document().text());
                vec![Command::Change(Change::Document(document::Change::new(
                    "marked",
                    Edit::Text(text),
                )))]
            }
            _ => Vec::new(),
        }
    }

    fn own_font(&self, _shared: &Shared) -> Option<PathBuf> {
        Some(PathBuf::from(OWN))
    }
}

/// A machine that runs nothing: it readies any font, records the save, and
/// hands the log each command as the real machine names it.
struct StandIn {
    did: Did,
}

impl Loop for StandIn {
    fn devices(&mut self) -> Option<Present> {
        None
    }

    fn ready_font(&mut self, source: &Path) -> Result<Ready, String> {
        Ok(Ready {
            source: source.to_path_buf(),
            target: PathBuf::from("/usr/local/share/fonts/Mine-Regular.ttf"),
            placement: Placement::New,
        })
    }

    fn installed(&mut self) -> Result<Installed, String> {
        Ok(Installed::default())
    }

    fn save(&mut self, name: &str, _plan: &Plan) -> Result<Saved, String> {
        self.did.borrow_mut().push(format!("save {name}"));
        Err("the stand-in saves nothing".to_owned())
    }

    /// Hands `before` the command the real step runs, with the bundle's
    /// folder, then saves as the stand-in does.
    fn save_logged(
        &mut self,
        name: &str,
        plan: &Plan,
        before: vtium_config_tui::save::privileged::Before<'_>,
    ) -> Result<Saved, String> {
        before(&format!("sudo vtium-config apply {BUNDLE}"))?;
        self.save(name, plan)
    }
}

/// A log that records each line, or refuses every line.
struct Logged {
    did: Did,
    refuse: bool,
}

impl Log for Logged {
    fn line(&mut self, line: &str) -> Result<(), String> {
        if self.refuse {
            return Err("the journal is gone".to_owned());
        }
        self.did.borrow_mut().push(format!("log {line}"));
        Ok(())
    }
}

/// A vtium console: it answers XTVERSION, each OSC 50 query with the font
/// it draws, the trial query with how the trial of a look goes, and DA1,
/// takes each OSC 50 switch and each request for the trial of a look and
/// records it, and ends each wait the update asks for at once. A person at
/// its banner keeps each look it tries, once vtium-config has heard that
/// the trial runs.
struct Console {
    size: Size,
    font: String,
    /// The last trial of a look, as the console's `trial:?` reports it
    /// after `trial:`.
    trial: Option<String>,
    replies: VecDeque<u8>,
    armed: bool,
    did: Did,
}

impl Console {
    fn new(size: Size, did: &Did) -> Console {
        Console {
            size,
            font: START.to_owned(),
            trial: None,
            replies: VecDeque::new(),
            armed: false,
            did: Rc::clone(did),
        }
    }

    /// Reads one OSC 50 sequence's text as the console does: the font's
    /// query, the trial's query, the request for the trial of a look, or a
    /// switch it takes. The trial's query reports a trial that runs once,
    /// and then that the person kept the look.
    fn osc_50(&mut self, text: &str) {
        if text == "?" {
            let reply = format!("\x1b]50;{}\x1b\\", self.font);
            self.replies.extend(reply.into_bytes());
            return;
        }
        if text == "trial:?" {
            let ran = self.trial.clone().unwrap_or_default();
            if let Some(look) = ran.strip_prefix("running:") {
                self.trial = Some(format!("kept:{look}"));
            }
            let reply = format!("\x1b]50;trial:{ran}\x1b\\");
            self.replies.extend(reply.into_bytes());
            return;
        }
        if let Some(encoded) = text.strip_prefix("trial:look:") {
            let look = look_of(encoded);
            self.did
                .borrow_mut()
                .push(format!("console trial:look {look}"));
            self.trial = Some(format!("running:{look}"));
            return;
        }
        self.did.borrow_mut().push(format!("console {text}"));
        self.font = text.to_owned();
    }
}

/// The name of the look whose section the request's base64 `encoded`
/// carries.
fn look_of(encoded: &str) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let (mut bits, mut held, mut bytes) = (0u32, 0u32, Vec::new());
    for b in encoded.trim_end_matches('=').bytes() {
        let v = ALPHABET.iter().position(|&a| a == b).expect("base64");
        bits = (bits << 6) | u32::try_from(v).expect("six bits");
        held += 6;
        if held >= 8 {
            held -= 8;
            bytes.push(u8::try_from((bits >> held) & 0xff).expect("a byte"));
        }
    }
    let text = String::from_utf8(bytes).expect("UTF-8");
    text.lines()
        .find_map(|l| l.trim().strip_prefix("[look ")?.strip_suffix(']'))
        .expect("a look's section")
        .to_owned()
}

impl Port for Console {
    fn size(&mut self) -> Size {
        self.size
    }

    fn write(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        let text = String::from_utf8_lossy(bytes).into_owned();
        let mut rest = text.as_str();
        while let Some(at) = rest.find('\x1b') {
            rest = rest.get(at..).expect("an escape");
            if let Some(after) = rest.strip_prefix("\x1b[>q") {
                self.replies.extend(b"\x1bP>|vtium(0.1.0)\x1b\\");
                rest = after;
            } else if let Some(after) = rest.strip_prefix("\x1b[c") {
                self.replies.extend(b"\x1b[?62;22c");
                rest = after;
            } else if let Some(after) = rest.strip_prefix("\x1b]50;") {
                let end = after.find("\x1b\\").expect("OSC 50 ends with ST");
                let name = after.get(..end).expect("the name").to_owned();
                self.osc_50(&name);
                rest = after.get(end + 2..).expect("the rest");
            } else {
                rest = rest.get(1..).expect("the rest");
            }
        }
        Ok(())
    }

    fn arm(&mut self, _after: Duration) {
        self.armed = true;
    }

    /// The replies due first, then the end of a wait, and once neither
    /// is due, a hangup.
    fn wait(&mut self) -> std::io::Result<Vec<Wake>> {
        if !self.replies.is_empty() {
            let bytes: Vec<u8> = self.replies.drain(..).collect();
            return Ok(vec![Wake::Bytes(bytes)]);
        }
        if std::mem::take(&mut self.armed) {
            return Ok(vec![Wake::Timeout]);
        }
        Ok(vec![Wake::Signal(1)])
    }

    fn step_aside(
        &mut self,
        aside: &mut dyn FnMut() -> std::io::Result<()>,
    ) -> std::io::Result<()> {
        aside()
    }
}

/// `machine`'s shared state with its changes saved, as a live run needs.
fn saved(machine: Machine) -> Shared {
    let mut shared = common::console_shared(machine);
    let content = shared.document().content().clone();
    let installed =
        vtium_config_tui::player::scratch::would_install(shared.document().installed(), &content);
    shared.documents.saved(installed);
    shared
}

/// Plays [`macro_on`] live on `machine` at `size`, with a log that refuses
/// every line where `refuse` holds. Returns the player and what was done,
/// in order.
fn play(machine: Machine, size: (u16, u16), refuse: bool) -> (Player, Vec<String>) {
    let did = Did::default();
    let mut options = Options::new(FILE, Pace::Off);
    options.live = true;
    options.out = Some(Box::new(std::io::sink()));
    options.log = Some(Box::new(Logged {
        did: Rc::clone(&did),
        refuse,
    }));
    let m = parse(&macro_on(machine)).expect("the macro parses");
    let mut player = Player::new(&m, options).expect("a player");
    let grid = Size::grid(size.0, size.1);
    let tabs: Vec<BoxTab> = vec![Box::new(Looks), Box::new(Fonts)];
    let mut app = App::new(tabs, saved(machine), grid, false);
    player.start(&mut app).expect("the live run starts");
    let mut console = Console::new(grid, &did);
    let mut stand_in = StandIn {
        did: Rc::clone(&did),
    };
    port::drive_with(&mut console, &mut stand_in, app, Some(&mut player)).expect("the loop");
    let done = did.borrow().clone();
    (player, done)
}

/// The log's line for the command `command` of the macro's line `line`.
fn logged(line: usize, command: &str) -> String {
    format!("log live macro {FILE} line {line} runs: {command}")
}

#[test]
fn a_live_run_logs_use_and_save_s_folder_before_each_acts_and_the_font_s_install_waits_for_save() {
    for machine in Machine::BOTH {
        for size in SIZES {
            let what = format!("{} {}x{}", machine.name(), size.0, size.1);
            let (player, did) = play(machine, size, false);
            assert_eq!(player.outcome(), &Outcome::Passed, "{what}: {did:?}");
            let shared = machine.shared();
            let name = shared.document().name().to_owned();
            let (look, _) = first_look(&shared).expect("a look");
            assert_eq!(
                did,
                vec![
                    logged(
                        use_line(machine),
                        &vtium_config_tui::live::words::use_command(&look)
                    ),
                    format!("console trial:look {look}"),
                    logged(12, &format!("sudo vtium-config apply {BUNDLE}")),
                    format!("save {name}"),
                ],
                "{what}"
            );
        }
    }
}

#[test]
fn a_request_of_use_that_cannot_be_logged_leaves_the_console_as_it_was_and_fails_its_step() {
    for machine in Machine::BOTH {
        for size in SIZES {
            let what = format!("{} {}x{}", machine.name(), size.0, size.1);
            let (player, did) = play(machine, size, true);
            let Outcome::Failed { report, .. } = player.outcome() else {
                panic!("{what}: the run did not fail: {:?}", player.outcome());
            };
            let key = if machine == Machine::Map {
                "Enter"
            } else {
                "u"
            };
            let line = use_line(machine);
            assert!(
                report.starts_with(&format!(
                    "{FILE}:{line}: {key}: vtium-config cannot log the command, so it does not run it: the journal is gone"
                )),
                "{what}: {report}"
            );
            assert!(did.is_empty(), "{what}: nothing acted: {did:?}");
        }
    }
}
