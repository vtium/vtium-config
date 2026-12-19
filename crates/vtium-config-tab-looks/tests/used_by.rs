//! A look's card and the line Used by: Enter there makes the look the
//! console's look in the draft, and Use, `[u]`, is offered only where
//! vtium can draw the look's trial.
//!
//! References:
//! - The steering session's call on the hands-on walk of 2026-12-17, finding W1b: the card offers a plain action that makes the look the console's look in the draft (Save installs it), beside Use, which stays "try it now" and is offered only where vtium can draw it; elsewhere the card says in one line that trying needs vtium's console.

mod common;

use common::{act, apply, go_to, rows_of, screen};

use vtium_config_core::ui::{Change as UiChange, Command, Live, Shared};
use vtium_config_tab_looks::card::Line;
use vtium_config_tab_looks::list::Item;
use vtium_config_tab_looks::{Looks, words};
use vtium_config_widgets::tab::Tab;

fn said(commands: &[Command]) -> Vec<String> {
    commands
        .iter()
        .filter_map(|c| match c {
            Command::Change(UiChange::Say(m)) => Some(m.line.clone()),
            _ => None,
        })
        .collect()
}

fn card_of(shared: &Shared, name: &str, line: Line) -> Looks {
    let mut tab = Looks::new(true);
    screen(&tab, shared, 100, 30, true);
    go_to(&mut tab, shared, |i| *i == Item::Look(name.to_owned()));
    act(&mut tab, shared, "enter.view.looks");
    common::card_line(&mut tab, shared, line);
    tab
}

fn shown(tab: &Looks, shared: &Shared) -> String {
    rows_of(&screen(tab, shared, 100, 30, true)).join("\n")
}

fn look_of(shared: &Shared, head: &str) -> Option<String> {
    vtium_config_core::ops::heads_run(shared.document().text())
        .into_iter()
        .find(|h| h.name == head)
        .map(|h| h.look)
}

#[test]
fn enter_on_used_by_makes_the_look_the_console_s_look() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    shared.machine.head = Some("panel".to_owned());
    let mut tab = card_of(&shared, "big", Line::UsedBy);
    let before = shown(&tab, &shared);
    assert!(before.contains(words::MAKE_CONSOLE_S), "{before}");
    let made = act(&mut tab, &shared, "enter.layer.look");
    assert_eq!(said(&made), [words::made_console_s("big", "panel")]);
    apply(&mut shared, &made);
    assert_eq!(look_of(&shared, "panel").as_deref(), Some("big"));
    assert_eq!(look_of(&shared, "desk").as_deref(), Some("big"));
    // once the console draws the look, the line offers nothing, and Enter
    // says so and changes nothing
    let after = shown(&tab, &shared);
    assert!(!after.contains(words::MAKE_CONSOLE_S), "{after}");
    let again = act(&mut tab, &shared, "enter.layer.look");
    assert_eq!(said(&again), [words::console_s_already("big")]);
    // several display groups, none known to be the console's
    shared.machine.head = None;
    let mut tab = card_of(&shared, "default", Line::UsedBy);
    let none = act(&mut tab, &shared, "enter.layer.look");
    assert_eq!(said(&none), [words::NO_CONSOLE_GROUP]);
}

#[test]
fn use_is_offered_only_where_vtium_can_draw_the_trial() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    for (live, offered, line) in [
        (Live::On, true, words::TRY_NOW),
        (Live::OpsOff, true, words::TRY_NOW),
        (Live::NotVtium, false, words::TRY_NEEDS_CONSOLE),
    ] {
        shared.console.live = live;
        let tab = card_of(&shared, "big", Line::Name);
        let text = shown(&tab, &shared);
        assert!(text.contains(line), "{live:?}: {text}");
        let bar = tab.bar(&shared);
        assert_eq!(
            bar.iter().any(|r| r.id == "u.layer.look"),
            offered,
            "{live:?}"
        );
    }
}
