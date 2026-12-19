//! The Looks tab's forms and questions driven through its `Tab` methods
//! on the screen map's machine and the large one: every row of the new
//! font set's form's nodes; a new font set made as one change; the fonts
//! each role offers; Other… and the typed name; `n` making a look; `r` on
//! a look and on a font set; Space before deactivating what a look uses;
//! F1 on the form; the clicks on the places the form returns; and that no
//! key reads a folder.
//!
//! References:
//! - ADR-1206 D2: a tab's update returns commands, and the shell makes each change in one place.
//! - ADR-1201 D3, "A new font set", and ADR-1205 D4: each role offers active fonts and lists the best matches first.
//! - ADR-1403 D8, "Every font set change is kept at once": what `r` keeps.

mod common;

use common::{act, apply, click, go_to, machines, one_change, screen, type_in};
use vtium_config_core::batch::Change as Batch;
use vtium_config_core::document::{Change, ConfEdit, Edit, FontSetEdit};
use vtium_config_core::found;
use vtium_config_core::ui::{Action, Change as UiChange, Command, Request, Shared};
use vtium_config_tab_looks::Looks;
use vtium_config_tab_looks::forms;
use vtium_config_tab_looks::forms::new_frit::{self, Field, Value};
use vtium_config_tab_looks::list::{self, Item};
use vtium_config_widgets::contract;
use vtium_config_widgets::tab::{Choices, Tab};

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

/// The tab, drawn at 100×30, with the new font set's form open.
fn form_open(shared: &Shared) -> Looks {
    let mut tab = Looks::new(true);
    screen(&tab, shared, 100, 30, true);
    go_to(&mut tab, shared, |i| matches!(i, Item::FontSet(_)));
    let made = act(&mut tab, shared, "n.view.looks");
    assert!(made.is_empty(), "{made:?}");
    screen(&tab, shared, 100, 30, true);
    assert_eq!(tab.node(), "looks.new-frit");
    tab
}

/// Moves the form's highlight to the row of `field`.
fn to_field(tab: &mut Looks, shared: &Shared, field: Field) {
    act(tab, shared, "home.layer.new-frit");
    let at = Field::ALL.iter().position(|f| *f == field).unwrap_or(0);
    for _ in 0..at {
        act(tab, shared, "down.layer.new-frit");
    }
}

/// Opens the list box of `field` and keeps its choice `name`, found by
/// stepping down from the first.
fn keep_choice(tab: &mut Looks, shared: &Shared, field: Field, name: &str) {
    to_field(tab, shared, field);
    act(tab, shared, "list.system-fonts");
    screen(tab, shared, 100, 30, true);
    assert_eq!(tab.node(), "looks.new-frit.list");
    let frit = tab.form().map(|f| f.frit.clone()).unwrap_or_default();
    let c = new_frit::choices(shared, field, &frit);
    let at = c
        .choices
        .iter()
        .position(|c| c.name == name)
        .unwrap_or_else(|| panic!("{name} is not among {:?}", c.choices));
    act(tab, shared, "home.layer.list");
    for _ in 0..at {
        act(tab, shared, "down.layer.list");
    }
    let made = act(tab, shared, "enter.layer.list");
    assert!(
        made.iter()
            .all(|c| !matches!(c, Command::Change(UiChange::Document(_)))),
        "a pick in the form changes the document: {made:?}"
    );
}

/// A way to reach a state of the form by its keys.
type Reach<'a> = Box<dyn Fn(&mut Looks) + 'a>;

