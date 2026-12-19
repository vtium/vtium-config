//! The fonts for text, the list the Fonts tab opens on, and a font's
//! card: one row for each family that can fill a look's text role, the
//! monospaced families first, each with its state in one word; Enter on a
//! family opens its card, `u` gives the font to a look through the pick,
//! a font in the home folder asks its one question first, and `f` shows
//! the family's files in the tree by file type.
//!
//! References:
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, decision 7 and "The screens": the Fonts tab and a font's card.
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "When the font is not ready": the one question of a font in the home folder.

mod common;

use common::*;
use vtium_config_core::document::Edit;
use vtium_config_core::fontpick::{self, FontState};
use vtium_config_core::found::fonts::Filter;
use vtium_config_core::ui::{Change, Command, Request, Shared};
use vtium_config_tab_fonts::Fonts;
use vtium_config_tab_fonts::card;
use vtium_config_tab_fonts::list::Sel;
use vtium_config_widgets::tab::Tab;

/// Moves the highlight down to the family `name` among the fonts for text.
fn highlight(tab: &mut Fonts, shared: &Shared, name: &str) {
    let known = tab.known(shared);
    let Some(row) = known.text.iter().find(|r| r.family.name == name) else {
        panic!("no family {name} among the fonts for text");
    };
    let Some(node) = known.node(row.entry) else {
        panic!("{name} stands on no node");
    };
    let want = Sel::Node(node.id);
    for _ in 0..64 {
        if tab.sel() == Sel::Group(vtium_config_tab_fonts::list::Branch::root(Filter::Text)) {
            act(tab, shared, "right.view.fonts");
        }
        if tab.sel() == want {
            return;
        }
        act(tab, shared, "down.view");
    }
    panic!("the highlight never reached {name}: {:?}", tab.sel());
}

/// The document changes among `commands`.
fn changes(commands: &[Command]) -> Vec<&vtium_config_core::document::Change> {
    commands
        .iter()
        .filter_map(|c| match c {
            Command::Change(Change::Document(d)) => Some(d),
            _ => None,
        })
        .collect()
}

// Switching the organization keeps the list in place. Enter opens a
// group, and Left closes it without leaving the group.
#[test]
fn the_tab_groups_families_inline_and_switches_to_writing_systems() {
    let shared = families();
    let mut tab = Fonts::new(true);
    let draw = |tab: &Fonts| rows_of(&screen(tab, &shared, 100, 30, false)).join("\n");
    let rows = draw(&tab);
    assert!(
        rows.contains("▸ All families") && rows.contains("▸ Monospaced"),
        "{rows}"
    );
    assert!(!rows.contains("Liberation Mono"));
    act(&mut tab, &shared, "enter.view.fonts");
    assert_eq!(tab.node(), "fonts");
    let compact = rows_of(&screen(&tab, &shared, 80, 25, false)).join("\n");
    assert!(
        compact.contains("writing system")
            && !compact.contains(vtium_config_tab_fonts::words::SAMPLE),
        "{compact}"
    );
    let rows = draw(&tab);
    assert!(
        rows.contains("Writing system") && rows.contains("▸ Latin"),
        "{rows}"
    );
    act(&mut tab, &shared, "enter.view.fonts");
    let compact = |tab: &Fonts| rows_of(&screen(tab, &shared, 80, 25, false)).join("\n");
    assert!(
        compact(&tab).contains("Family → Writing system"),
        "{}",
        compact(&tab)
    );
    let down = "down.view";
    let enter = "enter.view.fonts";
    act(&mut tab, &shared, down);
    if tab.sel() == Sel::Activate {
        act(&mut tab, &shared, down);
    }
    act(&mut tab, &shared, enter);
    let bitmap = draw(&tab);
    assert!(
        bitmap.contains("▾ Bitmap") && bitmap.contains("   ▸ Latin"),
        "{bitmap}"
    );
    act(&mut tab, &shared, down);
    act(&mut tab, &shared, enter);
    let latin = draw(&tab);
    assert!(
        !latin.contains(vtium_config_tab_fonts::words::SAMPLE),
        "{latin}"
    );
    assert!(
        latin.contains("       Terminus") && !latin.contains("Liberation Mono"),
        "{latin}"
    );
    act(&mut tab, &shared, down);
    act(&mut tab, &shared, "left.view.fonts");
    assert!(draw(&tab).contains("   ▸ Latin"));
    act(&mut tab, &shared, "left.view.fonts");
    act(&mut tab, &shared, down);
    act(&mut tab, &shared, enter);
    let outline = draw(&tab);
    assert!(
        outline.contains("▾ Outline") && outline.contains("   ▸ Latin"),
        "{outline}"
    );
    act(&mut tab, &shared, "home.view");
    act(&mut tab, &shared, enter);
    assert!(
        compact(&tab).contains("Writing system → Family"),
        "{}",
        compact(&tab)
    );
    act(&mut tab, &shared, down);
    if tab.sel() == Sel::Activate {
        act(&mut tab, &shared, down);
    }
    act(&mut tab, &shared, enter);
    let scripts = draw(&tab);
    assert!(
        scripts.contains("▾ Latin")
            && scripts.contains("   ▸ Bitmap")
            && scripts.contains("   ▸ Outline"),
        "{scripts}"
    );
    act(&mut tab, &shared, down);
    act(&mut tab, &shared, down);
    act(&mut tab, &shared, enter);
    let outline = draw(&tab);
    assert!(
        outline.contains("       Liberation Mono") && !outline.contains("Terminus"),
        "{outline}"
    );
    act(&mut tab, &shared, "home.view");
    act(&mut tab, &shared, enter);
    act(&mut tab, &shared, "end.view");
    act(&mut tab, &shared, enter);
    let known = tab.known(&shared);
    let names: Vec<&str> = known.text.iter().map(|r| r.family.name.as_str()).collect();
    let at = |name: &str| names.iter().position(|n| *n == name);
    let (Some(mono), Some(serif)) = (at("Liberation Mono"), at("Noto Serif")) else {
        panic!("{names:?}");
    };
    assert!(mono < serif, "{names:?}");
    assert!(
        known
            .text
            .windows(2)
            .all(|w| w[0].monospaced || !w[1].monospaced),
        "{names:?}"
    );
    assert_eq!(
        known.text.get(mono).map(|r| r.state),
        Some(FontState::NotActive)
    );
    let rows = rows_of(&screen(&tab, &shared, 100, 30, false)).join("\n");
    assert!(rows.contains("▾ All families"), "{rows}");
    assert!(rows.contains("Liberation Mono"), "{rows}");
    assert!(rows.contains(FontState::NotActive.word()), "{rows}");
    assert!(!rows.contains("vtium-builtin"), "{rows}");
    let tree = rows_of(&screen(&Fonts::by_file_type(true), &shared, 100, 30, false)).join("\n");
    assert!(tree.contains("File types"), "{tree}");
    act(&mut tab, &shared, "left.view.fonts");
    assert!(!draw(&tab).contains("Liberation Mono"));
}

