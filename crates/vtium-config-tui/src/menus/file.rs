//! The File menu: what a person does with the configuration as a
//! document. Undo and Redo name the step they would take, and are greyed
//! out with "nothing to undo" or "nothing to redo" where there is none.
//! New…, Show changes and Revert to saved… have no shortcut: no tab's
//! letter acts on the document. Problems opens the Problems screen, as
//! Alt+P does from any tab, and History opens its list, as Ctrl+R does
//! from any screen. With nothing changed since the last save,
//! Show changes and Revert to saved are greyed out with their reasons.
//!
//! References:
//! - ADR-1403 D11, "The menus": File's items, letters, shortcuts and
//!   separators.
//! - ADR-1403 D11, "Undo and redo": the menu names each step and greys an
//!   item with nothing to act on.
//! - ADR-1403 D11, "One flow for every change": History lists the versions
//!   installed before, newest first, and its sheet opens on Enter.
//! - ADR-1403 D11, "The keys that change": the Flow tab's old letters went,
//!   so only the File menu's keys act on the document.

use vtium_config_core::ui::Action;
use vtium_config_widgets::canvas;
use vtium_config_widgets::menu::Item;

use super::{Choice, Context, Line, Submenu, Then, words};

/// The action of File › New….
pub const NEW: &str = "file.new";

/// The action of File › Problems, the row of Alt+P, which opens the
/// Problems screen from any tab.
pub const PROBLEMS: &str = "alt-p.view";

/// Show changes with nothing changed since the last save.
pub const NO_CHANGES: &str = "none";

/// The cells the File menu's longest item takes: the longest of its
/// items' labels as they grey out with their reasons. Undo and Redo keep
/// that room, so the menu keeps one width and its column of shortcuts
/// one place as items enable and grey out, and a step's name that is
/// longer is cut.
fn room() -> usize {
    let greyed = |label: &str, why: &str| canvas::cells(&format!("{label} · {why}"));
    [
        greyed("Undo", words::NOTHING_TO_UNDO),
        greyed("Redo", words::NOTHING_TO_REDO),
        greyed(words::SHOW_CHANGES, NO_CHANGES),
        greyed(
            words::REVERT_TO_SAVED,
            crate::revert::words::NOTHING_TO_DROP,
        ),
    ]
    .into_iter()
    .max()
    .unwrap_or_default()
}

/// The File menu's lines. Each item keeps its place, greyed out with its
/// reason where it cannot act, and the menu keeps one width.
///
/// References:
/// - The UI spec's rules on every screen, rule 20 (docs/design-notes/vtium-config/ui-spec/every-screen.md): a screen shows what the person needs to decide, and nothing moves under their eye as an item enables.
pub fn lines(cx: &Context<'_>) -> Vec<Line> {
    let history = cx.shared.documents.history();
    let undo = history.to_undo().map(|s| s.name.clone());
    let redo = history.to_redo().map(|s| s.name.clone());
    let room = room();
    let mut undo_item = match &undo {
        Some(name) => Item::new(canvas::fit(&words::undo_step(name), room)),
        None => Item::new("Undo"),
    }
    .letter('u')
    .shortcut("Ctrl+Z")
    .room(room);
    if undo.is_none() {
        undo_item = undo_item.greyed(words::NOTHING_TO_UNDO);
    }
    let mut redo_item = match &redo {
        Some(name) => Item::new(canvas::fit(&words::redo_step(name), room)),
        None => Item::new("Redo"),
    }
    .letter('d')
    .shortcut("Ctrl+Y")
    .room(room);
    if redo.is_none() {
        redo_item = redo_item.greyed(words::NOTHING_TO_REDO);
    }
    // with nothing changed, there is nothing to show or to drop
    let unchanged = !cx.shared.document().changed();
    let unless = |item: Item, why: &str| {
        if unchanged { item.greyed(why) } else { item }
    };
    vec![
        acting(Item::new("New…").letter('n'), NEW),
        Line::Choice(Choice {
            item: Item::new("Open").letter('o').submenu(),
            then: Then::Sub(Submenu::Open),
        }),
        Line::Separator,
        stepping(undo_item, "ctrl-z.view"),
        stepping(redo_item, "ctrl-y.view"),
        Line::Separator,
        save_item(),
        acting(
            unless(Item::new(words::SHOW_CHANGES).letter('c'), NO_CHANGES),
            crate::changes::OPEN,
        ),
        acting(
            Item::new("Problems").letter('p').shortcut("Alt+P"),
            PROBLEMS,
        ),
        Line::Choice(Choice::acting(
            Item::new(words::EDIT_AS_TEXT).letter('e'),
            "e.layer.changes",
        )),
        Line::Separator,
        acting(
            unless(
                Item::new(words::REVERT_TO_SAVED).letter('r'),
                crate::revert::words::NOTHING_TO_DROP,
            ),
            crate::revert::OPEN,
        ),
        Line::Choice(Choice {
            item: Item::new("History")
                .letter('h')
                .shortcut("Ctrl+R")
                .submenu(),
            then: Then::Sub(Submenu::History),
        }),
        Line::Separator,
        Line::Choice(Choice::acting(
            Item::new("Quit").letter('q').shortcut("q"),
            "q.view",
        )),
    ]
}

/// Save…, which opens Save's review whether or not anything changed since
/// the last save.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 2: Save
///   opens from any screen, even with nothing changed.
fn save_item() -> Line {
    Line::Choice(Choice::acting(
        Item::new("Save…").letter('s').shortcut("Ctrl+S"),
        "ctrl-s.view",
    ))
}

