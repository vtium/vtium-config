//! The scenario walk of the rebuilt TUI: vtium-config-tui's App with the
//! six tab crates' tabs, driven by script and checked after every key.
//! The explorer walks the TUI with no terminal, and its map of states and
//! keys is committed beside this file, one file for each kind of
//! terminal. README.md says how the map is read and written again.

mod card_lists;
mod checks;
mod explore;
mod fields;
mod fixes;
mod macros;
mod pairs;
mod reference;
mod run;
mod screens;
mod sim;
mod state;
mod tables;
mod use_cases;
mod walk;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use explore::{Map, Step};
use sim::{Sim, Term};
use state::{Abs, StateKind};

/// Work spread over the machine's cores, with its results in the order of
/// the items, so what a test reports does not depend on which thread
/// finished first.
mod par {
    /// The threads the walk uses: one for each core.
    pub fn threads() -> usize {
        std::thread::available_parallelism().map_or(1, usize::from)
    }

    /// Runs `work` on each of `items` on as many threads as the machine
    /// has cores. Each thread takes the next item no thread has taken yet,
    /// so a few slow items do not hold up the rest. A panic in `work`
    /// reaches the caller with its own message.
    pub fn map<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let threads = threads().clamp(1, items.len().max(1));
        let next = AtomicUsize::new(0);
        let mut done: Vec<(usize, R)> = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..threads)
                .map(|_| {
                    scope.spawn(|| {
                        let mut out = Vec::new();
                        loop {
                            let i = next.fetch_add(1, Ordering::Relaxed);
                            let Some(item) = items.get(i) else {
                                return out;
                            };
                            out.push((i, work(item)));
                        }
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
                .collect()
        });
        done.sort_unstable_by_key(|(i, _)| *i);
        done.into_iter().map(|(_, r)| r).collect()
    }
}

fn map_path(term: Term) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/scenarios")
        .join(format!("map-{}.tsv", term.name()))
}

/// The header of a map file.
const MAP_HEAD: &str = "# The transitions of vtium-config's rebuilt TUI that tests/scenarios/main.rs explores: from-state, key, to-state, and what the key caused. A key that leaves the state as it was and causes nothing is left out.\nfrom\tkey\tto\teffects\n";

/// The map's text: every transition that changes the state or causes
/// something, sorted.
fn map_text(map: &Map) -> String {
    let lines: BTreeSet<String> = map
        .steps
        .iter()
        .filter(|s| !s.idle())
        .map(Step::line)
        .collect();
    let mut text = MAP_HEAD.to_owned();
    for line in lines {
        text.push_str(&line);
        text.push('\n');
    }
    text
}

/// Every state the walk reached gets back to a state that leaves, so no
/// state traps the person.
fn unreachable_exits(map: &Map) -> Vec<String> {
    let mut back: BTreeMap<&Abs, Vec<&Abs>> = BTreeMap::new();
    for s in &map.steps {
        back.entry(&s.to).or_default().push(&s.from);
    }
    let mut good: BTreeSet<&Abs> = map
        .states
        .iter()
        .filter(|s| s.kind == StateKind::Left)
        .collect();
    let mut todo: Vec<&Abs> = good.iter().copied().collect();
    while let Some(s) = todo.pop() {
        for from in back.get(s).into_iter().flatten() {
            if good.insert(from) {
                todo.push(from);
            }
        }
    }
    map.states
        .iter()
        .filter(|s| !good.contains(s))
        .map(|s| format!("no key sequence leaves from {s}"))
        .collect()
}

/// A key that no row of the key table names, F12, which acts nowhere but
/// clears the message line, as every key does.
const INERT: sim::Press = sim::Press::Key(vtium_config_widgets::keys::Key::plain(
    vtium_config_widgets::keys::Code::F(12),
));

