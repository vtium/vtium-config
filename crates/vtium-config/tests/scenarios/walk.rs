//! The walk to each screen of the snapshots: the keys that reach each
//! node of the committed map, found on each size and machine the
//! snapshots draw. The map's abstract state stands for many screens, so
//! a path read off the map alone can land on another screen; the walk
//! presses each path it keeps and keeps it for the node it reached. It
//! takes keys before clicks, since a click lands on whatever the screen
//! puts under it.
//!
//! References:
//! - ADR-1206 D5, "The screens are text snapshots".

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;

use super::explore;
use super::sim::{Machine, Sim, Term};
use super::state::{Abs, StateKind};

/// Key sequences from the start on the large machine that the walk starts
/// from, as it starts from the explorer's seeds on the screen map's
/// machine. The large machine's lists are long, and its abstract state
/// does not tell one row of a group from the next, so the walk would not
/// step down a list to the group below. Each seed is one key short of the
/// screens it opens there.
fn large_seeds() -> Vec<Vec<&'static str>> {
    let down = |n: usize| std::iter::repeat_n("Down", n);
    let looks = |n: usize, then: &[&'static str]| {
        std::iter::once("3")
            .chain(down(n))
            .chain(then.iter().copied())
            .collect::<Vec<_>>()
    };
    vec![
        // the card of the terminal gpu0 in Flow, whose Enter types its name
        vec!["Right", "Enter"],
        // a display's part in NEW PATH, opened, whose Down opens its choices
        vec!["Alt-O", "e", "Left", "Enter"],
        // On this machine the first two looks lack fonts. Enter at
        // the question on the first one starts the trial.
        vec!["3", "u"],
        // the first font set, below the ten looks of the configuration,
        // the three built-in looks and the line that opens the font sets,
        // whose Enter opens it
        looks(14, &[]),
        // the new font set form, whose Enter on its Font line opens the list
        looks(14, &["n"]),
        // the new font set form's Name line, whose Enter types it
        looks(14, &["n", "End", "Up"]),
        // nord, the third color scheme, below the looks and the font sets,
        // whose Enter opens its colors and whose c copies it
        looks(36, &[]),
        // the copy of nord, whose e edits it
        looks(36, &["c", "Enter"]),
        // the editor of the copy of nord, whose Enter opens a color's list
        // box and whose # types a color
        looks(36, &["c", "Enter", "e"]),
        // the question of a system font, from the detail of a font in the
        // person's own folder, found by the search among the file types:
        // the screen map's walk now reaches the question from the fonts
        // for text, so no line of its map leads there from a detail
        vec![
            "1", "Enter", "Down", "Enter", "?", "M", "i", "n", "e", "Enter", "Enter", "Enter",
        ],
        // Add to a font set's question on an active font, found by the
        // search, whose Enter lists the roles
        vec![
            "1", "?", "F", "a", "m", "i", "l", "y", "0", "0", "0", "8", "Enter", "Esc", "a",
        ],
    ]
}

/// The screens a machine does not have, each with the reason. The walk
/// does not look for them there, and their snapshot says so.
const NOT_ON: [(Machine, &str, &str); 1] = [(
    Machine::Large,
    "flow.others",
    "the large machine has only keyboards and mice, so Flow has no box of other inputs",
)];

/// The keys that reach each node.
pub type Paths = BTreeMap<String, Vec<&'static str>>;

/// Why `machine` has no screen `node`, where [`NOT_ON`] says so.
pub fn not_on(machine: Machine, node: &str) -> Option<&'static str> {
    NOT_ON
        .iter()
        .find(|(m, n, _)| *m == machine && *n == node)
        .map(|(_, _, why)| *why)
}

/// The committed map of a vtium console, read as a graph: the nodes it
/// reaches from the start, and for each state, as the map writes it, the
/// keys whose lines leave it. The keys that resize the terminal and the
/// states below the minimum size are left out, so each path works at both
/// sizes.
pub struct Graph {
    pub nodes: BTreeSet<String>,
    keys: BTreeMap<String, Vec<&'static str>>,
    /// The keys whose lines leave any state of each node.
    by_node: BTreeMap<String, Vec<&'static str>>,
}

/// The node of a state as the map writes it, `vtium NODE(…) +unsaved`: its
/// second word, up to its parenthesis.
pub fn node_of(state: &str) -> &str {
    state
        .split_whitespace()
        .nth(1)
        .unwrap_or_default()
        .split('(')
        .next()
        .unwrap_or_default()
}

pub fn graph() -> Graph {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scenarios/map-vtium.tsv");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let mut next: BTreeMap<String, Vec<(&'static str, String)>> = BTreeMap::new();
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("from\t"))
    {
        let mut cols = line.split('\t');
        let (Some(from), Some(key), Some(to)) = (cols.next(), cols.next(), cols.next()) else {
            continue;
        };
        if matches!(key, "Shrink" | "Grow") || from.contains("below 80×25") {
            continue;
        }
        let Some(key) = explore::name_of(key) else {
            continue;
        };
        let out = next.entry(from.to_owned()).or_default();
        if !out.iter().any(|(k, t)| *k == key && t == to) {
            out.push((key, to.to_owned()));
        }
    }
    let start = super::state::of(&Sim::start(Term::Vtium, Machine::Map, 80, 25)).to_string();
    let mut seen = BTreeSet::from([start.clone()]);
    let mut queue = VecDeque::from([start]);
    let mut nodes = BTreeSet::new();
    while let Some(state) = queue.pop_front() {
        let node = node_of(&state);
        if !node.is_empty() && node != "left" {
            nodes.insert(node.to_owned());
        }
        for (_, to) in next.get(&state).into_iter().flatten() {
            if seen.insert(to.clone()) {
                queue.push_back(to.clone());
            }
        }
    }
    let mut keys: BTreeMap<String, Vec<&'static str>> = BTreeMap::new();
    let mut by_node: BTreeMap<String, Vec<&'static str>> = BTreeMap::new();
    for (from, out) in next {
        let node = node_of(&from).to_owned();
        for (k, _) in out {
            for ks in [
                keys.entry(from.clone()).or_default(),
                by_node.entry(node.clone()).or_default(),
            ] {
                if !ks.contains(&k) {
                    ks.push(k);
                }
            }
        }
    }
    Graph {
        nodes,
        keys,
        by_node,
    }
}

