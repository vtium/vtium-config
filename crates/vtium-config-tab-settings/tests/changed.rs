//! The Changed settings entry, below a divider at the end of the list of
//! sections, driven through the tab's `Tab` methods: it lists the keys
//! whose value differs from the configuration as it was loaded, not from
//! vtium's defaults; a row opens the key's value as in its own section; a
//! key set back to its loaded value leaves the list; an empty list says so;
//! the `?` search filters it as it filters a section; and its clicks land
//! where it is drawn. The tests use the screen map's machine with settings
//! changed and not saved, the large machine with the same changes, and a
//! fresh machine with none.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Settings bullet: Changed
//!   settings below the sections, each changed key with its section, the
//!   value it had when the configuration was loaded and its value now.

mod common;

use common::{
    CHANGES, Machine, act, click, fresh, large_changed, open_search, opening, padnoir_changed,
    repeat, rows_of, screen, screen_searching, search_key, search_type,
};
use vtium_config_core::document::Done;
use vtium_config_core::fixture;
use vtium_config_core::ui::{Change, Command, Shared};
use vtium_config_tab_settings::{Settings, sections, words};
use vtium_config_widgets::keys::{self as widget_keys, Code};
use vtium_config_widgets::search::Search;
use vtium_config_widgets::tab::{Searchable, Tab};

/// The machines with settings changed and not saved.
const CHANGED: [Machine; 2] = [("map", padnoir_changed), ("large", large_changed)];

/// The names of the keys numbered `at`.
fn names(tab: &Settings, at: &[usize]) -> Vec<&'static str> {
    at.iter()
        .map(|&a| tab.table().entries[a].key.name)
        .collect()
}

/// The highlighted key's name.
fn lit(tab: &Settings) -> Option<&'static str> {
    tab.key().map(|k| k.name)
}

/// Makes the commands' changes on `shared`, as the shell's one change
/// function does.
fn apply(shared: &mut Shared, commands: Vec<Command>) -> Vec<Result<Done, String>> {
    commands
        .into_iter()
        .filter_map(|c| match c {
            Command::Change(Change::Document(change)) => Some(shared.change(change)),
            _ => None,
        })
        .collect()
}

/// Goes to Changed settings on the list of sections, drawing first so the
/// moves act on a drawn screen.
fn go_to_changed(tab: &mut Settings, shared: &Shared) {
    screen(tab, shared, 100, 30, true);
    act(tab, shared, "end.view");
    assert_eq!(tab.section(), tab.table().changed_section());
    screen(tab, shared, 100, 30, true);
}

fn plain(code: Code) -> widget_keys::Key {
    widget_keys::Key::plain(code)
}

#[test]
fn the_changed_settings_are_the_keys_that_differ_from_the_configuration_as_loaded() {
    let want: Vec<&str> = CHANGES.iter().map(|(name, _)| *name).collect();
    for (machine, build) in CHANGED {
        let shared = build();
        let tab = Settings::new(true);
        let changed = sections::changed(tab.table(), shared.document());
        assert_eq!(names(&tab, &changed), want, "{machine}");
    }
    // no setting differs: padnoir's one change not saved is a look's size,
    // which the Looks tab shows, and the large machine's top-level keys
    // that are not at their defaults are as loaded
    for (machine, shared) in [
        ("fresh", fresh()),
        ("map", fixture::padnoir::shared()),
        ("large", fixture::large::shared()),
    ] {
        let tab = Settings::new(true);
        assert!(shared.document().changed() || machine == "fresh");
        // the loaded file sets keys of its own, which are as loaded
        let set = tab
            .table()
            .entries
            .iter()
            .filter(|e| !sections::value(e.key, shared.document()).default)
            .count();
        assert!(set > 0 || machine == "fresh", "{machine} sets no key");
        assert_eq!(
            sections::changed(tab.table(), shared.document()),
            Vec::<usize>::new(),
            "{machine}"
        );
    }
}

#[test]
fn a_key_given_the_value_it_had_when_loaded_is_not_changed() {
    // blink is on by default, and padnoir's loaded file leaves it out:
    // `blink = on` keeps the value it had, so the text stays as it was
    // loaded, `off` changes it, and `on` again takes the change back
    let mut shared = fixture::padnoir::shared();
    let text = shared.document().text().to_owned();
    let count = shared.document().count();
    let key = vtium_settings::keys::find("blink").expect("blink");
    let tab = Settings::new(true);
    for (v, done, want) in [
        ("on", Done::Same, &[][..]),
        ("off", Done::Made, &["blink"][..]),
        ("on", Done::Made, &[][..]),
    ] {
        let made = vec![vtium_config_tab_settings::value::set(
            key,
            Some(v.to_owned()),
        )];
        assert_eq!(apply(&mut shared, made), [Ok(done)], "blink = {v}");
        let changed = sections::changed(tab.table(), shared.document());
        assert_eq!(names(&tab, &changed), want, "blink = {v}");
    }
    assert_eq!(shared.document().text(), text);
    // the count not saved counts Undo steps: off, then on again
    assert_eq!(shared.document().count(), count + 2);
}

