//! The steps of the how-to guide "Change vtium's configuration"
//! (docs/change-the-configuration.md), each played against the TUI. Each
//! section of the guide gives its steps in vtium-config, and the same
//! steps are a macro in `docs/scenarios/NAME.tape`, in vtium-config-macro's
//! format. This test plays each macro against vtium-config-tui's App with
//! the six tabs, over one of vtium-config-core's fixtures, in the stand-in
//! vtium console of the scenario walk, at 100×30 and at the 80×25
//! minimum. A macro acts, and makes sure of its place with `Expect At`;
//! the test checks what each step gives the person, the screen's text and
//! the changes that wait to be saved, once that step has played. So the
//! page's steps fail a test when the TUI no longer does what the guide
//! says.
//!
//! With `VTIUM_DOC_SCENARIOS_SCREENS=DIR`, the test also writes the screen
//! after each step of each macro at 100×30 into `DIR/NAME.txt`, which is
//! how a writer reads what each step shows.
//!
//! References:
//! - ADR-1208 D8: a folder of macros and one test that plays each against
//!   the fixtures. Decision 147 of the maintainer allows this test beside
//!   vtium-config's own scenario tests, since it makes the work on
//!   vtium-config's documentation checkable.
//! - ADR-1518 D1: a macro acts, and the checks of the guide's steps are
//!   assertions on the screen in this test.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use vtium_config_core::document::{Base, Content, Document, Documents, InMemory, Installed};
use vtium_config_core::fixture;
use vtium_config_core::ui::Shared;
use vtium_config_tui::app::App;
use vtium_config_tui::player::label::Screen;
use vtium_config_tui::player::{Options, Outcome, Pace, Player};
use vtium_config_tui::port::{Next, Source};

#[path = "scenarios/sim.rs"]
#[allow(dead_code)]
mod sim;

/// The scenario walk's explorer, which `sim.rs` reads key names through
/// in `Sim::reach`. This test never calls `Sim::reach`: a macro names its
/// keys itself, and the player turns them into the TUI's keys.
mod explore {
    use vtium_config_widgets::keys::Key;

    use super::sim::Press;

    /// The key of a one-letter name, as the walk's alphabet reads it.
    pub fn press_of(name: &str) -> Press {
        Press::Key(Key::char(name.chars().next().unwrap_or('z')))
    }
}

use sim::{Machine, Sim, Term};

/// The sizes each macro plays at: the size vtium-config is designed for,
/// and its minimum.
const SIZES: [(u16, u16); 2] = [(100, 30), (80, 25)];

/// The machine a scenario starts on, from vtium-config-core's fixtures.
#[derive(Clone, Copy, Debug)]
enum Start {
    /// A machine with vtium and vtium-fonts just installed: no vtium.conf,
    /// no batch.conf, the catalog's font sets, and JetBrains Mono and Noto
    /// Color Emoji installed but not active.
    Fresh,
    /// The fresh machine once its owner has installed [`MINE`], a
    /// configuration with one look that the console uses.
    Mine,
    /// The screen map's machine, padnoir, with its configuration's change
    /// saved and an earlier snapshot in History.
    Padnoir,
}

/// The configuration of [`Start::Mine`], as vtium-config writes a first
/// look and the head and rules it adds with it, and the look's font set
/// then set to terminus. The guide quotes it, and the screen baselines draw
/// a look's card on it.
const MINE: &str = include_str!("../../../docs/scenarios/my-look.conf");

/// What happens before a scenario's first step, or as it starts.
#[derive(Clone, Copy, Debug)]
enum Before {
    /// Nothing.
    Nothing,
    /// Someone edits the installed vtium.conf by hand while the draft is
    /// open, adding the line `line` above `version = 1`.
    HandEdit(&'static str),
    /// The macro's keys reach the TUI as a person's do on a vtium console,
    /// so Use asks the stand-in console for the trial of the look instead
    /// of saying what it would apply on a scratch copy. Save still installs
    /// the document as a scratch copy's Save does. The guide's person
    /// answers each trial in vtium's banner with these keys, in order.
    OnTheConsole(&'static [&'static str]),
}

