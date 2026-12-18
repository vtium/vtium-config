//! Ctrl+F is vtium-config's one search key, and `?` does what it does.
//! Each test runs the TUI the binary runs, the six tabs in
//! vtium-config-tui's App, over the screen map's machine, and presses the
//! keys the maintainer pressed on the test laptop on 2026-12-02: a font
//! installed and activated, then the Looks tab's New font set, and Ctrl+F
//! on the text font's list box to find it.
//!
//! Where a list box is open, Ctrl+F and `?` open its search over its
//! choices, the legend at the row's right, and Enter puts the highlighted
//! font into the role. Where a tab's list is in front, the search row
//! opens over the list, and Ctrl+F in the row opens Find with what was
//! typed. Where nothing in front offers the search, as on the Flow page
//! or the form's rows, Ctrl+F opens Find, with the same legend. A filter
//! kept over the Looks list waits while the form is open, so `?` on a
//! role's list box searches the list box, not the Looks list under the
//! form. A font file that appears and is activated while the TUI runs is
//! offered in the text font's list once the font helper describes it,
//! and marked as waiting for its description until then.
//!
//! References:
//! - ADR-1403 D11, its note of 2026-12-02: one search on Ctrl+F, targeted where a list is in front, `?` as its second key, and Find where nothing in front offers the search.
//! - ADR-1403 D11, "The list box": the search over a role's choices.

use std::path::{Path, PathBuf};

use ratatui_core::backend::TestBackend;
use ratatui_core::terminal::Terminal;
use vtium_config_core::batch::{Folders, Start, View};
use vtium_config_core::discover::{self, Described, Folder, Place};
use vtium_config_core::fixture;
use vtium_config_core::found::fonts::{FontFile, Fonts};
use vtium_config_core::found::{Found, Kind, Origin, Places, Resource, effects, pointers};
use vtium_config_core::ui::Shared;
use vtium_config_core::ui::shared::FontReads;
use vtium_config_tab_looks::forms::words as form_words;
use vtium_config_tui::app::{App, Event, Size};
use vtium_config_tui::live::helper::Helped;
use vtium_config_widgets::keys::{Code, Key};
use vtium_config_widgets::search::words::SYNTAX;
use vtium_font_helper::describe::{Description, Face, Format};

/// The family the maintainer looked for.
const FAMILY: &str = "Atascii";

/// The sizes each test runs at: the one vtium-config is designed for, and
/// its minimum.
const SIZES: [(u16, u16); 2] = [(100, 30), (80, 25)];

/// What the font helper says of an outline monospace font of `family`.
fn described(family: &str) -> Described {
    Described::Font(Description {
        format: Format::OpenType,
        faces: vec![Face {
            family: family.to_owned(),
            style: "Regular".to_owned(),
            version: Some("1.0".to_owned()),
            outline: true,
            monospaced: true,
            scripts: vec!["Latin"],
            groups: Vec::new(),
            strikes: Vec::new(),
            codepoints: 300,
            coverage: vec![(0x20, 0x7e)],
            coverage_cut: false,
        }],
    })
}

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

/// The screen map's machine with thirty monospace fonts and Atascii found,
/// described and active through the batch file, so the text font's list
/// holds more choices than its box shows.
fn many_fonts() -> Shared {
    let mut shared = fixture::padnoir::shared();
    let mut files = shared.found.fonts.files().to_vec();
    let mut answers: Vec<(PathBuf, Described)> = files
        .iter()
        .filter_map(|f| Some((f.path().to_path_buf(), f.described.clone()?)))
        .collect();
    let mut ours: Vec<(String, String)> = (0..30)
        .map(|n| {
            (
                format!("/usr/share/fonts/many/Mono{n:02}-Regular.otf"),
                format!("Mono {n:02}"),
            )
        })
        .collect();
    ours.push((
        "/usr/share/fonts/many/atascii.otf".to_owned(),
        FAMILY.to_owned(),
    ));
    for (path, family) in &ours {
        files.push(file(path));
        answers.push((PathBuf::from(path), described(family)));
    }
    let mut fonts = Fonts::new(files);
    fonts.describe(answers);
    shared.found.fonts = fonts;
    let base = shared
        .fonts
        .reads()
        .cloned()
        .unwrap_or_else(|| panic!("the fixture's reads"));
    let mut batch = String::new();
    for f in shared.found.fonts.files() {
        let path = f.path();
        if base.view.batch().holds(path) || ours.iter().any(|(p, _)| Path::new(p) == path) {
            batch.push_str(&format!("{}\n", path.display()));
        }
    }
    let start = Start {
        fresh: vtium_settings::batch::Batch::default(),
        folders: Folders {
            package: PathBuf::from("/nonexistent/vtium-one-search/package-lists"),
            admin: PathBuf::from("/nonexistent/vtium-one-search/batch.d"),
        },
        trust: vtium_settings::Trust::running_as(0),
    };
    shared.read_fonts(FontReads {
        view: View::new(Some(batch.as_bytes()), &start),
        ..base
    });
    shared
}

