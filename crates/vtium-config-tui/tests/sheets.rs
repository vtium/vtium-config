//! The sheets the shell opens over a tab: F1's help, Ctrl+F's Find, the
//! Problems list, File › New…, File › Open › and Manage configurations….
//! Each test drives the App with a key or a click, over the screen map's
//! machine or the large machine, and checks the state, the screen and the
//! effects that come out.
//!
//! The stand-in tabs here answer what the sheets ask a tab: Fonts lists
//! four fonts for Find and has a full text behind its second and third
//! lines for F1, the third's a paragraph wider than any screen,
//! and Flow lists the machine's displays and inputs for Find, so the large
//! machine's forty displays are searched as a Flow tab would offer them.
//!
//! The screens are kept as snapshots under `tests/snapshots/`, each with
//! four screens: the screen map's machine and the large machine, each at
//! 100×30 and at 80×25.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use std::rc::Rc;

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::terminal::Frame;
use vtium_config_core::fixes::{Fix, Kind};
use vtium_config_core::fixture;
use vtium_config_core::ui::{Action, Carries, Change, Command, Message, Request, Shared};
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{App, Size};
use vtium_config_tui::sheets::problems::{Goes, Problem, inactive_fonts};
use vtium_config_tui::sheets::{Act, Problems, Sheet, words};
use vtium_config_widgets::frame::{Options, Regions};
use vtium_config_widgets::keys::{Code, Key};
use vtium_config_widgets::tab::{FindItem, Tab};

use common::{Log, Machine, SIZES, draw, keys, plain, press, text};

/// The stand-in Fonts tab: four fonts, the second and third with a full
/// text.
struct Fonts {
    log: Log,
    highlight: usize,
}

const FONTS: [(&str, &str); 4] = [
    ("Terminus", "ter-u16n.psf.gz"),
    ("Cullet Mono", "CulletMono-Regular.otf"),
    ("Noto Sans Mono", "NotoSansMono-Regular.ttf"),
    ("Unifont", "unifont.otf"),
];

/// The full text behind the Fonts tab's second line.
const FULL: &str = "Cullet Mono Regular, in /usr/share/fonts/vtium.\nIt covers Latin, Greek and Cyrillic, and box drawing.";

/// The full text behind the Fonts tab's third line: a paragraph of one
/// line, wider than the sheet at any size, and an indented one as wide.
const PARAGRAPH: &str = "Unifont is always active: vtium builds it in, so the console can draw every character of the Basic Multilingual Plane even when no font file is installed at all.\n        It is a bitmap font of 8×16 and 16×16 pixel characters, drawn from its own glyphs at every size the console asks for, so it never looks blurred.";

/// The longer half of a message whose line was cut.
const MORE: &str =
    "The console refused DejaVuSansMono.ttf: it takes only fonts root installed and trusts.";

impl Tab<Shared, Action, Command> for Fonts {
    fn name(&self) -> &'static str {
        "Fonts"
    }

    fn letter(&self) -> char {
        'n'
    }

    fn node(&self) -> &'static str {
        "fonts"
    }

    fn draw(&self, _shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
        for (i, (family, file)) in FONTS.iter().enumerate() {
            let y = area.y + u16::try_from(i).expect("a row");
            if y < area.bottom() {
                let mark = if i == self.highlight { "▸" } else { " " };
                frame.buffer_mut().set_stringn(
                    area.x,
                    y,
                    format!("{mark} {family:<18} {file}"),
                    usize::from(area.width),
                    ratatui_core::style::Style::default(),
                );
            }
        }
    }

    fn update(&mut self, _shared: &Shared, action: Action) -> Vec<Command> {
        self.log.borrow_mut().push(action.clone());
        match action.row {
            "down.view" => {
                self.highlight = (self.highlight + 1).min(FONTS.len() - 1);
                Vec::new()
            }
            "enter.view.fonts" => vec![Command::Request(Request::Open("fonts.font"))],
            "p.view.fonts" => vec![Command::Change(Change::Say(Message {
                line: "The console refused DejaVuSansMono.ttf (F1).".to_owned(),
                more: Some(MORE.to_owned()),
            }))],
            _ => Vec::new(),
        }
    }

    fn full_text(&self, _shared: &Shared) -> Option<String> {
        match self.highlight {
            1 => Some(FULL.to_owned()),
            2 => Some(PARAGRAPH.to_owned()),
            _ => None,
        }
    }

    fn find_items(&self, _shared: &Shared) -> Vec<FindItem> {
        FONTS
            .iter()
            .enumerate()
            .map(|(index, (family, file))| FindItem {
                name: (*family).to_owned(),
                description: Some((*file).to_owned()),
                place: "Fonts".to_owned(),
                fact: format!("{file} · active"),
                index,
            })
            .collect()
    }
}

/// The stand-in Flow tab: the machine's displays and inputs for Find.
struct Flow {
    log: Log,
}

/// The name Find shows for a device: a display's connector and its
/// monitor's serial, or an input's name.
fn device_name(d: &vtium_config_core::flowmodel::Present, i: usize) -> Option<(String, String)> {
    let d = d.devices.get(i)?;
    match (&d.connector, &d.edid, &d.name) {
        (Some(c), Some(e), _) => Some((format!("{c} {}", e.serial), "Flow › Displays".to_owned())),
        (_, _, Some(n)) => Some((n.clone(), "Flow › Inputs".to_owned())),
        _ => None,
    }
}

