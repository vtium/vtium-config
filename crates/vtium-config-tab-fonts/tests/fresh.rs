//! Activate needed fonts on the Fonts tab of a fresh machine: vtium and
//! vtium-fonts just installed, with no vtium.conf and no batch.conf. A
//! person picks one of the font sets the console packages install, and
//! presses `[A]`, or Enter on the list's first item. Afterwards no font
//! the configuration uses waits, the tab marks nothing as not all active,
//! the message names nothing it could not do, and the batch file the save
//! writes reads with no fault and keeps the fresh install's own fonts.
//!
//! References:
//! - ADR-1205 D4, "Fonts a configuration uses but has not activated": Activate needed fonts activates the fonts not active as one change, and a font that is not installed is never activated.
//! - ADR-1204 D8, "A set finds its optional sources": a set works without a font that only its layers name.

mod common;

use common::{act, apply, screen};
use vtium_config_core::document::{Change, Edit};
use vtium_config_core::fixture::fresh;
use vtium_config_core::fontuse::State;
use vtium_config_core::fontuse::activate::words;
use vtium_config_core::ui::Shared;
use vtium_config_tab_fonts::Fonts;
use vtium_config_tab_fonts::list::Sel;

/// The fresh machine with the top level's font set set to `set`, as the
/// Settings tab sets it.
fn picked(set: &str) -> Shared {
    let mut shared = fresh::shared();
    let text = format!("{}font-name = {set}\n", vtium_config_core::drafts::HEADER);
    let made = shared.change(Change::new(format!("font-name = {set}"), Edit::Text(text)));
    assert!(made.is_ok(), "{made:?}");
    shared
}

/// Everything that holds once Activate needed fonts ran on `set`.
fn settled(tab: &Fonts, shared: &Shared, set: &str) {
    screen(tab, shared, 100, 30, true);
    let known = tab.known(shared);
    assert!(known.to_activate().is_empty(), "{set}: a font still waits");
    assert!(known.counts().all_active(), "{set}: {:?}", known.counts());
    for font in &known.used().fonts {
        assert!(
            font.state == State::Active || font.optional_absent(),
            "{set}: {font:?}"
        );
    }
    drop(known);
    // a message that names no font it could not activate
    let said = shared.message.as_ref().map(|m| m.line.clone());
    assert!(
        said.as_deref().is_some_and(|l| !l.contains("cannot")),
        "{set}: {said:?}"
    );

    // the batch file the save writes, from the list of a fresh install
    let start = fresh::start();
    let changes = &shared.document().content().active;
    let Some(text) = vtium_config_core::batch::applied(None, &start, changes) else {
        assert!(changes.is_empty(), "{set}: the save writes no batch file");
        return;
    };
    let read = vtium_settings::batch::Batch::parse(text.as_bytes(), std::path::Path::new(""));
    assert!(read.findings.is_empty(), "{set}: {:?}", read.findings);
    for (path, _) in changes.iter() {
        assert!(read.batch.holds(path), "{set}: {}", path.display());
    }
    for vtium_settings::batch::Entry::Path(path) in start.fresh.entries() {
        assert!(read.batch.holds(path), "{set}: {}", path.display());
    }
}

#[test]
fn a_on_a_fresh_install_activates_each_font_that_waits_and_leaves_no_gap() {
    for set in fresh::CONSOLE_SETS {
        let mut shared = picked(set);
        let mut tab = Fonts::by_file_type(true);
        screen(&tab, &shared, 100, 30, true);
        let waiting = tab.known(&shared).to_activate();
        let made = act(&mut tab, &shared, "shift-a.view.fonts");
        apply(&mut shared, made);
        let activated: Vec<_> = shared
            .document()
            .content()
            .active
            .iter()
            .map(|(p, _)| p.to_path_buf())
            .collect();
        assert_eq!(activated, waiting, "{set}");
        settled(&tab, &shared, set);
    }
}

#[test]
fn enter_on_the_first_item_of_a_fresh_install_does_the_same() {
    // cullet-mono's emoji layer names Noto Color Emoji, which waits, and
    // its symbols layer a font no package installed here
    let mut shared = picked("cullet-mono");
    let mut tab = Fonts::by_file_type(true);
    screen(&tab, &shared, 100, 30, true);
    let waiting = tab.known(&shared).to_activate();
    assert_eq!(waiting.len(), 1, "{waiting:?}");
    act(&mut tab, &shared, "down.view");
    assert_eq!(tab.sel(), Sel::Activate);
    let made = act(&mut tab, &shared, "enter.view.fonts");
    apply(&mut shared, made);
    assert_eq!(
        shared.message.as_ref().map(|m| m.line.clone()),
        Some(format!("{} {}", words::activated(1), words::UNDO))
    );
    settled(&tab, &shared, "cullet-mono");
}
