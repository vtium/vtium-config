//! The screens of the rebuilt TUI as text snapshots: each node the map
//! reaches, drawn at 100×30 and at 80×25, on the screen map's machine and
//! on the large machine, each by the keys that [`super::walk`] finds reach
//! it there. Each snapshot holds the four screens, each followed by the
//! grid of the attributes its cells keep without color. They are baselines,
//! and `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config --test scenarios
//! every_screen` writes them again under `tests/scenarios/snapshots/`. A
//! snapshot that `tests/scenarios/snapshots/unapproved.tsv` lists waits for
//! the maintainer's approval: when it moves, the test reports it and fails
//! nothing. An approved snapshot that moves fails.
//!
//! The test also checks each screen: the keys reach the node the snapshot
//! names; every row is the screen's width;
//! at 80×25 the same keys reach the same node, and every button of the
//! action bar at 100×30 is on the bar or behind More, so the screen is
//! cramped but still works; and drawn without color, as under `NO_COLOR`
//! and on a monochrome console, a cell set apart by color alone keeps an
//! attribute, as a highlight keeps reverse video.
//!
//! References:
//! - ADR-1206 D10, "Designed for 100×30, usable at 80×25" and "Sixteen
//!   colors, `NO_COLOR` and a monochrome console".
//! - ADR-1206 D5, "The screens are text snapshots".

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use ratatui_core::buffer::Buffer;
use ratatui_core::style::{Color, Modifier};

use super::explore;
use super::sim::{self, Machine, Sim, Term};
use super::walk::{self, mouse, not_on};

/// The sizes every screen is checked at: the one vtium-config is designed
/// for, and the minimum.
const SIZES: [(u16, u16); 2] = [(100, 30), (80, 25)];

/// The TUI on `machine` at `size`, drawn in color or not, after `keys`.
fn reach(machine: Machine, size: (u16, u16), color: bool, keys: &[String]) -> Sim {
    let mut sim = Sim::start_in(Term::Vtium, machine, size.0, size.1, color);
    for k in keys {
        sim.press(explore::press_of(k));
    }
    sim
}

/// A grid of the attributes each cell of `buf` keeps without color: `.`
/// none, `b` bold, `u` underline, `r` reverse, `B` bold and underline, `R`
/// bold and reverse, `U` underline and reverse, `X` all three.
fn attributes(buf: &Buffer) -> Vec<String> {
    let a = buf.area;
    (a.y..a.bottom())
        .map(|y| {
            (a.x..a.right())
                .map(|x| {
                    let m = buf.cell((x, y)).map_or(Modifier::empty(), |c| c.modifier);
                    match (
                        m.contains(Modifier::BOLD),
                        m.contains(Modifier::UNDERLINED),
                        m.contains(Modifier::REVERSED),
                    ) {
                        (false, false, false) => '.',
                        (true, false, false) => 'b',
                        (false, true, false) => 'u',
                        (false, false, true) => 'r',
                        (true, true, false) => 'B',
                        (true, false, true) => 'R',
                        (false, true, true) => 'U',
                        (true, true, true) => 'X',
                    }
                })
                .collect()
        })
        .collect()
}

/// Whether `symbol` draws a shape that reads without color: a line of a
/// box or a rule, an arrow, an ellipsis, or a mark such as ● or ○, whose
/// glyph says what it is.
fn shape(symbol: &str) -> bool {
    symbol.chars().all(|c| {
        matches!(c, '\u{2190}'..='\u{21ff}' | '\u{2500}'..='\u{25ff}' | '…' | '›' | '‹' | '✓' | '✗' | '·')
    })
}