impl Tab<Shared, Action, Command> for Flow {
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
        frame.buffer_mut().set_stringn(
            area.x,
            area.y,
            " CONFIGURATION",
            usize::from(area.width),
            ratatui_core::style::Style::default(),
        );
    }

    fn update(&mut self, _shared: &Shared, action: Action) -> Vec<Command> {
        self.log.borrow_mut().push(action);
        Vec::new()
    }

    fn find_items(&self, shared: &Shared) -> Vec<FindItem> {
        (0..shared.present.devices.len())
            .filter_map(|i| {
                let (name, place) = device_name(&shared.present, i)?;
                Some(FindItem {
                    name,
                    description: None,
                    place,
                    fact: "in no path yet".to_owned(),
                    index: i,
                })
            })
            .collect()
    }
}

/// The App over `machine` at `size`, with the stand-in Fonts, Looks and
/// Flow tabs, in color where `color`, and each tab's log.
fn app_in(machine: Machine, size: (u16, u16), color: bool) -> (App, Log, Log, Log) {
    app_over(machine.shared(), size, color)
}

/// The App over `shared`, at `size`, with the stand-in tabs.
fn app_over(shared: Shared, size: (u16, u16), color: bool) -> (App, Log, Log, Log) {
    let (fonts, looks, flow) = (Log::default(), Log::default(), Log::default());
    let tabs: Vec<BoxTab> = vec![
        Box::new(Fonts {
            log: Rc::clone(&fonts),
            highlight: 0,
        }),
        Box::new(common::Looks {
            log: Rc::clone(&looks),
        }),
        Box::new(Flow {
            log: Rc::clone(&flow),
        }),
    ];
    let mut app = App::new(tabs, shared, Size::grid(size.0, size.1), color);
    // the shell opens on the Flow tab; these sheets open over Fonts
    app.go_to_tab(0);
    (app, fonts, looks, flow)
}

fn app(machine: Machine) -> (App, Log, Log, Log) {
    app_in(machine, (100, 30), true)
}

fn typed(app: &mut App, text: &str) {
    for c in text.chars() {
        press(app, Key::char(c));
    }
}

fn message(app: &App) -> Option<String> {
    app.shared().message.as_ref().map(|m| m.line.clone())
}

fn last(log: &Log) -> Option<Action> {
    log.borrow().last().cloned()
}

fn top(app: &App) -> Option<&Sheet> {
    app.nav().sheets().last()
}

// Find.

#[test]
fn find_over_the_large_machine_finds_a_display_by_its_name_among_forty() {
    let (mut app, _, _, flow) = app(Machine::Large);
    press(&mut app, Key::ctrl('f'));
    assert_eq!(app.node(), "any.find");
    let Some(Sheet::Find(find)) = top(&app) else {
        panic!("Find is open");
    };
    let displays = find
        .search()
        .count()
        .saturating_sub(FONTS.len())
        .saturating_sub(60);
    assert_eq!(displays, 40, "Find holds the forty displays");
    typed(&mut app, "panel0703");
    let Some(Sheet::Find(find)) = top(&app) else {
        panic!("Find is open");
    };
    assert_eq!(find.search().matches().len(), 1);
    assert_eq!(find.count_line(), "1 found in Fonts and Flow");
    let (tab, item) = find.highlighted().expect("a match");
    assert_eq!((tab, item.name.as_str()), (2, "DP-3 PANEL0703"));
    let index = item.index;
    assert!(text(&app).contains("DP-3 PANEL0703"));
    press(&mut app, plain(Code::Enter));
    assert_eq!(app.nav().tab(), 2, "Enter opens the item's tab");
    assert!(app.nav().sheets().is_empty(), "and closes Find");
    assert_eq!(app.node(), "flow");
    let action = last(&flow).expect("the tab is handed the item");
    assert_eq!(
        (action.row, action.carries),
        ("enter.typing.find", Carries::Item(index))
    );
}

#[test]
fn ctrl_f_over_a_menu_closes_the_menu_first() {
    for menu in ['f', 'a'] {
        let (mut app, ..) = app(Machine::Map);
        press(&mut app, Key::alt(menu));
        assert!(app.nav().menu().is_some());
        press(&mut app, Key::ctrl('f'));
        assert_eq!(app.nav().menu(), None, "the menu closes");
        assert_eq!(app.node(), "any.find");
        assert!(!text(&app).contains("Save…"), "no menu is drawn");
    }
}

#[test]
fn find_over_a_level_goes_back_to_it_on_esc_and_closes_it_on_enter() {
    let (mut app, fonts, ..) = app(Machine::Map);
    press(&mut app, plain(Code::Enter));
    assert_eq!(app.node(), "fonts.font");
    press(&mut app, Key::ctrl('f'));
    assert_eq!(app.node(), "any.find");
    press(&mut app, plain(Code::Escape));
    assert_eq!(app.node(), "fonts.font", "Esc goes back to the level");
    press(&mut app, Key::ctrl('f'));
    typed(&mut app, "^noto");
    press(&mut app, plain(Code::Enter));
    assert_eq!(
        app.nav().levels(0),
        [] as [&str; 0],
        "Enter closes the level"
    );
    assert_eq!(app.node(), "fonts");
    let action = last(&fonts).expect("an action");
    assert_eq!(action.carries, Carries::Item(2));
}