/// What holds once a step of a scenario has played.
#[derive(Clone, Copy, Debug)]
enum Then {
    /// The screen shows the text, read with one space between each word.
    Shows(&'static str),
    /// The screen shows the text that this words item gives, read with
    /// one space between each word as the screen is.
    ShowsWords(fn() -> String),
    /// No change waits to be saved.
    Saved,
}

/// The step Activate needed fonts makes of 3 fonts, as Undo names it.
fn activate_3() -> String {
    vtium_config_core::fontuse::activate::words::step(3)
}

/// A check of a scenario: once the step on the macro's line `line`, whose
/// text is `step`, has played, `then` holds.
#[derive(Clone, Copy, Debug)]
struct Check {
    line: usize,
    step: &'static str,
    then: Then,
}

const fn after(line: usize, step: &'static str, then: Then) -> Check {
    Check { line, step, then }
}

/// Each scenario of the guide: its macro's name in `docs/scenarios/`, the
/// machine it starts on, what happens before its first step, and what the
/// guide says each step gives.
const SCENARIOS: [(&str, Start, Before, &[Check]); 8] = [
    (
        "activate-family",
        Start::Fresh,
        Before::Nothing,
        &[
            after(10, "Enter", Then::Shows("Show: File types")),
            after(11, "Down 6", Then::Shows("Monospace")),
            after(13, "Down 3", Then::Shows("JetBrains Mono")),
            after(14, "Space", Then::Shows("● active")),
            after(
                16,
                "Expect At any.save",
                Then::Shows("+/usr/share/fonts/TTF/JetBrainsMono-Regular.ttf"),
            ),
            after(
                16,
                "Expect At any.save",
                Then::Shows("+/usr/share/fonts/TTF/JetBrainsMono-Bold.ttf"),
            ),
            after(17, "Ctrl+S", Then::Saved),
        ],
    ),
    (
        "cullet-mono-11",
        Start::Mine,
        Before::Nothing,
        &[
            after(15, "Enter", Then::Shows("cullet-mono")),
            after(19, "Enter", Then::Shows("11 pt")),
            after(22, "Expect At any.save", Then::Shows("+font-size = 11")),
            after(
                22,
                "Expect At any.save",
                Then::Shows("+font-name = cullet-mono"),
            ),
            after(23, "Ctrl+S", Then::Saved),
        ],
    ),
    (
        "fix",
        Start::Fresh,
        Before::Nothing,
        &[
            after(
                13,
                "Expect At any.problems",
                Then::ShowsWords(|| vtium_config_core::fontuse::activate::words::problem(3)),
            ),
            after(
                15,
                "Expect At fonts",
                Then::ShowsWords(|| vtium_config_core::fontuse::activate::words::activated(3)),
            ),
            after(
                16,
                "Ctrl+Z",
                Then::ShowsWords(|| vtium_config_core::document::words::undid(&activate_3())),
            ),
            after(
                17,
                "Ctrl+Y",
                Then::ShowsWords(|| vtium_config_core::document::words::redid(&activate_3())),
            ),
            after(
                19,
                "Expect At any.save",
                Then::Shows("+font-name=jetbrains-mono"),
            ),
            after(20, "Ctrl+S", Then::Saved),
        ],
    ),
    (
        "fresh-install",
        Start::Fresh,
        Before::Nothing,
        &[
            after(
                18,
                "A",
                Then::ShowsWords(|| vtium_config_core::fontuse::activate::words::activated(1)),
            ),
            after(
                19,
                "Alt+P",
                Then::ShowsWords(|| vtium_config_tui::sheets::words::NOT_CHECKED.to_owned()),
            ),
            after(
                22,
                "Expect At any.save",
                Then::Shows("+font-name=cullet-mono"),
            ),
            after(
                22,
                "Expect At any.save",
                Then::Shows("+/usr/share/fonts/noto/NotoColorEmoji.ttf"),
            ),
            after(23, "Ctrl+S", Then::Saved),
        ],
    ),
    (
        "hand-edit-draft",
        Start::Mine,
        Before::HandEdit("dpms-timeout = 300"),
        &[
            after(11, "Enter", Then::Shows("12 pt")),
            after(14, "Expect At any.save", Then::Shows("-dpms-timeout = 300")),
            after(14, "Expect At any.save", Then::Shows("+font-size = 12")),
            after(15, "Ctrl+S", Then::Saved),
        ],
    ),
    (
        "jetbrains-mono",
        Start::Mine,
        Before::Nothing,
        &[
            after(13, "Enter", Then::Shows("jetbrains-mono")),
            after(13, "Enter", Then::Shows("3 fonts not active")),
            after(
                14,
                "f",
                Then::ShowsWords(|| vtium_config_core::fontuse::activate::words::activated(3)),
            ),
            after(
                17,
                "Expect At any.save",
                Then::Shows("+font-name = jetbrains-mono"),
            ),
            after(
                17,
                "Expect At any.save",
                Then::Shows("+/usr/share/fonts/TTF/JetBrainsMono-Regular.ttf"),
            ),
            after(
                17,
                "Expect At any.save",
                Then::Shows("+/usr/share/fonts/noto/NotoColorEmoji.ttf"),
            ),
            after(18, "Ctrl+S", Then::Saved),
        ],
    ),
    (
        "restore-version",
        Start::Padnoir,
        Before::Nothing,
        &[
            after(
                9,
                "Expect At any.history.version",
                Then::ShowsWords(|| vtium_config_tui::history::words::USE.to_owned()),
            ),
            after(
                10,
                "a",
                Then::Shows("Restored the snapshot of 2026-11-27 09:00"),
            ),
            after(13, "Ctrl+S", Then::Saved),
        ],
    ),
    (
        "use-look",
        Start::Mine,
        Before::OnTheConsole(&["Escape", "k"]),
        &[
            after(10, "Expect At looks", Then::Shows("my-look")),
            after(18, "Expect At looks", Then::Shows("The console went back.")),
            after(20, "Expect At looks", Then::Shows("changed to new-look.")),
            after(22, "Expect At any.save", Then::Shows("+look = new-look")),
            after(23, "Ctrl+S", Then::Saved),
        ],
    ),
];

/// The folder of the guide's macros.
fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/scenarios")
}

