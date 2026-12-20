//! The path the maintainer took on the test laptop on 2026-11-29: Nimbus
//! Roman, a proportional serif font, activated, then put into a font set
//! and into a look. Each test runs the TUI the binary runs, the six tabs
//! in vtium-config-tui's App, over the screen map's machine with the
//! Nimbus Roman family active in the system fonts folder.
//!
//! In the Fonts tab, `[a]` on the font asks which font set and which
//! role, New font set and the text font are chosen, and the Looks tab's
//! form opens at the text font with Nimbus Roman in it, saying that its
//! text looks uneven. The form's last row adds the set, the look's list
//! of font sets offers it, and once the look names it, the shared font
//! state lists Nimbus Roman as used by the look through that set.
//!
//! References:
//! - ADR-1403 D11, its note of 2026-11-29: Add to a font set, and the form it opens.
//! - ADR-1205 D6, its note of 2026-11-29: a proportional face may fill the text role.
//! - ADR-1206 D2, its note of 2026-11-28: the font states are one shared state that every tab reads.

#[path = "common/active_fonts.rs"]
mod active_fonts;
#[path = "common/bench.rs"]
mod bench;

use bench::Bench;
use std::path::{Path, PathBuf};

use vtium_config_core::fixture;
use vtium_config_core::found::fonts::Fonts;
use vtium_config_core::ui::Shared;

/// The family, as its font names it.
const FAMILY: &str = "Nimbus Roman";

/// The family's files, each with its style.
const STYLES: [(&str, &str); 2] = [
    (
        "Regular",
        "/usr/share/fonts/urw-base35/NimbusRoman-Regular.otf",
    ),
    ("Bold", "/usr/share/fonts/urw-base35/NimbusRoman-Bold.otf"),
];

/// The font set the form makes, under the default name it gives a new
/// set from the moment it opens.
const SET: &str = "new-font-set";

const ROOT: &str = "/nonexistent/vtium-fixture";

fn family() -> Vec<(PathBuf, vtium_config_core::discover::Described)> {
    STYLES
        .into_iter()
        .map(|(style, path)| {
            (
                PathBuf::from(path),
                active_fonts::described(FAMILY, style, false),
            )
        })
        .collect()
}

fn machine(shared: Shared) -> Bench {
    Bench::new(
        active_fonts::add(shared, Path::new(ROOT), family()),
        (100, 30),
    )
}

#[test]
fn a_draft_names_the_family_only_after_the_helper_identifies_its_faces() {
    use vtium_config_core::document::{Change, Edit};
    let mut shared = fixture::padnoir::shared();
    let draft = "version = 1\nfont-name = NimbusRoman\n";
    shared
        .change(Change::new("hand-written draft", Edit::Text(draft.into())))
        .expect("opened");
    let paths = STYLES.map(|(_, path)| PathBuf::from(path));
    shared.found.fonts = Fonts::new(paths.iter().map(|p| active_fonts::file(p)).collect());
    active_fonts::activate(&mut shared, Path::new(ROOT), &paths);
    assert_eq!(shared.document().text(), draft);
    shared.found.fonts.describe(family());
    shared.refresh_fonts();
    assert!(
        shared
            .document()
            .content()
            .font_sets
            .kept
            .contains_key("nimbus-roman")
    );
}

/// The first words of the sentence vtium-config says of a proportional
/// font, which a narrow pane wraps after them.
fn proportional_shown(screen: &str) -> bool {
    let first: String = vtium_config_core::words::PROPORTIONAL
        .split_whitespace()
        .take(3)
        .collect::<Vec<_>>()
        .join(" ");
    screen.contains(&first)
}