#[test]
fn find_with_nothing_typed_shows_no_match_and_backspace_closes_it() {
    let (mut app, fonts, ..) = app(Machine::Map);
    press(&mut app, Key::ctrl('f'));
    let screen = text(&app);
    assert!(
        screen.contains("Find searches the names in Fonts and Flow."),
        "{screen}"
    );
    assert!(!screen.contains("ter-u16n.psf.gz · active"), "{screen}");
    press(&mut app, plain(Code::Enter));
    assert_eq!(app.node(), "any.find", "Enter with nothing typed stays");
    typed(&mut app, "q");
    assert_eq!(app.leaving(), None, "q is typed into Find");
    keys(&mut app, &["Backspace", "Backspace"]);
    assert_eq!(app.node(), "fonts");
    assert!(fonts.borrow().is_empty(), "nothing reached the tab");
}

#[test]
fn a_click_on_a_match_goes_to_it() {
    let (mut app, fonts, ..) = app(Machine::Map);
    press(&mut app, Key::ctrl('f'));
    typed(&mut app, "mono");
    let (x, y) = common::locate(&app, "NotoSansMono-Regular.ttf · active");
    common::click(&mut app, x, y);
    assert_eq!(app.node(), "fonts");
    assert_eq!(last(&fonts).map(|a| a.carries), Some(Carries::Item(2)));
}

// F1.

#[test]
fn f1_opens_the_rest_of_the_message_first() {
    let (mut app, ..) = app(Machine::Map);
    press(&mut app, Key::char('p'));
    assert!(message(&app).is_some_and(|m| m.ends_with("(F1).")));
    press(&mut app, plain(Code::F(1)));
    assert_eq!(app.node(), "any.about");
    assert!(text(&app).contains(MORE), "{}", text(&app));
}

#[test]
fn f1_opens_the_full_text_behind_the_highlighted_line_else_every_key() {
    let (mut app, ..) = app(Machine::Map);
    press(&mut app, plain(Code::F(1)));
    let screen = text(&app);
    assert!(screen.contains("Keys of Fonts"), "{screen}");
    // the list wraps what each key does, so the keys that work everywhere
    // come into view as it scrolls
    let mut seen = screen;
    for _ in 0..8 {
        press(&mut app, plain(Code::PageDown));
        seen.push_str(&text(&app));
    }
    assert!(seen.contains("Everywhere"), "{seen}");
    assert!(seen.contains("[Ctrl+F]"), "{seen}");
    press(&mut app, plain(Code::Escape));
    assert_eq!(app.node(), "fonts", "Esc closes the help");
    press(&mut app, plain(Code::Down));
    press(&mut app, plain(Code::F(1)));
    assert!(text(&app).contains("It covers Latin, Greek and Cyrillic"));
}

