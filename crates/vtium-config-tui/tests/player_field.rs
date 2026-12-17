//! The player's reads (ADR-1518 D4): the screen as text, and a field by
//! its label. Each macro plays against a Looks tab of this file's own,
//! which lists one look and opens its card. The card's Name and Size are
//! plain lines, Font set shows its choices marked ● and ○, which Right and
//! Left move, and a box under them begins with Preview and holds a line
//! Join of its own. The highlighted line draws the arrows `◂ ▸` at its
//! right, as the real card does. Under the box, the card shows a Label
//! with an empty value, which the tab names, and two choices marked ● and
//! ○ before their words, as a part's detail lists them. The list names
//! the look and its state in a column of its own, and the tab names the
//! list. A second tab names its Label empty but draws a word there, so
//! the read must take the value from the screen. Each test plays at
//! 100×30 and at the 80×25 minimum.
//!
//! References:
//! - ADR-1518 D2, "One field": the line found by its label inside the
//!   viewer, a line inside a box counted as the box's, the choice marked ●
//!   and the text after the label.
//! - ADR-1518 D3: the screen of step 0, `step-0000.txt`, once the TUI
//!   first rests.
//! - ADR-1518 D4: the fields file beside each step file, written first.
//! - The UI spec's every-screen.md, rule 14: the field read takes only
//!   fields, and an empty value shows as empty: what the screen shows
//!   after an empty field's label is still its value.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use std::path::{Path, PathBuf};

use ratatui_core::layout::{Position, Rect};
use ratatui_core::style::{Modifier, Style};
use ratatui_core::terminal::Frame;
use vtium_config_core::ui::{Action, Command, Request, Shared};
use vtium_config_macro::parse;
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{App, Size};
use vtium_config_tui::player::debug::Debug;
use vtium_config_tui::player::label::{self, Screen};
use vtium_config_tui::player::{Options, Outcome, Pace, Player, words};
use vtium_config_tui::port::{Next, Source};
use vtium_config_widgets::tab::{Reading, Tab};

use common::{Machine, SIZES};

/// The font sets Font set offers, the first chosen at the start.
const FONT_SETS: [&str; 3] = ["terminus", "cullet-mono", "unifont"];

/// The Looks tab of these tests: its one look, and the look's card while
/// it is open, with its highlighted line and the font set chosen.
struct Looks {
    card: Option<(usize, usize)>,
}

/// Writes `text` at row `y` of `area`, in reverse video when `lit`.
fn row(frame: &mut Frame<'_>, area: Rect, y: u16, text: &str, lit: bool) {
    let style = if lit {
        Style::default().add_modifier(Modifier::REVERSED)
    } else {
        Style::default()
    };
    frame
        .buffer_mut()
        .set_stringn(area.x, area.y + y, text, usize::from(area.width), style);
}

impl Tab<Shared, Action, Command> for Looks {
    fn name(&self) -> &'static str {
        "Looks"
    }

    fn letter(&self) -> char {
        'l'
    }

    fn node(&self) -> &'static str {
        "looks"
    }

    fn draw(&self, _shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
        let Some((at, font_set)) = self.card else {
            row(frame, area, 0, "  console      built in", true);
            return;
        };
        let choices: Vec<String> = FONT_SETS
            .iter()
            .enumerate()
            .map(|(i, f)| format!("{} {f}", if i == font_set { '●' } else { '○' }))
            .collect();
        let lines = [
            "  Name      console".to_owned(),
            format!("  Font set  {}", choices.join("   ")),
            "  Size      11 pt".to_owned(),
        ];
        for (i, line) in (0u16..).zip(&lines) {
            let lit = usize::from(i) == at;
            row(frame, area, i, &format!("{line:<48}"), lit);
            // the arrows at the right of the highlighted line, as the
            // Looks tab's card draws them for the line Left and Right step
            if lit {
                frame.buffer_mut().set_string(
                    area.right() - 5,
                    area.y + i,
                    "◂ ▸",
                    Style::default(),
                );
            }
        }
        // a box under the lines, whose first line is its label
        let edge = "─".repeat(30);
        row(frame, area, 4, &format!("  ┌{edge}┐"), false);
        row(
            frame,
            area,
            5,
            &format!("  │ Preview  cullet-mono{:<w$}│", "", w = 17),
            false,
        );
        row(
            frame,
            area,
            6,
            &format!("  │ Join     above{:<w$}│", "", w = 23),
            false,
        );
        row(frame, area, 7, &format!("  └{edge}┘"), false);
        row(frame, area, 8, "  Label", false);
        row(
            frame,
            area,
            9,
            "  ○ every display   connected now or later",
            false,
        );
        row(
            frame,
            area,
            10,
            "  ● HDMI-A-1        by its connector",
            false,
        );
    }

    fn reading(&self, _shared: &Shared, area: Rect) -> Reading {
        match self.card {
            None => Reading {
                lists: vec![area],
                ..Reading::default()
            },
            Some(_) => Reading {
                empty: vec![Position::new(area.x + 2, area.y + 8)],
                ..Reading::default()
            },
        }
    }

    fn update(&mut self, _shared: &Shared, action: Action) -> Vec<Command> {
        let Some((at, font_set)) = &mut self.card else {
            if action.row == "enter.view.looks" {
                self.card = Some((0, 0));
                return vec![Command::Request(Request::Open("looks.look"))];
            }
            return Vec::new();
        };
        match action.row {
            "down.layer.look" => *at = (*at + 1).min(2),
            "up.layer.look" => *at = at.saturating_sub(1),
            "right.layer.look" if *at == 1 => {
                *font_set = (*font_set + 1).min(FONT_SETS.len() - 1);
            }
            "left.layer.look" if *at == 1 => *font_set = font_set.saturating_sub(1),
            _ => {}
        }
        Vec::new()
    }
}