#[test]
fn every_row_of_the_form_s_nodes_acts_and_stays_on_the_tab_s_nodes() {
    let ours = |n: &str| n.starts_with("looks") || n == "any.search.list";
    for (machine, build) in machines() {
        let shared = build();
        let states: Vec<(&str, Reach<'_>)> = vec![
            ("looks.new-frit", Box::new(|_: &mut Looks| {})),
            (
                "looks.new-frit.list",
                Box::new(|t: &mut Looks| {
                    act(t, &shared, "list.system-fonts");
                }),
            ),
            (
                "looks.new-frit.typing",
                Box::new(|t: &mut Looks| {
                    act(t, &shared, "end.layer.new-frit");
                    act(t, &shared, "up.layer.new-frit");
                    act(t, &shared, "enter.layer.new-frit");
                }),
            ),
        ];
        for (node, reach) in &states {
            let rows: Vec<&'static str> = contract::node(node)
                .map(|n| n.rows().map(|r| r.id).collect())
                .unwrap_or_default();
            assert!(!rows.is_empty(), "{node} has no rows");
            for row in rows {
                let mut tab = form_open(&shared);
                reach(&mut tab);
                screen(&tab, &shared, 100, 30, true);
                assert_eq!(tab.node(), *node, "{machine}: reaching {node}");
                let made = tab.update(&shared, Action::of(row));
                screen(&tab, &shared, 80, 25, true);
                assert!(
                    ours(tab.node()),
                    "{machine}: {row} on {node} left for {}",
                    tab.node()
                );
                for c in &made {
                    if let Command::Change(UiChange::Document(d)) = c {
                        let mut copy = build();
                        let done = copy.change(d.clone());
                        assert!(
                            done.is_ok(),
                            "{machine}: {row} on {node} made {d:?}: {done:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_new_font_set_made_in_the_form_is_one_change_of_the_document() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = form_open(&shared);
    keep_choice(&mut tab, &shared, Field::Text, "Cullet Mono");
    keep_choice(&mut tab, &shared, Field::Symbols, "DejaVu Sans Mono");
    keep_choice(&mut tab, &shared, Field::Box, forms::words::BOX_FONT);
    keep_choice(&mut tab, &shared, Field::Fallback, "Cullet Mono");
    act(&mut tab, &shared, "end.layer.new-frit");
    let made = act(&mut tab, &shared, "enter.layer.new-frit");
    assert_eq!(made.len(), 1, "not one command: {made:?}");
    let change = one_change(&made);
    let Edit::FontSet {
        frit,
        edit: FontSetEdit::Keep(text),
    } = &change.edit
    else {
        panic!("not a new font set: {change:?}");
    };
    assert_eq!(frit, "new-font-set");
    let lines: Vec<&str> = text.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(
        lines,
        [
            "name=new-font-set",
            "source=outline:/usr/share/vtium/fonts/cullet-mono.otf",
            "source=outline:/usr/share/fonts/TTF/DejaVuSansMono.ttf # role=symbols",
            "source=outline:/usr/share/vtium/fonts/cullet-mono.otf # role=fallback",
            "glyph-source-box=font",
        ]
    );
    assert!(tab.form().is_none(), "the form stays open");
    apply(&mut shared, &made);
    assert!(
        shared
            .document()
            .content()
            .font_sets
            .kept
            .contains_key("new-font-set")
    );
    assert_eq!(
        tab.highlighted(&shared),
        Some(Item::FontSet("new-font-set".to_owned()))
    );
}

#[test]
fn each_role_offers_only_active_fonts() {
    for (machine, build) in machines() {
        let shared = build();
        let frit = new_frit::NewFrit::default();
        for field in Field::ALL {
            let c = new_frit::choices(&shared, field, &frit);
            for choice in &c.choices {
                let Value::Pick(pick) = &choice.value else {
                    continue;
                };
                let Some(path) = pick
                    .lines
                    .first()
                    .and_then(|l| l.split_once(':'))
                    .map(|(_, p)| p.split('#').next().unwrap_or_default().trim())
                else {
                    continue;
                };
                if choice.note == forms::words::BUILT_IN {
                    continue;
                }
                let font = shared
                    .found
                    .fonts
                    .file(std::path::Path::new(path))
                    .unwrap_or_else(|| panic!("{machine}: {path} was not found"));
                let r = &font.resource;
                assert!(
                    vtium_config_tab_looks::card::active(&shared, r) && r.trust.is_ok() && !r.own,
                    "{machine}: {field:?} offers {path}, which is not active"
                );
            }
            // Other… comes first in every role's list, so a person who
            // types their own font never scrolls for it
            if field != Field::Name && c.choices.iter().any(|c| matches!(c.value, Value::Pick(_))) {
                assert_eq!(
                    c.choices.first().map(|c| &c.value),
                    Some(&Value::Other),
                    "{machine}: {field:?}"
                );
                assert_eq!(
                    c.choices.iter().filter(|c| c.value == Value::Other).count(),
                    1,
                    "{machine}: {field:?}"
                );
            }
        }
    }
    let shared = vtium_config_core::fixture::padnoir::shared();
    let frit = new_frit::NewFrit::default();
    let choices = new_frit::choices(&shared, Field::Text, &frit);
    let note = &choices
        .choices
        .iter()
        .find(|c| c.name == "DejaVu Sans Mono")
        .unwrap()
        .note;
    assert!(
        note.contains("outline, monospaced") && !note.contains('/'),
        "{note}"
    );
    let names = |field| -> Vec<String> {
        new_frit::choices(&shared, field, &frit)
            .choices
            .into_iter()
            .map(|c| c.name)
            .collect()
    };
    assert_eq!(
        names(Field::Text),
        ["Other…", "DejaVu Sans Mono", "Cullet Mono", "vtium-builtin"]
    );
    assert_eq!(
        names(Field::Emoji),
        [
            "Other…",
            forms::words::NO_EXTRA_FONT,
            "DejaVu Sans Mono",
            "Cullet Mono"
        ]
    );
    assert_eq!(
        names(Field::Symbols),
        [
            "Other…",
            forms::words::NO_EXTRA_FONT,
            "DejaVu Sans Mono",
            "Cullet Mono"
        ]
    );
}

/// Two files of one family whose styles are neither Regular nor bold or
/// italic, as Atascii's `Mono` and `Basic` on the test laptop: each is an
/// upright face, offered for the text font under its own style, and
/// neither comes with the other as a bold or italic face.
#[test]
fn faces_whose_style_is_not_regular_are_offered_each_for_the_text_font() {
    use vtium_config_core::discover::Described;
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let mut files = shared.found.fonts.files().to_vec();
    for (file, style) in files
        .iter_mut()
        .filter(|f| f.resource.active(&shared.document().content().active))
        .zip(["Basic", "Mono"])
    {
        let Some(Described::Font(d)) = &mut file.described else {
            panic!("no face")
        };
        d.faces[0].family = "Atascii".to_owned();
        d.faces[0].style = style.to_owned();
    }
    shared.found.fonts = found::Fonts::new(files);
    for name in ["Atascii Basic", "Atascii Mono"] {
        let mut tab = form_open(&shared);
        keep_choice(&mut tab, &shared, Field::Text, name);
        let frit = &tab.form().expect("form").frit;
        assert_eq!(frit.shown(Field::Text), name);
        assert_eq!(frit.text().matches("source=").count(), 1);
    }
}

/// Edit on a font set that names a font this machine lacks opens with
/// the highlight on the first role that names it, where the fix of the
/// missing font leaves the person to pick another: here the fallback,
/// under a text font the machine has.
#[test]
fn edit_opens_on_the_role_that_names_a_font_this_machine_lacks() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let text = "name=gone\nsource=builtin:vtium-builtin\nsource=font:Gone Mono\n";
    apply(
        &mut shared,
        &[Command::Change(UiChange::Document(Change::new(
            "gone",
            Edit::FontSet {
                frit: "gone".to_owned(),
                edit: FontSetEdit::Keep(text.to_owned()),
            },
        )))],
    );
    apply(
        &mut shared,
        &[Command::Change(UiChange::Document(Change::new(
            "big",
            Edit::Conf(vec![ConfEdit::LookKey {
                name: "big".to_owned(),
                key: "font-name",
                value: Some("gone".to_owned()),
            }]),
        )))],
    );
    assert_eq!(
        vtium_config_core::fontuse::lacks::of_set(&shared, "gone"),
        ["Gone Mono"]
    );
    let form = forms::set_read::form_on(&shared, "gone").expect("the form on gone");
    assert_eq!(form.row, Field::Fallback.row(), "{:?}", form.frit);
    // a set that lacks nothing opens on its first row
    let form = forms::set_read::form_on(&shared, "tiny5").expect("the form on tiny5");
    assert_eq!(form.row, 0);
}

#[test]
fn scripts_take_several_fonts_and_enter_on_a_picked_one_takes_it_out() {
    let shared = vtium_config_core::fixture::large::shared();
    let mut tab = form_open(&shared);
    let frit = new_frit::NewFrit::default();
    let c = new_frit::choices(&shared, Field::Scripts, &frit);
    let fonts: Vec<String> = c
        .choices
        .iter()
        .filter(|c| matches!(c.value, Value::Pick(_)))
        .map(|c| c.name.clone())
        .take(2)
        .collect();
    assert_eq!(fonts.len(), 2, "{:?}", c.choices);
    keep_choice(&mut tab, &shared, Field::Scripts, &fonts[0]);
    keep_choice(&mut tab, &shared, Field::Scripts, &fonts[1]);
    let shown = |tab: &Looks| {
        tab.form()
            .map(|f| f.frit.shown(Field::Scripts))
            .unwrap_or_default()
    };
    assert_eq!(shown(&tab), format!("{}, {}", fonts[0], fonts[1]));
    keep_choice(&mut tab, &shared, Field::Scripts, &fonts[0]);
    assert_eq!(shown(&tab), fonts[1]);
}

#[test]
fn adding_a_script_keeps_the_other_scripts_in_place_with_their_comments() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let text = "name=mine\nsource=builtin:vtium-builtin\nsource=font:A # role=scripts\nsource=font:S # role=symbols\nsource = font:B # role=scripts\ncover = U+0600-U+06FF # Arabic\n";
    shared
        .change(Change::new(
            "mine",
            Edit::FontSet {
                frit: "mine".to_owned(),
                edit: FontSetEdit::Keep(text.to_owned()),
            },
        ))
        .expect("add the set");
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 80, 25, true);
    go_to(&mut tab, &shared, |i| {
        *i == Item::FontSet("mine".to_owned())
    });
    act(&mut tab, &shared, forms::set_name::EDIT);
    keep_choice(&mut tab, &shared, Field::Scripts, "Cullet Mono");
    let saved = tab.form().expect("form").frit.text();
    assert_eq!(
        saved,
        format!("{text}source=outline:/usr/share/vtium/fonts/cullet-mono.otf # role=scripts\n")
    );
}

#[test]
fn a_role_search_can_include_a_hidden_family_without_unhiding_it() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let family = "DejaVu Sans Mono";
    shared
        .documents
        .set_font_hidden("dejavu-sans_mono", true)
        .unwrap();
    let mut tab = form_open(&shared);
    act(&mut tab, &shared, "list.system-fonts");
    let rows = common::rows_of(&screen(&tab, &shared, 80, 25, true)).join("\n");
    assert!(
        !rows.contains(family) && rows.contains("[Ctrl+A]"),
        "{rows}"
    );
    act(&mut tab, &shared, "ctrl-f.layer.list");
    type_in(&mut tab, &shared, "char.typing", "DejaVu");
    act(&mut tab, &shared, "ctrl-a.layer.list");
    assert_eq!(tab.search().map(|s| s.entry()), Some("DejaVu"));
    act(&mut tab, &shared, "enter.typing.search.list");
    assert_eq!(tab.form().unwrap().frit.shown(Field::Text), family);
    assert!(shared.font_hidden(family));
}

#[test]
fn a_role_s_long_list_offers_the_search_and_enter_picks_a_match() {
    let shared = vtium_config_core::fixture::large::shared();
    let mut tab = form_open(&shared);
    act(&mut tab, &shared, "list.system-fonts");
    screen(&tab, &shared, 80, 25, true);
    act(&mut tab, &shared, "ctrl-f.layer.list");
    assert_eq!(tab.node(), "any.search.list");
    assert!(tab.search().is_some());
    type_in(&mut tab, &shared, "char.typing", "Family 0044");
    act(&mut tab, &shared, "enter.typing.search.list");
    assert_eq!(tab.node(), "looks.new-frit");
    let shown = tab
        .form()
        .map(|f| f.frit.shown(Field::Text))
        .unwrap_or_default();
    assert!(shown.starts_with("Family 0044"), "{shown}");
}

#[test]
fn other_lets_the_person_type_a_font_and_the_name_is_typed() {
    let shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = form_open(&shared);
    keep_choice(&mut tab, &shared, Field::Text, "DejaVu Sans Mono");
    to_field(&mut tab, &shared, Field::Fallback);
    act(&mut tab, &shared, "list.system-fonts");
    screen(&tab, &shared, 100, 30, true);
    // Other… is the first choice, above Leave empty, which the empty role
    // holds and the list opens on
    let made = act(&mut tab, &shared, "home.layer.list");
    assert!(made.is_empty());
    let made = act(&mut tab, &shared, "enter.layer.list");
    assert_eq!(tab.node(), "looks.new-frit.typing");
    assert_eq!(said(&made).len(), 1, "{made:?}");
    type_in(&mut tab, &shared, "char.typing", "Terminus");
    act(&mut tab, &shared, "enter.typing.new-frit");
    assert_eq!(tab.node(), "looks.new-frit");
    assert_eq!(tab.form().map(|f| f.field()), Some(Some(Field::Box)));
    to_field(&mut tab, &shared, Field::Name);
    act(&mut tab, &shared, "enter.layer.new-frit");
    type_in(&mut tab, &shared, "char.typing", "mono-work");
    act(&mut tab, &shared, "enter.typing.new-frit");
    let frit = tab.form().map(|f| f.frit.clone()).unwrap_or_default();
    assert_eq!(frit.name(), "mono-work");
    assert!(
        frit.text()
            .contains("source=font:Terminus # role=fallback\n"),
        "{}",
        frit.text()
    );
    // Esc drops what is typed, and keeps the name it had
    act(&mut tab, &shared, "up.layer.new-frit");
    act(&mut tab, &shared, "enter.layer.new-frit");
    type_in(&mut tab, &shared, "char.typing", "x");
    act(&mut tab, &shared, "esc.typing");
    assert_eq!(tab.form().map(|f| f.frit.name()), Some("mono-work".into()));
}

#[test]
fn the_form_refuses_a_font_set_without_a_text_font_or_with_a_bad_name() {
    let shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = form_open(&shared);
    act(&mut tab, &shared, "end.layer.new-frit");
    let made = act(&mut tab, &shared, "enter.layer.new-frit");
    assert!(said(&made) == [forms::words::NEEDS_TEXT], "{made:?}");
    assert!(
        made.iter()
            .all(|c| !matches!(c, Command::Change(UiChange::Document(_))))
    );
    assert_eq!(tab.node(), "looks.new-frit");
    keep_choice(&mut tab, &shared, Field::Text, "Cullet Mono");
    to_field(&mut tab, &shared, Field::Name);
    act(&mut tab, &shared, "enter.layer.new-frit");
    type_in(&mut tab, &shared, "char.typing", "vtium-builtin");
    // the Name line refuses the name before the last row sees it
    let made = act(&mut tab, &shared, "enter.typing.new-frit");
    assert_eq!(said(&made), [forms::words::BAD_NAME]);
    assert_eq!(tab.node(), "looks.new-frit.typing");
    assert!(tab.form().is_some());
}

/// The form opens with a default name, which a name typed on the Name
/// line replaces whole. A name another font set has is refused there and
/// on the last row, and the Name line opens again with it offered, so the
/// next name typed replaces it (every screen rule 8).
#[test]
fn the_form_names_the_set_new_font_set_and_offers_a_rename_for_a_name_another_set_has() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let other = list::font_sets(&shared)
        .into_iter()
        .next()
        .unwrap_or_default();
    let mut tab = form_open(&shared);
    assert_eq!(
        tab.form().map(|f| f.frit.name()),
        Some(vtium_config_core::words::NEW_FONT_SET_NAME.to_owned())
    );
    keep_choice(&mut tab, &shared, Field::Text, "Cullet Mono");
    to_field(&mut tab, &shared, Field::Name);
    act(&mut tab, &shared, "enter.layer.new-frit");
    type_in(&mut tab, &shared, "char.typing", &other);
    let made = act(&mut tab, &shared, "enter.typing.new-frit");
    assert_eq!(said(&made), [forms::words::set_taken(&other)]);
    assert_eq!(tab.node(), "looks.new-frit.typing");
    type_in(&mut tab, &shared, "char.typing", "mine");
    act(&mut tab, &shared, "enter.typing.new-frit");
    assert_eq!(tab.form().map(|f| f.frit.name()), Some("mine".to_owned()));
    // a name kept before another set took it is refused on the last row
    let set = Edit::FontSet {
        frit: "mine".to_owned(),
        edit: FontSetEdit::Keep("name=mine\nsource=builtin:vtium-builtin\n".to_owned()),
    };
    apply(
        &mut shared,
        &[Command::Change(UiChange::Document(Change::new(
            "add mine", set,
        )))],
    );
    act(&mut tab, &shared, "end.layer.new-frit");
    let made = act(&mut tab, &shared, "enter.layer.new-frit");
    assert_eq!(said(&made), [forms::words::set_taken("mine")]);
    assert_eq!(tab.node(), "looks.new-frit.typing");
    assert_eq!(tab.form().map(|f| f.field()), Some(Some(Field::Name)));
}

/// The Name line refuses each name the last row would refuse for its
/// name, as Copy and Rename refuse it: one a font set cannot have, a
/// built-in font's, and one another font set has. The line stays open
/// with the name offered again, so the next character typed replaces it
/// whole (every screen rule 8).
#[test]
fn the_name_line_refuses_a_name_no_font_set_can_have_and_offers_it_again() {
    let shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = form_open(&shared);
    keep_choice(&mut tab, &shared, Field::Text, "Cullet Mono");
    to_field(&mut tab, &shared, Field::Name);
    for name in ["my set", vtium_font_helper::frit::RESERVED[0]] {
        act(&mut tab, &shared, "enter.layer.new-frit");
        type_in(&mut tab, &shared, "char.typing", name);
        let made = act(&mut tab, &shared, "enter.typing.new-frit");
        assert_eq!(said(&made), [forms::words::BAD_NAME], "{name}");
        assert_eq!(tab.node(), "looks.new-frit.typing", "{name}");
        type_in(&mut tab, &shared, "char.typing", "x");
        assert_eq!(typed(&tab), Some("x".to_owned()), "{name}");
        act(&mut tab, &shared, "esc.typing");
    }
}

/// The text on the form's line being typed, `None` when no line is.
fn typed(tab: &Looks) -> Option<String> {
    match &tab.form()?.open {
        new_frit::FormOpen::Typing { text, .. } => Some(text.text().to_owned()),
        _ => None,
    }
}

#[test]
fn esc_leaves_the_form_and_makes_nothing() {
    for (machine, build) in machines() {
        let shared = build();
        let mut tab = form_open(&shared);
        let initial = tab.form().unwrap().frit.clone();
        assert_eq!(initial.name, vtium_config_core::words::NEW_FONT_SET_NAME);
        let before = tab.highlighted(&shared);
        keep_choice(&mut tab, &shared, Field::Fallback, "Other…");
        act(&mut tab, &shared, "esc.typing");
        let made = act(&mut tab, &shared, "esc.layer");
        assert!(made.is_empty(), "{machine}: {made:?}");
        assert_eq!(tab.node(), "looks", "{machine}");
        assert_eq!(tab.highlighted(&shared), before, "{machine}");
        act(&mut tab, &shared, "n.view.looks");
        assert_eq!(tab.form().unwrap().frit, initial);
    }
}

/// Esc on a form that holds a change asks before it throws the change
/// away, through the confirm question. The form stays open while the
/// question is asked; an answer that keeps the form, Esc or Ctrl+C,
/// hands the tab nothing, so the form stays with the change kept; the
/// yes closes it, and nothing is made. A form with nothing changed still
/// closes at once.
///
/// References:
/// - ADR-1405 D5: Esc on the font set form asks before it throws away a
///   change.
#[test]
fn esc_on_a_changed_form_asks_before_it_throws_the_change_away() {
    for (machine, build) in machines() {
        let shared = build();
        // nothing changed: Esc closes the form at once
        let mut tab = form_open(&shared);
        let made = act(&mut tab, &shared, "esc.layer");
        assert!(made.is_empty(), "{machine}: {made:?}");
        assert!(tab.form().is_none(), "{machine}");
        // a changed role: Esc asks, and the form stays as it was
        let mut tab = form_open(&shared);
        let before = tab.highlighted(&shared);
        keep_choice(&mut tab, &shared, Field::Fallback, "Other…");
        type_in(&mut tab, &shared, "char.typing", "Some Font");
        act(&mut tab, &shared, "enter.typing.new-frit");
        let held = tab.form().map(|f| f.frit.clone()).expect("the form");
        assert!(tab.form().is_some_and(new_frit::Form::changed));
        let made = act(&mut tab, &shared, "esc.layer");
        let (question, then) = asked(&made);
        assert!(
            vtium_config_widgets::canvas::cells(&question) <= 80,
            "{question}"
        );
        assert_eq!(question, forms::words::throw_away(None), "{machine}");
        assert_eq!(tab.node(), "looks.new-frit", "{machine}");
        assert_eq!(tab.form().map(|f| f.frit.clone()), Some(held.clone()));
        // Esc or Ctrl+C on the question hands the tab nothing, so the
        // form keeps the change; a second Esc asks again
        let again = act(&mut tab, &shared, "esc.layer");
        assert_eq!(asked(&again).1, then, "{machine}");
        assert_eq!(tab.form().map(|f| f.frit.clone()), Some(held));
        // the yes throws the change away and goes back to the list
        let yes = tab.update(&shared, then);
        assert!(yes.is_empty(), "{machine}: {yes:?}");
        assert!(tab.form().is_none(), "{machine}");
        assert_eq!(tab.node(), "looks", "{machine}");
        assert_eq!(tab.highlighted(&shared), before, "{machine}");
    }
}

#[test]
fn n_makes_a_look_as_one_change_and_types_its_name() {
    for (machine, build) in machines() {
        let mut shared = build();
        let mut tab = Looks::new(true);
        screen(&tab, &shared, 100, 30, true);
        go_to(
            &mut tab,
            &shared,
            |i| matches!(i, Item::Look(n) if vtium_config_tab_looks::list::builtin(n).is_none()),
        );
        let made = act(&mut tab, &shared, "n.view.looks");
        let change = one_change(&made);
        assert!(
            matches!(&change.edit, Edit::Conf(e) if matches!(e.as_slice(),
            [ConfEdit::LookAdd { name, keys, vtlook: None }] if name == "new-look" && keys.is_empty())),
            "{machine}: {change:?}"
        );
        assert_eq!(said(&made).len(), 1, "{machine}: {made:?}");
        assert_eq!(tab.node(), "looks.look.typing", "{machine}");
        apply(&mut shared, &made);
        screen(&tab, &shared, 100, 30, true);
        for _ in 0.."new-look".len() {
            act(&mut tab, &shared, "backspace.typing");
        }
        type_in(&mut tab, &shared, "char.typing", "Evening");
        let made = act(&mut tab, &shared, "enter.typing");
        let change = one_change(&made);
        assert!(
            matches!(&change.edit, Edit::Conf(e) if matches!(e.as_slice(),
            [ConfEdit::LookRename { name, new }] if name == "new-look" && new == "Evening")),
            "{machine}: {change:?}"
        );
        apply(&mut shared, &made);
        assert!(list::look(shared.document().text(), "Evening").is_some());
        act(&mut tab, &shared, "esc.layer.look");
        let made = act(&mut tab, &shared, "n.view.looks");
        apply(&mut shared, &made);
        assert!(
            list::look(shared.document().text(), "new-look").is_some(),
            "{machine}"
        );
        act(&mut tab, &shared, "esc.typing");
        act(&mut tab, &shared, "esc.layer.look");
        let made = act(&mut tab, &shared, "n.view.looks");
        assert!(
            matches!(&one_change(&made).edit, Edit::Conf(e) if matches!(e.as_slice(),
            [ConfEdit::LookAdd { name, .. }] if name == "new-look-2")),
            "{machine}: {made:?}"
        );
    }
}

#[test]
fn a_new_look_starts_on_no_filter_where_the_top_level_sets_a_vtlook() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let done = shared.change(Change::new(
        "vtlook = amber",
        Edit::Conf(vec![ConfEdit::Top {
            key: "vtlook",
            value: Some("amber".to_owned()),
        }]),
    ));
    assert!(done.is_ok(), "{done:?}");
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    let made = act(&mut tab, &shared, "n.view.looks");
    assert!(
        matches!(&one_change(&made).edit, Edit::Conf(e) if matches!(e.as_slice(),
        [ConfEdit::LookAdd { vtlook: Some(v), .. }] if v == "default")),
        "{made:?}"
    );
}