/// F1's list of the keys that work everywhere says what q does as the
/// quit question does it: with changes not saved, `[s]` saves them and
/// quits, `[q]` drops them and quits, and `[Esc]` goes back.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 7:
///   the question offers Save now, Quit and discard, and Go back.
#[test]
fn f1_says_that_q_asks_to_save_the_changes_or_drop_them() {
    let (mut app, ..) = app(Machine::Map);
    press(&mut app, plain(Code::F(1)));
    // each screen of the list as one line of words, without the box
    let mut seen = Vec::new();
    for _ in 0..10 {
        let words: Vec<String> = text(&app)
            .lines()
            .map(|row| row.trim_matches(|c: char| c == '│' || c.is_whitespace()))
            .flat_map(|row| {
                row.split_whitespace()
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .collect();
        seen.push(words.join(" "));
        press(&mut app, plain(Code::PageDown));
    }
    let q = "[s] saves them and then quits, [q] drops them and quits, and [Esc] goes back.";
    assert!(seen.iter().any(|s| s.contains(q)), "{seen:#?}");
    assert!(
        !seen.iter().any(|s| s.contains("the draft keeps them")),
        "{seen:#?}"
    );
}

#[test]
fn f1_wraps_a_full_text_between_its_words_inside_its_box() {
    for size in SIZES {
        let (mut app, ..) = app_in(Machine::Map, size, false);
        keys(&mut app, &["Down", "Down", "F1"]);
        assert_eq!(app.node(), "any.about", "at {size:?}");
        let screen = text(&app);
        // the sheet's lines, from inside its borders
        let lines: Vec<&str> = screen
            .lines()
            .filter_map(|row| {
                let (_, rest) = row.split_once('│')?;
                let (inside, _) = rest.rsplit_once('│')?;
                Some(inside.trim())
            })
            .collect();
        let words: Vec<&str> = lines.iter().flat_map(|l| l.split_whitespace()).collect();
        let want: Vec<&str> = PARAGRAPH.split_whitespace().collect();
        assert_eq!(
            words, want,
            "at {size:?}, every word whole and in order:\n{screen}"
        );
        assert!(
            lines.len() >= 3,
            "at {size:?}, the paragraph wraps:\n{screen}"
        );
        // each part of the indented line keeps its indent
        let left = lines
            .first()
            .and_then(|l| screen.lines().find_map(|r| r.find(l)))
            .expect("the first line");
        let at = lines
            .iter()
            .position(|l| l.starts_with("It is a bitmap font"))
            .expect("the indented line");
        for part in lines.iter().skip(at).filter(|l| !l.is_empty()) {
            let row = screen.lines().find(|r| r.contains(part)).expect("its row");
            assert_eq!(
                row.find(part).map(|x| x - left),
                Some(8),
                "at {size:?}: {row}"
            );
        }
        assert!(lines.len() > at + 1, "at {size:?}, the indented line wraps");
    }
}

#[test]
fn f1_does_nothing_in_a_menu_or_over_its_own_help() {
    let (mut app, ..) = app(Machine::Map);
    keys(&mut app, &["Alt-F", "F1"]);
    assert_eq!(app.node(), "any.menu.file");
    keys(&mut app, &["Esc", "F1", "F1"]);
    assert_eq!(
        app.nav().sheets().len(),
        1,
        "F1 over its help opens no second"
    );
}

// The Problems screen.

fn problem(stops: bool, tab: &'static str, place: &str, line: &str) -> Problem {
    Problem {
        stops,
        place: place.to_owned(),
        line: line.to_owned(),
        more: None,
        goes: Goes::Item { tab, item: Some(1) },
        fix: Fix::new(Kind::ConfLine),
        key: Kind::ConfLine.label().to_owned(),
    }
}

/// A stop in Looks and two warnings, in Flow and in Fonts, given out of
/// the list's order.
fn three() -> Vec<Problem> {
    vec![
        problem(
            false,
            "flow",
            "Flow › PARTS",
            "1 keyboard and 2 pointers are in no path",
        ),
        problem(
            true,
            "looks",
            "Looks › big",
            "the font set proof is not installed",
        ),
        problem(
            false,
            "fonts",
            "Fonts › NotoColorEmoji.ttf",
            "it fails the trust rule",
        ),
    ]
}

#[test]
fn the_problems_list_puts_a_stop_first_then_the_warnings_in_tab_order() {
    let list = Problems::new(three());
    let places: Vec<&str> = list.problems().iter().map(|p| p.place.as_str()).collect();
    assert_eq!(
        places,
        ["Looks › big", "Fonts › NotoColorEmoji.ttf", "Flow › PARTS"]
    );
}

#[test]
fn f_enter_and_a_click_on_a_problem_each_play_its_fix() {
    let enter = Key::plain(Code::Enter);
    let f = Key::char('f');
    for (key, id) in [(&enter, "enter.layer.problems"), (&f, "f.layer.problems")] {
        let row = vtium_config_widgets::contract::row(id);
        assert!(row.is_some(), "{id} is a row of the key table");
        let mut fonts = Sheet::Problems(Problems::new(vec![inactive_fonts(3)]));
        assert_eq!(
            fonts.key(key, row),
            Act::Fix(Fix::new(Kind::FontsNotActive))
        );
        let mut line = Sheet::Problems(Problems::new(vec![Problem {
            goes: Goes::Line(32),
            ..problem(false, "flow", "vtium.conf line 32", "x")
        }]));
        assert_eq!(line.key(key, row), Act::Fix(Fix::new(Kind::ConfLine)));
        let mut none = Sheet::Problems(Problems::new(Vec::new()));
        assert_eq!(none.key(key, row), Act::Stay);
    }
}

#[test]
fn f_closes_what_is_open_and_hands_the_loop_the_fix() {
    let (mut app, ..) = app_over(checked(Machine::Map), (100, 30), true);
    press(&mut app, Key::alt('p'));
    let shared_problems = listed(&app);
    assert!(
        !shared_problems.is_empty(),
        "the check found the font set's line"
    );
    press(&mut app, Key::char('f'));
    assert!(app.nav().sheets().is_empty(), "the fix starts from a tab");
    assert_eq!(app.take_fix(), Some(shared_problems[0].fix.clone()));
    assert_eq!(app.take_fix(), None, "the loop takes a fix once");
}

#[test]
fn alt_p_opens_the_problems_list_and_esc_closes_it() {
    for machine in Machine::BOTH {
        let (mut app, ..) = app(machine);
        press(&mut app, Key::alt('p'));
        assert_eq!(app.node(), "any.problems");
        assert!(text(&app).contains(words::NOT_CHECKED), "{}", text(&app));
        press(&mut app, plain(Code::Escape));
        assert_eq!(app.node(), "fonts");
    }
}

/// File › Problems opens the Problems screen, by its letter and by Enter
/// on the item, and the menu shows Alt+P as its shortcut.
#[test]
fn file_problems_opens_the_problems_screen() {
    for machine in Machine::BOTH {
        let (mut app, ..) = app(machine);
        keys(&mut app, &["Alt-F"]);
        assert!(
            text(&app)
                .lines()
                .any(|l| l.contains("Problems") && l.contains("Alt+P")),
            "{}",
            text(&app)
        );
        keys(&mut app, &["p"]);
        assert_eq!(app.node(), "any.problems");
        assert!(app.nav().menu().is_none(), "the menu closes");
        keys(&mut app, &["Esc"]);
        assert_eq!(app.node(), "fonts");
    }
}

/// `machine`'s shared state after the check ran on its open
/// configuration, as the fixture says the check finds it.
fn checked(machine: Machine) -> Shared {
    let mut shared = machine.shared();
    match machine {
        Machine::Map => fixture::padnoir::checked(&mut shared),
        Machine::Large => fixture::large::checked(&mut shared),
    }
    shared
}

/// The problems the open Problems list holds.
fn listed(app: &App) -> Vec<Problem> {
    match top(app) {
        Some(Sheet::Problems(list)) => list.problems().to_vec(),
        _ => panic!("the Problems list is open"),
    }
}

/// The check names the missing font on each line that names its font
/// set: once on the screen map's machine, and on each of ten looks on the
/// large one, which the list shows as one problem at the first line, with
/// the count of the others.
#[test]
fn the_problems_list_lists_what_the_check_found_by_its_line_of_vtium_conf() {
    for (machine, others) in [(Machine::Map, 0), (Machine::Large, 9)] {
        let (mut app, ..) = app_over(checked(machine), (100, 30), true);
        let first = text(&app).lines().next().map(str::to_owned);
        assert!(
            first.is_some_and(|row| row.contains("1 problem")),
            "the top row counts 1 problem"
        );
        press(&mut app, Key::alt('p'));
        let problems = listed(&app);
        assert_eq!(problems.len(), 1, "{problems:?}");
        for p in &problems {
            assert!(!p.stops, "a missing font leaves Save working");
            let Goes::Line(line) = p.goes else {
                panic!("{p:?} goes to its line");
            };
            let place = format!("vtium.conf line {line}");
            let place = if others == 0 {
                place
            } else {
                format!("{place} and {others} more")
            };
            assert_eq!(p.place, place);
            let shown = app.shared().document().text().lines().nth(line - 1);
            assert_eq!(shown, Some("font-name = proof"), "the line the check names");
            assert!(p.line.contains("JetBrains Mono"), "{}", p.line);
            // the check names what is missing; the screen adds what to do,
            // with the package that installs the font
            assert!(
                p.more.as_deref().is_some_and(|m| m.ends_with(&format!(
                    "{} {}",
                    vtium_config_core::packages::words::MAKE_AVAILABLE,
                    vtium_config_core::packages::words::install("ttf-jetbrains-mono")
                ))),
                "{:?}",
                p.more
            );
        }
    }
}

#[test]
fn a_change_takes_the_check_s_findings_off_until_the_check_runs_again() {
    let mut shared = checked(Machine::Map);
    let text = shared
        .document()
        .text()
        .replace("font-name = proof", "font-name = tiny5");
    shared
        .change(vtium_config_core::document::Change::new(
            "the font set",
            vtium_config_core::document::Edit::Text(text),
        ))
        .expect("the change");
    let (mut app, ..) = app_over(shared, (100, 30), true);
    press(&mut app, Key::alt('p'));
    assert!(listed(&app).is_empty());
    assert!(
        common::text(&app).contains(words::NOT_CHECKED),
        "{}",
        common::text(&app)
    );
}

/// A problem in a file vtium-config does not edit has no place to go to:
/// `[f]` on it, as its line says, shows the whole problem, as F1 does,
/// with the file it names.
#[test]
fn f_on_a_problem_in_another_file_shows_the_whole_problem() {
    let mut shared = Machine::Map.shared();
    let shown = std::path::PathBuf::from("/etc/vtium/vtium.conf");
    shared.checked(
        vtium_config_core::drafts::Checked {
            verdict: vtium_config_core::drafts::Verdict::Failed,
            problems: vec![
                "/etc/vtium/looks/amber.vtlook:3: The shader amber.glsl is not there.".to_owned(),
            ],
            notes: Vec::new(),
        },
        shown,
    );
    let (mut app, ..) = app_over(shared, (100, 30), true);
    press(&mut app, Key::alt('p'));
    let problems = listed(&app);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].fix.kind, Kind::OtherFile);
    assert!(
        text(&app).contains(&format!(
            "[f] {}",
            vtium_config_core::fixes::words::SHOW_WHOLE
        )),
        "{}",
        text(&app)
    );
    keys(&mut app, &["f"]);
    assert_eq!(app.node(), "any.about", "{}", text(&app));
    assert_eq!(app.take_fix(), None, "no macro plays");
    let screen = text(&app);
    assert!(screen.contains("amber.vtlook"), "{screen}");
    assert!(screen.contains("The shader amber.glsl"), "{screen}");
    // Esc goes back to the list
    keys(&mut app, &["Esc"]);
    assert_eq!(app.node(), "any.problems");
}

