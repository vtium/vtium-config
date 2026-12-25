//! The TUI's screen baselines: each screen of vtium-config's TUI that the
//! maintainer reviews as a picture, reached by its keys from the start and
//! written as text under `tests/screens/`, one file a screen at a size,
//! such as `effects-80x25.txt`.
//!
//! Each screen runs the TUI that the binary runs, the six tabs in vtium-config-tui's
//! App, over the screen map's machine or the large machine from
//! vtium-config-core's fixtures, in a stand-in vtium console that switches
//! fonts. Every effect a key causes is answered at once, as the loop
//! answers it, so the screen is the one the TUI rests on after the keys.
//! A frame is drawn once the TUI has started, before the first key, as
//! the loop draws one, because a tab reads what its panes cut from the
//! viewer it was last drawn in.
//! The test draws the screen with ratatui's TestBackend, and checks that
//! the bytes the TUI sends for the same frame draw the same text in
//! vtium-term.
//!
//! A baseline that `unapproved.tsv` lists judges nothing until the
//! maintainer approves it: the test names a drift and passes, and
//! `VTIUM_CONFIG_BLESS=1` writes it again. A baseline it does not list is
//! approved, and a difference fails. With `VTIUM_CONFIG_SHOTS=DIR`, the test
//! also writes each screen's bytes and text into DIR, which `make
//! tui-shots` draws as PNGs through vtium's renderer.
//!
//! References:
//! - ADR-1201 D8: the screen baselines judge nothing until the maintainer
//!   reviews their layout.
//! - ADR-1206 D10, "Designed for 100×30, usable at 80×25": each screen is
//!   drawn at both sizes.
//! - ADR-1206 D9: the binary builds the six tabs and hands them to the
//!   shell, as this test does.

#[path = "common/screen.rs"]
mod screen;
#[path = "common/stand_in.rs"]
mod stand_in;

use stand_in::{CASCADE_MAX, START_FONT, base64_decode, outcome};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use vtium_config_core::document::{Base, Content, Document, Documents, InMemory, Installed};
use vtium_config_core::draft::After;
use vtium_config_core::fixture;
use vtium_config_core::flowmodel::Present;
use vtium_config_core::ui::{Effect, Op, Shared};
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{App, Event, Size};
use vtium_config_tui::editor::Edited;
use vtium_config_tui::port::Painter;
use vtium_config_tui::save::{Came, Saved, Step};
use vtium_config_widgets::keys::{Key, Reply};
use vtium_settings::{Class, Edid, Identity};

/// Where a screen starts: the machine, its open configuration, and the
/// console it runs in.
#[derive(Clone, Copy, Debug)]
enum Start {
    /// The screen map's machine: two displays, a keyboard and a power
    /// button, and the configuration workstation with one change not
    /// saved, in a vtium console that takes each font it is sent.
    Map,
    /// The screen map's machine in a vtium console that refuses each font
    /// it is sent, as it refuses one that root has not installed and
    /// trusted.
    Refusing,
    /// The first preview has just received a failed greeting.
    NoPreview(fn() -> String),
    /// The first request timed out.
    Timeout,
    /// The large machine: ten cards of four displays, sixty inputs,
    /// twelve configurations and thirty versions.
    Large,
    /// The screen map's fonts and resources, with the configuration
    /// `name` open, holding the installed vtium.conf `conf`, on a machine
    /// whose devices are `devices`.
    Conf {
        name: &'static str,
        conf: &'static str,
        devices: fn() -> Vec<Identity>,
    },
    /// The screen map's machine after someone edits the installed
    /// vtium.conf by hand while the document holds its change not saved:
    /// [`HAND_EDIT`] above its `version = 1`.
    HandEdited,
    /// A fresh machine, vtium and vtium-fonts just installed, with the
    /// configuration of the how-to guide's scenarios installed and open:
    /// one look, my-look, which the terminal console uses.
    FreshLook,
}

/// The line someone adds to the installed vtium.conf by hand in
/// [`Start::HandEdited`].
const HAND_EDIT: &str = "dpms-timeout=300";

/// The configuration of [`Start::FreshLook`], which the how-to guide's
/// scenarios start from too.
const MY_LOOK: &str = include_str!("../../../docs/scenarios/my-look.conf");

impl Start {
    /// The shared state at start. On a fixture's machine, it holds what
    /// `vtium check-config` finds in the open configuration, as the loop
    /// records it after its first check.
    fn shared(self) -> Shared {
        match self {
            Start::Map
            | Start::Refusing
            | Start::HandEdited
            | Start::NoPreview(_)
            | Start::Timeout => {
                let mut shared = fixture::padnoir::shared();
                fixture::padnoir::checked(&mut shared);
                // a session of the terminal desk, as `VTIUM_HEAD` names it
                shared.machine.head = Some("desk".to_owned());
                shared
            }
            Start::Large => {
                let mut shared = fixture::large::shared();
                fixture::large::checked(&mut shared);
                shared
            }
            Start::FreshLook => {
                let mut shared = fixture::fresh::shared();
                let content = Content {
                    text: MY_LOOK.to_owned(),
                    base: Base::of(Some(MY_LOOK)),
                    ..Content::default()
                };
                let installed = Installed {
                    text: Some(MY_LOOK.to_owned()),
                    frits: fixture::fresh::frits(),
                    schemes: Default::default(),
                };
                let name = fixture::fresh::NAME;
                let desk = InMemory::new().with_draft(name, content.clone());
                shared.documents =
                    Documents::new(Document::new(name, content, installed), Box::new(desk));
                shared.read_fonts(fixture::fresh::reads());
                fixture::fresh::checked(&mut shared);
                shared
            }
            Start::Conf {
                name,
                conf,
                devices,
            } => {
                let mut shared = fixture::padnoir::shared();
                let content = Content {
                    text: conf.to_owned(),
                    base: Base::of(Some(conf)),
                    ..Content::default()
                };
                let installed = Installed {
                    text: Some(conf.to_owned()),
                    frits: fixture::padnoir::frits(),
                    schemes: Default::default(),
                };
                let desk = InMemory::new().with_draft(name, content.clone());
                shared.documents =
                    Documents::new(Document::new(name, content, installed), Box::new(desk));
                shared.present = Present {
                    devices: devices(),
                    udev: true,
                };
                shared
            }
        }
    }