#[test]
fn a_key_set_back_to_unset_leaves_the_text_as_it_was_loaded() {
    // padnoir's loaded file leaves glyph-source out, so it is unset: a
    // value, then unset again, leaves no commented line behind, and
    // Changed settings lists nothing again
    let mut shared = fixture::padnoir::shared();
    let text = shared.document().text().to_owned();
    let count = shared.document().count();
    let key = vtium_settings::keys::find("glyph-source").expect("glyph-source");
    let tab = Settings::new(true);
    let set = |value: Option<&str>| {
        vec![vtium_config_tab_settings::value::set(
            key,
            value.map(str::to_owned),
        )]
    };
    assert_eq!(apply(&mut shared, set(Some("auto"))), [Ok(Done::Made)]);
    assert_eq!(shared.document().count(), count + 1);
    assert_eq!(apply(&mut shared, set(None)), [Ok(Done::Made)]);
    let changed = sections::changed(tab.table(), shared.document());
    assert_eq!(names(&tab, &changed), Vec::<&str>::new());
    assert_eq!(shared.document().text(), text, "no #glyph-source line");
    // the count not saved counts Undo steps: the value, then unset
    assert_eq!(shared.document().count(), count + 2);
}

#[test]
fn changed_settings_sits_below_a_divider_after_the_last_section() {
    for (machine, build) in CHANGED {
        for (w, h) in common::SIZES {
            let shared = build();
            let mut tab = Settings::new(true);
            screen(&tab, &shared, w, h, true);
            act(&mut tab, &shared, "end.view");
            assert_eq!(tab.section(), tab.table().changed_section(), "{machine}");
            assert_eq!(tab.node(), "settings");
            let buf = screen(&tab, &shared, w, h, true);
            let places = tab.places(&shared);
            let (changed, n) = *places.sections.last().expect("the sections show");
            assert_eq!(n, tab.table().changed_section());
            let (last, _) = places.sections[places.sections.len() - 2];
            assert_eq!(
                changed.y,
                last.y + 2,
                "{machine} {w}×{h}: a divider between"
            );
            let rows = rows_of(&buf);
            let divider = &rows[usize::from(last.y) + 1];
            assert!(divider.contains("────"), "{divider:?}");
            let row = &rows[usize::from(changed.y)];
            assert!(
                row.contains(words::CHANGED_SETTINGS) && row.contains('4'),
                "{row:?}"
            );
            // Up goes back over the divider to the last section
            act(&mut tab, &shared, "up.view");
            assert_eq!(tab.section(), tab.table().sections.len() - 1);
        }
    }
}

#[test]
fn a_changed_row_opens_the_key_s_value_as_in_its_own_section() {
    for (machine, build) in CHANGED {
        let mut shared = build();
        let mut tab = Settings::new(true);
        go_to_changed(&mut tab, &shared);
        act(&mut tab, &shared, "enter.view.settings");
        assert_eq!(tab.node(), "settings.section");
        assert_eq!(tab.section(), tab.table().changed_section());
        assert_eq!(lit(&tab), Some("glyph-source"), "{machine}");
        // Down and End move among the changed keys only
        act(&mut tab, &shared, "down.layer.settings-section");
        assert_eq!(lit(&tab), Some("blink"));
        act(&mut tab, &shared, "end.layer.settings-section");
        assert_eq!(lit(&tab), Some("hwaccel"));
        act(&mut tab, &shared, "up.layer.settings-section");
        assert_eq!(lit(&tab), Some("key-zoom-in"));
        // a key binding's value is typed, as in Key bindings
        act(&mut tab, &shared, "enter.layer.settings-section");
        assert_eq!(tab.node(), "settings.section.typing");
        act(&mut tab, &shared, "esc.typing");
        act(&mut tab, &shared, "home.layer.settings-section");
        // a choice's values open in the list box, on the value it has now
        act(&mut tab, &shared, "enter.layer.settings-section");
        assert_eq!(tab.node(), "settings.section.list");
        screen(&tab, &shared, 100, 30, true);
        // unset is the first choice, the value glyph-source had when loaded
        repeat(&mut tab, &shared, "home.layer.list", 1);
        let made = act(&mut tab, &shared, "enter.layer.list");
        assert_eq!(apply(&mut shared, made), [Ok(Done::Made)]);
        // set back as loaded, glyph-source leaves the list, and the
        // highlight moves to the next changed key
        let buf = screen(&tab, &shared, 100, 30, true);
        assert_eq!(tab.node(), "settings.section");
        assert_eq!(lit(&tab), Some("blink"), "{machine}");
        let text = rows_of(&buf).join("\n");
        assert!(!text.contains("glyph-source  "), "{text}");
        assert_eq!(
            names(&tab, &sections::changed(tab.table(), shared.document())),
            ["blink", "key-zoom-in", "hwaccel"]
        );
        // Esc goes back to the list of sections, on Changed settings
        act(&mut tab, &shared, "esc.layer.settings-section");
        assert_eq!(tab.node(), "settings");
        assert_eq!(tab.section(), tab.table().changed_section());
    }
}

