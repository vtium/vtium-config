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

use std::path::{Path, PathBuf};

use ratatui_core::backend::TestBackend;
use ratatui_core::terminal::Terminal;
use vtium_config_core::batch::{Folders, Start, View};
use vtium_config_core::discover::{Described, Place};
use vtium_config_core::fixture;
use vtium_config_core::found::fonts::{FontFile, Fonts};
use vtium_config_core::found::{Kind, Origin, Resource};
use vtium_config_core::ui::Shared;
use vtium_config_core::ui::shared::FontReads;
use vtium_config_tui::app::{App, Event, Size};
use vtium_config_widgets::keys::{Code, Key};
use vtium_font_helper::describe::{Description, Face, Format};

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

/// A trusted font file the scan found at `path` in the system's folders.
fn file(path: &str) -> FontFile {
    FontFile {
        resource: Resource {
            path: PathBuf::from(path),
            kind: Kind::Font,
            trust: Ok(()),
            own: false,
            hidden: false,
            origin: Origin::BatchFile,
        },
        place: Place::System,
        duplicate: None,
        described: None,
        asked: false,
    }
}

/// What the font helper says of the family's file in `style`: an outline
/// font that is not monospaced.
fn described(style: &str) -> Described {
    Described::Font(Description {
        format: Format::OpenType,
        faces: vec![Face {
            family: FAMILY.to_owned(),
            style: style.to_owned(),
            version: Some("1.0".to_owned()),
            outline: true,
            monospaced: false,
            scripts: vec!["Latin"],
            groups: Vec::new(),
            strikes: Vec::new(),
            codepoints: 300,
            coverage: vec![(0x20, 0x7e)],
            coverage_cut: false,
        }],
    })
}

/// The screen map's machine with the Nimbus Roman family found, described
/// and active through the batch file.
fn machine() -> Shared {
    let mut shared = fixture::padnoir::shared();
    let mut files = shared.found.fonts.files().to_vec();
    let mut answers: Vec<(PathBuf, Described)> = files
        .iter()
        .filter_map(|f| Some((f.path().to_path_buf(), f.described.clone()?)))
        .collect();
    for (style, path) in STYLES {
        files.push(file(path));
        answers.push((PathBuf::from(path), described(style)));
    }
    let mut fonts = Fonts::new(files);
    fonts.describe(answers);
    shared.found.fonts = fonts;
    let base = shared
        .fonts
        .reads()
        .cloned()
        .unwrap_or_else(|| panic!("the fixture's reads"));
    shared.read_fonts(reads(&base, &shared.found.fonts));
    shared
}

/// What the loop reads of the machine whose fonts are `fonts`: the batch
/// file holding every font the fixture's batch holds, and the family.
fn reads(base: &FontReads, fonts: &Fonts) -> FontReads {
    let mut batch = String::new();
    for f in fonts.files() {
        let path = f.path();
        if base.view.batch().holds(path) || STYLES.iter().any(|(_, p)| Path::new(p) == path) {
            batch.push_str(&format!("{}\n", path.display()));
        }
    }
    let start = Start {
        fresh: vtium_settings::batch::Batch::default(),
        folders: Folders {
            package: PathBuf::from("/nonexistent/vtium-fixture/package-lists"),
            admin: PathBuf::from("/nonexistent/vtium-fixture/batch.d"),
        },
        trust: vtium_settings::Trust::running_as(0),
    };
    FontReads {
        view: View::new(Some(batch.as_bytes()), &start),
        ..base.clone()
    }
}

