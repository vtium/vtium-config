//! The site's page "vtium-config's screens and keys",
//! `docs/reference/vtium-config-keys.md`, generated from ADR-1403's
//! interface tree and key table. The page lists each node of the tree with
//! how it opens and closes and what each of its keys does, after a diagram
//! of how the nodes open from one another. The test fails when the page
//! differs from what the tables give, and
//! `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-widgets --test keys_page`
//! writes it again.
//!
//! References:
//! - ADR-1403 D7, "The contract": the tree and the key table are the
//!   TUI's contract, and the site's page is generated from them.
//! - ADR-1206 D3: the tables are compiled into vtium-config-widgets, which
//!   keeps their generators.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

const KEYS: &str = "docs/architecture/platform/ADR-1403-keys.tsv";
const TREE: &str = "docs/architecture/platform/ADR-1403-tree.tsv";
const PAGE: &str = "docs/reference/vtium-config-keys.md";
const ISSUES: &str = "https://github.com/vtium/vtium/issues/";

type Row = BTreeMap<String, String>;

/// A TSV's rows, each as its columns by name.
fn read(text: &str) -> Vec<Row> {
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

fn col<'a>(row: &'a Row, name: &str) -> &'a str {
    row.get(name).map_or("", String::as_str)
}

/// The two tables, with each node's rows in the order its `keys` column
/// names them.
struct Contract {
    tree: Vec<Row>,
    rows: BTreeMap<String, Row>,
}

impl Contract {
    fn read(keys: &str, tree: &str) -> Result<Self, String> {
        let mut rows = BTreeMap::new();
        for row in read(keys) {
            let id = col(&row, "id").to_owned();
            if rows.insert(id.clone(), row).is_some() {
                return Err(format!("the key table has two rows {id}"));
            }
        }
        Ok(Self {
            tree: read(tree),
            rows,
        })
    }

    fn rows_of(&self, node: &Row) -> Result<Vec<&Row>, String> {
        col(node, "keys")
            .split(", ")
            .filter(|k| !k.is_empty() && *k != "-")
            .map(|k| {
                self.rows.get(k).ok_or_else(|| {
                    format!(
                        "the tree's node {} names {k}, which the key table lacks",
                        col(node, "id")
                    )
                })
            })
            .collect()
    }
}

/// A Mermaid node id for a tree id, which may hold dots and hyphens.
fn mermaid_id(id: &str) -> String {
    id.replace(['.', '-'], "_")
}

/// Text for a cell of a Markdown table: a `|` would end the cell.
fn cell(s: &str) -> String {
    s.replace('|', "\\|")
}