/// The screen drawn without color has the text of the screen in color and
/// no color, and every cell the color screen sets apart by color alone
/// keeps an attribute or a shape that reads without it: a cell with a
/// background color, such as a highlight, keeps an attribute, such as
/// reverse video, and a colored cell that is no letter, digit or shape,
/// keeps one too. A cell in a 24-bit color is a sample of a color scheme
/// the person sets up, such as a scheme's sample line on its background,
/// since the TUI draws its own marks in the sixteen colors; the hex values
/// beside the sample say the same without color.
fn marks_survive_without_color(color: &Buffer, mono: &Buffer) -> Result<(), String> {
    let a = color.area;
    for y in a.y..a.bottom() {
        for x in a.x..a.right() {
            let (Some(c), Some(m)) = (color.cell((x, y)), mono.cell((x, y))) else {
                continue;
            };
            if c.symbol() != m.symbol() {
                return Err(format!("the text differs without color at {x},{y}"));
            }
            if m.fg != Color::Reset || m.bg != Color::Reset {
                return Err(format!("{x},{y} has color under NO_COLOR"));
            }
            let sample = matches!(c.bg, Color::Rgb(..)) || matches!(c.fg, Color::Rgb(..));
            let plain = m.modifier.is_empty() && !sample;
            if c.bg != Color::Reset && plain {
                return Err(format!(
                    "{:?} at {x},{y} is set apart by its background color alone",
                    c.symbol()
                ));
            }
            let glyph = c.symbol().trim();
            let reads = glyph.is_empty()
                || glyph.chars().any(char::is_alphanumeric)
                || shape(glyph)
                || glyph.chars().all(|ch| ch.is_ascii_punctuation());
            if c.fg != Color::Reset && plain && !reads {
                return Err(format!("{glyph:?} at {x},{y} is marked by color alone"));
            }
        }
    }
    Ok(())
}

/// The ids of the rows the action bar offers, on the bar or behind More.
fn bar_ids(sim: &Sim) -> BTreeSet<String> {
    vtium_config_tui::view::layout(&sim.app)
        .bar
        .buttons
        .iter()
        .filter_map(|b| b.action.map(str::to_owned))
        .collect()
}

fn snapshot_path(node: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/scenarios/snapshots")
        .join(format!("{node}.txt"))
}

/// Whether `tests/scenarios/snapshots/unapproved.tsv` lists the snapshot
/// of `node`: one the maintainer has not approved, whose move is reported
/// and fails nothing.
fn unapproved(node: &str) -> bool {
    let list =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scenarios/snapshots/unapproved.tsv");
    std::fs::read_to_string(list)
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.starts_with('#'))
        .any(|l| l.split('\t').next() == Some(node))
}