/// The App on the Looks tab at `cols` by `rows`.
fn app((cols, rows): (u16, u16)) -> App {
    let tabs: Vec<BoxTab> = vec![Box::new(Looks { card: None })];
    App::new(tabs, Machine::Map.shared(), Size::grid(cols, rows), true)
}

/// Plays `text` on a fresh App at `size`, with debug mode's folder
/// `debug` where one is given, as the port's loop asks the player for each step
/// once the TUI rests; the App as the run ended.
fn play(text: &str, size: (u16, u16), debug: Option<Debug>) -> App {
    play_on(app(size), text, debug)
}

/// Plays `text` on `app`, as [`play`] does on a fresh App.
fn play_on(mut app: App, text: &str, debug: Option<Debug>) -> App {
    let m = parse(text).expect("the macro parses");
    let mut options = Options::new("f.vtmacro", Pace::Off);
    options.debug = debug;
    let mut player = Player::new(&m, options).expect("the macro is played");
    for n in 0.. {
        assert!(n < 10_000, "the macro does not end");
        match player.rested(&app) {
            Next::Event(event) => {
                let _ = app.event(event);
            }
            Next::Pause(_) => {}
            Next::Idle | Next::Leave(_) => break,
        }
    }
    assert_eq!(
        player.outcome(),
        &Outcome::Passed,
        "keys from the start: {}",
        player.path()
    );
    app
}

/// A folder of the test's own that does not exist yet.
fn folder(name: &str, size: (u16, u16)) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("player-field-{name}-{}x{}", size.0, size.1));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// The macro that opens the look's card and sets its font set, unifont,
/// the last of three, so a read of the first choice gives terminus.
const SET_UNIFONT: &str = "Enter\nChoose \"unifont\" For \"Font set\"\n";

#[test]
fn a_line_of_choices_reads_as_the_choice_marked_with_the_dot() {
    for size in SIZES {
        let app = play(SET_UNIFONT, size, None);
        let screen = Screen::of(&app);
        assert_eq!(label::field(&screen, "Font set").as_deref(), Ok("unifont"));
    }
}

#[test]
fn a_plain_line_reads_as_the_text_after_its_label() {
    for size in SIZES {
        let app = play(SET_UNIFONT, size, None);
        let screen = Screen::of(&app);
        assert_eq!(label::field(&screen, "Size").as_deref(), Ok("11 pt"));
        assert_eq!(label::field(&screen, "Name").as_deref(), Ok("console"));
        // a box reads by its first line, and a line inside it is the box's
        assert_eq!(
            label::field(&screen, "Preview").as_deref(),
            Ok("cullet-mono")
        );
        assert_eq!(label::field(&screen, "Join"), Err(words::no_field("Join")));
    }
}

