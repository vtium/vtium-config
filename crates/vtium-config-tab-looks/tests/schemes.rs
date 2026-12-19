//! A color scheme's New, Copy, Edit, Rename and Remove on the Looks tab,
//! driven through its `Tab` methods on the screen map's machine and the
//! large one, with each screen drawn at 100×30 and 80×25: each act that
//! changes the document is one change, which Undo takes back; a bad or
//! taken name is refused with the reason; Remove asks once and names the
//! looks; Edit on a shipped scheme copies it first; a built-in or shipped
//! scheme cannot be renamed or removed, and the key says why; and the
//! card's color scheme line offers the schemes the document adds.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet's note on color schemes.
//! - ADR-1205 D10, "Where palette files live": a scheme of the person's own and its name rule.

mod common;

use common::{SIZES, act, apply, go_to, machines, one_change, screen, type_in};
use vtium_config_core::batch::Change as Batch;
use vtium_config_core::document::{Change, ConfEdit, Edit};
use vtium_config_core::drafts::FritEdit;
use vtium_config_core::ui::{Action, Change as UiChange, Command, Request, Shared};
use vtium_config_tab_looks::Looks;
use vtium_config_tab_looks::card::{self, Line};
use vtium_config_tab_looks::forms;
use vtium_config_tab_looks::list::{self, Item, Scheme};
use vtium_config_tab_looks::schemes::{self, Kind};
use vtium_config_tab_looks::words;
use vtium_config_widgets::canvas;
use vtium_config_widgets::tab::Tab;

/// The message lines `commands` put on the message line.
fn said(commands: &[Command]) -> Vec<String> {
    commands
        .iter()
        .filter_map(|c| match c {
            Command::Change(UiChange::Say(m)) => Some(m.line.clone()),
            _ => None,
        })
        .collect()
}

/// The question `commands` ask, and the action its yes hands back.
fn asked(commands: &[Command]) -> (String, Action) {
    match commands {
        [Command::Request(Request::Ask { question, then })] => (question.clone(), then.clone()),
        _ => panic!("not one question: {commands:?}"),
    }
}

/// Each line `commands` say or ask fits the message line at 80 columns.
fn fits(commands: &[Command]) {
    for c in commands {
        let line = match c {
            Command::Change(UiChange::Say(m)) => &m.line,
            Command::Request(Request::Ask { question, .. }) => question,
            _ => continue,
        };
        // The frame draws a message one column in and cuts it at the
        // width less one, so an 80-column screen shows 79 cells of it.
        assert!(
            canvas::cells(line) <= 79,
            "longer than the 79 cells an 80-column message line shows: {line:?}"
        );
    }
}

/// Whether `s` comes from `kind` on `shared`.
fn of_kind(shared: &Shared, s: &Item, kind: Kind) -> bool {
    matches!(s, Item::Scheme(s) if schemes::kind(shared, s) == kind)
}

/// The tab drawn at both sizes, with the first scheme of `kind`
/// highlighted; and that scheme's name.
fn on(shared: &Shared, kind: Kind) -> (Looks, String) {
    let mut tab = Looks::new(true);
    screen(&tab, shared, 100, 30, true);
    go_to(&mut tab, shared, |i| of_kind(shared, i, kind));
    for (w, h) in SIZES {
        screen(&tab, shared, w, h, true);
    }
    assert_eq!(tab.node(), "looks-resources");
    let Some(Item::Scheme(s)) = tab.highlighted(shared) else {
        panic!("no scheme of {kind:?}");
    };
    (tab, schemes::name(shared, &s))
}

/// Deletes the name the form offers and types `name` in its place.
fn retype(tab: &mut Looks, shared: &Shared, name: &str) {
    for _ in 0..80 {
        act(tab, shared, "backspace.typing");
    }
    type_in(tab, shared, "char.typing", name);
}

/// The text of the scheme's name being typed, `None` when no name is.
fn typed(tab: &Looks) -> Option<String> {
    match tab.scheme_form()? {
        forms::scheme::Form::Naming { text, .. } => Some(text.text().to_owned()),
        forms::scheme::Form::Editing(_) => None,
    }
}

/// The highlighted scheme's name.
fn highlighted(tab: &Looks, shared: &Shared) -> Option<String> {
    match tab.highlighted(shared) {
        Some(Item::Scheme(s)) => Some(schemes::name(shared, &s)),
        _ => None,
    }
}