    /// Whether the console takes a font it is sent.
    fn takes(self) -> bool {
        !matches!(self, Start::Refusing)
    }
}

/// The six tabs, in the top row's order, as the binary builds them over
/// `shared`.
fn tabs(shared: &Shared) -> Vec<BoxTab> {
    vtium_config::start::tabs(true, vtium_config::start::Start::Tabs, shared)
}

/// The TUI with a stand-in console and machine around it.
struct Bench {
    app: App,
    /// The font the stand-in console draws.
    font: String,
    /// The last trial of a look, as the console's `trial:?` reports it
    /// after `trial:`.
    trial: Option<String>,
    /// Whether the console takes a font the TUI asks it to switch to, and
    /// the trial of a look; one that refuses keeps the font it draws, and
    /// reports the look's trial as one that needs a resource that is not
    /// active.
    takes: bool,
    present: Present,
    installed: Installed,
    summary: Option<(String, u32)>,
    exited: bool,
}

impl Bench {
    /// The TUI at its start at `cols` by `rows` over `shared`, in a vtium
    /// console that takes each font where `takes` holds.
    fn start(start: Start, cols: u16, rows: u16) -> Bench {
        let shared = start.shared();
        let takes = start.takes();
        let present = shared.present.clone();
        let mut installed = shared.document().installed().clone();
        if matches!(start, Start::HandEdited) {
            let text = installed.text.take().unwrap_or_default();
            installed.text =
                Some(text.replacen("version = 1\n", &format!("{HAND_EDIT}\nversion = 1\n"), 1));
        }
        let size = Size::grid(cols, rows);
        let mut bench = Bench {
            app: App::new(tabs(&shared), shared, size, true),
            font: START_FONT.to_owned(),
            trial: None,
            takes,
            present,
            installed,
            summary: None,
            exited: false,
        };
        // the TUI opens on the Flow tab, and the baselines' keys are written
        // from the Fonts tab, the first in the top row
        bench.app.go_to_tab(0);
        // the loop hands the App the screen's size before anything else,
        // and draws the first frame before it reads a key
        bench.event(Event::Resize(size));
        bench.screen();
        bench
    }

    // A summary requested while moving through the list may be for
    // an earlier row. Let the loop ask for the highlighted row.
    fn selected_summary(&mut self) -> (String, u32) {
        let first = self.summary.take().expect("a summary was requested");
        self.event(Event::Helped(
            vtium_config_tui::live::helper::Helped::Nothing,
        ));
        self.summary.take().unwrap_or(first)
    }

    /// Presses the key `name`, written as the key table writes it, such
    /// as `Ctrl-S`, `Down` or `q`, and answers everything it causes.
    fn press(&mut self, name: &str) {
        let key = Key::named(name).unwrap_or_else(|| panic!("no key is named {name}"));
        assert!(!self.exited, "the TUI exited before {name}");
        self.event(Event::Key(key));
        // the wait for the console's reply ends once the TUI is leaving
        if !self.exited && self.app.leaving().is_some() {
            self.event(Event::Timeout);
        }
    }

    /// Presses each key of `script`, the key table's names apart by
    /// spaces, where `Down*15` presses Down fifteen times.
    fn keys(&mut self, script: &str) {
        for word in script.split_whitespace() {
            let (name, times) = match word.split_once('*') {
                Some((name, n)) => (name, n.parse().unwrap_or_else(|_| panic!("{word}"))),
                None => (word, 1usize),
            };
            for _ in 0..times {
                self.press(name);
            }
        }
    }

    fn event(&mut self, event: Event) {
        let effects = self.app.event(event);
        let mut queue: VecDeque<Effect> = effects.into();
        let mut n = 0usize;
        while let Some(effect) = queue.pop_front() {
            n = n.saturating_add(1);
            assert!(n < CASCADE_MAX, "one key caused {n} effects");
            if self.exited {
                break;
            }
            let event = match effect {
                Effect::Write(bytes) | Effect::Trial { bytes, .. } => {
                    for reply in self.console(&bytes) {
                        queue.extend(self.app.event(Event::Reply(reply)));
                    }
                    continue;
                }
                Effect::Exit(_) => {
                    self.exited = true;
                    continue;
                }
                Effect::Desk(Op::Devices) => Event::Devices(Some(self.present.clone())),
                Effect::Desk(Op::SystemFont { name, paths }) => stand_in::ready(name, paths),
                Effect::Desk(Op::Prepare) => Event::Save(Came::Read(Ok(self.installed.clone()))),
                // the system's file: the step asks first, as sim.rs's
                // stand-in does, and saves nothing yet
                Effect::Install(plan) if plan.after == After::Caller => {
                    stand_in::ask(&self.installed)
                }
                Effect::Summary { font, height } => {
                    self.summary = Some((font, height));
                    continue;
                }
                Effect::Install(plan) => {
                    if let Some(content) = &plan.reviewed {
                        self.installed.text = Some(content.text.clone());
                    }
                    let mut saved = Saved::done(
                        self.installed.clone(),
                        "vtium-config apply: installed.".into(),
                    );
                    if plan.after == After::Restart {
                        saved.step = Step::Done(outcome(plan.after));
                    }
                    Event::Save(Came::Saved(Ok(saved)))
                }
                Effect::Editor { text, .. } => Event::Edited(Ok(Edited {
                    text,
                    problems: Vec::new(),
                    count: 0,
                })),
                // the check, the versions, the previews and the font
                // helper's answers wait, as a loop with no font helper
                // leaves them
                _ => continue,
            };
            queue.extend(self.app.event(event));
        }
    }