#[test]
fn r_asks_before_it_deletes_a_look_and_only_the_yes_deletes_it() {
    for (machine, build) in machines() {
        let mut shared = build();
        let mut tab = Looks::new(true);
        screen(&tab, &shared, 100, 30, true);
        go_to(
            &mut tab,
            &shared,
            |i| matches!(i, Item::Look(n) if vtium_config_tab_looks::list::builtin(n).is_none()),
        );
        let Some(Item::Look(name)) = tab.highlighted(&shared) else {
            panic!("{machine}: no look");
        };
        let made = act(&mut tab, &shared, "r.view.looks");
        let (question, then) = asked(&made);
        assert!(
            question.starts_with(&format!("Delete the look {name}?")),
            "{question}"
        );
        for terminal in list::users(shared.document().text(), &name) {
            assert!(question.contains(&terminal), "{machine}: {question}");
        }
        let yes = tab.update(&shared, then);
        let change = one_change(&yes);
        assert!(
            matches!(&change.edit, Edit::Conf(e) if matches!(e.as_slice(),
            [ConfEdit::LookRm(n)] if *n == name)),
            "{machine}: {change:?}"
        );
        apply(&mut shared, &yes);
        assert!(list::look(shared.document().text(), &name).is_none());
    }
}

#[test]
fn the_questions_fit_the_message_line_at_80_columns() {
    let shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    go_to(
        &mut tab,
        &shared,
        |i| matches!(i, Item::Look(n) if vtium_config_tab_looks::list::builtin(n).is_none()),
    );
    let (question, _) = asked(&act(&mut tab, &shared, "r.view.looks"));
    assert_eq!(
        question,
        forms::words::delete_question("big", &["desk".to_owned()])
    );
    let (question, _) = asked(&pointer_used(&shared).1);
    assert!(
        vtium_config_widgets::canvas::cells(&question) <= 80,
        "{question}"
    );
}