/// Makes the look `look` and vtium.conf's top level name the scheme
/// `name`, as two changes before a test's own.
fn named_by(shared: &mut Shared, look: &str, name: &str) {
    for edit in [
        ConfEdit::LookKey {
            name: look.to_owned(),
            key: "palette",
            value: Some(name.to_owned()),
        },
        ConfEdit::Top {
            key: "palette",
            value: Some(name.to_owned()),
        },
    ] {
        let done = shared.change(Change::new("name it", Edit::Conf(vec![edit])));
        assert!(done.is_ok(), "{done:?}");
    }
}

/// The first look of `shared` that the person wrote.
fn first_look(shared: &Shared) -> String {
    common::own_look(shared).name
}

#[test]
fn n_makes_a_scheme_of_your_own_from_legacy_as_one_change_that_undo_takes_back() {
    for (machine, build) in machines() {
        let mut shared = build();
        let count = shared.document().count();
        let (mut tab, _) = on(&shared, Kind::BuiltIn);
        let made = act(&mut tab, &shared, "n.view.resources");
        fits(&made);
        assert_eq!(tab.node(), "looks.scheme-name", "{machine}");
        for (w, h) in SIZES {
            screen(&tab, &shared, w, h, true);
        }
        let made = act(&mut tab, &shared, "enter.typing");
        assert_eq!(one_change(&made).name, "make the color scheme new-scheme");
        assert_eq!(tab.node(), "looks-resources", "{machine}");
        apply(&mut shared, &made);
        let review = shared.document().review();
        assert_eq!(review.schemes, [("new-scheme".to_owned(), FritEdit::Add)]);
        assert!(
            review
                .active
                .contains(&(schemes::path(&shared, "new-scheme"), Batch::Activate))
        );
        assert_eq!(shared.document().count(), count + 1, "one step: {machine}");
        assert_eq!(highlighted(&tab, &shared).as_deref(), Some("new-scheme"));
        let s = Scheme::Added("new-scheme".to_owned());
        assert_eq!(
            schemes::colors(&shared, &s),
            Some(Ok(vtium_term::Palette::named("legacy").unwrap_or_default()))
        );
        assert_eq!(schemes::mark(&shared, &s), Some(words::NEW_NOT_SAVED));
        let drawn = common::rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
        assert!(
            common::listed(&drawn, "new-scheme", words::NEW_NOT_SAVED),
            "{machine}\n{drawn}"
        );
        shared.undo();
        assert_eq!(
            shared.document().count(),
            count,
            "{machine}: undo takes it back"
        );
        assert!(!list::items(&shared).contains(&Item::Scheme(s)));
    }
}

#[test]
fn c_copies_a_scheme_under_a_free_name_with_its_colors() {
    for (machine, build) in machines() {
        for kind in [Kind::BuiltIn, Kind::Shipped, Kind::Own] {
            let mut shared = build();
            let (mut tab, from) = on(&shared, kind);
            let Some(Item::Scheme(source)) = tab.highlighted(&shared) else {
                panic!("no scheme");
            };
            let made = act(&mut tab, &shared, "c.view.resources");
            fits(&made);
            assert_eq!(tab.node(), "looks.scheme-name", "{machine} {kind:?}");
            let made = act(&mut tab, &shared, "enter.typing");
            let name = format!("{from}-copy");
            assert_eq!(
                one_change(&made).name,
                format!("copy the color scheme {from} as {name}")
            );
            let colors = schemes::colors(&shared, &source);
            apply(&mut shared, &made);
            assert_eq!(
                schemes::colors(&shared, &Scheme::Added(name.clone())),
                colors,
                "{machine} {kind:?}"
            );
            assert_eq!(highlighted(&tab, &shared), Some(name.clone()));
            // a second copy is offered the next free name
            go_to(&mut tab, &shared, |i| *i == Item::Scheme(source.clone()));
            act(&mut tab, &shared, "c.view.resources");
            let made = act(&mut tab, &shared, "enter.typing");
            assert_eq!(
                one_change(&made).name,
                format!("copy the color scheme {from} as {name}-2")
            );
        }
    }
}

