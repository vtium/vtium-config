//! The Looks tab driven through its `Tab` methods on the screen map's
//! machine and the large one: every row of each of its nodes, a kept pick
//! of each card line's list box as one change, the sizes a bitmap font
//! supplies, Left and Right, the typed name, Activate on a look, Space on
//! a color scheme, `u`, `p`, `w` and its question, the search, F1, Find,
//! and the clicks on the places the tab returns.
//!
//! References:
//! - ADR-1206 D2: a tab's update returns commands, and the shell makes each change in one place.
//! - ADR-1403 D11, "The list box", "Search, on ?", "F1, help for what is highlighted", and "Fonts the configuration uses but has not activated".
//! - ADR-1205 D7: a look offers the sizes its fonts supply.

mod common;

use common::{
    act, apply, click, go_to, machines, one_change, open_search, screen, search_key, search_type,
    type_in,
};
use std::path::PathBuf;

use vtium_config_core::batch::{Change as Batch, Folders, Start, View};
use vtium_config_core::document::{Change, ConfEdit, Edit, FontSetEdit};
use vtium_config_core::found;
use vtium_config_core::preview::Shows;
use vtium_config_core::ui::shared::FontReads;
use vtium_config_core::ui::{Action, Carries, Change as UiChange, Command, Live, Request, Shared};
use vtium_config_tab_looks::Looks;
use vtium_config_tab_looks::card::{self, Line};
use vtium_config_tab_looks::list::{self, Item, Scheme};
use vtium_config_tab_looks::schemes;
use vtium_config_tab_looks::words;
use vtium_config_widgets::contract;
use vtium_config_widgets::keys::{Code, Key};
use vtium_config_widgets::tab::{Choices, Searchable, Tab};

/// The first look.
fn a_look(i: &Item) -> bool {
    matches!(i, Item::Look(n) if vtium_config_tab_looks::list::builtin(n).is_none())
}

/// The tab, drawn once at 100×30, with its first look's card open on the
/// line `line`.
fn card_on(shared: &Shared, line: Line) -> Looks {
    let mut tab = Looks::new(true);
    screen(&tab, shared, 100, 30, true);
    go_to(&mut tab, shared, a_look);
    act(&mut tab, shared, "enter.view.looks");
    common::card_line(&mut tab, shared, line);
    screen(&tab, shared, 100, 30, true);
    tab
}

/// The look the card shows, as the document holds it now.
fn shown_look(tab: &Looks, shared: &Shared) -> list::Look {
    let name = tab.card().map(|c| c.name.clone()).unwrap_or_default();
    list::look(shared.document().text(), &name).unwrap_or_default()
}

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

/// A machine whose first look draws the font set `term`, whose text font
/// is the screen map's Terminus strike, 8×16 pixels, which nothing
/// activates, and whose second font is Noto Color Emoji, which fails the
/// trust rule.
fn bitmap_machine() -> (Shared, String) {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let look = common::own_look(&shared).name;
    let done = shared.change(Change::new(
        "term",
        Edit::All(vec![
            Edit::FontSet {
                frit: "term".to_owned(),
                edit: FontSetEdit::Keep(
                    "source=font:Terminus\nsource=font:Noto Color Emoji\n".to_owned(),
                ),
            },
            Edit::Conf(vec![ConfEdit::LookKey {
                name: look.clone(),
                key: "font-name",
                value: Some("term".to_owned()),
            }]),
        ]),
    ));
    assert!(done.is_ok(), "{done:?}");
    (shared, look)
}

/// A way to reach a state of the tab by its keys.
type Reach<'a> = Box<dyn Fn(&mut Looks) + 'a>;