    /// The stand-in console reads `bytes` and answers the TUI's queries in
    /// order: XTVERSION with vtium's name, DA1, each OSC 50 query with the
    /// font it draws, and the trial query with how the last trial of a look
    /// goes: it runs, where the console takes it, since nobody presses a
    /// key in its banner. It takes each OSC 50 switch where it takes fonts.
    /// It answers no kitty graphics query, so the previews show their
    /// written form.
    fn console(&mut self, bytes: &[u8]) -> Vec<Reply> {
        let text = String::from_utf8_lossy(bytes);
        stand_in::replies(&text, true, |name| {
            if name == "?" {
                return Some(self.font.clone());
            }
            if name == "trial:?" {
                let ran = self.trial.as_deref().unwrap_or_default();
                return Some(format!("trial:{ran}"));
            }
            if let Some(encoded) = name.strip_prefix("trial:look:") {
                let look = look_of(encoded);
                let outcome = if self.takes { "running" } else { "inactive" };
                self.trial = Some(format!("{outcome}:{look}"));
            } else if self.takes {
                self.font = name.to_owned();
            }
            None
        })
    }

    fn screen(&self) -> String {
        screen::text(&self.app)
    }

    /// The bytes the TUI sends to show this screen on a terminal that
    /// shows nothing yet: the alternate screen and the cursor hidden, as
    /// the port enters, then the whole frame, as the TUI's own Backend
    /// writes it.
    fn bytes(&self) -> Vec<u8> {
        let mut painter = Painter::new(true).unwrap_or_else(|e| panic!("a painter: {e}"));
        let frame = painter
            .frame(&self.app)
            .unwrap_or_else(|e| panic!("a frame: {e}"));
        [vtium_config_tui::port::ENTER, &frame].concat()
    }
}

/// The screen `bytes` leave in vtium-term at `cols` by `rows`, one line a
/// row with its trailing spaces cut, as `make tui-shots` reads it.
fn played(bytes: &[u8], cols: u16, rows: u16) -> String {
    use vtium_term::{Glyph, Terminal};
    let mut t = Terminal::new(usize::from(cols), usize::from(rows), 0);
    let mut rest = bytes;
    while !rest.is_empty() {
        let taken = t.input(rest);
        t.take_replies();
        if taken == 0 {
            break;
        }
        rest = rest.get(taken..).unwrap_or_default();
    }
    let s = t.screen();
    (0..s.rows())
        .filter_map(|r| s.line(r))
        .map(|line| {
            let row: String = line
                .cells()
                .iter()
                .map(|&c| match line.glyph(c) {
                    Glyph::Char(ch) => ch.to_string(),
                    Glyph::Cluster(s) => s.to_owned(),
                    Glyph::Empty => " ".to_owned(),
                })
                .collect();
            format!("{}\n", row.trim_end())
        })
        .collect()
}

/// A monitor whose EDID reads `maker`, `product` and `serial`, on the
/// connector `connector`.
fn monitor(maker: &str, product: u16, serial: &str, connector: &str) -> Identity {
    let mut d = Identity::display();
    d.edid = Some(Edid {
        maker: maker.into(),
        product,
        serial: serial.into(),
    });
    d.connector = Some(connector.into());
    d
}

/// An input of `class` named `name`, on the interface `port` of the USB
/// controller that docs/heads.md's files name.
fn plugged(class: Class, name: &str, port: &str) -> Identity {
    let mut d = Identity::input().with_class(class);
    d.name = Some(name.into());
    d.path = Some(format!("pci-0000:15:00.0-usb-0:{port}"));
    d
}

/// The screen map's devices.
fn map_devices() -> Vec<Identity> {
    fixture::padnoir::present().devices
}

/// The machine of docs/heads/kiosk-admin.conf: the kiosk's monitor and
/// keyboard, and the operator's monitor and keyboard.
fn kiosk_devices() -> Vec<Identity> {
    vec![
        monitor("AAA", 1, "KIOSK00001", "DP-1"),
        monitor("BBB", 2, "ADMIN00001", "HDMI-A-1"),
        plugged(Class::Keyboard, "kiosk keyboard", "3.1:1.0"),
        plugged(Class::Keyboard, "operator keyboard", "3.2:1.0"),
    ]
}

/// The machine of docs/heads/stations.conf: three monitors, and on each
/// station's port a hub with its keyboard and mouse.
fn stations_devices() -> Vec<Identity> {
    let mut devices = Vec::new();
    for (n, connector) in [(1, "DP-1"), (2, "DP-2"), (3, "HDMI-A-1")] {
        devices.push(monitor("AAA", 1, &format!("MON000000{n}"), connector));
        devices.push(plugged(
            Class::Keyboard,
            "keyboard",
            &format!("3.{n}.1:1.0"),
        ));
        devices.push(plugged(Class::Mouse, "mouse", &format!("3.{n}.2:1.0")));
    }
    devices
}

/// vtium's built-in default: a vtium.conf with no section.
const SHIPPED: Start = Start::Conf {
    name: "shipped",
    conf: "font-size=12\n",
    devices: map_devices,
};

