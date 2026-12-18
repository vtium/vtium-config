//! The built-in looks on the Looks tab, a look whose font set has a
//! partial layer stack, and a look's smallest character cell: the three
//! built-in looks first in the list and marked so, a `[look default]`
//! section shown as adjusting the built-in look, neither delete nor
//! rename on one, Copy making a look of the person's own from a look, the
//! mark of a partial stack that leaves the look in the draft, and the
//! card's `min-cell` line.
//!
//! References:
//! - ADR-1204 D16: the built-in looks, the protected names and the partial stack.
//! - ADR-1304 D7: `min-cell`, the cell a look's font needs.

mod common;

use common::{act, apply, go_to, machines, one_change, rows_of, screen, type_in};

use vtium_config_core::document::{Change, ConfEdit, Edit, FontSetEdit};
use vtium_config_core::ui::{Change as UiChange, Command, Request, Shared};
use vtium_config_tab_looks::card::{self, Line};
use vtium_config_tab_looks::forms::words as form_words;
use vtium_config_tab_looks::list::{self, Item};
use vtium_config_tab_looks::{CardOpen, Looks, words};
use vtium_config_widgets::tab::Tab;
use vtium_settings::looks::BUILTIN_LOOKS;

/// What the message line says among `commands`.
fn said(commands: &[Command]) -> Vec<String> {
    commands
        .iter()
        .filter_map(|c| match c {
            Command::Change(UiChange::Say(m)) => Some(m.line.clone()),
            _ => None,
        })
        .collect()
}

/// Whether `commands` change the document or ask a question.
fn acts(commands: &[Command]) -> bool {
    commands.iter().any(|c| {
        matches!(
            c,
            Command::Change(UiChange::Document(_)) | Command::Request(Request::Ask { .. })
        )
    })
}

/// The tab drawn once at 100×30, with the look `name` highlighted.
fn on_look(shared: &Shared, name: &str) -> Looks {
    let mut tab = Looks::new(true);
    screen(&tab, shared, 100, 30, true);
    go_to(&mut tab, shared, |i| *i == Item::Look(name.to_owned()));
    tab
}

/// The tab with the card of the look `name` open on the line `line`.
fn card_of(shared: &Shared, name: &str, line: Line) -> Looks {
    let mut tab = on_look(shared, name);
    act(&mut tab, shared, "enter.view.looks");
    common::card_line(&mut tab, shared, line);
    tab
}

/// `shared` with the change `edit` made, under the name `name`.
fn changed(mut shared: Shared, name: &str, edit: Edit) -> Shared {
    let done = shared.change(Change::new(name, edit));
    assert!(done.is_ok(), "{done:?}");
    shared
}

/// The row of the list drawn at 100×30 that names the look `name`.
fn row_of(tab: &Looks, shared: &Shared, name: &str) -> String {
    rows_of(&screen(tab, shared, 100, 30, true))
        .into_iter()
        .find(|r| {
            r.get(..34)
                .unwrap_or(r)
                .trim_start()
                .split(' ')
                .next()
                .is_some_and(|w| w == name)
        })
        .unwrap_or_default()
}

// The look this console draws comes first, then the configuration's own
// looks, then the built-in looks, each marked built in, and the section's
// line ends the looks.
#[test]
fn the_built_in_looks_come_after_the_own_looks_marked_built_in() {
    for (machine, build) in machines() {
        let shared = build();
        let items = list::items(&shared);
        let section = items
            .iter()
            .position(|i| *i == Item::Section)
            .expect("the section's line");
        let last: Vec<Item> = items
            .get(section.saturating_sub(3)..section)
            .unwrap_or_default()
            .to_vec();
        let want: Vec<Item> = BUILTIN_LOOKS
            .iter()
            .map(|n| Item::Look((*n).to_owned()))
            .collect();
        assert_eq!(last, want, "{machine}");
        // the configuration's own looks come before them
        assert!(
            matches!(items.first(), Some(Item::Look(n)) if list::builtin(n).is_none()),
            "{machine}: {items:?}"
        );
        let tab = Looks::new(true);
        for name in BUILTIN_LOOKS {
            let row = row_of(&tab, &shared, name);
            assert!(row.contains(words::BUILT_IN), "{machine}: {row:?}");
        }
    }
}