/// The buttons each state's action bar offers, by the node they are on and
/// the row they act as, and whether one of the row's keys changes
/// something there: at once in some state of the node, or else after one
/// of the keys that move, which takes the highlight off the edge of a list
/// to an item the key acts on, or after a letter typed, which gives a
/// typed value something to delete.
fn buttons_that_act(map: &Map) -> BTreeMap<(String, String), bool> {
    let t = tables::tables();
    let reps: Vec<(&Abs, &explore::Reached)> = map
        .reps
        .iter()
        .filter(|(abs, _)| {
            !matches!(
                abs.kind,
                StateKind::Left | StateKind::TooSmall | StateKind::Menu | StateKind::Use
            )
        })
        .collect();
    // whether `key` acts in the state `abs` after `first`, where `first`
    // keeps the TUI in the state's node
    let acts_after = |abs: &Abs,
                      (path, start): &explore::Reached,
                      first: Option<&'static str>,
                      key: &'static str| {
        let mut moved = Sim::reach(*start, path);
        let mut keys = path.clone();
        if let Some(f) = first {
            moved.press(explore::press_of(f));
            keys.push(f);
            if moved.exited.is_some() || moved.app.node() != abs.node {
                return false;
            }
        }
        // a key no row names clears the message line, which any key
        // clears, so the key under test is not credited with that
        moved.press(INERT);
        if moved.exited.is_some() || moved.app.node() != abs.node {
            return false;
        }
        let screen = moved.screen();
        let from = state::of(&moved);
        let did = moved.press(explore::press_of(key));
        let step = Step {
            from,
            key,
            to: state::of(&moved),
            did,
            path: keys,
            start: *start,
        };
        checks::acted(&screen, &moved.screen(), &step)
    };
    // each state's buttons, by their rows and the key each is pressed by
    let offered = par::map(&reps, |(_, (path, start))| {
        let rep = Sim::reach(*start, path);
        let layout = vtium_config_tui::view::layout(&rep.app);
        layout
            .bar
            .buttons
            .iter()
            .filter_map(|b| b.action)
            .filter_map(|id| Some((id, t.row(id)?.keys.first().copied()?)))
            .collect::<Vec<_>>()
    });
    let asks: Vec<(usize, &'static str, &'static str)> = offered
        .iter()
        .enumerate()
        .flat_map(|(i, b)| b.iter().map(move |(id, key)| (i, *id, *key)))
        .collect();
    let at_once = par::map(&asks, |(i, _, key)| {
        reps.get(*i)
            .is_some_and(|(abs, reached)| acts_after(abs, reached, None, key))
    });
    let mut all: BTreeMap<(String, String), bool> = BTreeMap::new();
    for ((i, id, _), acts) in asks.iter().zip(&at_once) {
        if let Some((abs, _)) = reps.get(*i) {
            *all.entry((abs.node.to_owned(), (*id).to_owned()))
                .or_default() |= acts;
        }
    }
    // the rest, after a key that moves or a letter, in every state
    let later: Vec<&(usize, &'static str, &'static str)> = asks
        .iter()
        .filter(|(i, id, _)| {
            reps.get(*i)
                .is_some_and(|(abs, _)| !all[&(abs.node.to_owned(), (*id).to_owned())])
        })
        .collect();
    let after = par::map(&later, |(i, _, key)| {
        reps.get(*i).is_some_and(|(abs, reached)| {
            checks::MOVING
                .iter()
                .chain(&["e"])
                .any(|m| acts_after(abs, reached, Some(*m), key))
        })
    });
    for ((i, id, _), acts) in later.iter().zip(after) {
        if let Some((abs, _)) = reps.get(*i) {
            *all.entry((abs.node.to_owned(), (*id).to_owned()))
                .or_default() |= acts;
        }
    }
    all
}

