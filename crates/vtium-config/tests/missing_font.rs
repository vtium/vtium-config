//! A font set that names a font this machine lacks says so where the
//! person acts. Each test runs the TUI the binary runs, the six tabs in
//! vtium-config-tui's App, over the screen map's machine, and presses the
//! keys the maintainer pressed on the test laptop on 2026-12-02: Other…
//! in a new font set's text font, a font name typed that no font has, the
//! set made and given to a look, then `[u]` on the look and Ctrl+S.
//!
//! The check of the configuration is the judge. Its line on the missing
//! font, the one `vtium check-config` writes, is handed to the TUI as the
//! loop hands it, twice, since the check says it once for each source
//! line that names the font. The question before Use and the top of
//! Save's review name the font and the set, and offer Use or Save anyway,
//! Go to the font set, and Cancel; the Problems screen lists the problem
//! once, with its fix; and the Looks tab marks the look and the set.
//!
//! References:
//! - ADR-1403 D11, its note of 2026-12-03: the font set owns its missing font, which reaches [u]se, Save, the Problems screen and the Looks tab's marks.
//! - ADR-1204 D7: check-config names each missing font, and the set draws through its fallbacks.

use ratatui_core::backend::TestBackend;
use ratatui_core::terminal::Terminal;
use vtium_config_core::drafts::{Checked, Verdict};
use vtium_config_core::fixes::{Fix, Kind};
use vtium_config_core::fixture;
use vtium_config_core::ui::Shared;
use vtium_config_tui::app::{App, Event, Size};
use vtium_config_tui::save::Came;
use vtium_config_widgets::keys::{Code, Key};
use vtium_settings::fonts_report::{Named, how_to_install, missing};

/// The font the maintainer typed, which no font on the machine has.
const GONE: &str = "Gone Mono";

/// The font set the form makes, under the default name it gives a new
/// set from the moment it opens.
const SET: &str = "new-font-set";

/// The look the set is given to, the screen map's one look.
const LOOK: &str = "big";

/// The sizes each test runs at: the one vtium-config is designed for, and
/// its minimum.
const SIZES: [(u16, u16); 2] = [(100, 30), (80, 25)];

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

    /// Hands the TUI what `vtium check-config` says of the document as it
    /// stands: the font set needs the font, said once for each of the two
    /// source lines that name it, on the line of vtium.conf that gives
    /// the look the set.
    fn checked(&mut self) {
        let document = self.app.shared().document().clone();
        let line = document
            .text()
            .lines()
            .position(|l| l.trim() == format!("font-name = {SET}"))
            .map_or(0, |i| i.saturating_add(1));
        assert!(line > 0, "the look names the set:\n{}", document.text());
        let shown = fixture::shown(fixture::padnoir::NAME);
        let said = format!(
            "{}:{line}: {} {}",
            shown.display(),
            missing(SET, GONE, Named::ByName),
            how_to_install()
        );
        let checked = Checked {
            verdict: Verdict::MissingFonts,
            problems: vec![said.clone(), said],
            notes: Vec::new(),
        };
        let _ = self.app.event(Event::Checked {
            document,
            found: Ok((checked, shown)),
        });
        let _ = self.screen();
    }
}