#[test]
fn r_marks_a_font_set_for_removal_and_r_again_takes_the_mark_back() {
    for (machine, build) in machines() {
        let mut shared = build();
        let mut tab = Looks::new(true);
        screen(&tab, &shared, 100, 30, true);
        go_to(
            &mut tab,
            &shared,
            |i| matches!(i, Item::FontSet(n) if n != "proof"),
        );
        let Some(Item::FontSet(name)) = tab.highlighted(&shared) else {
            panic!("{machine}: no font set");
        };
        let made = act(&mut tab, &shared, "r.view.looks");
        assert!(
            matches!(&one_change(&made).edit, Edit::FontSet { frit, edit: FontSetEdit::Remove } if *frit == name),
            "{machine}: {made:?}"
        );
        assert_eq!(said(&made).len(), 1);
        apply(&mut shared, &made);
        assert!(
            shared
                .document()
                .content()
                .font_sets
                .removed
                .contains(&name)
        );
        assert_eq!(tab.highlighted(&shared), Some(Item::FontSet(name.clone())));
        let made = act(&mut tab, &shared, "r.view.looks");
        assert!(
            matches!(
                &one_change(&made).edit,
                Edit::FontSet {
                    edit: FontSetEdit::Forget,
                    ..
                }
            ),
            "{machine}: {made:?}"
        );
        apply(&mut shared, &made);
        assert!(
            !shared
                .document()
                .content()
                .font_sets
                .removed
                .contains(&name)
        );
    }
    // a font set only the document adds is taken back out
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let done = shared.change(Change::new(
        "add mine",
        Edit::FontSet {
            frit: "mine".to_owned(),
            edit: FontSetEdit::Keep("source=builtin:unifont\n".to_owned()),
        },
    ));
    assert!(done.is_ok(), "{done:?}");
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    go_to(&mut tab, &shared, |i| {
        *i == Item::FontSet("mine".to_owned())
    });
    let made = act(&mut tab, &shared, "r.view.looks");
    apply(&mut shared, &made);
    assert!(!list::font_sets(&shared).contains(&"mine".to_owned()));
}