#[test]
fn every_row_of_every_node_acts_and_stays_on_the_tab_s_nodes() {
    let nodes = [
        "looks",
        "looks-resources",
        "looks.look",
        "looks.look.list",
        "looks.font-set-name",
        "looks.look.typing",
        "looks.font-set",
        "looks.palette",
        "looks.pointer",
        "looks.scheme-name",
        "looks.scheme-edit",
        "looks.scheme-edit.list",
        "looks.scheme-edit.typing",
    ];
    let ours = |n: &str| nodes.contains(&n) || matches!(n, "any.search.list" | "looks.new-frit");
    for (machine, build) in machines() {
        let shared = build();
        // each state of the tab, reached by its keys
        let states: Vec<(&str, Reach<'_>)> = vec![
            (
                "looks",
                Box::new(|t: &mut Looks| {
                    go_to(t, &shared, a_look);
                }),
            ),
            (
                "looks-resources",
                Box::new(|t: &mut Looks| {
                    go_to(t, &shared, |i| matches!(i, Item::Scheme(_)));
                }),
            ),
            (
                "looks.look",
                Box::new(|t: &mut Looks| {
                    go_to(t, &shared, a_look);
                    act(t, &shared, "enter.view.looks");
                }),
            ),
            (
                "looks.look.list",
                Box::new(|t: &mut Looks| {
                    go_to(t, &shared, a_look);
                    act(t, &shared, "enter.view.looks");
                    common::card_line(t, &shared, Line::Size);
                    act(t, &shared, "list.font-sizes");
                }),
            ),
            (
                "any.search.list",
                Box::new(|t: &mut Looks| {
                    go_to(t, &shared, a_look);
                    act(t, &shared, "enter.view.looks");
                    common::card_line(t, &shared, Line::Font);
                    act(t, &shared, "enter.layer.look");
                }),
            ),
            (
                "looks.look.typing",
                Box::new(|t: &mut Looks| {
                    go_to(t, &shared, a_look);
                    act(t, &shared, "enter.view.looks");
                    act(t, &shared, "enter.layer.look");
                }),
            ),
            (
                "looks.font-set",
                Box::new(|t: &mut Looks| {
                    go_to(t, &shared, |i| matches!(i, Item::FontSet(_)));
                    act(t, &shared, "enter.view.looks");
                }),
            ),
            (
                "looks.palette",
                Box::new(|t: &mut Looks| {
                    go_to(t, &shared, |i| matches!(i, Item::Scheme(_)));
                    act(t, &shared, "enter.view.looks");
                }),
            ),
            (
                "looks.pointer",
                Box::new(|t: &mut Looks| {
                    go_to(t, &shared, |i| matches!(i, Item::Pointer(_)));
                    act(t, &shared, "enter.view.looks");
                }),
            ),
            (
                "looks.scheme-name",
                Box::new(|t: &mut Looks| {
                    go_to(t, &shared, |i| matches!(i, Item::Scheme(_)));
                    act(t, &shared, "n.view.resources");
                }),
            ),
            (
                "looks.scheme-edit",
                Box::new(|t: &mut Looks| {
                    go_to(
                        t,
                        &shared,
                        |i| matches!(i, Item::Scheme(s) if schemes::kind(&shared, s) == schemes::Kind::Own),
                    );
                    act(t, &shared, "e.view.resources");
                }),
            ),
            (
                "looks.scheme-edit.list",
                Box::new(|t: &mut Looks| {
                    go_to(
                        t,
                        &shared,
                        |i| matches!(i, Item::Scheme(s) if schemes::kind(&shared, s) == schemes::Kind::Own),
                    );
                    act(t, &shared, "e.view.resources");
                    act(t, &shared, "enter.layer.scheme-edit");
                }),
            ),
            (
                "looks.scheme-edit.typing",
                Box::new(|t: &mut Looks| {
                    go_to(
                        t,
                        &shared,
                        |i| matches!(i, Item::Scheme(s) if schemes::kind(&shared, s) == schemes::Kind::Own),
                    );
                    act(t, &shared, "e.view.resources");
                    act(t, &shared, "hash.layer.scheme-edit");
                }),
            ),
        ];
        for (node, reach) in &states {
            let rows: Vec<&'static str> = contract::node(node)
                .map(|n| n.rows().map(|r| r.id).collect())
                .unwrap_or_default();
            assert!(!rows.is_empty(), "{node} has no rows");
            for row in rows {
                let mut tab = Looks::new(true);
                screen(&tab, &shared, 100, 30, true);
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
fn each_card_line_s_list_box_keeps_a_pick_as_one_change() {
    for (machine, build) in machines() {
        for line in [
            Line::FontSet,
            Line::Size,
            Line::Palette,
            Line::Vtlook,
            Line::Pointer,
        ] {
            let mut shared = build();
            let mut tab = card_on(&shared, Line::Name);
            common::card_line(&mut tab, &shared, line);
            let row = match line {
                Line::FontSet => "list.font-sets",
                Line::Size => "list.font-sizes",
                Line::Palette => "list.palettes",
                Line::Vtlook => "list.look-effects",
                _ => "list.pointer-themes",
            };
            act(&mut tab, &shared, row);
            assert_eq!(tab.node(), "looks.look.list", "{machine} {line:?}");
            let look = shown_look(&tab, &shared);
            let choices = card::choices(&shared, &look, line);
            // a choice other than the look's own, the first where the look
            // sets its own value and the last otherwise
            let target = match choices.current {
                Some(0) => choices.count() - 1,
                _ => 0,
            };
            let from = choices.current.unwrap_or(0);
            let (key, n) = if target > from {
                ("down.layer.list", target - from)
            } else {
                ("up.layer.list", from - target)
            };
            for _ in 0..n {
                assert!(act(&mut tab, &shared, key).is_empty());
            }
            let made = act(&mut tab, &shared, "enter.layer.list");
            assert_eq!(made.len(), 1, "{machine} {line:?}: {made:?}");
            let change = one_change(&made);
            match &change.edit {
                Edit::Conf(edits) => assert!(
                    matches!(edits.as_slice(), [ConfEdit::LookKey { name, key, value }]
                        if *name == look.name && Some(*key) == line.key() && *value == choices.keep(target)),
                    "{machine} {line:?}: {edits:?}"
                ),
                other => panic!("{machine} {line:?}: {other:?}"),
            }
            assert_eq!(tab.node(), "looks.look");
            apply(&mut shared, &made);
            let now = card::choices(&shared, &shown_look(&tab, &shared), line);
            assert_eq!(now.current, Some(target), "{machine} {line:?}");
            // Esc closes a list box and changes nothing
            act(&mut tab, &shared, row);
            assert!(act(&mut tab, &shared, "esc.layer.list").is_empty());
            assert_eq!(tab.node(), "looks.look");
        }
    }
}

/// A bitmap font's sizes name the character cell each strike draws, and
/// the grid that cell gives on the first display once one is connected,
/// so the size list shows them beside each size.
///
/// References:
/// - The UI spec's gaps.md, looks 5: the size list shows each size's cell and grid beside it.
#[test]
fn a_bitmap_text_font_offers_only_the_sizes_its_strikes_draw() {
    let (mut shared, _) = bitmap_machine();
    shared.machine.display = None;
    let mut tab = card_on(&shared, Line::Size);
    act(&mut tab, &shared, "list.font-sizes");
    let look = shown_look(&tab, &shared);
    let c = card::choices(&shared, &look, Line::Size);
    let texts: Vec<&str> = c.choices.iter().map(|c| c.text.as_str()).collect();
    // the strike is 8×16 pixels, which 12 pt draws at 96 dpi; the look
    // keeps its own 11 pt as a choice of its own
    assert_eq!(
        texts,
        [
            "same as every look: 12 pt",
            "automatic",
            "12 pt  8×16 px character cells",
            "11 pt, the look's own"
        ],
    );
    // on a display of 1920×1080 pixels, 8×16 cells make 240×67
    shared.machine.display = Some((1920, 1080));
    let c = card::choices(&shared, &look, Line::Size);
    assert_eq!(
        c.choices.get(2).map(|c| c.text.as_str()),
        Some("12 pt  8×16 px character cells, 240×67 characters"),
    );
    // the pick keeps the size alone
    assert_eq!(c.keep(2), Some("12".to_owned()));
    // an outline font offers the usual sizes
    let shared = vtium_config_core::fixture::padnoir::shared();
    let look = common::own_look(&shared);
    let c = card::choices(&shared, &look, Line::Size);
    assert_eq!(c.count(), 2 + vtium_config_tab_looks::sizes::USUAL.len());
}

/// Makes every face of the family `family` among the machine's fonts a
/// bitmap face with the strikes `strikes`, each a width and a height in
/// pixels.
fn with_strikes(shared: &mut Shared, family: &str, strikes: &[(u32, u32)]) {
    use vtium_config_core::discover::Described;
    use vtium_font_helper::describe::Strike;
    let mut files = shared.found.fonts.files().to_vec();
    for file in &mut files {
        if let Some(Described::Font(d)) = &mut file.described {
            for face in d.faces.iter_mut().filter(|f| f.family == family) {
                face.outline = false;
                face.strikes = strikes
                    .iter()
                    .map(|&(width, height)| Strike { width, height })
                    .collect();
            }
        }
    }
    shared.found.fonts = found::fonts::Fonts::new(files);
}

/// A size whose character cell is smaller than the look's `min-cell`
/// draws in the next font of the look's chain, so the size list says so
/// and gives no grid for it; a size that meets it keeps its grid.
///
/// References:
/// - The UI spec's gaps.md, looks 5: the size list shows each size's cell and grid beside it.
/// - ADR-1304 D7: where the font's cell is smaller than `min-cell`, vtium draws the next font.
#[test]
fn a_size_below_the_look_s_min_cell_says_another_font_draws_it() {
    let (mut shared, look) = bitmap_machine();
    with_strikes(&mut shared, "Terminus", &[(6, 12), (8, 16)]);
    let done = shared.change(Change::new(
        "min-cell",
        Edit::Conf(vec![ConfEdit::LookKey {
            name: look,
            key: "min-cell",
            value: Some("8x16".to_owned()),
        }]),
    ));
    assert!(done.is_ok(), "{done:?}");
    shared.machine.display = Some((1920, 1080));
    let tab = card_on(&shared, Line::Size);
    let c = card::choices(&shared, &shown_look(&tab, &shared), Line::Size);
    let texts: Vec<&str> = c.choices.iter().map(|c| c.text.as_str()).collect();
    // 9 pt draws the 6×12 strike and 12 pt the 8×16 one, at 96 dpi
    assert_eq!(
        texts.get(2..4),
        Some(
            &[
                words::size_under_min_cell("9 pt ", (6, 12), (8, 16)).as_str(),
                words::size_with_cell("12 pt", (8, 16), Some((240, 67))).as_str(),
            ][..]
        ),
        "{texts:?}"
    );
    // the built-in look default draws Cullet Mono where its cell is at
    // least 8×16, with no section of its own to say so
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    with_strikes(&mut shared, "Cullet Mono", &[(7, 14), (8, 16)]);
    let first = vtium_config_core::look::first_font(vtium_settings::looks::BuiltinLook::Default);
    let done = shared.change(Change::new(
        "cullet-mono",
        Edit::FontSet {
            frit: first.unwrap_or_default(),
            edit: FontSetEdit::Keep("source=font:Cullet Mono\n".to_owned()),
        },
    ));
    assert!(done.is_ok(), "{done:?}");
    let default = list::look(shared.document().text(), "default").unwrap_or_default();
    let c = card::choices(&shared, &default, Line::Size);
    let texts: Vec<&str> = c.choices.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(
        texts.get(2),
        Some(&words::size_under_min_cell("11 pt", (7, 14), (8, 16)).as_str()),
        "{texts:?}"
    );
}

/// A look whose font set names a family by `font:` draws from one file,
/// the one the font helper's search finds: a file named for the family
/// first, else the first that holds a Regular face of it. The size list
/// shows that file's strikes alone, so where two files hold strikes of
/// one height and different widths, as Misc Fixed's 6×13, 7×13 and 8×13
/// do, it shows the width of the strike vtium draws.
///
/// References:
/// - The UI spec's gaps.md, looks 5: the size list shows each size's cell and grid beside it.
/// - ADR-1200 D1: a `font:` source is a console font of that name, else an installed outline font of that family.
#[test]
fn a_family_s_sizes_are_the_strikes_of_the_file_vtium_draws() {
    use vtium_config_core::discover::Described;
    use vtium_font_helper::describe::Strike;
    let (mut shared, look) = bitmap_machine();
    // three files of Misc Fixed, made from the screen map's Terminus file
    let terminus = shared
        .found
        .fonts
        .files()
        .iter()
        .find(|f| f.family() == Some("Terminus"))
        .cloned()
        .expect("the screen map's Terminus file");
    let mut files = shared.found.fonts.files().to_vec();
    let fixed = [
        ("6x13.otb", "SemiCondensed", &[(6, 13)][..]),
        ("7x13.otb", "Regular", &[(7, 13), (7, 14)][..]),
        ("8x13.otb", "Regular", &[(8, 13)][..]),
        ("MiscFixed.otb", "SemiCondensed", &[(5, 13)][..]),
    ];
    let add = |files: &mut Vec<found::fonts::FontFile>,
               (name, style, strikes): (&str, &str, &[(u32, u32)])| {
        let mut file = terminus.clone();
        file.resource.path = PathBuf::from("/usr/share/fonts/misc").join(name);
        if let Some(Described::Font(d)) = &mut file.described {
            for face in &mut d.faces {
                "Misc Fixed".clone_into(&mut face.family);
                style.clone_into(&mut face.style);
                face.strikes = strikes
                    .iter()
                    .map(|&(width, height)| Strike { width, height })
                    .collect();
            }
        }
        files.push(file);
    };
    for f in fixed.iter().take(3) {
        add(&mut files, *f);
    }
    shared.found.fonts = found::fonts::Fonts::new(files.clone());
    let done = shared.change(Change::new(
        "fixed",
        Edit::All(vec![
            Edit::FontSet {
                frit: "fixed".to_owned(),
                edit: FontSetEdit::Keep("source=font:Misc Fixed\n".to_owned()),
            },
            Edit::Conf(vec![ConfEdit::LookKey {
                name: look,
                key: "font-name",
                value: Some("fixed".to_owned()),
            }]),
        ]),
    ));
    assert!(done.is_ok(), "{done:?}");
    shared.machine.display = None;
    let tab = card_on(&shared, Line::Size);
    let c = card::choices(&shared, &shown_look(&tab, &shared), Line::Size);
    let texts: Vec<&str> = c.choices.iter().map(|c| c.text.as_str()).collect();
    // 7x13.otb is the first file with a Regular face: 10 pt draws its
    // 7×13 strike and 11 pt its 7×14 one, at 96 dpi
    assert_eq!(
        texts.get(2..4),
        Some(
            &[
                words::size_with_cell("10 pt", (7, 13), None).as_str(),
                words::size_with_cell("11 pt", (7, 14), None).as_str(),
            ][..]
        ),
        "{texts:?}"
    );
    assert_eq!(c.count(), 4, "no other size: {texts:?}");
    // a file named for the family comes first, whatever its style
    if let Some(f) = fixed.get(3) {
        add(&mut files, *f);
    }
    shared.found.fonts = found::fonts::Fonts::new(files);
    let c = card::choices(&shared, &shown_look(&tab, &shared), Line::Size);
    assert_eq!(
        c.choices.get(2).map(|c| c.text.as_str()),
        Some(words::size_with_cell("10 pt", (5, 13), None).as_str()),
    );
}

/// `n` and `p` on a card open the next and the previous look's card, the
/// built-in looks included, on the same line, and change nothing. Past
/// either end the card stays, and Esc goes back to the list with the
/// look the card shows highlighted.
///
/// References:
/// - The UI spec's gaps.md, looks 3: a look's card offers keys for the next and previous look.
#[test]
fn the_card_s_keys_open_the_next_and_the_previous_look() {
    for (machine, build) in machines() {
        let shared = build();
        let looks: Vec<String> = list::items(&shared)
            .into_iter()
            .filter_map(|i| match i {
                Item::Look(n) => Some(n),
                _ => None,
            })
            .collect();
        let mut tab = card_on(&shared, Line::Palette);
        // the look this console draws comes first, so the card goes on to
        // the next look first
        assert!(act(&mut tab, &shared, "next.layer.look").is_empty());
        let first = shown_look(&tab, &shared).name;
        let at = looks.iter().position(|n| *n == first).unwrap();
        assert!(at > 0, "{machine}: a look comes before {first}");
        assert!(act(&mut tab, &shared, "previous.layer.look").is_empty());
        let card = tab.card().unwrap();
        assert_eq!(card.name, looks[at - 1], "{machine}");
        assert_eq!(card.line(), Some(Line::Palette), "{machine}");
        assert_eq!(tab.node(), "looks.look", "{machine}");
        assert!(act(&mut tab, &shared, "next.layer.look").is_empty());
        assert_eq!(tab.card().unwrap().name, first, "{machine}");
        // past the last look the card stays
        for _ in at..looks.len() {
            act(&mut tab, &shared, "next.layer.look");
        }
        assert_eq!(
            tab.card().unwrap().name,
            *looks.last().unwrap(),
            "{machine}"
        );
        // and past the first
        for _ in 0..=looks.len() {
            act(&mut tab, &shared, "previous.layer.look");
        }
        assert_eq!(tab.card().unwrap().name, looks[0], "{machine}");
        act(&mut tab, &shared, "esc.layer.look");
        assert_eq!(
            tab.highlighted(&shared),
            Some(Item::Look(looks[0].clone())),
            "{machine}"
        );
    }
}

/// The bar names what `[n]` makes in the list: a new look on a look, and
/// a new font set on a font set. On a color scheme the row's own label
/// stands, and a look's card names no new item, since `n` there opens the
/// next look's card.
///
/// References:
/// - The UI spec's gaps.md, looks 9: the bar names what `n` makes.
/// - The UI spec's looks.md, "How do I make a font set from a font for each role?": `[n] New font set` on a font set and `[n] New look` on a look.
#[test]
fn n_names_on_the_bar_what_it_makes() {
    let shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    let label = |tab: &Looks| {
        tab.bar_labels(&shared)
            .into_iter()
            .find(|(row, _)| *row == "n.view.looks")
            .map(|(_, l)| l)
    };
    go_to(&mut tab, &shared, a_look);
    assert_eq!(label(&tab).as_deref(), Some(words::NEW_LOOK));
    go_to(&mut tab, &shared, |i| matches!(i, Item::FontSet(_)));
    assert_eq!(label(&tab).as_deref(), Some(words::NEW_FONT_SET));
    go_to(&mut tab, &shared, |i| matches!(i, Item::Scheme(_)));
    assert_eq!(label(&tab), None);
    // a look's card names no new item
    go_to(&mut tab, &shared, a_look);
    act(&mut tab, &shared, "enter.view.looks");
    assert_eq!(label(&tab), None);
}

#[test]
fn left_and_right_step_a_line_as_one_change() {
    for (machine, build) in machines() {
        let mut shared = build();
        let mut tab = card_on(&shared, Line::Palette);
        let before = card::choices(&shared, &shown_look(&tab, &shared), Line::Palette).current;
        let made = act(&mut tab, &shared, "right.layer.look");
        one_change(&made);
        apply(&mut shared, &made);
        let after = card::choices(&shared, &shown_look(&tab, &shared), Line::Palette).current;
        assert_eq!(after, before.map(|b| b + 1), "{machine}");
        let made = act(&mut tab, &shared, "left.layer.look");
        one_change(&made);
        apply(&mut shared, &made);
        let back = card::choices(&shared, &shown_look(&tab, &shared), Line::Palette).current;
        assert_eq!(back, before, "{machine}");
        // the name has no choices to step
        let mut tab = card_on(&shared, Line::Name);
        assert!(act(&mut tab, &shared, "right.layer.look").is_empty());
    }
}

#[test]
fn a_typed_name_renames_the_look_as_one_change_or_says_why_not() {
    for (machine, build) in machines() {
        let mut shared = build();
        let mut tab = card_on(&shared, Line::Name);
        act(&mut tab, &shared, "enter.layer.look");
        assert_eq!(tab.node(), "looks.look.typing");
        act(&mut tab, &shared, "backspace.typing");
        type_in(&mut tab, &shared, "char.typing", "-evening");
        let made = act(&mut tab, &shared, "enter.typing");
        let change = one_change(&made);
        assert!(
            matches!(&change.edit, Edit::Conf(e) if matches!(e.as_slice(), [ConfEdit::LookRename { .. }])),
            "{machine}"
        );
        apply(&mut shared, &made);
        assert_eq!(tab.node(), "looks.look");
        assert!(
            shown_look(&tab, &shared).name.ends_with("-evening"),
            "{machine}"
        );
        // a name with a space is refused: the entry stays, offered again,
        // and says why; the name typed next replaces it whole
        act(&mut tab, &shared, "enter.layer.look");
        type_in(&mut tab, &shared, "char.typing", "a x");
        let made = act(&mut tab, &shared, "enter.typing");
        assert_eq!(said(&made).len(), 1, "{machine}: {made:?}");
        assert_eq!(tab.node(), "looks.look.typing");
        type_in(&mut tab, &shared, "char.typing", "ax");
        let made = act(&mut tab, &shared, "enter.typing");
        assert!(
            matches!(&one_change(&made).edit, Edit::Conf(e) if matches!(e.as_slice(), [ConfEdit::LookRename { new, .. }] if new == "ax")),
            "{machine}: {made:?}"
        );
        apply(&mut shared, &made);
        act(&mut tab, &shared, "enter.layer.look");
        assert!(act(&mut tab, &shared, "esc.typing").is_empty());
        assert_eq!(tab.node(), "looks.look");
    }
}

#[test]
fn a_look_whose_fonts_are_not_all_active_says_so_and_activates_them_as_one_change() {
    let (mut shared, look) = bitmap_machine();
    let mut tab = card_on(&shared, Line::Name);
    common::card_roles(&mut tab, &shared);
    let all = common::rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    assert!(all.contains("1 font not active · [A] Activate"), "{all}");
    assert!(
        all.contains(vtium_config_core::fontuse::words::NOT_ACTIVE),
        "{all}"
    );
    assert!(
        all.contains(vtium_config_core::fontuse::words::FAILS_TRUST),
        "{all}"
    );
    let made = act(&mut tab, &shared, "shift-a.layer.look");
    let change = one_change(&made);
    let Edit::All(edits) = &change.edit else {
        panic!("{change:?}");
    };
    // the Terminus strike only: Noto Color Emoji fails the trust rule
    assert_eq!(
        edits.as_slice(),
        [Edit::Active {
            path: "/usr/share/fonts/misc/ter-u16n.otb".into(),
            change: Some(Batch::Activate),
        }]
    );
    assert_eq!(said(&made).len(), 1);
    apply(&mut shared, &made);
    let all = common::rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    assert!(!all.contains("not active · [A] Activate"), "{all}");
    assert!(
        all.contains(vtium_config_core::fontuse::words::NOT_ALL_ACTIVE),
        "{all}"
    );
    // the list's row keeps the mark of the font that cannot be activated,
    // in a column of its own beside the look's name
    act(&mut tab, &shared, "esc.layer.look");
    let all = common::rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    assert!(
        common::listed(&all, &look, &words::fonts_not_active(1)),
        "{all}"
    );
}

#[test]
fn a_look_s_fonts_are_judged_against_the_batch_the_shared_state_holds() {
    let (mut shared, _) = bitmap_machine();
    let mut tab = card_on(&shared, Line::Name);
    common::card_roles(&mut tab, &shared);
    let all = common::rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    assert!(all.contains("1 font not active · [A] Activate"), "{all}");
    // the loop reads the batch again, which now activates the Terminus
    // strike, and the card judges against it without a change of the
    // document
    let Some(reads) = shared.fonts.reads().cloned() else {
        panic!("the fixture holds no batch");
    };
    let start = Start {
        fresh: vtium_settings::batch::Batch::default(),
        folders: Folders {
            package: PathBuf::new(),
            admin: PathBuf::new(),
        },
        trust: vtium_settings::Trust::running_as(0),
    };
    let view = View::new(Some(b"/usr/share/fonts/misc/ter-u16n.otb\n"), &start);
    shared.read_fonts(FontReads { view, ..reads });
    let all = common::rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    assert!(!all.contains("not active · [A] Activate"), "{all}");
    assert!(all.contains("● active"), "{all}");
}

#[test]
fn what_a_look_misses_says_why_for_each_font() {
    let (shared, _) = bitmap_machine();
    let mut tab = card_on(&shared, Line::Name);
    common::card_roles(&mut tab, &shared);
    act(&mut tab, &shared, "enter.layer.look");
    let all = common::rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    assert!(
        all.contains("Regular: ter-u16n.otb is installed but ○ not active."),
        "{all}"
    );
    assert!(
        all.contains("NotoColorEmoji.ttf is ○ not active and fails the trust rule"),
        "{all}"
    );
    assert!(all.contains("[A] activates the 1 font"), "{all}");
    assert!(act(&mut tab, &shared, "esc.layer.look").is_empty());
    assert_eq!(tab.node(), "looks.look");
}

#[test]
fn space_activates_a_scheme_file_and_a_built_in_scheme_is_always_active() {
    let shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    go_to(&mut tab, &shared, |i| {
        matches!(i, Item::Scheme(Scheme::BuiltIn("vga")))
    });
    assert_eq!(tab.node(), "looks-resources");
    let offers_space = |tab: &Looks| {
        tab.bar(&shared)
            .iter()
            .any(|r| r.id == "space.view.resources")
    };
    // Space cannot act on a built-in scheme, so the bar leaves it off
    assert!(!offers_space(&tab));
    let made = act(&mut tab, &shared, "space.view.resources");
    assert_eq!(said(&made), ["vga is built in and always active."]);
    // the pointer theme Adwaita is trusted and not active
    let at = go_to(&mut tab, &shared, |i| matches!(i, Item::Pointer(_)));
    let adwaita = list::items(&shared)
        .iter()
        .skip(at)
        .position(|i| i.name(&shared) == "Adwaita")
        .unwrap_or(0);
    for _ in 0..adwaita {
        act(&mut tab, &shared, "down.view");
    }
    assert!(offers_space(&tab));
    let made = act(&mut tab, &shared, "space.view.resources");
    let change = one_change(&made);
    assert_eq!(
        change.edit,
        Edit::Active {
            path: "/usr/share/icons/Adwaita".into(),
            change: Some(Batch::Activate),
        }
    );
}

/// `u` hands a look to the live console's module in every terminal, so
/// the module, which knows the terminal, uses it or says why not in the
/// words every screen uses, and the tab has no words of its own for
/// that. On a font set, Use says that it acts on a look.
#[test]
fn u_hands_the_look_to_the_live_module_in_every_terminal() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    go_to(&mut tab, &shared, a_look);
    for live in [Live::On, Live::NotVtium, Live::OpsOff, Live::Asking] {
        shared.console.live = live;
        let made = act(&mut tab, &shared, "u.view.looks");
        assert!(
            matches!(made.as_slice(), [Command::Change(UiChange::Use(n))] if n == "big"),
            "{live:?}: {made:?}"
        );
    }
    go_to(&mut tab, &shared, |i| matches!(i, Item::FontSet(_)));
    let made = act(&mut tab, &shared, "u.view.looks");
    assert!(
        matches!(made.as_slice(), [Command::Change(UiChange::Say(m))] if m.line == words::USE_A_LOOK),
        "{made:?}"
    );
}

#[test]
fn p_switches_the_preview_and_the_preview_names_its_font() {
    let shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    go_to(&mut tab, &shared, a_look);
    let p = tab.preview(&shared).unwrap_or_else(|| panic!("no preview"));
    assert_eq!(p.font.as_deref(), Some("proof"));
    assert!(
        matches!(p.shows, Shows::Size { points: 11, .. }),
        "{:?}",
        p.shows
    );
    assert!(p.place.is_some());
    let sample = p.article;
    let mut pages = vec![sample];
    for _ in 0..3 {
        assert!(act(&mut tab, &shared, "s.view.looks").is_empty());
        let changed = tab.preview(&shared).expect("a test card");
        assert_eq!(changed.font, p.font);
        assert!(!pages.contains(&changed.article), "a different page");
        pages.push(changed.article);
    }
    go_to(&mut tab, &shared, |i| matches!(i, Item::FontSet(_)));
    assert!(tab.bar(&shared).iter().any(|r| r.id == "s.view.looks"));
    assert_eq!(
        tab.preview(&shared).expect("the same page").article,
        pages[3]
    );
    for page in pages {
        act(&mut tab, &shared, "s.view.looks");
        assert_eq!(tab.preview(&shared).expect("a set page").article, page);
    }
    go_to(&mut tab, &shared, a_look);
    act(&mut tab, &shared, "p.view.looks");
    assert!(
        tab.preview(&shared)
            .is_some_and(|p| matches!(p.shows, Shows::Font { detail: false }))
    );
    // a color scheme shows its colors, and a pointer theme previews its
    // pointers
    go_to(&mut tab, &shared, |i| matches!(i, Item::Scheme(_)));
    assert!(tab.preview(&shared).is_none());
    go_to(&mut tab, &shared, |i| matches!(i, Item::Pointer(_)));
    let p = tab.preview(&shared).unwrap_or_else(|| panic!("no preview"));
    assert!(
        matches!(p.shows, Shows::Pointers { theme } if theme == std::path::Path::new("/usr/share/vtium/pointers.svg")),
        "{:?}",
        p.shows
    );
    assert!(p.font.is_none() && p.place.is_some());
}

#[test]
fn w_asks_first_and_only_a_yes_lets_programs_resize_the_grid() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    let made = act(&mut tab, &shared, "window-ops.view.looks");
    let [Command::Request(Request::Ask { question, then })] = made.as_slice() else {
        panic!("{made:?}");
    };
    // one name for the switch: the Settings tab's group title, on the
    // More menu's item and in the question, which names the key too
    let title = vtium_settings::keys::SECTIONS
        .iter()
        .flat_map(|s| s.groups)
        .find(|g| g.keys.iter().any(|k| k.name == "allow-window-ops"))
        .map(|g| g.title)
        .unwrap_or_else(|| panic!("no group holds allow-window-ops"));
    let row = vtium_config_widgets::contract::buttons("looks")
        .into_iter()
        .find(|r| r.id == "window-ops.view.looks")
        .unwrap_or_else(|| panic!("no w on the Looks bar"));
    assert!(
        row.label.eq_ignore_ascii_case(title),
        "{} and {title}",
        row.label
    );
    assert!(
        question.contains(title) && question.contains("allow-window-ops"),
        "{question}"
    );
    assert!(
        made.iter()
            .all(|c| !matches!(c, Command::Change(UiChange::Document(_))))
    );
    let yes = tab.update(&shared, then.clone());
    let change = one_change(&yes);
    assert!(
        matches!(&change.edit, Edit::Conf(e) if matches!(e.as_slice(),
        [ConfEdit::Top { key: "allow-window-ops", value: Some(v) }] if v == "on"))
    );
    apply(&mut shared, &yes);
    let made = act(&mut tab, &shared, "window-ops.view.looks");
    assert_eq!(said(&made).len(), 1, "{made:?}");
}

#[test]
fn the_shell_s_search_filters_by_name_and_clearing_it_lists_every_item() {
    for (machine, build) in machines() {
        let shared = build();
        let mut tab = Looks::new(true);
        screen(&tab, &shared, 100, 30, true);
        go_to(&mut tab, &shared, |i| matches!(i, Item::FontSet(_)));
        let at = list::items(&shared)
            .iter()
            .position(|i| matches!(i, Item::FontSet(_)));
        assert_eq!(Searchable::highlighted(&tab), at, "{machine}");
        let mut search = Some(open_search(&tab));
        assert_eq!(search.as_ref().and_then(|s| s.highlighted()), at);
        search_type(&mut tab, &shared, &mut search, "^sol");
        let kept = search
            .as_ref()
            .map(|s| s.matches().to_vec())
            .unwrap_or_default();
        let items = list::items(&shared);
        assert!(!kept.is_empty(), "{machine}");
        assert!(
            kept.iter()
                .all(|&i| items[i].name(&shared).starts_with("sol")),
            "{machine}"
        );
        // the shell draws its own row, so the tab gives no search of its own
        assert!(tab.search().is_none(), "{machine}");
        search_key(&mut tab, &shared, &mut search, Key::plain(Code::Enter));
        assert_eq!(tab.node(), "looks-resources", "{machine}");
        let shown: Vec<usize> = tab.places(&shared).items.iter().map(|p| p.1).collect();
        assert_eq!(shown, kept, "{machine}: the list shows only the matches");
        // with the filter kept, the list's own keys move among the matches
        act(&mut tab, &shared, "end.view");
        assert_eq!(Searchable::highlighted(&tab), kept.last().copied());
        act(&mut tab, &shared, "home.view");
        assert_eq!(Searchable::highlighted(&tab), kept.first().copied());
        tab.filtered(&shared, None);
        screen(&tab, &shared, 100, 30, true);
        assert!(
            tab.places(&shared).items.len() > kept.len(),
            "{machine}: clearing lists every item again"
        );
        assert_eq!(Searchable::highlighted(&tab), kept.first().copied());
    }
}

#[test]
fn another_tab_s_request_highlights_a_font_set_or_a_look_by_its_name() {
    for (machine, build) in machines() {
        let shared = build();
        let items = list::items(&shared);
        let at = |want: &Item| items.iter().position(|i| i == want);
        let mut tab = Looks::new(true);
        screen(&tab, &shared, 100, 30, true);
        // a font set, with a look's card open over the list
        let Some(Item::FontSet(set)) = items
            .iter()
            .rev()
            .find(|i| matches!(i, Item::FontSet(_)))
            .cloned()
        else {
            panic!("{machine} has no font set");
        };
        go_to(&mut tab, &shared, a_look);
        act(&mut tab, &shared, "enter.view.looks");
        tab.show(&shared, &set);
        assert!(tab.card().is_none(), "{machine}: the card stays open");
        assert_eq!(tab.node(), "looks");
        assert_eq!(
            Searchable::highlighted(&tab),
            at(&Item::FontSet(set.clone())),
            "{machine}"
        );
        // a look, where no font set has the name
        let Some(Item::Look(look)) = items.iter().find(|i| matches!(i, Item::Look(n) if vtium_config_tab_looks::list::builtin(n).is_none())).cloned()
        else {
            panic!("{machine} has no look");
        };
        tab.show(&shared, &look);
        assert_eq!(Searchable::highlighted(&tab), at(&Item::Look(look)));
        // a name the list does not hold leaves the highlight where it is
        let before = Searchable::highlighted(&tab);
        tab.show(&shared, "no-such-font-set");
        assert_eq!(Searchable::highlighted(&tab), before, "{machine}");
        // a name the kept filter leaves out is not listed either
        let mut search = Some(open_search(&tab));
        search_type(&mut tab, &shared, &mut search, "^sol");
        search_key(&mut tab, &shared, &mut search, Key::plain(Code::Enter));
        let kept = Searchable::highlighted(&tab);
        tab.show(&shared, &set);
        assert_eq!(Searchable::highlighted(&tab), kept, "{machine}");
    }
}

#[test]
fn f1_gives_the_full_text_and_find_lists_every_item() {
    for (machine, build) in machines() {
        let shared = build();
        let mut tab = card_on(&shared, Line::Size);
        let text = tab.full_text(&shared).unwrap_or_default();
        assert!(
            text.contains(words::ITS_CHOICES) && text.contains("automatic"),
            "{machine}: {text}"
        );
        act(&mut tab, &shared, "enter.layer.look");
        act(&mut tab, &shared, "list.font-sizes");
        act(&mut tab, &shared, "esc.layer.list");
        common::card_line(&mut tab, &shared, Line::Name);
        act(&mut tab, &shared, "enter.layer.look");
        assert_eq!(tab.node(), "looks.look.typing");
        assert!(tab.full_text(&shared).is_none());
        let items = tab.find_items(&shared);
        let all = list::items(&shared);
        assert_eq!(items.len(), all.len(), "{machine}");
        assert!(
            items
                .iter()
                .any(|i| i.description.as_deref() == Some("look"))
        );
        let font_set = items
            .iter()
            .find(|i| i.description.as_deref() == Some(words::KIND_FONT_SET));
        let at = font_set.map_or(0, |i| i.index);
        let made = tab.update(
            &shared,
            Action {
                row: "enter.typing.find",
                carries: Carries::Item(at),
            },
        );
        assert!(made.is_empty());
        assert_eq!(tab.node(), "looks");
        assert!(matches!(tab.highlighted(&shared), Some(Item::FontSet(_))));
    }
}

#[test]
fn clicks_highlight_then_open_and_keep_a_list_box_s_pick() {
    for (machine, build) in machines() {
        let shared = build();
        let mut tab = Looks::new(true);
        screen(&tab, &shared, 100, 30, true);
        let places = tab.places(&shared);
        let (rect, item) = places.items[1];
        assert!(click(&mut tab, &shared, "click-row.view", rect.x + 3, rect.y).is_empty());
        assert_eq!(
            tab.highlighted(&shared),
            list::items(&shared).get(item).cloned()
        );
        let at = go_to(&mut tab, &shared, a_look);
        screen(&tab, &shared, 100, 30, true);
        let places = tab.places(&shared);
        let Some(&(rect, _)) = places.items.iter().find(|(_, i)| *i == at) else {
            panic!("{machine}: the look's row is not drawn");
        };
        click(&mut tab, &shared, "click-row.view", rect.x + 3, rect.y);
        assert_eq!(tab.node(), "looks.look", "{machine}");
        screen(&tab, &shared, 100, 30, true);
        let (rect, row) = tab.places(&shared).card[4];
        assert_eq!(Line::ALL[row], Line::Size);
        click(&mut tab, &shared, "click-row.view", rect.x + 3, rect.y);
        click(&mut tab, &shared, "click-row.view", rect.x + 3, rect.y);
        assert_eq!(tab.node(), "looks.look.list", "{machine}");
        screen(&tab, &shared, 100, 30, true);
        let list = tab
            .places(&shared)
            .list
            .unwrap_or_else(|| panic!("no list box"));
        let (r, _) = list.rows[1];
        assert!(click(&mut tab, &shared, "click-choice.layer.list", r.x + 2, r.y).is_empty());
        let made = click(&mut tab, &shared, "click-choice.layer.list", r.x + 2, r.y);
        one_change(&made);
        assert_eq!(tab.node(), "looks.look");
    }
}

#[test]
fn keys_read_no_folder() {
    for (_, build) in machines() {
        let shared = build();
        let before = found::scans();
        let mut tab = Looks::new(true);
        screen(&tab, &shared, 100, 30, true);
        for row in [
            "down.view",
            "down.view",
            "end.view",
            "home.view",
            "enter.view.looks",
        ] {
            act(&mut tab, &shared, row);
            screen(&tab, &shared, 100, 30, true);
        }
        act(&mut tab, &shared, "list.font-sizes");
        screen(&tab, &shared, 80, 25, true);
        assert_eq!(found::scans(), before);
    }
}

#[test]
fn the_font_set_line_offers_no_font_set_the_document_removes() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let done = shared.change(Change::new(
        "remove tiny5",
        Edit::FontSet {
            frit: "tiny5".to_owned(),
            edit: FontSetEdit::Remove,
        },
    ));
    assert!(done.is_ok(), "{done:?}");
    let look = common::own_look(&shared);
    let texts: Vec<String> = card::choices(&shared, &look, Line::FontSet)
        .choices
        .into_iter()
        .map(|c| c.text)
        .collect();
    assert!(texts.iter().any(|t| t == "minspec-16"), "{texts:?}");
    assert!(!texts.iter().any(|t| t == "tiny5"), "{texts:?}");
}

/// Enter and `u` act on the highlighted look, and the tab says so, so the
/// shell closes a kept search's filter; a move and `p`'s picture act on
/// no line.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 12.
#[test]
fn enter_and_u_act_on_the_highlighted_line_and_p_and_a_move_do_not() {
    let shared = machines()[0].1();
    for (row, on_line) in [
        ("enter.view.looks", true),
        ("u.view.looks", true),
        ("p.view.looks", false),
        ("down.view", false),
    ] {
        let mut tab = Looks::new(true);
        screen(&tab, &shared, 100, 30, true);
        go_to(&mut tab, &shared, a_look);
        let acted = tab.act(&shared, Action::of(row));
        assert_eq!(acted.on_line, on_line, "{row}");
    }
}

/// A first click on a row only highlights it, and the tab says it acted
/// on no line; a click on the highlighted row opens it, as Enter does,
/// and the tab says it acted on the line, so the shell closes a kept
/// search's filter.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 12.
#[test]
fn a_click_acts_on_the_line_only_where_the_line_is_highlighted() {
    use vtium_config_widgets::input::{Button, Key as Input, Mouse};
    let click_acts = |tab: &mut Looks, shared: &Shared, x: u16, y: u16| {
        let mouse = Mouse {
            button: Button::Press(0),
            col: usize::from(x),
            row: usize::from(y),
        };
        tab.act(shared, Action::key("click-row.view", Input::Mouse(mouse)))
            .on_line
    };
    let shared = machines()[0].1();
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    let (rect, _) = tab.places(&shared).items[1];
    assert!(!click_acts(&mut tab, &shared, rect.x + 3, rect.y));
    assert!(click_acts(&mut tab, &shared, rect.x + 3, rect.y));
    assert_ne!(tab.node(), "looks");
}
