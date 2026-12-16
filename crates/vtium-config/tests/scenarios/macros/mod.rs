//! The macros of this folder, each played against the TUI with the
//! stand-in desk and terminal of `sim.rs`, on both machines, at 100×30
//! and at the 80×25 minimum. A failure names the macro, the line and the
//! keys from the start.
//!
//! A macro only acts, and makes sure of the screen with `Expect At`. The
//! test checks what the TUI holds at the lines [`CHECKS`] names: it plays
//! the macro to each such line, checks there, and plays on. Two of the
//! macros play on the screen map's machine, with a saved draft and fonts
//! that vtium-config-core builds, which an acceptance test case's
//! preconditions cannot write, so their checks stay here. What
//! refuse-builtin does is checked by the acceptance test case
//! `fonts/check-if-the-built-in-font-can-be-turned-off`, which plays it.
//!
//! References:
//! - ADR-1208 D8: a folder of macros, one test that plays each, and D2's
//!   two macros first, the first without its `Set Live` line.
//! - ADR-1518 D1: a macro acts, and the checks of the two macros that play
//!   on the fixture machine are Rust assertions here.

use std::path::{Path, PathBuf};

use vtium_config_core::ui::Shared;
use vtium_config_tui::player::label::{self, Screen};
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

/// `machine`'s shared state with its change saved, so a check that no
/// change waits to be saved checks only what the macro did itself.
fn saved(machine: Machine) -> Shared {
    let mut shared = machine.shared();
    let content = shared.document().content().clone();
    let installed =
        vtium_config_tui::player::scratch::would_install(shared.document().installed(), &content);
    shared.documents.saved(installed);
    shared
}

/// What the TUI holds once a macro has played to a line.
#[derive(Clone, Copy, Debug)]
enum Holds {
    /// The screen shows this text, read with one space between each word.
    Shows(&'static str),
    /// The screen shows the text this words item gives, read with one
    /// space between each word.
    ShowsWords(fn() -> String),
    /// The screen does not show the text this words item gives.
    LacksWords(fn() -> String),
    /// A line of the viewer begins with this label, as a line `Click`
    /// reaches does.
    Listed(&'static str),
    /// No change waits to be saved.
    Saved,
}

use Holds::{LacksWords, Listed, Saved, Shows, ShowsWords};

/// Delete's question about spare, which has 1 change not saved.
fn delete_spare() -> String {
    vtium_config_tui::sheets::words::delete("spare", 1)
}

/// The checks of the macros of the folder: the macro, the line it has
/// played to with that line's text, and what the TUI holds there. The
/// line's text comes with its number, so a check that an edit of the
/// macro moves away from its line fails as such.
const CHECKS: &[(&str, usize, &str, &[Holds])] = &[
    // the highlight is on spare, and nothing asks yet
    (
        "delete-configuration.vtmacro",
        12,
        "Up",
        &[LacksWords(delete_spare)],
    ),
    // Delete asks about the highlighted configuration
    (
        "delete-configuration.vtmacro",
        14,
        "Expect At any.question.confirm",
        &[ShowsWords(delete_spare)],
    ),
    // Escape keeps spare on its line, and changes nothing
    (
        "delete-configuration.vtmacro",
        16,
        "Expect At any.menu.file.manage",
        &[Listed("spare"), Saved],
    ),
    // the look's card shows the font set and the size the macro picked,
    // each on its line after its label
    (
        "look-size.vtmacro",
        21,
        "Expect At looks.look",
        &[Shows("Font set tiny5"), Shows("Size 12 pt")],
    ),
    // Save saved every change
    ("look-size.vtmacro", 25, "Expect At any.save.done", &[Saved]),
];

/// Whether the TUI, at rest, holds what `holds` says, or why not.
fn judge(sim: &Sim, holds: Holds) -> Result<(), String> {
    let screen = Screen::of(&sim.app);
    match holds {
        Shows(text) if sim.shows(text) => Ok(()),
        Shows(text) => Err(format!("the screen does not show {text:?}")),
        ShowsWords(words) => match words() {
            text if sim.shows(&text) => Ok(()),
            text => Err(format!("the screen does not show {text:?}")),
        },
        LacksWords(words) => match words() {
            text if sim.shows(&text) => Err(format!("the screen shows {text:?}")),
            _ => Ok(()),
        },
        Listed(name) if label::viewer_hits(&screen, name).is_empty() => {
            Err(format!("no line of the viewer begins with {name:?}"))
        }
        Listed(_) => Ok(()),
        Saved => match sim.app.shared().document().count() {
            0 => Ok(()),
            n => Err(format!("{n} changes wait to be saved")),
        },
    }
}

/// Plays the macro `text`, named `name`, on `sim` until it ends, as the
/// port's loop asks the player for each step once the TUI rests, and
/// checks what [`CHECKS`] names for it at each of its lines; the outcome
/// and the keys from the start, or the failed check with the screen. The
/// macro plays on a scratch copy, so Save installs the document as it
/// stands. The lines up to a check play as one macro, then the lines up
/// to the next, each with a blank line in place of each line played
/// before it, so a failure names its line in the whole macro.
fn play(sim: &mut Sim, name: &str, text: &str) -> Result<(Outcome, String), String> {
    sim.scratch_copy = true;
    let lines: Vec<&str> = text.lines().collect();
    let mut played = 0usize;
    let mut keys = String::new();
    for &(_, line, at, holds) in CHECKS.iter().filter(|(m, ..)| *m == name) {
        let written = lines.get(line.wrapping_sub(1)).copied();
        assert_eq!(written, Some(at), "{name}:{line} holds a check");
        let (outcome, path) = play_lines(sim, name, &lines[..line], played);
        keys = format!("{keys} {path}");
        if outcome != Outcome::Passed {
            return Ok((outcome, keys));
        }
        played = line;
        for &h in holds {
            judge(sim, h).map_err(|why| {
                format!(
                    "{name}:{line}: {why}\nKeys from the start:{keys}\n{}",
                    sim.screen().join("\n")
                )
            })?;
        }
    }
    let (outcome, path) = play_lines(sim, name, &lines, played);
    Ok((outcome, format!("{keys} {path}")))
}

/// Plays `lines` after the first `played` of them, as [`play`] does, and
/// returns the outcome with the keys this part pressed. The player's
/// report of the end is not handed to the TUI, since it would take the
/// message line that a check reads.
fn play_lines(sim: &mut Sim, name: &str, lines: &[&str], played: usize) -> (Outcome, String) {
    let text: String = lines
        .iter()
        .enumerate()
        .map(|(i, l)| {
            if i < played {
                "\n".to_owned()
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    let m = vtium_config_macro::parse(&text).unwrap_or_else(|e| panic!("{}", e.in_file(name)));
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
            Next::Event(_) if *player.outcome() != Outcome::Playing => break,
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
                let what = format!("{name} on {} at {cols}×{rows}", machine.name());
                let (outcome, keys) =
                    play(&mut sim, name, text).unwrap_or_else(|why| panic!("{what}: {why}"));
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
    let (outcome, _) = play(&mut sim, &name, &text).unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(outcome, Outcome::Passed);
    assert_eq!(sim.bench.saves, 1);
    let installed = sim.app.shared().document().installed().text.clone();
    let conf = installed.expect("the installed vtium.conf");
    assert!(conf.contains("font-name = tiny5"), "{conf}");
    assert!(conf.contains("font-size = 12"), "{conf}");
}