#[test]
fn a_highlighted_line_reads_without_the_arrows_it_draws() {
    for size in SIZES {
        // Size highlighted, a plain line
        let app = play("Enter\nDown\nDown\n", size, None);
        let screen = Screen::of(&app);
        assert!(
            screen
                .rows()
                .iter()
                .any(|r| r.contains("11 pt") && r.contains("◂ ▸")),
            "the highlighted line draws its arrows: {:?}",
            screen.rows()
        );
        assert_eq!(label::field(&screen, "Size").as_deref(), Ok("11 pt"));
        assert!(
            label::fields(&screen).contains(&("Size".to_owned(), "11 pt".to_owned())),
            "{:?}",
            label::fields(&screen)
        );
        // Font set highlighted, a line of choices
        let app = play(SET_UNIFONT, size, None);
        let screen = Screen::of(&app);
        assert_eq!(label::field(&screen, "Font set").as_deref(), Ok("unifont"));
    }
}

#[test]
fn a_label_the_screen_lacks_fails_naming_the_label() {
    for size in SIZES {
        let app = play(SET_UNIFONT, size, None);
        let why = label::field(&Screen::of(&app), "Colour").expect_err("no such field");
        assert_eq!(why, words::no_field("Colour"));
        assert!(why.contains("\"Colour\""), "{why}");
    }
}

/// The fields file of the step on `line`, read back as label and value.
fn fields_file(dir: &Path, line: usize) -> Vec<(String, String)> {
    let text = std::fs::read_to_string(dir.join(format!("step-{line:04}.fields")))
        .expect("the fields file");
    text.lines()
        .map(|l| {
            let (label, value) = l.split_once('\t').expect("a label, a tab and a value");
            (label.to_owned(), value.to_owned())
        })
        .collect()
}

#[test]
fn debug_mode_writes_the_first_screen_and_a_fields_file_beside_each_step() {
    for size in SIZES {
        let dir = folder("files", size);
        let played = play(
            SET_UNIFONT,
            size,
            Some(Debug::create(&dir).expect("the folder")),
        );
        let mut files: Vec<String> = std::fs::read_dir(&dir)
            .expect("the folder")
            .map(|e| {
                e.expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        files.sort();
        assert_eq!(
            files,
            [
                "step-0000.fields",
                "step-0000.txt",
                "step-0001.fields",
                "step-0001.txt",
                "step-0002.fields",
                "step-0002.txt",
            ]
        );
        // step 0 is the screen the TUI opened on, before the first line
        let opened = Screen::of(&app(size)).rows();
        let first = std::fs::read_to_string(dir.join("step-0000.txt")).expect("step 0");
        assert_eq!(first, format!("{}\n", opened.join("\n")));
        // the fields file and the read in process agree on the same screen
        let screen = Screen::of(&played);
        let read = fields_file(&dir, 2);
        let font_set = read
            .iter()
            .find(|(l, _)| l == "Font set")
            .map(|(_, v)| v.as_str());
        assert_eq!(font_set, Some("unifont"), "{read:?}");
        assert_eq!(
            font_set.map(str::to_owned),
            label::field(&screen, "Font set").ok()
        );
        assert_eq!(read, label::fields(&screen));
        assert!(
            read.contains(&("Size".to_owned(), "11 pt".to_owned())),
            "{read:?}"
        );
    }
}

/// Three readers wait for a step's file and read it whole as the screen,
/// so its fields file must be in place before it: the folder sees each
/// fields file arrive before the step file beside it.
#[test]
fn each_fields_file_arrives_before_its_step_file() {
    use rustix::fs::inotify;
    for size in SIZES {
        let dir = folder("order", size);
        let debug = Debug::create(&dir).expect("the folder");
        let watch = inotify::init(inotify::CreateFlags::NONBLOCK | inotify::CreateFlags::CLOEXEC)
            .expect("inotify");
        inotify::add_watch(&watch, &dir, inotify::WatchFlags::MOVED_TO)
            .expect("a watch on the folder");
        let _ = play(SET_UNIFONT, size, Some(debug));
        let mut buf = [std::mem::MaybeUninit::uninit(); 4096];
        let mut events = inotify::Reader::new(&watch, &mut buf);
        let mut seen = Vec::new();
        while let Ok(event) = events.next() {
            if let Some(name) = event.file_name() {
                seen.push(name.to_string_lossy().into_owned());
            }
        }
        assert_eq!(
            seen,
            [
                "step-0000.fields",
                "step-0000.txt",
                "step-0001.fields",
                "step-0001.txt",
                "step-0002.fields",
                "step-0002.txt",
            ]
        );
    }
}

/// The New sheet's name being typed reads as the name typed, without the
/// `_` the sheet draws after it, on which the console's cursor stands.
/// The sheet offers `north`, a name no configuration has, and the macro
/// types on after it.
#[test]
fn the_new_sheet_s_name_being_typed_reads_without_the_cursor() {
    for size in SIZES {
        let app = play("Click \"File\"\nChoose \"New\"\nType \"abc\"\n", size, None);
        let screen = Screen::of(&app);
        assert!(
            screen.rows().iter().any(|r| r.contains("northabc_")),
            "the sheet draws the cursor after the name: {:?}",
            screen.rows()
        );
        assert_eq!(label::field(&screen, "Name").as_deref(), Ok("northabc"));
        assert!(
            label::fields(&screen).contains(&("Name".to_owned(), "northabc".to_owned())),
            "{:?}",
            label::fields(&screen)
        );
    }
}

#[test]
fn a_value_the_tab_names_empty_reads_as_empty() {
    for size in SIZES {
        let app = play(SET_UNIFONT, size, None);
        let screen = Screen::of(&app);
        assert_eq!(label::field(&screen, "Label").as_deref(), Ok(""));
        assert!(
            label::fields(&screen).contains(&("Label".to_owned(), String::new())),
            "{:?}",
            label::fields(&screen)
        );
    }
}

#[test]
fn a_choice_marked_before_its_words_is_no_field() {
    for size in SIZES {
        let app = play(SET_UNIFONT, size, None);
        let screen = Screen::of(&app);
        for name in ["every display", "HDMI-A-1"] {
            assert_eq!(
                label::field(&screen, name),
                Err(words::no_field(name)),
                "{name}"
            );
        }
    }
}

#[test]
fn a_line_of_a_list_the_tab_names_is_no_field() {
    for size in SIZES {
        let screen = Screen::of(&play("", size, None));
        assert_eq!(
            label::field(&screen, "console"),
            Err(words::no_field("console"))
        );
        assert_eq!(label::fields(&screen), Vec::new());
    }
}

/// A tab that names its Label field empty, as a part's detail does while
/// the part has no label, but draws the words `no label` in its place.
struct Placeholder;

impl Tab<Shared, Action, Command> for Placeholder {
    fn name(&self) -> &'static str {
        "Flow"
    }

    fn letter(&self) -> char {
        'o'
    }

    fn node(&self) -> &'static str {
        "flow"
    }

    fn draw(&self, _shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
        row(frame, area, 0, "  Name      panel", false);
        row(frame, area, 1, "  Label     no label", false);
    }

    fn reading(&self, _shared: &Shared, area: Rect) -> Reading {
        Reading {
            empty: vec![Position::new(area.x + 2, area.y + 1)],
            ..Reading::default()
        }
    }

    fn update(&mut self, _shared: &Shared, _action: Action) -> Vec<Command> {
        Vec::new()
    }
}

