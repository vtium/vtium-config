//! The Fonts tab driven through its `Tab` methods on the screen map's
//! machine and on the large one: every row of the tab's nodes, Space and
//! Activate needed fonts and the changes they return, the action bar's
//! button and its count, that `t` sends nothing, the picture's switch and
//! the preview, the filters, the shell's search handed to the tab, the
//! detail and the install of a font of your own, the clicks on the places
//! the tab returns, F1's text and Find's items, and that a key that
//! filters or searches reads no folder and builds nothing again on 3,000
//! fonts.
//!
//! References:
//! - ADR-1206 D9: the tab implements `Tab` and `Searchable` over the
//!   shared state, the action and the commands.
//! - ADR-1206 D3: the navigation state holds the search, and each tab
//!   keeps the indexes that match.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated":
//!   Activate needed fonts, its count and its message, and fonts turned off on
//!   purpose staying off.
//! - ADR-1206 D10: nothing scans the font folders on a keypress.

mod common;

use std::path::PathBuf;

use common::{
    DEJAVU, act, apply, bar, click, every_state, machines, open_search, rows_of, screen,
    search_key, search_type, viewer,
};
use vtium_config_core::batch::Change as Batch;
use vtium_config_core::document::Edit;
use vtium_config_core::fontuse::{State, activate};
use vtium_config_core::found;
use vtium_config_core::found::fonts::Filter;
use vtium_config_core::preview::Shows;
use vtium_config_core::ui::{Action, Change, Command, Effect, Op, Request, Shared};
use vtium_config_tab_fonts::list::Sel;
use vtium_config_tab_fonts::states::{self, Item};
use vtium_config_tab_fonts::{Fonts, words};
use vtium_config_widgets::contract;
use vtium_config_widgets::keys::{Code, Key};
use vtium_config_widgets::menu::Entry;
use vtium_config_widgets::search::Search;
use vtium_config_widgets::tab::{Searchable, Tab};

/// The screen map's machine.
fn map() -> Shared {
    vtium_config_core::fixture::padnoir::shared()
}

/// Highlights the font whose file name is `name`, through Find.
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
fn every_row_of_the_tab_s_nodes_acts_or_does_nothing_and_only_space_and_a_change_the_document() {
    for (machine, build) in machines() {
        for node in ["fonts", "fonts.filter", "fonts.font"] {
            let Some(n) = contract::node(node) else {
                panic!("no node {node}");
            };
            for row in n.rows() {
                let mut shared = build();
                every_state(&mut shared);
                let mut tab = Fonts::by_file_type(true);
                screen(&tab, &shared, 100, 30, true);
                // open the level the node is
                match node {
                    "fonts.filter" => {
                        act(&mut tab, &shared, "enter.view.fonts");
                    }
                    "fonts.font" => {
                        // the last row above the divider before Active
                        // fonts is a font
                        act(&mut tab, &shared, "end.view");
                        act(&mut tab, &shared, "up.view");
                        act(&mut tab, &shared, "enter.view.fonts");
                    }
                    _ => {
                        act(&mut tab, &shared, "down.view");
                        act(&mut tab, &shared, "down.view");
                        act(&mut tab, &shared, "down.view");
                    }
                }
                assert_eq!(tab.node(), node, "{machine}: {node} did not open");
                let made = tab.update(&shared, Action::of(row.id));
                let changes = edits(&made);
                let allowed = matches!(row.id, "space.view.fonts" | "shift-a.view.fonts");
                assert!(
                    changes.is_empty() || allowed,
                    "{machine}: {} on {node} changed the document: {changes:?}",
                    row.id
                );
                screen(&tab, &shared, 100, 30, true);
            }
        }
    }
}

#[test]
fn space_activates_a_font_that_is_not_active_as_one_change() {
    let mut shared = map();
    every_state(&mut shared);
    let mut tab = Fonts::by_file_type(true);
    go_to(&mut tab, &shared, "ter-u16n.otb");
    let made = act(&mut tab, &shared, "space.view.fonts");
    assert_eq!(
        edits(&made),
        [Edit::Active {
            path: PathBuf::from("/usr/share/fonts/misc/ter-u16n.otb"),
            change: Some(Batch::Activate),
        }]
    );
    let steps = shared.documents.history().steps().len();
    apply(&mut shared, made);
    assert_eq!(shared.documents.history().steps().len(), steps + 1);
    screen(&tab, &shared, 100, 30, true);
    let at = tab.known(&shared).position(Item::File(1));
    assert!(at.is_some_and(|at| tab.known(&shared).active(at)));
}

#[test]
fn space_on_a_font_turned_off_on_purpose_turns_it_on_and_on_an_active_one_asks_first() {
    let mut shared = map();
    every_state(&mut shared);
    let mut tab = Fonts::by_file_type(true);
    // the document deactivates DejaVu, so Space takes the document's own
    // change back, to what the batch file holds
    go_to(&mut tab, &shared, "DejaVuSansMono.ttf");
    let made = act(&mut tab, &shared, "space.view.fonts");
    assert_eq!(
        edits(&made),
        [Edit::Active {
            path: PathBuf::from(DEJAVU),
            change: None,
        }]
    );
    apply(&mut shared, made);
    screen(&tab, &shared, 100, 30, true);
    // DejaVu is active again, and the look big uses it, so Space asks
    let made = act(&mut tab, &shared, "space.view.fonts");
    let [Command::Request(Request::Ask { question, then })] = made.as_slice() else {
        panic!("{made:?}");
    };
    assert!(
        question.contains(&words::deactivate_question("DejaVuSansMono.ttf", "big")),
        "{question}"
    );
    let made = tab.update(&shared, then.clone());
    assert_eq!(
        edits(&made),
        [Edit::Active {
            path: PathBuf::from(DEJAVU),
            change: Some(Batch::Deactivate),
        }]
    );
}

