//! The Fonts tab's tree, driven through its `Tab` methods: bitmap or
//! outline, the class, the family and its styles; Enter, Right, Left and
//! Esc on its nodes; Space at a family, which writes one change for every
//! trusted file of it, and at a single style; Space refused on bitmap,
//! outline and a class, where the action bar does not offer it; a
//! family's row with its styles and its mark; the search, which shows
//! each match with the nodes over it open; and the large machine, whose
//! 3,000 fonts open, filter and change without the tree being laid out
//! again.
//!
//! References:
//! - ADR-1205 D2: the tree, and Space at a family or a single style.
//! - ADR-1403 D10: Right, Left and Esc on the tree's nodes.
//! - ADR-1206 D10: nothing scans the font folders on a keypress, and a
//!   list of thousands of fonts filters as the person types.

mod common;

use std::path::PathBuf;

use common::{
    FAMILY_FILES, SIZES, act, apply, check_rows, check_without_color, families, open_search,
    rows_of, screen, search_key, search_type, snapshot, snapshot_text,
};
use vtium_config_core::batch::Change as Batch;
use vtium_config_core::document::Edit;
use vtium_config_core::fontuse::State;
use vtium_config_core::found;
use vtium_config_core::ui::{Action, Change, Command, Shared};
use vtium_config_tab_fonts::list::Sel;
use vtium_config_tab_fonts::{Fonts, states, tree, words};
use vtium_config_widgets::keys::{Code, Key};
use vtium_config_widgets::tab::Tab;

/// Highlights the font whose file name is `name`, through Find, after a
/// first draw.
fn go_to(tab: &mut Fonts, shared: &Shared, name: &str) {
    screen(tab, shared, 100, 30, true);
    let Some(at) = tab
        .find_items(shared)
        .into_iter()
        .find(|i| i.name == name)
        .map(|i| i.index)
    else {
        panic!("no font {name}");
    };
    assert!(
        tab.update(shared, Action::item("enter.typing.find", at))
            .is_empty()
    );
}

/// Highlights the family of the font whose file name is `name`: Find's
/// Enter on the font, then Left, which closes the family over it.
fn family(tab: &mut Fonts, shared: &Shared, name: &str) {
    go_to(tab, shared, name);
    act(tab, shared, "left.view.fonts");
    assert!(matches!(tab.sel(), Sel::Node(_)), "{:?}", tab.sel());
}