/// The App on the tab of [`Placeholder`] at `cols` by `rows`.
fn placeholder((cols, rows): (u16, u16)) -> App {
    let tabs: Vec<BoxTab> = vec![Box::new(Placeholder)];
    App::new(tabs, Machine::Map.shared(), Size::grid(cols, rows), true)
}

#[test]
fn a_field_the_tab_names_empty_reads_what_the_screen_draws_there() {
    for size in SIZES {
        let screen = Screen::of(&placeholder(size));
        assert_eq!(label::field(&screen, "Label").as_deref(), Ok("no label"));
        assert_eq!(
            label::fields(&screen),
            [
                ("Name".to_owned(), "panel".to_owned()),
                ("Label".to_owned(), "no label".to_owned()),
            ]
        );
    }
}

/// The File menu drops from the top row over the viewer, its top corner
/// on the rule above it, and its items such as `Undo · nothing to undo`
/// with `Ctrl+Z` beside them stand where a field would. The menu is no
/// part of the viewer, so the read takes none of them, nor the tab's own
/// fields under it.
#[test]
fn a_menu_open_over_the_viewer_holds_no_field() {
    for size in SIZES {
        let app = play_on(placeholder(size), "Click \"File\"\n", None);
        let screen = Screen::of(&app);
        assert!(
            screen.rows().iter().any(|r| r.contains("Ctrl+Z")),
            "the File menu is open: {:?}",
            screen.rows()
        );
        let fields = label::fields(&screen);
        assert!(
            fields
                .iter()
                .all(|(l, _)| !l.contains("Undo") && !l.contains("Redo")),
            "{fields:?}\n{}",
            screen.rows().join("\n")
        );
        assert_eq!(label::field(&screen, "Name"), Err(words::no_field("Name")));
    }
}