#[test]
fn space_says_why_it_cannot_change_a_font_that_fails_trust_or_one_not_installed() {
    let mut shared = map();
    every_state(&mut shared);
    let mut tab = Fonts::by_file_type(true);
    for (name, word) in [
        (
            "NotoColorEmoji.ttf",
            vtium_config_core::preview::words::MAP_UNTRUSTED,
        ),
        (
            "JetBrains Mono",
            vtium_config_core::preview::words::MAP_MISSING,
        ),
    ] {
        go_to(&mut tab, &shared, name);
        let made = act(&mut tab, &shared, "space.view.fonts");
        assert!(edits(&made).is_empty(), "{name}: {made:?}");
        let line = said(&made).unwrap_or_default();
        assert!(line.contains(word), "{name}: {line}");
    }
    let mut shared = map();
    let mut tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 100, 30, true);
    let made = act(&mut tab, &shared, "space.view.fonts");
    assert_eq!(said(&made).as_deref(), Some(words::SPACE_ON_FILTER));
    shared.message = None;
}

/// The font of your own in the screen map's fixture.
const OWN: &str = vtium_config_core::fixture::found::OWN_FONT;

/// A second file of the family Mine in your own folder, beside `OWN`.
const OWN_BOLD: &str = "/home/user/.local/share/fonts/Mine-Bold.ttf";

/// Where the install copies `OWN`.
const OWN_TARGET: &str = "/usr/local/share/fonts/Mine-Regular.ttf";

/// The screen map's machine, with `OWN_BOLD` found beside `OWN` as a
/// second font of the family Mine.
fn two_of_mine() -> Shared {
    let mut shared = map();
    let mut files = shared.found.fonts.files().to_vec();
    let mut bold = files
        .iter()
        .find(|f| f.path() == std::path::Path::new(OWN))
        .cloned()
        .expect("the font of your own");
    bold.resource.path = PathBuf::from(OWN_BOLD);
    files.push(bold);
    shared.found.fonts = vtium_config_core::found::fonts::Fonts::new(files);
    // as update does after a message that changes the fonts found
    shared.refresh_fonts();
    shared
}

#[test]
fn space_activates_a_style_of_your_own_or_every_file_of_a_family_and_never_a_class() {
    let mut shared = two_of_mine();
    let mut reads = shared.fonts.reads().unwrap().clone();
    reads.system_fonts = Some(PathBuf::from(env!("CARGO_TARGET_TMPDIR")));
    shared.fonts.read(reads);
    shared.refresh_fonts();
    let mut tab = Fonts::by_file_type(true);
    go_to(&mut tab, &shared, "Mine-Regular.ttf");
    let made = act(&mut tab, &shared, "space.view.fonts");
    assert_eq!(edits(&made).len(), 1, "{made:?}");
    apply(&mut shared, made);
    assert_eq!(state_of(&tab, &shared, OWN), Some(State::Active));
    assert_ne!(state_of(&tab, &shared, OWN_BOLD), Some(State::Active));
    shared.undo();
    // Left goes to the family, whose Space activates both of its files
    act(&mut tab, &shared, "left.view.fonts");
    let made = act(&mut tab, &shared, "space.view.fonts");
    assert_eq!(edits(&made).len(), 1, "{made:?}");
    apply(&mut shared, made);
    assert_eq!(shared.document().content().active.installs().count(), 2);
    for path in [OWN, OWN_BOLD] {
        assert_eq!(state_of(&tab, &shared, path), Some(State::Active));
    }
    let made = act(&mut tab, &shared, "space.view.fonts");
    apply(&mut shared, made);
    assert_eq!(shared.document().content().active.installs().count(), 0);
    // Left again goes to the class, where Space installs nothing
    act(&mut tab, &shared, "left.view.fonts");
    let made = act(&mut tab, &shared, "space.view.fonts");
    assert!(edits(&made).is_empty(), "{made:?}");
    assert_eq!(said(&made).as_deref(), Some(words::SPACE_ON_GROUP));
}