#[test]
fn the_fonts_not_active_and_a_font_that_fails_trust_are_each_a_warning() {
    let mut shared = Machine::Map.shared();
    let set = "source=outline:/usr/share/fonts/misc/ter-u16n.otb\nsource=outline:/usr/local/share/fonts/NotoColorEmoji.ttf\n";
    shared
        .change(vtium_config_core::document::Change::new(
            "proof",
            vtium_config_core::document::Edit::FontSet {
                frit: "proof".to_owned(),
                edit: vtium_config_core::document::FontSetEdit::Keep(set.to_owned()),
            },
        ))
        .expect("the change");
    let (mut app, ..) = app_over(shared, (100, 30), true);
    press(&mut app, Key::alt('p'));
    let problems = listed(&app);
    let lines: Vec<(&str, &Goes)> = problems
        .iter()
        .map(|p| (p.line.as_str(), &p.goes))
        .collect();
    assert_eq!(
        lines,
        [
            (
                vtium_config_tui::sheets::words::inactive_line(1).as_str(),
                &Goes::Item {
                    tab: "fonts",
                    item: None
                }
            ),
            (
                words::fails_trust("NotoColorEmoji.ttf").as_str(),
                &Goes::Item {
                    tab: "fonts",
                    item: None
                }
            ),
        ]
    );
    assert!(problems.iter().all(|p| !p.stops));
    // F1 on the font that fails trust says why, in the trust rule's words
    keys(&mut app, &["Down", "F1"]);
    assert!(
        text(&app).contains("belongs to user 1000"),
        "{}",
        text(&app)
    );
    // each line's fix is its own: Activate needed fonts for the fonts not
    // active, and the Fonts tab for the font that fails trust
    keys(&mut app, &["Esc"]);
    let fixes: Vec<Kind> = problems.iter().map(|p| p.fix.kind).collect();
    assert_eq!(fixes, [Kind::FontsNotActive, Kind::FontFailsTrust]);
    keys(&mut app, &["Up", "Enter"]);
    assert_eq!(app.take_fix(), Some(Fix::new(Kind::FontsNotActive)));
    assert_eq!(app.node(), "fonts", "the fix starts from the tab");
    // the font's fix names the font, which it highlights on the Fonts tab
    keys(&mut app, &["Alt-P", "Down", "Enter"]);
    assert_eq!(
        app.take_fix(),
        Some(Fix::with(Kind::FontFailsTrust, "NotoColorEmoji.ttf"))
    );
}