#[test]
fn new_copy_and_rename_refuse_a_bad_or_taken_name_with_the_reason() {
    for (machine, build) in machines() {
        let shared = build();
        let (_, own) = on(&shared, Kind::Own);
        let bad = vtium_config_core::schemes::words::bad_name("a/b");
        for (row, kind) in [
            ("n.view.resources", Kind::BuiltIn),
            ("c.view.resources", Kind::Shipped),
            ("f2.view.resources", Kind::Own),
        ] {
            for (name, why) in [
                ("legacy", "is a built-in color scheme"),
                ("a/b", bad.as_str()),
                ("custom", "custom"),
                (own.as_str(), "exists already"),
            ] {
                let (mut tab, highlighted) = on(&shared, kind);
                if row == "f2.view.resources" && name == highlighted {
                    continue;
                }
                act(&mut tab, &shared, row);
                retype(&mut tab, &shared, name);
                let made = act(&mut tab, &shared, "enter.typing");
                let lines = said(&made);
                assert!(
                    lines.iter().any(|l| l.contains(why)),
                    "{machine} {row} {name}: {lines:?}"
                );
                assert!(
                    !made
                        .iter()
                        .any(|c| matches!(c, Command::Change(UiChange::Document(_)))),
                    "{machine} {row} {name} made a change"
                );
                assert_eq!(tab.node(), "looks.scheme-name", "the name stays typed");
                // the refused name is offered again, so the next
                // character typed replaces it whole
                type_in(&mut tab, &shared, "char.typing", "x");
                assert_eq!(typed(&tab), Some("x".to_owned()), "{machine} {row} {name}");
            }
        }
    }
}

#[test]
fn f2_renames_a_scheme_of_your_own_and_every_line_that_names_it_in_one_change() {
    for (machine, build) in machines() {
        let mut shared = build();
        let look = first_look(&shared);
        let (_, old) = on(&shared, Kind::Own);
        named_by(&mut shared, &look, &old);
        let count = shared.document().count();
        let (mut tab, _) = on(&shared, Kind::Own);
        let made = act(&mut tab, &shared, "f2.view.resources");
        fits(&made);
        let drawn = common::rows_of(&screen(&tab, &shared, 80, 25, true)).join("\n");
        assert!(
            drawn.contains(&look),
            "the rename names the look that follows\n{drawn}"
        );
        retype(&mut tab, &shared, "evening");
        let made = act(&mut tab, &shared, "enter.typing");
        assert_eq!(
            one_change(&made).name,
            format!("color scheme {old} renamed evening")
        );
        apply(&mut shared, &made);
        let text = shared.document().text().to_owned();
        assert_eq!(
            list::look(&text, &look).and_then(|l| l.palette).as_deref(),
            Some("evening"),
            "{machine}"
        );
        assert_eq!(
            vtium_settings::setting(&text, "palette").as_deref(),
            Some("evening")
        );
        let content = shared.document().content();
        assert!(content.schemes.removed.contains(&old), "{machine}");
        assert!(content.schemes.kept.contains_key("evening"));
        assert_eq!(
            content.active.get(&schemes::path(&shared, "evening")),
            Some(Batch::Activate)
        );
        assert_eq!(highlighted(&tab, &shared).as_deref(), Some("evening"));
        assert_eq!(tab.node(), "looks-resources");
        shared.undo();
        assert_eq!(
            shared.document().count(),
            count,
            "{machine}: undo takes it back"
        );
        let text = shared.document().text().to_owned();
        assert_eq!(
            list::look(&text, &look).and_then(|l| l.palette),
            Some(old.clone())
        );
        // the same name makes no change
        let (mut tab, _) = on(&shared, Kind::Own);
        act(&mut tab, &shared, "f2.view.resources");
        assert!(act(&mut tab, &shared, "enter.typing").is_empty());
        assert_eq!(tab.node(), "looks-resources");
    }
}

#[test]
fn a_scheme_only_the_document_adds_is_renamed_without_a_removal() {
    for (machine, build) in machines() {
        let mut shared = build();
        let (mut tab, _) = on(&shared, Kind::BuiltIn);
        act(&mut tab, &shared, "n.view.resources");
        let made = act(&mut tab, &shared, "enter.typing");
        apply(&mut shared, &made);
        act(&mut tab, &shared, "f2.view.resources");
        retype(&mut tab, &shared, "morning");
        let made = act(&mut tab, &shared, "enter.typing");
        apply(&mut shared, &made);
        let review = shared.document().review();
        assert_eq!(
            review.schemes,
            [("morning".to_owned(), FritEdit::Add)],
            "{machine}"
        );
        assert_eq!(
            review.active,
            [(schemes::path(&shared, "morning"), Batch::Activate)],
            "{machine}: the old name's activation goes with it"
        );
    }
}