#[test]
fn hidden_families_stay_in_one_flat_list_in_every_order() {
    let mut shared = families();
    shared
        .documents
        .set_font_hidden("Liberation Mono", true)
        .unwrap();
    let mut tab = Fonts::new(true);
    for family_first in [true, false, true, false] {
        act(&mut tab, &shared, "end.view");
        assert_eq!(tab.sel(), Sel::Hidden);
        act(&mut tab, &shared, "enter.view.fonts");
        let rows = rows_of(&screen(&tab, &shared, 100, 36, false)).join("\n");
        let (visible, hidden) = rows
            .split_once("▾ Hidden fonts (1)")
            .unwrap_or_else(|| panic!("{rows}"));
        assert_eq!(visible.contains("▸ All families"), family_first, "{rows}");
        assert!(
            hidden
                .lines()
                .nth(1)
                .is_some_and(|line| line.contains("     Liberation Mono")),
            "{rows}"
        );
        act(&mut tab, &shared, "down.view");
        assert!(
            tab.bar_labels(&shared)
                .iter()
                .any(|(id, label)| *id == "enter.view.fonts" && label == "Show")
        );
        act(&mut tab, &shared, "left.view.fonts");
        act(&mut tab, &shared, "home.view");
        act(&mut tab, &shared, "enter.view.fonts");
    }
}

// Enter on a family opens its card, and u then Enter gives the font to
// the console's look, the first in the list of looks, as the pick makes
// the change; the card then reads active.
#[test]
fn a_family_s_card_gives_the_font_to_a_look() {
    let mut shared = families();
    let mut tab = Fonts::new(true);
    highlight(&mut tab, &shared, "Liberation Mono");
    act(&mut tab, &shared, "enter.view.fonts");
    assert_eq!(tab.node(), card::NODE);
    let rows = rows_of(&screen(&tab, &shared, 80, 25, false)).join("\n");
    assert!(
        rows.contains("System font. Use in a look activates it."),
        "{rows}"
    );
    assert!(rows.contains("[u] Use in a look"), "{rows}");
    assert!(act(&mut tab, &shared, card::ROW_USE).is_empty());
    assert_eq!(tab.node(), card::NODE_LOOKS);
    // the console draws the built-in look default, so the change goes
    // into a copy of it
    assert_eq!(
        fontpick::shared::looks(&shared).first().map(String::as_str),
        Some("default")
    );
    let made = act(&mut tab, &shared, "enter.layer.list");
    assert_eq!(tab.node(), card::NODE);
    let names: Vec<&str> = changes(&made).iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        names,
        [fontpick::words::font_of_look(
            "default-2",
            "Liberation Mono"
        )]
    );
    apply(&mut shared, made);
    let rows = rows_of(&screen(&tab, &shared, 80, 25, false)).join("\n");
    assert!(
        rows.contains("Active in vtium. Available in Looks."),
        "{rows}"
    );
}

