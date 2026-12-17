//! The Effects tab driven through its `Tab` methods on the screen map's
//! machine and on the large machine: every row of the tab's nodes in the
//! key table, the moves and the scrolling of 200 vtlooks, the search, the
//! list of groups, the group of filters with the planned ones, the detail,
//! Space and the question before a deactivation, the clicks, F1, Find, and
//! the preview's source and place.
//!
//! References:
//! - ADR-1206 D2: update returns commands, which the shell applies.
//! - ADR-1403 D10 and D11: the nodes `effects`, `effects.filter` and
//!   `effects.effect`, and the rows the D11 overlay gives them.
//! - ADR-1205 D1, D8: Space activates or deactivates, and asks first when
//!   a look uses the resource.
//! - ADR-1304 D3, its note of 2026-11-28: the planned filters show in the
//!   tab, and a vtlook that names one reads.

mod common;

use common::{SIZES, Searching, act, click, machines, repeat, rows_of, screen, screen_searching};
use vtium_config_core::batch::Change as BatchChange;
use vtium_config_core::document::{Change as DocChange, Edit};
use vtium_config_core::fixture;
use vtium_config_core::found;
use vtium_config_core::found::effects::{Built, Group, Paths};
use vtium_config_core::preview::{Applied, Previewed, Shows};
use vtium_config_core::ui::{Action, Change, Command, Request, Shared};
use vtium_config_tab_effects::list::{self, Item};
use vtium_config_tab_effects::{Effects, words};
use vtium_config_widgets::contract;
use vtium_config_widgets::keys::{Code, Key};
use vtium_config_widgets::search::Outcome;
use vtium_config_widgets::tab::Tab;

/// The place in the list of every group of the first item named `name`.
fn index_of(tab: &Effects, shared: &Shared, name: &str) -> usize {
    tab.find_items(shared)
        .iter()
        .position(|i| i.name == name)
        .unwrap_or_else(|| panic!("no item {name}"))
}

/// The tab drawn at 100×30 with the item `name` highlighted.
fn on(shared: &Shared, name: &str) -> Effects {
    let mut tab = Effects::new(true);
    screen(&tab, shared, 100, 30, true);
    let at = index_of(&tab, shared, name);
    repeat(&mut tab, shared, "down.view", at + 1);
    tab
}

/// Makes each change in `made` on `shared`, as the shell does.
fn apply(shared: &mut Shared, made: Vec<Command>) {
    for c in made {
        if let Command::Change(Change::Document(change)) = c {
            assert!(shared.change(change).is_ok());
        }
    }
}

/// The edit a single command makes to the active resources.
fn active_edit(made: &[Command]) -> Option<Option<BatchChange>> {
    match made {
        [
            Command::Change(Change::Document(DocChange {
                edit: Edit::Active { change, .. },
                ..
            })),
        ] => Some(*change),
        _ => None,
    }
}

#[test]
fn every_row_of_the_tab_s_nodes_is_answered_without_a_panic() {
    for (machine, build) in machines() {
        for (w, h) in SIZES {
            for node in ["effects", "effects.filter", "effects.effect"] {
                let Some(n) = contract::node(node) else {
                    panic!("no node {node}");
                };
                assert!(n.rows().count() > 10, "{node} has too few rows");
                for row in n.rows() {
                    let shared = build();
                    let mut tab = Effects::new(true);
                    screen(&tab, &shared, w, h, true);
                    match node {
                        "effects.filter" => {
                            act(&mut tab, &shared, "enter.view.effects");
                        }
                        "effects.effect" => {
                            act(&mut tab, &shared, "down.view");
                            act(&mut tab, &shared, "enter.view.effects");
                        }
                        _ => {}
                    }
                    assert_eq!(tab.node(), node, "{machine}: not on {node}");
                    let made = tab.update(&shared, Action::of(row.id));
                    for c in &made {
                        assert!(
                            matches!(
                                c,
                                Command::Change(Change::Say(_) | Change::Document(_))
                                    | Command::Request(Request::Ask { .. })
                            ),
                            "{node} {}: {c:?}",
                            row.id
                        );
                    }
                    assert!(
                        [
                            "effects",
                            "effects.filter",
                            "effects.effect",
                            "any.search.list"
                        ]
                        .contains(&tab.node()),
                        "{node} {} left the tab's nodes for {}",
                        row.id,
                        tab.node()
                    );
                    let drawn = screen(&tab, &shared, w, h, true);
                    assert_eq!(rows_of(&drawn).len(), usize::from(h));
                }
            }
        }
    }
}