// File › New….

/// Opens File › New… and types `name` over the hostname it offers.
fn new_named(app: &mut App, name: &str) {
    keys(app, &["Alt-F", "n"]);
    for _ in 0..70 {
        press(app, plain(Code::Backspace));
    }
    typed(app, name);
}

#[test]
fn new_starts_from_what_is_saved_or_from_vtium_s_defaults() {
    for machine in Machine::BOTH {
        let (mut app, ..) = app(machine);
        let was = app.shared().document().name().to_owned();
        let installed = app.shared().document().installed().text.clone();
        new_named(&mut app, "kiosk-test");
        assert_eq!(app.node(), "any.new");
        press(&mut app, plain(Code::Enter));
        let doc = app.shared().document();
        assert_eq!(doc.name(), "kiosk-test");
        assert_eq!(Some(doc.text().to_owned()), installed, "from what is saved");
        assert_eq!(doc.count(), 0);
        assert!(message(&app).is_some_and(|m| m.contains(&was)));

        new_named(&mut app, "fresh");
        keys(&mut app, &["Down", "Down", "Enter"]);
        let doc = app.shared().document();
        assert_eq!(doc.name(), "fresh");
        assert!(doc.text().contains("[look default]"), "{}", doc.text());
        assert!(
            doc.count() > 0,
            "the defaults count against the installed file"
        );
    }
}

#[test]
fn new_writes_the_draft_so_open_lists_it_and_switching_away_keeps_it() {
    for machine in Machine::BOTH {
        let (mut app, ..) = app(machine);
        let was = app.shared().document().name().to_owned();
        new_named(&mut app, "kiosk-test");
        keys(&mut app, &["Down", "Down", "Enter"]);
        assert_eq!(app.shared().document().name(), "kiosk-test");
        let made = app.shared().document().content().clone();
        let desk = app.shared().documents.desk();
        let names = desk.configurations().expect("the configurations");
        assert!(names.iter().any(|n| n == "kiosk-test"), "{names:?}");
        // switching away and back opens the draft, which holds what New made
        assert_eq!(desk.read("kiosk-test"), Ok(Some(made)));
        keys(&mut app, &["Alt-F", "o"]);
        let screen = text(&app);
        assert!(screen.contains("✓ kiosk-test"), "{screen}");
        assert!(screen.contains(&was), "{screen}");
    }
}

#[test]
fn new_refuses_a_name_another_configuration_has() {
    let (mut app, ..) = app(Machine::Large);
    new_named(&mut app, "lab-03");
    press(&mut app, plain(Code::Enter));
    assert_eq!(app.node(), "any.new");
    assert_eq!(app.shared().document().name(), "lab");
    assert!(text(&app).contains(&words::taken("lab-03")));
    press(&mut app, plain(Code::Escape));
    assert_eq!(app.node(), "fonts");
}

// File › Open › and Manage configurations….

#[test]
fn file_open_opens_the_one_chosen_and_keeps_the_one_open() {
    let (mut app, ..) = app(Machine::Large);
    keys(&mut app, &["Alt-F", "o", "Enter"]);
    assert_eq!(app.shared().document().name(), "lab", "lab is open already");
    assert_eq!(message(&app), None);
    keys(&mut app, &["Alt-F", "o", "Down", "Enter"]);
    assert_eq!(app.shared().document().name(), "lab-01");
    assert_eq!(app.node(), "fonts", "the menu closed");
    assert_eq!(
        message(&app).as_deref(),
        Some(words::opened("lab-01", "lab", 1).as_str())
    );
    keys(&mut app, &["Alt-F", "o"]);
    assert!(text(&app).contains("✓ lab-01"), "the one open is marked");
}

/// Opens Manage configurations…, the last entry of File › Open ›.
fn manage(app: &mut App) {
    keys(app, &["Alt-F", "o", "Up", "Enter"]);
    assert_eq!(app.node(), "any.menu.file.manage");
}