#[test]
fn a_look_default_section_adjusts_the_built_in_look() {
    let shared = changed(
        vtium_config_core::fixture::padnoir::shared(),
        "look default",
        Edit::Conf(vec![ConfEdit::LookAdd {
            name: "default".to_owned(),
            keys: vec![("font-size", "9".to_owned())],
            vtlook: None,
        }]),
    );
    let items = list::items(&shared);
    let defaults = items
        .iter()
        .filter(|i| **i == Item::Look("default".to_owned()))
        .count();
    assert_eq!(defaults, 1, "{items:?}");
    let look = list::look(shared.document().text(), "default").unwrap_or_default();
    assert_eq!(look.size.as_deref(), Some("9"));
    let row = row_of(&Looks::new(true), &shared, "default");
    assert!(row.contains(words::BUILT_IN_ADJUSTED), "{row:?}");
}

#[test]
fn a_built_in_look_is_neither_deleted_nor_renamed() {
    for (machine, build) in machines() {
        let shared = build();
        for name in BUILTIN_LOOKS {
            let mut tab = on_look(&shared, name);
            let made = act(&mut tab, &shared, "r.view.looks");
            assert!(!acts(&made), "{machine} {name}: {made:?}");
            assert_eq!(
                said(&made),
                [form_words::cannot_delete_built_in(name)],
                "{machine}"
            );
            let mut tab = card_of(&shared, name, Line::Name);
            let made = act(&mut tab, &shared, "enter.layer.look");
            assert!(!acts(&made), "{machine} {name}: {made:?}");
            assert_eq!(said(&made), [words::cannot_rename_built_in(name)]);
            assert_eq!(tab.node(), "looks.look", "{machine} {name}");
            // F2 in the list says the same, and opens no name to type
            let mut tab = on_look(&shared, name);
            let made = act(&mut tab, &shared, "f2.view.looks");
            assert!(!acts(&made), "{machine} {name}: {made:?}");
            assert_eq!(said(&made), [words::cannot_rename_built_in(name)]);
            assert_eq!(tab.node(), "looks", "{machine} {name}");
        }
    }
}

/// F2 on a look of your own lets the person type its new name, and Enter
/// renames it with the change the card's Name line makes: each display
/// group that named the old name names the new one. A name the document
/// refuses stays typed, and the message line says why (the UI spec's
/// Looks page, "How do I rename a look?").
#[test]
fn f2_renames_a_look_with_the_display_groups_that_use_it() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = on_look(&shared, "big");
    let offered = act(&mut tab, &shared, "f2.view.looks");
    assert!(!acts(&offered), "{offered:?}");
    assert_eq!(said(&offered), [form_words::type_look_rename("big")]);
    assert_eq!(tab.node(), "looks.font-set-name");
    type_in(&mut tab, &shared, "char.typing", "default");
    let refused = act(&mut tab, &shared, "enter.typing");
    assert!(!acts(&refused), "{refused:?}");
    assert_eq!(said(&refused), [words::name_is_built_in("default")]);
    type_in(&mut tab, &shared, "char.typing", "huge");
    let made = act(&mut tab, &shared, "enter.typing");
    let change = one_change(&made);
    assert!(
        matches!(&change.edit, Edit::Conf(e) if matches!(e.as_slice(),
            [ConfEdit::LookRename { name, new }] if name == "big" && new == "huge")),
        "{change:?}"
    );
    assert_eq!(tab.node(), "looks");
    apply(&mut shared, &made);
    let text = shared.document().text();
    assert!(list::look(text, "big").is_none(), "{text}");
    assert_eq!(list::users(text, "huge"), ["desk"], "{text}");
}

