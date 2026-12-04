//! The compiled tables: the generator that writes `src/contract/text.rs`
//! from ADR-1403's two tables, and the answers the `contract` module gives
//! from them.
//!
//! References:
//! - ADR-1206 D3: the tables are compiled into vtium-config-widgets, and
//!   the action bar reads its buttons and their keys from them.
//! - ADR-1403 D11, "The keys and nodes these add" and "How the tables
//!   carry this section": the rows and nodes the tables gain, the rows and
//!   nodes that go, and the tree's `search` column.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use vtium_config_widgets::contract;

const KEYS: &str = "docs/architecture/platform/ADR-1403-keys.tsv";
const TREE: &str = "docs/architecture/platform/ADR-1403-tree.tsv";
const TEXT: &str = "crates/vtium-config-widgets/src/contract/text.rs";

/// A row of a TSV, as its columns by name.
type Cells = BTreeMap<String, String>;

/// The workspace's root, two levels above this crate.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_file(path: &str) -> Result<String, String> {
    std::fs::read_to_string(root().join(path)).map_err(|e| format!("cannot read {path}: {e}"))
}

/// A TSV's rows, each as its columns by name.
fn parse(text: &str) -> Vec<Cells> {
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    lines
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            head.iter()
                .zip(l.split('\t').chain(std::iter::repeat("")))
                .map(|(h, v)| ((*h).to_owned(), v.to_owned()))
                .collect()
        })
        .collect()
}

fn col<'a>(cells: &'a Cells, name: &str) -> &'a str {
    cells.get(name).map_or("", String::as_str)
}

/// The two files the tables are made from.
struct Sources {
    keys: String,
    tree: String,
}

impl Sources {
    fn read() -> Result<Self, String> {
        Ok(Self {
            keys: read_file(KEYS)?,
            tree: read_file(TREE)?,
        })
    }
}

/// The tables, checked: unique ids, and every row a node names present.
struct Tables {
    rows: Vec<Cells>,
    nodes: Vec<Cells>,
}

impl Tables {
    fn of(s: &Sources) -> Result<Self, String> {
        let rows = parse(&s.keys);
        let nodes = parse(&s.tree);
        let mut ids = BTreeSet::new();
        for r in rows.iter().chain(&nodes) {
            if !ids.insert(col(r, "id")) {
                return Err(format!("two rows or nodes have the id {}", col(r, "id")));
            }
        }
        Ok(Self { rows, nodes })
    }

    /// The fields the node's `search` column names; none for `-`.
    fn search(node: &Cells) -> Vec<&str> {
        col(node, "search")
            .split(", ")
            .filter(|f| !f.is_empty() && *f != "-")
            .collect()
    }

    /// The index of each row a node's `keys` column names, in its order.
    fn indexes(&self, node: &Cells) -> Result<Vec<usize>, String> {
        col(node, "keys")
            .split(", ")
            .filter(|k| !k.is_empty() && *k != "-")
            .map(|k| {
                self.rows
                    .iter()
                    .position(|r| col(r, "id") == k)
                    .ok_or_else(|| {
                        format!(
                            "the node {} names the row {k}, which the key table lacks",
                            col(node, "id")
                        )
                    })
            })
            .collect()
    }
}

/// A Rust string literal of `s`.
fn lit(s: &str) -> String {
    format!("{s:?}")
}