#[test]
fn the_large_machine_s_list_scrolls_to_its_last_item_and_back() {
    let shared = fixture::large::shared();
    let effects = &shared.found.effects;
    assert_eq!(effects.vtlooks.len(), 201);
    let all = list::items(effects, Group::All).len();
    for (w, h) in SIZES {
        let mut tab = Effects::new(true);
        screen(&tab, &shared, w, h, true);
        act(&mut tab, &shared, "end.view");
        let last = list::items(effects, Group::All).last().copied();
        assert_eq!(tab.highlighted(&shared), last);
        let text = rows_of(&screen(&tab, &shared, w, h, true)).join("\n");
        assert!(text.contains(&format!("–{all} of {all}")), "{text}");
        // the highlighted row stays in sight on the way back up
        let seen = |tab: &Effects| {
            let at = tab.highlighted(&shared);
            tab.places(&shared)
                .items
                .iter()
                .any(|(_, i)| list::items(effects, Group::All).get(*i).copied() == at)
        };
        assert!(seen(&tab), "the last item is not in sight");
        for _ in 0..40 {
            act(&mut tab, &shared, "up.view");
            screen(&tab, &shared, w, h, true);
            assert!(seen(&tab), "the highlighted item left the window");
        }
        assert!(text.contains("spatial filter · GPU"), "{text}");
        act(&mut tab, &shared, "pgup.view");
        act(&mut tab, &shared, "home.view");
        assert_eq!(tab.highlighted(&shared), None);
        let text = rows_of(&screen(&tab, &shared, w, h, true)).join("\n");
        assert!(text.contains("1–"), "{text}");
        assert!(text.contains(words::NO_FILTER), "{text}");
    }
}

#[test]
fn the_search_filters_the_large_list_as_the_person_types() {
    let shared = fixture::large::shared();
    let mut tab = Effects::new(true);
    let mut shell = Searching::default();
    screen(&tab, &shared, 80, 25, true);
    shell.open(&mut tab, &shared);
    assert_eq!(tab.node(), "effects", "the shell answers the search's node");
    assert!(tab.search().is_none(), "the tab keeps no search row");
    assert_eq!(shell.search.as_ref().map(|s| s.help()), Some("name"));
    shell.type_in(&mut tab, &shared, "^admin");
    let Some(search) = &shell.search else {
        panic!("no search");
    };
    assert_eq!(search.matches().len(), 90);
    let first = tab.highlighted(&shared);
    assert!(matches!(first, Some(Item::Vtlook(_))));
    shell.key(&mut tab, &shared, Key::plain(Code::Down));
    assert_ne!(tab.highlighted(&shared), first);
    let second = tab.highlighted(&shared);
    assert_eq!(
        shell.key(&mut tab, &shared, Key::plain(Code::Enter)),
        Outcome::Kept
    );
    assert_eq!(tab.node(), "effects");
    let text = rows_of(&screen_searching(
        &tab,
        &shared,
        80,
        25,
        true,
        shell.search.as_ref(),
    ))
    .join("\n");
    assert!(text.contains("matching ^admin"), "{text}");
    assert!(!text.contains("look-001"), "{text}");
    let Some(search) = &shell.search else {
        panic!("the filter is not kept");
    };
    let places = tab.places(&shared).items;
    assert!(!places.is_empty());
    assert!(
        places.iter().all(|(_, at)| search.is_match(*at)),
        "the list shows an item the search does not match"
    );
    // with the filter kept, the list's own Down steps among the matches,
    // and `?` resumes the shell's search on the item the tab highlights
    act(&mut tab, &shared, "down.view");
    assert_ne!(tab.highlighted(&shared), second);
    // a click highlights a listed match, and Down steps on from it
    let Some(&(rect, clicked)) = places.first() else {
        panic!("no rows");
    };
    click(&mut tab, &shared, "click-row.view", rect.x + 3, rect.y);
    act(&mut tab, &shared, "down.view");
    let after = search.matches().iter().find(|&&m| m > clicked).copied();
    let all = list::items(&shared.found.effects, Group::All);
    let third = tab.highlighted(&shared);
    assert_eq!(third, after.and_then(|m| all.get(m).copied()));
    shell.open(&mut tab, &shared);
    assert_eq!(tab.highlighted(&shared), third);
    assert_eq!(
        shell.search.as_ref().map(|s| s.typing()),
        Some(true),
        "`?` resumes the entry"
    );
    // Esc closes the row, clears the filter and lists every item again
    assert_eq!(
        shell.key(&mut tab, &shared, Key::plain(Code::Escape)),
        Outcome::Closed
    );
    assert!(shell.search.is_none());
    assert_eq!(tab.highlighted(&shared), third, "the highlight stays");
    let text = rows_of(&screen(&tab, &shared, 80, 25, true)).join("\n");
    assert!(!text.contains("matching"), "{text}");
}