/// The document changes `commands` make: each one's step and edit.
fn changes(commands: &[Command]) -> Vec<(String, Edit)> {
    commands
        .iter()
        .filter_map(|c| match c {
            Command::Change(Change::Document(d)) => Some((d.name.clone(), d.edit.clone())),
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

/// The paths of the families' machine's files of `family`.
fn paths(family: &str) -> Vec<PathBuf> {
    FAMILY_FILES
        .iter()
        .filter(|f| f.1 == family)
        .map(|f| PathBuf::from(f.0))
        .collect()
}

/// The list's rows of the screen, left of the rule.
fn list_rows(tab: &Fonts, shared: &Shared, w: u16, h: u16) -> Vec<String> {
    rows_of(&screen(tab, shared, w, h, true))
        .iter()
        .map(|r| r.split('│').next().unwrap_or("").trim_end().to_owned())
        .collect()
}

/// Whether Space is a button of the action bar.
fn offers_space(tab: &Fonts, shared: &Shared) -> bool {
    tab.bar(shared).iter().any(|r| r.id == "space.view.fonts")
}

/// A step that reaches a font by its name opens the closed nodes over it
/// on its way: the tab names every node over it, outermost first, with
/// whether each is closed. A family's styles count once, a family's own
/// row names it, a file's name lies inside its family, and a font in no
/// closed node or a name no font has gives none.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 13.
#[test]
fn closed_over_names_the_nodes_over_a_font_outermost_first() {
    use vtium_config_core::found::families::Kind;
    use vtium_config_core::found::words::{BUILT_IN, MONOSPACE};
    use vtium_config_widgets::tab::Group;
    let group = |name: &str, closed: bool| Group {
        name: name.to_owned(),
        closed,
    };
    let shared = families();
    let mut tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 100, 30, true);
    let bitmap = group(Kind::Bitmap.name(), false);
    let outline = group(Kind::Outline.name(), false);
    assert_eq!(
        tab.closed_over(&shared, "vtium-builtin"),
        [vec![bitmap, group(BUILT_IN, true)]]
    );
    assert_eq!(
        tab.closed_over(&shared, "Liberation Mono"),
        [vec![outline.clone(), group(MONOSPACE, true)]],
        "the family's four styles count once"
    );
    assert_eq!(
        tab.closed_over(&shared, "LiberationMono-Bold.ttf"),
        [vec![
            outline,
            group(MONOSPACE, true),
            group("Liberation Mono", true)
        ]]
    );
    assert!(tab.closed_over(&shared, "no-such-font").is_empty());
    go_to(&mut tab, &shared, "vtium-builtin");
    assert!(tab.closed_over(&shared, "vtium-builtin").is_empty());
}

/// The player reaches a family through the same group as Find.
#[test]
fn closed_over_names_the_group_that_reveals_a_family() {
    use vtium_config_widgets::tab::Group;
    let shared = families();
    let mut tab = Fonts::new(true);
    let name = "Liberation Mono";
    assert_eq!(
        tab.closed_over(&shared, name),
        [vec![Group {
            name: "All families".to_owned(),
            closed: true
        }]]
    );
    act(&mut tab, &shared, "enter.view.fonts");
    assert_eq!(
        tab.closed_over(&shared, name),
        [vec![Group {
            name: "Latin".to_owned(),
            closed: true
        }]]
    );
    assert!(
        tab.closed_over(&shared, "LiberationMono-Bold.ttf")
            .is_empty()
    );
}

#[test]
fn the_tree_opens_bitmap_and_outline_and_keeps_each_class_closed() {
    let shared = families();
    let tab = Fonts::by_file_type(true);
    let rows = list_rows(&tab, &shared, 100, 30);
    for want in [
        " ▾ Bitmap",
        "   ▸ OpenType bitmaps",
        "   ▸ Built into vtium",
        " ▾ Outline",
        "   ▸ Monospace",
        "   ▸ Serif",
        "   ▸ Sans serif",
        "   ▸ Symbols and glyphs",
        " ▾ Not installed",
    ] {
        assert!(
            rows.iter().any(|r| r.starts_with(want)),
            "no {want:?}\n{}",
            rows.join("\n")
        );
    }
    assert!(
        !rows.iter().any(|r| r.contains("Liberation Mono")),
        "a closed class shows its families\n{}",
        rows.join("\n")
    );
}

#[test]
fn enter_and_right_open_a_node_and_left_and_esc_close_the_one_the_row_is_in() {
    let shared = families();
    let mut tab = Fonts::by_file_type(true);
    family(&mut tab, &shared, "LiberationMono-Regular.ttf");
    let fam = tab.sel();
    // the family is closed: Right opens it and stays on it
    act(&mut tab, &shared, "right.view.fonts");
    assert_eq!(tab.sel(), fam);
    let rows = list_rows(&tab, &shared, 100, 30);
    assert!(
        rows.iter().any(|r| r.contains("Bold Italic  Liberation")),
        "{}",
        rows.join("\n")
    );
    // Right on an open node moves to its first row, Regular
    act(&mut tab, &shared, "right.view.fonts");
    assert!(matches!(tab.sel(), Sel::Item(_)), "{:?}", tab.sel());
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    assert!(
        rows.contains("file     LiberationMono-Regular.ttf"),
        "{rows}"
    );
    // Left on a style closes its family and highlights it
    act(&mut tab, &shared, "left.view.fonts");
    assert_eq!(tab.sel(), fam);
    assert!(
        !list_rows(&tab, &shared, 100, 30)
            .iter()
            .any(|r| r.contains("Bold  Liberation"))
    );
    // Enter opens it, and Enter again closes it
    let bold = |tab: &Fonts, shared: &Shared| {
        list_rows(tab, shared, 100, 30)
            .iter()
            .any(|r| r.starts_with("       Bold  Liberation"))
    };
    act(&mut tab, &shared, "enter.view.fonts");
    assert!(bold(&tab, &shared));
    act(&mut tab, &shared, "enter.view.fonts");
    assert!(!bold(&tab, &shared));
    // Esc on a closed family closes the class it is in, Monospace
    act(&mut tab, &shared, "esc.view.fonts");
    assert_ne!(tab.sel(), fam);
    let rows = list_rows(&tab, &shared, 100, 30);
    assert!(
        rows.iter().any(|r| r.starts_with("   ▸ Monospace")),
        "{}",
        rows.join("\n")
    );
    assert!(!rows.iter().any(|r| r.contains("Liberation Mono")));
    // and on bitmap or outline, closed, Left does nothing more
    act(&mut tab, &shared, "left.view.fonts");
    let outline = tab.sel();
    act(&mut tab, &shared, "left.view.fonts");
    assert_eq!(tab.sel(), outline);
    act(&mut tab, &shared, "left.view.fonts");
    assert_eq!(tab.sel(), outline);
}

#[test]
fn a_family_s_row_shows_its_styles_its_files_and_its_mark() {
    let mut shared = families();
    let mut tab = Fonts::by_file_type(true);
    family(&mut tab, &shared, "LiberationMono-Regular.ttf");
    let row = |tab: &Fonts, shared: &Shared| {
        list_rows(tab, shared, 100, 30)
            .into_iter()
            .find(|r| r.contains("Liberation Mono"))
            .unwrap_or_default()
    };
    let r = row(&tab, &shared);
    assert!(r.contains(&State::NotActive.words()), "{r}");
    // the styles in their order, then the count of files, which F1 shows
    // whole where the row is cut
    screen(&tab, &shared, 100, 30, true);
    let facts = tab.full_text(&shared).unwrap_or_default();
    assert!(
        facts.contains("styles   Regular, Bold, Italic, Bold Italic"),
        "{facts}"
    );
    assert!(facts.contains("files    4 files"), "{facts}");
    assert_eq!(
        words::family_aside(
            &["Regular", "Bold", "Italic", "Bold Italic"].map(str::to_owned),
            4
        ),
        " · Regular Bold Italic Bold Italic · 4 files"
    );
    // one style activated: the family is partly active
    go_to(&mut tab, &shared, "LiberationMono-Bold.ttf");
    let made = act(&mut tab, &shared, "space.view.fonts");
    apply(&mut shared, made);
    act(&mut tab, &shared, "left.view.fonts");
    let r = row(&tab, &shared);
    assert!(r.contains("○ 1 of 4 active"), "{r}");
}

#[test]
fn space_on_a_family_activates_every_trusted_file_as_one_change_and_then_deactivates_them() {
    let mut shared = families();
    let mut tab = Fonts::by_file_type(true);
    family(&mut tab, &shared, "LiberationMono-Regular.ttf");
    assert!(offers_space(&tab, &shared));
    let made = act(&mut tab, &shared, "space.view.fonts");
    let made_changes = changes(&made);
    let [(step, Edit::All(edits))] = made_changes.as_slice() else {
        panic!("{made:?}");
    };
    assert_eq!(step, "Activate Liberation Mono (4 fonts)");
    let want: Vec<Edit> = paths("Liberation Mono")
        .into_iter()
        .map(|path| Edit::Active {
            path,
            change: Some(Batch::Activate),
        })
        .collect();
    assert_eq!(*edits, want);
    let steps = shared.documents.history().steps().len();
    apply(&mut shared, made);
    assert_eq!(shared.documents.history().steps().len(), steps + 1);
    let r = list_rows(&tab, &shared, 100, 30)
        .into_iter()
        .find(|r| r.contains("Liberation Mono"))
        .unwrap_or_default();
    assert!(r.contains("● active"), "{r}");
    // every file active: Space deactivates the family, as one change
    assert!(
        tab.bar_labels(&shared)
            .contains(&("space.view.fonts", words::DEACTIVATE.to_owned()))
    );
    let made = act(&mut tab, &shared, "space.view.fonts");
    let made_changes = changes(&made);
    let [(step, Edit::All(edits))] = made_changes.as_slice() else {
        panic!("{made:?}");
    };
    assert_eq!(step, "Deactivate Liberation Mono (4 fonts)");
    // each change takes the draft's own activation back to the batch
    assert!(
        edits
            .iter()
            .all(|e| matches!(e, Edit::Active { change: None, .. })),
        "{edits:?}"
    );
    apply(&mut shared, made);
    // Undo takes the deactivation back as one step
    shared.undo();
    let r = list_rows(&tab, &shared, 100, 30)
        .into_iter()
        .find(|r| r.contains("Liberation Mono"))
        .unwrap_or_default();
    assert!(r.contains("● active"), "{r}");
}

#[test]
fn space_on_a_partly_active_family_activates_the_rest() {
    let mut shared = families();
    let mut tab = Fonts::by_file_type(true);
    go_to(&mut tab, &shared, "LiberationMono-Italic.ttf");
    let made = act(&mut tab, &shared, "space.view.fonts");
    // a style is one file, one change
    let made_changes = changes(&made);
    let [(step, Edit::Active { path, change })] = made_changes.as_slice() else {
        panic!("{made:?}");
    };
    assert_eq!(step, "Activate LiberationMono-Italic.ttf");
    assert!(path.ends_with("LiberationMono-Italic.ttf"));
    assert_eq!(*change, Some(Batch::Activate));
    apply(&mut shared, made);
    act(&mut tab, &shared, "left.view.fonts");
    assert!(
        !tab.bar_labels(&shared)
            .iter()
            .any(|(id, _)| *id == "space.view.fonts"),
        "Space activates the rest, so it keeps its own label"
    );
    let made = act(&mut tab, &shared, "space.view.fonts");
    let made_changes = changes(&made);
    let [(_, Edit::All(edits))] = made_changes.as_slice() else {
        panic!("{made:?}");
    };
    assert_eq!(edits.len(), 3, "{edits:?}");
    assert!(!edits.iter().any(
        |e| matches!(e, Edit::Active { path, .. } if path.ends_with("LiberationMono-Italic.ttf"))
    ));
}

#[test]
fn space_on_a_family_leaves_its_files_that_fail_trust_and_says_so() {
    let shared = families();
    let mut tab = Fonts::by_file_type(true);
    family(&mut tab, &shared, "NotoSerif-Regular.ttf");
    let made = act(&mut tab, &shared, "space.view.fonts");
    let line = said(&made).unwrap_or_default();
    assert_eq!(line, words::family_untrusted(1, "NotoSerif-Bold.ttf"));
    // the message comes first, so a refusal would replace it
    assert!(matches!(
        made.first(),
        Some(Command::Change(Change::Say(_)))
    ));
    let made_changes = changes(&made);
    let [(step, Edit::All(edits))] = made_changes.as_slice() else {
        panic!("{made:?}");
    };
    assert_eq!(step, "Activate Noto Serif (2 fonts)");
    assert!(
        !edits.iter().any(
            |e| matches!(e, Edit::Active { path, .. } if path.ends_with("NotoSerif-Bold.ttf"))
        ),
        "{edits:?}"
    );
    // its style that fails trust reads as it does on its own
    act(&mut tab, &shared, "right.view.fonts");
    let rows = list_rows(&tab, &shared, 100, 30).join("\n");
    assert!(rows.contains("○ not active · fails trust"), "{rows}");
}

#[test]
fn space_does_nothing_on_bitmap_outline_or_a_class_and_the_bar_does_not_offer_it() {
    let shared = families();
    let mut tab = Fonts::by_file_type(true);
    family(&mut tab, &shared, "LiberationMono-Regular.ttf");
    // the class over the family, then the first level over the class
    for _ in 0..2 {
        act(&mut tab, &shared, "left.view.fonts");
        assert!(matches!(tab.sel(), Sel::Node(_)));
        assert!(!offers_space(&tab, &shared), "{:?}", tab.sel());
        let made = act(&mut tab, &shared, "space.view.fonts");
        assert!(changes(&made).is_empty(), "{made:?}");
        assert_eq!(said(&made).as_deref(), Some(words::SPACE_ON_GROUP));
        assert!(words::SPACE_ON_GROUP.chars().count() <= 80);
        // the facts say why, where the person looks
        let rows = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
        assert!(rows.contains("not a whole group"), "{rows}");
    }
    // Space on the File types heading explains what to select.
    act(&mut tab, &shared, "home.view");
    assert!(!offers_space(&tab, &shared));
    let made = act(&mut tab, &shared, "space.view.fonts");
    assert_eq!(said(&made).as_deref(), Some(words::SPACE_ON_FILTER));
}

/// The File types heading counts files once and excludes the built-in font.
///
/// References:
/// - The UI spec's rules on every screen, rule 20 (docs/design-notes/vtium-config/ui-spec/every-screen.md): one count, in words a person reads.
#[test]
fn file_types_counts_the_font_files_once() {
    let shared = families();
    let tab = Fonts::by_file_type(true);
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true));
    let files = shared.found.fonts.files().len();
    let Some(heading) = rows.iter().find(|r| r.contains("▾ File types")) else {
        panic!("no File types heading\n{}", rows.join("\n"));
    };
    assert!(
        heading.contains(&format!("{files} files · ")),
        "{heading}\n{}",
        rows.join("\n")
    );
    for gone in ["found", " fonts · "] {
        assert!(
            !rows.iter().any(|r| r.contains(gone)),
            "{gone:?}\n{}",
            rows.join("\n")
        );
    }
}