/// Two heads that share every display, desk on VT 3 and panel on VT 4.
const SHARED_VTS: Start = Start::Conf {
    name: "vts",
    conf: "font-size=12\nversion = 1\n[look big]\nfont-name = proof\n[display-group desk]\nlook = big\nvt = 3\n[display-group panel]\nvt = 4\n[rules]\ndisplay * -> desk\ndisplay * -> panel\ninput path:pci-0:3.3 -> panel\ninput class:keyboard -> roaming\n",
    devices: map_devices,
};

/// docs/heads/kiosk-admin.conf: a kiosk with an operator's head.
const KIOSK_ADMIN: Start = Start::Conf {
    name: "kiosk-admin",
    conf: vtium_settings::tree::KIOSK_ADMIN,
    devices: kiosk_devices,
};

/// docs/heads/stations.conf: three stations.
const STATIONS: Start = Start::Conf {
    name: "stations",
    conf: vtium_settings::tree::STATIONS,
    devices: stations_devices,
};

/// One baseline: its name without the size, where it starts, the keys
/// that reach it from the start, and the node of the interface tree the
/// keys reach.
type Script = (&'static str, Start, &'static str, &'static str);

/// The sizes most screens are drawn at: the one vtium-config is designed
/// for, and the minimum.
const SIZES: [(u16, u16); 2] = [(100, 30), (80, 25)];

/// With no hidden families, File types sits above All families.
const FILE_TYPES: &str = "End Up Enter";

/// Open File types, then Monospace and DejaVu Sans Mono, and select Regular.
const FONTS_DEJAVU: &str = "End Up Enter Down*6 Right Down*2 Right Right";

/// The screens drawn at [`SIZES`]: each tab and the screens under it,
/// the menus, the sheets over every tab, and a few on the large machine.
const SCREENS: [Script; 58] = [
    // the Fonts tab
    ("fonts", Start::Map, "", "fonts"),
    ("fonts-list", Start::Map, FONTS_DEJAVU, "fonts"),
    (
        "fonts-protocol",
        Start::NoPreview(|| vtium_config_core::words::NEWER_VTIUM.into()),
        FONTS_DEJAVU,
        "fonts",
    ),
    (
        "fonts-protocol-older",
        Start::NoPreview(|| vtium_config_core::words::OLDER_VTIUM.into()),
        FONTS_DEJAVU,
        "fonts",
    ),
    (
        "fonts-older",
        Start::NoPreview(|| vtium_config_core::words::older_helper("unknown option --protocol")),
        FONTS_DEJAVU,
        "fonts",
    ),
    ("fonts-silent", Start::Timeout, FONTS_DEJAVU, "fonts"),
    // The old capture name now identifies the writing system view.
    ("fonts-filter", Start::Map, "Enter", "fonts"),
    (
        "fonts-detail",
        Start::Map,
        "End Up Enter Down*8 Right Down Right Right Enter",
        "fonts.font",
    ),
    (
        "fonts-system-font",
        Start::Map,
        "End Up Enter Down*7 Right Down Right Right Enter Enter",
        "any.question.system-font",
    ),
    // the Effects tab
    ("effects", Start::Map, "2", "effects"),
    ("effects-amber", Start::Map, "2 Down*2", "effects"),
    ("effects-filter", Start::Map, "2 Enter", "effects.filter"),
    (
        "effects-effect",
        Start::Map,
        "2 Down*2 Enter",
        "effects.effect",
    ),
    // the Looks tab
    ("looks", Start::Map, "3", "looks"),
    ("looks-card", Start::Map, "3 Enter", "looks.look"),
    // the font set proof names JetBrains Mono, which the machine lacks, so
    // Use asks first, and Enter uses the look anyway
    (
        "looks-use-lacks",
        Start::Map,
        "3 u",
        "any.question.missing-font",
    ),
    ("looks-use", Start::Map, "3 u Enter", "any.use"),
    ("looks-use-refused", Start::Refusing, "3 u Enter", "looks"),
    (
        "looks-card-name",
        Start::Map,
        "3 Enter Enter",
        "looks.look.typing",
    ),
    (
        "looks-card-list",
        Start::Map,
        "3 Enter Down*3 Enter",
        "looks.look.list",
    ),
    (
        "looks-font-set",
        Start::Map,
        "3 Down*8 Enter",
        "looks.font-set",
    ),
    ("looks-palettes", Start::Map, "3 Down*19", "looks-resources"),
    (
        "looks-palette",
        Start::Map,
        "3 Down*19 Enter",
        "looks.palette",
    ),
    ("looks-pointers", Start::Map, "3 End Up", "looks-resources"),
    (
        "looks-pointer",
        Start::Map,
        "3 End Up Enter",
        "looks.pointer",
    ),
    ("looks-remove", Start::Map, "3 r", "any.question.confirm"),
    ("new", Start::Map, "3 Down*5 n", "looks.new-frit"),
    (
        "new-list",
        Start::Map,
        "3 Down*5 n Enter",
        "looks.new-frit.list",
    ),
    (
        "new-name",
        Start::Map,
        "3 Down*5 n End Up Enter",
        "looks.new-frit.typing",
    ),
    (
        "new-esc",
        Start::Map,
        "3 Down*5 n End Up Enter x Enter Esc",
        "any.question.confirm",
    ),
    // the Settings tab
    ("settings", Start::Map, "5", "settings"),
    (
        "settings-section",
        Start::Map,
        "5 Enter",
        "settings.section",
    ),
    (
        "settings-values",
        Start::Map,
        "5 Enter End Enter",
        "settings.section.list",
    ),
    (
        "settings-typing",
        Start::Map,
        "5 Enter Enter",
        "settings.section.typing",
    ),
    // the Help tab
    ("help", Start::Map, "6", "help"),
    // the menus
    ("menu-file", Start::Map, "Alt-F", "any.menu.file"),
    (
        "menu-file-open",
        Start::Map,
        "Alt-F o",
        "any.menu.file.open",
    ),
    (
        "manage",
        Start::Map,
        "Alt-F o Up Enter",
        "any.menu.file.manage",
    ),
    (
        "manage-rename",
        Start::Map,
        "Alt-F o Up Enter F2",
        "any.menu.file.manage.typing",
    ),
    (
        "menu-history",
        Start::Map,
        "4 Alt-F h",
        "any.menu.file.history",
    ),
    ("menu-actions", Start::Map, ".", "any.menu.actions"),
    // the sheets over every tab
    (
        "history-version",
        Start::Map,
        "4 Alt-F h Enter",
        "any.history.version",
    ),
    (
        "history-changes",
        Start::Map,
        "4 Alt-F h Enter v",
        "any.history.view",
    ),
    ("save", Start::Map, "Ctrl-S", "any.save"),
    // Save over a file changed on disk opens the review, and asks nothing
    ("save-over-disk", Start::HandEdited, "Ctrl-S", "any.save"),
    ("problems", Start::Map, "Alt-P", "any.problems"),
    ("changes", Start::Map, "4 Alt-F c", "any.changes"),
    // Ctrl+F searches the Fonts list, so Find opens from the menu bar,
    // over the Fonts tab as it was
    ("find", Start::Map, "F10 Ctrl-F", "any.find"),
    ("search", Start::Map, "?", "any.search"),
    ("search-filter", Start::Map, "? Enter", "any.filter"),
    ("about", Start::Map, "F1", "any.about"),
    ("new-configuration", Start::Map, "4 Alt-F n", "any.new"),
    // a look's card on a fresh machine, its font set just changed to
    // jetbrains-mono, whose fonts are not active
    (
        "fresh-look-fix",
        Start::FreshLook,
        "3 Enter Down Enter ? ^ j e t b r a i n s - m o n o Enter",
        "looks.look",
    ),
    // the large machine
    ("large-fonts", Start::Large, "", "fonts"),
    ("large-flow", Start::Large, "4", "flow"),
    ("large-problems", Start::Large, "Alt-P", "any.problems"),
    ("large-open", Start::Large, "Alt-F o", "any.menu.file.open"),
    (
        "large-history",
        Start::Large,
        "4 Alt-F h",
        "any.menu.file.history",
    ),
];

/// The sizes the Flow tab's screens are drawn at: the minimum, and a
/// screen wide enough for its three columns with room to spare.
const FLOW_SIZES: [(u16, u16); 2] = [(120, 32), (80, 25)];

/// The Flow tab's screens: its view on several configurations, and each
/// screen under it.
const FLOW: [Script; 22] = [
    ("flow-default", SHIPPED, "4", "flow"),
    ("flow-paths", Start::Map, "4", "flow"),
    ("flow-new-path", Start::Map, "4 Down*7 Right Space", "flow"),
    ("flow-info", Start::Map, "4 Enter", "flow.info"),
    ("flow-part", Start::Map, "4 Down*4 Enter", "flow.detail"),
    (
        "flow-part-choices",
        Start::Map,
        "4 Down*4 Enter Down",
        "flow.detail.choices",
    ),
    (
        "flow-label",
        Start::Map,
        "4 Down*7 Right Enter Enter L e f t Space d e s k",
        "flow.detail.typing",
    ),
    (
        "flow-terminal-card",
        Start::Map,
        "4 Right Enter",
        "flow.card",
    ),
    (
        "flow-terminal-name",
        Start::Map,
        "4 Right Enter Enter",
        "flow.card.typing",
    ),
    (
        "flow-terminal-looks",
        Start::Map,
        "4 Right Enter Down Enter",
        "flow.card.list",
    ),
    (
        "flow-login",
        Start::Map,
        "4 Right Enter Down*4",
        "flow.card",
    ),
    (
        "flow-switch-on-enter",
        Start::Map,
        "4 Right Enter Down*6",
        "flow.card",
    ),
    (
        "flow-new-terminal",
        Start::Map,
        "4 Down*3 Enter Enter",
        "flow.new-card",
    ),
    (
        "flow-input-maker",
        Start::Map,
        "4 Down*7 Enter",
        "flow.maker",
    ),
    (
        "flow-picker",
        Start::Map,
        "4 Down*7 Enter Down*4 Enter",
        "flow.maker.picker",
    ),
    (
        "flow-picker-other",
        Start::Map,
        "4 Down*7 Enter Down*4 Enter End Enter",
        "flow.maker.picker.typing",
    ),
    ("flow-others", Start::Map, "4 Down*8 Enter", "flow.others"),
    ("flow-shared-vts", SHARED_VTS, "4", "flow"),
    ("flow-vt-clash", SHARED_VTS, "4 Down*4 Space", "flow"),
    ("flow-kiosk-admin", KIOSK_ADMIN, "4", "flow"),
    ("flow-stations", STATIONS, "4", "flow"),
    ("large-flow-info", Start::Large, "4 Enter", "flow.info"),
];

/// The screen below the minimum size, at one column and one row less.
const TOO_SMALL: (Script, (u16, u16)) = (("too-small", Start::Map, "", "any.too-small"), (79, 24));

/// Every baseline the tables write, by its file's name without `.txt`,
/// with its size and script.
fn baselines() -> Vec<(String, (u16, u16), Script)> {
    let mut all = Vec::new();
    for (scripts, sizes) in [(&SCREENS[..], &SIZES), (&FLOW[..], &FLOW_SIZES)] {
        for &script in scripts {
            for &(cols, rows) in sizes {
                all.push((format!("{}-{cols}x{rows}", script.0), (cols, rows), script));
            }
        }
    }
    let (script, (cols, rows)) = TOO_SMALL;
    all.push((format!("{}-{cols}x{rows}", script.0), (cols, rows), script));
    all
}

/// The directory of the baselines.
fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/screens")
}

