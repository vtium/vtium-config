//! Find's Enter on a Looks item while a form is open on the tab: the new
//! font set's form, a role's list box on it, the color scheme editor and
//! its list box, and a font set's name being typed. Find's Enter closes
//! what is open and highlights the item, and none of the forms reads it
//! as its own Enter, so it makes no change.
//!
//! References:
//! - ADR-1403 D11, "Find": Find's Enter closes what is open and goes to the item.

mod common;

use common::{act, go_to, machines, screen};
use vtium_config_core::ui::{Action, Change as UiChange, Command, Shared};
use vtium_config_tab_looks::Looks;
use vtium_config_tab_looks::forms::set_name;
use vtium_config_tab_looks::list::{self, Item};
use vtium_config_tab_looks::schemes::{self, Kind};
use vtium_config_widgets::tab::Tab;

/// A way to open one of the tab's forms, from the list.
type Open = fn(&mut Looks, &Shared);

/// The new font set's form, on its last row, which adds the set.
fn form_last_row(tab: &mut Looks, shared: &Shared) {
    go_to(tab, shared, |i| matches!(i, Item::FontSet(_)));
    act(tab, shared, "n.view.looks");
    act(tab, shared, "list.system-fonts");
    // the first font, under Other…
    act(tab, shared, "down.layer.list");
    act(tab, shared, "enter.layer.list");
    act(tab, shared, "end.layer.new-frit");
}

/// The new font set's form with the text font's list box open.
fn form_list(tab: &mut Looks, shared: &Shared) {
    go_to(tab, shared, |i| matches!(i, Item::FontSet(_)));
    act(tab, shared, "n.view.looks");
    act(tab, shared, "list.system-fonts");
}

/// The color scheme editor on a scheme of the person's own, with a
/// color's list box open.
fn scheme_list(tab: &mut Looks, shared: &Shared) {
    go_to(
        tab,
        shared,
        |i| matches!(i, Item::Scheme(s) if schemes::kind(shared, s) == Kind::Own),
    );
    act(tab, shared, "e.view.resources");
    act(tab, shared, "down.layer.scheme-edit");
    act(tab, shared, "enter.layer.scheme-edit");
}

/// The color scheme editor on a scheme of the person's own.
fn scheme_rows(tab: &mut Looks, shared: &Shared) {
    go_to(
        tab,
        shared,
        |i| matches!(i, Item::Scheme(s) if schemes::kind(shared, s) == Kind::Own),
    );
    act(tab, shared, "e.view.resources");
}

/// A copy's name being typed for the first font set.
fn naming(tab: &mut Looks, shared: &Shared) {
    go_to(tab, shared, |i| matches!(i, Item::FontSet(_)));
    act(tab, shared, set_name::COPY);
}

#[test]
fn find_s_enter_on_a_look_closes_the_open_form_and_highlights_the_look() {
    let opens: [(&str, &str, Open); 5] = [
        ("the form's last row", "looks.new-frit", form_last_row),
        ("a role's list box", "looks.new-frit.list", form_list),
        ("the scheme editor", "looks.scheme-edit", scheme_rows),
        ("a color's list box", "looks.scheme-edit.list", scheme_list),
        ("a copy's name", set_name::NODE, naming),
    ];
    for (machine, build) in machines() {
        let shared = build();
        let items = list::items(&shared);
        let Some(look) = items.iter().position(
            |i| matches!(i, Item::Look(n) if vtium_config_tab_looks::list::builtin(n).is_none()),
        ) else {
            panic!("{machine}: no look");
        };
        for (what, node, open) in opens {
            let mut tab = Looks::new(true);
            screen(&tab, &shared, 100, 30, true);
            open(&mut tab, &shared);
            screen(&tab, &shared, 100, 30, true);
            assert_eq!(tab.node(), node, "{machine}: opening {what}");
            let made = tab.update(&shared, Action::item("enter.typing.find", look));
            let changes: Vec<_> = made
                .iter()
                .filter(|c| matches!(c, Command::Change(UiChange::Document(_))))
                .collect();
            assert!(
                changes.is_empty(),
                "{machine}: Find's Enter over {what} changed the document: {changes:?}"
            );
            assert_eq!(tab.node(), "looks", "{machine}: Find's Enter over {what}");
            assert_eq!(
                tab.highlighted(&shared).as_ref(),
                items.get(look),
                "{machine}: Find's Enter over {what}"
            );
            screen(&tab, &shared, 80, 25, true);
        }
    }
}