#[test]
fn nimbus_roman_goes_from_the_fonts_tab_into_a_new_font_set_and_a_look() {
    let mut bench = machine(fixture::padnoir::shared());
    let regular = PathBuf::from(STYLES[0].1);
    // the Fonts tab, among the file types, filtered to the family,
    // highlights its Regular style
    bench.keys("1 End Up Enter ?");
    bench.typing("NimbusRoman-Regular");
    bench.keys("Enter Esc");
    let screen = bench.screen();
    assert!(
        proportional_shown(&screen),
        "the facts say it is proportional:\n{screen}"
    );
    // [a] asks which font set, then which role
    bench.keys("a");
    assert_eq!(bench.app.node(), "fonts.add-to-set", "{}", bench.screen());
    let screen = bench.screen();
    assert!(
        screen.contains(vtium_config_tab_fonts::words::NEW_FONT_SET),
        "{screen}"
    );
    bench.keys("Enter");
    let screen = bench.screen();
    assert!(
        screen.contains(vtium_config_tab_fonts::words::role_name(
            vtium_config_core::fontset::SetRole::Text
        )),
        "{screen}"
    );
    assert!(
        proportional_shown(&screen),
        "the question says it too:\n{screen}"
    );
    bench.keys("Enter");
    // the Looks tab's form, at the text font, with Nimbus Roman in it
    assert_eq!(bench.app.node(), "looks.new-frit", "{}", bench.screen());
    let screen = bench.screen();
    assert!(screen.contains("Nimbus Roman"), "{screen}");
    assert!(
        proportional_shown(&screen),
        "the form says it too:\n{screen}"
    );
    // the last row adds the set, as one change
    let steps = bench.app.shared().documents.history().steps().len();
    bench.keys("End Enter");
    assert_eq!(bench.app.node(), "looks", "{}", bench.screen());
    assert_eq!(
        bench.app.shared().documents.history().steps().len(),
        steps + 1
    );
    let text = bench
        .app
        .shared()
        .document()
        .content()
        .font_sets
        .kept
        .get(SET)
        .cloned()
        .unwrap_or_else(|| panic!("no font set {SET}: {}", bench.screen()));
    assert!(text.contains("source="), "{text}");
    // The first look is big. Font set follows Name on its card.
    bench.keys("Home Enter Down Enter");
    assert_eq!(bench.app.node(), "looks.look.list", "{}", bench.screen());
    assert!(bench.screen().contains(SET), "{}", bench.screen());
    // the list opens on the set the look names, proof, just below the new
    // set in the order of their names
    bench.keys("Up Enter");
    let look = vtium_settings::sections(bench.app.shared().document().text().as_bytes())
        .and_then(|r| r.parsed.config.looks.into_iter().find(|l| l.name == "big"))
        .and_then(|l| {
            l.settings
                .iter()
                .rev()
                .find(|s| s.key.name == "font-name")
                .map(|s| s.value.clone())
        });
    assert_eq!(look.as_deref(), Some(SET), "{}", bench.screen());
    // the shared font state lists the font as the set's, in the look
    let users = bench.app.shared().fonts.table().users(&regular).to_vec();
    assert!(
        users
            .iter()
            .any(|u| u.font_set == SET && u.look.as_deref() == Some("big")),
        "{users:?}"
    );
}

#[test]
fn a_ships_with_vtium_set_is_copied_before_the_font_goes_in() {
    let mut bench = machine(fixture::fresh::shared());
    bench.keys("1 Home ?");
    bench.typing("NimbusRoman-Regular");
    bench.keys("Enter Esc a");
    assert_eq!(bench.app.node(), "fonts.add-to-set", "{}", bench.screen());
    // Enter in the list box's search picks the set it found
    bench.keys("?");
    bench.typing("cascadia");
    bench.keys("Enter");
    let text_font =
        vtium_config_tab_fonts::words::role_name(vtium_config_core::fontset::SetRole::Text);
    assert!(bench.screen().contains(text_font), "{}", bench.screen());
    bench.keys("Enter");
    assert_eq!(bench.app.node(), "looks.new-frit", "{}", bench.screen());
    bench.keys("End Enter");
    let sets = &bench.app.shared().document().content().font_sets;
    assert!(
        !sets.kept.contains_key("cascadia-code"),
        "the shipped set stays"
    );
    let copy = sets
        .kept
        .get("cascadia-code-copy")
        .unwrap_or_else(|| panic!("no copy: {}", bench.screen()));
    assert!(copy.contains("layer=noto-emoji"), "{copy}");
    assert!(
        !copy.contains("font:Cascadia Code"),
        "the text font is Nimbus Roman: {copy}"
    );
}