#[test]
fn the_search_shows_each_match_with_the_nodes_over_it_open() {
    let shared = families();
    let mut tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 100, 30, true);
    let mut search = open_search(&mut tab, &shared);
    search_type(&mut tab, &shared, &mut search, "liberation");
    let rows = list_rows(&tab, &shared, 100, 30);
    for want in [
        " ▾ Outline",
        "   ▾ Monospace",
        "     ▾ Liberation Mono",
        "       Regular  LiberationMono",
        "       Bold Italic  Liberation",
    ] {
        assert!(
            rows.iter().any(|r| r.starts_with(want)),
            "no {want:?}\n{}",
            rows.join("\n")
        );
    }
    for gone in ["Bitmap", "Serif", "DejaVu"] {
        assert!(
            !rows.iter().skip(2).any(|r| r.contains(gone)),
            "{gone} does not match\n{}",
            rows.join("\n")
        );
    }
    // a group counts what the search keeps under it
    assert!(
        rows.iter()
            .any(|r| r.starts_with("   ▾ Monospace") && r.contains("4 files · 0 active")),
        "{}",
        rows.join("\n")
    );
}

#[test]
fn the_search_opens_every_family_it_matches_and_not_only_the_highlighted_one_s() {
    let shared = families();
    let mut tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 100, 30, true);
    let mut search = open_search(&mut tab, &shared);
    search_type(&mut tab, &shared, &mut search, "mono");
    let rows = list_rows(&tab, &shared, 100, 30);
    for want in [
        "       Regular  cullet-mono.otf",
        "       Regular  DejaVuSansMono",
        "       Bold  LiberationMono",
    ] {
        assert!(
            rows.iter().any(|r| r.starts_with(want)),
            "no {want:?}\n{}",
            rows.join("\n")
        );
    }
}

