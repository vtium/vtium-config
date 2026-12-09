//! Behaviours of the old TUI's Looks view that the rebuilt Looks tab
//! keeps and that no other test checked: a font set only the draft adds
//! is marked in the list, a look's own value that the usual choices lack
//! is its line's current choice and Left and Right step from it, No filter
//! on a look's card writes `vtlook = default` where vtium.conf sets
//! another vtlook, the look `default` is used by each terminal that names
//! no look, Space asks before it deactivates the pointer theme that
//! vtium.conf's top level names, and `r` refuses to remove a font set of
//! vtium's catalog, as `remove-frit` does.
//!
//! References:
//! - ADR-1403 D11, "The list box": a line's choices, the look's own value among them.
//! - ADR-1205 D10: a look's palette, vtlook and pointer theme, and vtium.conf's top level that a look without its own inherits.
//! - ADR-1403 D5: a head names its look, and one that names a look with no section draws the default look.

mod common;

use common::{act, apply, go_to, machines, one_change, screen};
use vtium_config_core::document::{Change, ConfEdit, Edit, FontSetEdit};
use vtium_config_core::ui::{Command, Request, Shared};
use vtium_config_core::{commands, fixture, fontset};
use vtium_config_tab_looks::Looks;
use vtium_config_tab_looks::card::{self, Line};
use vtium_config_tab_looks::forms;
use vtium_config_tab_looks::list::{self, Item};
use vtium_config_tab_looks::words;
use vtium_config_widgets::tab::Choices;

/// The name of the first look on `shared`.
fn first_look(shared: &Shared) -> String {
    common::own_look(shared).name
}

/// Makes `edit` on `shared` as one change.
fn changed(shared: &mut Shared, edit: Edit) {
    let done = shared.change(Change::new("a change", edit));
    assert!(done.is_ok(), "{done:?}");
}

/// The tab, drawn once at 100×30, with the first look's card open on
/// `line`.
fn card_on(shared: &Shared, line: Line) -> Looks {
    let mut tab = Looks::new(true);
    screen(&tab, shared, 100, 30, true);
    go_to(
        &mut tab,
        shared,
        |i| matches!(i, Item::Look(n) if vtium_config_tab_looks::list::builtin(n).is_none()),
    );
    act(&mut tab, shared, "enter.view.looks");
    let at = Line::ALL.iter().position(|l| *l == line).unwrap_or(0);
    for _ in 0..at {
        act(&mut tab, shared, "down.layer.look");
    }
    screen(&tab, shared, 100, 30, true);
    tab
}

/// The text of every row `tab` draws on `shared` at 100×30.
fn drawn(tab: &Looks, shared: &Shared) -> Vec<String> {
    common::rows_of(&screen(tab, shared, 100, 30, true))
}

/// A font set that only the draft adds reads `new, not saved` beside its
/// name in the list, and an installed font set reads no such mark.
#[test]
fn a_font_set_only_the_draft_adds_is_marked_new_not_saved_in_the_list() {
    for (machine, build) in machines() {
        let mut shared = build();
        changed(
            &mut shared,
            Edit::FontSet {
                frit: "draftset".to_owned(),
                edit: FontSetEdit::Keep("source=font:Terminus\n".to_owned()),
            },
        );
        let mut tab = Looks::new(true);
        screen(&tab, &shared, 100, 30, true);
        go_to(&mut tab, &shared, |i| {
            *i == Item::FontSet("draftset".into())
        });
        let rows = drawn(&tab, &shared);
        let marked = format!("draftset · {}", words::NEW_NOT_SAVED);
        assert!(
            rows.iter().any(|r| r.contains(&marked)),
            "{machine}: {marked:?} in\n{}",
            rows.join("\n")
        );
        assert!(
            rows.iter()
                .filter(|r| r.contains(words::NEW_NOT_SAVED))
                .count()
                == 1,
            "{machine}: only the new set is marked\n{}",
            rows.join("\n")
        );
    }
}

/// A look's Color scheme line offers `custom`, the scheme made of
/// vtium.conf's `palette-*` keys, after the built-in schemes and before
/// the scheme files, as one of the usual choices; picking it writes
/// `palette = custom`.
///
/// References:
/// - ADR-1205 D10, "How a look picks a palette": a look's value names a
///   built-in palette, `custom`, or an active palette file.
#[test]
fn the_color_scheme_line_offers_custom_after_the_built_in_schemes() {
    for (machine, build) in machines() {
        let shared = build();
        let look = first_look(&shared);
        let shown = list::look(shared.document().text(), &look).expect("the look");
        let choices = card::choices(&shared, &shown, Line::Palette);
        let keeps: Vec<Option<String>> = (0..choices.count()).map(|i| choices.keep(i)).collect();
        let custom = keeps
            .iter()
            .position(|k| k.as_deref() == Some(vtium_settings::palette::CUSTOM));
        let built_in = shared.found.palettes.built_in.len();
        assert_eq!(custom, Some(built_in + 1), "{machine}: {keeps:?}");
        assert_eq!(
            choices.text(built_in + 1),
            vtium_settings::palette::CUSTOM,
            "{machine}"
        );
    }
}