/// Links each issue that `issues` names, such as `#379, #412`.
fn issue_links(issues: &str) -> String {
    issues
        .split(", ")
        .filter_map(|i| i.strip_prefix('#'))
        .map(|n| format!("[#{n}]({ISSUES}{n})"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// A sentence from a phrase of the tree: its first letter capitalized and
/// a full stop at its end.
fn sentence(s: &str) -> String {
    let mut chars = s.chars();
    let first = chars.next().map(|c| c.to_uppercase().collect::<String>());
    stop(&(first.unwrap_or_default() + chars.as_str()))
}

/// A phrase of the tree with a full stop at its end, where it has none.
fn stop(s: &str) -> String {
    let mut out = s.to_owned();
    if !out.ends_with(['.', '?', '!', '"']) {
        out.push('.');
    }
    out
}

/// The page's text.
fn page(c: &Contract) -> Result<String, String> {
    let mut out = String::from(
        "<!-- Generated from ADR-1403's interface tree and key table by the test the_keys_page_matches_the_tables in crates/vtium-config-widgets/tests/keys_page.rs. VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-widgets --test keys_page rewrites it. -->\n\n\
         # vtium-config's screens and keys\n\n\
         vtium-config's TUI is its full-screen view of the configuration, which `vtium config tui` opens. \
         This page lists every screen of the TUI and what each key does there. \
         The TUI's Help tab and its action bar come from the same two tables as this page, so they say the same. \
         [Configure vtium](../configure.md#the-tui) explains what the TUI is for.\n\n\
         The diagram shows how the screens open from one another. \
         A dashed box is a screen that is not built as described yet. \
         Its section links the issue that tracks it, and says what vtium-config has today.\n\n\
         ```mermaid\nflowchart LR\n",
    );
    let mut planned = Vec::new();
    for node in &c.tree {
        let id = col(node, "id");
        let _ = writeln!(out, "    {}[\"{id}\"]", mermaid_id(id));
        if col(node, "status") != "supported" {
            planned.push(mermaid_id(id));
        }
    }
    for node in &c.tree {
        let parent = col(node, "parent");
        if parent != "-" && !parent.is_empty() {
            let _ = writeln!(
                out,
                "    {} --> {}",
                mermaid_id(parent),
                mermaid_id(col(node, "id"))
            );
        }
    }
    if !planned.is_empty() {
        out.push_str("    classDef planned stroke-dasharray: 5 5\n");
        let _ = writeln!(out, "    class {} planned", planned.join(","));
    }
    out.push_str("```\n\n");
    out.push_str(
        "Each section below names a screen by its place in the tree, says how you open and leave it, and lists its keys. \
         The column \"Shown as\" gives the word the TUI shows beside the key, on the action bar or in the Help tab. \
         A dash marks a key that neither of them shows.\n",
    );
    for node in &c.tree {
        let id = col(node, "id");
        let _ = write!(out, "\n## `{id}`\n\n{}\n", sentence(col(node, "node")));
        // a planned screen may exist today in another shape, which the
        // `now` column says, after a colon and so in lower case
        if col(node, "status") != "supported" {
            let _ = write!(
                out,
                "\nThis screen is not built as described yet. See {}.",
                issue_links(col(node, "issue"))
            );
            let now = col(node, "now");
            if !now.is_empty() {
                let _ = write!(out, " Today: {}", stop(now));
            }
            out.push('\n');
        }
        let reach = col(node, "reach");
        if reach != "-" && !reach.is_empty() {
            let _ = write!(out, "\n**Open it:** {}\n", sentence(reach));
        }
        let leave = col(node, "leave");
        if leave != "-" && !leave.is_empty() {
            let _ = write!(out, "\n**Leave it:** {}\n", sentence(leave));
        }
        let rows = c.rows_of(node)?;
        if rows.is_empty() {
            continue;
        }
        out.push_str("\n| Key | Shown as | What it does |\n|---|---|---|\n");
        for row in rows {
            let mut does = cell(col(row, "means"));
            if col(row, "status") != "supported" {
                let _ = write!(
                    does,
                    " Not built yet: see {}.",
                    issue_links(col(row, "issue"))
                );
            }
            let _ = writeln!(
                out,
                "| {} | {} | {does} |",
                cell(col(row, "key")),
                cell(col(row, "label")),
            );
        }
    }
    Ok(out)
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn file(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_default()
}

/// The page matches the tables, or, with `VTIUM_CONFIG_BLESS` set, is
/// written from them.
#[test]
fn the_keys_page_matches_the_tables() -> Result<(), String> {
    let want = page(&Contract::read(&file(KEYS), &file(TREE))?)?;
    if file(PAGE) == want {
        return Ok(());
    }
    if std::env::var_os("VTIUM_CONFIG_BLESS").is_some() {
        return std::fs::write(root().join(PAGE), &want)
            .map_err(|e| format!("cannot write {PAGE}: {e}"));
    }
    Err(format!(
        "{PAGE} differs from what ADR-1403's tree and key table give; rerun with VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-widgets --test keys_page to write it again"
    ))
}

/// A planned node is drawn dashed and its section says so, with its issue
/// and what vtium-config has today; a row of the table escapes its `|`,
/// and a planned row links its issue.
#[test]
fn the_page_marks_what_is_planned_and_escapes_a_cell() -> Result<(), String> {
    let keys = "id\tkey\tstate\tmeans\tstatus\tnote\tdecided\tissue\tlabel\tpage\n\
                q.x\tq\tview\tQuits | leaves.\tsupported\t\t\t\tQuit\t\n\
                p.x\tp\tview\tPicks.\tplanned\t\t\t#9\tPick\t\n";
    let tree = "id\tparent\tnode\treach\tleave\tkeys\tstatus\tissue\tnow\tsearch\n\
                x\t-\tthe x view\tx opens it\t-\tq.x, p.x\tsupported\t\t\t-\n\
                x.y\tx\ta level\t-\t-\t-\tplanned\t#7\tnothing opens\t-\n";
    let out = page(&Contract::read(keys, tree)?)?;
    assert!(out.contains("    x --> x_y\n"), "{out}");
    assert!(out.contains("    class x_y planned\n"), "{out}");
    assert!(
        out.contains("\n## `x`\n\nThe x view.\n\n**Open it:** X opens it.\n"),
        "{out}"
    );
    assert!(out.contains("| q | Quit | Quits \\| leaves. |"), "{out}");
    assert!(
        out.contains(&format!(
            "| p | Pick | Picks. Not built yet: see [#9]({ISSUES}9). |"
        )),
        "{out}"
    );
    assert!(
        out.contains(&format!(
            "This screen is not built as described yet. See [#7]({ISSUES}7). Today: nothing opens."
        )),
        "{out}"
    );
    let missing = "id\tparent\tnode\treach\tleave\tkeys\tstatus\tissue\tnow\tsearch\n\
                   x\t-\tx\t-\t-\tgone.x\tsupported\t\t\t-\n";
    assert!(page(&Contract::read(keys, missing)?).is_err_and(|e| e.contains("gone.x")));
    Ok(())
}