#[test]
fn manage_never_deletes_the_open_configuration_and_never_touches_etc() {
    for machine in Machine::BOTH {
        let (mut app, ..) = app(machine);
        let open = app.shared().document().name().to_owned();
        let installed = app.shared().document().installed().clone();
        let kept = app.shared().documents.desk().configurations();
        manage(&mut app);
        let Some(Sheet::Manage(m)) = top(&app) else {
            panic!("the sheet is open");
        };
        assert_eq!(m.highlighted().map(|k| k.name.clone()), Some(open.clone()));
        for key in ["d", "Delete"] {
            keys(&mut app, &[key]);
            assert_eq!(app.node(), "any.menu.file.manage", "{key} asks nothing");
            // the note's first sentence, which the sheet's width shows whole
            let note = vtium_config_core::document::desk::words::open_now(&open);
            let (why, _) = note.split_once(". ").expect("two sentences");
            assert!(text(&app).contains(why), "{key}");
        }
        assert_eq!(app.shared().documents.desk().configurations(), kept);
        if machine == Machine::Large {
            keys(&mut app, &["Down", "d"]);
            assert_eq!(app.node(), "any.question.confirm");
            let asked = text(&app);
            assert!(
                (0..4).any(|n| asked.contains(&words::delete("lab-01", n))),
                "{asked}"
            );
            press(&mut app, Key::char('y'));
            assert_eq!(app.node(), "any.menu.file.manage", "the sheet stays");
            let names = app
                .shared()
                .documents
                .desk()
                .configurations()
                .expect("the desk");
            assert!(!names.iter().any(|n| n == "lab-01"), "{names:?}");
            assert_eq!(names.len(), kept.as_ref().map_or(0, Vec::len) - 1);
            let Some(Sheet::Manage(m)) = top(&app) else {
                panic!("the sheet is open");
            };
            assert!(!m.kept().iter().any(|k| k.name == "lab-01"));
            assert_eq!(m.highlighted().map(|k| k.name.as_str()), Some("lab-02"));
            assert!(text(&app).contains("Deleted lab-01."), "{}", text(&app));
        }
        assert_eq!(app.shared().document().name(), open);
        assert_eq!(app.shared().document().installed(), &installed);
    }
}

#[test]
fn rename_renames_a_kept_configuration_and_the_open_one_on_the_desk() {
    let (mut app, ..) = app(Machine::Large);
    manage(&mut app);
    keys(&mut app, &["Down", "F2"]);
    typed(&mut app, "-old");
    press(&mut app, plain(Code::Enter));
    let names = app
        .shared()
        .documents
        .desk()
        .configurations()
        .expect("the desk");
    assert!(names.iter().any(|n| n == "lab-01-old"), "{names:?}");
    assert!(!names.iter().any(|n| n == "lab-01"), "{names:?}");
    let Some(Sheet::Manage(m)) = top(&app) else {
        panic!("the sheet is open");
    };
    assert_eq!(m.highlighted().map(|k| k.name.as_str()), Some("lab-01-old"));
    assert!(
        text(&app).contains("Renamed lab-01 to lab-01-old."),
        "{}",
        text(&app)
    );

    // the open one: the document and the top row take the new name
    keys(&mut app, &["Home"]);
    let Some(Sheet::Manage(m)) = top(&app) else {
        panic!("the sheet is open");
    };
    let up = m
        .kept()
        .iter()
        .position(|k| k.name == "lab")
        .expect("lab is listed");
    let at = m
        .kept()
        .iter()
        .position(|k| Some(k) == m.highlighted())
        .expect("a highlight");
    for _ in up..at {
        press(&mut app, plain(Code::Up));
    }
    press(&mut app, plain(Code::F(2)));
    typed(&mut app, "-main");
    press(&mut app, plain(Code::Enter));
    assert_eq!(app.shared().document().name(), "lab-main");
    let names = app
        .shared()
        .documents
        .desk()
        .configurations()
        .expect("the desk");
    assert!(names.iter().any(|n| n == "lab-main") && !names.iter().any(|n| n == "lab"));
    assert!(text(&app).contains("lab-main"), "the top row names it");
}

#[test]
fn manage_opens_the_highlighted_one_and_rename_refuses_a_name_in_use() {
    let (mut app, ..) = app(Machine::Large);
    manage(&mut app);
    keys(&mut app, &["Down", "F2"]);
    assert_eq!(app.node(), "any.menu.file.manage.typing");
    keys(&mut app, &["Backspace", "Backspace"]);
    typed(&mut app, "03");
    press(&mut app, plain(Code::Enter));
    assert!(text(&app).contains("lab-03 is taken"), "{}", text(&app));
    keys(&mut app, &["Esc", "Enter"]);
    assert_eq!(app.shared().document().name(), "lab-01");
    assert!(app.nav().sheets().is_empty());
}

// The screens.

/// Draws the screen that `setup` reaches on both machines at both sizes,
/// checks that each row is the screen's width, that no mark is carried by
/// color alone and that `musts` show, and compares the four with the
/// snapshot `name`.
fn screens(name: &str, setup: &dyn Fn(&mut App), musts: &[&str]) {
    let mut out = String::new();
    for machine in Machine::BOTH {
        for size in SIZES {
            let (mut color, ..) = app_in(machine, size, true);
            setup(&mut color);
            let (mut mono, ..) = app_in(machine, size, false);
            setup(&mut mono);
            let (color, mono) = (draw(&color), draw(&mono));
            check(name, machine, size, &color, &mono, musts, &mut out);
        }
    }
    common::snapshot(name, &out);
}