/// The screen map's machine with its first look drawing vtium's own
/// pointer pictures, an active theme, and what Space says on that theme.
fn pointer_used(shared: &Shared) -> (Shared, Vec<Command>) {
    let mut shared2 = vtium_config_core::fixture::padnoir::shared();
    let look = common::own_look(shared).name;
    let done = shared2.change(Change::new(
        "pointer",
        Edit::Conf(vec![ConfEdit::LookKey {
            name: look,
            key: "pointer-theme",
            value: Some("/usr/share/vtium/pointers.svg".to_owned()),
        }]),
    ));
    assert!(done.is_ok(), "{done:?}");
    let mut tab = Looks::new(true);
    screen(&tab, &shared2, 100, 30, true);
    go_to(&mut tab, &shared2, |i| *i == Item::Pointer(0));
    let made = act(&mut tab, &shared2, "space.view.resources");
    (shared2, made)
}

#[test]
fn space_asks_before_it_deactivates_what_a_look_uses() {
    let shared = vtium_config_core::fixture::padnoir::shared();
    // nothing uses the theme yet, so Space deactivates it at once
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    go_to(&mut tab, &shared, |i| *i == Item::Pointer(0));
    let made = act(&mut tab, &shared, "space.view.resources");
    one_change(&made);
    let (mut shared, made) = pointer_used(&shared);
    let (question, then) = asked(&made);
    assert!(
        question.starts_with("Deactivate vtium's own pictures?") && question.contains("big"),
        "{question}"
    );
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    let yes = tab.update(&shared, then);
    let change = one_change(&yes);
    assert!(
        matches!(
            &change.edit,
            Edit::Active {
                change: Some(Batch::Deactivate),
                ..
            }
        ),
        "{change:?}"
    );
    apply(&mut shared, &yes);
    let r = &shared.found.pointers[0];
    assert!(!vtium_config_tab_looks::card::active(&shared, r));
}