/// From the Looks tab: a new font set whose text font and fallback are
/// [`GONE`], typed after Other…, which comes first in each role's list;
/// then the set given to the look [`LOOK`] on its card.
fn made_and_given(bench: &mut Bench) {
    // the highlight on a font set, where `n` makes a new one
    bench.keys("3 Ctrl-F");
    bench.typing("proof");
    bench.keys("Enter Esc n Enter Enter");
    assert_eq!(
        bench.app.node(),
        "looks.new-frit.typing",
        "Enter on Other…, the first choice, types a font:\n{}",
        bench.screen()
    );
    bench.typing(GONE);
    // Enter keeps it and moves to the next row; the fallback is four rows
    // further, and its list opens on what the role holds, Leave empty,
    // with Other… above it
    bench.keys("Enter Down Down Down Down Enter Home Enter");
    bench.typing(GONE);
    // Enter keeps it and moves to the name, and the row after adds the set
    bench.keys("Enter Down Enter");
    assert_eq!(
        bench.app.node(),
        "looks",
        "the last row adds the set:\n{}",
        bench.screen()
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
        .unwrap_or_else(|| panic!("the set {SET} is made:\n{}", bench.screen()));
    assert_eq!(
        text.matches(&format!("source=font:{GONE}")).count(),
        2,
        "{text}"
    );
    // the look's card, More details opened below Effects, the font set's
    // list under the line after it, and the new set picked
    bench.keys("Home Enter Down Down Down Down Down Enter Down Enter Ctrl-F");
    bench.typing(SET);
    bench.keys("Enter Esc");
    assert!(
        bench
            .app
            .shared()
            .document()
            .text()
            .contains(&format!("font-name = {SET}")),
        "the look takes the set:\n{}\n{}",
        bench.app.shared().document().text(),
        bench.screen()
    );
}

#[test]
fn a_typed_font_no_font_has_is_named_at_use_at_save_and_in_problems() {
    for size in SIZES {
        let mut bench = Bench::new(fixture::padnoir::shared(), size);
        made_and_given(&mut bench);
        bench.checked();
        let at = format!("at {size:?}");

        // the Looks tab marks the look and the set
        let screen = bench.screen();
        let fonts = vtium_config_tab_looks::words::fonts_missing(1);
        // the look's name, and its state in a column of its own
        assert!(
            screen.lines().any(|l| {
                let list = l.split('│').next().unwrap_or_default().trim();
                list.starts_with(&format!("{LOOK}  ")) && list.ends_with(&fonts)
            }),
            "{at}:\n{screen}"
        );

        // [u] on the look, first in the list, asks first, naming the font
        // and the set
        bench.keys("Home u");
        assert_eq!(
            bench.app.node(),
            "any.question.missing-font",
            "{at}:\n{}",
            bench.screen()
        );
        let screen = bench.screen();
        let question = vtium_config_tui::live::words::use_lacks(LOOK, SET, &[GONE.to_owned()]);
        let shown = &question[..question.len().min(usize::from(size.0) - 2)];
        assert!(screen.contains(shown), "{at}:\n{screen}");
        for label in ["Use anyway", "Go to the font set", "Cancel"] {
            assert!(screen.contains(label), "{label} {at}:\n{screen}");
        }
        // Esc cancels, and nothing is used
        bench.keys("Esc");
        assert_eq!(bench.app.node(), "looks", "{at}:\n{}", bench.screen());
        assert!(!bench.app.trying(), "{at}");

        // Enter uses the look anyway: Use goes on as with nothing
        // missing, here to say that this terminal is not a vtium console
        bench.keys("u Enter");
        assert_eq!(bench.app.node(), "looks", "{at}:\n{}", bench.screen());
        let said = bench.app.shared().message.as_ref().map(|m| m.line.clone());
        let off =
            vtium_config_tui::live::words::off(bench.app.shared().console.live).map(|m| m.line);
        assert!(off.is_some() && said == off, "{at}: {said:?}");

        // [f] goes to the font set: the set's missing font's fix plays
        bench.keys("u f");
        assert_eq!(
            bench.app.take_fix(),
            Some(Fix::with(Kind::FontMissing, SET)),
            "{at}:\n{}",
            bench.screen()
        );

        // Ctrl+S lists it at the top of Save's review, with the same three
        // choices
        let _ = bench.app.event(Event::Key(Key::ctrl('s')));
        let installed = bench.app.shared().document().installed().clone();
        let _ = bench.app.event(Event::Save(Came::Read(Ok(installed))));
        assert_eq!(bench.app.node(), "any.save", "{at}:\n{}", bench.screen());
        let screen = bench.screen();
        let heading = vtium_config_tui::save::words::lacks(1);
        let line = vtium_config_tui::save::words::lacks_font(GONE, SET);
        assert!(screen.contains(&heading), "{at}:\n{screen}");
        assert!(screen.contains(&line), "{at}:\n{screen}");
        assert_eq!(screen.matches(&line).count(), 1, "{at}:\n{screen}");
        assert!(
            screen.contains(vtium_config_tui::save::words::LACKS_CHOICES),
            "{at}:\n{screen}"
        );
        assert!(screen.contains("[f] Go to the font set"), "{at}:\n{screen}");
        bench.keys("f");
        assert_eq!(
            bench.app.take_fix(),
            Some(Fix::with(Kind::FontMissing, SET)),
            "{at}:\n{}",
            bench.screen()
        );

        // the Problems screen lists it once, with its fix
        bench.keys("Alt-P");
        let screen = bench.screen();
        let said = missing(SET, GONE, Named::ByName);
        let first = said.split(',').next().unwrap_or_default();
        assert_eq!(screen.matches(first).count(), 1, "{at}:\n{screen}");
        assert!(
            screen.contains(&format!("[f] {}", Kind::FontMissing.label())),
            "{at}:\n{screen}"
        );
        assert!(
            !screen.contains("1 more"),
            "one place, counted once {at}:\n{screen}"
        );
    }
}
