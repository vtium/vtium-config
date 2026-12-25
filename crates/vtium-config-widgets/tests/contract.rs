//! The compiled tables: the generator that writes `src/contract/text.rs`
//! from ADR-1403's two tables and ADR-1407's command tree and options, and
//! the answers the `contract` module gives from them.
//!
//! References:
//! - ADR-1206 D3: the tables are compiled into vtium-config-widgets, and
//!   the action bar reads its buttons and their keys from them.
//! - ADR-1403 D11, "The keys and nodes these add" and "How the tables
//!   carry this section": the rows and nodes the tables gain, the rows and
//!   nodes that go, and the tree's `search` column.
//! - ADR-1407 D1: the command tree, its options, and the checks of the
//!   tree.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use vtium_config_widgets::contract;

const KEYS: &str = "docs/architecture/platform/ADR-1403-keys.tsv";
const TREE: &str = "docs/architecture/platform/ADR-1403-tree.tsv";
const COMMANDS: &str = "docs/architecture/platform/ADR-1407-commands.tsv";
const OPTIONS: &str = "docs/architecture/platform/ADR-1407-options.tsv";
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

/// An ADR-1407 table's rows, each as its columns by name: the header must
/// be `columns`, each row must have a cell for each column, and no cell has
/// a space at either end. A short row, a long one and a stray tab are
/// refused, and not padded, cut or shifted.
fn table(text: &str, name: &str, columns: &[&str]) -> Result<Vec<Cells>, String> {
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    if head != columns {
        return Err(format!(
            "the columns of the {name} are {head:?}, and ADR-1407 sets {columns:?}"
        ));
    }
    let mut rows = Vec::new();
    for (i, line) in lines.enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let cells: Vec<&str> = line.split('\t').collect();
        if cells.len() != head.len() {
            return Err(format!(
                "row {} of the {name} has {} cells, and the header has {}",
                i + 1,
                cells.len(),
                head.len()
            ));
        }
        if let Some(c) = cells.iter().find(|c| c.trim() != **c) {
            return Err(format!(
                "row {} of the {name} has the cell {c:?}, which has a space at its start or end",
                i + 1
            ));
        }
        rows.push(
            head.iter()
                .zip(cells)
                .map(|(h, v)| ((*h).to_owned(), v.to_owned()))
                .collect(),
        );
    }
    Ok(rows)
}

fn col<'a>(cells: &'a Cells, name: &str) -> &'a str {
    cells.get(name).map_or("", String::as_str)
}

/// The files the tables are made from.
struct Sources {
    keys: String,
    tree: String,
    commands: String,
    options: String,
}

impl Sources {
    fn read() -> Result<Self, String> {
        Ok(Self {
            keys: read_file(KEYS)?,
            tree: read_file(TREE)?,
            commands: read_file(COMMANDS)?,
            options: read_file(OPTIONS)?,
        })
    }
}