#[test]
fn a_draft_names_the_family_only_after_the_helper_identifies_its_faces() {
    use vtium_config_core::document::{Change, Edit};
    let mut shared = fixture::padnoir::shared();
    let draft = "version = 1\nfont-name = NimbusRoman\n";
    shared
        .change(Change::new("hand-written draft", Edit::Text(draft.into())))
        .expect("opened");
    let base = shared.fonts.reads().cloned().expect("fixture reads");
    shared.found.fonts = Fonts::new(STYLES.iter().map(|(_, path)| file(path)).collect());
    shared.read_fonts(reads(&base, &shared.found.fonts));
    assert_eq!(shared.document().text(), draft);
    shared.found.fonts.describe(
        STYLES
            .iter()
            .map(|(style, path)| (PathBuf::from(path), described(style)))
            .collect(),
    );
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

/// The TUI over `shared` at 100 by 30, drawn once as the loop draws it
/// before the first key.
struct Bench {
    app: App,
}

impl Bench {
    fn new(shared: Shared) -> Bench {
        let tabs = vtium_config::start::tabs(true, vtium_config::start::Start::Tabs, &shared);
        let size = Size::grid(100, 30);
        let mut bench = Bench {
            app: App::new(tabs, shared, size, true),
        };
        bench.app.go_to_tab(0);
        let _ = bench.app.event(Event::Resize(size));
        let _ = bench.screen();
        bench
    }

    /// Presses each key of `script`, the key table's names apart by
    /// spaces, and draws after each.
    fn keys(&mut self, script: &str) {
        for name in script.split_whitespace() {
            let key = Key::named(name).unwrap_or_else(|| panic!("no key is named {name}"));
            let _ = self.app.event(Event::Key(key));
            let _ = self.screen();
        }
    }

    /// Types `text` into what has the cursor, one key a character.
    fn typing(&mut self, text: &str) {
        for c in text.chars() {
            let _ = self.app.event(Event::Key(Key::plain(Code::Char(c))));
            let _ = self.screen();
        }
    }

    /// The screen as ratatui's TestBackend draws it, a line a row.
    fn screen(&self) -> String {
        let size = self.app.size();
        let mut terminal = Terminal::new(TestBackend::new(size.cols, size.rows))
            .unwrap_or_else(|e| panic!("a test terminal: {e}"));
        terminal
            .draw(|f| vtium_config_tui::view::draw(&self.app, f))
            .unwrap_or_else(|e| panic!("a frame: {e}"));
        let buf = terminal.backend().buffer();
        let a = buf.area;
        (a.y..a.bottom())
            .map(|y| {
                let row: String = (a.x..a.right())
                    .map(|x| buf.cell((x, y)).map_or(" ", |c| c.symbol()))
                    .collect();
                format!("{}\n", row.trim_end())
            })
            .collect()
    }

    fn shared(&self) -> &Shared {
        self.app.shared()
    }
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
    let mut bench = Bench::new(machine());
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
    let steps = bench.shared().documents.history().steps().len();
    bench.keys("End Enter");
    assert_eq!(bench.app.node(), "looks", "{}", bench.screen());
    assert_eq!(bench.shared().documents.history().steps().len(), steps + 1);
    let text = bench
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
    let look = vtium_settings::sections(bench.shared().document().text().as_bytes())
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
    let users = bench.shared().fonts.table().users(&regular).to_vec();
    assert!(
        users
            .iter()
            .any(|u| u.font_set == SET && u.look.as_deref() == Some("big")),
        "{users:?}"
    );
}

#[test]
fn a_ships_with_vtium_set_is_copied_before_the_font_goes_in() {
    let mut shared = fixture::fresh::shared();
    let mut files = shared.found.fonts.files().to_vec();
    let mut answers: Vec<(PathBuf, Described)> = files
        .iter()
        .filter_map(|f| Some((f.path().to_path_buf(), f.described.clone()?)))
        .collect();
    for (style, path) in STYLES {
        files.push(file(path));
        answers.push((PathBuf::from(path), described(style)));
    }
    let mut fonts = Fonts::new(files);
    fonts.describe(answers);
    shared.found.fonts = fonts;
    let base = shared.fonts.reads().cloned().expect("the fixture's reads");
    shared.read_fonts(reads(&base, &shared.found.fonts));
    let mut bench = Bench::new(shared);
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
    let sets = &bench.shared().document().content().font_sets;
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