#[test]
fn a_font_of_your_own_the_document_installs_shows_as_its_copy_will() {
    let mut shared = map();
    let install = Edit::Install {
        source: PathBuf::from(OWN),
        target: Some(PathBuf::from(OWN_TARGET)),
    };
    let activate = Edit::Active {
        path: PathBuf::from(OWN_TARGET),
        change: Some(Batch::Activate),
    };
    let mut tab = Fonts::by_file_type(true);
    // installed and activated in one step, the font comes back active
    let made = shared.change(vtium_config_core::document::Change::new(
        "install and activate",
        Edit::All(vec![install.clone(), activate]),
    ));
    assert!(made.is_ok(), "{made:?}");
    go_to(&mut tab, &shared, "Mine-Regular.ttf");
    assert_eq!(state_of(&tab, &shared, OWN), Some(State::Active));
    // installed only, it comes back not active, and Space activates the
    // copy the install makes
    shared.undo();
    let made = shared.change(vtium_config_core::document::Change::new("install", install));
    assert!(made.is_ok(), "{made:?}");
    assert_eq!(state_of(&tab, &shared, OWN), Some(State::NotActive));
    let made = act(&mut tab, &shared, "space.view.fonts");
    assert_eq!(
        edits(&made),
        [Edit::Active {
            path: PathBuf::from(OWN_TARGET),
            change: Some(Batch::Activate),
        }]
    );
    apply(&mut shared, made);
    let made = act(&mut tab, &shared, "space.view.fonts");
    apply(&mut shared, made);
    assert_eq!(
        state_of(&tab, &shared, OWN),
        Some(State::NotActive),
        "an explicit Install only survives the toggle"
    );
}

/// The state the tab gives the font file at `path`.
fn state_of(tab: &Fonts, shared: &Shared, path: &str) -> Option<State> {
    let known = tab.known(shared);
    let i = shared
        .found
        .fonts
        .files()
        .iter()
        .position(|f| f.path() == std::path::Path::new(path))?;
    let at = known.position(Item::File(i))?;
    known.state(at).cloned()
}

#[test]
fn activate_missing_is_one_change_that_leaves_fonts_turned_off_on_purpose_off() {
    for (machine, build) in machines() {
        let mut shared = build();
        every_state(&mut shared);
        let mut tab = Fonts::by_file_type(true);
        screen(&tab, &shared, 100, 30, true);
        let made = act(&mut tab, &shared, "shift-a.view.fonts");
        let changes = edits(&made);
        let [Edit::All(all)] = changes.as_slice() else {
            panic!("{machine}: {made:?}");
        };
        assert_eq!(all.len(), 1, "{machine}: {all:?}");
        let [Edit::Active { path, change }] = all.as_slice() else {
            panic!("{all:?}");
        };
        assert_eq!(*change, Some(Batch::Activate));
        assert!(
            !path.ends_with("DejaVuSansMono.ttf") && !path.ends_with("Family0004-Regular.ttf"),
            "{machine}: a font turned off on purpose was activated"
        );
        let line = said(&made).unwrap_or_default();
        assert!(
            line.contains(&activate::words::stays_off(1)),
            "{machine}: {line}"
        );
        // the count of fonts it cannot activate is each machine's own
        assert!(
            (1..=100).any(|n| line.ends_with(&activate::words::cannot(n, false))),
            "{machine}: {line}"
        );
        assert!(line.chars().count() <= 80, "{line}");
        // the message comes first, so a refusal would replace it
        assert!(matches!(
            made.first(),
            Some(Command::Change(Change::Say(_)))
        ));
        apply(&mut shared, made);
        screen(&tab, &shared, 100, 30, true);
        assert_eq!(tab.known(&shared).counts().not_active, 0, "{machine}");
        // Undo takes it back as one step
        shared.undo();
        screen(&tab, &shared, 100, 30, true);
        assert_eq!(tab.known(&shared).counts().not_active, 1, "{machine}");
    }
}

#[test]
fn enter_on_the_configuration_s_row_does_what_a_does() {
    let mut shared = map();
    every_state(&mut shared);
    let mut tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 100, 30, true);
    act(&mut tab, &shared, "down.view");
    assert_eq!(tab.sel(), Sel::Activate);
    let by_enter = act(&mut tab, &shared, "enter.view.fonts");
    let by_a = act(&mut tab, &shared, "shift-a.view.fonts");
    assert_eq!(by_enter, by_a);
    assert_eq!(edits(&by_enter).len(), 1);
}

#[test]
fn the_bar_counts_activate_needed_fonts_while_a_font_waits_and_drops_it_otherwise() {
    let mut shared = map();
    let tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 100, 30, true);
    let labels = |tab: &Fonts, shared: &Shared| -> Vec<String> {
        bar(tab, shared)
            .buttons
            .iter()
            .map(|b| format!("[{}] {}", b.key, b.label))
            .collect()
    };
    assert!(
        !labels(&tab, &shared).iter().any(|l| l.starts_with("[A]")),
        "{:?}",
        labels(&tab, &shared)
    );
    assert!(
        !tab.bar(&shared)
            .iter()
            .any(|r| r.id == "shift-a.view.fonts")
    );
    // the change counts at once, before the tab is drawn again
    every_state(&mut shared);
    assert!(
        tab.bar(&shared)
            .iter()
            .any(|r| r.id == "shift-a.view.fonts")
    );
    let short = activate::words::bar(1);
    assert!(
        tab.bar_labels(&shared)
            .contains(&("shift-a.view.fonts", short.clone())),
        "{:?}",
        tab.bar_labels(&shared)
    );
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true));
    let button = format!("[A] {short}");
    assert!(labels(&tab, &shared).contains(&button));
    let last = rows.last().cloned().unwrap_or_default();
    assert!(last.contains(&button), "{last}");
    // at 80 columns the bar moves it behind More, so it stays reachable,
    // and More names it in full
    let rows = rows_of(&screen(&tab, &shared, 80, 25, true));
    let last = rows.last().cloned().unwrap_or_default();
    assert!(last.contains("[.] More"), "{last}");
    let bar = bar(&tab, &shared);
    let at = bar
        .buttons
        .iter()
        .position(|b| b.action == Some("shift-a.view.fonts"))
        .expect("the bar has the button");
    let more = bar.more_menu(&[at]);
    assert_eq!(
        more.first().and_then(|e| match e {
            Entry::Item(item) => Some(item.label.clone()),
            Entry::Separator => None,
        }),
        Some(activate::words::button(1))
    );
}