#[test]
fn a_search_that_matches_nothing_highlights_and_previews_nothing() {
    let shared = fixture::padnoir::shared();
    let mut tab = Effects::new(true);
    let mut shell = Searching::default();
    screen(&tab, &shared, 100, 30, true);
    act(&mut tab, &shared, "down.view");
    shell.open(&mut tab, &shared);
    shell.type_in(&mut tab, &shared, "zzzz");
    assert_eq!(shell.search.as_ref().map(|s| s.matches().len()), Some(0));
    assert_eq!(tab.highlighted(&shared), None);
    let Some(wanted) = tab.preview(&shared) else {
        panic!("no preview");
    };
    assert!(matches!(wanted.shows, Shows::Effect(Applied::Nothing)));
    assert!(wanted.place.is_none());
    // the tab's own keys reach it while the row is open, and act on no item
    assert!(act(&mut tab, &shared, "ctrl-f.view.search").is_empty());
    assert_eq!(tab.node(), "effects");
}

/// A look that names no vtlook, with none at the top level either, draws
/// the built-in vtlook, so No filter's pane names it among its users, as
/// the look's card says it draws No filter.
///
/// References:
/// - ADR-1304 D5: the look's vtlook wins, then the top level's, then the built-in one.
#[test]
fn no_filter_is_used_by_each_look_that_names_no_vtlook() {
    let shared = fixture::padnoir::shared();
    let text = shared.document().text();
    assert!(
        !text.lines().any(|l| l.trim_start().starts_with("vtlook")),
        "the map machine names a vtlook:\n{text}"
    );
    let users = list::vtlook_users(&shared, vtium_settings::vtlook::DEFAULT);
    assert!(users.contains(&"big".to_owned()), "{users:?}");
    let tab = on(&shared, words::NO_FILTER);
    let pane = rows_of(&screen(&tab, &shared, 100, 30, false)).join("\n");
    assert!(pane.contains(&words::used_by(&users)), "{pane}");
    assert!(!pane.contains(&words::used_by(&[])), "{pane}");
}

#[test]
fn the_list_of_groups_shows_one_group() {
    for (machine, build) in machines() {
        let shared = build();
        let mut tab = Effects::new(true);
        screen(&tab, &shared, 100, 30, true);
        act(&mut tab, &shared, "enter.view.effects");
        assert_eq!(tab.node(), "effects.filter");
        repeat(&mut tab, &shared, "down.layer.list", 2);
        act(&mut tab, &shared, "enter.layer.list");
        assert_eq!(tab.node(), "effects");
        assert_eq!(tab.group(), Group::ColorMaps, "{machine}");
        act(&mut tab, &shared, "down.view");
        assert_eq!(tab.highlighted(&shared), Some(Item::Map(0)), "{machine}");
        let text = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
        assert!(text.contains("Show: Color maps ▾"), "{text}");
        assert!(!text.contains(words::NO_FILTER), "{text}");
        // Esc closes the box and changes nothing
        act(&mut tab, &shared, "up.view");
        act(&mut tab, &shared, "enter.view.effects");
        act(&mut tab, &shared, "esc.layer.list");
        assert_eq!(tab.group(), Group::ColorMaps);
        assert_eq!(tab.node(), "effects");
    }
}