/// A look whose color scheme is one the usual choices lack keeps it as
/// its own choice, the line's current one, named as the look's own; Left
/// then steps to the choice before it, as one change.
#[test]
fn a_value_the_usual_choices_lack_is_the_look_s_own_and_left_steps_from_it() {
    for (machine, build) in machines() {
        let mut shared = build();
        let look = first_look(&shared);
        changed(
            &mut shared,
            Edit::Conf(vec![ConfEdit::LookKey {
                name: look.clone(),
                key: "palette",
                value: Some("nonesuch".to_owned()),
            }]),
        );
        let shown = list::look(shared.document().text(), &look).expect("the look");
        let choices = card::choices(&shared, &shown, Line::Palette);
        let last = choices.count() - 1;
        assert_eq!(choices.current, Some(last), "{machine}");
        assert_eq!(
            choices.text(last),
            words::own_choice("nonesuch"),
            "{machine}"
        );
        assert_eq!(choices.keep(last).as_deref(), Some("nonesuch"));
        let mut tab = card_on(&shared, Line::Palette);
        let made = act(&mut tab, &shared, "left.layer.look");
        let change = one_change(&made);
        assert!(
            matches!(&change.edit, Edit::Conf(e) if matches!(e.as_slice(),
                [ConfEdit::LookKey { key: "palette", value, .. }] if *value == choices.keep(last - 1))),
            "{machine}: {change:?}"
        );
    }
}

/// Where vtium.conf's top level sets a vtlook, a look's vtlook line
/// offers vtium.conf's first, which leaves the look's own unset, and then
/// No filter, which writes `vtlook = default` so the look draws no filter
/// whatever the top level names.
#[test]
fn no_filter_on_a_card_where_vtium_conf_sets_a_vtlook_writes_vtlook_default() {
    for (machine, build) in machines() {
        let mut shared = build();
        changed(
            &mut shared,
            Edit::Conf(vec![ConfEdit::Top {
                key: "vtlook",
                value: Some("amber".to_owned()),
            }]),
        );
        let look = first_look(&shared);
        let shown = list::look(shared.document().text(), &look).expect("the look");
        let choices = card::choices(&shared, &shown, Line::Vtlook);
        assert_eq!(choices.text(0), words::from_conf("amber"), "{machine}");
        assert_eq!(choices.keep(0), None, "{machine}");
        let no_filter = (0..choices.count())
            .position(|i| choices.text(i) == words::NO_FILTER)
            .expect("No filter");
        assert_eq!(no_filter, 1, "{machine}: No filter follows vtium.conf's");
        assert_eq!(
            choices.keep(no_filter).as_deref(),
            Some(vtium_settings::vtlook::DEFAULT)
        );
        let mut tab = card_on(&shared, Line::Vtlook);
        act(&mut tab, &shared, "list.look-effects");
        let from = choices.current.unwrap_or(0);
        let (key, n) = if no_filter > from {
            ("down.layer.list", no_filter - from)
        } else {
            ("up.layer.list", from - no_filter)
        };
        for _ in 0..n {
            act(&mut tab, &shared, key);
        }
        let made = act(&mut tab, &shared, "enter.layer.list");
        let change = one_change(&made);
        assert!(
            matches!(&change.edit, Edit::Conf(e) if matches!(e.as_slice(),
                [ConfEdit::LookKey { key: "vtlook", value: Some(v), .. }] if v == vtium_settings::vtlook::DEFAULT)),
            "{machine}: {change:?}"
        );
        apply(&mut shared, &made);
        let after = list::look(shared.document().text(), &look).expect("the look");
        assert_eq!(
            card::choices(&shared, &after, Line::Vtlook).current,
            Some(no_filter)
        );
    }
}

