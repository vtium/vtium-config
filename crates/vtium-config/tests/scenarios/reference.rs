//! A reading of ADR-1403's interface tree and key table that predicts
//! where a key takes the person, written apart from vtium-config-tui's
//! navigation module: it reads the tables through `tables.rs`, by the
//! walk's own code, and never calls the module. The exhaustive walk and
//! the property walk both judge the TUI against it.
//!
//! The reference predicts only what the tables decide whatever a tab
//! holds:
//!
//! - A key whose row in the node says it does nothing leaves the TUI in
//!   the node.
//! - On a tab with nothing open, Tab and Shift-Tab go to the next tab and
//!   the tab before, in the order the digits' rows give, and a digit or a
//!   tab's Alt letter goes to the tab its row names. The keys that move
//!   stay in the tab.
//! - On a card, form or list open over a tab, a tab's Alt letter goes to
//!   that tab too, which shows what was open over it when the person left
//!   it.
//! - On a tab, Alt-F and F10 open the File menu, Alt-A the Actions menu,
//!   Alt-P the Problems list, Ctrl-S Save's review, F1 the help, and `?`
//!   the search row where the node's `search` column names fields. Ctrl-F
//!   opens Find on any screen but a question or an entry.
//! - In a level, Esc goes where the node's `leave` column sends it. Where
//!   a filter is kept over the tab's list and Esc goes back to that list,
//!   the filter acts again, so the TUI is at `any.filter`, as that node's
//!   `reach` column says.
//! - Ctrl-S opens Save's review from every tab, level and sheet, and from
//!   Find, where the node has no row of its own for it, over a row that
//!   leaves the key unavailable: the UI spec's rule 2 overrides such a
//!   row. Save's own screens and the person's editor keep their keys.
//! - Ctrl-R opens History's list in File's menu from the same places,
//!   with no row of its own anywhere to keep it, but History's own sheets,
//!   which are History already.
//! - `q` and Ctrl-C quit at once, with nothing asked, where their rows say
//!   so, a question included, and at a question Esc goes back without
//!   acting. Ctrl-C exits with SIGINT's status, 130, wherever it quits:
//!   the UI spec's rule 10 treats the key and the signal alike.
//! - Shrinking the terminal below 80×25 shows the screen below the
//!   minimum size, under everything but a question.
//!
//! Every other key, such as Enter on a list, depends on what the tab
//! holds, and the reference predicts nothing for it.
//!
//! References:
//! - ADR-1206 D5: the exhaustive walk and the property test check the
//!   navigation against a reading of the tables that is not the
//!   navigation module.
//! - ADR-1403 D10: the tree of use, the same key for the same action, and
//!   the digits.
//! - ADR-1403 D11: the menus, the Alt letters, quitting at once, F1, Find
//!   and the Problems list.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 2:
//!   Ctrl+S opens Save's review from any screen, at any time.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 10:
//!   Ctrl+C and SIGINT stop vtium-config alike.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 11:
//!   a tab's key works from a card or a form.
//! - docs/design-notes/vtium-config/ui-spec/gaps.md, installing and
//!   putting back 1: History has a key that works from every screen.

use std::sync::OnceLock;

use super::tables::{self, TreeNode};

/// The exit status of the TUI that Ctrl-C stops: SIGINT's, 128 and the
/// signal's number, 2, because the UI spec's rule 10 treats the key and the
/// signal alike. The walk plays no macro, whose run would exit 0.
const SIGINT_STATUS: u8 = 130;

/// What the tables say a key does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expect {
    /// The TUI is in this node after the key.
    At(String),
    /// The TUI is on this tab after the key, in whichever of the tab's
    /// nodes its highlight calls for, or at the level the tab kept open
    /// when the person left it from there.
    InTab(String),
    /// The TUI is on this tab, as [`Expect::InTab`] says, after a key that
    /// left a level open in the tab the person was on.
    OnTab(String),
    /// The TUI leaves, with this exit status where the tables and the UI
    /// spec decide it.
    Quits { status: Option<u8> },
    /// The question closes without acting, back to the node under it.
    LeavesQuestion,
    /// Use's countdown ends, back to the node under it.
    LeavesUse,
    /// The TUI leaves, or asks first while changes are not saved.
    QuitsOrAsks,
    /// The TUI is in one of these nodes, as `.` opens More's menu only
    /// where the bar has buttons it cannot show.
    OneOf(Vec<String>),
}