#[test]
fn the_detail_scrolls_under_its_title_and_esc_goes_back_to_the_same_item() {
    let shared = fixture::large::shared();
    // forty vtlooks name scanlines, so its detail is longer than a screen
    let mut tab = on(&shared, "scanlines");
    act(&mut tab, &shared, "enter.view.effects");
    let first = rows_of(&screen(&tab, &shared, 80, 25, true));
    repeat(&mut tab, &shared, "down.layer.detail", 50);
    let scrolled = rows_of(&screen(&tab, &shared, 80, 25, true));
    assert_ne!(first, scrolled);
    assert_eq!(first.get(2), scrolled.get(2), "the title moved");
    repeat(&mut tab, &shared, "up.layer.detail", 50);
    assert_eq!(rows_of(&screen(&tab, &shared, 80, 25, true)), first);
    act(&mut tab, &shared, "esc.layer");
    assert_eq!(tab.node(), "effects");
    assert_eq!(tab.highlighted(&shared), Some(Item::Filter(6)));
    assert!(
        first.iter().any(|r| r.contains("Filter scanlines")),
        "{first:#?}"
    );
}

// The group of filters lists every filter vtium knows: the color filters,
// drawn on both paths, then the spatial filters, each marked in words
// with the paths that draw it. The package's scanlines is drawn on both
// paths, curvature on the GPU path, and crt, which has no shader file, is
// declared. Beside the list, a filter says in one line at 80 columns
// where vtium draws it, with its settings and defaults from its shader's
// header; its detail and F1 give the rest, and Space and Find say what it
// is.
#[test]
fn the_group_of_filters_says_which_paths_draw_each_filter() {
    let shared = fixture::padnoir::shared();
    let mut tab = Effects::new(false);
    screen(&tab, &shared, 80, 25, false);
    act(&mut tab, &shared, "enter.view.effects");
    repeat(&mut tab, &shared, "down.layer.list", 4);
    act(&mut tab, &shared, "enter.layer.list");
    assert_eq!(tab.group(), Group::Filters);
    let names: Vec<String> = list::items(&shared.found.effects, Group::Filters)
        .into_iter()
        .map(|i| list::name(&shared.found.effects, i))
        .collect();
    assert_eq!(
        names,
        [
            "gamma",
            "contrast",
            "tint",
            "color-blind",
            "cube",
            "levels",
            "scanlines",
            "sharpen",
            "mask",
            "curvature",
            "glow",
            "crt"
        ]
    );
    let text = rows_of(&screen(&tab, &shared, 80, 25, false));
    let row = |name: &str| {
        text.iter()
            .find(|r| r.starts_with(&format!("  {name} ")))
            .cloned()
            .unwrap_or_else(|| panic!("no row {name}\n{}", text.join("\n")))
    };
    let marks = [
        ("gamma", "color: CPU+GPU"),
        ("scanlines", "spatial: CPU+GPU"),
        ("mask", "spatial: CPU+GPU"),
        ("curvature", "spatial: GPU"),
        ("crt", "spatial: no file"),
    ];
    for (name, said) in marks {
        assert!(row(name).contains(said), "{}", row(name));
    }
    repeat(&mut tab, &shared, "down.view", 7);
    assert_eq!(tab.highlighted(&shared), Some(Item::Filter(6)));
    let all = rows_of(&screen(&tab, &shared, 80, 25, false)).join("\n");
    let both = Built::Drawn(Paths::BOTH);
    for said in [
        "Show: Filters ▾",
        "scanlines · spatial filter · CPU+GPU",
        words::does(both),
        "period     3",
        "in vtlooks crt",
    ] {
        assert!(all.contains(said), "{said:?}\n{all}");
    }
    let Some(f1) = tab.full_text(&shared) else {
        panic!("no full text");
    };
    assert!(
        f1.contains(
            "strength   0.3      number, 0 to 1: How much each line darkens: 0 leaves it, 1 makes it black."
        ),
        "{f1}"
    );
    let made = act(&mut tab, &shared, "space.view.resources");
    assert!(
        matches!(made.as_slice(), [Command::Change(Change::Say(m))] if m.line == words::SPACE_ON_KNOWN),
        "{made:?}"
    );
    act(&mut tab, &shared, "enter.view.effects");
    assert_eq!(tab.node(), "effects.effect");
    let detail = rows_of(&screen(&tab, &shared, 80, 25, false)).join("\n");
    for said in [
        "Filter scanlines",
        "spatial: runs before the turn",
        words::does(both),
        "/usr/share/vtium/shaders/scanlines.vtshader",
        words::D_NAMED,
    ] {
        assert!(detail.contains(said), "{said:?}\n{detail}");
    }
    let find = tab.find_items(&shared);
    let crt: Vec<Option<&str>> = find
        .iter()
        .filter(|i| i.name == "crt")
        .map(|i| i.description.as_deref())
        .collect();
    assert_eq!(
        crt,
        [
            Some("vtlook, preset"),
            Some("spatial filter, declared, no shader file")
        ]
    );
    // no picture: the filters' group previews nothing
    act(&mut tab, &shared, "esc.layer");
    assert!(matches!(
        previewed(&tab, &shared).shows,
        Shows::Effect(Applied::Nothing)
    ));
}

