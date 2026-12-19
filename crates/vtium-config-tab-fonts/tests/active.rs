//! The Active fonts category at the tree's end, below a divider, driven
//! through the tab's `Tab` methods: it lists every font the configuration
//! presents to vtium, each with where its activation comes from; it
//! follows the draft, so a font the draft activates joins it and one
//! deactivated there leaves it at once, as one change that Undo takes
//! back; Space does nothing on the category itself, as on a class; a
//! package's font says where its list is turned off; a font of your own
//! the draft installs shows under its system copy's path; and the large
//! machine's hundreds of active fonts open and move without the tree
//! being laid out again. The tests use the screen map's machine and the
//! large machine.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Fonts bullet, note of
//!   2026-11-28, evening: the category, its divider, its rows' sources
//!   and what Space does there.

mod common;

use std::path::PathBuf;

use common::{
    SIZES, act, apply, check_rows, check_without_color, machines, open_search, rows_of, screen,
    search_type, snapshot, snapshot_text,
};
use vtium_config_core::batch::Change as Batch;
use vtium_config_core::document::{Change as DocChange, Edit};
use vtium_config_core::fixture;
use vtium_config_core::ui::{Change, Command, Shared};
use vtium_config_tab_fonts::active::Source;
use vtium_config_tab_fonts::list::Sel;
use vtium_config_tab_fonts::states::Item;
use vtium_config_tab_fonts::{Fonts, states, tree, words};
use vtium_config_widgets::tab::Tab;

/// The screen map's Terminus strike, which nothing activates.
const TERMINUS: &str = "/usr/share/fonts/misc/ter-u16n.otb";

/// The screen map's font in your own folder, and where its install
/// copies it.
const OWN: &str = fixture::found::OWN_FONT;
const OWN_TARGET: &str = "/usr/local/share/fonts/Mine-Regular.ttf";

/// The fonts listed under Active fonts, in the list's order: each one's
/// file name, or its name where it has no file, and its source.
fn listed(tab: &Fonts, shared: &Shared) -> Vec<(String, Source)> {
    let known = tab.known(shared);
    let mut out: Vec<(usize, String, Source)> = (0..known.items.len())
        .filter_map(|at| {
            let e = known.tree.active_of.get(at).copied().flatten()?;
            let [family, file] = known.fields.get(at)?.clone();
            let name = if file.is_empty() { family } else { file };
            Some((e, name, known.source(at)?.clone()))
        })
        .collect();
    out.sort_by_key(|(e, _, _)| *e);
    out.into_iter().map(|(_, n, s)| (n, s)).collect()
}

/// How many fonts the tab knows as active, the fonts built into vtium
/// included.
fn active_count(tab: &Fonts, shared: &Shared) -> usize {
    let known = tab.known(shared);
    (0..known.items.len())
        .filter(|&at| known.active(at))
        .count()
}

/// The position among the tab's fonts of the file at `path`.
fn item_of(shared: &Shared, path: &str) -> Item {
    let Some(i) = shared
        .found
        .fonts
        .files()
        .iter()
        .position(|f| f.path() == std::path::Path::new(path))
    else {
        panic!("no font file {path}");
    };
    Item::File(i)
}

/// Highlights Active fonts, the last row of the list, after a first draw,
/// and opens it.
fn open_active(tab: &mut Fonts, shared: &Shared) {
    screen(tab, shared, 100, 30, true);
    act(tab, shared, "end.view");
    assert!(is_active_node(tab, shared), "End is not on Active fonts");
    act(tab, shared, "right.view.fonts");
}

/// Whether the highlight stands on Active fonts itself.
fn is_active_node(tab: &Fonts, shared: &Shared) -> bool {
    let known = tab.known(shared);
    matches!(tab.sel(), Sel::Node(id)
        if known.node_entry(id).and_then(|e| known.node(e)).is_some_and(|n| n.level == tree::Level::Top(tree::Top::Active)))
}

/// Moves the highlight down Active fonts, opening each family on the
/// way, until it stands on `item`'s row there.
fn to_active(tab: &mut Fonts, shared: &Shared, item: Item) {
    open_active(tab, shared);
    for _ in 0..40 {
        if tab.sel() == Sel::Active(item) {
            return;
        }
        match tab.sel() {
            Sel::Node(_) => act(tab, shared, "right.view.fonts"),
            _ => act(tab, shared, "down.view"),
        };
    }
    panic!("no row for {item:?} under Active fonts: {:?}", tab.sel());
}