/// The kind of state the node `id` is, as the tree's ids show it.
pub fn kind(id: &str) -> &'static str {
    match id {
        "left" => "left",
        "any.use" => "use",
        "any.too-small" => "too-small",
        "any.search" | "any.find" => "typing",
        _ if id.starts_with("any.question.") => "question",
        _ if id.starts_with("any.menu.") && !id.starts_with("any.menu.file.manage") => "menu",
        _ if id.ends_with(".typing") => "typing",
        _ if !id.contains('.') => "view",
        _ => "layer",
    }
}

/// The tabs in the top row's order, by the digits' rows: "Opens the
/// Fonts tab." for 1 names `fonts`.
pub fn order() -> &'static [String] {
    static ORDER: OnceLock<Vec<String>> = OnceLock::new();
    ORDER.get_or_init(|| {
        let t = tables::tables();
        (1..=9)
            .filter_map(|d| t.row(&format!("{d}.view")))
            .filter_map(|r| goes_to(&r.means))
            .collect()
    })
}

/// The tab a row's meaning names, as "Opens the Looks tab.".
fn goes_to(means: &str) -> Option<String> {
    let tab = means.strip_prefix("Opens the ")?.strip_suffix(" tab.")?;
    Some(tab.to_lowercase())
}

/// The tab a node of the view kind belongs to: the node itself, or its
/// parent where the node is the tab's list in another focus, such as
/// `looks-resources` under `looks`.
pub fn tab_of(id: &str) -> String {
    let t = tables::tables();
    match t.node(id) {
        Some(n) if n.parent != "tui" && n.parent != "-" && kind(&n.parent) == "view" => {
            n.parent.clone()
        }
        _ => id.to_owned(),
    }
}

/// The node Esc goes to, by the node's `leave` column: "Esc to flow",
/// "Esc goes to flow", "both to settings.section".
fn esc_target(node: &TreeNode) -> Option<Expect> {
    let clause = node.leave.split("; ").find(|c| c.contains("Esc"))?;
    let after = ["Esc to ", "Esc goes to ", "both to ", "and goes to "]
        .iter()
        .find_map(|m| clause.split_once(m).map(|(_, rest)| rest))?;
    let mut targets = after.split(',').next()?.split(" or ").map_while(|s| {
        tables::tables()
            .node(s.split_whitespace().next()?)
            .map(|n| n.id.clone())
    });
    let first = targets.next()?;
    if let Some(second) = targets.next() {
        Some(Expect::OneOf(
            [first, second].into_iter().chain(targets).collect(),
        ))
    } else {
        Some(Expect::At(first))
    }
}

/// The node of the tree whose `reach` opens it with `key` on a tab with
/// nothing open, as "Alt-F or F10 on a tab with nothing open" opens
/// `any.menu.file` and "Ctrl-S on a tab" opens `any.save`.
fn opened_from_a_tab(key: &str) -> Option<String> {
    tables::tables()
        .tree
        .iter()
        .filter(|n| n.supported && n.parent == "any")
        .find(|n| {
            let first = n.reach.split(", ").next().unwrap_or_default();
            let keys = first
                .strip_suffix(" on a tab with nothing open")
                .or_else(|| first.strip_suffix(" on a tab"))
                .unwrap_or(if n.reach == key { key } else { "" });
            keys.split(" or ").any(|k| k == key)
        })
        .map(|n| n.id.clone())
}