/// Every node the map reaches, drawn at both sizes on both machines, each
/// screen checked and kept as a snapshot.
#[test]
fn every_screen_fits_works_at_80x25_and_reads_without_color() {
    let bless = std::env::var_os("VTIUM_CONFIG_BLESS").is_some();
    let graph = walk::graph();
    assert!(
        graph.nodes.len() > 30,
        "the map reaches {} nodes",
        graph.nodes.len()
    );
    let mut walked: BTreeMap<(Machine, (u16, u16)), walk::Paths> = BTreeMap::new();
    // the walk on the map's own size and machine first, whose paths the
    // walk then tries on the other sizes and machines
    let own = walk::paths(Machine::Map, (80, 25), &graph, None);
    for machine in Machine::BOTH {
        for size in SIZES {
            let p = if (machine, size) == (Machine::Map, (80, 25)) {
                own.clone()
            } else {
                walk::paths(machine, size, &graph, Some(&own))
            };
            walked.insert((machine, size), p);
        }
    }
    let nodes: Vec<&String> = graph.nodes.iter().collect();
    let found = super::par::map(&nodes, |node| {
        let mut failures = Vec::new();
        let mut text = String::new();
        let keys_at = |machine: Machine, size: (u16, u16)| -> Option<Vec<String>> {
            walked
                .get(&(machine, size))
                .and_then(|p| p.get(node.as_str()))
                .map(|k| k.iter().map(|k| (*k).to_owned()).collect())
        };
        for machine in Machine::BOTH {
            let wide_keys = keys_at(machine, (100, 30));
            for size in SIZES {
                let (c, r) = size;
                if let Some(why) = not_on(machine, node) {
                    if keys_at(machine, size).is_some() {
                        failures.push(format!(
                            "{node} {c}×{r} on the {} machine: the walk reaches the node, which NOT_ON says the machine lacks: take it out of NOT_ON",
                            machine.name()
                        ));
                    }
                    text.push_str(&format!(
                        "== {} machine, {c}×{r}: no {node}, because {why}\n",
                        machine.name()
                    ));
                    continue;
                }
                let Some(keys) = keys_at(machine, size) else {
                    failures.push(format!(
                        "{node} {c}×{r} on the {} machine: no keys reach the node",
                        machine.name()
                    ));
                    text.push_str(&format!(
                        "== {} machine, {c}×{r}: no keys reach {node}\n",
                        machine.name()
                    ));
                    continue;
                };
                let at = format!(
                    "{node} {c}×{r} on the {} machine: {}",
                    machine.name(),
                    keys.join(" ")
                );
                let sim = reach(machine, size, true, &keys);
                let mono = reach(machine, size, false, &keys);
                let (color_buf, mono_buf) = (sim.draw(), mono.draw());
                if sim.app.node() != node.as_str() || mono.app.node() != node.as_str() {
                    failures.push(format!(
                        "{at}: the keys reach {} instead of {node}",
                        sim.app.node()
                    ));
                }
                for (y, row) in sim::rows(&color_buf).iter().enumerate() {
                    if sim::width(row) != usize::from(c) {
                        failures.push(format!("{at}: row {y} is not the screen's width: {row:?}"));
                    }
                }
                if let Err(e) = marks_survive_without_color(&color_buf, &mono_buf) {
                    failures.push(format!("{at}: {e}"));
                }
                // the keys that reach the node at 100×30 reach it at 80×25
                // too, with every button; More and a click land on what the
                // width puts there, so their keys reach other screens at
                // other widths
                if let Some(wide_keys) = wide_keys.as_ref().filter(|_| size == (80, 25)) {
                    let by_width = wide_keys.iter().any(|k| k == "." || mouse(k));
                    let wide = reach(machine, (100, 30), true, wide_keys);
                    let small = reach(machine, size, true, wide_keys);
                    if !by_width && small.exited.is_none() && wide.exited.is_none() {
                        let at = format!(
                            "{node} 80×25 on the {} machine: {}",
                            machine.name(),
                            wide_keys.join(" ")
                        );
                        if small.app.node() != wide.app.node() {
                            failures.push(format!(
                                "{at}: the keys reach {} at 80×25 and {} at 100×30",
                                small.app.node(),
                                wide.app.node()
                            ));
                        } else {
                            let lost: Vec<String> = bar_ids(&wide)
                                .difference(&bar_ids(&small))
                                .cloned()
                                .collect();
                            if !lost.is_empty() {
                                failures.push(format!(
                                    "{at}: the action bar at 80×25 loses {lost:?}, neither on it nor behind More"
                                ));
                            }
                        }
                    }
                }
                text.push_str(&format!(
                    "== {} machine, {c}×{r}: {} (keys: {})\n",
                    machine.name(),
                    sim.app.node(),
                    keys.join(" ")
                ));
                text.push_str(&sim::rows(&color_buf).join("\n"));
                text.push_str("\n-- attributes without color --\n");
                text.push_str(&attributes(&mono_buf).join("\n"));
                text.push('\n');
            }
        }
        let path = snapshot_path(node);
        if bless {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Err(e) = std::fs::write(&path, &text) {
                failures.push(format!("{}: {e}", path.display()));
            }
        } else if std::fs::read_to_string(&path).unwrap_or_default() != text {
            let moved = format!(
                "the snapshot {} moved; with VTIUM_CONFIG_BLESS=1 the test writes it again",
                path.display()
            );
            if unapproved(node) {
                eprintln!("{moved}; it is unapproved, so it fails nothing\n{text}");
            } else {
                failures.push(moved);
            }
        }
        failures
    });
    let failures = super::checks::expected(found.into_iter().flatten().collect());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
