//! A change of the Looks tab that the document refuses, here because the
//! draft cannot be written: the message line ends on the refusal's
//! reason, and never on the message that says what the change did. Each
//! key that makes a change and says what it did is driven: a look's
//! Activate, `r` on a font set that is installed, added or marked for
//! removal, `r` on a color scheme marked for removal, `n` on a look, `c`
//! on a look, `c` and F2 on a font set, and Edit's last row.
//!
//! References:
//! - ADR-1206 D2: a tab's update returns commands, and the shell applies them in order.
//! - ADR-1205 D4: the look's Activate and the Fonts tab's Activate needed fonts agree.

mod common;

use common::{act, apply, as_shell, go_to, refusing, screen, type_in};
use vtium_config_core::document::{Change, ConfEdit, Edit, FontSetEdit};
use vtium_config_core::fixture;
use vtium_config_core::ui::{Command, Request, Shared};
use vtium_config_tab_looks::Looks;
use vtium_config_tab_looks::forms::new_frit::Field;
use vtium_config_tab_looks::forms::set_name;
use vtium_config_tab_looks::list::{self, Item};
use vtium_config_tab_looks::schemes::{self, Kind};
use vtium_config_widgets::tab::Tab;

/// Why the draft cannot be written.
const FULL: &str = "the disk is full";

/// The tab drawn at 100×30, with the item `pick` keeps highlighted.
fn on(shared: &Shared, pick: impl Fn(&Item) -> bool) -> Looks {
    let mut tab = Looks::new(true);
    screen(&tab, shared, 100, 30, true);
    go_to(&mut tab, shared, pick);
    tab
}

/// `commands` applied on a document that refuses every change: the
/// message line holds the refusal's reason.
fn refused(shared: &mut Shared, commands: &[Command], what: &str) {
    refusing(shared, FULL);
    as_shell(shared, commands);
    assert_eq!(
        shared.message.as_ref().map(|m| m.line.as_str()),
        Some(FULL),
        "{what}: {commands:?}"
    );
}

#[test]
fn a_look_s_activate_that_the_document_refuses_says_why() {
    let mut shared = fixture::padnoir::shared();
    let look = common::own_look(&shared).name;
    // Terminus is installed and trusted but not active
    let done = shared.change(Change::new(
        "term",
        Edit::All(vec![
            Edit::FontSet {
                frit: "term".to_owned(),
                edit: FontSetEdit::Keep("source=font:Terminus\n".to_owned()),
            },
            Edit::Conf(vec![ConfEdit::LookKey {
                name: look.clone(),
                key: "font-name",
                value: Some("term".to_owned()),
            }]),
        ]),
    ));
    assert!(done.is_ok(), "{done:?}");
    let mut tab = on(&shared, |i| *i == Item::Look(look.clone()));
    act(&mut tab, &shared, "enter.view.looks");
    screen(&tab, &shared, 100, 30, true);
    let made = act(&mut tab, &shared, "shift-a.layer.look");
    refused(&mut shared, &made, "Activate");
}

#[test]
fn r_on_a_font_set_that_the_document_refuses_says_why() {
    // an installed set, marked for removal
    let mut shared = fixture::padnoir::shared();
    let Some(installed) = list::font_sets(&shared)
        .into_iter()
        .find(|s| shared.document().installed().frits.contains_key(s))
    else {
        panic!("no installed font set");
    };
    let mut tab = on(&shared, |i| *i == Item::FontSet(installed.clone()));
    let made = act(&mut tab, &shared, "r.view.looks");
    refused(&mut shared, &made, "r on an installed set");
    // the same set's mark taken back
    let mut shared = fixture::padnoir::shared();
    let mut tab = on(&shared, |i| *i == Item::FontSet(installed.clone()));
    let made = act(&mut tab, &shared, "r.view.looks");
    apply(&mut shared, &made);
    let made = act(&mut tab, &shared, "r.view.looks");
    refused(&mut shared, &made, "r on a set marked for removal");
    // a set only the document adds, taken back out
    let mut shared = fixture::padnoir::shared();
    let done = shared.change(Change::new(
        "draftset",
        Edit::FontSet {
            frit: "draftset".to_owned(),
            edit: FontSetEdit::Keep("source=font:Terminus\n".to_owned()),
        },
    ));
    assert!(done.is_ok(), "{done:?}");
    let mut tab = on(&shared, |i| *i == Item::FontSet("draftset".to_owned()));
    let made = act(&mut tab, &shared, "r.view.looks");
    refused(&mut shared, &made, "r on a set the document adds");
}