#[test]
fn removing_a_scheme_only_the_document_adds_keeps_the_highlight_among_the_schemes() {
    for (machine, build) in machines() {
        let mut shared = build();
        let (mut tab, _) = on(&shared, Kind::BuiltIn);
        act(&mut tab, &shared, "n.view.resources");
        let made = act(&mut tab, &shared, "enter.typing");
        apply(&mut shared, &made);
        let (_, yes) = asked(&act(&mut tab, &shared, "r.view.resources"));
        let made = tab.update(&shared, yes);
        apply(&mut shared, &made);
        assert!(
            shared.document().content().schemes.kept.is_empty(),
            "{machine}"
        );
        assert!(
            matches!(tab.highlighted(&shared), Some(Item::Scheme(_))),
            "{machine}: {:?}",
            tab.highlighted(&shared)
        );
    }
}

#[test]
fn r_asks_once_naming_the_looks_and_the_yes_removes_the_scheme_as_one_change() {
    for (machine, build) in machines() {
        let mut shared = build();
        let look = first_look(&shared);
        let (_, own) = on(&shared, Kind::Own);
        let done = shared.change(Change::new(
            "name it",
            Edit::Conf(vec![ConfEdit::LookKey {
                name: look.clone(),
                key: "palette",
                value: Some(own.clone()),
            }]),
        ));
        assert!(done.is_ok());
        let count = shared.document().count();
        let (mut tab, _) = on(&shared, Kind::Own);
        let made = act(&mut tab, &shared, "r.view.resources");
        fits(&made);
        let (question, yes) = asked(&made);
        assert!(
            question.contains(&own) && question.contains(&look),
            "{question}"
        );
        let made = tab.update(&shared, yes);
        assert_eq!(
            one_change(&made).name,
            format!("remove the color scheme {own}")
        );
        apply(&mut shared, &made);
        assert!(shared.document().content().schemes.removed.contains(&own));
        assert_eq!(
            shared
                .document()
                .content()
                .active
                .get(&schemes::file(&shared, &own)),
            Some(Batch::Deactivate),
            "{machine}: the batch no longer activates the file it removes"
        );
        let text = shared.document().text().to_owned();
        assert_eq!(
            list::look(&text, &look).and_then(|l| l.palette),
            None,
            "{machine}"
        );
        let drawn = common::rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
        assert!(
            common::listed(&drawn, &own, words::REMOVED_AT_SAVE),
            "{drawn}"
        );
        assert!(drawn.contains(words::REMOVED_AT_SAVE), "{drawn}");
        // r again takes the mark back as one change
        let made = act(&mut tab, &shared, "r.view.resources");
        fits(&made);
        assert_eq!(
            one_change(&made).name,
            format!("keep the color scheme {own}")
        );
        apply(&mut shared, &made);
        assert!(!shared.document().content().schemes.removed.contains(&own));
        shared.undo();
        shared.undo();
        assert_eq!(
            shared.document().count(),
            count,
            "{machine}: undo takes it back"
        );
    }
}

#[test]
fn a_built_in_or_shipped_scheme_cannot_be_renamed_or_removed_and_the_key_says_why() {
    for (machine, build) in machines() {
        let shared = build();
        for (kind, built_in) in [(Kind::BuiltIn, true), (Kind::Shipped, false)] {
            for row in ["f2.view.resources", "r.view.resources"] {
                let (mut tab, name) = on(&shared, kind);
                let made = act(&mut tab, &shared, row);
                fits(&made);
                let lines = said(&made);
                let why = if row.starts_with("f2") {
                    forms::words::cannot_rename(&name, built_in)
                } else {
                    forms::words::cannot_remove_scheme(&name, built_in)
                };
                assert!(lines.contains(&why), "{machine} {kind:?} {row}: {lines:?}");
                assert_eq!(made.len(), 1, "only the reason");
                assert_eq!(tab.node(), "looks-resources");
            }
        }
    }
}