/// The document changes `commands` make, by their edits.
fn edits(commands: &[Command]) -> Vec<Edit> {
    commands
        .iter()
        .filter_map(|c| match c {
            Command::Change(Change::Document(d)) => Some(d.edit.clone()),
            _ => None,
        })
        .collect()
}

/// The message line `commands` say, where they say one.
fn said(commands: &[Command]) -> Option<String> {
    commands.iter().find_map(|c| match c {
        Command::Change(Change::Say(m)) => Some(m.line.clone()),
        _ => None,
    })
}

#[test]
fn active_fonts_lists_every_active_font_with_where_its_activation_comes_from() {
    let shared = fixture::padnoir::shared();
    let tab = Fonts::by_file_type(true);
    let mut want: Vec<(String, Source)> = shared
        .found
        .fonts
        .built_in
        .iter()
        .map(|n| ((*n).to_owned(), Source::BuiltIn))
        .collect();
    want.sort_by(|a, b| a.0.cmp(&b.0));
    // the fonts built into vtium first, then by family: Cullet Mono,
    // which vtium-fonts's list activates, and DejaVu Sans Mono, which
    // batch.conf lists
    want.extend([
        (
            "cullet-mono.otf".to_owned(),
            Source::Package(fixture::found::PACKAGE_LIST.to_owned()),
        ),
        ("DejaVuSansMono.ttf".to_owned(), Source::BatchFile),
    ]);
    assert_eq!(listed(&tab, &shared), want);
    // every active font, and on the large machine too
    for (machine, build) in machines() {
        let shared = build();
        let tab = Fonts::by_file_type(true);
        let n = active_count(&tab, &shared);
        assert!(n > 2, "{machine}: {n} active fonts");
        assert_eq!(listed(&tab, &shared).len(), n, "{machine}");
    }
}

#[test]
fn active_fonts_stands_below_a_divider_closed_and_each_row_names_its_source() {
    let shared = fixture::padnoir::shared();
    let mut tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 100, 30, true);
    act(&mut tab, &shared, "end.view");
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true));
    let Some(at) = rows.iter().position(|r| r.contains("▸ Active fonts")) else {
        panic!("no closed Active fonts row:\n{}", rows.join("\n"));
    };
    let above = rows.get(at.saturating_sub(1)).cloned().unwrap_or_default();
    assert!(above.contains("────"), "no divider above it: {above}");
    // the highlight steps over the divider to the row above it
    act(&mut tab, &shared, "up.view");
    assert!(
        !is_active_node(&tab, &shared) && matches!(tab.sel(), Sel::Item(_) | Sel::Node(_)),
        "{:?}",
        tab.sel()
    );
    act(&mut tab, &shared, "down.view");
    assert!(is_active_node(&tab, &shared));
    // opened, with its families opened, each row names its source
    let mut tab = Fonts::by_file_type(true);
    to_active(
        &mut tab,
        &shared,
        item_of(&shared, "/usr/share/fonts/TTF/DejaVuSansMono.ttf"),
    );
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    for mark in [
        words::source_mark(&Source::BuiltIn).0,
        words::source_mark(&Source::BatchFile).0,
        words::source_mark(&Source::Package("vtium-fonts".to_owned())).0,
    ] {
        assert!(rows.contains(&mark), "no {mark}:\n{rows}");
    }
}

