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

// The tab opens on the fonts for text: one row for each family, the
// monospaced families first, each with its state in one word, and the
// fonts built into vtium only among the file types.
#[test]
fn the_tab_opens_on_the_fonts_for_text_monospaced_first() {
    let shared = families();
    let tab = Fonts::new(true);
    assert_eq!(tab.filter(), Filter::Text);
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
    assert!(rows.contains("Show: Fonts for text ▾"), "{rows}");
    assert!(rows.contains("Liberation Mono"), "{rows}");
    assert!(rows.contains(FontState::NotActive.word()), "{rows}");
    assert!(!rows.contains("vtium-builtin"), "{rows}");
    let tree = rows_of(&screen(&Fonts::by_file_type(true), &shared, 100, 30, false)).join("\n");
    assert!(tree.contains("Show: File types ▾"), "{tree}");
}

// Enter on a family opens its card, and u then Enter gives the font to
// the console's look, the first in the list of looks, as the pick makes
// the change; the card then reads ready.
#[test]
fn a_family_s_card_gives_the_font_to_a_look() {
    let mut shared = families();
    let mut tab = Fonts::new(true);
    highlight(&mut tab, &shared, "Liberation Mono");
    act(&mut tab, &shared, "enter.view.fonts");
    assert_eq!(tab.node(), card::NODE);
    let rows = rows_of(&screen(&tab, &shared, 80, 25, false)).join("\n");
    assert!(
        rows.contains("Not active: installed for everyone"),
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
        rows.contains("Ready: installed for everyone and active."),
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

// Noto Color Emoji holds emoji alone, so it is not among the fonts for
// text, though the tree by file type lists it.
#[test]
fn an_emoji_font_is_not_among_the_fonts_for_text() {
    let shared = families();
    let known = Fonts::new(true).known(&shared);
    let names: Vec<&str> = known.text.iter().map(|r| r.family.name.as_str()).collect();
    assert!(names.contains(&"DejaVu Sans Mono"), "{names:?}");
    assert!(!names.contains(&"Noto Color Emoji"), "{names:?}");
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