#[test]
fn e_on_a_shipped_scheme_copies_it_first_and_opens_the_editor_on_the_copy() {
    for (machine, build) in machines() {
        for kind in [Kind::Shipped, Kind::BuiltIn] {
            let mut shared = build();
            let (mut tab, from) = on(&shared, kind);
            let made = act(&mut tab, &shared, "e.view.resources");
            fits(&made);
            assert!(
                said(&made)
                    .iter()
                    .any(|l| l.contains("makes your own copy")),
                "{made:?}"
            );
            assert_eq!(tab.node(), "looks.scheme-name", "{machine} {kind:?}");
            let made = act(&mut tab, &shared, "enter.typing");
            let copy = format!("{from}-copy");
            assert_eq!(
                one_change(&made).name,
                format!("copy the color scheme {from} as {copy}")
            );
            assert_eq!(tab.node(), "looks.scheme-edit");
            apply(&mut shared, &made);
            assert!(shared.document().content().schemes.kept.contains_key(&copy));
            assert!(!shared.document().content().schemes.kept.contains_key(&from));
            for (w, h) in SIZES {
                let drawn = common::rows_of(&screen(&tab, &shared, w, h, true)).join("\n");
                assert!(
                    drawn.contains(&format!("Color scheme {copy} › Edit")),
                    "{drawn}"
                );
                assert!(drawn.contains("The 16 colors"), "{drawn}");
            }
            act(&mut tab, &shared, "esc.layer");
            assert_eq!(tab.node(), "looks-resources");
            assert_eq!(highlighted(&tab, &shared), Some(copy));
        }
        // on a scheme of the person's own, the editor opens at once
        let shared = build();
        let (mut tab, own) = on(&shared, Kind::Own);
        assert!(act(&mut tab, &shared, "e.view.resources").is_empty());
        assert_eq!(tab.node(), "looks.scheme-edit", "{machine}");
        let text = tab.full_text(&shared).unwrap_or_default();
        assert!(
            text.contains(&format!("Color scheme {own} › Edit")) && text.contains("Foreground")
        );
    }
}

#[test]
fn esc_on_a_typed_name_makes_nothing() {
    for (machine, build) in machines() {
        let shared = build();
        for (row, kind) in [
            ("n.view.resources", Kind::BuiltIn),
            ("c.view.resources", Kind::Shipped),
            ("e.view.resources", Kind::Shipped),
            ("f2.view.resources", Kind::Own),
        ] {
            let (mut tab, _) = on(&shared, kind);
            act(&mut tab, &shared, row);
            type_in(&mut tab, &shared, "char.typing", "x");
            assert!(
                act(&mut tab, &shared, "esc.typing").is_empty(),
                "{machine} {row}"
            );
            assert_eq!(tab.node(), "looks-resources");
        }
    }
}

#[test]
fn the_card_s_color_scheme_line_offers_the_schemes_the_document_adds_and_not_those_it_removes() {
    for (machine, build) in machines() {
        let mut shared = build();
        let look = first_look(&shared);
        // a removal the draft holds by itself, its file still active
        let own = list::items(&shared)
            .into_iter()
            .find_map(|i| match i {
                Item::Scheme(s)
                    if schemes::kind(&shared, &s) == Kind::Own && schemes::active(&shared, &s) =>
                {
                    Some(schemes::name(&shared, &s))
                }
                _ => None,
            })
            .unwrap_or_default();
        let done = shared.change(Change::new(
            "remove it",
            Edit::Scheme {
                scheme: own.clone(),
                edit: vtium_config_core::document::SchemeEdit::Remove,
            },
        ));
        assert!(done.is_ok(), "{machine}: {done:?}");
        let (mut tab, _) = on(&shared, Kind::BuiltIn);
        act(&mut tab, &shared, "n.view.resources");
        let made = act(&mut tab, &shared, "enter.typing");
        apply(&mut shared, &made);
        let Some(l) = list::look(shared.document().text(), &look) else {
            panic!("no look");
        };
        let offered: Vec<String> = card::choices(&shared, &l, Line::Palette)
            .choices
            .into_iter()
            .filter_map(|c| c.value)
            .collect();
        assert!(
            offered.contains(&"new-scheme".to_owned()),
            "{machine}: {offered:?}"
        );
        assert!(!offered.contains(&own), "{machine}: {offered:?}");
    }
}