#[test]
fn the_last_changed_key_set_back_leaves_the_empty_list_and_its_sentence() {
    let mut shared = fixture::padnoir::shared();
    let key = vtium_settings::keys::find("hwaccel").expect("hwaccel");
    apply(
        &mut shared,
        vec![vtium_config_tab_settings::value::set(
            key,
            Some("on".to_owned()),
        )],
    );
    let mut tab = Settings::new(true);
    go_to_changed(&mut tab, &shared);
    act(&mut tab, &shared, "enter.view.settings");
    assert_eq!(lit(&tab), Some("hwaccel"));
    act(&mut tab, &shared, "enter.layer.settings-section");
    screen(&tab, &shared, 80, 25, true);
    // off, hwaccel's default and so the value it had when loaded
    repeat(&mut tab, &shared, "end.layer.list", 1);
    let made = act(&mut tab, &shared, "enter.layer.list");
    assert_eq!(apply(&mut shared, made), [Ok(Done::Made)]);
    let text = rows_of(&screen(&tab, &shared, 80, 25, true)).join(" ");
    assert!(text.contains(&opening(words::NO_CHANGE)), "{text}");
    assert_eq!(tab.key(), None);
    // the next key acts on the list of sections, as nothing is left to
    // highlight
    act(&mut tab, &shared, "up.layer.settings-section");
    assert_eq!(tab.node(), "settings");
}

