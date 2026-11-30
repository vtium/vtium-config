//! The macros of this folder, each played against the TUI with the
//! stand-in desk and terminal of `sim.rs`, on both machines, at 100×30
//! and at the 80×25 minimum. A failure names the macro, the line and the
//! keys from the start.
//!
//! References:
//! - ADR-1208 D8: a folder of macros, one test that plays each, and D2's
//!   two macros first, the first without its `Set Live` line.

use std::path::{Path, PathBuf};

use vtium_config_core::ui::Shared;
use vtium_config_tui::player::{Options, Outcome, Pace, Player};
use vtium_config_tui::port::{Next, Source};

use crate::sim::{Machine, Sim, Term};

/// The sizes each macro plays at: the size vtium-config is designed for,
/// and its minimum.
const SIZES: [(u16, u16); 2] = [(100, 30), (80, 25)];

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scenarios/macros")
}

/// The macros of the folder, by name, in order.
fn macros() -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = std::fs::read_dir(folder())
        .expect("the macros' folder")
        .map(|e| e.expect("an entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "vtmacro"))
        .map(|p| {
            let name = p
                .file_name()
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

/// `machine`'s shared state with its change saved, so a macro that ends
/// with `Expect Saved` checks only what it did itself.
fn saved(machine: Machine) -> Shared {
    let mut shared = machine.shared();
    let content = shared.document().content().clone();
    let installed =
        vtium_config_tui::player::scratch::would_install(shared.document().installed(), &content);
    shared.documents.saved(installed);
    shared
}

/// Plays the macro `text`, named `name`, on `sim` until it ends, as the
/// port's loop asks the player for each step once the TUI rests, and
/// returns the outcome with the keys from the start. The macro plays on
/// a scratch copy, so Save installs the document as it stands.
fn play(sim: &mut Sim, name: &str, text: &str) -> (Outcome, String) {
    sim.scratch_copy = true;
    let m = vtium_config_macro::parse(text).unwrap_or_else(|e| panic!("{}", e.in_file(name)));
    let mut player =
        Player::new(&m, Options::new(name, Pace::Off)).unwrap_or_else(|r| panic!("{}", r.why));
    player
        .start(&mut sim.app)
        .unwrap_or_else(|r| panic!("{}", r.why));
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
                let _ = sim.hand(event);
            }
            // no pace in a test, and a file's next line is always there
            Next::Pause(_) => {}
            Next::Idle | Next::Leave(_) => break,
        }
    }
    (player.outcome().clone(), player.path().to_string())
}

/// Each macro of the folder and the machines it plays on. The first
/// macro picks the next font set of the look's list by Down, which is
/// tiny5 on the screen map's machine; the large machine's list holds
/// other sets there, so that macro plays on the screen map's machine.
const PLAYS_ON: [(&str, &[Machine]); 3] = [
    ("delete-configuration.vtmacro", &[Machine::Map]),
    ("look-size.vtmacro", &[Machine::Map]),
    ("refuse-builtin.vtmacro", &Machine::BOTH),
];

#[test]
fn every_macro_of_the_folder_plays_to_its_end() {
    let all = macros();
    let names: Vec<&str> = all.iter().map(|(n, _)| n.as_str()).collect();
    let listed: Vec<&str> = PLAYS_ON.iter().map(|(n, _)| *n).collect();
    assert_eq!(names, listed, "each macro of the folder names its machines");
    for ((name, text), (_, machines)) in all.iter().zip(PLAYS_ON) {
        assert!(
            !text.lines().any(|l| l.trim() == "Set Live"),
            "{name}: a test never runs live"
        );
        for &machine in machines {
            for (cols, rows) in SIZES {
                let mut sim = Sim::start_on(Term::Vtium, machine, saved(machine), cols, rows, true);
                let (outcome, keys) = play(&mut sim, name, text);
                let what = format!("{name} on {} at {cols}×{rows}", machine.name());
                match outcome {
                    Outcome::Passed => {}
                    Outcome::Failed { report, .. } => panic!("{what}:\n{report}"),
                    other => panic!("{what}: {other:?}, keys from the start: {keys}"),
                }
            }
        }
    }
}

/// The first macro's Save reaches the stand-in desk once, and the saved
/// configuration then gives the first look tiny5 at 12 pt.
#[test]
fn the_first_macro_saves_the_look_s_font_set_and_size_once() {
    let (name, text) = macros()
        .into_iter()
        .find(|(n, _)| n == "look-size.vtmacro")
        .expect("the first macro");
    let machine = Machine::Map;
    let mut sim = Sim::start_on(Term::Vtium, machine, saved(machine), 100, 30, true);
    let (outcome, _) = play(&mut sim, &name, &text);
    assert_eq!(outcome, Outcome::Passed);
    assert_eq!(sim.bench.saves, 1);
    let installed = sim.app.shared().document().installed().text.clone();
    let conf = installed.expect("the installed vtium.conf");
    assert!(conf.contains("font-name = tiny5"), "{conf}");
    assert!(conf.contains("font-size = 12"), "{conf}");
}