#[test]
fn a_scheme_s_keys_are_on_its_bar_or_behind_more() {
    for (machine, build) in machines() {
        let shared = build();
        for kind in [Kind::BuiltIn, Kind::Shipped, Kind::Own] {
            let (tab, _) = on(&shared, kind);
            let bar: Vec<&str> = tab.bar(&shared).iter().map(|r| r.id).collect();
            for row in [
                "n.view.resources",
                "c.view.resources",
                "e.view.resources",
                "f2.view.resources",
                "r.view.resources",
            ] {
                assert!(
                    bar.contains(&row),
                    "{machine} {kind:?}: {row} not on the bar: {bar:?}"
                );
            }
        }
    }
}

#[test]
fn a_scheme_s_keys_do_nothing_on_a_pointer_theme_and_leave_its_bar() {
    for (machine, build) in machines() {
        let shared = build();
        let mut tab = Looks::new(true);
        go_to(&mut tab, &shared, |i| matches!(i, Item::Pointer(_)));
        screen(&tab, &shared, 100, 30, true);
        let bar: Vec<&str> = tab.bar(&shared).iter().map(|r| r.id).collect();
        for row in [
            "n.view.resources",
            "c.view.resources",
            "e.view.resources",
            "f2.view.resources",
            "r.view.resources",
        ] {
            assert!(act(&mut tab, &shared, row).is_empty(), "{machine} {row}");
            assert_eq!(tab.node(), "looks-resources");
            assert!(
                !bar.contains(&row),
                "{machine}: {row} on a pointer theme's bar"
            );
        }
    }
}

/// New activates the new scheme's file in the administrator's folder as
/// the scan found it, which under `--configdir` is the configuration
/// directory's own `palettes` folder, the one Save writes.
#[test]
fn n_activates_the_new_scheme_in_the_folder_the_scan_found() {
    let folder = std::path::PathBuf::from("/srv/vtium-test/etc/palettes");
    for (machine, build) in machines() {
        let mut shared = build();
        shared.found.palettes.folders = vec![
            folder.clone(),
            std::path::PathBuf::from(vtium_settings::palette::PACKAGE_PALETTES),
        ];
        let (mut tab, _) = on(&shared, Kind::BuiltIn);
        act(&mut tab, &shared, "n.view.resources");
        let made = act(&mut tab, &shared, "enter.typing");
        apply(&mut shared, &made);
        assert_eq!(
            shared.document().review().active,
            [(folder.join("new-scheme.palette"), Batch::Activate)],
            "{machine}"
        );
    }
}

/// Space on a scheme that only the document adds does what it does on any
/// other scheme file: it deactivates the new scheme, which New activated,
/// by taking that activation back, and activates it again; and while
/// vtium.conf or a look draws with it, it asks first.
#[test]
fn space_on_a_scheme_only_the_document_adds_switches_its_activation() {
    for (machine, build) in machines() {
        let mut shared = build();
        let (mut tab, _) = on(&shared, Kind::BuiltIn);
        act(&mut tab, &shared, "n.view.resources");
        let made = act(&mut tab, &shared, "enter.typing");
        apply(&mut shared, &made);
        assert_eq!(
            highlighted(&tab, &shared).as_deref(),
            Some("new-scheme"),
            "{machine}"
        );
        let file = schemes::path(&shared, "new-scheme");
        let active = |shared: &Shared| shared.document().content().active.get(&file);
        assert_eq!(active(&shared), Some(Batch::Activate), "{machine}");
        let made = act(&mut tab, &shared, "space.view.resources");
        assert_eq!(one_change(&made).name, "deactivate new-scheme", "{machine}");
        apply(&mut shared, &made);
        assert_eq!(
            active(&shared),
            None,
            "{machine}: the activation is taken back"
        );
        assert!(
            shared
                .document()
                .content()
                .schemes
                .kept
                .contains_key("new-scheme"),
            "{machine}: the scheme stays"
        );
        let made = act(&mut tab, &shared, "space.view.resources");
        assert_eq!(one_change(&made).name, "activate new-scheme", "{machine}");
        apply(&mut shared, &made);
        assert_eq!(active(&shared), Some(Batch::Activate), "{machine}");
        // while vtium.conf and a look draw with it, Space asks, and the yes
        // deactivates it
        let look = first_look(&shared);
        named_by(&mut shared, &look, "new-scheme");
        let (question, yes) = asked(&act(&mut tab, &shared, "space.view.resources"));
        assert!(
            question.starts_with("Deactivate new-scheme?"),
            "{machine}: {question}"
        );
        let made = tab.update(&shared, yes);
        apply(&mut shared, &made);
        assert_eq!(active(&shared), None, "{machine}");
    }
}