/// The 0-switch run: every key in every state of every kind of terminal,
/// with every check after every key, the map compared with the committed
/// one, and the tables met. The explorer walks each kind of terminal in
/// turn, each on all the machine's cores.
///
/// References:
/// - ADR-1206 D5: the exhaustive walk is the deterministic gate for
///   navigation.
#[test]
fn every_key_in_every_state_keeps_the_rules() {
    let bless = std::env::var_os("VTIUM_CONFIG_BLESS").is_some();
    let mut failures = Vec::new();
    let mut reached: BTreeSet<&'static str> = BTreeSet::new();
    let mut acting: BTreeMap<(String, String), bool> = BTreeMap::new();
    for term in Term::ALL {
        let map = explore::explore(term);
        failures.extend(map.failures.iter().cloned());
        failures.extend(unreachable_exits(&map));
        reached.extend(map.states.iter().map(|s| s.node));
        for (k, acts) in buttons_that_act(&map) {
            *acting.entry(k).or_default() |= acts;
        }
        let path = map_path(term);
        let text = map_text(&map);
        if bless {
            std::fs::write(&path, &text).expect("the map");
            continue;
        }
        let committed = std::fs::read_to_string(&path).unwrap_or_default();
        if committed != text {
            let (old, new): (BTreeSet<&str>, BTreeSet<&str>) =
                (committed.lines().collect(), text.lines().collect());
            let gone: Vec<&&str> = old.difference(&new).take(10).collect();
            let came: Vec<&&str> = new.difference(&old).take(10).collect();
            failures.push(format!(
                "the map of {} moved; with VTIUM_CONFIG_BLESS=1 the test writes it again.\n  gone: {gone:#?}\n  new: {came:#?}",
                path.display()
            ));
        }
    }
    for ((node, row), acts) in &acting {
        if !acts {
            failures.push(format!(
                "the action bar of {node} offers the row {row}, and its key changes nothing there in any state the walk reached"
            ));
        }
    }
    failures.extend(checks::unreached(&reached));
    let failures = checks::known(failures);
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// ADR-1403's interface tree holds together with its key table, the
/// overlay of D11 included: every parent is a node, every key row a node
/// names is a row of the table, every key row applies in at least one
/// node, and every key a supported row names is a key of the explorer's
/// alphabet.
// Try live is gone: in the explored map of every kind of terminal, `t`
// moves no screen of a tab and causes nothing there. It acts only where
// any key does, on Use's countdown, which it ends, and where a value is
// typed, which takes it as a letter. A node takes typed letters when the
// interface tree gives it the row `char.typing`, whatever its name says,
// as `looks.font-set-name` and the `?` search do.
//
// References:
// - ADR-1201 D4, its note of 2026-11-29: Use in place of Try live.
#[test]
fn no_tab_answers_t_in_the_explored_map() {
    let t = tables::tables();
    let typed = |node: &str| {
        t.node(node)
            .is_some_and(|n| n.keys.iter().any(|k| k == "char.typing"))
    };
    for term in Term::ALL {
        let text = std::fs::read_to_string(map_path(term)).expect("the committed map");
        let acting: Vec<&str> = text
            .lines()
            .filter(|l| l.split('\t').nth(1) == Some("t"))
            .filter(|l| {
                let from = l.split('\t').next().unwrap_or_default();
                let node = walk::node_of(from);
                !(node == "any.use" || typed(node))
            })
            .collect();
        assert!(acting.is_empty(), "{}: t acts: {acting:#?}", term.name());
    }
}

#[test]
fn the_interface_tree_and_the_key_table_name_each_other() {
    let t = tables::tables();
    let mut failures = Vec::new();
    for node in &t.tree {
        if node.parent != "-" && t.node(&node.parent).is_none() {
            failures.push(format!("{}'s parent {} is no node", node.id, node.parent));
        }
        for key in &node.keys {
            if t.row(key).is_none() {
                failures.push(format!(
                    "{} names the key row {key}, which the key table lacks",
                    node.id
                ));
            }
        }
    }
    for row in &t.rows {
        if !t.tree.iter().any(|n| n.keys.contains(&row.id)) {
            failures.push(format!("the key row {} applies in no node", row.id));
        }
        // a key the explorer cannot press is a key the map never tries;
        // the mouse's words, and the rows about any key or about what the
        // screen shows, name no key of their own
        if row.supported {
            for key in row
                .key
                .split(", ")
                .filter(|p| !p.starts_with("Click") && !p.starts_with("Wheel"))
                .filter(|p| {
                    !matches!(
                        *p,
                        "any other key"
                            | "any letter"
                            | "key line"
                            | "Help and key line"
                            | "action bar"
                    )
                })
                .flat_map(|p| p.split(' '))
            {
                if explore::name_of(key).is_none() {
                    failures.push(format!(
                        "the key row {} names {key}, which the explorer's alphabet lacks",
                        row.id
                    ));
                }
            }
        }
    }
    assert!(
        t.tree.len() > 40 && t.rows.len() > 100,
        "{} nodes, {} rows",
        t.tree.len(),
        t.rows.len()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The tab a node of the tree belongs to, by its place in the top row: the
/// tab whose node is the node's first part, or that part's parent where
/// the part is the tab's list in another focus, as `looks-resources` is
/// for `looks`. `None` for the nodes over every tab, `any.` and `tui`.
fn tab_of_node(tabs: &[vtium_config_tui::BoxTab], id: &str) -> Option<usize> {
    let root = reference::tab_of(id.split('.').next()?);
    tabs.iter().position(|t| t.node() == root)
}

/// The trait and the tree agree: a node whose `search` column names fields
/// belongs to a tab that is `Searchable`, and a `Searchable` tab's search
/// node names fields in the tree. A list box's search, the field `choice`,
/// is the `Choices` trait's, which every list box implements, so its
/// nodes are left out, as are the nodes over every tab.
///
/// References:
/// - ADR-1206 D9, "The trait and the interface tree agree": a test checks
///   both directions.
#[test]
fn the_searchable_tabs_and_the_tree_s_search_fields_agree() {
    let t = tables::tables();
    let tabs = sim::tabs(true);
    let mut failures = Vec::new();
    let list_box = |n: &tables::TreeNode| n.search == ["choice"];
    for node in t
        .tree
        .iter()
        .filter(|n| n.supported && !n.search.is_empty() && !list_box(n))
    {
        let Some(i) = tab_of_node(&tabs, &node.id) else {
            continue;
        };
        let Some(tab) = tabs.get(i) else { continue };
        if tab.searchable().is_none() {
            failures.push(format!(
                "the node {} names the search fields {:?}, and its tab {} is not Searchable",
                node.id,
                node.search,
                tab.name()
            ));
        }
    }
    for tab in &tabs {
        let Some(s) = tab.searchable() else { continue };
        let at = s.search_node();
        match t.node(at) {
            Some(n) if !n.search.is_empty() => {}
            _ => failures.push(format!(
                "the {} tab is Searchable on {at}, whose node names no search fields",
                tab.name()
            )),
        }
        if tab_of_node(&tabs, at)
            .and_then(|i| tabs.get(i))
            .map(|t| t.name())
            != Some(tab.name())
        {
            failures.push(format!(
                "the {} tab is Searchable on {at}, a node of another tab",
                tab.name()
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The `?` search opens on the item the tab highlights: after the arrows
/// move the highlight in each tab that offers the search, the screen
/// highlights the same item before `?` and after it, on both machines.
///
/// References:
/// - ADR-1206 D3: the search opens with the highlight on the item the
///   list highlights.
#[test]
fn the_search_opens_on_the_item_the_tab_highlights() {
    let mut failures = Vec::new();
    for machine in sim::Machine::BOTH {
        for keys in [
            &["Alt-N", "Down", "Down", "Right", "Down"][..],
            &["Alt-E", "Down", "Down"][..],
            &["Alt-L", "Down", "Down"][..],
            &["Alt-S", "Enter", "Down", "Down"][..],
            &["Alt-H", "Down", "Down"][..],
        ] {
            let mut sim = Sim::reach((Term::Vtium, machine, 100, 30), keys);
            let before = lit_row(&sim.draw());
            sim.press(explore::press_of("?"));
            let after = lit_row(&sim.draw());
            let node = sim.app.node();
            if node != "any.search" || before.is_none() || before != after {
                failures.push(format!(
                    "{} {keys:?} ?: on {node}, the highlighted row {before:?} became {after:?}",
                    machine.name()
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Hide and Show change the list while leaving the active font alone.
///
/// References:
/// - ADR-1403's key table, `h.view.fonts`: Hide moves the family to Hidden fonts.
#[test]
fn hidden_fonts_only_offer_show() {
    let mut sim = Sim::reach(
        (Term::Vtium, sim::Machine::Map, 100, 30),
        &[
            "Alt-N", "Down", "Down", "Right", "Down", "Down", "Enter", "u", "Enter", "Esc",
        ],
    );
    let press = |sim: &mut Sim, keys: &[&str]| {
        for key in keys {
            sim.press(explore::press_of(key));
            let _ = sim.draw();
        }
        sim.screen().join("\n")
    };
    assert_eq!(sim::group(&sim.draw()), "=DejaVu");
    let before = sim.app.shared().document().content().clone();
    let rows = press(&mut sim, &["h"]);
    assert!(
        rows.contains("▸ Hidden fonts (1)") && !rows.contains("DejaVu Sans Mono"),
        "{rows}"
    );
    assert_eq!(sim.app.shared().document().content(), &before);
    let shared = sim.app.shared();
    let used = shared
        .fonts
        .reads()
        .unwrap()
        .walk(shared.document(), &shared.found.fonts);
    assert!(
        used.fonts.iter().any(
            |font| font.state == vtium_config_core::fontuse::State::Active
                && font
                    .users
                    .iter()
                    .any(|user| user.look.as_deref() == Some("big"))
                && font
                    .path
                    .as_ref()
                    .is_some_and(|path| path.ends_with("DejaVuSansMono.ttf"))
        ),
        "{used:?}"
    );

    let rows = press(&mut sim, &["Alt-L", "Enter", "Down", "Down", "Enter"]);
    assert_eq!(sim.app.node(), "any.search.list", "{rows}");
    assert!(
        rows.contains("Cullet Mono") && !rows.contains("DejaVu Sans Mono"),
        "{rows}"
    );
    let rows = press(&mut sim, &["Ctrl-A"]);
    assert!(
        rows.contains("DejaVu Sans Mono") && !rows.contains("Terminus"),
        "{rows}"
    );
    let rows = press(&mut sim, &["Esc", "Enter"]);
    assert!(!rows.contains("DejaVu Sans Mono"), "{rows}");
    press(&mut sim, &["Esc", "Esc", "Alt-N"]);
    let rows = press(&mut sim, &["End", "Enter", "Down", "Space", "a"]);
    assert!(
        rows.contains("▾ Hidden fonts (1)")
            && rows.contains("     DejaVu Sans Mono")
            && rows.contains("[Enter] Show"),
        "{rows}"
    );
    assert!(
        rows.contains("[q] Quit") && !rows.contains("[Space]"),
        "{rows}"
    );
    let rows = press(&mut sim, &["Enter"]);
    assert!(
        !rows.contains(vtium_config_tab_fonts::words::HIDDEN),
        "{rows}"
    );
    assert!(
        rows.contains("   DejaVu Sans Mono") && rows.contains("[Space] Deactivate"),
        "{rows}"
    );
    assert_eq!(sim.app.shared().document().content(), &before);
}

/// A click in the viewer lands on what it hits: in the Effects and Looks
/// lists, a click on an item's name highlights that item, under a filter
/// the `?` search keeps too.
///
/// References:
/// - ADR-1403 D11, "The mouse": a click on a list's row picks it.
#[test]
fn a_click_in_the_viewer_lands_on_what_it_hits() {
    use vtium_config_tui::app::Event;
    use vtium_config_widgets::keys::{Button, Mouse};
    for (keys, name) in [
        (&["Alt-E"][..], "sepia"),
        (&["Alt-L"][..], "big"),
        (&["Alt-E", "?", "a", "Enter"][..], "sepia"),
    ] {
        let mut sim = Sim::reach((Term::Vtium, sim::Machine::Map, 100, 30), &[]);
        for k in keys {
            sim.press(explore::press_of(k));
            let _ = sim.draw();
        }
        let screen = sim.screen();
        let Some((row, col)) = screen
            .iter()
            .enumerate()
            .find_map(|(y, r)| r.find(&format!(" {name} ")).map(|x| (y, x + 1)))
        else {
            panic!("{name} is on the screen: {screen:#?}");
        };
        let click = Mouse {
            button: Button::Press(0),
            col,
            row,
        };
        let _ = sim.app.event(Event::Mouse(click));
        assert_eq!(
            lit_row(&sim.draw()).as_deref(),
            Some(name),
            "{keys:?}: a click on {name} at {col},{row}"
        );
    }
}

/// A pick in the Effects tab's list of groups, made while the `?` search
/// keeps a filter, shows another list: the shell closes its search row
/// then, so the row and the tab's list agree. A click reaches the list
/// under a kept filter as a key does.
///
/// References:
/// - ADR-1206 D3, "One search component": the navigation state holds the
///   search, and each tab keeps the indexes that match.
#[test]
fn a_pick_that_changes_the_list_closes_the_search_over_it() {
    use vtium_config_tui::app::Event;
    use vtium_config_widgets::keys::{Button, Mouse};
    let mut sim = Sim::reach((Term::Vtium, sim::Machine::Map, 100, 30), &[]);
    let press = |sim: &mut Sim, keys: &[&str]| {
        for k in keys {
            sim.press(explore::press_of(k));
            let _ = sim.draw();
        }
    };
    press(&mut sim, &["Alt-E", "?", "a", "Enter"]);
    assert_eq!(sim.app.node(), "any.filter");
    // a click on the filter line, Show:, highlights it
    let click = Mouse {
        button: Button::Press(0),
        col: 3,
        row: 2,
    };
    let _ = sim.app.event(Event::Mouse(click));
    let _ = sim.draw();
    press(&mut sim, &["Enter"]);
    let tab = |sim: &Sim| sim.app.tabs().get(sim.app.nav().tab()).map(|t| t.node());
    assert_eq!(tab(&sim), Some("effects.filter"), "{:#?}", sim.screen());
    press(&mut sim, &["Down", "Down", "Enter"]);
    let screen = sim.screen();
    assert!(sim.app.nav().search().is_none(), "{screen:#?}");
    assert_eq!(sim.app.node(), "effects");
    assert!(
        !screen.iter().any(|r| r.contains("^start")),
        "the search row closed: {screen:#?}"
    );
}

/// Below the minimum size, `u` puts back the font the console had when
/// vtium-config started, after a look was used and kept: in a vtium
/// console that draws the built-in font, Alt-L, `u` and Enter (Use anyway,
/// since the look's font set proof names JetBrains Mono, which the machine
/// lacks), then `k` in vtium's banner keeps the look, so the console draws
/// the look's font. The screen shrinks below 80×25 and `u` switches the
/// console back to the built-in font. A second `u` has nothing to put
/// back, and the screen says so.
///
/// References:
/// - ADR-1403's key table, `u.too-small`: puts back the font and size the
///   console had when vtium-config started or last saved.
/// - ADR-1201 D3: below the minimum size, `u` puts back the start font and
///   the start grid.
#[test]
fn u_below_the_minimum_puts_back_the_start_font_and_then_says_nothing_is_left() {
    let mut sim = Sim::reach(
        (Term::Vtium, sim::Machine::Map, 100, 30),
        &["Alt-L", "u", "Enter"],
    );
    sim.banner("k");
    assert!(!sim.app.trying(), "vtium reported the trial kept");
    assert_ne!(sim.console_font, sim::START_FONT, "the look's font is used");
    sim.press(explore::press_of("Shrink"));
    assert_eq!(sim.app.node(), "any.too-small");
    let did = sim.press(explore::press_of("u"));
    assert!(did.effects.iter().any(|e| e == "switch"), "{did:?}");
    assert_eq!(sim.console_font, sim::START_FONT, "{:#?}", sim.screen());
    sim.press(explore::press_of("u"));
    let screen = sim.screen().join("\n");
    assert!(
        screen.contains(vtium_config_tui::live::words::NOTHING_TO_PUT_BACK),
        "{screen}"
    );
}

/// The first word of the first row of the viewer that holds a letter in
/// reverse video, which is how a list highlights its item. The word names
/// the item, and leaves out a count of matches the search adds beside a
/// Help topic.
fn lit_row(buf: &ratatui_core::buffer::Buffer) -> Option<String> {
    use ratatui_core::style::Modifier;
    let a = buf.area;
    (a.y.saturating_add(1)..a.bottom().saturating_sub(1)).find_map(|y| {
        let cells: Vec<_> = (a.x..a.right()).filter_map(|x| buf.cell((x, y))).collect();
        let lit: String = cells
            .iter()
            .filter(|c| c.modifier.contains(Modifier::REVERSED))
            .map(|c| c.symbol())
            .collect();
        lit.chars()
            .any(char::is_alphanumeric)
            .then(|| lit.split_whitespace().next().unwrap_or_default().to_owned())
    })
}

/// Every item of the File and Actions menus is routed over every tab: it
/// has a row of the key table, or is greyed out with the reason it cannot
/// act there, the shell acts on that row or hands it to the tab, and no
/// item is greyed out as not built yet.
///
/// References:
/// - ADR-1206 D9: every File and Actions item reaches its action.
/// - ADR-1403 D11, "The menus": the items of File and Actions.
#[test]
fn every_file_and_actions_item_is_routed() {
    use vtium_config_tui::app::update::{Route, route};
    use vtium_config_tui::menus::words::NOT_BUILT;
    use vtium_config_tui::menus::{self, Context, Line, Submenu, Then};
    let sim = Sim::start(Term::Vtium, sim::Machine::Map, 100, 30);
    let shared = sim.app.shared();
    let mut failures = BTreeSet::new();
    for tab in sim.app.tabs() {
        let cx = Context { shared };
        let own = tab.own_font(shared).is_some();
        let lines: Vec<(&str, Line)> = [
            ("File", menus::file::lines(&cx)),
            ("File › Open", menus::submenu(Submenu::Open, &cx)),
            ("File › History", menus::submenu(Submenu::History, &cx)),
            (
                "Actions",
                menus::actions::lines(tab.menu_items(shared), Some(tab.node()), own),
            ),
        ]
        .into_iter()
        .flat_map(|(menu, lines)| lines.into_iter().map(move |l| (menu, l)))
        .collect();
        for (menu, line) in lines {
            let Some(choice) = line.choice() else {
                continue;
            };
            let label = &choice.item.label;
            if choice.item.greyed.as_deref() == Some(NOT_BUILT) {
                failures.insert(format!("{menu} › {label} is greyed out as {NOT_BUILT}"));
            }
            match &choice.then {
                Then::Nothing if choice.item.greyed.is_none() => {
                    failures.insert(format!("{menu} › {label} has no row of the key table"));
                }
                Then::Nothing => {}
                Then::Act(action) => {
                    if let Route::Unbuilt(what) = route(action.row) {
                        failures.insert(format!(
                            "{menu} › {label}'s row {} is routed to nothing yet ({what})",
                            action.row
                        ));
                    }
                }
                Then::Sub(_) => {}
            }
        }
    }
    let failures: Vec<String> = failures.into_iter().collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Esc out of a key's value typed from a filtered section goes back to the
/// section, as it does without a filter, and the walk's checks agree: the
/// Enter that opened the key's value acted on a line the search found, so
/// the filter closed. The 1-switch run found the first path, which the
/// 0-switch map reaches only without a filter.
///
/// References:
/// - ADR-1403 D11, its note of 2026-12-02: a kept filter waits while the
///   tab shows something over the list, and acts again once the list is
///   in front.
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 12: a
///   search's filter closes once the person acts on a line it found.
#[test]
fn esc_from_a_value_typed_from_a_kept_filter_goes_back_to_the_section() {
    let start = (Term::Vtium, sim::Machine::Map, 80, 25);
    for (path, after) in [
        (vec!["Tab", "Ctrl-F", "Enter", "Enter"], "settings.section"),
        (vec!["Tab", "Enter", "Enter"], "settings.section"),
    ] {
        let reached = Sim::reach(start, &path);
        assert_eq!(reached.app.node(), "settings.section.typing", "{path:?}");
        let before = checks::Before::of(&reached);
        let mut sim = Sim::reach(start, &path);
        let did = sim.press(explore::press_of("Esc"));
        let buf = sim.draw();
        let step = Step {
            from: state::of(&reached),
            key: "Esc",
            to: state::of_drawn(&sim, &buf),
            did,
            path: path.clone(),
            start,
        };
        assert_eq!(step.to.node, after, "{}", step.scenario());
        let found = checks::see(&step, &before, &sim, &sim::rows(&buf));
        assert!(found.is_empty(), "{}", found.join("\n"));
    }
}

/// The 1-switch run over questions, typing and leaving: from the state
/// after each transition into a question or into typing, every key; and
/// after every transition, the keys that leave, `q` and Ctrl-C. It runs at
/// the end of a card that changes the TUI, in a release build:
/// `cargo test --release -p vtium-config --test scenarios -- --ignored`.
#[test]
#[ignore = "the 1-switch run needs a release build; it runs at the end of a card"]
fn every_pair_of_keys_through_questions_typing_and_leaving_keeps_the_rules() {
    let mut failures = Vec::new();
    for term in Term::ALL {
        let map = explore::explore(term);
        let firsts: Vec<&Step> = map
            .steps
            .iter()
            .filter(|s| s.to.kind != StateKind::Left)
            .collect();
        let found = par::map(&firsts, |first| {
            let into = matches!(first.to.kind, StateKind::Question | StateKind::Typing);
            let path = first.keys();
            let before = checks::Before::of(&Sim::reach(first.start, &path));
            explore::ALPHABET
                .iter()
                .filter(|(name, _)| into || matches!(*name, "q" | "Ctrl-C"))
                .flat_map(|(name, press)| {
                    let mut sim = Sim::reach(first.start, &path);
                    let did = sim.press(*press);
                    let buf = sim.draw();
                    let step = Step {
                        from: first.to.clone(),
                        key: name,
                        to: state::of_drawn(&sim, &buf),
                        did,
                        path: path.clone(),
                        start: first.start,
                    };
                    checks::see(&step, &before, &sim, &sim::rows(&buf))
                })
                .collect::<Vec<_>>()
        });
        failures.extend(found.into_iter().flatten());
    }
    let failures = checks::expected(failures);
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