/// What `key`, by the alphabet's name, does in the node `from`, as far as
/// the tables decide it whatever the tab holds; `None` where they do not.
pub fn expect(from: &str, key: &str) -> Option<Expect> {
    let t = tables::tables();
    let node = t.node(from)?;
    let kind = kind(from);
    // a question, and Use's countdown, ask on the screen below the
    // minimum size too
    if key == "Shrink" {
        return Some(if matches!(kind, "question" | "use") {
            Expect::At(from.to_owned())
        } else {
            Expect::At("any.too-small".to_owned())
        });
    }
    if key == "Grow" {
        return (kind != "too-small").then(|| Expect::At(from.to_owned()));
    }
    let rows = t.rows_for(node, key);
    let means = |start: &str| rows.iter().any(|r| r.means(start));
    match kind {
        "question" if key == "Esc" => return Some(Expect::LeavesQuestion),
        "question" if means("Immediately quits vtium-config") => {
            return Some(Expect::Quits {
                status: Some(SIGINT_STATUS),
            });
        }
        "question" if rows.iter().any(|r| r.idle()) => return Some(Expect::At(from.to_owned())),
        "question" => return None,
        "use" if key.starts_with("Click") || key.starts_with("Wheel") => return None,
        "use" if key == "Ctrl-C" => {
            return Some(Expect::Quits {
                status: Some(SIGINT_STATUS),
            });
        }
        "use" if means("Restores the console settings from before Use") => {
            return Some(Expect::LeavesUse);
        }
        "use" => return None,
        _ => {}
    }
    if means("Immediately quits vtium-config") {
        return Some(Expect::Quits {
            status: Some(SIGINT_STATUS),
        });
    }
    if key == "q" && means("Quits vtium-config. With changes that are not saved, it asks first") {
        return Some(Expect::QuitsOrAsks);
    }
    if matches!(key, "q" | "Ctrl-C")
        && (means("Saves the changes")
            || means("Restores the console font and size before quitting"))
    {
        return Some(Expect::Quits {
            status: (key == "Ctrl-C").then_some(SIGINT_STATUS),
        });
    }
    // Ctrl-S opens Save's review from any screen, over a row that leaves
    // the key unavailable there, as on New…'s sheet; a node with a row of
    // its own for Ctrl-S keeps it, and the row a level or a sheet lists
    // for Save's review is not one of its own
    let own_ctrl_s = rows
        .iter()
        .any(|r| r.keys.contains(&"Ctrl-S") && r.id != "ctrl-s.layer");
    // the search's list takes keys as its row is typed, as an entry does
    let anywhere =
        matches!(kind, "view" | "layer") && from != "any.search.list" || from == "any.find";
    let set_apart = from.starts_with("any.save") || from == "any.editor";
    if key == "Ctrl-S" && anywhere && !own_ctrl_s && !set_apart {
        return Some(Expect::At("any.save".to_owned()));
    }
    // Ctrl-R opens History's list in File's menu from the same places,
    // but History's own sheets
    if key == "Ctrl-R" && anywhere && !set_apart && !from.starts_with("any.history") {
        return Some(Expect::At("any.menu.file.history".to_owned()));
    }
    if rows.iter().any(|r| r.idle()) {
        return Some(Expect::At(from.to_owned()));
    }
    if means("Opens a menu of actions that do not fit on the action bar") {
        return Some(Expect::OneOf(vec![
            from.to_owned(),
            "any.menu.actions".to_owned(),
        ]));
    }
    // a value being typed takes every character as text
    if kind == "typing" && key.chars().count() == 1 {
        return Some(Expect::At(from.to_owned()));
    }
    if key == "Ctrl-F" && means("Opens Find") || means("Closes the menu and opens Find") {
        return Some(Expect::At("any.find".to_owned()));
    }
    if matches!(kind, "layer" | "typing") && key == "Esc" && node.supported {
        return esc_target(node);
    }
    // a tab's Alt letter from a card, form or list open over a tab goes
    // to that tab, which shows what was open over it when the person
    // left it
    if kind == "layer"
        && let Some(to) = alt_tab(&rows, key)
    {
        return Some(Expect::OnTab(to));
    }
    if kind != "view" {
        return None;
    }
    if key == "?" && means("Opens the search row") {
        return Some(if node.search.is_empty() {
            Expect::At(from.to_owned())
        } else {
            Expect::At("any.search".to_owned())
        });
    }
    if key != "?"
        && !rows.is_empty()
        && let Some(to) = opened_from_a_tab(key)
    {
        // Save's review opens from every tab, with nothing to save too
        return Some(Expect::At(to));
    }
    let order = order();
    let tab = tab_of(from);
    let at = order.iter().position(|t| *t == tab);
    match (key, at) {
        ("Tab", Some(i)) => {
            return order.get((i + 1) % order.len()).cloned().map(Expect::InTab);
        }
        ("Shift-Tab", Some(i)) => {
            return order
                .get((i + order.len() - 1) % order.len())
                .cloned()
                .map(Expect::InTab);
        }
        _ => {}
    }
    if let Some(to) = rows.iter().find_map(|r| goes_to(&r.means)) {
        return order.contains(&to).then_some(Expect::InTab(to));
    }
    if let Some(to) = alt_tab(&rows, key) {
        return Some(Expect::InTab(to));
    }
    // the keys that move stay in the tab
    let moves = ["Moves", "Goes to the", "Scrolls", "Move "];
    if matches!(key, "Up" | "Down" | "Home" | "End" | "PgUp" | "PgDn")
        && !rows.is_empty()
        && rows
            .iter()
            .all(|r| moves.iter().any(|m| r.means.starts_with(m)))
    {
        return Some(Expect::InTab(tab));
    }
    None
}