#[test]
fn space_activates_a_color_map_as_one_change_and_again_takes_it_back() {
    let mut shared = fixture::padnoir::shared();
    let mut tab = on(&shared, "warm.cube");
    let made = act(&mut tab, &shared, "space.view.resources");
    assert_eq!(active_edit(&made), Some(Some(BatchChange::Activate)));
    apply(&mut shared, made);
    let r = list::resource(&shared.found.effects, Item::Map(1)).cloned();
    let Some(r) = r else { panic!("no warm.cube") };
    assert!(list::active(&shared, &r));
    let made = act(&mut tab, &shared, "space.view.resources");
    // the draft drops its change, since the installed batch keeps it off
    assert_eq!(active_edit(&made), Some(None));
}

#[test]
fn space_on_a_color_map_a_look_uses_asks_first_and_yes_deactivates_it() {
    let mut shared = fixture::padnoir::shared();
    let text = format!(
        "{}[look evening]\nvtlook = sepia\n",
        fixture::padnoir::DRAFT
    );
    assert!(
        shared
            .change(DocChange::new("evening", Edit::Text(text)))
            .is_ok()
    );
    let mut tab = on(&shared, "sepia.cube");
    let made = act(&mut tab, &shared, "space.view.resources");
    let [Command::Request(Request::Ask { question, then })] = made.as_slice() else {
        panic!("no question: {made:?}");
    };
    let uses = [("evening".to_owned(), Some("sepia".to_owned()))];
    assert!(
        question.contains(&words::deactivate_question(
            found::words::COLOR_MAP,
            "sepia.cube",
            &uses
        )),
        "{question}"
    );
    assert_eq!(then.row, "y.question");
    let made = tab.update(&shared, then.clone());
    assert_eq!(active_edit(&made), Some(Some(BatchChange::Deactivate)));
}

#[test]
fn space_says_why_it_does_nothing_on_a_vtlook_the_filter_line_and_a_file_it_cannot_use() {
    let shared = fixture::padnoir::shared();
    let says = |made: Vec<Command>| match made.as_slice() {
        [Command::Change(Change::Say(m))] => m.clone(),
        _ => panic!("says nothing: {made:?}"),
    };
    let mut tab = Effects::new(true);
    screen(&tab, &shared, 100, 30, true);
    assert!(
        says(act(&mut tab, &shared, "space.view.resources"))
            .line
            .contains("[Space]")
    );
    let mut tab = on(&shared, "amber");
    assert!(
        says(act(&mut tab, &shared, "space.view.resources"))
            .line
            .contains("vtlook")
    );
    let mut tab = on(&shared, "loose.cube");
    let m = says(act(&mut tab, &shared, "space.view.resources"));
    assert_eq!(
        m.line,
        words::space_untrusted(found::words::COLOR_MAP, "").0
    );
    assert!(m.more.is_some_and(|t| t.contains("belongs to user 1000")));
    let mut tab = on(&shared, "mine.cube");
    let m = says(act(&mut tab, &shared, "space.view.resources"));
    assert!(m.line.contains("your own folder"), "{}", m.line);
}

/// The bar offers `[Space] Activate` only on a color map or a shader,
/// where Space can act, and leaves it off on the filter line, a vtlook and
/// a filter, where Space only says why it does nothing.
#[test]
fn the_bar_offers_space_only_where_it_can_activate() {
    let shared = fixture::padnoir::shared();
    let offers = |tab: &Effects| {
        tab.bar(&shared)
            .iter()
            .any(|r| r.id == "space.view.resources")
    };
    let tab = Effects::new(true);
    screen(&tab, &shared, 100, 30, true);
    assert!(!offers(&tab), "the filter line");
    assert!(!offers(&on(&shared, "amber")), "a vtlook");
    assert!(!offers(&on(&shared, "scanlines")), "a filter");
    assert!(offers(&on(&shared, "warm.cube")), "a color map");
}