#[test]
fn the_bar_shows_search_and_activate_needed_together_at_100_by_30_and_more_holds_open() {
    for (machine, build) in machines() {
        let mut shared = build();
        let mut tab = Fonts::by_file_type(true);
        every_state(&mut shared);
        screen(&tab, &shared, 100, 30, true);
        // the configuration's own row, as the book's laptop shows it
        act(&mut tab, &shared, "down.view");
        let rows = rows_of(&screen(&tab, &shared, 100, 30, true));
        let last = rows.last().cloned().unwrap_or_default();
        let n = tab.known(&shared).counts().not_active;
        let search = vtium_config_widgets::contract::row("ctrl-f.view.search")
            .map(|r| format!("[{}] {}", r.bar_key, r.label))
            .expect("the key table's Search");
        for button in [search, format!("[A] {}", activate::words::bar(n))] {
            assert!(
                last.contains(&button),
                "{machine}: {button} is not on {last}"
            );
        }
        // Ctrl+F is wider than `?` was, so Open goes behind More, which
        // keeps it in reach
        assert!(last.contains("[.] More"), "{machine}: {last}");
        assert!(
            bar(&tab, &shared)
                .buttons
                .iter()
                .any(|b| b.action == Some("enter.view.fonts")),
            "{machine}: the bar holds Open"
        );
    }
}

#[test]
fn space_s_button_says_deactivate_on_an_active_font_file_and_why_on_a_built_in_font() {
    let shared = map();
    let mut tab = Fonts::by_file_type(true);
    let space = |tab: &Fonts, shared: &Shared| {
        tab.bar_labels(shared)
            .into_iter()
            .find(|(id, _)| *id == "space.view.fonts")
            .map(|(_, label)| label)
    };
    go_to(&mut tab, &shared, "DejaVuSansMono.ttf");
    assert_eq!(space(&tab, &shared).as_deref(), Some(words::DEACTIVATE));
    go_to(&mut tab, &shared, "ter-u16n.otb");
    assert_eq!(space(&tab, &shared), None, "ter-u16n.otb is not active");
    go_to(&mut tab, &shared, "vtium-builtin");
    assert_eq!(
        space(&tab, &shared).as_deref(),
        Some(words::WHY),
        "Space explains on a built-in font"
    );
}

// Space on the built-in font changes nothing, and says what the screen
// did not show before: the facts already say `● always active`, so Space
// says that the font cannot be turned off. The bar offers Space there,
// under a label that says it explains.
//
// References:
// - The UI spec's task "Can the built-in font be turned off?", in
//   docs/design-notes/vtium-config/ui-spec/fonts.md: Space's message and
//   its place on the bar.
#[test]
fn space_on_the_built_in_font_says_it_cannot_be_turned_off_and_the_bar_offers_it() {
    let shared = map();
    let mut tab = Fonts::by_file_type(true);
    go_to(&mut tab, &shared, "vtium-builtin");
    for (w, h) in [(100, 30), (80, 25)] {
        let rows = rows_of(&screen(&tab, &shared, w, h, false));
        // the facts beside the list wrap a sentence over their rows, so
        // they are read on their own, one space between words
        let facts: Vec<&str> = rows
            .iter()
            .filter_map(|r| r.rsplit_once('│').map(|(_, f)| f))
            .collect();
        for text in [rows.join(" "), facts.join(" ")] {
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                !text.contains(words::SPACE_BUILT_IN),
                "{w}x{h}: the screen says it before Space"
            );
        }
        let last = rows.last().cloned().unwrap_or_default();
        let button = format!("[Space] {}", words::WHY);
        assert!(last.contains(&button), "{w}x{h}: {button} is not on {last}");
    }
    let made = act(&mut tab, &shared, "space.view.fonts");
    assert!(edits(&made).is_empty(), "{made:?}");
    assert_eq!(said(&made).as_deref(), Some(words::SPACE_BUILT_IN));
}

/// The row of the list that names `name`, or the start of a name the
/// row cuts short, with a mark after it, its words one space apart. A
/// screen with no such row fails the test.
fn row_of(tab: &Fonts, shared: &Shared, name: &str) -> String {
    let start: String = name.chars().take(12).collect();
    let rows = rows_of(&screen(tab, shared, 100, 30, false));
    let Some(row) = rows
        .iter()
        .map(|r| r.split_whitespace().collect::<Vec<_>>().join(" "))
        .find(|r| r.contains(&start) && r.contains(['●', '○', '✗']))
    else {
        panic!("no row names {name}:\n{}", rows.join("\n"));
    };
    row
}