fn check(
    name: &str,
    machine: Machine,
    size: (u16, u16),
    color: &Buffer,
    mono: &Buffer,
    musts: &[&str],
    out: &mut String,
) {
    let what = format!("{name} on {} at {}×{}", machine.name(), size.0, size.1);
    common::rows_fit(color, &what);
    common::marks_survive_without_color(color, mono, &what);
    let screen = common::rows(color).join("\n");
    for must in musts {
        assert!(
            screen.contains(must),
            "{what}: {must:?} is missing:\n{screen}"
        );
    }
    out.push_str(&format!("== {what}\n"));
    out.push_str(&common::snapshot_text(color));
}

#[test]
fn f1_s_list_of_keys_at_both_sizes_with_both_fixtures() {
    screens(
        "sheets-about-keys",
        &|app| {
            press(app, plain(Code::F(1)));
        },
        &["Keys of Fonts", "[Esc] Close"],
    );
}

#[test]
fn f1_s_full_text_at_both_sizes_with_both_fixtures() {
    screens(
        "sheets-about-text",
        &|app| {
            keys(app, &["Down", "F1"]);
        },
        &["Fonts", "It covers Latin", "[Esc] Close"],
    );
}

#[test]
fn find_at_both_sizes_with_both_fixtures() {
    screens(
        "sheets-find",
        &|app| {
            press(app, Key::ctrl('f'));
            typed(app, "*mono");
        },
        &["Find *mono", "Cullet Mono", "found in Fonts", "[Enter] Go"],
    );
}

#[test]
fn find_with_nothing_typed_at_both_sizes_with_both_fixtures() {
    screens(
        "sheets-find-empty",
        &|app| {
            press(app, Key::ctrl('f'));
        },
        &["Find searches the names in Fonts and Flow.", "[Esc] Close"],
    );
}

#[test]
fn the_problems_screen_with_none_at_both_sizes_with_both_fixtures() {
    screens(
        "sheets-problems-none",
        &|app| {
            press(app, Key::alt('p'));
        },
        &["Problems", words::NOT_CHECKED, "[Esc] Close"],
    );
}

#[test]
fn the_problems_screen_in_its_order_at_both_sizes() {
    let mut out = String::new();
    for size in SIZES {
        let draw_it = |color: bool| {
            let area = Rect::new(0, 0, size.0, size.1);
            let regions = Regions::of(
                area,
                Options {
                    search_rows: 0,
                    message: 0,
                },
            );
            let mut list = vec![inactive_fonts(1)];
            list.extend(three());
            let sheet = Sheet::Problems(Problems::new(list));
            let mut buf = Buffer::empty(area);
            sheet.draw(&mut buf, &sheet.place(&regions), color);
            buf
        };
        let (color, mono) = (draw_it(true), draw_it(false));
        check(
            "sheets-problems",
            Machine::Map,
            size,
            &color,
            &mono,
            &[
                "1 stops Save",
                words::STOP_HEADING,
                words::WARN_HEADING,
                &format!("[f] {}", Kind::ConfLine.label()),
            ],
            &mut out,
        );
    }
    common::snapshot("sheets-problems", &out);
}

#[test]
fn file_new_at_both_sizes_with_both_fixtures() {
    screens(
        "sheets-new",
        &|app| {
            new_named(app, "kiosk-test");
            press(app, plain(Code::Down));
        },
        &[
            words::NEW_TITLE,
            "kiosk-test",
            words::FROM_SAVED,
            "[Enter] Make",
        ],
    );
}

#[test]
fn manage_configurations_at_both_sizes_with_both_fixtures() {
    // the start of the note on the open configuration, before its name
    let note = vtium_config_core::document::desk::words::open_now("\0");
    let (refused, _) = note.split_once('\0').expect("the name's place");
    screens(
        "sheets-manage",
        &|app| {
            manage(app);
            keys(app, &["d"]);
        },
        &[
            words::MANAGE_TITLE,
            words::OPEN_NOW,
            refused,
            "[Del] Delete…",
        ],
    );
}

#[test]
fn manage_s_rename_at_both_sizes_with_both_fixtures() {
    screens(
        "sheets-manage-rename",
        &|app| {
            manage(app);
            keys(app, &["F2"]);
            typed(app, "-2026");
        },
        &["-2026_", "[Enter] Keep", "[Esc] Cancel"],
    );
}

#[test]
fn manage_s_delete_question_at_both_sizes() {
    let mut out = String::new();
    for size in SIZES {
        let reach = |app: &mut App| {
            manage(app);
            keys(app, &["Down", "Delete"]);
        };
        let (mut color, ..) = app_in(Machine::Large, size, true);
        reach(&mut color);
        let (mut mono, ..) = app_in(Machine::Large, size, false);
        reach(&mut mono);
        check(
            "sheets-manage-delete",
            Machine::Large,
            size,
            &draw(&color),
            &draw(&mono),
            &[&words::delete("lab-01", 1), "[y] Yes"],
            &mut out,
        );
    }
    common::snapshot("sheets-manage-delete", &out);
}
