//! The steps of the how-to guide "Change vtium's configuration"
//! (docs/change-the-configuration.md), each played against the TUI. Each
//! section of the guide gives its steps in vtium-config, and the same
//! steps are a macro in `docs/scenarios/NAME.tape`, in vtium-config-macro's
//! format. This test plays each macro against vtium-config-tui's App with
//! the six tabs, over one of vtium-config-core's fixtures, in the stand-in
//! vtium console of the scenario walk, at 100×30 and at the 80×25
//! minimum. A macro fails at the step that no longer does what the guide
//! says, so the page's steps fail a test when the TUI changes.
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

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use vtium_config_core::document::{Base, Content, Document, Documents, InMemory, Installed};
use vtium_config_core::fixture;
use vtium_config_core::ui::Shared;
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
    /// saved and an earlier version in History.
    Padnoir,
}

/// The configuration of [`Start::Mine`], as vtium-config writes a first
/// look and the head and rules it adds with it, and the look's font set
/// then set to terminus.
const MINE: &str = "\
# This is vtium's configuration file, /etc/vtium/vtium.conf. It holds only
# the settings you change, and vtium uses its default for every other setting.
#
# /etc/vtium/vtium.conf.example describes every setting and shows its default.
# vtium --help lists every setting with a one-line description.

version = 1

[look my-look]
font-name = terminus

[head console]
look = my-look

[rules]
display * -> console
input class:keyboard -> roaming
input class:mouse -> roaming
input class:touchpad -> roaming
input class:touchscreen -> roaming
input class:trackball -> roaming
input class:pointingstick -> roaming
input class:key -> roaming
";

/// What happens before a scenario's first step, or as it starts.
#[derive(Clone, Copy, Debug)]
enum Before {
    /// Nothing.
    Nothing,
    /// Someone edits the installed vtium.conf by hand while the draft is
    /// open, adding the line `line` above `version = 1`.
    HandEdit(&'static str),
    /// The macro's keys reach the TUI as a person's do on a vtium console,
    /// so Try live sends its font to the stand-in console instead of
    /// saying what it would try on a scratch copy. Save still installs the
    /// document as a scratch copy's Save does.
    OnTheConsole,
}

/// Each scenario of the guide: its macro's name in `docs/scenarios/`, the
/// machine it starts on, and what happens before its first step.
const SCENARIOS: [(&str, Start, Before); 8] = [
    ("activate-family", Start::Fresh, Before::Nothing),
    ("cullet-mono-11", Start::Mine, Before::Nothing),
    ("fix", Start::Fresh, Before::Nothing),
    ("fresh-install", Start::Fresh, Before::Nothing),
    (
        "hand-edit-draft",
        Start::Mine,
        Before::HandEdit("dpms-timeout = 300"),
    ),
    ("jetbrains-mono", Start::Mine, Before::Nothing),
    ("restore-version", Start::Padnoir, Before::Nothing),
    ("try-live", Start::Mine, Before::OnTheConsole),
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
/// saved, so a macro's `Expect Saved` checks only what the macro did, and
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

/// Plays the macro `text`, named `name`, on `sim` until it ends, as the
/// port's loop asks the player for each step once the TUI rests. Returns
/// the outcome, the keys from the start, and the screen after each step.
fn play(sim: &mut Sim, name: &str, text: &str, before: Before) -> (Outcome, String, String) {
    sim.scratch_copy = true;
    let m = vtium_config_macro::parse(text).unwrap_or_else(|e| panic!("{}", e.in_file(name)));
    let mut player =
        Player::new(&m, Options::new(name, Pace::Off)).unwrap_or_else(|r| panic!("{}", r.why));
    player
        .start(&mut sim.app)
        .unwrap_or_else(|r| panic!("{}", r.why));
    if let Before::OnTheConsole = before {
        sim.app.set_macro_mode(None);
    }
    let mut screens = String::new();
    let mut n = 0usize;
    loop {
        n = n.saturating_add(1);
        assert!(n < 10_000, "{name} does not end");
        if let Some(status) = sim.exited {
            let _ = player.left(&sim.app, status);
            break;
        }
        match player.rested(&sim.app) {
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
    (player.outcome().clone(), player.path().to_string(), screens)
}

/// The last line of `text` that is a step: not blank and not a comment.
fn last_step(text: &str) -> Option<&str> {
    text.lines()
        .map(str::trim)
        .rfind(|l| !l.is_empty() && !l.starts_with('#'))
}

#[test]
fn every_scenario_of_the_guide_plays_to_its_final_expect() {
    let all = tapes();
    let names: Vec<&str> = all.iter().map(|(n, _)| n.as_str()).collect();
    let listed: Vec<&str> = SCENARIOS.iter().map(|(n, _, _)| *n).collect();
    assert_eq!(names, listed, "each macro of docs/scenarios has its row");
    let shots = std::env::var_os("VTIUM_DOC_SCENARIOS_SCREENS").map(PathBuf::from);
    let mut failed = Vec::new();
    for ((name, text), (_, start, before)) in all.iter().zip(SCENARIOS) {
        assert!(
            last_step(text).is_some_and(|l| l.starts_with("Expect")),
            "{name}: a scenario ends with the Expect that checks its result"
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
            let (outcome, keys, screens) = play(&mut sim, name, text, before);
            if let Some(dir) = &shots
                && cols == 100
            {
                std::fs::create_dir_all(dir).expect("the screens' folder");
                std::fs::write(dir.join(format!("{name}.txt")), &screens).expect("the screens");
            }
            let what = format!("{name} on {start:?} at {cols}×{rows}");
            match outcome {
                Outcome::Passed => {}
                Outcome::Failed { report, .. } => failed.push(format!("{what}:\n{report}")),
                other => failed.push(format!("{what}: {other:?}, keys from the start: {keys}")),
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}