#[test]
fn copy_makes_a_look_of_your_own_from_a_built_in_look() {
    for (machine, build) in machines() {
        let mut shared = build();
        let mut tab = on_look(&shared, "vt-console");
        // c offers the copy's name, and Enter makes the copy
        let offered = act(&mut tab, &shared, "c.view.looks");
        assert!(!acts(&offered), "{machine}: {offered:?}");
        let made = act(&mut tab, &shared, "enter.typing");
        let change = one_change(&made);
        assert!(
            matches!(&change.edit, Edit::Conf(e) if matches!(e.as_slice(),
            [ConfEdit::LookAdd { name, keys, vtlook: None }]
                if name == "vt-console-copy" && keys == &[("font-name", "terminus".to_owned())])),
            "{machine}: {change:?}"
        );
        assert_eq!(
            said(&made),
            [vtium_config_core::look::words::copied(
                "vt-console",
                "vt-console-copy"
            )]
        );
        assert_eq!(tab.node(), "looks.look", "{machine}");
        apply(&mut shared, &made);
        let copy = list::look(shared.document().text(), "vt-console-copy");
        assert!(
            copy.as_ref().is_some_and(|l| l.builtin.is_none()),
            "{machine}: {copy:?}"
        );
        // a second copy takes the next free name
        act(&mut tab, &shared, "esc.layer.look");
        go_to(&mut tab, &shared, |i| *i == Item::Look("vt-console".into()));
        act(&mut tab, &shared, "c.view.looks");
        let made = act(&mut tab, &shared, "enter.typing");
        assert!(
            matches!(&one_change(&made).edit, Edit::Conf(e) if matches!(e.as_slice(),
            [ConfEdit::LookAdd { name, .. }] if name == "vt-console-copy-2")),
            "{machine}: {made:?}"
        );
    }
}

/// The copy of a look takes the name the person types, as one change
/// made on Enter, and a name another look has is refused with the name
/// still typed (the UI spec's Looks page, "How do I copy a look?").
#[test]
fn a_look_s_copy_is_made_on_enter_under_the_name_typed_as_one_change() {
    let shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = on_look(&shared, "big");
    act(&mut tab, &shared, "c.view.looks");
    type_in(&mut tab, &shared, "char.typing", "big");
    let refused = act(&mut tab, &shared, "enter.typing");
    assert!(!acts(&refused), "{refused:?}");
    assert_eq!(
        said(&refused),
        [vtium_config_core::look::words::look_taken("big")]
    );
    type_in(&mut tab, &shared, "char.typing", "huge");
    let made = act(&mut tab, &shared, "enter.typing");
    let change = one_change(&made);
    assert!(
        matches!(&change.edit, Edit::Conf(e) if matches!(e.first(),
            Some(ConfEdit::LookAdd { name, .. }) if name == "huge")),
        "{change:?}"
    );
    assert_eq!(
        said(&made),
        [vtium_config_core::look::words::copied("big", "huge")]
    );
}

#[test]
fn copy_of_a_look_keeps_its_own_keys() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = on_look(&shared, "big");
    act(&mut tab, &shared, "c.view.looks");
    let made = act(&mut tab, &shared, "enter.typing");
    apply(&mut shared, &made);
    let copy = list::look(shared.document().text(), "big-copy").unwrap_or_default();
    let big = list::look(shared.document().text(), "big").unwrap_or_default();
    assert_eq!(
        (copy.font_set, copy.size),
        (big.font_set, big.size),
        "{}",
        shared.document().text()
    );
}

// A key set on a built-in look goes into a copy of the person's own, as
// `look set` does (fonts-and-looks.md, decision 10), and the built-in look
// stays listed once, as it was.
#[test]
fn a_key_set_on_a_built_in_look_goes_into_a_copy() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = card_of(&shared, "builtin", Line::Size);
    let made = act(&mut tab, &shared, "right.layer.look");
    let change = one_change(&made);
    assert!(
        matches!(&change.edit, Edit::Conf(e) if matches!(e.as_slice(),
        [ConfEdit::BuiltInLookKey { name, key: "font-size", value: Some(_), .. }]
            if name == "builtin")),
        "{change:?}"
    );
    apply(&mut shared, &made);
    let text = shared.document().text().to_owned();
    assert!(text.contains("[look builtin-2]"), "{text}");
    assert!(!text.contains("[look builtin]"), "{text}");
    let items = list::items(&shared);
    assert_eq!(
        items
            .iter()
            .filter(|i| **i == Item::Look("builtin".to_owned()))
            .count(),
        1,
        "{items:?}"
    );
    // a key the look leaves unset with no section makes no change
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = card_of(&shared, "vt-console", Line::Size);
    let made = act(&mut tab, &shared, "left.layer.look");
    assert!(!acts(&made), "{made:?}");
    let _ = &mut shared;
}