#[test]
fn a_font_the_draft_activates_joins_at_once_and_space_there_deactivates_it_as_one_change() {
    let mut shared = fixture::padnoir::shared();
    let mut tab = Fonts::by_file_type(true);
    let terminus = item_of(&shared, TERMINUS);
    let has = |tab: &Fonts, shared: &Shared| {
        listed(tab, shared)
            .iter()
            .any(|(n, s)| n == "ter-u16n.otb" && *s == Source::NotSaved)
    };
    assert!(!has(&tab, &shared));
    apply(
        &mut shared,
        vec![Command::Change(Change::Document(DocChange::new(
            "activate",
            Edit::Active {
                path: PathBuf::from(TERMINUS),
                change: Some(Batch::Activate),
            },
        )))],
    );
    assert!(has(&tab, &shared), "{:?}", listed(&tab, &shared));
    // Space on its row under Active fonts takes the activation back, as
    // one change, and the row leaves the list at once
    to_active(&mut tab, &shared, terminus);
    let made = act(&mut tab, &shared, "space.view.fonts");
    assert_eq!(
        edits(&made),
        [Edit::Active {
            path: PathBuf::from(TERMINUS),
            change: None,
        }]
    );
    apply(&mut shared, made);
    assert!(!has(&tab, &shared));
    // the highlight stays at its place in the list, not on the File types heading
    act(&mut tab, &shared, "n.view.fonts");
    assert_ne!(tab.sel(), Sel::Filter);
    // Undo brings the row back
    shared.undo();
    assert!(has(&tab, &shared));
}

#[test]
fn space_does_nothing_on_active_fonts_itself_and_on_a_built_in_font_says_it_cannot_be_turned_off() {
    let shared = fixture::padnoir::shared();
    let mut tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 100, 30, true);
    act(&mut tab, &shared, "end.view");
    assert!(is_active_node(&tab, &shared));
    let made = act(&mut tab, &shared, "space.view.fonts");
    assert!(edits(&made).is_empty(), "{made:?}");
    assert_eq!(said(&made).as_deref(), Some(words::SPACE_ON_GROUP));
    assert!(
        tab.bar(&shared).iter().all(|r| r.id != "space.view.fonts"),
        "the bar offers Space on Active fonts"
    );
    let built_in = shared.found.fonts.built_in.first().copied().unwrap_or("");
    to_active(&mut tab, &shared, Item::BuiltIn(built_in));
    let made = act(&mut tab, &shared, "space.view.fonts");
    assert!(edits(&made).is_empty(), "{made:?}");
    assert_eq!(said(&made).as_deref(), Some(words::SPACE_BUILT_IN));
}

#[test]
fn a_package_s_font_says_where_its_list_is_turned_off() {
    let shared = fixture::padnoir::shared();
    let mut tab = Fonts::by_file_type(true);
    let cullet = item_of(&shared, "/usr/share/vtium/fonts/cullet-mono.otf");
    to_active(&mut tab, &shared, cullet);
    screen(&tab, &shared, 100, 30, true);
    let Some(text) = tab.full_text(&shared) else {
        panic!("the facts cut nothing");
    };
    let text = text.replace('\n', " ");
    let source = Source::Package(fixture::found::PACKAGE_LIST.to_owned());
    for want in [
        words::source_from(&source).unwrap_or_default(),
        words::source_hint(&source),
    ] {
        assert!(text.contains(&want), "no {want:?} in {text}");
    }
    // Space there turns the one font off, as in the tree
    let made = act(&mut tab, &shared, "space.view.fonts");
    let asked = made.iter().any(|c| matches!(c, Command::Request(_)));
    assert!(
        asked
            || edits(&made)
                == [Edit::Active {
                    path: PathBuf::from("/usr/share/vtium/fonts/cullet-mono.otf"),
                    change: Some(Batch::Deactivate),
                }],
        "{made:?}"
    );
}

#[test]
fn a_font_of_your_own_the_draft_installs_shows_under_its_system_copy_s_path() {
    let mut shared = fixture::padnoir::shared();
    let made = shared.change(DocChange::new(
        "install and activate",
        Edit::All(vec![
            Edit::Install {
                source: PathBuf::from(OWN),
                target: Some(PathBuf::from(OWN_TARGET)),
            },
            Edit::Active {
                path: PathBuf::from(OWN_TARGET),
                change: Some(Batch::Activate),
            },
        ]),
    ));
    assert!(made.is_ok(), "{made:?}");
    let mut tab = Fonts::by_file_type(true);
    assert!(
        listed(&tab, &shared)
            .iter()
            .any(|(n, s)| n == "Mine-Regular.ttf" && *s == Source::Installs),
        "{:?}",
        listed(&tab, &shared)
    );
    to_active(&mut tab, &shared, item_of(&shared, OWN));
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    assert!(rows.contains("/usr/local/share/fonts"), "{rows}");
    assert!(!rows.contains("/home/user/.local/share/fonts"), "{rows}");
    assert!(rows.contains(&words::source_mark(&Source::Installs).0));
}