/// The text of `src/contract/text.rs`.
fn text(t: &Tables) -> Result<String, String> {
    let mut out = String::from(
        "//! Generated from ADR-1403's interface tree and key table by the test\n\
         //! `the_compiled_tables_match_the_tsvs` in `tests/contract.rs`. Do not\n\
         //! edit it by hand.\n\n\
         use super::{Node, Row};\n\n\
         /// Every row of the key table, in the table's order.\n\
         #[rustfmt::skip]\n\
         pub(super) static ROWS: &[Row] = &[\n",
    );
    if t.rows.len() > usize::from(u16::MAX) {
        return Err(format!("{} rows do not fit a u16 index", t.rows.len()));
    }
    for r in &t.rows {
        let _ = writeln!(
            out,
            "    Row {{ id: {}, key: {}, bar_key: {}, state: {}, means: {}, label: {}, supported: {} }},",
            lit(col(r, "id")),
            lit(col(r, "key")),
            lit(&contract::bar_form(col(r, "key"))),
            lit(col(r, "state")),
            lit(col(r, "means")),
            lit(col(r, "label")),
            col(r, "status") == "supported",
        );
    }
    out.push_str(
        "];\n\n\
         /// Every node of the interface tree, in the tree's order.\n\
         #[rustfmt::skip]\n\
         pub(super) static NODES: &[Node] = &[\n",
    );
    for n in &t.nodes {
        let id = col(n, "id");
        let search: Vec<String> = Tables::search(n).into_iter().map(lit).collect();
        let rows: Vec<String> = t.indexes(n)?.iter().map(usize::to_string).collect();
        let _ = writeln!(
            out,
            "    Node {{ id: {}, parent: {}, what: {}, supported: {}, search: &[{}], rows: &[{}] }},",
            lit(id),
            lit(col(n, "parent")),
            lit(col(n, "node")),
            col(n, "status") == "supported",
            search.join(", "),
            rows.join(", "),
        );
    }
    out.push_str("];\n");
    Ok(out)
}

/// The generator: `text.rs` holds what the two tables give, and
/// `VTIUM_CONFIG_BLESS=1` writes it when it does not.
#[test]
fn the_compiled_tables_match_the_tsvs() -> Result<(), String> {
    let want = text(&Tables::of(&Sources::read()?)?)?;
    let have = read_file(TEXT).unwrap_or_default();
    if have == want {
        return Ok(());
    }
    if std::env::var_os("VTIUM_CONFIG_BLESS").is_some() {
        std::fs::write(root().join(TEXT), &want)
            .map_err(|e| format!("cannot write {TEXT}: {e}"))?;
        return Ok(());
    }
    Err(format!(
        "{TEXT} differs from what ADR-1403's tables give; rerun with VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-widgets --test contract to write it again"
    ))
}

/// A node that names a row the key table lacks is an error, so a row
/// taken out of the table cannot vanish from a node silently.
#[test]
fn a_node_naming_a_missing_row_is_refused() -> Result<(), String> {
    let s = Sources {
        keys: "id\tkey\tstate\tmeans\tstatus\tnote\tdecided\tissue\tlabel\tpage\n\
               q.x\tq\tview\tQuits.\tsupported\t\t\t\tQuit\t\n"
            .to_owned(),
        tree: "id\tparent\tnode\treach\tleave\tkeys\tstatus\tissue\tnow\tsearch\n\
               x\t-\ta node\t-\t-\tq.x, gone.x\tsupported\t\t\t-\n"
            .to_owned(),
    };
    let t = Tables::of(&s)?;
    assert!(text(&t).is_err_and(|e| e.contains("gone.x")));
    Ok(())
}