#[test]
fn f1_on_the_form_says_what_a_font_set_is_and_each_role_holds() {
    let shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = form_open(&shared);
    let text = tab.full_text(&shared).unwrap_or_default();
    for label in [
        Field::Text.label(),
        forms::words::FIELD_BOX,
        "Scripts",
        Field::Symbols.label(),
        "Emoji",
        "Fallback",
    ] {
        assert!(text.contains(&format!("{label}:")), "{label}: {text}");
    }
    // the list opens on Other…, and the font under it says its file
    act(&mut tab, &shared, "list.system-fonts");
    act(&mut tab, &shared, "down.layer.list");
    let text = tab.full_text(&shared).unwrap_or_default();
    assert!(
        text.starts_with(forms::words::THIS_CHOICE)
            && text.contains("/usr/share/fonts/TTF/DejaVuSansMono.ttf"),
        "{text}"
    );
    act(&mut tab, &shared, "esc.layer.list");
    act(&mut tab, &shared, "end.layer.new-frit");
    act(&mut tab, &shared, "up.layer.new-frit");
    act(&mut tab, &shared, "enter.layer.new-frit");
    assert!(tab.full_text(&shared).is_none());
}

#[test]
fn clicks_highlight_a_row_then_open_it_and_keep_a_choice() {
    for (machine, build) in machines() {
        let shared = build();
        let mut tab = form_open(&shared);
        let places = tab.places(&shared);
        assert_eq!(places.form.len(), new_frit::ROWS, "{machine}");
        let (rect, row) = places.form[Field::Fallback.row()];
        assert_eq!(row, Field::Fallback.row());
        assert!(click(&mut tab, &shared, "click-row.view", rect.x + 3, rect.y).is_empty());
        assert_eq!(tab.form().map(|f| f.row), Some(row));
        assert_eq!(tab.node(), "looks.new-frit", "{machine}");
        click(&mut tab, &shared, "click-row.view", rect.x + 3, rect.y);
        assert_eq!(tab.node(), "looks.new-frit.list", "{machine}");
        screen(&tab, &shared, 100, 30, true);
        let list = tab
            .places(&shared)
            .list
            .unwrap_or_else(|| panic!("no list box"));
        let (r, choice) = list.rows[1];
        click(&mut tab, &shared, "click-choice.layer.list", r.x + 2, r.y);
        click(&mut tab, &shared, "click-choice.layer.list", r.x + 2, r.y);
        assert_eq!(tab.node(), "looks.new-frit", "{machine}");
        let frit = tab.form().map(|f| f.frit.clone()).unwrap_or_default();
        let c = new_frit::choices(&shared, Field::Fallback, &frit);
        assert_eq!(c.current(), Some(choice), "{machine}");
    }
}