// A font's line says whether the console draws it: the built-in font
// where the console said it draws the built-in font, and a file of the
// font set that the console said it draws. In a terminal that is not a
// vtium console, which names no font, no line says it.
//
// References:
// - The UI spec's task "Can the built-in font be turned off?", in
//   docs/design-notes/vtium-config/ui-spec/fonts.md: the line says
//   whether the console draws the font.
#[test]
fn the_line_of_a_font_the_console_draws_says_so() {
    let mut shared = map();
    let mut tab = Fonts::by_file_type(true);
    shared.console.shown_font = None;
    go_to(&mut tab, &shared, "vtium-builtin");
    let row = row_of(&tab, &shared, "vtium-builtin");
    assert!(
        row.contains(&format!("vtium-builtin {}", words::ALWAYS.0)),
        "{row}"
    );
    shared.console.shown_font = Some("vtium-builtin".to_owned());
    let row = row_of(&tab, &shared, "vtium-builtin");
    let draws = format!("vtium-builtin {}", words::CONSOLE_DRAWS.0);
    assert!(row.contains(&draws), "{row}");
    // a file of the font set the console draws: the font set proof, which
    // the look big uses, made of DejaVu Sans Mono, which is active
    let change = vtium_config_core::document::Change::new(
        "proof draws DejaVu Sans Mono",
        Edit::FontSet {
            frit: "proof".to_owned(),
            edit: vtium_config_core::document::FontSetEdit::Keep(
                "source=font:DejaVu Sans Mono\n".to_owned(),
            ),
        },
    );
    assert!(shared.change(change).is_ok());
    shared.console.shown_font = None;
    let table = std::sync::Arc::clone(shared.fonts.table());
    let Some((path, set)) = table.used.fonts.iter().find_map(|f| {
        let path = f.path.clone()?;
        let user = f.users.first()?;
        (f.state == State::Active).then(|| (path, user.font_set.clone()))
    }) else {
        panic!("no look uses an active font file");
    };
    let file = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    go_to(&mut tab, &shared, &file);
    let row = row_of(&tab, &shared, &file);
    assert!(!row.contains(words::CONSOLE_DRAWS.0), "{row}");
    assert!(
        !row_of(&tab, &shared, "vtium-builtin").contains(words::CONSOLE_DRAWS.0),
        "the built-in font's line says it beside {file}"
    );
    shared.console.shown_font = Some(set.clone());
    let row = row_of(&tab, &shared, &file);
    assert!(row.contains(words::CONSOLE_DRAWS.0), "{set}: {row}");
}

// The Fonts tab previews a font and sends none to the console: its list
// has no row for `t`, and the action of a `t` typed there makes nothing.
//
// References:
// - ADR-1201 D4, its note of 2026-11-29: a font reaches the console only through a look that is used.
#[test]
fn t_sends_no_font_to_the_console() {
    let mut shared = map();
    every_state(&mut shared);
    let mut tab = Fonts::by_file_type(true);
    go_to(&mut tab, &shared, "cullet-mono.otf");
    let fonts = vtium_config_widgets::contract::node("fonts").expect("the fonts node");
    assert!(fonts.rows().all(|r| r.key != "t"), "no row takes t");
    assert_eq!(act(&mut tab, &shared, "t.view.fonts"), []);
}

#[test]
fn p_switches_the_picture_or_says_this_terminal_shows_none() {
    let mut shared = map();
    let mut tab = Fonts::by_file_type(true);
    go_to(&mut tab, &shared, "DejaVuSansMono.ttf");
    assert!(!tab.picture());
    assert!(act(&mut tab, &shared, "p.view.fonts").is_empty());
    assert!(tab.picture());
    let preview = tab.preview(&shared);
    assert_eq!(
        preview.as_ref().and_then(|p| p.font.as_deref()),
        Some(DEJAVU)
    );
    assert!(matches!(
        preview.as_ref().map(|p| p.shows),
        Some(Shows::Font { detail: false })
    ));
    assert_eq!(preview.as_ref().and_then(|p| p.in_document.clone()), None);
    // the picture goes inside the box under the list
    let view = viewer(&shared, &tab, 100, 30);
    let Some(place) = preview.and_then(|p| p.place) else {
        panic!("no place for the picture at 100×30");
    };
    assert!(
        place.x > view.x && place.y > view.y + 2,
        "{place:?} in {view:?}"
    );
    assert!(
        place.x + place.width < view.x + view.width,
        "{place:?} in {view:?}"
    );
    assert!(
        place.y + place.height < view.y + view.height,
        "{place:?} in {view:?}"
    );
    act(&mut tab, &shared, "p.view.fonts");
    assert!(matches!(
        tab.preview(&shared).map(|p| p.shows),
        Some(Shows::Font { detail: true })
    ));
    // the filter line previews nothing
    act(&mut tab, &shared, "home.view");
    assert!(tab.preview(&shared).is_none());
    shared.console.live = vtium_config_core::ui::Live::NotVtium;
    shared.console.graphics = false;
    let made = act(&mut tab, &shared, "p.view.fonts");
    assert_eq!(said(&made).as_deref(), Some(words::P_NO_IMAGES));
}