/// The unapproved baselines' names, from `tests/screens/unapproved.tsv`.
fn unapproved() -> Vec<String> {
    vtium_unapproved::List::read_or_empty(dir().join("unapproved.tsv"))
        .unwrap_or_else(|e| panic!("{e}"))
        .keys()
        .map(str::to_owned)
        .collect()
}

/// The names of the baseline files in `tests/screens/`, without `.txt`.
fn committed() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir())
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter_map(|e| e.file_name().into_string().ok())
                .filter_map(|n| n.strip_suffix(".txt").map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// Compares `screen` with the baseline `name`. An approved baseline fails on a
/// difference; an unapproved one names the drift and judges nothing, and
/// `VTIUM_CONFIG_BLESS=1` writes it again. With `VTIUM_CONFIG_SHOTS=DIR`,
/// it also writes `bytes` as `DIR/NAME.bytes` and the screen as
/// `DIR/NAME.txt`, for `make tui-shots` to draw. Returns whether a
/// approved baseline differs.
fn baseline(name: &str, screen: &str, bytes: &[u8], unapproved: &[String]) -> bool {
    if let Some(shots) = std::env::var_os("VTIUM_CONFIG_SHOTS") {
        let shots = PathBuf::from(shots);
        std::fs::create_dir_all(&shots).expect("the shots' directory");
        std::fs::write(shots.join(format!("{name}.bytes")), bytes).expect("the bytes");
        std::fs::write(shots.join(format!("{name}.txt")), screen).expect("the screen");
    }
    let path = dir().join(format!("{name}.txt"));
    let is_unapproved = unapproved.iter().any(|n| n == name);
    if is_unapproved && std::env::var_os("VTIUM_CONFIG_BLESS").is_some() {
        std::fs::write(&path, screen).expect("the baseline");
        return false;
    }
    let want = std::fs::read_to_string(&path).unwrap_or_default();
    if want == screen {
        return false;
    }
    if is_unapproved {
        eprintln!("unapproved baseline {name} drifted; it judges nothing:\n{screen}");
        return false;
    }
    eprintln!("{name} differs from its approved baseline:\n{screen}");
    true
}

/// Each baseline's screen: its keys reach the node it names, the bytes the
/// TUI sends for it draw the same text in vtium-term, and the screen is
/// its baseline, which judges once it is approved.
#[test]
fn each_screen_at_its_sizes() {
    let unapproved = unapproved();
    let mut failed = Vec::new();
    for (name, (cols, rows), (_, start, keys, node)) in baselines() {
        let mut bench = Bench::start(start, cols, rows);
        bench.keys(keys);
        if let Start::Timeout = start {
            let (font, height) = bench.selected_summary();
            bench.event(Event::Helped(
                vtium_config_tui::live::helper::Helped::Summarized {
                    font,
                    height,
                    summary: Err(vtium_config_core::words::HELPER_TOO_SLOW.into()),
                },
            ));
        }
        if let Start::NoPreview(reason) = start {
            assert!(bench.summary.is_some(), "{name}");
            bench.event(Event::Helped(
                vtium_config_tui::live::helper::Helped::Unavailable(reason()),
            ));
        }
        assert_eq!(bench.app.node(), node, "{name}: the keys {keys:?}");
        let screen = bench.screen();
        assert_eq!(screen.lines().count(), usize::from(rows), "{name}");
        let bytes = bench.bytes();
        assert_eq!(
            played(&bytes, cols, rows),
            screen,
            "{name}: the bytes do not draw the screen ratatui drew"
        );
        if baseline(&name, &screen, &bytes, &unapproved) {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "approved baselines differ: {failed:?}");
}

/// The baselines on disk are the ones the tables write, and
/// `unapproved.tsv` names only baselines that are on disk, so a screen
/// that is gone leaves no baseline behind and no line of the list.
#[test]
fn the_baselines_on_disk_are_the_tables_baselines() {
    let want: Vec<String> = baselines().into_iter().map(|(name, _, _)| name).collect();
    let on_disk = committed();
    let unwritten: Vec<&String> = on_disk.iter().filter(|n| !want.contains(n)).collect();
    assert!(
        unwritten.is_empty(),
        "no script writes these baselines: {unwritten:?}"
    );
    let missing: Vec<&String> = want.iter().filter(|n| !on_disk.contains(n)).collect();
    assert!(
        missing.is_empty(),
        "these baselines are not on disk: {missing:?}"
    );
    let stray: Vec<String> = unapproved()
        .into_iter()
        .filter(|n| !on_disk.contains(n))
        .collect();
    assert!(
        stray.is_empty(),
        "unapproved.tsv names no such baseline: {stray:?}"
    );
}

/// The Fonts tab previews a file locally. Only Looks can try a font
/// on the console.
///
/// References:
/// - ADR-1201 D4, its note of 2026-11-29.
#[test]
fn previewing_a_style_leaves_the_console_alone() {
    let fonts = vtium_config_widgets::contract::node("fonts").expect("the fonts node");
    assert!(fonts.rows().all(|row| row.key != "t"));
    let mut bench = Bench::start(Start::Map, 100, 30);
    bench.keys(FONTS_DEJAVU);
    assert!(bench.screen().contains("DejaVuSansMono.ttf"));
    bench.keys("p t");
    assert_eq!(bench.app.node(), "fonts");
    assert_eq!(bench.font, START_FONT);
    assert_eq!(bench.trial, None);
}

/// F1 on the Fonts tab's Organize by row, whose pane cuts none of its lines,
/// opens the keys of Fonts at both sizes. The tab works out what its pane
/// cut from the viewer it was last drawn in, so this holds only where a
/// frame is drawn before the first key, as the binary's loop draws one.
#[test]
fn f1_on_the_organize_by_row_lists_the_keys_of_fonts() {
    for (cols, rows) in SIZES {
        let mut bench = Bench::start(Start::Map, cols, rows);
        bench.keys("F1");
        let screen = bench.screen();
        assert!(screen.contains("Keys of Fonts"), "{cols}×{rows}:\n{screen}");
    }
}

/// The question before a font of your own is installed as a system font
/// covers no line of the font's detail: at both sizes its sheet starts a
/// blank row under the detail's last line, Used by, and nothing shows
/// beside it. The sheet's own tests check the viewer too short for both.
#[test]
fn the_system_font_question_covers_no_line_of_the_font_s_detail() {
    use vtium_config_tab_fonts::words as fonts;
    for (cols, rows) in SIZES {
        let mut bench = Bench::start(Start::Map, cols, rows);
        bench.keys(FILE_TYPES);
        bench.keys("Down*7 Right Down Right Right Enter");
        assert_eq!(bench.app.node(), "fonts.font");
        let detail = bench.screen();
        bench.press("Enter");
        assert_eq!(bench.app.node(), "any.question.system-font");
        let screen = bench.screen();
        let lines: Vec<&str> = screen.lines().collect();
        let title = vtium_config_tui::live::words::SYSTEM_FONT_TITLE;
        let top = lines
            .iter()
            .position(|l| l.contains(title))
            .unwrap_or_else(|| panic!("{cols}×{rows}: no sheet:\n{screen}"));
        // the sheet's rows hold nothing to the right of its border
        for line in lines.iter().skip(top).take_while(|l| !l.contains('┘')) {
            assert!(
                line.ends_with('┐') || line.ends_with('│'),
                "{cols}×{rows}: a line shows beside the sheet: {line:?}\n{screen}"
            );
        }
        assert_eq!(lines.get(top - 1), Some(&""), "{cols}×{rows}:\n{screen}");
        // above the sheet, the detail's own lines, down to its last
        let above: Vec<&str> = lines[2..top - 1].to_vec();
        let whole: Vec<&str> = detail.lines().skip(2).take(above.len()).collect();
        assert_eq!(above, whole, "{cols}×{rows}:\n{screen}");
        let last = above.last().expect("a line above the sheet");
        assert!(
            last.trim_start().starts_with(fonts::D_USED_BY),
            "{cols}×{rows}:\n{screen}"
        );
    }
}

/// `[a] Add to set` shows on the Fonts tab's bar, or behind `[.] More`,
/// only where `a` adds a font to a set: on an active style, and not on
/// the Organize by row, where `a` could only say what it acts on.
#[test]
fn add_to_set_is_offered_only_where_it_adds_a_font() {
    let label = vtium_config_widgets::contract::row(vtium_config_tab_fonts::add::ROW)
        .expect("the row of a")
        .label;
    for start in [Start::Map, Start::Large] {
        for (cols, rows) in SIZES {
            let mut bench = Bench::start(start, cols, rows);
            let bar = bench.screen();
            bench.press(".");
            let more = bench.screen();
            assert!(
                !bar.contains(label) && !more.contains(label),
                "{start:?} {cols}×{rows}: on the Organize by row:\n{bar}\n{more}"
            );
        }
    }
    let mut bench = Bench::start(Start::Map, 100, 30);
    bench.keys(FONTS_DEJAVU);
    let bar = bench.screen();
    bench.press(".");
    let more = bench.screen();
    assert!(
        bar.contains(label) || more.contains(label),
        "on DejaVu Sans Mono's Regular:\n{bar}\n{more}"
    );
}

/// Where NEW PATH stays at the viewer's foot at 80×25, the rule above it
/// marks what CONFIGURATION holds under it: how many paths lie there
/// whole, or that more lies below, where only part of a path and a note
/// do. At 120×32, where nothing is under NEW PATH, the rule is plain.
#[test]
fn the_rule_above_a_docked_new_path_marks_what_lies_under_it() {
    use vtium_config_tab_flow::words as flow;
    let rule = |bench: &Bench| -> String {
        let screen = bench.screen();
        let lines: Vec<&str> = screen.lines().collect();
        let at = lines
            .iter()
            .position(|l| l.trim_start().starts_with(flow::NEW_PATH))
            .unwrap_or_else(|| panic!("no NEW PATH:\n{screen}"));
        lines[at - 1].trim().to_owned()
    };
    let cases = [
        (SHIPPED, flow::more_paths(1)),
        (STATIONS, flow::MORE_BELOW.to_owned()),
    ];
    for (start, mark) in cases {
        let mut bench = Bench::start(start, 80, 25);
        bench.keys("4");
        let row = rule(&bench);
        assert!(row.starts_with(&format!("{mark} ─")), "{start:?}: {row:?}");
        let mut bench = Bench::start(start, 120, 32);
        bench.keys("4");
        let row = rule(&bench);
        assert!(
            row.chars().all(|c| c == '─'),
            "{start:?} at 120×32: {row:?}"
        );
    }
    // the large machine's forty displays leave many paths under NEW PATH
    let mut bench = Bench::start(Start::Large, 80, 25);
    bench.keys("4");
    let row = rule(&bench);
    let n: usize = row
        .strip_prefix("↓ ")
        .and_then(|r| r.split(' ').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("the large machine: {row:?}"));
    assert!(
        row.starts_with(&format!("{} ─", flow::more_paths(n))) && n > 1,
        "{row:?}"
    );
}

/// The name of the look whose section the request's base64 `encoded`
/// carries (RFC 4648, section 4).
fn look_of(encoded: &str) -> String {
    let bytes = base64_decode(encoded).expect("base64");
    let text = String::from_utf8(bytes).expect("UTF-8");
    text.lines()
        .find_map(|l| l.trim().strip_prefix("[look ")?.strip_suffix(']'))
        .expect("a look's section")
        .to_owned()
}

#[path = "common/home.rs"]
mod home;

#[path = "common/font_helper.rs"]
mod font_helper;

mod offline {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use vtium_config::helper::steps::Tools;
    use vtium_config_core::specimen::Helper;
    use vtium_config_tui::live::helper::{Back, Helped};

    fn summary(tools: &Tools, font: String, height: u32) -> Helped {
        let back = Back::new(None);
        tools.summary(font, height, (1024, 768), &back.ask());
        back.wait();
        back.take().pop().expect("the preview answered")
    }

    fn check(name: &str, reply: &str, message: &str, retry: bool) {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let program = dir.join("stand-in");
        let starts = dir.join("stand-in.starts");
        std::fs::write(&starts, "").unwrap();
        let script = format!("#!/bin/sh\necho \"$1\" >> \"$0.starts\"\n{reply}\n");
        // After the first timeout, let the pinned helper draw the
        // next request. Reset the log before running the command.
        if retry {
            std::fs::copy(font_helper::program(), dir.join("stand-in.real")).unwrap();
        }
        std::fs::write(&program, script).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        let mut bench = Bench::start(Start::Map, 100, 30);
        let tools = Tools {
            helper: Helper::at(&program),
            frits: vtium_settings::tree::FONT_SETS.into(),
            looks: dir.clone(),
            locale: "C".into(),
            euid: rustix::process::geteuid().as_raw(),
            fonts_cache: None,
            kept: Default::default(),
        };
        bench.keys(FONTS_DEJAVU);
        let (font, height) = bench.selected_summary();
        bench.event(Event::Helped(summary(&tools, font, height)));
        let first = bench.screen();
        if retry {
            let line = &bench.app.shared().pictures.line.as_ref().unwrap().line;
            assert!(line.contains(message), "{line}");
            bench.keys("5 1");
            let (font, height) = bench.summary.take().expect("a new preview retries");
            // The list's font is a file that this machine may not have, so
            // the answer comes from a font set that vtium builds in.
            let next = match summary(&tools, "vtium-builtin".into(), height) {
                Helped::Summarized { summary, .. } => Helped::Summarized {
                    font,
                    height,
                    summary,
                },
                other => other,
            };
            assert!(
                matches!(&next, Helped::Summarized { summary: Ok(_), .. }),
                "{next:?}"
            );
            bench.event(Event::Helped(next));
            assert!(
                !bench
                    .app
                    .shared()
                    .pictures
                    .line
                    .as_ref()
                    .unwrap()
                    .line
                    .contains(message)
            );
            assert_eq!(
                std::fs::read_to_string(&starts).unwrap(),
                "--protocol\n--protocol\n"
            );
        } else {
            assert_eq!(first.matches(message).count(), 1, "{first}");
            assert!(first.contains("No preview"), "{first}");
            bench.keys("5 1");
            assert!(bench.summary.is_none());
            let again = bench.screen();
            assert!(
                again.contains("No preview") && !again.contains(message),
                "{again}"
            );
            assert_eq!(std::fs::read_to_string(&starts).unwrap(), "--protocol\n");
        }
        std::fs::write(&starts, "").unwrap();
        let before = bench.app.shared().document().text().to_owned();
        bench.keys("5 Enter Down*5 Enter Backspace 3 Enter");
        let changed = bench.app.shared().document().text().to_owned();
        assert_ne!(before, changed, "{}", bench.screen());
        bench.keys("Esc Ctrl-S Ctrl-S n");
        assert_eq!(
            bench.installed.text.as_ref(),
            Some(&changed),
            "{}",
            bench.screen()
        );
        assert_eq!(bench.app.shared().document().count(), 0);

        let output = home::command(env!("CARGO_BIN_EXE_vtium-config"))
            .arg("--configdir")
            .arg(&dir)
            .arg("--frits")
            .arg(vtium_settings::tree::FONT_SETS)
            .arg("--helper")
            .arg(program)
            .args([
                "--sys",
                "/nonexistent",
                "preview",
                "vtium-builtin",
                "vtium-builtin",
            ])
            .output()
            .unwrap();
        let out = String::from_utf8(output.stdout).unwrap();
        assert_eq!(output.status.code(), Some(1), "{out} {:?}", output.stderr);
        assert_eq!(out.matches(message).count(), 1, "{out}");
        assert!(out.starts_with("failed\t"), "{out}");
        assert_eq!(out.contains("character cell"), retry, "{out}");
        let expected = if retry {
            "--protocol\n--protocol\n"
        } else {
            "--protocol\n"
        };
        assert_eq!(std::fs::read_to_string(starts).unwrap(), expected);
    }

    #[test]
    fn another_protocol() {
        check(
            "another",
            r"printf '\027\000\000\000\011\000\000\000\377\377\377\377\001\000\000\000v'",
            vtium_config_core::words::NEWER_VTIUM,
            false,
        );
    }

    #[test]
    fn older_helper() {
        check(
            "older",
            r"printf '\003\000\000\000\003\000\000\000old'",
            &vtium_config_core::words::older_helper("old"),
            false,
        );
    }

    #[test]
    fn silent_helper() {
        check(
            "silent",
            r#"if [ "$(wc -l < "$0.starts")" -gt 1 ]; then exec "$0.real" "$@"; fi
while read -r line; do :; done"#,
            vtium_config_core::words::HELPER_TOO_SLOW,
            true,
        );
    }
}