#[test]
fn an_empty_list_says_no_setting_has_changed_and_enter_stays_on_the_sections() {
    for (machine, shared) in [("fresh", fresh()), ("map", fixture::padnoir::shared())] {
        for (w, h) in common::SIZES {
            let mut tab = Settings::new(true);
            screen(&tab, &shared, w, h, true);
            act(&mut tab, &shared, "end.view");
            // the right pane's text, after the rule, its lines joined
            let text = rows_of(&screen(&tab, &shared, w, h, true))
                .iter()
                .skip(2)
                .filter_map(|r| r.split_once('│').map(|(_, right)| right.trim()))
                .filter(|r| !r.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            assert!(text.contains(words::NO_CHANGE), "{machine} {w}×{h}: {text}");
            assert!(act(&mut tab, &shared, "enter.view.settings").is_empty());
            assert_eq!(tab.node(), "settings", "{machine}");
            assert_eq!(Searchable::highlighted(&tab), None);
        }
    }
}

#[test]
fn the_search_on_changed_settings_filters_the_changed_keys_and_stays_there() {
    for (machine, build) in CHANGED {
        let shared = build();
        let mut tab = Settings::new(true);
        go_to_changed(&mut tab, &shared);
        let changed_at = tab.table().changed_section();
        // opened on Changed settings, the search starts on its first key
        let mut search = Some(open_search(&tab));
        assert_eq!(
            search.as_ref().and_then(Search::highlighted),
            sections::changed(tab.table(), shared.document())
                .first()
                .copied()
        );
        // `*glyph` matches seven keys of Fonts and text, and one changed
        search_type(&mut tab, &shared, &mut search, "*glyph");
        assert_eq!(tab.section(), changed_at, "{machine}");
        assert_eq!(lit(&tab), Some("glyph-source"));
        let buf = screen_searching(&tab, &shared, search.as_ref(), 100, 30, true);
        let text = rows_of(&buf).join("\n");
        assert!(text.contains(&words::matching_count(1, 4)), "{text}");
        assert!(!text.contains("glyph-source-box"), "{text}");
        // a pattern that every changed key matches: Up and Down in the row
        // move through the changed keys and stay on Changed settings
        for _ in 0.."*glyph".len() {
            search_key(&mut tab, &shared, &mut search, &plain(Code::Backspace));
        }
        search_type(&mut tab, &shared, &mut search, "*o");
        assert_eq!(lit(&tab), Some("glyph-source"));
        let mut seen = Vec::new();
        for _ in 0..300 {
            search_key(&mut tab, &shared, &mut search, &plain(Code::Down));
            assert_eq!(tab.section(), changed_at, "{machine}");
            seen.extend(lit(&tab).filter(|n| seen.last() != Some(n)));
        }
        assert_eq!(seen, ["blink", "key-zoom-in", "hwaccel"], "{machine}");
        for _ in 0..300 {
            search_key(&mut tab, &shared, &mut search, &plain(Code::Up));
            assert_eq!(tab.section(), changed_at);
        }
        assert_eq!(lit(&tab), Some("glyph-source"), "{machine}");
        // Enter keeps the filter, and the keys move among its changed matches
        search_key(&mut tab, &shared, &mut search, &plain(Code::Enter));
        act(&mut tab, &shared, "down.layer.settings-section");
        assert_eq!(lit(&tab), Some("blink"));
        act(&mut tab, &shared, "end.layer.settings-section");
        assert_eq!(lit(&tab), Some("hwaccel"));
        assert_eq!(tab.section(), changed_at);
        // a pattern that no changed key matches goes to its first match's
        // section, as the search does from any section
        search_key(&mut tab, &shared, &mut search, &widget_keys::Key::char('?'));
        search_key(&mut tab, &shared, &mut search, &plain(Code::Backspace));
        search_key(&mut tab, &shared, &mut search, &plain(Code::Backspace));
        search_type(&mut tab, &shared, &mut search, "^font-n");
        assert_eq!(lit(&tab), Some("font-name"));
        assert_eq!(tab.section(), 0);
        let places = tab.places(&shared);
        assert!(places.sections.iter().all(|&(_, s)| s != changed_at));
    }
}

#[test]
fn clicks_on_changed_settings_and_its_rows_land_where_they_are_drawn() {
    for (machine, build) in CHANGED {
        let shared = build();
        let mut tab = Settings::new(true);
        screen(&tab, &shared, 80, 25, true);
        let (row, n) = *tab.places(&shared).sections.last().expect("sections");
        assert_eq!(n, tab.table().changed_section());
        assert!(click(&mut tab, &shared, "click-row.view", row.x + 2, row.y).is_empty());
        assert_eq!((tab.section(), tab.node()), (n, "settings"), "{machine}");
        click(&mut tab, &shared, "click-row.view", row.x + 2, row.y);
        assert_eq!(tab.node(), "settings.section");
        screen(&tab, &shared, 80, 25, true);
        let places = tab.places(&shared);
        assert_eq!(
            names(&tab, &places.keys.iter().map(|k| k.1).collect::<Vec<_>>()),
            ["glyph-source", "blink", "key-zoom-in", "hwaccel"]
        );
        let (row, _) = places.keys[3];
        click(&mut tab, &shared, "click-row.view", row.x + 1, row.y);
        assert_eq!(lit(&tab), Some("hwaccel"));
        click(&mut tab, &shared, "click-row.view", row.x + 1, row.y);
        assert_eq!(tab.node(), "settings.section.list");
    }
}

#[test]
fn f1_on_changed_settings_and_on_its_keys() {
    let shared = padnoir_changed();
    let mut tab = Settings::new(true);
    go_to_changed(&mut tab, &shared);
    screen(&tab, &shared, 80, 25, true);
    let about = tab
        .full_text(&shared)
        .expect("the foot cuts the entry's line at 80 columns");
    assert!(
        about.starts_with(&words::place(&[words::CHANGED_SETTINGS])),
        "{about}"
    );
    act(&mut tab, &shared, "enter.view.settings");
    let help = tab.full_text(&shared).expect("a key's whole help");
    assert!(
        help.starts_with(&words::place(&["Fonts and text", "glyph-source"])),
        "{help}"
    );
    assert!(help.contains("auto, changed"), "{help}");
}

#[test]
fn find_s_enter_on_a_changed_key_highlights_it_in_its_own_section() {
    let shared = padnoir_changed();
    let mut tab = Settings::new(true);
    go_to_changed(&mut tab, &shared);
    let at = sections::changed(tab.table(), shared.document())[3];
    tab.update(
        &shared,
        vtium_config_core::ui::Action::item("enter.typing.find", at),
    );
    assert_eq!(lit(&tab), Some("hwaccel"));
    assert_eq!(tab.section(), tab.table().entries[at].section);
}