#[test]
fn r_on_a_removed_color_scheme_that_the_document_refuses_says_why() {
    let mut shared = fixture::padnoir::shared();
    let mut tab = on(
        &shared,
        |i| matches!(i, Item::Scheme(s) if schemes::kind(&shared, s) == Kind::Own),
    );
    let Some(Item::Scheme(s)) = tab.highlighted(&shared) else {
        panic!("no scheme of your own");
    };
    let made = act(&mut tab, &shared, "r.view.resources");
    let [Command::Request(Request::Ask { then, .. })] = made.as_slice() else {
        panic!("r asks nothing: {made:?}");
    };
    let made = tab.update(&shared, then.clone());
    apply(&mut shared, &made);
    assert!(
        schemes::removed(&shared, &schemes::name(&shared, &s)),
        "the scheme is not marked"
    );
    let made = act(&mut tab, &shared, "r.view.resources");
    refused(&mut shared, &made, "r on a removed scheme");
}

#[test]
fn n_on_a_look_that_the_document_refuses_says_why() {
    let mut shared = fixture::padnoir::shared();
    let mut tab = on(
        &shared,
        |i| matches!(i, Item::Look(n) if vtium_config_tab_looks::list::builtin(n).is_none()),
    );
    let made = act(&mut tab, &shared, "n.view.looks");
    refused(&mut shared, &made, "n on a look");
}

/// `c` on a look, and Enter on the copy's name, whose change the document
/// refuses: the message line says why, not that the copy was made.
#[test]
fn a_look_s_copy_that_the_document_refuses_says_why() {
    let mut shared = fixture::padnoir::shared();
    let look = common::own_look(&shared).name;
    let mut tab = on(&shared, |i| *i == Item::Look(look.clone()));
    act(&mut tab, &shared, set_name::COPY);
    let made = act(&mut tab, &shared, "enter.typing");
    refused(&mut shared, &made, "c on a look");
}

/// `c` and F2 on a font set, and Enter on the typed name, whose change the
/// document refuses: the message line says why.
#[test]
fn a_font_set_s_copy_and_rename_that_the_document_refuses_say_why() {
    for (key, what) in [(set_name::COPY, "c"), (set_name::RENAME, "F2")] {
        let mut shared = fixture::padnoir::shared();
        let mut tab = on(&shared, |i| *i == Item::FontSet("proof".to_owned()));
        act(&mut tab, &shared, key);
        if key == set_name::RENAME {
            type_in(&mut tab, &shared, "char.typing", "proof-two");
        }
        let made = act(&mut tab, &shared, "enter.typing");
        refused(&mut shared, &made, &format!("{what} on a font set"));
    }
}

/// Edit on a font set of your own, a change to box drawing, and the last
/// row, whose change the document refuses: the message line says why.
#[test]
fn a_font_set_s_edit_that_the_document_refuses_says_why() {
    let mut shared = fixture::padnoir::shared();
    let mut tab = on(&shared, |i| *i == Item::FontSet("proof".to_owned()));
    act(&mut tab, &shared, set_name::EDIT);
    screen(&tab, &shared, 100, 30, true);
    act(&mut tab, &shared, "home.layer.new-frit");
    common::repeat(&mut tab, &shared, "down.layer.new-frit", Field::Box.row());
    act(&mut tab, &shared, "list.system-fonts");
    act(&mut tab, &shared, "end.layer.list");
    act(&mut tab, &shared, "enter.layer.list");
    act(&mut tab, &shared, "end.layer.new-frit");
    let made = act(&mut tab, &shared, "enter.layer.new-frit");
    refused(&mut shared, &made, "the form's last row on Edit");
}