// A change to a built-in look from its card goes into a copy, and the card
// shows the copy, so it shows the change; Undo takes the copy away, and the
// card shows the built-in look again.
#[test]
fn the_card_follows_the_copy_and_comes_back_on_undo() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = card_of(&shared, "builtin", Line::Size);
    let made = act(&mut tab, &shared, "right.layer.look");
    apply(&mut shared, &made);
    assert_eq!(tab.card().map(|c| c.name.as_str()), Some("builtin-2"));
    let undone = shared.documents.undo();
    assert!(undone.is_ok(), "{undone:?}");
    act(&mut tab, &shared, "down.layer.look");
    assert_eq!(tab.card().map(|c| c.name.as_str()), Some("builtin"));
    assert_eq!(tab.node(), "looks.look");
}

#[test]
fn the_delete_question_names_the_default_look_for_every_look() {
    let q = form_words::delete_question("default", &["desk".to_owned()]);
    assert_eq!(
        q,
        "Delete the look default? The display group desk then uses the default look."
    );
}

/// The padnoir machine with the font set `stacked`, whose layers are
/// `layers`, and the look `big` naming it.
fn stacked(layers: &str) -> Shared {
    let shared = changed(
        vtium_config_core::fixture::padnoir::shared(),
        "font set stacked",
        Edit::FontSet {
            frit: "stacked".to_owned(),
            edit: FontSetEdit::Keep(format!("source=builtin:vtium-builtin\n{layers}")),
        },
    );
    changed(
        shared,
        "font-name = stacked in big",
        Edit::Conf(vec![ConfEdit::LookKey {
            name: "big".to_owned(),
            key: "font-name",
            value: Some("stacked".to_owned()),
        }]),
    )
}

#[test]
fn a_look_whose_stack_is_partial_is_marked_and_stays_in_the_draft() {
    let shared = stacked("layer=cjk-jp\n");
    let tab = Looks::new(true);
    let row = row_of(&tab, &shared, "big");
    assert!(
        row.contains(&words::partial_mark(&["cjk-jp".to_owned()])),
        "{row:?}"
    );
    // the draft keeps the look as it is, so Save installs it
    let big = list::look(shared.document().text(), "big").unwrap_or_default();
    assert_eq!(big.font_set.as_deref(), Some("stacked"));
    // F1 on the look says how to complete the stack
    let mut tab = on_look(&shared, "big");
    act(&mut tab, &shared, "down.view");
    act(&mut tab, &shared, "up.view");
    let text = tab.full_text(&shared).unwrap_or_default();
    assert!(
        text.contains(&words::partial_stack(&["cjk-jp".to_owned()])),
        "{text}"
    );
    // a stack with unifont after its CJK layer is complete
    let shared = stacked("layer=cjk-jp\nlayer=unifont\n");
    let row = row_of(&Looks::new(true), &shared, "big");
    assert!(
        !row.contains(&words::partial_mark(&["cjk-jp".to_owned()])),
        "{row:?}"
    );
}

// A set that names two CJK layers with no unifont after either is marked
// with both, and F1 says to add unifont after the last of them, as
// check-config's note does; a unifont layer between them leaves only the
// later one partial.
//
// References:
// - ADR-1204 D16, "Looks people write": vtium-config marks a partial
//   stack in the same words as check-config's note.
#[test]
fn the_partial_mark_and_advice_name_every_cjk_layer_no_unifont_follows() {
    let rows: [(&str, &[&str]); 2] = [
        ("layer=cjk-jp\nlayer=cjk-kr\n", &["cjk-jp", "cjk-kr"]),
        ("layer=cjk-jp\nlayer=unifont\nlayer=cjk-kr\n", &["cjk-kr"]),
    ];
    for (layers, partial) in rows {
        let partial: Vec<String> = partial.iter().map(|&l| l.to_owned()).collect();
        let shared = stacked(layers);
        // the list's column may cut the mark short, so read it whole
        let big = list::look(shared.document().text(), "big").unwrap_or_default();
        let mark = list::look_mark(&shared, &big, None, None).unwrap_or_default();
        assert_eq!(mark, words::partial_mark(&partial), "{layers}");
        let mut tab = on_look(&shared, "big");
        act(&mut tab, &shared, "down.view");
        act(&mut tab, &shared, "up.view");
        let text = tab.full_text(&shared).unwrap_or_default();
        assert!(
            text.contains(&words::partial_stack(&partial)),
            "{layers}: {text}"
        );
    }
}