#[test]
fn a_click_highlights_a_row_and_a_second_click_opens_it() {
    let shared = fixture::padnoir::shared();
    let mut tab = Effects::new(true);
    screen(&tab, &shared, 100, 30, true);
    let places = tab.places(&shared);
    let Some(&(rect, at)) = places.items.get(1) else {
        panic!("no rows");
    };
    click(&mut tab, &shared, "click-row.view", rect.x + 3, rect.y);
    assert_eq!(
        tab.highlighted(&shared),
        list::items(&shared.found.effects, Group::All)
            .get(at)
            .copied()
    );
    click(&mut tab, &shared, "click-row.view", rect.x + 3, rect.y);
    assert_eq!(tab.node(), "effects.effect");
    act(&mut tab, &shared, "esc.layer");
    // the filter line: one click highlights it, a second opens the groups
    let filter = tab.places(&shared).filter;
    click(&mut tab, &shared, "click-row.view", filter.x + 2, filter.y);
    assert_eq!(tab.highlighted(&shared), None);
    click(&mut tab, &shared, "click-row.view", filter.x + 2, filter.y);
    assert_eq!(tab.node(), "effects.filter");
    screen(&tab, &shared, 100, 30, true);
    let Some(boxed) = tab.places(&shared).groups else {
        panic!("no list box");
    };
    let Some(&(row, _)) = boxed.rows.get(3) else {
        panic!("no shaders choice");
    };
    click(&mut tab, &shared, "click-row.view", row.x + 2, row.y);
    click(&mut tab, &shared, "click-row.view", row.x + 2, row.y);
    assert_eq!(tab.group(), Group::Shaders);
}

#[test]
fn f1_gives_the_highlighted_vtlook_s_error_whole() {
    let shared = fixture::padnoir::shared();
    let mut tab = Effects::new(true);
    screen(&tab, &shared, 80, 25, true);
    assert_eq!(tab.full_text(&shared), None);
    let at = tab
        .find_items(&shared)
        .iter()
        .position(|i| i.name == "green" && i.fact.contains("error"))
        .unwrap_or_default();
    repeat(&mut tab, &shared, "down.view", at + 1);
    let Some(text) = tab.full_text(&shared) else {
        panic!("no full text");
    };
    assert!(
        text.contains("expected gamma, contrast, tint, color-blind, cube or levels"),
        "{text}"
    );
}

#[test]
fn find_lists_every_effect_and_its_enter_highlights_one() {
    for (machine, build) in machines() {
        let shared = build();
        let effects = &shared.found.effects;
        let mut tab = Effects::new(true);
        screen(&tab, &shared, 100, 30, true);
        let items = tab.find_items(&shared);
        assert_eq!(
            items.len(),
            effects.vtlooks.len()
                + effects.maps.len()
                + effects.shaders.len()
                + effects.filters.len(),
            "{machine}"
        );
        assert!(items.iter().all(|i| i.place == "Effects"));
        // from a single group, Find's Enter shows every group again
        act(&mut tab, &shared, "enter.view.effects");
        act(&mut tab, &shared, "down.layer.list");
        act(&mut tab, &shared, "enter.layer.list");
        let last = items.len() - 1;
        tab.update(&shared, Action::item("enter.typing.find", last));
        assert_eq!(tab.group(), Group::All);
        assert_eq!(
            tab.highlighted(&shared),
            list::items(effects, Group::All).get(last).copied()
        );
    }
}

#[test]
fn the_tab_offers_the_search_by_name() {
    let shared = fixture::padnoir::shared();
    let tab = Effects::new(true);
    screen(&tab, &shared, 100, 30, true);
    let Some(s) = tab.searchable() else {
        panic!("not searchable");
    };
    assert_eq!(s.fields(), &["name"]);
    assert_eq!(
        s.count(),
        list::items(&shared.found.effects, Group::All).len()
    );
    assert_eq!(s.text(0, 0).as_deref(), Some(words::NO_FILTER));
    assert_eq!(tab.letter(), 'e');
    assert_eq!(tab.name(), "Effects");
}

/// What the tab previews now, which it always answers.
fn previewed<'a>(tab: &Effects, shared: &'a Shared) -> Previewed<'a> {
    tab.preview(shared)
        .unwrap_or_else(|| panic!("the tab previews nothing"))
}