/// The macros of the folder, by name without `.tape`, in order.
fn tapes() -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = std::fs::read_dir(folder())
        .expect("docs/scenarios")
        .map(|e| e.expect("an entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "tape"))
        .map(|p| {
            let name = p
                .file_stem()
                .expect("a name")
                .to_string_lossy()
                .into_owned();
            let text = std::fs::read_to_string(&p).expect("the macro");
            (name, text)
        })
        .collect();
    found.sort();
    found
}

/// The shared state `start` gives, with the configuration's own changes
/// saved, so a check that nothing waits to be saved reads only what the
/// macro did, and
/// with what `vtium check-config` finds in the open configuration, as the
/// loop records it after its first check.
fn shared(start: Start) -> (Machine, Shared) {
    match start {
        Start::Fresh => {
            let mut shared = fixture::fresh::shared();
            fixture::fresh::checked(&mut shared);
            // the fresh machine's devices are the screen map's
            (Machine::Map, shared)
        }
        Start::Mine => {
            let mut shared = fixture::fresh::shared();
            let content = Content {
                text: MINE.to_owned(),
                base: Base::of(Some(MINE)),
                ..Content::default()
            };
            let installed = Installed {
                text: Some(MINE.to_owned()),
                frits: fixture::fresh::frits(),
                schemes: Default::default(),
            };
            let name = fixture::fresh::NAME;
            let desk = InMemory::new().with_draft(name, content.clone());
            shared.documents =
                Documents::new(Document::new(name, content, installed), Box::new(desk));
            shared.read_fonts(fixture::fresh::reads());
            fixture::fresh::checked(&mut shared);
            (Machine::Map, shared)
        }
        Start::Padnoir => {
            let mut shared = fixture::padnoir::shared();
            let content = shared.document().content().clone();
            let installed = vtium_config_tui::player::scratch::would_install(
                shared.document().installed(),
                &content,
            );
            shared.documents.saved(installed);
            fixture::padnoir::checked(&mut shared);
            (Machine::Map, shared)
        }
    }
}

/// The installed files after someone adds `line` to vtium.conf by hand,
/// above its `version = 1`, where the settings at the top of the file
/// end.
fn hand_edited(installed: &Installed, line: &str) -> Installed {
    let mut after = installed.clone();
    let text = after.text.take().unwrap_or_default();
    let edited = text.replacen("version = 1\n", &format!("{line}\nversion = 1\n"), 1);
    assert_ne!(edited, text, "the installed file has a version = 1 line");
    after.text = Some(edited);
    after
}

/// How one play of a scenario went: the player's outcome, the keys from
/// the start, the screen after each step, and each check that does not
/// hold.
struct Played {
    outcome: Outcome,
    keys: String,
    screens: String,
    failed: Vec<String>,
}

/// Where the player says each step that passed, as headless play prints
/// it, so the test knows which step has just played.
struct Said(Rc<RefCell<String>>);

impl std::io::Write for Said {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.borrow_mut().push_str(&String::from_utf8_lossy(buf));
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Plays the macro `text`, named `name`, on `sim` until it ends, as the
/// port's loop asks the player for each step once the TUI rests, and
/// judges each of `checks` once its step has played, before the TUI gets
/// the next step's first key.
fn play(sim: &mut Sim, name: &str, text: &str, before: Before, checks: &[Check]) -> Played {
    sim.scratch_copy = true;
    let lines: Vec<&str> = text.lines().collect();
    for c in checks {
        let at = lines.get(c.line.wrapping_sub(1)).map(|l| l.trim());
        assert_eq!(
            at,
            Some(c.step),
            "{name}: the check {:?} follows the step on line {}",
            c.then,
            c.line
        );
    }
    let m = vtium_config_macro::parse(text).unwrap_or_else(|e| panic!("{}", e.in_file(name)));
    let said = Rc::new(RefCell::new(String::new()));
    let mut options = Options::new(name, Pace::Off);
    options.out = Some(Box::new(Said(Rc::clone(&said))));
    let mut player = Player::new(&m, options).unwrap_or_else(|r| panic!("{}", r.why));
    player
        .start(&mut sim.app)
        .unwrap_or_else(|r| panic!("{}", r.why));
    let mut banner: &[&str] = &[];
    if let Before::OnTheConsole(keys) = before {
        sim.app.set_macro_mode(None);
        banner = keys;
    }
    let mut screens = String::new();
    let mut failed = Vec::new();
    let mut judged = 0usize;
    let mut played = Vec::new();
    let mut n = 0usize;
    loop {
        n = n.saturating_add(1);
        assert!(n < 10_000, "{name} does not end");
        if let Some(status) = sim.exited {
            let _ = player.left(&sim.app, status);
            break;
        }
        // a trial of a look that runs waits for the person's key in
        // vtium's banner, which the step that pressed u does not end
        // without
        if sim.app.trying()
            && let Some((key, rest)) = banner.split_first()
        {
            sim.banner(key);
            banner = rest;
        }
        let next = player.rested(&sim.app);
        // the steps that passed since the last rest, judged on the TUI as
        // they left it
        let done: Vec<usize> = {
            let text = said.borrow();
            let new = text.get(judged..).unwrap_or_default();
            judged = text.len();
            new.lines()
                .filter(|l| l.ends_with(": ok"))
                .filter_map(|l| l.strip_prefix(name)?.strip_prefix(':')?.split_once(':'))
                .filter_map(|(line, _)| line.parse().ok())
                .collect()
        };
        played.extend_from_slice(&done);
        for c in checks.iter().filter(|c| done.contains(&c.line)) {
            if let Err(why) = holds(&sim.app, c.then) {
                failed.push(format!("after line {} ({}): {why}", c.line, c.step));
            }
        }
        match next {
            Next::Event(event) => {
                let what = format!("{event:?}");
                let _ = sim.hand(event);
                let _ = writeln!(screens, "── after {what}");
                for row in sim.screen() {
                    let _ = writeln!(screens, "{}", row.trim_end());
                }
            }
            // no pace in a test, and a file's next line is always there
            Next::Pause(_) => {}
            Next::Idle | Next::Leave(_) => break,
        }
    }
    let outcome = player.outcome().clone();
    if outcome == Outcome::Passed {
        // a check whose step never said it passed was never judged
        for c in checks.iter().filter(|c| !played.contains(&c.line)) {
            failed.push(format!("line {} ({}) never played", c.line, c.step));
        }
    }
    Played {
        outcome,
        keys: player.path().to_string(),
        screens,
        failed,
    }
}

/// Whether `then` holds for `app` at rest, or why not, with the screen.
fn holds(app: &App, then: Then) -> Result<(), String> {
    let screen = Screen::of(app);
    let count = app.shared().document().count();
    // the screen read as words with one space between each, so a text
    // that wraps across rows still reads as one
    let words = screen
        .rows()
        .iter()
        .flat_map(|r| r.split_whitespace())
        .collect::<Vec<_>>()
        .join(" ");
    let why = match then {
        Then::Shows(text) if words.contains(text) => return Ok(()),
        Then::Shows(text) => format!("the screen does not show {text:?}"),
        Then::ShowsWords(text) => match text().split_whitespace().collect::<Vec<_>>().join(" ") {
            text if words.contains(&text) => return Ok(()),
            text => format!("the screen does not show {text:?}"),
        },
        Then::Saved if count == 0 => return Ok(()),
        Then::Saved => format!("{count} changes wait to be saved"),
    };
    Err(format!("{why}; the screen:\n{}", screen.rows().join("\n")))
}

/// The last line of `text` that is a step: not blank and not a comment.
fn last_step(text: &str) -> Option<&str> {
    text.lines()
        .map(str::trim)
        .rfind(|l| !l.is_empty() && !l.starts_with('#'))
}

#[test]
fn every_scenario_of_the_guide_plays_and_gives_what_the_guide_says() {
    let all = tapes();
    let names: Vec<&str> = all.iter().map(|(n, _)| n.as_str()).collect();
    let listed: Vec<&str> = SCENARIOS.iter().map(|(n, _, _, _)| *n).collect();
    assert_eq!(names, listed, "each macro of docs/scenarios has its row");
    let shots = std::env::var_os("VTIUM_DOC_SCENARIOS_SCREENS").map(PathBuf::from);
    let mut failed = Vec::new();
    for ((name, text), (_, start, before, checks)) in all.iter().zip(SCENARIOS) {
        let last = text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty() && !l.trim().starts_with('#'))
            .map(|(i, _)| i + 1)
            .last();
        assert!(
            last_step(text).is_some_and(|l| l.starts_with("Expect At ")),
            "{name}: a scenario ends with the Expect At of the place it rests on"
        );
        assert!(
            checks
                .iter()
                .any(|c| matches!(c.then, Then::Saved) && Some(c.line + 1) == last),
            "{name}: nothing waits to be saved once the step before its last has played"
        );
        assert!(
            !text.lines().any(|l| l.trim() == "Set Live"),
            "{name}: a test never runs live"
        );
        for (cols, rows) in SIZES {
            let (machine, shared) = shared(start);
            let mut sim = Sim::start_on(Term::Vtium, machine, shared, cols, rows, true);
            if let Before::HandEdit(line) = before {
                sim.bench.installed = hand_edited(&sim.bench.installed, line);
            }
            let played = play(&mut sim, name, text, before, checks);
            if let Some(dir) = &shots
                && cols == 100
            {
                std::fs::create_dir_all(dir).expect("the screens' folder");
                std::fs::write(dir.join(format!("{name}.txt")), &played.screens)
                    .expect("the screens");
            }
            let what = format!("{name} on {start:?} at {cols}×{rows}");
            match played.outcome {
                Outcome::Passed => {}
                Outcome::Failed { report, .. } => failed.push(format!("{what}:\n{report}")),
                other => failed.push(format!(
                    "{what}: {other:?}, keys from the start: {}",
                    played.keys
                )),
            }
            failed.extend(played.failed.iter().map(|f| format!("{what}: {f}")));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}