#[test]
fn the_families_screen_at_both_sizes() {
    let mut text = String::new();
    for (w, h) in SIZES {
        let build = |tab: &mut Fonts, shared: &mut Shared| {
            family(tab, shared, "LiberationMono-Regular.ttf");
            act(tab, shared, "right.view.fonts");
            go_to(tab, shared, "NotoSerif-Bold.ttf");
        };
        let mut shared = families();
        let mut tab = Fonts::by_file_type(true);
        build(&mut tab, &mut shared);
        let with = screen(&tab, &shared, w, h, true);
        check_rows(&with, w, h);
        let mut mono_shared = families();
        let mut mono = Fonts::by_file_type(false);
        build(&mut mono, &mut mono_shared);
        let without = screen(&mono, &mono_shared, w, h, false);
        check_without_color(&with, &without, true);
        let all = rows_of(&with).join("\n");
        for must in ["▾ Liberation Mono", "▾ Noto Serif", "trust"] {
            assert!(all.contains(must), "{w}×{h} lacks {must:?}\n{all}");
        }
        text.push_str(&format!("== families {w}x{h} ==\n"));
        text.push_str(&snapshot_text(&without));
    }
    snapshot("fonts-families", &text);
}

#[test]
fn navigation_and_search_reuse_the_tree_and_states_on_the_large_machine() {
    let mut shared = vtium_config_core::fixture::large::shared();
    let mut tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 100, 30, true);
    let scans = found::scans();
    let layouts = tree::layouts();
    let builds = states::builds();
    assert_eq!(
        shared.found.fonts.files().len(),
        vtium_config_core::fixture::found::LARGE_FONTS
    );
    for row in [
        "down.view",
        "down.view",
        "down.view",
        "right.view.fonts",
        "right.view.fonts",
        "right.view.fonts",
        "enter.view.fonts",
        "enter.view.fonts",
        "left.view.fonts",
        "esc.view.fonts",
        "pgdn.view",
        "end.view",
        "home.view",
    ] {
        act(&mut tab, &shared, row);
        screen(&tab, &shared, 100, 30, true);
    }
    let mut search = open_search(&mut tab, &shared);
    search_type(&mut tab, &shared, &mut search, "family 01");
    screen(&tab, &shared, 80, 25, true);
    tab.filtered(&shared, None);
    screen(&tab, &shared, 80, 25, true);
    assert_eq!(found::scans(), scans, "a key read a folder");
    assert_eq!(tree::layouts(), layouts, "a key laid the tree out again");
    assert_eq!(states::builds(), builds, "a key built the states again");
    // Space on a family changes the document: the states are built again
    // once, and the tree is not laid out again
    let at = tab
        .find_items(&shared)
        .into_iter()
        .find(|i| i.name == "Family0005-Regular.ttf")
        .map(|i| i.index);
    let Some(at) = at else {
        panic!("no Family0005-Regular.ttf");
    };
    tab.update(&shared, Action::item("enter.typing.find", at));
    act(&mut tab, &shared, "left.view.fonts");
    let made = act(&mut tab, &shared, "space.view.fonts");
    assert_eq!(changes(&made).len(), 1, "{made:?}");
    apply(&mut shared, made);
    screen(&tab, &shared, 100, 30, true);
    screen(&tab, &shared, 100, 30, true);
    assert_eq!(states::builds(), builds + 1);

    // Return from File types and search by writing system.
    act(&mut tab, &shared, "home.view");
    act(&mut tab, &shared, "enter.view.fonts");
    act(&mut tab, &shared, "home.view");
    act(&mut tab, &shared, "enter.view.fonts");
    let mut search = open_search(&mut tab, &shared);
    for c in "family 01".chars() {
        search_key(&mut tab, &shared, &mut search, Key::char(c));
        screen(&tab, &shared, 100, 30, true);
    }
    for _ in 0..5 {
        search_key(&mut tab, &shared, &mut search, Key::plain(Code::Backspace));
        search_key(&mut tab, &shared, &mut search, Key::plain(Code::Down));
        screen(&tab, &shared, 100, 30, true);
    }
    search_key(&mut tab, &shared, &mut search, Key::plain(Code::Enter));
    common::repeat(&mut tab, &shared, "down.view", 50);
    screen(&tab, &shared, 80, 25, true);
    assert_eq!(found::scans(), scans);
    assert_eq!(states::builds(), builds + 1);
    assert_eq!(tree::layouts(), layouts);
}

/// Space and Enter act on the highlighted font, and the tab says so, so
/// the shell closes a kept search's filter; a move, `p`'s picture and a
/// letter the tab leaves alone act on no line.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 12.
#[test]
fn space_and_enter_act_on_the_highlighted_line_and_p_and_other_keys_do_not() {
    let shared = families();
    for (row, on_line) in [
        ("space.view.fonts", true),
        ("enter.view.fonts", true),
        ("p.view.fonts", false),
        ("n.view.fonts", false),
        ("down.view", false),
    ] {
        let mut tab = Fonts::by_file_type(true);
        screen(&tab, &shared, 100, 30, true);
        go_to(&mut tab, &shared, "LiberationMono-Regular.ttf");
        let acted = tab.act(&shared, Action::of(row));
        assert_eq!(acted.on_line, on_line, "{row}");
    }
}