/// File › Open's lines: each configuration, the open one marked, and
/// Manage configurations… last.
pub fn open(cx: &Context<'_>) -> Vec<Line> {
    let open = cx.shared.document().name();
    let names = cx
        .shared
        .documents
        .desk()
        .configurations()
        .unwrap_or_default();
    // each entry carries its place among the configurations, which
    // update opens by
    let mut lines: Vec<Line> = names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let mut item = Item::new(name.as_str());
            if name == open {
                item = item.check(true);
            }
            let mut choice = Choice::acting(item, "enter.layer.menu.open");
            choice.then = Then::Act(Action::item("enter.layer.menu.open", i));
            Line::Choice(choice)
        })
        .collect();
    lines.push(Line::Separator);
    lines.push(Line::Choice(Choice::acting(
        Item::new(words::MANAGE_CONFIGURATIONS).letter('m'),
        "enter.layer.menu.open",
    )));
    lines
}

/// File › History's lines: the versions installed before, newest first,
/// by the date and time each was replaced, or one greyed line where there
/// is none. The first line names the newest snapshot in words, with its
/// time beside them, so a step names it as "the newest snapshot".
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/gaps.md, installing and
///   putting back 3: History marks the newest snapshot in words a step
///   can name.
pub fn history(cx: &Context<'_>) -> Vec<Line> {
    let versions = cx.shared.documents.desk().versions().unwrap_or_default();
    if versions.is_empty() {
        let none = crate::history::words::NONE;
        return vec![Line::Choice(Choice {
            item: Item::new(none).greyed(crate::history::words::NONE_WHY),
            then: Then::Nothing,
        })];
    }
    // each entry carries its place among the versions, which update opens
    // the version's sheet by
    versions
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let item = if i == 0 {
                Item::new(crate::history::words::NEWEST).shortcut(when(v.when))
            } else {
                Item::new(when(v.when))
            };
            let mut choice = Choice::acting(item, crate::history::PICK);
            choice.then = Then::Act(Action::item(crate::history::PICK, i));
            Line::Choice(choice)
        })
        .collect()
}

/// An item that hands update the action `row`.
fn acting(item: Item, row: &'static str) -> Line {
    Line::Choice(Choice::acting(item, row))
}

/// Undo's or Redo's line, already greyed out where there is no step; the
/// item is not built while the shell does not handle its row.
fn stepping(item: Item, row: &'static str) -> Line {
    let mut choice = Choice::acting(item.clone(), row);
    if item.greyed.is_some() && choice.item.greyed.as_deref() == Some(words::NOT_BUILT) {
        choice.item = item;
    }
    Line::Choice(choice)
}

/// A time in seconds since 1970 as `2026-11-27 20:24`, in UTC, as
/// History and every step that names a version write it.
pub fn when(seconds: u64) -> String {
    vtium_config_core::report::utc_minute(seconds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[expect(
        clippy::expect_used,
        clippy::panic,
        reason = "a test fails by panicking"
    )]
    fn over_the_flow_tab_new_show_changes_and_revert_show_no_shortcut_and_act() {
        // the screen map's machine opens with changes not saved, so Show
        // changes and Revert to saved have something to act on
        let shared = vtium_config_core::fixture::padnoir::shared();
        let cx = Context { shared: &shared };
        let items: Vec<Choice> = lines(&cx)
            .iter()
            .filter_map(|l| l.choice().cloned())
            .collect();
        for label in ["New…", words::SHOW_CHANGES, words::REVERT_TO_SAVED] {
            let choice = items
                .iter()
                .find(|c| c.item.label == label)
                .expect("the item");
            assert_eq!(choice.item.shortcut, None, "{label} has no shortcut");
            assert!(choice.acts(), "{label} acts: {:?}", choice.item.greyed);
            let Then::Act(action) = &choice.then else {
                panic!("{label} acts on a row");
            };
            assert!(
                vtium_config_widgets::contract::row(action.row)
                    .is_none_or(|r| r.state != "view:flow"),
                "{label} acts by no row of the Flow view: {}",
                action.row
            );
        }
    }

    /// An item whose action is a row of the File menu's own in the key
    /// table, such as Show changes, is named as that row's label, so a
    /// command's card, which names the item by its row, names it as the
    /// menu shows it.
    ///
    /// References:
    /// - ADR-1407 D1: a menu item that does what a command does names it,
    ///   through the row its action names.
    #[test]
    fn an_item_that_acts_a_row_of_the_menu_is_named_as_the_row() {
        let shared = vtium_config_core::fixture::padnoir::shared();
        let cx = Context { shared: &shared };
        let mut named = Vec::new();
        for choice in lines(&cx).iter().filter_map(Line::choice) {
            let Then::Act(action) = &choice.then else {
                continue;
            };
            let Some(row) = vtium_config_widgets::contract::row(action.row)
                .filter(|r| r.state == "layer:menu-file")
            else {
                continue;
            };
            assert_eq!(choice.item.label, row.label, "{}", row.id);
            named.push(row.id);
        }
        assert_eq!(named, ["file.changes", "file.revert"]);
    }

    #[test]
    fn a_time_is_written_as_its_date_and_minute() {
        assert_eq!(when(0), "1970-01-01 00:00");
        // 2026-11-27 20:24:00 UTC
        assert_eq!(when(1_795_811_040), "2026-11-27 20:24");
        assert_eq!(when(951_782_400), "2000-02-29 00:00");
    }
}