/// The TUI over `shared`, drawn once as the loop draws it before the
/// first key.
struct Bench {
    app: App,
}

impl Bench {
    fn new(shared: Shared, (cols, rows): (u16, u16)) -> Bench {
        let tabs = vtium_config::start::tabs(true, vtium_config::start::Start::Tabs, &shared);
        let size = Size::grid(cols, rows);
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

    /// The screen's row that holds the search row's legend, where one
    /// shows.
    fn search_row(&self) -> Option<String> {
        self.screen()
            .lines()
            .find(|l| l.contains(SYNTAX))
            .map(str::to_owned)
    }

    /// The text font the form holds, as its first row shows it.
    fn text_font(&self) -> String {
        self.screen()
            .lines()
            .find_map(|l| {
                l.trim_start()
                    .strip_prefix(vtium_config_tab_looks::forms::new_frit::Field::Text.label())
                    .map(|v| v.trim().to_owned())
            })
            .unwrap_or_else(|| panic!("no text font row:\n{}", self.screen()))
    }

    /// From the Fonts tab, the Looks tab's form for a new font set, made
    /// from the font set proof, with the text font's list box open.
    fn text_font_list(&mut self) {
        self.keys("3 ?");
        self.typing("proof");
        self.keys("Enter Esc n Enter");
        assert_eq!(self.app.node(), "looks.new-frit.list", "{}", self.screen());
    }
}

#[test]
fn ctrl_f_in_the_text_font_s_list_box_finds_a_font_and_enter_puts_it_in_the_role() {
    for size in SIZES {
        for key in ["Ctrl-F", "?"] {
            let mut bench = Bench::new(many_fonts(), size);
            bench.text_font_list();
            bench.keys(key);
            assert_eq!(
                bench.app.node(),
                "any.search.list",
                "{key} at {size:?}:\n{}",
                bench.screen()
            );
            bench.typing("ata");
            let screen = bench.screen();
            assert!(screen.contains(FAMILY), "{key} at {size:?}:\n{screen}");
            assert!(
                !screen.contains("Mono 00"),
                "the list box keeps only what matches, {key} at {size:?}:\n{screen}"
            );
            bench.keys("Enter");
            assert_eq!(
                bench.app.node(),
                "looks.new-frit",
                "Enter picks and the list box closes, {key} at {size:?}:\n{}",
                bench.screen()
            );
            assert!(
                bench.text_font().starts_with(FAMILY),
                "{key} at {size:?}:\n{}",
                bench.screen()
            );
        }
    }
}

#[test]
fn esc_closes_the_list_box_s_search_and_keeps_the_list_box_open() {
    for size in SIZES {
        let mut bench = Bench::new(many_fonts(), size);
        bench.text_font_list();
        bench.keys("Ctrl-F");
        bench.typing("ata");
        bench.keys("Esc");
        assert_eq!(
            bench.app.node(),
            "looks.new-frit.list",
            "{}",
            bench.screen()
        );
        assert!(bench.search_row().is_none(), "{}", bench.screen());
        // every choice is back, with the highlight on the match
        assert!(bench.screen().contains("Mono 29"), "{}", bench.screen());
        assert!(bench.screen().contains(FAMILY), "{}", bench.screen());
    }
}

#[test]
fn question_mark_in_a_role_s_list_box_keeps_the_search_row_under_a_kept_looks_filter() {
    for size in SIZES {
        let mut bench = Bench::new(many_fonts(), size);
        // a filter kept over the Looks list, as `?` and Enter there leave it
        bench.keys("3 ?");
        bench.typing("proof");
        bench.keys("Enter n Enter");
        assert_eq!(
            bench.app.node(),
            "looks.new-frit.list",
            "{}",
            bench.screen()
        );
        bench.keys("?");
        let row = bench
            .search_row()
            .unwrap_or_else(|| panic!("no search row at {size:?}:\n{}", bench.screen()));
        assert!(
            !row.contains("proof"),
            "the row searches the list box, not the Looks list, at {size:?}:\n{}",
            bench.screen()
        );
        bench.typing("ata");
        let screen = bench.screen();
        assert!(screen.contains(FAMILY), "{size:?}:\n{screen}");
        assert!(!screen.contains("Mono 00"), "{size:?}:\n{screen}");
        assert!(bench.search_row().is_some(), "{size:?}:\n{screen}");
        // the kept filter over the Looks list acts again once the form
        // closes
        bench.keys("Esc Esc Esc");
        assert_eq!(bench.app.node(), "any.filter", "{}", bench.screen());
    }
}

#[test]
fn ctrl_f_opens_find_where_nothing_in_front_offers_the_search_and_the_legend_shows() {
    for size in SIZES {
        // the Flow page offers no search of its own
        let mut bench = Bench::new(many_fonts(), size);
        bench.keys("4 Ctrl-F");
        assert_eq!(bench.app.node(), "any.find", "{}", bench.screen());
        assert!(bench.search_row().is_some(), "{}", bench.screen());
        bench.keys("Esc ?");
        assert_eq!(
            bench.app.node(),
            "any.find",
            "`?` on Flow: {}",
            bench.screen()
        );
        // nor do the form's rows, with no list box open
        let mut bench = Bench::new(many_fonts(), size);
        bench.text_font_list();
        bench.keys("Esc Ctrl-F");
        assert_eq!(bench.app.node(), "any.find", "{}", bench.screen());
        assert!(bench.search_row().is_some(), "{}", bench.screen());
    }
}

#[test]
fn ctrl_f_on_a_tab_s_list_searches_it_and_again_opens_find_with_what_was_typed() {
    for size in SIZES {
        let mut bench = Bench::new(many_fonts(), size);
        bench.keys("1 Ctrl-F");
        assert_eq!(bench.app.node(), "any.search", "{}", bench.screen());
        assert!(bench.search_row().is_some(), "{}", bench.screen());
        bench.typing("atascii");
        bench.keys("Ctrl-F");
        assert_eq!(bench.app.node(), "any.find", "{}", bench.screen());
        let row = bench
            .search_row()
            .unwrap_or_else(|| panic!("no Find row:\n{}", bench.screen()));
        assert!(row.contains("atascii"), "Find carries the entry: {row}");
        // Esc from Find comes back to the search row
        bench.keys("Esc");
        assert_eq!(bench.app.node(), "any.search", "{}", bench.screen());
    }
}

/// A machine's folders under `root`, with an empty fonts' folder and
/// nothing else, so Read fonts again finds what the test puts there.
fn folders(root: &Path) -> Places {
    let fonts = root.join("share/fonts");
    std::fs::create_dir_all(&fonts).unwrap_or_else(|e| panic!("the fonts' folder: {e}"));
    let none = |name: &str| root.join(name);
    Places {
        fonts: discover::Folders {
            folders: vec![Folder {
                path: fonts.clone(),
                place: Place::System,
            }],
            packages: fonts,
            local: none("local"),
        },
        effects: effects::Folders {
            presets: none("presets"),
            looks: none("looks"),
            shaders: Vec::new(),
            own_looks: None,
            own_shaders: None,
        },
        palettes: Vec::new(),
        pointers: pointers::Folders {
            svg: none("pointers.svg"),
            icons: Vec::new(),
        },
        batch: vtium_settings::batch::Places {
            file: none("batch.conf"),
            vconsole_conf: none("vconsole.conf"),
            cmdline: none("cmdline"),
            fonts: none("vtium-fonts"),
            palettes: none("palettes"),
            shaders: none("shaders"),
            pointers: none("pointers.svg"),
            console_font_folders: Vec::new(),
        },
        frits: None,
        euid: rustix::process::geteuid().as_raw(),
    }
}

/// A fresh folder for this test's machine.
fn scratch(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("one-search-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap_or_else(|e| panic!("the machine's folder: {e}"));
    root.canonicalize()
        .unwrap_or_else(|e| panic!("the machine's folder: {e}"))
}

#[test]
fn a_font_activated_in_the_session_is_offered_in_the_text_role_once_described() {
    let root = scratch("activated");
    let mut shared = fixture::padnoir::shared();
    shared.found = Found::find(folders(&root));
    let mut bench = Bench::new(shared, (100, 30));
    // the package installs the font while the TUI runs, and Read fonts
    // again finds it
    let font = root.join("share/fonts/atascii.otf");
    std::fs::write(&font, "atascii").unwrap_or_else(|e| panic!("the font file: {e}"));
    // among the file types, which list a font the font helper has not
    // described yet
    bench.keys("1 End Enter F5 Ctrl-F");
    bench.typing("atascii");
    bench.keys("Enter Space Esc");
    // before the font helper describes it, the list names it as waiting
    bench.text_font_list();
    let screen = bench.screen();
    assert!(screen.contains("atascii.otf"), "{screen}");
    assert!(screen.contains(form_words::WAITING), "{screen}");
    bench.keys("Esc Esc");
    let _ = bench.app.event(Event::Helped(Helped::Described(vec![(
        font.clone(),
        described(FAMILY),
    )])));
    // once described, it is offered under its family's name
    bench.keys("n Enter");
    assert_eq!(
        bench.app.node(),
        "looks.new-frit.list",
        "{}",
        bench.screen()
    );
    let screen = bench.screen();
    assert!(screen.contains(FAMILY), "{screen}");
    assert!(!screen.contains(form_words::WAITING), "{screen}");
    bench.keys("Ctrl-F");
    bench.typing("ata");
    bench.keys("Enter");
    assert!(bench.text_font().starts_with(FAMILY), "{}", bench.screen());
    let _ = std::fs::remove_dir_all(&root);
}