// A font in the home folder asks the one question first, and its yes
// makes the pick with the install for everyone, as one change.
#[test]
fn a_font_in_the_home_folder_asks_one_question_first() {
    let mut shared = fixture_with_system_fonts(&system_fonts("plain"));
    let mut tab = Fonts::new(true);
    let name = {
        let known = tab.known(&shared);
        let Some(row) = known.text.iter().find(|r| r.state == FontState::InHome) else {
            panic!("no font in the home folder among the fonts for text");
        };
        row.family.name.clone()
    };
    highlight(&mut tab, &shared, &name);
    act(&mut tab, &shared, "enter.view.fonts");
    act(&mut tab, &shared, card::ROW_USE);
    let asked = act(&mut tab, &shared, "enter.layer.list");
    let [Command::Request(Request::Ask { question, then })] = asked.as_slice() else {
        panic!("{asked:?}");
    };
    assert_eq!(
        *question,
        format!("Install {name} for everyone when you save?")
    );
    assert!(changes(&asked).is_empty());
    let made = tab.update(&shared, then.clone());
    let found = changes(&made);
    let [change] = found.as_slice() else {
        panic!("{made:?}");
    };
    let Edit::All(edits) = &change.edit else {
        panic!("{change:?}");
    };
    assert!(
        matches!(
            edits.first(),
            Some(Edit::Install {
                target: Some(_),
                ..
            })
        ),
        "{edits:?}"
    );
    apply(&mut shared, made);
    assert_eq!(tab.node(), card::NODE);
}

// f on a card shows the family's files in the tree by file type, with the
// family highlighted and open.
#[test]
fn files_shows_the_family_in_the_tree_by_file_type() {
    let shared = families();
    let mut tab = Fonts::new(true);
    highlight(&mut tab, &shared, "Liberation Mono");
    let at = tab.sel();
    act(&mut tab, &shared, "enter.view.fonts");
    act(&mut tab, &shared, card::ROW_FILES);
    assert_eq!(tab.node(), "fonts");
    assert_eq!(tab.filter(), Filter::All);
    assert_eq!(tab.sel(), at);
    let rows = rows_of(&screen(&tab, &shared, 100, 30, false)).join("\n");
    assert!(rows.contains("▾ Liberation Mono"), "{rows}");
    assert!(rows.contains("Bold  LiberationMono-Bold"), "{rows}");
}

/// The home copy and the system style become available together.
/// A second Space cancels the copy and the activation.
#[test]
fn space_activates_a_mixed_family_in_one_change() {
    let folder = system_fonts("mixed");
    let mut shared = fixture_with_system_fonts(&folder);
    let own = std::path::Path::new(vtium_config_core::fixture::found::OWN_FONT);
    let mut files = shared.found.fonts.files().to_vec();
    let mut bold = files.iter().find(|f| f.path() == own).unwrap().clone();
    // The tree separates Monospace and Sans serif. Text has one row.
    let Some(vtium_config_core::discover::Described::Font(desc)) = &mut bold.described else {
        panic!("Mine lacks a description");
    };
    let face = desc.faces.first_mut().expect("a face");
    face.style = "Bold".to_owned();
    face.monospaced = !face.monospaced;
    bold.resource.own = false;
    bold.resource.trust = Ok(());
    let path = std::path::Path::new("/usr/share/fonts/Mine-Bold.ttf");
    bold.resource.path = path.to_owned();
    files.push(bold);
    shared.found.fonts = vtium_config_core::found::fonts::Fonts::new(files);
    shared.refresh_fonts();
    let mut tab = Fonts::new(true);
    highlight(&mut tab, &shared, "Mine");
    let before = shared.document().content().active.clone();
    let made = act(&mut tab, &shared, "space.view.fonts");
    assert_eq!(changes(&made).len(), 1, "{made:?}");
    apply(&mut shared, made);
    for file in [own, path] {
        assert_eq!(
            shared.font_state(file),
            Some(&vtium_config_core::fontuse::State::Active)
        );
    }
    let target = folder.join("Mine-Regular.ttf");
    assert_eq!(
        shared.document().content().active.install_of(own),
        Some(target.as_path())
    );
    assert!(!target.exists());
    for key in [None, Some("enter.view.fonts")] {
        if let Some(key) = key {
            act(&mut tab, &shared, key);
        }
        let rows = rows_of(&screen(&tab, &shared, 100, 30, false)).join("\n");
        assert!(rows.contains("Save copies"), "{rows}");
        assert!(rows.contains("Regular, Bold"), "{rows}");
        assert!(!rows.contains("Ready: installed"), "{rows}");
    }
    act(&mut tab, &shared, "esc.view.fonts");
    let made = act(&mut tab, &shared, "space.view.fonts");
    apply(&mut shared, made);
    assert_eq!(shared.document().content().active, before);
}