#[test]
fn a_filter_from_the_list_box_keeps_the_fonts_that_pass_it() {
    let shared = map();
    let mut tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 100, 30, true);
    act(&mut tab, &shared, "enter.view.fonts");
    assert_eq!(tab.node(), "fonts.filter");
    screen(&tab, &shared, 100, 30, true);
    act(&mut tab, &shared, "down.layer.list");
    act(&mut tab, &shared, "enter.layer.list");
    assert_eq!(tab.filter(), Filter::Bitmap);
    assert_eq!(tab.node(), "fonts");
    // only bitmap fonts' nodes show
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    assert!(
        rows.contains(vtium_config_core::found::words::OPENTYPE_BITMAP),
        "{rows}"
    );
    assert!(!rows.contains("Outline"), "{rows}");
    // Esc closes the box and leaves the filter
    act(&mut tab, &shared, "enter.view.fonts");
    act(&mut tab, &shared, "esc.layer.list");
    assert_eq!(tab.filter(), Filter::Bitmap);
    assert_eq!(tab.node(), "fonts");
}

#[test]
fn the_search_matches_a_font_s_family_and_its_file_name() {
    let shared = map();
    let mut tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 100, 30, true);
    let Some(s) = tab.searchable() else {
        panic!("the tab offers no search");
    };
    assert_eq!(s.fields(), ["family", "file"]);
    // Ctrl+F on the list is the shell's, and opens no search of the tab's
    act(&mut tab, &shared, "ctrl-f.view.search");
    assert!(tab.filtered_by().is_none() && tab.search().is_none());
    let mut search = open_search(&mut tab, &shared);
    assert_eq!(
        tab.node(),
        "fonts",
        "the shell answers the search row's node"
    );
    // Terminus is ter-u16n.otb's family, which its file name does not say
    search_type(&mut tab, &shared, &mut search, "terminus");
    assert_eq!(tab.sel(), Sel::Item(Item::File(1)));
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    assert!(
        rows.contains("ter-u16n.otb") && !rows.contains("DejaVu"),
        "{rows}"
    );
    search_key(&mut tab, &shared, &mut search, Key::plain(Code::Enter));
    assert!(tab.filtered_by().is_some_and(|s| !s.typing()));
    // a kept filter's Esc reaches the shell's search, which clears it
    search_key(&mut tab, &shared, &mut search, Key::plain(Code::Escape));
    assert!(tab.filtered_by().is_none());
    // the list shows every group again, with Terminus's nodes left open
    // so the highlight stays on it
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true)).join("\n");
    assert!(rows.contains("Monospace"), "{rows}");
    assert_eq!(tab.sel(), Sel::Item(Item::File(1)));
    assert!(rows.contains("Regular 8×16  ter-u16n.otb"), "{rows}");
}

#[test]
fn a_kept_filter_moves_the_highlight_among_the_matches_and_resumes_on_it() {
    let shared = map();
    let mut tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 100, 30, true);
    let mut search = open_search(&mut tab, &shared);
    search_type(&mut tab, &shared, &mut search, "mono");
    search_key(&mut tab, &shared, &mut search, Key::plain(Code::Enter));
    let matches = search.matches().to_vec();
    assert!(matches.len() > 2, "{matches:?}");
    let first = tab.highlighted();
    assert_eq!(first, matches.first().copied());
    // the list's own keys reach the tab while the filter is kept, and the
    // highlight passes the families' rows on its way to the next match
    act(&mut tab, &shared, "down.view");
    while tab.highlighted().is_none() {
        assert!(matches!(tab.sel(), Sel::Node(_)), "{:?}", tab.sel());
        act(&mut tab, &shared, "down.view");
    }
    let moved = tab.highlighted();
    assert_ne!(moved, first);
    assert!(moved.is_some_and(|at| matches.contains(&at)), "{moved:?}");
    // `?` resumes the search on the font the list highlights now
    search_key(&mut tab, &shared, &mut search, Key::char('?'));
    assert_eq!(search.highlighted(), moved);
    assert_eq!(tab.highlighted(), moved);
    assert!(tab.filtered_by().is_some_and(Search::typing));
    // the search closing lists every font again with the highlight kept
    tab.filtered(&shared, None);
    assert_eq!(tab.highlighted(), moved);
    assert!(tab.filtered_by().is_none());
}