#[test]
fn active_fonts_at_both_sizes_with_and_without_color() {
    let mut text = String::new();
    for (machine, build) in machines() {
        let shared = build();
        let mut tab = Fonts::by_file_type(true);
        open_active(&mut tab, &shared);
        act(&mut tab, &shared, "down.view");
        act(&mut tab, &shared, "down.view");
        for (w, h) in SIZES {
            let with = screen(&tab, &shared, w, h, true);
            check_rows(&with, w, h);
            let mut plain = Fonts::by_file_type(false);
            open_active(&mut plain, &shared);
            act(&mut plain, &shared, "down.view");
            act(&mut plain, &shared, "down.view");
            let without = screen(&plain, &shared, w, h, false);
            check_without_color(&with, &without, true);
            text.push_str(&format!("== {machine} {w}x{h} ==\n"));
            text.push_str(&snapshot_text(&with));
        }
    }
    snapshot("fonts-active", &text);
}

#[test]
fn the_large_machine_s_active_fonts_open_and_move_without_laying_out_the_tree_again() {
    let shared = fixture::large::shared();
    let mut tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 80, 25, true);
    let (layouts, builds) = (tree::layouts(), states::builds());
    open_active(&mut tab, &shared);
    for _ in 0..60 {
        if matches!(tab.sel(), Sel::Active(_)) {
            break;
        }
        match tab.sel() {
            Sel::Node(_) => act(&mut tab, &shared, "right.view.fonts"),
            _ => act(&mut tab, &shared, "down.view"),
        };
    }
    assert!(matches!(tab.sel(), Sel::Active(_)), "{:?}", tab.sel());
    let buf = screen(&tab, &shared, 80, 25, true);
    check_rows(&buf, 80, 25);
    assert_eq!((tree::layouts(), states::builds()), (layouts, builds));
}

#[test]
fn the_search_shows_a_match_once_unless_the_person_opened_active_fonts() {
    let shared = fixture::padnoir::shared();
    let times = |tab: &Fonts| {
        rows_of(&screen(tab, &shared, 100, 30, true))
            .iter()
            // the list, left of the rule before the facts
            .filter(|r| {
                r.split('│')
                    .next()
                    .is_some_and(|l| l.contains("DejaVuSansMono"))
            })
            .count()
    };
    // Active fonts closed: the match shows at its place in the tree
    let mut tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 100, 30, true);
    let mut search = open_search(&mut tab, &shared);
    search_type(&mut tab, &shared, &mut search, "dejavu");
    assert_eq!(
        times(&tab),
        1,
        "{}",
        rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n")
    );
    // opened, it shows under Active fonts too, with its family open
    let mut tab = Fonts::by_file_type(true);
    open_active(&mut tab, &shared);
    let mut search = open_search(&mut tab, &shared);
    search_type(&mut tab, &shared, &mut search, "dejavu");
    assert_eq!(times(&tab), 2);
}

#[test]
fn a_font_of_your_own_the_draft_activates_through_its_system_copy_says_not_saved() {
    let (mut shared, own, copy) = common::with_system_copy("active-own-copy");
    let mut tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 100, 30, true);
    let file = |path: &PathBuf| {
        let i = shared.found.fonts.position(path);
        i.map(Item::File)
            .unwrap_or_else(|| panic!("no font file {}", path.display()))
    };
    let (own_item, copy_item) = (file(&own), file(&copy));
    let Some(at) = tab.known(&shared).position(own_item) else {
        panic!("the font of your own is not listed");
    };
    let made = tab.update(
        &shared,
        vtium_config_core::ui::Action::item("enter.typing.find", at),
    );
    assert!(made.is_empty(), "{made:?}");
    // Space activates the copy that stands for the font
    let made = act(&mut tab, &shared, "space.view.fonts");
    assert_eq!(
        edits(&made),
        [Edit::Active {
            path: copy.clone(),
            change: Some(Batch::Activate),
        }]
    );
    apply(&mut shared, made);
    let known = tab.known(&shared);
    for item in [own_item, copy_item] {
        let Some(at) = known.position(item) else {
            panic!("{item:?} is not listed");
        };
        assert!(known.active(at), "{item:?} is not active");
        assert_eq!(known.source(at), Some(&Source::NotSaved), "{item:?}");
    }
}