/// The tab that `key`, a tab's Alt letter, opens by the row among `rows`
/// that means it: the row lists the keys, and its meaning the tabs, in
/// one order, up to the end of its first sentence.
fn alt_tab(rows: &[&tables::KeyRow], key: &str) -> Option<String> {
    let row = rows
        .iter()
        .find(|r| r.means("Opens the tab whose letter"))?;
    let names = row
        .means
        .split(": ")
        .nth(1)
        .unwrap_or_default()
        .split(". ")
        .next()
        .unwrap_or_default()
        .trim_end_matches('.')
        .replace(" or ", ", ");
    let i = row.key.split(", ").position(|k| k == key)?;
    names.split(", ").nth(i).map(str::to_lowercase)
}

/// Where `key` in the node `from` goes while a filter is kept over the
/// tab's list, `kept`, where the tables alone say `want`: Esc out of a
/// level back to a list whose node's `search` column names fields, which
/// is not a list box with a search of its own, is at `any.filter`, since
/// the kept filter waited while the level was open and acts again once
/// the list is in front. The search row's own Esc clears the filter, so
/// from the search row and the kept filter `want` stands.
///
/// References:
/// - ADR-1403 D11, its note of 2026-12-02: a kept filter waits while the
///   tab shows something over the list, and acts again once the list is
///   in front.
pub fn under_kept_filter(from: &str, key: &str, want: Expect, kept: bool) -> Expect {
    if !kept || key != "Esc" || from.starts_with("any.search") || from == "any.filter" {
        return want;
    }
    let Expect::At(to) = &want else {
        return want;
    };
    let list = tables::tables()
        .node(to)
        .is_some_and(|n| !n.search.is_empty() && !n.keys.iter().any(|k| k == "ctrl-f.layer.list"));
    if list {
        Expect::At("any.filter".to_owned())
    } else {
        want
    }
}

/// Whether the TUI after a key agrees with `want`: `to` is the node it is
/// in, `left` once it has left, and `exit` its status then.
pub fn agrees(want: &Expect, to: &str, exit: Option<u8>) -> Result<(), String> {
    let ok = match want {
        Expect::At(id) => exit.is_none() && to == id,
        // a tab shows the level it kept open when the person left it
        Expect::InTab(tab) | Expect::OnTab(tab) => {
            exit.is_none()
                && (kind(to) == "view" && tab_of(to) == *tab || to.starts_with(&format!("{tab}.")))
        }
        Expect::Quits { status } => exit.is_some() && status.is_none_or(|s| exit == Some(s)),
        Expect::LeavesQuestion => exit.is_none() && kind(to) != "question",
        Expect::LeavesUse => exit.is_none() && to != "any.use",
        Expect::QuitsOrAsks => exit == Some(0) || to == "any.question.quit",
        Expect::OneOf(ids) => exit.is_none() && ids.iter().any(|id| id == to),
    };
    if ok {
        Ok(())
    } else {
        let now = exit.map_or_else(|| to.to_owned(), |s| format!("exit {s}"));
        Err(format!("the tables say {want:?}, and the TUI is at {now}"))
    }
}