#[test]
fn the_card_steps_and_types_the_smallest_cell() {
    for (machine, build) in machines() {
        let mut shared = build();
        let name = list::looks(shared.document().text())
            .into_iter()
            .find(|l| l.builtin.is_none())
            .map(|l| l.name)
            .unwrap_or_default();
        let mut tab = card_of(&shared, &name, Line::MinCell);
        let look = list::look(shared.document().text(), &name).unwrap_or_default();
        assert_eq!(card::shown(&shared, &look, Line::MinCell), "any");
        let made = act(&mut tab, &shared, "right.layer.look");
        assert!(
            matches!(&one_change(&made).edit, Edit::Conf(e) if matches!(e.as_slice(),
            [ConfEdit::LookKey { key: "min-cell", value: Some(v), .. }] if v == "8x16")),
            "{machine}: {made:?}"
        );
        apply(&mut shared, &made);
        let look = list::look(shared.document().text(), &name).unwrap_or_default();
        assert_eq!(look.min_cell.as_deref(), Some("8x16"), "{machine}");
        // F1 on the line gives the key's help text
        let text = tab.full_text(&shared).unwrap_or_default();
        let first = vtium_settings::keys::MIN_CELL
            .paragraphs()
            .next()
            .unwrap_or_default();
        assert!(text.contains(first), "{machine}: {text}");
        // Enter types it; a bad size stays typed with the reason
        act(&mut tab, &shared, "enter.layer.look");
        assert_eq!(tab.node(), "looks.look.typing", "{machine}");
        assert!(matches!(
            tab.card().map(|c| &c.open),
            Some(CardOpen::Cell(t)) if t == "8x16"
        ));
        for _ in 0.."8x16".len() {
            act(&mut tab, &shared, "backspace.typing");
        }
        type_in(&mut tab, &shared, "char.typing", "big");
        let made = act(&mut tab, &shared, "enter.typing");
        assert!(!acts(&made), "{machine}: {made:?}");
        assert_eq!(said(&made), [words::not_a_cell("big")], "{machine}");
        for _ in 0.."big".len() {
            act(&mut tab, &shared, "backspace.typing");
        }
        type_in(&mut tab, &shared, "char.typing", "10x20");
        let made = act(&mut tab, &shared, "enter.typing");
        assert!(
            matches!(&one_change(&made).edit, Edit::Conf(e) if matches!(e.as_slice(),
            [ConfEdit::LookKey { key: "min-cell", value: Some(v), .. }] if v == "10x20")),
            "{machine}: {made:?}"
        );
        apply(&mut shared, &made);
        assert_eq!(tab.node(), "looks.look", "{machine}");
        // `any` unsets the key
        act(&mut tab, &shared, "enter.layer.look");
        for _ in 0.."10x20".len() {
            act(&mut tab, &shared, "backspace.typing");
        }
        type_in(&mut tab, &shared, "char.typing", "any");
        let made = act(&mut tab, &shared, "enter.typing");
        assert!(
            matches!(&one_change(&made).edit, Edit::Conf(e) if matches!(e.as_slice(),
            [ConfEdit::LookKey { key: "min-cell", value: None, .. }])),
            "{machine}: {made:?}"
        );
    }
}

#[test]
fn the_tab_opens_on_the_configuration_s_own_look_else_on_default() {
    let shared = vtium_config_core::fixture::padnoir::shared();
    let tab = Looks::new(true);
    assert_eq!(tab.highlighted(&shared), Some(Item::Look("big".to_owned())));
    let shared = changed(
        vtium_config_core::fixture::padnoir::shared(),
        "no look",
        Edit::Text("version = 1\n".to_owned()),
    );
    let tab = Looks::new(true);
    assert_eq!(
        tab.highlighted(&shared),
        Some(Item::Look("default".to_owned()))
    );
}