/// A terminal that names no look draws the look `default`, so the look
/// `default` counts it among its users, and a look of another name does
/// not.
#[test]
fn the_look_default_is_used_by_each_terminal_that_names_no_look() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let text = shared.document().text().replacen(
        "[look big]",
        "[look default]\nfont-size = 9\n[look big]",
        1,
    );
    changed(&mut shared, Edit::Text(text));
    let text = shared.document().text();
    let heads = vtium_config_core::ops::heads_run(text);
    let lookless: Vec<String> = heads
        .iter()
        .filter(|h| !text.contains(&format!("[head {}]\nlook", h.name)))
        .map(|h| h.name.clone())
        .collect();
    assert!(
        !lookless.is_empty(),
        "the fixture has a terminal with no look"
    );
    let users = list::users(text, "default");
    for head in &lookless {
        assert!(users.contains(head), "{head} in {users:?}");
    }
    for head in list::users(text, "big") {
        assert!(!users.contains(&head), "{head} names big");
    }
}

/// Space on the pointer theme that vtium.conf's top level names asks
/// first, since every look that names no other draws it, and changes
/// nothing until the yes.
#[test]
fn space_on_the_pointer_theme_vtium_conf_names_asks_first() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let path = shared.found.pointers[0].path.display().to_string();
    changed(
        &mut shared,
        Edit::Conf(vec![ConfEdit::Top {
            key: "pointer-theme",
            value: Some(path),
        }]),
    );
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    go_to(&mut tab, &shared, |i| *i == Item::Pointer(0));
    let name = Item::Pointer(0).name(&shared);
    let made = act(&mut tab, &shared, "space.view.resources");
    match made.as_slice() {
        [Command::Request(Request::Ask { question, .. })] => {
            assert_eq!(*question, forms::words::deactivate_question(&name, &[None]))
        }
        other => panic!("Space asks first: {other:?}"),
    }
}

/// `r` on a font set only the draft adds takes it back out of the
/// configuration, as one change, and the list no longer shows it; `r` on
/// the name of a font built into vtium changes nothing and says why.
#[test]
fn r_takes_a_draft_s_new_font_set_back_out_and_refuses_a_built_in_font() {
    for (machine, build) in machines() {
        let mut shared = build();
        changed(
            &mut shared,
            Edit::FontSet {
                frit: "draftset".to_owned(),
                edit: FontSetEdit::Keep("source=font:Terminus\n".to_owned()),
            },
        );
        let mut tab = Looks::new(true);
        screen(&tab, &shared, 100, 30, true);
        go_to(&mut tab, &shared, |i| {
            *i == Item::FontSet("draftset".into())
        });
        let made = act(&mut tab, &shared, "r.view.looks");
        assert!(
            matches!(&one_change(&made).edit,
                Edit::FontSet { frit, edit: FontSetEdit::Forget } if frit == "draftset"),
            "{machine}: {made:?}"
        );
        assert!(
            made.iter().any(|c| matches!(c,
                Command::Change(vtium_config_core::ui::Change::Say(m))
                    if m.line == forms::words::new_set_taken_back("draftset"))),
            "{machine}: {made:?}"
        );
        apply(&mut shared, &made);
        assert!(!list::font_sets(&shared).contains(&"draftset".to_owned()));
        for built_in in vtium_font_helper::frit::RESERVED {
            let made = forms::remove::font_set(&shared, built_in);
            match made.as_slice() {
                [Command::Change(vtium_config_core::ui::Change::Say(m))] => assert_eq!(
                    m.line,
                    commands::removal_refusal(fontset::frits_dir(&shared), built_in)
                        .expect("remove-frit refuses a built-in font"),
                    "{machine}"
                ),
                other => panic!("{machine}: {built_in}: {other:?}"),
            }
        }
    }
}

/// `r` on a font set of vtium's catalog, which a category folder of the
/// font sets' directory holds, changes nothing, and the message line says
/// why in the words `remove-frit` refuses the set in. A save would remove
/// nothing, since an install removes a font set only from the font sets'
/// directory itself.
///
/// References:
/// - ADR-1403 D8, "Every font set change is kept at once": the changes vtium-config refuses.
#[test]
fn r_refuses_a_font_set_of_the_catalog_in_the_words_remove_frit_refuses_it_in() {
    let mut shared = fixture::fresh::shared();
    let name = "cullet-mono";
    let frits = fontset::frits_dir(&shared)
        .expect("the fresh machine's font sets' directory")
        .to_owned();
    let why = commands::removal_refusal(Some(&frits), name).expect("remove-frit refuses the set");
    let before = shared.document().content().clone();
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    go_to(&mut tab, &shared, |i| *i == Item::FontSet(name.into()));
    let made = act(&mut tab, &shared, "r.view.looks");
    match made.as_slice() {
        [Command::Change(vtium_config_core::ui::Change::Say(m))] => assert_eq!(m.line, why),
        other => panic!("r on {name} says why and changes nothing: {other:?}"),
    }
    apply(&mut shared, &made);
    assert_eq!(shared.document().content(), &before);
}