#[test]
fn a_font_s_detail_scrolls_and_enter_installs_only_a_font_of_your_own() {
    let shared = map();
    let mut tab = Fonts::by_file_type(true);
    go_to(&mut tab, &shared, "Mine-Regular.ttf");
    assert_eq!(
        tab.system_font(&shared),
        Ok(PathBuf::from(vtium_config_core::fixture::found::OWN_FONT))
    );
    assert_eq!(
        tab.own_font(&shared),
        Some(PathBuf::from(vtium_config_core::fixture::found::OWN_FONT))
    );
    act(&mut tab, &shared, "enter.view.fonts");
    assert_eq!(tab.node(), "fonts.font");
    assert!(tab.bar(&shared).iter().any(|r| r.id == "enter.layer.font"));
    let made = act(&mut tab, &shared, "enter.layer.font");
    assert!(matches!(
        made.as_slice(),
        [Command::Change(Change::Say(_)), Command::Effect(Effect::Desk(Op::SystemFont { paths, .. }))]
            if paths == &[PathBuf::from(vtium_config_core::fixture::found::OWN_FONT)]
    ));
    act(&mut tab, &shared, "esc.layer");
    assert_eq!(tab.node(), "fonts");
    go_to(&mut tab, &shared, "NotoColorEmoji.ttf");
    assert_eq!(tab.own_font(&shared), None, "not a font of your own");
    act(&mut tab, &shared, "enter.view.fonts");
    assert!(!tab.bar(&shared).iter().any(|r| r.id == "enter.layer.font"));
    let made = act(&mut tab, &shared, "enter.layer.font");
    assert_eq!(
        said(&made).as_deref(),
        Some(vtium_config_core::fontpick::words::SYSTEM_FONT_NOT_YOURS)
    );
    // a detail taller than the viewer scrolls, and stops at its last row
    screen(&tab, &shared, 80, 25, true);
    for _ in 0..40 {
        act(&mut tab, &shared, "down.layer.detail");
    }
    let rows = rows_of(&screen(&tab, &shared, 80, 25, true)).join("\n");
    assert!(
        rows.contains("NotoColorEmoji.ttf · Noto Color Emoji"),
        "{rows}"
    );
    assert!(rows.contains("can write them."), "{rows}");
}

#[test]
fn clicks_land_on_the_places_the_tab_returns() {
    let shared = map();
    let mut tab = Fonts::by_file_type(true);
    // Find opens the nodes over the font, so its row shows
    go_to(&mut tab, &shared, "ter-u16n.otb");
    act(&mut tab, &shared, "home.view");
    let drawn = rows_of(&screen(&tab, &shared, 100, 30, true));
    let places = tab.places(&shared);
    let Some(&(rect, sel)) = places
        .rows
        .iter()
        .find(|(_, s)| *s == Sel::Item(Item::File(1)))
    else {
        panic!("no row of ter-u16n.otb in {places:?}");
    };
    // the place is where the view drew the font's row
    let row = drawn.get(usize::from(rect.y)).cloned().unwrap_or_default();
    assert!(row.contains("ter-u16n.otb"), "{row}");
    assert!(click(&mut tab, &shared, "click-row.view", rect.x + 4, rect.y).is_empty());
    assert_eq!(tab.sel(), sel);
    // a second click on the highlighted row opens it, as Enter does
    click(&mut tab, &shared, "click-row.view", rect.x + 4, rect.y);
    assert_eq!(tab.node(), "fonts.font");
    act(&mut tab, &shared, "esc.layer");
    // the filters' list box takes a click on a choice
    act(&mut tab, &shared, "home.view");
    act(&mut tab, &shared, "enter.view.fonts");
    screen(&tab, &shared, 100, 30, true);
    let Some(boxed) = tab.places(&shared).filters else {
        panic!("no list box");
    };
    // the fifth choice, after Fonts for text, File types,
    // Bitmap and Outline
    let Some(&(row, _)) = boxed.rows.get(4) else {
        panic!("{boxed:?}");
    };
    // the first click highlights the choice, and a click on the
    // highlighted choice keeps it
    click(
        &mut tab,
        &shared,
        "click-choice.layer.list",
        row.x + 2,
        row.y,
    );
    assert_eq!(tab.filter(), Filter::All);
    click(
        &mut tab,
        &shared,
        "click-choice.layer.list",
        row.x + 2,
        row.y,
    );
    assert_eq!(tab.filter(), Filter::Monospaced);
    assert_eq!(tab.node(), "fonts");
}

#[test]
fn f1_opens_the_facts_the_pane_cut_and_find_lists_every_font() {
    for (machine, build) in machines() {
        let shared = build();
        let mut tab = Fonts::by_file_type(true);
        screen(&tab, &shared, 80, 25, true);
        let items = tab.find_items(&shared);
        assert_eq!(items.len(), tab.known(&shared).items.len(), "{machine}");
        assert!(items.iter().all(|i| i.place.starts_with("Fonts › ")));
        let Some(first) = items
            .iter()
            .find(|i| i.name.ends_with(".ttf") && !i.name.starts_with("Mine"))
        else {
            panic!("{machine}: no .ttf");
        };
        assert!(
            tab.update(&shared, Action::item("enter.typing.find", first.index))
                .is_empty()
        );
        screen(&tab, &shared, 80, 25, true);
        let Some(text) = tab.full_text(&shared) else {
            panic!("{machine}: no full text at 80 columns");
        };
        assert!(text.contains("folder   /usr/"), "{machine}: {text}");
        assert!(!text.contains('…'), "{machine}: {text}");
    }
}

#[test]
fn the_tab_draws_only_into_the_viewer_it_is_given() {
    use ratatui_core::backend::TestBackend;
    use ratatui_core::layout::Rect;
    use ratatui_core::terminal::Terminal;
    for (machine, build) in machines() {
        let mut shared = build();
        every_state(&mut shared);
        let tab = Fonts::by_file_type(true);
        let area = Rect::new(3, 2, 90, 24);
        let Ok(mut terminal) = Terminal::new(TestBackend::new(100, 30));
        let drawn = terminal.draw(|f| {
            for cell in f.buffer_mut().content.iter_mut() {
                cell.set_symbol("#");
            }
            tab.draw(&shared, f, area);
        });
        assert!(drawn.is_ok());
        let buf = terminal.backend().buffer();
        for y in 0..30u16 {
            for x in 0..100u16 {
                if !area.contains((x, y).into()) {
                    let s = buf.cell((x, y)).map_or("", |c| c.symbol());
                    assert_eq!(s, "#", "{machine}: the tab drew at {x},{y}");
                }
            }
        }
        let _ = viewer(&shared, &tab, 100, 30);
    }
}