#[test]
fn a_look_of_your_own_cannot_take_a_built_in_look_s_name() {
    let shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = card_of(&shared, "big", Line::Name);
    act(&mut tab, &shared, "enter.layer.look");
    for _ in 0.."big".len() {
        act(&mut tab, &shared, "backspace.typing");
    }
    type_in(&mut tab, &shared, "char.typing", "vt-console");
    let made = act(&mut tab, &shared, "enter.typing");
    assert!(!acts(&made), "{made:?}");
    assert_eq!(said(&made), [words::name_is_built_in("vt-console")]);
    assert_eq!(tab.node(), "looks.look.typing");
}

#[test]
fn editing_the_inherited_set_of_default_copies_the_look_and_set_together() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let text = format!("font-name = proof\n{}", shared.document().text());
    shared = changed(shared, "use proof", Edit::Text(text));
    let before = shared.document().content().clone();
    let mut tab = card_of(&shared, "default", Line::FontSet);
    act(&mut tab, &shared, "e.layer.look");
    let name = tab.form().unwrap().frit.name();
    act(&mut tab, &shared, "end.layer.new-frit");
    let made = act(&mut tab, &shared, "enter.layer.new-frit");
    one_change(&made);
    apply(&mut shared, &made);
    assert_eq!(tab.card().unwrap().name, "default-2");
    assert_eq!(
        list::look(shared.document().text(), "default-2")
            .unwrap()
            .font_set,
        Some(name)
    );
    shared.undo();
    assert_eq!(shared.document().content(), &before);
}

#[test]
fn compiled_roles_use_the_looks_own_sources_even_without_a_catalog() {
    for name in BUILTIN_LOOKS {
        let mut shared = changed(
            vtium_config_core::fixture::padnoir::shared(),
            "clear",
            Edit::Text(String::new()),
        );
        let mut tab = card_of(&shared, name, Line::FontSet);
        act(&mut tab, &shared, "e.layer.look");
        let form = tab.form().unwrap_or_else(|| panic!("no editor for {name}"));
        assert_eq!(form.editing, None);
        let set = &form.frit;
        let text = set.text.as_ref().unwrap();
        assert_eq!(set.bold.is_some(), name != "builtin");
        assert_eq!(set.fallback.is_some(), name != "builtin");
        assert_eq!(set.symbols.is_some(), name == "default");
        assert_eq!(set.emoji.is_some(), name == "default");
        match name {
            "builtin" => assert_eq!(text.lines, ["source=builtin:vtium-builtin"]),
            "vt-console" => assert_eq!(
                text.lines
                    .iter()
                    .filter(|l| l.starts_with("strike="))
                    .count(),
                8
            ),
            _ => {
                let bitmap = option_env!("VTIUM_DEFAULT_FONT") == Some("terminus");
                assert_eq!(text.lines[0].starts_with("source=bdf:"), bitmap);
                let icons = &set.symbols.as_ref().unwrap().lines;
                assert!(icons.iter().any(|l| l.contains("Symbols Nerd Font Mono")));
                assert!(icons.iter().any(|l| l.contains("CulletMono-Bold")));
                assert!(
                    !set.bold
                        .as_ref()
                        .unwrap()
                        .lines
                        .iter()
                        .any(|l| l.starts_with("cover="))
                );
            }
        }
        let copy = set.name();
        let original = set.text();
        let icons = set.symbols.clone();
        act(&mut tab, &shared, "end.layer.new-frit");
        let made = act(&mut tab, &shared, "enter.layer.new-frit");
        one_change(&made);
        apply(&mut shared, &made);
        let again = vtium_config_tab_looks::forms::set_read::read(&shared, &copy).unwrap();
        assert_eq!(again.text(), original);
        assert_eq!(again.symbols, icons);
    }
}

#[test]
fn a_size_change_keeps_the_compiled_roles_available_to_the_copy() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = card_of(&shared, "default", Line::Size);
    let made = act(&mut tab, &shared, "right.layer.look");
    apply(&mut shared, &made);
    assert_eq!(tab.card().unwrap().name, "default-2");
    act(&mut tab, &shared, "e.layer.look");
    let form = tab.form().expect("the copy inherits the default font set");
    assert!(form.frit.symbols.is_some() && form.frit.emoji.is_some());
}