/// Whether `key` is the mouse's, a click or the wheel, which lands on what
/// the screen puts under it rather than on what the key table says.
pub fn mouse(key: &str) -> bool {
    key.starts_with("Click") || key.starts_with("Wheel")
}

/// What a path costs: its clicks first, then its length, so the walk takes
/// keys where keys reach a node and a click only where none do.
fn cost(path: &[&str]) -> (usize, usize) {
    (path.iter().filter(|k| mouse(k)).count(), path.len())
}

/// The most keys the walk adds to a seed, where it looks on another size
/// or machine for the nodes that the paths of the map's own size and
/// machine do not reach there.
const EXTRA_MAX: usize = 1;

/// The cheapest keys to each node of `graph` on `machine` at `size`, by
/// [`cost`], each path pressed on the TUI and kept for the node it
/// reached there. The map is made on the screen map's machine at 80×25,
/// and its abstract state stands for many screens, so a line of the map
/// can lead elsewhere from another screen, at another size or on another
/// machine; the walk therefore keeps only where a path lands.
///
/// With no `known` paths, the walk starts from the start and goes as far
/// as it must. With the paths found on the map's own size and machine,
/// it keeps each that lands on its node here, and looks for the rest at
/// most [`EXTRA_MAX`] keys past the seeds. On the screen map's machine the
/// seeds are the explorer's, since their highlight opens nodes that the
/// abstract state does not tell apart, and on the large machine they are
/// [`large_seeds`].
///
/// From a state the map knows, the walk tries the keys of the map's lines
/// out of that state; from another state of a node the map knows, the
/// keys out of any state of the node; and from any other state every key
/// of the alphabet. It stops once it has found every node that the
/// machine has.
pub fn paths(machine: Machine, size: (u16, u16), graph: &Graph, known: Option<&Paths>) -> Paths {
    type Item = (Vec<&'static str>, bool, usize);
    let start = (Term::Vtium, machine, size.0, size.1);
    let every: Vec<&'static str> = explore::ALPHABET
        .iter()
        .map(|(n, _)| *n)
        .filter(|n| !matches!(*n, "Shrink" | "Grow"))
        .collect();
    let mut queue: BTreeMap<(usize, usize, usize), Vec<Item>> = BTreeMap::new();
    // the queue's order: the clicks, then the keys added past a seed, then
    // the length
    let order = |path: &[&str], extra: usize| {
        let (clicks, len) = cost(path);
        (clicks, extra, len)
    };
    let mut found = Paths::new();
    match known {
        None => queue
            .entry((0, 0, 0))
            .or_default()
            .push((Vec::new(), false, 0)),
        Some(known) => {
            let tries: Vec<(&String, &Vec<&'static str>)> = known.iter().collect();
            let landed = super::par::map(&tries, |(_, path)| {
                super::state::of(&Sim::reach(start, path)).node
            });
            for ((node, path), at) in tries.into_iter().zip(landed) {
                if at == node.as_str() {
                    found.insert(node.clone(), path.clone());
                }
            }
        }
    }
    let seeds = match machine {
        Machine::Map => explore::SEEDS.iter().map(|s| s.to_vec()).collect(),
        Machine::Large => large_seeds(),
    };
    for seed in seeds {
        // from the start, a seed's keys count as keys the walk adds
        let extra = if known.is_none() { seed.len() } else { 0 };
        queue
            .entry(order(&seed, extra))
            .or_default()
            .push((seed, true, extra));
    }
    let mut seen: BTreeSet<Abs> = BTreeSet::new();
    while let Some((_, batch)) = queue.pop_first() {
        let mut wanted = graph.nodes.iter().filter(|n| not_on(machine, n).is_none());
        if wanted.all(|n| found.contains_key(n)) {
            break;
        }
        let reached = super::par::map(&batch, |(path, _, _)| {
            super::state::of(&Sim::reach(start, path))
        });
        for ((path, seed, extra), abs) in batch.into_iter().zip(reached) {
            if abs.kind == StateKind::Left || abs.small {
                continue;
            }
            // a seed is walked from even where its state was seen, since
            // its highlight acts otherwise
            if !seen.insert(abs.clone()) && !seed {
                continue;
            }
            found
                .entry(abs.node.to_owned())
                .or_insert_with(|| path.clone());
            if known.is_some() && extra >= EXTRA_MAX {
                continue;
            }
            let keys = graph
                .keys
                .get(&abs.to_string())
                .or_else(|| graph.by_node.get(abs.node))
                .unwrap_or(&every);
            for key in keys {
                let mut next = path.clone();
                next.push(key);
                queue
                    .entry(order(&next, extra + 1))
                    .or_default()
                    .push((next, false, extra + 1));
            }
        }
    }
    found
}