/// The tables, checked: unique ids, and every row a node names present;
/// in the command tree, each node after its parent, its word the last of
/// its id, no two children of one node with one word, and every option on
/// a node the tree has.
struct Tables {
    rows: Vec<Cells>,
    nodes: Vec<Cells>,
    commands: Vec<Cells>,
    options: Vec<Cells>,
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
        let commands = table(
            &s.commands,
            "command tree",
            &[
                "id",
                "parent",
                "word",
                "group",
                "summary",
                "detail",
                "example",
                "args",
                "arg-means",
                "see",
            ],
        )?;
        let options = table(
            &s.options,
            "options",
            &["node", "option", "value", "kind", "form", "means"],
        )?;
        Self::check_commands(&commands, &options)?;
        Ok(Self {
            rows,
            nodes,
            commands,
            options,
        })
    }

    fn check_commands(commands: &[Cells], options: &[Cells]) -> Result<(), String> {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for (i, c) in commands.iter().enumerate() {
            let (id, parent, word) = (col(c, "id"), col(c, "parent"), col(c, "word"));
            if (i == 0) != (parent == "-") {
                return Err(format!(
                    "the command tree's root must come first, and only it has no parent: {id}"
                ));
            }
            if parent != "-" && !seen.contains(parent) {
                return Err(format!(
                    "the command {id} comes before its parent {parent}, or its parent is missing"
                ));
            }
            if word.starts_with('-') {
                return Err(format!(
                    "the word {word:?} of the command {id} starts with a dash, and would read as an option"
                ));
            }
            if word.contains(char::is_whitespace) {
                return Err(format!(
                    "the word {word:?} of the command {id} holds a space, and would read as two words"
                ));
            }
            if word.is_empty()
                || word.contains('.')
                || (parent != "-" && id != format!("{}{word}", dotted(parent, commands)))
            {
                return Err(format!(
                    "the command {id} is not its parent's id and its word {word:?}"
                ));
            }
            // each id is its parent's and its word, so two children of
            // one node with one word have one id
            if !seen.insert(id) {
                return Err(format!(
                    "two commands have the id {id}: two children of {parent} have the word {word}"
                ));
            }
            args(c)?;
        }
        for c in commands {
            for to in see(c) {
                if to == col(c, "id") || !seen.contains(to) {
                    return Err(format!(
                        "the command {} sees also {to}, which is itself or a command the tree lacks",
                        col(c, "id")
                    ));
                }
            }
        }
        for o in options {
            let (node, name) = (col(o, "node"), col(o, "option"));
            if !seen.contains(node) {
                return Err(format!(
                    "the option {name} names the command {node}, which the tree lacks"
                ));
            }
            match col(o, "form") {
                "-" | "own" => {}
                with => {
                    let picks = options.iter().any(|p| {
                        col(p, "node") == node
                            && col(p, "option") == with
                            && col(p, "form") == "own"
                    });
                    if !picks {
                        return Err(format!(
                            "the option {name} of {node} goes with the form of {with:?}, which is no option of {node} that picks a form of its own"
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    /// The fields the node's `search` column names; none for `-`.
    fn search(node: &Cells) -> Vec<&str> {
        col(node, "search")
            .split(", ")
            .filter(|f| !f.is_empty() && *f != "-")
            .collect()
    }

    /// The commands a row of the key table names in its `command` column,
    /// separated by `, `; none for `-`. Each must be a command that runs,
    /// a node of the command tree with no commands of its own, named once,
    /// and the row must have a label, which the command's card shows as
    /// the key's name.
    fn linked<'a>(&self, row: &'a Cells) -> Result<Vec<&'a str>, String> {
        let id = col(row, "id");
        let named: Vec<&str> = col(row, "command")
            .split(", ")
            .filter(|c| !c.is_empty() && *c != "-")
            .collect();
        if named.is_empty() {
            return Ok(named);
        }
        let label = col(row, "label");
        if col(row, "status") != "supported" || label.is_empty() || label == "-" {
            return Err(format!(
                "the row {id} names a command and has no label, which the command's card shows as the key's name"
            ));
        }
        for (i, c) in named.iter().enumerate() {
            if named[..i].contains(c) {
                return Err(format!("the row {id} names the command {c} twice"));
            }
            if !self.commands.iter().any(|n| col(n, "id") == *c) {
                return Err(format!(
                    "the row {id} names the command {c}, which the command tree lacks"
                ));
            }
            if self.commands.iter().any(|n| col(n, "parent") == *c) {
                return Err(format!(
                    "the row {id} names the command {c}, which has commands of its own; a row names the command that runs"
                ));
            }
        }
        Ok(named)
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

/// The prefix a child's id has under `parent`: the parent's id and a dot,
/// or nothing under the root.
fn dotted(parent: &str, commands: &[Cells]) -> String {
    let root = commands.first().map_or("", |r| col(r, "id"));
    if parent == root {
        String::new()
    } else {
        format!("{parent}.")
    }
}

/// The ids of the commands a command's `see` column names, separated by
/// `, `; none for `-`.
fn see(c: &Cells) -> Vec<&str> {
    col(c, "see")
        .split(", ")
        .filter(|s| !s.is_empty() && *s != "-")
        .collect()
}

/// An argument of a command: its placeholder, its kind, whether it may be
/// left out, whether it may come more than once, and what it is.
type Arg = (String, String, bool, bool, String);

/// A command's arguments, from its `args` column: each `NAME:kind`,
/// separated by `, `, with `[NAME]` for one that may be left out and
/// `NAME...` for one that may come more than once; `-` for none. What
/// each argument is comes from the `arg-means` column, one text for each
/// argument in the same order, separated by ` | `, and `-` where the
/// command takes none; the two must have as many entries.
fn args(c: &Cells) -> Result<Vec<Arg>, String> {
    let means: Vec<&str> = col(c, "arg-means")
        .split(" | ")
        .filter(|m| !m.is_empty() && *m != "-")
        .collect();
    let parsed: Vec<(String, String, bool, bool)> = col(c, "args")
        .split(", ")
        .filter(|a| !a.is_empty() && *a != "-")
        .map(|a| {
            let (name, kind) = a
                .rsplit_once(':')
                .ok_or_else(|| format!("the command {} has the argument {a:?}", col(c, "id")))?;
            let (name, optional) = match name.strip_prefix('[').and_then(|n| n.strip_suffix(']')) {
                Some(inner) => (inner, true),
                None => (name, false),
            };
            let (name, repeats) = match name.strip_suffix("...") {
                Some(inner) => (inner, true),
                None => (name, false),
            };
            Ok((name.to_owned(), kind.to_owned(), optional, repeats))
        })
        .collect::<Result<_, String>>()?;
    if means.len() != parsed.len() {
        return Err(format!(
            "the command {} has {} arguments and {} texts for them in arg-means",
            col(c, "id"),
            parsed.len(),
            means.len()
        ));
    }
    Ok(parsed
        .into_iter()
        .zip(means)
        .map(|((name, kind, optional, repeats), m)| (name, kind, optional, repeats, m.to_owned()))
        .collect())
}

/// A Rust string literal of `s`.
fn lit(s: &str) -> String {
    format!("{s:?}")
}

/// The text of `src/contract/text.rs`.
fn text(t: &Tables) -> Result<String, String> {
    let mut out = String::from(
        "//! Generated from ADR-1403's interface tree and key table and ADR-1407's\n\
         //! command tree and options by the test\n\
         //! `the_compiled_tables_match_the_tsvs` in `tests/contract.rs`. Do not\n\
         //! edit it by hand.\n\n\
         use super::{CommandArg, CommandNode, CommandOption, Node, Row};\n\n\
         /// Every row of the key table, in the table's order.\n\
         #[rustfmt::skip]\n\
         pub(super) static ROWS: &[Row] = &[\n",
    );
    if t.rows.len() > usize::from(u16::MAX) {
        return Err(format!("{} rows do not fit a u16 index", t.rows.len()));
    }
    for r in &t.rows {
        let commands: Vec<String> = t.linked(r)?.into_iter().map(lit).collect();
        let _ = writeln!(
            out,
            "    Row {{ id: {}, key: {}, bar_key: {}, state: {}, means: {}, label: {}, supported: {}, commands: &[{}] }},",
            lit(col(r, "id")),
            lit(col(r, "key")),
            lit(&contract::bar_form(col(r, "key"))),
            lit(col(r, "state")),
            lit(col(r, "means")),
            lit(col(r, "label")),
            col(r, "status") == "supported",
            commands.join(", "),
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
    commands(t, &mut out)?;
    Ok(out)
}

/// The command tree's part of `text.rs`: every node, the root first, each
/// with its arguments, its options and its children.
fn commands(t: &Tables, out: &mut String) -> Result<(), String> {
    out.push_str(
        "\n/// Every node of the command tree, the root first, each before its children.\n\
         #[rustfmt::skip]\n\
         pub(super) static COMMANDS: &[CommandNode] = &[\n",
    );
    if t.commands.len() > usize::from(u16::MAX) {
        return Err(format!(
            "{} commands do not fit a u16 index",
            t.commands.len()
        ));
    }
    for c in &t.commands {
        let id = col(c, "id");
        let args: Vec<String> = args(c)?
            .iter()
            .map(|(name, kind, optional, repeats, means)| {
                format!(
                    "CommandArg {{ name: {}, kind: {}, optional: {optional}, repeats: {repeats}, means: {} }}",
                    lit(name),
                    lit(kind),
                    lit(means)
                )
            })
            .collect();
        let options: Vec<String> = t
            .options
            .iter()
            .filter(|o| col(o, "node") == id)
            .map(|o| {
                format!(
                    "CommandOption {{ name: {}, value: {}, kind: {}, form: {}, means: {} }}",
                    lit(col(o, "option")),
                    lit(col(o, "value")),
                    lit(col(o, "kind")),
                    lit(col(o, "form")),
                    lit(col(o, "means")),
                )
            })
            .collect();
        let children: Vec<String> = t
            .commands
            .iter()
            .enumerate()
            .filter(|(_, k)| col(k, "parent") == id)
            .map(|(i, _)| i.to_string())
            .collect();
        let see: Vec<String> = see(c).into_iter().map(lit).collect();
        let _ = writeln!(
            out,
            "    CommandNode {{ id: {}, parent: {}, word: {}, group: {}, summary: {}, detail: {}, example: {}, args: &[{}], options: &[{}], see: &[{}], children: &[{}] }},",
            lit(id),
            lit(col(c, "parent")),
            lit(col(c, "word")),
            lit(col(c, "group")),
            lit(col(c, "summary")),
            lit(col(c, "detail")),
            lit(col(c, "example")),
            args.join(", "),
            options.join(", "),
            see.join(", "),
            children.join(", "),
        );
    }
    out.push_str("];\n");
    Ok(())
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
        "{TEXT} differs from what the contract's tables give; rerun with VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-widgets --test contract to write it again"
    ))
}

/// The command table's columns, and a tree of the root alone.
const COMMANDS_HEAD: &str =
    "id\tparent\tword\tgroup\tsummary\tdetail\texample\targs\targ-means\tsee\n";
const ROOT_ONLY: &str = "id\tparent\tword\tgroup\tsummary\tdetail\texample\targs\targ-means\tsee\n\
                         vtium-config\t-\tvtium-config\t-\tSets up.\t\t\t-\t-\t-\n";
/// The options table's columns.
const OPTIONS_HEAD: &str = "node\toption\tvalue\tkind\tform\tmeans\n";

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
        commands: ROOT_ONLY.to_owned(),
        options: OPTIONS_HEAD.to_owned(),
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
        commands: ROOT_ONLY.to_owned(),
        options: OPTIONS_HEAD.to_owned(),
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
        keys("looks").get(..13),
        Some(
            &[
                "Enter", "n", "r", "e", "c", "F2", "Ctrl+F", "u", "p", "s", "w", "Ctrl+S", "Ctrl+Z"
            ][..]
        )
    );
    assert_eq!(
        keys("flow").get(..6),
        Some(&["Space", "Enter", "a", "e", "Esc", "Ctrl+S"][..])
    );
    // each problem's line names its own [f], so the bar has no button for it
    assert_eq!(keys("any.problems").get(..3), Some(&["F1", "Esc", "q"][..]));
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
            "any other key",
            "Ctrl-S"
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
        assert_eq!(row.means, format!("Opens the {view} tab."));
        assert_eq!(col(tab, "letter"), alt, "{view}");
    }
    Ok(())
}

// Try live is gone: no screen of a tab answers `t` or `k`, and the Actions
// menu's letters no longer hold `t`. Use, on `u`, acts on the Looks tab's
// list and on a look's card, and vtium's banner, not an Enter of
// vtium-config's, keeps the look.
//
// References:
// - ADR-1201 D4, its note of 2026-11-29: Use in place of Try live, and the Fonts and Effects tabs' previews alone.
// - The UI spec's rules on every screen, rule 4 (docs/design-notes/vtium-config/ui-spec/every-screen.md): vtium's banner confirms Use, and vtium-config asks nothing of its own.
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
        // the tabs' screens, Use's wait and the Actions menu; a value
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
    // vtium's banner keeps a used look, so Use's wait has no Enter of its
    // own that keeps it
    assert!(contract::row("enter.use").is_none(), "Use's Enter");
}

/// The command tree's table is refused where two children of one node
/// share a word, where a node comes before its parent, where an option
/// names a command the tree lacks, where a node's arguments and their
/// texts differ in number, where a node sees also itself or a node the
/// tree lacks, and where an option goes with a form no option picks.
#[test]
fn the_generator_refuses_a_command_tree_that_does_not_hold() {
    let tables = |commands: &str, options: &str| {
        Tables::of(&Sources {
            keys: "id\tkey\tstate\tmeans\tstatus\tnote\tdecided\tissue\tlabel\tpage\n".to_owned(),
            tree: "id\tparent\tnode\treach\tleave\tkeys\tstatus\tissue\tnow\tsearch\n".to_owned(),
            commands: format!("{COMMANDS_HEAD}{commands}"),
            options: format!("{OPTIONS_HEAD}{options}"),
        })
    };
    let root = "vtium-config\t-\tvtium-config\t-\tSets up.\t\t\t-\t-\t-\n";
    let look = "look\tvtium-config\tlook\tparts\tL.\tD.\tE.\t-\t-\t-\n";
    let good = format!(
        "{root}look\tvtium-config\tlook\tparts\tLooks.\tD.\tE.\t-\t-\tlook.add\n\
         look.add\tlook\tadd\t-\tadds\t\t\tNAME:new-name\tthe new look's name\tlook\n"
    );
    assert!(tables(&good, "look.add\t--frit\tF\tfrit\t-\t\n").is_ok());
    let twice = format!("{good}look.add\tlook\tadd\t-\tadds again\t\t\t-\t-\t-\n");
    assert!(
        tables(&twice, "").is_err_and(|e| e.contains("two children of look have the word add")),
        "two children with one word"
    );
    let early = format!("{root}look.add\tlook\tadd\t-\tadds\t\t\t-\t-\t-\n{look}");
    assert!(tables(&early, "").is_err_and(|e| e.contains("before its parent")));
    let astray = format!("{root}{look}head.add\tlook\tadd\t-\tadds\t\t\t-\t-\t-\n");
    assert!(tables(&astray, "").is_err_and(|e| e.contains("head.add")));
    assert!(tables(&good, "head.add\t--look\tL\tlook\t-\t\n").is_err_and(|e| e.contains("lacks")));
    // a malformed row or header is refused, and not padded, cut or shifted
    let short = format!("{root}look\tvtium-config\tlook\tparts\tL.\tD.\tE.\t-\t-\n");
    assert!(
        tables(&short, "").is_err_and(|e| e.contains("has 9 cells")),
        "a short row"
    );
    let long = format!("{root}look\tvtium-config\tlook\tparts\tL.\tD.\tE.\t-\t-\t-\textra\n");
    assert!(
        tables(&long, "").is_err_and(|e| e.contains("has 11 cells")),
        "a long row"
    );
    let stray = format!("{root}look\tvtium-config\tlo\tok\tparts\tL.\tD.\tE.\t-\t-\t-\n");
    assert!(
        tables(&stray, "").is_err_and(|e| e.contains("has 11 cells")),
        "a stray tab inside a cell"
    );
    let spaced = format!("{root}look\tvtium-config\tlook\tparts\t L.\tD.\tE.\t-\t-\t-\n");
    assert!(
        tables(&spaced, "").is_err_and(|e| e.contains("space at its start or end")),
        "a cell with a space at its start"
    );
    let trailing = format!("{root}look\tvtium-config\tlook\tparts\tL. \tD.\tE.\t-\t-\t-\n");
    assert!(
        tables(&trailing, "").is_err_and(|e| e.contains("space at its start or end")),
        "a cell with a space at its end"
    );
    assert!(
        tables(&good, "look.add\t--frit\tF\tfrit\t-\n").is_err_and(|e| e.contains("has 5 cells")),
        "a short option row"
    );
    // an argument and its text come in pairs
    let mute = format!("{root}{look}look.add\tlook\tadd\t-\tadds\t\t\tNAME:new-name\t-\t-\n");
    assert!(
        tables(&mute, "").is_err_and(|e| e.contains("1 arguments and 0 texts")),
        "an argument with no text"
    );
    let extra =
        format!("{root}{look}look.add\tlook\tadd\t-\tadds\t\t\tNAME:new-name\tone | two\t-\n");
    assert!(
        tables(&extra, "").is_err_and(|e| e.contains("1 arguments and 2 texts")),
        "a text with no argument"
    );
    // See also names other nodes of the tree
    let lost = format!("{root}look\tvtium-config\tlook\tparts\tL.\tD.\tE.\t-\t-\thead\n");
    assert!(
        tables(&lost, "").is_err_and(|e| e.contains("sees also head")),
        "a node the tree lacks"
    );
    let itself = format!("{root}look\tvtium-config\tlook\tparts\tL.\tD.\tE.\t-\t-\tlook\n");
    assert!(
        tables(&itself, "").is_err_and(|e| e.contains("sees also look")),
        "the node itself"
    );
    // an option goes with the form of an option that picks one
    let forms = "look.add\t--frit\tF\tfrit\town\t\nlook.add\t--size\tPT\tnumber\t--frit\t\n";
    assert!(tables(&good, forms).is_ok(), "a form and its option");
    let unpicked = "look.add\t--frit\tF\tfrit\t-\t\nlook.add\t--size\tPT\tnumber\t--frit\t\n";
    assert!(
        tables(&good, unpicked).is_err_and(|e| e.contains("goes with the form of \"--frit\"")),
        "an option with a form no option picks"
    );
    let heads = |commands: &str, options: &str| {
        Tables::of(&Sources {
            keys: "id\tkey\tstate\tmeans\tstatus\tnote\tdecided\tissue\tlabel\tpage\n".to_owned(),
            tree: "id\tparent\tnode\treach\tleave\tkeys\tstatus\tissue\tnow\tsearch\n".to_owned(),
            commands: commands.to_owned(),
            options: options.to_owned(),
        })
    };
    let swapped = COMMANDS_HEAD.replace("word\tgroup", "group\tword");
    assert!(
        heads(&format!("{swapped}{good}"), OPTIONS_HEAD)
            .is_err_and(|e| e.contains("columns of the command tree")),
        "a command header that differs"
    );
    assert!(
        heads(
            &format!("{COMMANDS_HEAD}{good}"),
            "node\toption\tvalue\tkind\tmeans\n"
        )
        .is_err_and(|e| e.contains("columns of the options")),
        "an options header that differs"
    );
    let dashed = format!("{root}look\tvtium-config\t-look\tparts\tL.\tD.\tE.\t-\t-\t-\n");
    assert!(
        tables(&dashed, "").is_err_and(|e| e.contains("starts with a dash")),
        "a word that starts with a dash"
    );
    let spaced_word = format!("{root}look\tvtium-config\tlook up\tparts\tL.\tD.\tE.\t-\t-\t-\n");
    assert!(
        tables(&spaced_word, "").is_err_and(|e| e.contains("holds a space")),
        "a word that holds whitespace"
    );
}

/// The words of every node and option are its own: each node below the
/// root has a summary, a detail and an example, none of them the same
/// text as its parent's; each option and each argument of a node says
/// what it is; and each node names related nodes for its See also line.
/// A node that borrows its parent's words would print them on its own
/// card, where they describe the parent instead.
///
/// References:
/// - ADR-1407 D1, "The checks": a node without a summary, a detail or an
///   example fails.
/// - ADR-1407 D11, C3: no node borrows its parent's text.
#[test]
fn every_node_and_option_has_words_of_its_own() {
    let mut failures = Vec::new();
    for n in contract::commands().iter().filter(|n| n.parent != "-") {
        let parent = contract::command(n.parent);
        for (part, own, of_parent) in [
            ("summary", n.summary, parent.map(|p| p.summary)),
            ("detail", n.detail, parent.map(|p| p.detail)),
            ("example", n.example, parent.map(|p| p.example)),
        ] {
            if own.is_empty() {
                failures.push(format!("{} has no {part} of its own", n.id));
            } else if of_parent == Some(own) {
                failures.push(format!("{} has its parent's {part}", n.id));
            }
        }
        for o in n.options {
            if o.means.is_empty() {
                failures.push(format!("{} {} says nothing", n.id, o.name));
            }
        }
        for a in n.args {
            if a.means.is_empty() {
                failures.push(format!("{} {} says nothing", n.id, a.name));
            }
        }
        if n.see.is_empty() {
            failures.push(format!("{} sees nothing else", n.id));
        }
        for id in n.see {
            if contract::command(id).is_none() {
                failures.push(format!("{} sees also {id}, which the tree lacks", n.id));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The tree's test: the root has a summary; every top command is in one
/// of the root card's groups; no two children of a node share a word; and
/// the walk finds the node a person's words name. Each node's own words
/// are checked by [`every_node_and_option_has_words_of_its_own`], a node
/// with neither children nor a function where the functions are bound, in
/// vtium-config-core's `help::tree`, and the width of a card where the
/// cards are written.
///
/// References:
/// - ADR-1407 D1, "The checks".
/// - ADR-1407 D3: the root card's groups.
#[test]
fn the_command_tree_holds() -> Result<(), String> {
    let root = contract::command_root().ok_or("the command tree is empty")?;
    assert_eq!(
        (root.id, root.parent, root.word),
        ("vtium-config", "-", "vtium-config")
    );
    assert!(!root.summary.is_empty());
    let groups = [
        "your-draft",
        "parts",
        "versions",
        "resources",
        "more",
        "steps",
    ];
    for n in contract::commands() {
        let top = n.parent == root.id;
        assert_eq!(
            top,
            groups.contains(&n.group),
            "{} in the group {}",
            n.id,
            n.group
        );
        assert!(top || n.group == "-", "{}", n.id);
        let words: Vec<&str> = n.children().map(|c| c.word).collect();
        let unique: BTreeSet<&str> = words.iter().copied().collect();
        assert_eq!(
            words.len(),
            unique.len(),
            "{} has two children with one word",
            n.id
        );
        for c in n.children() {
            assert_eq!(contract::command(c.parent), Some(n), "{}", c.id);
        }
    }
    let walked = |line: &str| {
        let words: Vec<&str> = line.split(' ').filter(|w| !w.is_empty()).collect();
        contract::walk(&words).map(|(n, taken)| (n.id, taken))
    };
    assert_eq!(walked(""), Some(("vtium-config", 0)));
    assert_eq!(
        walked("library take look big"),
        Some(("library.take.look", 3))
    );
    assert_eq!(
        walked("library take look look"),
        Some(("library.take.look", 3))
    );
    assert_eq!(walked("library take"), Some(("library.take", 2)));
    assert_eq!(walked("library tkae look"), Some(("library", 1)));
    assert_eq!(walked("look add help"), Some(("look.add", 2)));
    assert_eq!(walked("libary list"), Some(("vtium-config", 0)));
    let path = contract::command("library.take.look").map(contract::CommandNode::path);
    assert_eq!(path.as_deref(), Some("library take look"));
    Ok(())
}

/// The tree holds every top command today's help lists, in its order, and
/// the kinds of `library add`, `library take` and `library rm` as nodes of
/// their own.
///
/// References:
/// - ADR-1407 D1, "Kinds become nodes".
#[test]
fn the_command_tree_holds_today_s_commands_and_the_library_s_kinds() -> Result<(), String> {
    let root = contract::command_root().ok_or("the command tree is empty")?;
    let top: Vec<&str> = root.children().map(|c| c.word).collect();
    assert_eq!(
        top,
        [
            "flow",
            "diff",
            "install",
            "get",
            "set",
            "revert",
            "new",
            "undo",
            "redo",
            "rule",
            "display-group",
            "route",
            "label",
            "look",
            "draft",
            "history",
            "restore",
            "library",
            "edit",
            "fonts",
            "check",
            "new-frit",
            "tui",
            "remove-frit",
            "copy-frit",
            "rename-frit",
            "edit-frit",
            "scheme",
            "activate",
            "deactivate",
            "active",
            "preview",
            "apply",
            "report",
            "update",
            "activate-shipped",
            "completion",
            "complete",
        ]
    );
    for verb in ["add", "take", "rm"] {
        let node = contract::command(&format!("library.{verb}")).ok_or(verb)?;
        let kinds: Vec<&str> = node.children().map(|c| c.word).collect();
        assert_eq!(kinds, ["look", "display-group", "rule"], "library {verb}");
    }
    let take = contract::command("library.take.look").ok_or("library take look")?;
    let args: Vec<(&str, &str, bool, bool)> = take
        .args
        .iter()
        .map(|a| (a.name, a.kind, a.optional, a.repeats))
        .collect();
    assert_eq!(args, [("NAME", "library-look", false, false)]);
    let set = contract::command("set").ok_or("set")?;
    assert!(
        set.options
            .iter()
            .any(|o| o.name == "--unset" && o.value == "KEY")
    );
    Ok(())
}

/// The key table's columns with `command`, which names the commands a
/// row does the same as.
const KEYS_HEAD: &str =
    "id\tkey\tstate\tmeans\tstatus\tnote\tdecided\tissue\tlabel\tpage\tcommand\n";

/// A row of the key table names only commands that run: a node of the
/// command tree with no commands of its own. It names them only where the
/// row has a label, which the command's card shows as the key's name. The
/// generator refuses a link to a command the tree lacks, to a node with
/// commands of its own, to the root, and from a row with no label.
///
/// References:
/// - ADR-1407 D1, "The same operation reads the same in both": a row
///   names the command it does in the key table's `command` column, and a
///   row that names a command the table lacks fails.
#[test]
fn the_generator_refuses_a_row_that_names_no_command_that_runs() -> Result<(), String> {
    let commands = format!(
        "{COMMANDS_HEAD}vtium-config\t-\tvtium-config\t-\tSets up.\t\t\t-\t-\t-\n\
         look\tvtium-config\tlook\tparts\tL.\tD.\tE.\t-\t-\t-\n\
         look.add\tlook\tadd\t-\tadds\tD.\tE.\t-\t-\t-\n"
    );
    let tables = |row: &str| {
        Tables::of(&Sources {
            keys: format!("{KEYS_HEAD}{row}\n"),
            tree: "id\tparent\tnode\treach\tleave\tkeys\tstatus\tissue\tnow\tsearch\n".to_owned(),
            commands: commands.clone(),
            options: OPTIONS_HEAD.to_owned(),
        })
        .and_then(|t| text(&t))
    };
    let good = tables("n.x\tn\tview:looks\tMakes a look.\tsupported\t\t\t\tnew\t\tlook.add")?;
    assert!(
        good.contains(r#"label: "new", supported: true, commands: &["look.add"] }"#),
        "{good}"
    );
    let none = tables("q.x\tq\tview\tQuits.\tsupported\t\t\t\tQuit\t\t-")?;
    assert!(none.contains("commands: &[] }"), "{none}");
    for (row, says) in [
        (
            "n.x\tn\tview\tMakes.\tsupported\t\t\t\tnew\t\tlook.mend",
            "names the command look.mend, which the command tree lacks",
        ),
        (
            "n.x\tn\tview\tMakes.\tsupported\t\t\t\tnew\t\tlook",
            "names the command look, which has commands of its own",
        ),
        (
            "n.x\tn\tview\tMakes.\tsupported\t\t\t\tnew\t\tvtium-config",
            "names the command vtium-config, which has commands of its own",
        ),
        (
            "n.x\tn\tview\tMakes.\tsupported\t\t\t\t-\t\tlook.add",
            "has no label",
        ),
        (
            "n.x\tn\tview\tMakes.\tplanned\t\t\t\tnew\t\tlook.add",
            "has no label",
        ),
        (
            "n.x\tn\tview\tMakes.\tsupported\t\t\t\tnew\t\tlook.add, look.add",
            "names the command look.add twice",
        ),
    ] {
        assert!(
            tables(row).is_err_and(|e| e.contains(says)),
            "{row}: {:?}",
            tables(row)
        );
    }
    Ok(())
}

/// Every link in the compiled key table names a real row and a command
/// that runs, and the TUI's Save and the command line's install name each
/// other, as the record's example does: `rows_naming` finds the rows that
/// name a command, in the key table's order.
///
/// References:
/// - ADR-1407 D1, "The same operation reads the same in both".
/// - ADR-1407 D11, C4: Save and install name each other.
#[test]
fn every_link_names_a_real_row_and_a_command_that_runs() {
    let mut links = 0;
    for row in contract::rows() {
        for id in row.commands {
            let node = contract::command(id)
                .unwrap_or_else(|| panic!("{} names {id}, which the tree lacks", row.id));
            assert!(node.is_leaf(), "{} names {id}, which is no leaf", row.id);
            assert!(row.labelled(), "{} names {id} with no label", row.id);
            assert!(
                contract::rows_naming(id).iter().any(|r| r.id == row.id),
                "{} is not among the rows naming {id}",
                row.id
            );
            links += 1;
        }
    }
    assert!(links > 0, "no row names a command");
    let ids = |command: &str| -> Vec<&str> {
        contract::rows_naming(command)
            .iter()
            .map(|r| r.id)
            .collect()
    };
    assert_eq!(ids("install"), ["ctrl-s.view"]);
    assert_eq!(ids("draft.rm"), ["delete.layer.manage"]);
    assert_eq!(ids("look.add"), ["n.view.looks"]);
    assert_eq!(ids("new-frit"), ["n.view.looks"]);
    assert!(ids("report").is_empty());
    assert!(ids("library").is_empty());
}