#[test]
fn the_form_s_keys_read_no_folder() {
    for (_, build) in machines() {
        let shared = build();
        let before = found::scans();
        let mut tab = form_open(&shared);
        for row in [
            "list.system-fonts",
            "down.layer.list",
            "enter.layer.list",
            "down.layer.new-frit",
            "list.system-fonts",
            "end.layer.list",
            "esc.layer.list",
        ] {
            act(&mut tab, &shared, row);
            screen(&tab, &shared, 100, 30, true);
        }
        screen(&tab, &shared, 80, 25, true);
        assert_eq!(found::scans(), before);
    }
}

/// The form's bar names Enter once, by what Enter does on the highlighted
/// row: Choose on a role, which opens its list, a label of its own on the
/// name, which Enter lets the person type, and Add on the last row.
#[test]
fn the_form_s_bar_names_enter_once_by_what_it_does_on_the_row() {
    for (machine, build) in machines() {
        let shared = build();
        let mut tab = form_open(&shared);
        let enter = |tab: &Looks| -> Vec<String> {
            let labels = tab.bar_labels(&shared);
            tab.bar(&shared)
                .into_iter()
                .filter(|r| r.bar_key == "Enter")
                .map(|r| {
                    labels
                        .iter()
                        .find(|(id, _)| *id == r.id)
                        .map_or_else(|| r.label.to_owned(), |(_, l)| l.clone())
                })
                .collect()
        };
        for field in [Field::Text, Field::Box, Field::Scripts, Field::Fallback] {
            to_field(&mut tab, &shared, field);
            assert_eq!(enter(&tab), ["choose"], "{machine}, on {field:?}");
        }
        to_field(&mut tab, &shared, Field::Name);
        assert_eq!(
            enter(&tab),
            [forms::words::ENTER_ON_NAME],
            "{machine}, on the name"
        );
        act(&mut tab, &shared, "end.layer.new-frit");
        assert_eq!(enter(&tab), ["add"], "{machine}, on the last row");
    }
}

#[test]
fn the_same_active_font_can_fill_each_secondary_role_and_reopens_in_that_role() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = form_open(&shared);
    shared
        .change(Change::new(
            "activate Terminus",
            Edit::Active {
                path: "/usr/share/fonts/misc/ter-u16n.otb".into(),
                change: Some(Batch::Activate),
            },
        ))
        .expect("activate");
    keep_choice(&mut tab, &shared, Field::Text, "Terminus");
    let symbols = new_frit::choices(&shared, Field::Symbols, &tab.form().expect("form").frit);
    let names: Vec<_> = symbols.choices.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "Other…",
            forms::words::NO_EXTRA_FONT,
            "DejaVu Sans Mono",
            "Cullet Mono",
            "Terminus"
        ]
    );
    let roles = [
        Field::Scripts,
        Field::Symbols,
        Field::Emoji,
        Field::Fallback,
    ];
    for field in roles {
        keep_choice(&mut tab, &shared, field, "Cullet Mono");
    }
    act(&mut tab, &shared, "end.layer.new-frit");
    let made = act(&mut tab, &shared, "enter.layer.new-frit");
    apply(&mut shared, &made);
    let frit = forms::set_read::read(&shared, "new-font-set").expect("the saved set");
    assert_eq!(frit.shown(Field::Text), "Terminus");
    for field in roles {
        assert_eq!(frit.shown(field), "Cullet Mono", "{field:?}");
        assert!(new_frit::choices(&shared, field, &frit).current().is_some());
    }
}

#[test]
fn each_text_style_has_a_separate_choice_and_keeps_its_own_source() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = form_open(&shared);
    keep_choice(&mut tab, &shared, Field::Text, "vtium-builtin");
    let styles = [
        ("Bold", "bold", "Cullet Mono"),
        ("Italic", "italic", "DejaVu Sans Mono"),
        (
            Field::Style(vtium_config_core::fontset::roles::Style::BoldItalic).label(),
            "bold-italic",
            "Cullet Mono",
        ),
    ];
    for (label, _, font) in styles {
        let field = Field::ALL
            .into_iter()
            .find(|f| f.label() == label)
            .expect("style row");
        let original = tab.form().unwrap().frit.text();
        assert_eq!(
            tab.form().unwrap().frit.shown(field),
            forms::words::SYNTHETIC
        );
        keep_choice(&mut tab, &shared, field, font);
        keep_choice(&mut tab, &shared, field, forms::words::SYNTHETIC);
        assert_eq!(tab.form().unwrap().frit.text(), original);
        keep_choice(&mut tab, &shared, field, font);
    }
    act(&mut tab, &shared, "end.layer.new-frit");
    let made = act(&mut tab, &shared, "enter.layer.new-frit");
    apply(&mut shared, &made);
    let frit = forms::set_read::read(&shared, "new-font-set").expect("the saved set");
    for (label, style, font) in styles {
        let field = Field::ALL
            .into_iter()
            .find(|f| f.label() == label)
            .expect("style row");
        assert_eq!(frit.shown(field), font);
        assert!(frit.text().contains(&format!("style={style}\n")));
    }
}