/// The generator keeps the tables' order, writes a node's rows in the
/// order of its `keys` column, writes a chord in the bar's form, and reads
/// the fields of the tree's `search` column, where `-` names none.
#[test]
fn the_generator_writes_each_node_s_rows_in_order_and_its_search_column() -> Result<(), String> {
    let head = "id\tkey\tstate\tmeans\tstatus\tnote\tdecided\tissue\tlabel\tpage\n";
    let s = Sources {
        keys: format!(
            "{head}a.x\ta\tview\tA.\tsupported\t\t\t\tA\t\nc.x\tCtrl-c\tview\tC.\tsupported\t\t\t\tC\t\n"
        ),
        tree: "id\tparent\tnode\treach\tleave\tkeys\tstatus\tissue\tnow\tsearch\n\
               x\t-\tx\t-\t-\tc.x, a.x\tsupported\t\t\tname, file\n\
               y\t-\ty\t-\t-\ta.x\tsupported\t\t\t-\n"
            .to_owned(),
    };
    let t = Tables::of(&s)?;
    let out = text(&t)?;
    assert!(out.contains(r#"bar_key: "Ctrl+C""#), "{out}");
    assert!(
        out.contains(r#"id: "x", parent: "-", what: "x", supported: true, search: &["name", "file"], rows: &[1, 0]"#),
        "{out}"
    );
    assert!(out.contains(r#"search: &[], rows: &[0]"#), "{out}");
    Ok(())
}

// What the compiled tables answer. These read the committed `text.rs`
// through the crate, so they check what the TUI compiles in.

/// The rows and nodes that ADR-1403 D11 takes out of the tables.
const GONE_ROWS: [&str; 28] = [
    "s.view",
    "s.view.fonts",
    "i.view",
    "action.layer",
    "y.question.quit",
    "n.question.quit",
    "q.layer.file-view",
    "q.layer.restore",
    "s.layer.file-view",
    "i.layer.file-view",
    "j.layer.file-view",
    "k.layer.file-view",
    "down.layer.file-view",
    "up.layer.file-view",
    "h.layer.file-view",
    "l.layer.file-view",
    "left.layer.file-view",
    "right.layer.file-view",
    "g.layer.file-view",
    "shift-g.layer.file-view",
    "home.layer.file-view",
    "end.layer.file-view",
    "ctrl-d.layer.file-view",
    "ctrl-u.layer.file-view",
    "pgdn.layer.file-view",
    "pgup.layer.file-view",
    "enter.layer.restore",
    "key-line.layer.file-view",
];
// The quit question of D7, with its y and n, is gone; the question before
// quitting with changes not saved comes back as any.question.quit, with
// [s] and [q] (ADR-1403 D11, its note of 2026-11-29).
const GONE_NODES: [&str; 2] = ["flow.file", "flow.restore"];

/// The rows and nodes D11 takes out are not in the tables, no node names
/// a row that went, and no row is about the file view or Restore's list.
#[test]
fn the_rows_and_nodes_that_go_are_absent() {
    for id in GONE_ROWS {
        assert!(contract::row(id).is_none(), "the row {id} is still there");
    }
    for id in GONE_NODES {
        assert!(contract::node(id).is_none(), "the node {id} is still there");
        assert!(
            !contract::nodes().iter().any(|n| n.parent == id),
            "a node's parent is {id}"
        );
    }
    for n in contract::nodes() {
        for r in n.rows() {
            assert!(!GONE_ROWS.contains(&r.id), "{} names {}", n.id, r.id);
            assert!(
                !matches!(r.state, "layer:file-view" | "layer:restore"),
                "{} names {} in the state {}",
                n.id,
                r.id,
                r.state
            );
        }
    }
}

/// The labelled rows of the nodes D11 adds and rewrites, in their order of
/// priority, as the approved mock-ups draw the bars.
#[test]
fn each_d11_node_gives_its_labelled_rows_in_order() {
    let labels =
        |id: &str| -> Vec<&str> { contract::buttons(id).iter().map(|r| r.label).collect() };
    let keys =
        |id: &str| -> Vec<&str> { contract::buttons(id).iter().map(|r| r.bar_key).collect() };
    let fonts = labels("fonts");
    assert_eq!(
        fonts.get(..7),
        Some(
            &[
                "activate",
                "Activate needed fonts",
                "Search",
                "open",
                "Save",
                "Undo",
                "Quit"
            ][..]
        ),
        "{fonts:?}"
    );
    assert_eq!(
        keys("fonts").get(..7),
        Some(&["Space", "A", "Ctrl+F", "Enter", "Ctrl+S", "Ctrl+Z", "q"][..])
    );
    // e, c and F2 act on a font set, after r (ADR-1403 D11, its note of
    // 2026-11-29), and the bar leaves them out on a look
    assert_eq!(
        keys("looks").get(..12),
        Some(
            &[
                "Enter", "n", "r", "e", "c", "F2", "Ctrl+F", "u", "p", "w", "Ctrl+S", "Ctrl+Z"
            ][..]
        )
    );
    assert_eq!(
        keys("flow").get(..6),
        Some(&["Space", "Enter", "a", "e", "Esc", "Ctrl+S"][..])
    );
    assert_eq!(keys("any.problems").get(..3), Some(&["f", "F1", "Esc"][..]));
    assert_eq!(
        labels("any.menu.file.manage").get(..4),
        Some(&["Open", "Rename…", "Delete…", "Close"][..])
    );
    assert_eq!(
        keys("any.menu.file.manage").get(..4),
        Some(&["Enter", "F2", "Del", "Esc"][..])
    );
    // in the search row q is typed, so Ctrl+C is the bar's Quit, and
    // Ctrl+F widens the search to Find
    assert_eq!(labels("any.search"), ["Keep", "Clear", "Find", "Quit"]);
    assert_eq!(keys("any.search"), ["Enter", "Esc", "Ctrl+F", "Ctrl+C"]);
    // in a list box's search, Enter picks and Esc keeps the list box open
    assert_eq!(labels("any.search.list"), ["pick", "Close", "Find", "Quit"]);
    assert_eq!(
        keys("any.search.list"),
        ["Enter", "Esc", "Ctrl+F", "Ctrl+C"]
    );
    assert_eq!(keys("any.save").get(..3), Some(&["Ctrl+S", "w", "Esc"][..]));
    assert_eq!(
        keys("any.history.version").get(..3),
        Some(&["v", "a", "Esc"][..])
    );
    for tab in [
        "fonts",
        "effects",
        "looks",
        "looks-resources",
        "settings",
        "help",
        "flow",
    ] {
        let k = keys(tab);
        for want in ["Ctrl+S", "Ctrl+Z", "Ctrl+Y", "Ctrl+F", "F10", "q", "."] {
            assert!(k.contains(&want), "{tab} has no {want}: {k:?}");
        }
        // F1 does nothing on the Help tab, whose topics are in view
        assert_eq!(k.contains(&"F1"), tab != "help", "{tab}: {k:?}");
        for off in ["Alt+F", "Alt+N", "Tab", "1", "Up"] {
            assert!(!k.contains(&off), "{tab}'s bar has {off}");
        }
    }
    // the labelled rows include the moves, which the bar leaves out
    assert!(
        contract::labelled("help")
            .iter()
            .any(|r| r.id == "up.view.help")
    );
    assert!(
        !contract::buttons("help")
            .iter()
            .any(|r| r.id == "up.view.help")
    );
}

/// The key column's forms become the bar's: a chord with a plus, a capital
/// after the modifier, `Delete` as `Del`, and the first of several keys.
#[test]
fn each_row_gives_its_key_in_the_bar_s_form() -> Result<(), String> {
    for (id, key, bar) in [
        ("ctrl-s.view", "Ctrl-S", "Ctrl+S"),
        ("alt-f.view", "Alt-F", "Alt+F"),
        ("delete.layer.manage", "Delete", "Del"),
        ("ctrl-s.layer.save", "Ctrl-S, Enter", "Ctrl+S"),
        (
            "alt-tab.view",
            "Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H",
            "Alt+N",
        ),
        ("v.layer.history-version", "v, Click on View changes", "v"),
        ("shift-a.view.fonts", "A", "A"),
    ] {
        let r = contract::row(id).ok_or(format!("no row {id}"))?;
        assert_eq!((r.key, r.bar_key), (key, bar), "{id}");
        assert_eq!(r.action(), id);
    }
    Ok(())
}

/// The `search` column names fields on the nodes D11's table names, and
/// `-` everywhere else.
#[test]
fn the_search_fields_are_the_d11_table_s_and_none_elsewhere() {
    let want: BTreeMap<&str, &[&str]> = [
        ("fonts", &["family", "file"][..]),
        ("effects", &["name"][..]),
        ("looks", &["name"][..]),
        ("looks-resources", &["name"][..]),
        ("settings", &["key", "description"][..]),
        ("settings.section", &["key", "description"][..]),
        ("help", &["topic"][..]),
        ("flow.card.list", &["choice"][..]),
        ("looks.look.list", &["choice"][..]),
        ("settings.section.list", &["choice"][..]),
        ("looks.new-frit.list", &["choice"][..]),
        ("looks.scheme-edit.list", &["choice"][..]),
        ("fonts.add-to-set", &["choice"][..]),
    ]
    .into_iter()
    .collect();
    for n in contract::nodes() {
        let fields = want.get(n.id).copied().unwrap_or(&[]);
        assert_eq!(n.search, fields, "{}", n.id);
        assert_eq!(contract::search(n.id), fields, "{}", n.id);
    }
    assert!(contract::search("flow").is_empty());
    assert!(contract::search("no such node").is_empty());
}

/// The keys a string on screen names for pressing, written bare: every
/// word of `text` that is a key's name and stands outside brackets.
fn bare_keys(text: &str) -> Vec<String> {
    const NAMED: [&str; 17] = [
        "Esc",
        "Enter",
        "Tab",
        "Shift-Tab",
        "Space",
        "Backspace",
        "Delete",
        "Del",
        "Up",
        "Down",
        "Left",
        "Right",
        "Home",
        "End",
        "PgUp",
        "PgDn",
        "F10",
    ];
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut word = String::new();
    let mut before = String::new();
    let check = |word: &str, before: &str, out: &mut Vec<String>| {
        let chord = ["Ctrl-", "Ctrl+", "Alt-", "Alt+"]
            .iter()
            .any(|m| word.strip_prefix(m).is_some_and(|k| k.chars().count() == 1));
        // a lowercase letter alone is a key, as `s` or `q`, except the
        // article and a letter typed as text
        let letter = word.chars().count() == 1
            && word.chars().all(|c| c.is_ascii_lowercase())
            && word != "a"
            && !before.ends_with("letter ");
        if NAMED.contains(&word) || word == "F1" || chord || letter {
            out.push(word.to_owned());
        }
    };
    for c in text.chars() {
        let part = c.is_alphanumeric() || matches!(c, '-' | '+' | '\'' | '’');
        if part {
            word.push(c);
            continue;
        }
        // a word before an ellipsis names a menu item or a button, as
        // Delete… does
        if depth == 0 && !word.is_empty() && c != '…' {
            check(word.trim_end_matches('-'), &before, &mut out);
        }
        before.push_str(&word);
        before.push(c);
        word.clear();
        match c {
            '[' | '(' | '`' if c != '`' || depth == 0 => depth += 1,
            ']' | ')' => depth = depth.saturating_sub(1),
            '`' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    if depth == 0 && !word.is_empty() {
        check(&word, &before, &mut out);
    }
    out
}

/// A key that a row's meaning or a node's text names for pressing is in
/// brackets, in the action bar's form, since the Help tab and F1's help
/// show both on screen.
///
/// References:
/// - crates/AGENTS.md, "Strings on screen", rule 8: keys in brackets.
#[test]
fn a_key_that_the_tables_name_on_screen_is_in_brackets() {
    assert_eq!(
        bare_keys("Esc goes back, and [Ctrl+Z] then s saves (F1) the letter q."),
        ["Esc", "s"]
    );
    assert_eq!(bare_keys("as Ctrl-Z does, and A font"), ["Ctrl-Z"]);
    let mut failures = Vec::new();
    for r in contract::rows() {
        let bare = bare_keys(r.means);
        if !bare.is_empty() {
            failures.push(format!("the row {} names {bare:?}: {}", r.id, r.means));
        }
    }
    for n in contract::nodes() {
        let bare = bare_keys(n.what);
        if !bare.is_empty() {
            failures.push(format!("the node {} names {bare:?}: {}", n.id, n.what));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The rows the tab cards and the walk found missing: a click on a Help
/// topic and on a section's key, and File › New…'s sheet, whose node
/// names a row for each of its keys.
#[test]
fn the_clicks_and_the_new_sheet_the_cards_found_missing_have_rows() -> Result<(), String> {
    let node = |id: &str| contract::node(id).ok_or(format!("no node {id}"));
    assert!(node("help")?.rows().any(|r| r.id == "click-row.view"));
    assert!(
        node("settings.section")?.rows().any(|r| r.supported
            && r.key.starts_with("Click")
            && r.state == "layer:settings-section")
    );
    let new = node("any.new")?;
    assert_eq!(new.parent, "any");
    assert!(new.supported);
    let keys: Vec<&str> = new.rows().filter(|r| r.supported).map(|r| r.key).collect();
    assert_eq!(
        keys,
        [
            "Enter",
            "Up, Down",
            "Esc",
            "any letter",
            "Backspace",
            "Ctrl-Z",
            "Ctrl-Y",
            "Ctrl-C",
            "any other key"
        ]
    );
    let bar: Vec<&str> = contract::buttons("any.new")
        .iter()
        .map(|r| r.bar_key)
        .collect();
    assert_eq!(bar, ["Enter", "Esc", "Ctrl+C"]);
    Ok(())
}

/// ADR-1201's views table gives the tabs in the top row's order with their
/// Alt letters, as the key table's digits and Alt letters reach them.
///
/// References:
/// - ADR-1403 D11, "Alt letters": each tab's letter.
/// - ADR-1201 D3: the views table and its order.
#[test]
fn the_views_table_follows_the_tab_bar() -> Result<(), String> {
    let mut tabs: Vec<Cells> = parse(&read_file("docs/architecture/font/ADR-1201-views.tsv")?)
        .into_iter()
        .filter(|v| col(v, "order") != "-")
        .collect();
    let views: Vec<&str> = tabs.iter().map(|v| col(v, "view")).collect();
    assert_eq!(
        views,
        ["Fonts", "Effects", "Looks", "Flow", "Settings", "Help"]
    );
    tabs.sort_by_key(|v| col(v, "order").parse::<usize>().unwrap_or(usize::MAX));
    let letters = contract::row("alt-tab.view").ok_or("no row alt-tab.view")?;
    let alt: Vec<String> = letters.key.split(", ").map(contract::bar_form).collect();
    assert_eq!(tabs.len(), alt.len());
    for (i, (tab, alt)) in tabs.iter().zip(&alt).enumerate() {
        let digit = format!("{}.view", i + 1);
        let row = contract::row(&digit).ok_or(format!("no row {digit}"))?;
        let view = col(tab, "view");
        assert_eq!(row.means, format!("Goes straight to the {view} tab."));
        assert_eq!(col(tab, "letter"), alt, "{view}");
    }
    Ok(())
}

// Try live is gone: no screen of a tab answers `t` or `k`, and the Actions
// menu's letters no longer hold `t`. Use, on `u`, acts on the Looks tab's
// list and on a look's card, and its countdown keeps a look on Enter.
//
// References:
// - ADR-1201 D4, its note of 2026-11-29: Use in place of Try live, and the Fonts and Effects tabs' previews alone.
#[test]
fn no_tab_answers_t_or_k_and_u_uses_a_look() {
    let letters = |key: &str| -> Vec<String> {
        key.split([',', ' '])
            .filter(|k| !k.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let tabs = [
        "fonts",
        "effects",
        "looks",
        "looks-resources",
        "flow",
        "settings",
        "help",
    ];
    for node in contract::nodes() {
        // the tabs' screens, Use's countdown and the Actions menu; a value
        // being typed takes every letter, and Show changes' k scrolls
        let tab = node.id.split('.').next().is_some_and(|t| tabs.contains(&t));
        let shell = matches!(node.id, "any.use" | "any.menu.actions");
        if !(tab || shell) || node.id.contains("typing") {
            continue;
        }
        for row in node.rows().filter(|r| r.supported) {
            // the menus' letters, which hold no t for Try live any more,
            // are checked on the Actions menu alone
            if row.id.starts_with("letters.layer.menu.") && row.id != "letters.layer.menu.actions" {
                continue;
            }
            let keys = letters(row.key);
            assert!(
                !keys.iter().any(|k| k == "t" || k == "k"),
                "{} answers {} on {}",
                row.id,
                row.key,
                node.id
            );
        }
    }
    for (node, row) in [("looks", "u.view.looks"), ("looks.look", "u.layer.look")] {
        let n = contract::node(node).expect("the node");
        assert!(n.rows().any(|r| r.id == row), "{node} offers {row}");
    }
    let enter = contract::row("enter.use").expect("Use's Enter");
    assert_eq!((enter.key, enter.state), ("Enter", "use"));
}