// Where the system fonts folder holds another file of the font's name,
// the one question says that the install replaces it.
#[test]
fn the_question_names_the_installed_file_it_replaces() {
    let folder = system_fonts("replaces");
    let mine = std::path::Path::new(vtium_config_core::fixture::found::OWN_FONT);
    let Some(file) = mine.file_name() else {
        panic!("{}", mine.display());
    };
    std::fs::write(folder.join(file), "another font\n").unwrap_or_else(|e| panic!("{e}"));
    let shared = fixture_with_system_fonts(&folder);
    let mut tab = Fonts::new(true);
    highlight(&mut tab, &shared, "Mine");
    let space = act(&mut tab, &shared, "space.view.fonts");
    assert!(
        matches!(space.as_slice(), [Command::Request(Request::Ask { question, .. })] if question.contains("replaces") && question.contains("Mine-Regular.ttf")),
        "{space:?}"
    );
    act(&mut tab, &shared, "enter.view.fonts");
    act(&mut tab, &shared, card::ROW_USE);
    let asked = act(&mut tab, &shared, "enter.layer.list");
    let [Command::Request(Request::Ask { question, .. })] = asked.as_slice() else {
        panic!("{asked:?}");
    };
    assert_eq!(
        question,
        "Install Mine for everyone when you save? Save replaces the Mine-Regular.ttf already installed."
    );
}

// Families that lack printable ASCII can still fill a role in a font set.
#[test]
fn an_emoji_family_can_be_managed_without_offering_it_as_regular() {
    let shared = families();
    let mut tab = Fonts::new(true);
    highlight(&mut tab, &shared, "Noto Color Emoji");
    assert!(tab.bar(&shared).iter().any(|r| r.id == "space.view.fonts"));
    act(&mut tab, &shared, "enter.view.fonts");
    assert_eq!(tab.node(), card::NODE);
    assert!(!tab.bar(&shared).iter().any(|r| r.id == card::ROW_USE));
    act(&mut tab, &shared, card::ROW_USE);
    assert_eq!(tab.node(), card::NODE);
}

/// A fresh, empty folder that stands for the system fonts folder in the
/// test `name`.
fn system_fonts(name: &str) -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("text-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    dir
}

/// The screen map's machine, with `folder` as the folder a font of the
/// person's own is installed into for everyone.
fn fixture_with_system_fonts(folder: &std::path::Path) -> Shared {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let Some(mut reads) = shared.fonts.reads().cloned() else {
        panic!("the screen map's machine has no reads");
    };
    reads.system_fonts = Some(folder.to_path_buf());
    shared.read_fonts(reads);
    shared
}

#[test]
fn reserved_fonts_stay_visible_and_can_still_be_deactivated() {
    let mut shared = vtium_config_core::fixture::fresh::shared();
    shared
        .documents
        .set_font_hidden("Cullet Mono", true)
        .unwrap();
    let mut tab = Fonts::new(true);
    highlight(&mut tab, &shared, "Cullet Mono");
    assert!(act(&mut tab, &shared, "h.view.fonts").is_empty());
    assert!(tab.bar(&shared).iter().all(|row| row.id != "h.view.fonts"));
    let rows = rows_of(&screen(&tab, &shared, 100, 30, false)).join("\n");
    assert!(
        rows.contains("Reserved font") && rows.contains("vtium-config.conf"),
        "{rows}"
    );
    assert!(tab.bar_labels(&shared).iter().any(|(id, label)| {
        *id == "space.view.fonts" && label == vtium_config_tab_fonts::words::DEACTIVATE
    }));
    assert!(!act(&mut tab, &shared, "space.view.fonts").is_empty());
}