#[test]
fn every_drawing_range_can_follow_the_default_or_choose_its_own_source_at_80_by_25() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = form_open(&shared);
    keep_choice(&mut tab, &shared, Field::Text, "vtium-builtin");
    let rows = common::rows_of(&screen(&tab, &shared, 80, 25, false));
    assert!(rows.iter().any(|r| r.contains(forms::words::ADD)));
    let places = tab.places(&shared);
    for (field, heading) in [
        (Field::Text, forms::words::FIELD_TEXT),
        (Field::Scripts, forms::words::ADDITIONAL_FONTS),
        (Field::Box, forms::words::DRAWING),
    ] {
        let y = usize::from(places.form[field.row()].0.y);
        assert!(rows[y - 1].trim_start().starts_with(heading), "{rows:#?}");
        assert!(rows[y].trim_start().starts_with(field.label()));
    }
    let ranges = Field::ALL
        .into_iter()
        .filter(|f| {
            new_frit::choices(&shared, *f, &new_frit::NewFrit::default())
                .choices
                .iter()
                .any(|c| c.name == forms::words::BOX_AUTO)
        })
        .collect::<Vec<_>>();
    let keys = vtium_font_helper::frit::GLYPH_SOURCE_RANGES;
    assert_eq!(ranges.len(), keys.len());
    for (field, (key, _)) in ranges.iter().copied().zip(keys) {
        let row = &rows[usize::from(places.form[field.row()].0.y)];
        assert!(
            row.contains(field.label()) && row.contains("vtium sprites (inherited)"),
            "{row}"
        );
        to_field(&mut tab, &shared, field);
        act(&mut tab, &shared, "list.system-fonts");
        screen(&tab, &shared, 80, 25, false);
        let list = tab.places(&shared).list.expect("range list");
        assert_eq!(list.rows.len(), 5);
        assert!(list.rect.bottom() <= 25 && list.rect.right() <= 80);
        act(&mut tab, &shared, "esc.layer.list");
        keep_choice(&mut tab, &shared, field, forms::words::BOX_AUTO);
        keep_choice(&mut tab, &shared, field, forms::words::LEAVE_EMPTY);
        let text = tab.form().expect("form").frit.text();
        assert!(
            text.contains(&format!("glyph-source-{key}=none\n")),
            "{text}"
        );
    }
    act(&mut tab, &shared, "end.layer.new-frit");
    let made = act(&mut tab, &shared, "enter.layer.new-frit");
    apply(&mut shared, &made);
    let frit = forms::set_read::read(&shared, "new-font-set").expect("the saved set");
    for field in ranges {
        assert_eq!(frit.shown(field), forms::words::LEAVE_EMPTY);
    }
}

#[test]
fn restoring_the_default_removes_only_the_range_override() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let text = "# My set\nname=mine\nglyph-source=font\nglyph-source-box=auto\nglyph-source-braille=sprites\n\nsource=builtin:vtium-builtin\n# Keep these lines\nsource=font:Other\ncover=U+0000-U+FFFF\n";
    shared
        .change(Change::new(
            "mine",
            Edit::FontSet {
                frit: "mine".to_owned(),
                edit: FontSetEdit::Keep(text.to_owned()),
            },
        ))
        .expect("add the set");
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 80, 25, true);
    go_to(&mut tab, &shared, |i| {
        *i == Item::FontSet("mine".to_owned())
    });
    act(&mut tab, &shared, forms::set_name::EDIT);
    keep_choice(&mut tab, &shared, Field::Box, "Font set (inherited)");
    assert_eq!(
        tab.form().unwrap().frit.shown(Field::Box),
        "Font set (inherited)"
    );
    act(&mut tab, &shared, "end.layer.new-frit");
    let made = act(&mut tab, &shared, "enter.layer.new-frit");
    let Edit::FontSet {
        edit: FontSetEdit::Keep(saved),
        ..
    } = &one_change(&made).edit
    else {
        panic!("missing edit")
    };
    assert_eq!(*saved, text.replace("glyph-source-box=auto\n", ""));
}

#[test]
fn a_collection_offers_the_face_the_console_opens_by_path() {
    use vtium_config_core::discover::Described;
    use vtium_config_core::fontset::roles::Style;
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let mut files = shared.found.fonts.files().to_vec();
    let file = files
        .iter_mut()
        .find(|f| f.resource.active(&shared.document().content().active))
        .expect("active font");
    let Some(Described::Font(d)) = &mut file.described else {
        panic!("no face")
    };
    d.faces[0].family = "Collection".into();
    d.faces[0].style = "Regular".into();
    let mut bold = d.faces[0].clone();
    bold.style = "Bold".into();
    d.faces.push(bold);
    shared.found.fonts = found::Fonts::new(files);
    let choices = new_frit::choices(&shared, Field::Style(Style::Bold), &Default::default());
    assert!(choices.choices.iter().any(|c| c.name == "Collection"));
    assert!(!choices.choices.iter().any(|c| c.name == "Collection Bold"));
}

#[test]
fn the_drawing_rows_show_what_the_console_uses_when_settings_override_the_set() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    shared
        .change(Change::new(
            "drawing",
            Edit::Text("version = 1\nglyph-source=font\nglyph-source-box=auto\n".into()),
        ))
        .unwrap();
    let mut tab = form_open(&shared);
    let frit = &tab.form().unwrap().frit;
    assert_eq!(frit.shown(Field::Box), "Auto (from vtium.conf)");
    assert_eq!(frit.shown(Field::Blocks), "Font set (from vtium.conf)");
    keep_choice(&mut tab, &shared, Field::Box, forms::words::BOX_OWN);
    let set = &tab.form().unwrap().frit;
    assert_eq!(
        set.shown(Field::Box),
        "vtium sprites · vtium.conf uses Auto"
    );
    assert!(set.text().contains("glyph-source-box=sprites"));
}