#[test]
fn the_preview_applies_the_highlighted_item_in_the_picture_s_frame() {
    let shared = fixture::padnoir::shared();
    let tab = on(&shared, "amber");
    let wanted = previewed(&tab, &shared);
    assert!(matches!(wanted.shows, Shows::Effect(Applied::Vtlook(v)) if v.name == "amber"));
    assert_eq!(wanted.in_document, None);
    let Some(place) = wanted.place else {
        panic!("no place");
    };
    assert!(place.width > 20 && place.height >= 2, "{place:?}");
    assert!(place.x > vtium_config_tab_effects::LIST_CELLS);
    // the frame's inside holds no text, so the picture covers nothing drawn
    let drawn = screen(&tab, &shared, 100, 30, true);
    for y in place.y..place.y + place.height {
        for x in place.x..place.x + place.width {
            assert_eq!(drawn.cell((x, y)).map(|c| c.symbol()), Some(" "));
        }
    }
    let mut tab = tab;
    act(&mut tab, &shared, "enter.view.effects");
    let wanted = previewed(&tab, &shared);
    assert!(matches!(wanted.shows, Shows::Effect(Applied::Nothing)));
    assert!(wanted.place.is_none());
    // a shader has no picture, since the picture is drawn on the CPU
    let shared = fixture::large::shared();
    let tab = on(&shared, "shader-00.vtshader");
    let wanted = previewed(&tab, &shared);
    assert!(matches!(wanted.shows, Shows::Effect(Applied::Shader(_))));
    assert!(wanted.place.is_none());
}

#[test]
fn the_preview_draws_in_the_font_of_the_console_s_terminal_s_look() {
    let mut shared = fixture::padnoir::shared();
    let tab = on(&shared, "amber");
    let top = previewed(&tab, &shared).font;
    assert!(top.is_some(), "no font for the sample screen");
    assert_ne!(top.as_deref(), Some("proof"));
    // the head desk's look big names the font set proof
    shared.machine.head = Some("desk".to_owned());
    assert_eq!(previewed(&tab, &shared).font.as_deref(), Some("proof"));
    // the head panel has no look, and no head is named tty9
    for head in ["panel", "tty9"] {
        shared.machine.head = Some(head.to_owned());
        assert_eq!(previewed(&tab, &shared).font, top, "{head}");
    }
}

// A vtlook that names a filter vtium declares with no shader file is
// marked so in words, which show without color: the vtlook reads, so it
// has no error, and one that also names a spatial filter vtium does not
// know has both marks.
#[test]
fn a_filter_with_no_shader_file_is_marked_without_color() {
    let shared = fixture::large::shared();
    let mut tab = Effects::new(false);
    screen(&tab, &shared, 80, 25, false);
    let at = index_of(&tab, &shared, "look-004");
    repeat(&mut tab, &shared, "down.view", at + 1);
    let text = rows_of(&screen(&tab, &shared, 80, 25, false));
    let look = Item::Vtlook(at);
    assert_eq!(
        list::marks(&shared, look).0,
        format!("preset, {}", words::NO_SHADER_FILE)
    );
    let broken = Item::Vtlook(index_of(&tab, &shared, "look-024"));
    assert_eq!(
        list::marks(&shared, broken).0,
        format!("preset, {}, {}", words::NO_SHADER_FILE, words::ERROR)
    );
    let all = text.join("\n");
    assert!(all.contains(&words::chain_declared("scanlines")), "{all}");
    assert!(all.contains("scanlines  no shader file"), "{all}");
    act(&mut tab, &shared, "enter.view.effects");
    let all = rows_of(&screen(&tab, &shared, 80, 25, false)).join("\n");
    assert!(all.contains("scanlines  no shader file"), "{all}");
}