#[test]
fn a_filter_or_a_search_on_3000_fonts_reads_no_folder_and_builds_nothing_again() {
    let shared = vtium_config_core::fixture::large::shared();
    assert_eq!(
        shared.found.fonts.files().len(),
        vtium_config_core::fixture::found::LARGE_FONTS
    );
    let mut tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 100, 30, true);
    let scans = found::scans();
    let builds = states::builds();
    act(&mut tab, &shared, "enter.view.fonts");
    screen(&tab, &shared, 100, 30, true);
    act(&mut tab, &shared, "down.layer.list");
    act(&mut tab, &shared, "down.layer.list");
    act(&mut tab, &shared, "enter.layer.list");
    screen(&tab, &shared, 100, 30, true);
    let mut search = open_search(&mut tab, &shared);
    for c in "family 00".chars() {
        search_key(&mut tab, &shared, &mut search, Key::char(c));
        screen(&tab, &shared, 100, 30, true);
    }
    for _ in 0..5 {
        search_key(&mut tab, &shared, &mut search, Key::plain(Code::Backspace));
        search_key(&mut tab, &shared, &mut search, Key::plain(Code::Down));
        screen(&tab, &shared, 100, 30, true);
    }
    search_key(&mut tab, &shared, &mut search, Key::plain(Code::Enter));
    for _ in 0..50 {
        act(&mut tab, &shared, "down.view");
    }
    screen(&tab, &shared, 80, 25, true);
    assert_eq!(found::scans(), scans, "a key read a folder");
    assert_eq!(
        states::builds(),
        builds,
        "a key built the fonts' states again"
    );
}

#[test]
fn a_change_to_the_document_builds_the_states_again_once() {
    let mut shared = map();
    let tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 100, 30, true);
    let builds = states::builds();
    every_state(&mut shared);
    screen(&tab, &shared, 100, 30, true);
    screen(&tab, &shared, 100, 30, true);
    assert_eq!(states::builds(), builds + 1);
}

#[test]
fn a_change_to_a_font_no_look_uses_shows_on_its_row() {
    let mut shared = map();
    let mut tab = Fonts::by_file_type(true);
    // nothing activates ter-u16n.otb, and no look uses it
    go_to(&mut tab, &shared, "ter-u16n.otb");
    let made = act(&mut tab, &shared, "space.view.fonts");
    apply(&mut shared, made);
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true));
    let row = rows
        .iter()
        .find(|r| {
            r.split('│')
                .next()
                .is_some_and(|l| l.contains("ter-u16n.otb"))
        })
        .cloned();
    assert!(
        row.as_deref().is_some_and(|r| r.contains("● active")),
        "{row:?}"
    );
    // vtium-fonts's list activates cullet-mono.otf, and the document turns
    // it off
    go_to(&mut tab, &shared, "cullet-mono.otf");
    let made = act(&mut tab, &shared, "space.view.fonts");
    apply(&mut shared, made);
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true));
    let row = rows
        .iter()
        .find(|r| {
            r.split('│')
                .next()
                .is_some_and(|l| l.contains("cullet-mono.otf"))
        })
        .cloned();
    assert!(
        row.as_deref()
            .is_some_and(|r| r.contains(vtium_config_core::fontuse::words::TURNED_OFF)),
        "{row:?}"
    );
}

/// A first click on a font's row only highlights it, and the tab says it
/// acted on no line; a click on the highlighted row opens it, as Enter
/// does, and the tab says it acted on the line, so the shell closes a
/// kept search's filter.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 12.
#[test]
fn a_click_acts_on_the_line_only_where_the_line_is_highlighted() {
    use vtium_config_widgets::input::{Button, Key as Input, Mouse};
    let click_acts = |tab: &mut Fonts, shared: &Shared, x: u16, y: u16| {
        let mouse = Mouse {
            button: Button::Press(0),
            col: usize::from(x),
            row: usize::from(y),
        };
        tab.act(shared, Action::key("click-row.view", Input::Mouse(mouse)))
            .on_line
    };
    let shared = map();
    let mut tab = Fonts::by_file_type(true);
    go_to(&mut tab, &shared, "ter-u16n.otb");
    act(&mut tab, &shared, "home.view");
    screen(&tab, &shared, 100, 30, true);
    let places = tab.places(&shared);
    let Some(&(rect, _)) = places
        .rows
        .iter()
        .find(|(_, s)| *s == Sel::Item(Item::File(1)))
    else {
        panic!("no row of ter-u16n.otb in {places:?}");
    };
    assert!(!click_acts(&mut tab, &shared, rect.x + 4, rect.y));
    assert!(click_acts(&mut tab, &shared, rect.x + 4, rect.y));
    assert_eq!(tab.node(), "fonts.font");
}