// Find says which vtlooks, shaders and filters are animated: the fact of
// a vtlook that holds a shader that reads the time or its previous frame
// carries the mark, as its row does, and the description of each such
// shader and of its filter says so, as their details do. A still
// vtlook, shader or filter says nothing of motion, and F1 on an animated
// vtlook gives its line of cost whole.
#[test]
fn find_and_f1_say_what_is_animated() {
    let mut shared = fixture::padnoir::shared();
    fixture::found::animated(&mut shared.found.effects);
    let tab = Effects::new(true);
    let find = tab.find_items(&shared);
    let item = |name: &str, kind: &str| {
        find.iter()
            .find(|i| i.name == name && i.description.as_deref().is_some_and(|d| d.contains(kind)))
            .unwrap_or_else(|| panic!("no {kind} {name}"))
    };
    for name in ["rolling", "trails"] {
        assert!(
            item(name, "vtlook").fact.ends_with(words::ANIMATED),
            "{name}: {}",
            item(name, "vtlook").fact
        );
    }
    assert!(!item("amber", "vtlook").fact.contains(words::ANIMATED));
    assert!(!item("crt", "vtlook").fact.contains(words::ANIMATED));
    for name in ["roll.vtshader", "trail.vtshader"] {
        assert_eq!(
            item(name, "shader").description.as_deref(),
            Some(words::find_shader(true))
        );
    }
    assert_eq!(
        item("scanlines.vtshader", "shader").description.as_deref(),
        Some(words::find_shader(false))
    );
    let gpu = Built::Drawn(Paths {
        cpu: false,
        gpu: true,
    });
    let spatial = vtium_render::filter::Layer::Spatial;
    assert_eq!(
        item("roll", "filter").description,
        Some(words::find_filter(spatial, gpu, true))
    );
    assert_eq!(
        item("curvature", "filter").description,
        Some(words::find_filter(spatial, gpu, false))
    );
    // the detail of the shader roll and of its filter says what it reads
    // and what it costs, and the detail of a still shader says nothing
    let effects = &shared.found.effects;
    let shader = |name: &str| {
        effects
            .shaders
            .iter()
            .position(|s| s.resource.path.file_name().is_some_and(|n| n == name))
            .map(Item::Shader)
            .unwrap_or_else(|| panic!("no shader {name}"))
    };
    let filter = |name: &str| {
        effects
            .filters
            .iter()
            .position(|k| k.declaration.name == name)
            .map(Item::Filter)
            .unwrap_or_else(|| panic!("no filter {name}"))
    };
    let detail = |item| {
        let lines = vtium_config_tab_effects::detail::lines(&shared, item, usize::MAX);
        vtium_config_tab_effects::chain::plain(&lines)
    };
    let time = vtium_config_core::found::effects::Motion {
        time: true,
        feedback: false,
    };
    for item in [shader("roll.vtshader"), filter("roll")] {
        assert!(
            detail(item).contains(&words::shader_motion(time)),
            "{}",
            detail(item)
        );
    }
    for item in [shader("scanlines.vtshader"), filter("scanlines")] {
        assert!(!detail(item).contains(words::D_MOTION), "{}", detail(item));
    }
    // the facts beside the list of the filter roll say the same in two
    // short lines
    let facts = vtium_config_tab_effects::chain::plain(&vtium_config_tab_effects::chain::lines(
        &shared,
        Some(filter("roll")),
        usize::MAX,
    ));
    assert!(facts.contains(words::reads_motion(time)), "{facts}");
    assert!(facts.contains(words::ANIMATED_COST), "{facts}");
    let rolling = on(&shared, "rolling");
    let f1 = rolling.full_text(&shared).unwrap_or_default();
    assert!(f1.contains(words::ANIMATED_COST), "{f1}");
    let amber = on(&shared, "amber");
    let f1 = amber.full_text(&shared).unwrap_or_default();
    assert!(!f1.contains(words::ANIMATED_COST), "{f1}");
}

/// Enter and Space act on the highlighted item, and the tab says so, so
/// the shell closes a kept search's filter; a move and a letter the tab
/// leaves alone act on no line.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 12.
#[test]
fn enter_and_space_act_on_the_highlighted_line_and_other_keys_do_not() {
    let shared = machines()[0].1();
    let first = Effects::new(true).find_items(&shared)[0].name.clone();
    for (row, on_line) in [
        ("enter.view.effects", true),
        ("space.view.effects", true),
        ("x.view.effects", false),
        ("down.view", false),
    ] {
        let mut tab = on(&shared, &first);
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
    let click_acts = |tab: &mut Effects, shared: &Shared, x: u16, y: u16| {
        let mouse = Mouse {
            button: Button::Press(0),
            col: usize::from(x),
            row: usize::from(y),
        };
        tab.act(shared, Action::key("click-row.view", Input::Mouse(mouse)))
            .on_line
    };
    let shared = fixture::padnoir::shared();
    let mut tab = Effects::new(true);
    screen(&tab, &shared, 100, 30, true);
    let Some(&(rect, _)) = tab.places(&shared).items.get(1) else {
        panic!("no rows");
    };
    assert!(!click_acts(&mut tab, &shared, rect.x + 3, rect.y));
    assert!(click_acts(&mut tab, &shared, rect.x + 3, rect.y));
    assert_eq!(tab.node(), "effects.effect");
}
