//! The font helper's steps, as the shell asks for them and takes their
//! answers: the character cell, then the picture, which shows at its place
//! with the cells under it left alone by each frame; a picture that comes
//! after the highlight moved on, which is not shown; a failed step, whose
//! line goes on the message row; the summary for a terminal that shows no
//! pictures; the descriptions of the fonts found, which reach the Fonts
//! tab; and the loop, which goes on reading keys while a picture is drawn
//! and draws the TUI's own screen into the shot.
//!
//! References:
//! - ADR-1201 D4: the picture of the console with the change applied, drawn by the font helper while the TUI goes on reading keys.
//! - ADR-1206 D2: the loop alone asks the font helper, and update takes each answer as a message.
//! - ADR-1206 D5, "ratatui draws what changed": the cells under a kitty graphics picture are marked to skip.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Duration;
use vtium_config_core::discover::Update;

use ratatui_core::backend::TestBackend;
use ratatui_core::buffer::CellDiffOption;
use ratatui_core::layout::Rect;
use ratatui_core::terminal::{Frame, Terminal};
use vtium_config_core::document::Document;
use vtium_config_core::fixture;
use vtium_config_core::flowmodel::Present;
use vtium_config_core::preview::{self, Cell, Covered, Place, Previewed, Shows, TextArea};
use vtium_config_core::specimen::{Picture, Shot, Sources, Summary};
use vtium_config_core::ui::{Action, Command, Effect, Live, Shared};
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{App, Event, Size};
use vtium_config_tui::live::machine::{Back, Helped, Machine as Desk, Ready};
use vtium_config_tui::port::{self, Port, Wake};
use vtium_config_tui::view;
use vtium_config_widgets::keys::{Code, Reply};
use vtium_config_widgets::roles::Role;
use vtium_config_widgets::tab::Tab;

use common::{Machine, SIZES, plain, press, text};

/// Where the stand-in Fonts tab previews, inside its viewer.
const PLACE: Place = Place::new(2, 3, 40, 10);

/// A Fonts tab that previews the font the test names, as the console's
/// screen drawn in it, and writes the family of the first font found, so
/// a test sees what the font helper said of it.
struct Previewing {
    font: Rc<RefCell<&'static str>>,
    /// The rows of each action the tab was handed.
    log: Rc<RefCell<Vec<&'static str>>>,
}

impl Tab<Shared, Action, Command> for Previewing {
    fn name(&self) -> &'static str {
        "Fonts"
    }
    fn letter(&self) -> char {
        'n'
    }
    fn node(&self) -> &'static str {
        "fonts"
    }
    fn draw(&self, shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
        let family = shared
            .found
            .fonts
            .files()
            .first()
            .and_then(|f| f.family())
            .unwrap_or("not described");
        let style = Role::Row.style(false).cell();
        frame.buffer_mut().set_stringn(
            area.x,
            area.y,
            format!("first font: {family}"),
            usize::from(area.width),
            style,
        );
    }
    fn update(&mut self, _shared: &Shared, action: Action) -> Vec<Command> {
        self.log.borrow_mut().push(action.row);
        Vec::new()
    }
    fn preview<'a>(&self, _shared: &'a Shared) -> Option<Previewed<'a>> {
        Some(Previewed {
            article: Default::default(),
            font: Some((*self.font.borrow()).to_owned()),
            shows: Shows::Font { detail: false },
            in_document: None,
            place: Some(PLACE),
        })
    }
}

/// An App over the stand-in Fonts tab, the font the tab previews, and the
/// rows of each action the tab was handed.
type Opened = (
    App,
    Rc<RefCell<&'static str>>,
    Rc<RefCell<Vec<&'static str>>>,
);

/// The App on `machine` at `size`, in another terminal that shows
/// pictures where `graphics` says so, its Fonts tab previewing the
/// built-in font;
/// the font the tab previews, and the tab's log.
fn app(machine: Machine, (cols, rows): (u16, u16), graphics: bool) -> Opened {
    let mut shared = machine.shared();
    shared.console.live = Live::NotVtium;
    shared.console.graphics = graphics;
    app_on(shared, (cols, rows))
}

fn app_on(shared: Shared, (cols, rows): (u16, u16)) -> Opened {
    let font = Rc::new(RefCell::new("vtium-builtin"));
    let log = Rc::default();
    let tabs: Vec<BoxTab> = vec![Box::new(Previewing {
        font: Rc::clone(&font),
        log: Rc::clone(&log),
    })];
    let app = App::new(tabs, shared, Size::grid(cols, rows), true);
    (app, font, log)
}

/// The built-in font's character cell at 16 pixels.
const CELL: Cell = Cell {
    width: 8,
    height: 16,
};

/// A picture of one pixel.
fn pixel() -> Picture {
    Picture {
        width: 1,
        height: 1,
        rgba: vec![1, 2, 3, 255],
    }
}

/// What the App asks after the first key: the built-in font's cell, at the height
/// the density gives the document's size.
fn asked_cell(app: &mut App) -> (String, u32) {
    let effects = press(app, plain(Code::Down));
    let [Effect::Cell { font, height, .. }] = effects.as_slice() else {
        panic!("the preview asks for the cell first: {effects:?}");
    };
    assert!(app.shared().pictures.drawing);
    (font.clone(), *height)
}

/// The picture of vtium-config's own screen that the cell asks for.
fn asked_picture(app: &mut App, font: String, height: u32) -> Shot {
    let effects = app.event(Event::Helped(Helped::Celled {
        font,
        height,
        cell: Ok((CELL, 16)),
    }));
    let [Effect::ScreenPicture(shot)] = effects.as_slice() else {
        panic!("the cell asks for the picture of the screen: {effects:?}");
    };
    shot.clone()
}

#[test]
fn the_preview_asks_for_the_cell_then_the_picture_and_shows_it_at_its_place() {
    for machine in Machine::BOTH {
        for size in SIZES {
            let what = format!("{} at {size:?}", machine.name());
            let (mut app, _, _) = app(machine, size, true);
            let (font, height) = asked_cell(&mut app);
            assert_eq!(font, "vtium-builtin", "{what}");
            let shot = asked_picture(&mut app, font, height);
            // no display is connected, so the cell is counted on the
            // assumed 640×480
            assert_eq!(shot.grid, (80, 30), "{what}");
            assert_eq!(shot.cell, CELL, "{what}");
            let effects = app.event(Event::Helped(Helped::Pictured(Ok(pixel()))));
            assert_eq!(
                effects,
                [Effect::Write(
                    b"\x1b[4;3H\x1b_Ga=T,f=32,t=d,i=1201,s=1,v=1,C=1,q=2,m=0;AQID/w==\x1b\\"
                        .to_vec()
                )],
                "{what}: the picture shows at the place's top left"
            );
            let pictures = &app.shared().pictures;
            assert!(!pictures.drawing, "{what}: the next can be asked for");
            assert_eq!(
                pictures.shown,
                Some(Covered {
                    row: 3,
                    col: 2,
                    cols: 1,
                    rows: 1
                }),
                "{what}"
            );
            // the frame writes nothing over the picture's cell
            let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).expect("a terminal");
            let frame = terminal.draw(|f| view::draw(&app, f)).expect("a frame");
            let skips = |x, y| frame.buffer[(x, y)].diff_option == CellDiffOption::Skip;
            assert!(skips(2, 3), "{what}");
            assert!(!skips(3, 3) && !skips(2, 4) && !skips(1, 3), "{what}");
        }
    }
}

#[test]
fn a_picture_that_comes_after_the_highlight_moved_on_is_not_shown() {
    for machine in Machine::BOTH {
        let (mut app, previewed, _) = app(machine, (100, 30), true);
        let (font, height) = asked_cell(&mut app);
        asked_picture(&mut app, font, height);
        // a font set the machine installs, which the font helper reads
        let other = match machine {
            Machine::Map => "proof",
            Machine::Large => "set-00",
        };
        *previewed.borrow_mut() = other;
        let effects = app.event(Event::Helped(Helped::Pictured(Ok(pixel()))));
        assert!(
            matches!(effects.as_slice(), [Effect::Cell { font, .. }] if font == other),
            "{}: the picture of the built-in font is not shown, and {other}'s cell is asked for: {effects:?}",
            machine.name()
        );
        assert_eq!(app.shared().pictures.shown, None);
    }
}

#[test]
fn a_picture_on_the_screen_is_deleted_once_a_sheet_covers_it() {
    let (mut app, _, _) = app(Machine::Map, (100, 30), true);
    let (font, height) = asked_cell(&mut app);
    asked_picture(&mut app, font, height);
    app.event(Event::Helped(Helped::Pictured(Ok(pixel()))));
    let effects = press(&mut app, plain(Code::F(1)));
    assert_eq!(
        effects,
        [Effect::Write(b"\x1b_Ga=d,d=I,i=1201,q=2\x1b\\".to_vec())]
    );
    assert_eq!(app.shared().pictures.shown, None);
    // closing the sheet asks for the picture again
    let effects = press(&mut app, plain(Code::Escape));
    assert!(
        matches!(effects.as_slice(), [Effect::Cell { .. }]),
        "{effects:?}"
    );
}

#[test]
fn a_step_that_fails_says_why_on_the_message_row() {
    for machine in Machine::BOTH {
        for size in SIZES {
            let (mut app, _, _) = app(machine, size, true);
            let (font, height) = asked_cell(&mut app);
            let effects = app.event(Event::Helped(Helped::Celled {
                font,
                height,
                cell: Err("the font helper stopped".to_owned()),
            }));
            assert_eq!(effects, []);
            assert!(!app.shared().pictures.drawing);
            let screen = text(&app);
            assert!(
                screen.contains("No picture of the console: the font helper stopped"),
                "{} at {size:?}:\n{screen}",
                machine.name()
            );
        }
    }
}

#[test]
fn a_terminal_that_shows_no_pictures_gets_the_summary_s_line() {
    for machine in Machine::BOTH {
        let (mut app, _, _) = app(machine, (100, 30), false);
        let effects = press(&mut app, plain(Code::Down));
        let [Effect::Summary { font, height }] = effects.as_slice() else {
            panic!("the preview asks for the summary: {effects:?}");
        };
        let summary = Summary {
            cell: CELL,
            grid: Some((80, 30)),
            covered: 40,
            of: 51,
            script: None,
        };
        let effects = app.event(Event::Helped(Helped::Summarized {
            font: font.clone(),
            height: *height,
            summary: Ok(summary),
        }));
        assert_eq!(effects, []);
        assert!(!app.shared().pictures.drawing);
        let facts = app.facts();
        let tab = app.tabs().first().expect("the Fonts tab");
        let previewed = tab.preview(app.shared()).expect("a preview");
        let line = previewed
            .on(app.shared(), &facts)
            .line(&app.shared().pictures)
            .expect("a line");
        // the line says what the font can show, and F1 the grid too
        assert!(
            line.line.starts_with("This terminal shows no pictures")
                && line.line.contains("40 of the 51")
                && line
                    .more
                    .as_deref()
                    .is_some_and(|m| m.contains("80×30 characters")),
            "{}: {line:?}",
            machine.name()
        );
    }
}

/// The line beside the preview, which the open tab draws, follows each
/// step of the pictures, and stays as it was while a sheet covers the tab.
#[test]
fn the_line_beside_the_preview_follows_each_step_and_stays_under_a_sheet() {
    for machine in Machine::BOTH {
        let (mut app, _, _) = app(machine, (100, 30), false);
        let effects = press(&mut app, plain(Code::Down));
        assert_eq!(
            app.shared().pictures.line.as_ref().map(|l| l.line.as_str()),
            Some("This terminal shows no pictures."),
            "{}: the line before the summary comes",
            machine.name()
        );
        let [Effect::Summary { font, height }] = effects.as_slice() else {
            panic!("the preview asks for the summary: {effects:?}");
        };
        let summary = Summary {
            cell: CELL,
            grid: Some((80, 30)),
            covered: 40,
            of: 51,
            script: None,
        };
        app.event(Event::Helped(Helped::Summarized {
            font: font.clone(),
            height: *height,
            summary: Ok(summary),
        }));
        let said = app.shared().pictures.line.clone().expect("a line");
        assert!(
            said.more
                .as_deref()
                .is_some_and(|m| m.contains("80×30 characters")),
            "{said:?}"
        );
        press(&mut app, plain(Code::F(1)));
        assert_eq!(app.node(), "any.about");
        assert_eq!(app.shared().pictures.line.as_ref(), Some(&said));
        press(&mut app, plain(Code::Escape));
        assert_eq!(app.shared().pictures.line.as_ref(), Some(&said));
    }
}

#[test]
fn the_descriptions_of_the_fonts_found_reach_the_fonts_tab() {
    for (machine, fonts) in [
        (Machine::Map, fixture::found::padnoir_fonts()),
        (Machine::Large, fixture::found::large_fonts()),
    ] {
        // the font helper's answers are those the fixture describes its
        // fonts with
        let described = machine.shared().found.fonts;
        let mut shared = machine.shared();
        shared.found.fonts = fonts;
        let (mut app, _, _) = app_on(shared, (100, 30));
        app.event(Event::Resize(app.size()));
        assert!(text(&app).contains("first font: not described"));
        // once the terminal is known, the font helper is asked about every
        // font found
        let effects = app.event(Event::Timeout);
        let asked = effects
            .iter()
            .find_map(|e| match e {
                Effect::Describe(paths) => Some(paths.clone()),
                _ => None,
            })
            .expect("the fonts found are described");
        assert_eq!(asked.paths.len(), app.shared().found.fonts.files().len());
        let answers = asked
            .paths
            .iter()
            .filter_map(|p| Some((p.clone(), described.file(p)?.described.clone()?)))
            .collect();
        app.event(Event::Helped(Helped::Described(Update::Rows(
            asked.attempt,
            answers,
        ))));
        let family = described.files()[0].family().expect("a family");
        let screen = text(&app);
        assert!(
            screen.contains(&format!("first font: {family}")),
            "{}:\n{screen}",
            machine.name()
        );
        assert_eq!(app.shared().found.fonts.waiting().count(), 0);
    }
}

/// `[F5]` on the Fonts tab reads the fonts again: it asks the font helper
/// about every font file again, so a file a package upgrade replaced is
/// described anew, while each font keeps its description on screen until
/// the answer comes, and it reads the batch again and says what came and
/// went.
#[test]
fn f5_on_the_fonts_tab_asks_about_every_font_again_and_keeps_what_shows() {
    let described = Machine::Map.shared().found.fonts;
    let mut shared = Machine::Map.shared();
    shared.found.fonts = fixture::found::padnoir_fonts();
    let (mut app, _, _) = app_on(shared, (100, 30));
    app.event(Event::Resize(app.size()));
    let effects = app.event(Event::Timeout);
    let asked = effects
        .iter()
        .find_map(|e| match e {
            Effect::Describe(paths) => Some(paths.clone()),
            _ => None,
        })
        .expect("the fonts found are described");
    let greeting = |attempt, revision| {
        Event::Helped(Helped::Described(Update::Greeting(
            attempt,
            Ok(vtium_config_core::discover::Pair {
                protocol: 1,
                revision,
            }),
        )))
    };
    app.event(greeting(asked.attempt, 1));
    let answers = asked
        .paths
        .iter()
        .filter_map(|p| Some((p.clone(), described.file(p)?.described.clone()?)))
        .collect();
    app.event(Event::Helped(Helped::Described(Update::Rows(
        asked.attempt,
        answers,
    ))));
    press(&mut app, plain(Code::Char('1')));
    assert_eq!(app.node(), "fonts");
    let shown = text(&app);
    let effects = press(&mut app, plain(Code::F(5)));
    let [
        Effect::Desk(vtium_config_core::ui::Op::Fonts),
        Effect::Describe(next),
    ] = effects.as_slice()
    else {
        panic!("{effects:?}")
    };
    assert_eq!(next.paths, asked.paths);
    assert_ne!(next.attempt, asked.attempt);
    app.event(Event::Helped(Helped::Described(Update::Rows(
        asked.attempt,
        vec![(
            asked.paths[0].clone(),
            vtium_config_core::discover::Described::Unknown("late".into()),
        )],
    ))));
    assert_eq!(app.shared().found.fonts.waiting().count(), 0);
    assert_eq!(
        app.shared().message.as_ref().map(|m| m.line.as_str()),
        Some(
            vtium_config_tui::live::words::fonts_read(0, 0)
                .line
                .as_str()
        )
    );
    let family = described.files()[0].family().expect("a family");
    assert!(
        text(&app).contains(&format!("first font: {family}")),
        "{shown}"
    );
    app.event(greeting(asked.attempt, 2));
    assert_eq!(
        app.shared().found.fonts.waiting().count(),
        0,
        "a late greeting"
    );
    app.event(greeting(next.attempt, 2));
    assert_eq!(
        app.shared().found.fonts.waiting().count(),
        asked.paths.len()
    );
    assert!(text(&app).contains("first font: not described"));
}

#[test]
fn the_sources_each_font_set_lacks_go_into_the_shared_state() {
    let (mut app, _, _) = app(Machine::Map, (100, 30), true);
    let found =
        Sources::Unknown(vtium_config_core::commands::words::HELPER_DID_NOT_ANSWER.to_owned());
    app.event(Event::Helped(Helped::Sourced(vec![(
        "proof".to_owned(),
        found.clone(),
    )])));
    assert_eq!(app.shared().sources.get("proof"), Some(&found));
}

/// A machine whose font helper answers the cell at once, and holds the
/// picture until the terminal releases it.
struct Slow {
    held: Rc<RefCell<Option<(Back, Shot)>>>,
}

impl Desk for Slow {
    fn devices(&mut self) -> Option<Present> {
        None
    }
    fn ready_font(&mut self, _source: &std::path::Path) -> Result<Ready, String> {
        Err("no".to_owned())
    }
    fn cell(
        &mut self,
        font: String,
        _draft: Option<std::sync::Arc<str>>,
        height: u32,
        back: &Back,
    ) {
        back.send(Helped::Celled {
            font,
            height,
            cell: Ok((CELL, 16)),
        });
    }
    fn picture(&mut self, shot: Shot, back: &Back) {
        *self.held.borrow_mut() = Some((back.clone(), shot));
    }
    fn facts(&mut self, _document: &Document) -> Option<preview::Machine> {
        Some(preview::Machine {
            display: Some((1280, 720)),
            ..preview::Machine::default()
        })
    }
}

/// A terminal that plays keys, then sends the held picture's answer and
/// wakes the loop for it, counting the keys the tab took before it.
struct Keys {
    wakes: VecDeque<Option<Vec<Wake>>>,
    held: Rc<RefCell<Option<(Back, Shot)>>>,
    log: Rc<RefCell<Vec<&'static str>>>,
    /// The keys the tab took before the picture came, and the shot.
    before: Option<(usize, Shot)>,
    written: Vec<u8>,
}

impl Port for Keys {
    fn size(&mut self) -> Size {
        Size::grid(100, 30)
    }
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.written.extend_from_slice(bytes);
        Ok(())
    }
    fn arm(&mut self, _after: Duration) {}
    fn wait(&mut self) -> std::io::Result<Vec<Wake>> {
        match self.wakes.pop_front() {
            Some(Some(wakes)) => Ok(wakes),
            // the font helper finishes the picture
            Some(None) => {
                let (back, shot) = self.held.borrow_mut().take().expect("a picture drawing");
                self.before = Some((self.log.borrow().len(), shot));
                back.send(Helped::Pictured(Ok(pixel())));
                Ok(vec![Wake::Helped])
            }
            None => Ok(vec![Wake::Signal(1)]),
        }
    }
    fn step_aside(
        &mut self,
        aside: &mut dyn FnMut() -> std::io::Result<()>,
    ) -> std::io::Result<()> {
        aside()
    }
}

#[test]
fn the_loop_goes_on_reading_keys_while_a_picture_is_drawn() {
    let (app, _, log) = app_on(Machine::Map.shared(), (100, 30));
    let held = Rc::default();
    let down = || Some(vec![Wake::Bytes(b"\x1b[B".to_vec())]);
    let mut port = Keys {
        // the answers at start of a terminal that shows pictures, three
        // keys, the picture, a key
        wakes: VecDeque::from([
            Some(vec![Wake::Bytes(
                b"\x1b_Gi=31;OK\x1b\\\x1b[?62;4c".to_vec(),
            )]),
            down(),
            down(),
            down(),
            None,
            down(),
        ]),
        held: Rc::clone(&held),
        log: Rc::clone(&log),
        before: None,
        written: Vec::new(),
    };
    let mut machine = Slow { held };
    port::drive_on(&mut port, &mut machine, app).expect("the loop runs");
    let (keys, shot) = port.before.expect("the picture was asked for and came");
    assert_eq!(
        keys, 3,
        "the three keys were read while the picture was drawn"
    );
    assert_eq!(log.borrow().len(), 4);
    // the machine's display reached the previews, and the loop drew the
    // TUI's own screen at the shot's grid into the shot
    assert_eq!(shot.display, (1280, 720));
    assert_eq!(shot.grid, (160, 45));
    assert_eq!(shot.screen.len(), 45);
    let top: String = shot
        .screen
        .first()
        .map(|row| row.iter().map(|s| s.text.as_str()).collect())
        .unwrap_or_default();
    assert!(top.contains("Fonts"), "{top}");
    let shows = b"\x1b[4;3H\x1b_Ga=T,f=32,t=d,i=1201,s=1,v=1";
    assert!(
        common::at(&port.written, shows).is_some(),
        "the picture is shown"
    );
}

/// A Fonts tab that previews nothing.
struct Still;

impl Tab<Shared, Action, Command> for Still {
    fn name(&self) -> &'static str {
        "Fonts"
    }
    fn letter(&self) -> char {
        'n'
    }
    fn node(&self) -> &'static str {
        "fonts"
    }
    fn draw(&self, _shared: &Shared, _frame: &mut Frame<'_>, _area: Rect) {}
    fn update(&mut self, _shared: &Shared, _action: Action) -> Vec<Command> {
        Vec::new()
    }
}

/// An Effects tab that places its preview in the viewer it was last drawn
/// in, as the six tabs do, so before its first frame it previews nowhere.
struct Placing {
    viewer: std::cell::Cell<Option<Rect>>,
}

impl Tab<Shared, Action, Command> for Placing {
    fn name(&self) -> &'static str {
        "Effects"
    }
    fn letter(&self) -> char {
        'e'
    }
    fn node(&self) -> &'static str {
        "effects"
    }
    fn draw(&self, _shared: &Shared, _frame: &mut Frame<'_>, area: Rect) {
        self.viewer.set(Some(area));
    }
    fn update(&mut self, _shared: &Shared, _action: Action) -> Vec<Command> {
        Vec::new()
    }
    fn preview<'a>(&self, _shared: &'a Shared) -> Option<Previewed<'a>> {
        Some(Previewed {
            article: Default::default(),
            font: Some("vtium-builtin".to_owned()),
            shows: Shows::Font { detail: false },
            in_document: None,
            place: self
                .viewer
                .get()
                .map(|v| Place::new(v.x, v.y, v.width / 2, v.height / 2)),
        })
    }
}

/// A machine that records each summary the loop asks of the font helper.
struct Summaries {
    asked: Rc<RefCell<Vec<(String, u32)>>>,
}

impl Desk for Summaries {
    fn devices(&mut self) -> Option<Present> {
        None
    }
    fn ready_font(&mut self, _source: &std::path::Path) -> Result<Ready, String> {
        Err("no".to_owned())
    }
    fn summary(&mut self, font: String, height: u32, _back: &Back) {
        self.asked.borrow_mut().push((font, height));
    }
}

/// The App over a Fonts tab that previews nothing and an Effects tab
/// that places its preview where it was last drawn, in another terminal
/// that shows no pictures.
fn placing_app() -> App {
    let mut shared = Machine::Map.shared();
    shared.console.live = Live::NotVtium;
    shared.console.graphics = false;
    let tabs: Vec<BoxTab> = vec![
        Box::new(Still),
        Box::new(Placing {
            viewer: std::cell::Cell::new(None),
        }),
    ];
    App::new(tabs, shared, Size::grid(100, 30), true)
}

/// A tab is laid out by the frame the loop draws after the key that opened
/// it, so the loop asks for its preview once that frame is drawn, before
/// the next key or any other event comes.
#[test]
fn the_loop_asks_for_a_tab_s_preview_once_the_frame_after_the_key_lays_it_out() {
    let mut app = placing_app();
    app.event(Event::Resize(Size::grid(100, 30)));
    let opened = press(&mut app, plain(Code::Char('2')));
    assert_eq!(app.node(), "effects");
    assert!(
        !opened.iter().any(|e| matches!(e, Effect::Summary { .. })),
        "before its first frame the tab previews nowhere: {opened:?}"
    );
    let asked = Rc::default();
    let mut machine = Summaries {
        asked: Rc::clone(&asked),
    };
    // the key that opens the tab, then the end of the run, whose own
    // event asks for nothing before the loop leaves
    let mut port = Keys {
        wakes: VecDeque::from([Some(vec![Wake::Bytes(b"2".to_vec())])]),
        held: Rc::default(),
        log: Rc::default(),
        before: None,
        written: Vec::new(),
    };
    port::drive_on(&mut port, &mut machine, placing_app()).expect("the loop runs");
    let asked = asked.borrow();
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(
        asked.first().map(|(f, _)| f.as_str()),
        Some("vtium-builtin")
    );
}

#[test]
fn a_vtium_console_s_text_area_and_the_machine_s_facts_reach_the_previews() {
    let (mut app, _, _) = app_on(Machine::Map.shared(), (100, 30));
    app.event(Event::Resize(app.size()));
    for reply in [
        Reply::Version("vtium(0.1.0)".into()),
        Reply::Font("vtium-builtin".into()),
        Reply::TextArea((800, 480)),
        Reply::Attributes,
    ] {
        app.event(Event::Reply(reply));
    }
    assert_eq!(
        app.facts().text_area,
        Some(TextArea {
            pixels: (800, 480),
            grid: (100, 30)
        })
    );
    let machine = preview::Machine {
        densities: Vec::new(),
        dpi: 150,
        locale: "ta_IN.UTF-8".to_owned(),
        display: Some((1280, 720)),
        head: Some("console".to_owned()),
    };
    app.event(Event::Facts(machine.clone()));
    assert_eq!(app.shared().machine, machine);
    let facts = app.facts();
    assert_eq!(
        (facts.dpi, facts.display, facts.locale.as_str()),
        (150, Some((1280, 720)), "ta_IN.UTF-8")
    );
}

/// The terminal's port wakes for an answer of the font helper sent from
/// another thread, and the answer does not count as the person going on:
/// the pause before a check still ends with nothing pending, and the next
/// wait hands the answer over.
#[test]
fn an_answer_of_the_font_helper_wakes_the_terminal_and_is_no_key() {
    let pty = common::Pty::open();
    let mut tty = pty.tty();
    let wake = tty.waker().expect("the terminal can be woken");
    std::thread::spawn(move || wake())
        .join()
        .expect("the answer's thread");
    assert!(
        !tty.pending(Duration::from_millis(50)).expect("a pause"),
        "an answer is not a key"
    );
    assert_eq!(tty.wait().expect("a wait"), [Wake::Helped]);
    pty.type_keys(b"q");
    assert!(tty.pending(Duration::from_millis(500)).expect("a pause"));
    assert_eq!(tty.wait().expect("a wait"), [Wake::Bytes(b"q".to_vec())]);
}

#[test]
fn a_scan_and_a_preview_announce_a_mismatch_only_once() {
    let (mut app, _, _) = app(Machine::Map, (100, 30), true);
    let why = vtium_config_core::words::NEWER_VTIUM;
    let fail = |attempt| {
        Event::Helped(Helped::Described(Update::Greeting(
            attempt,
            Err(vtium_config_core::specimen::PreviewError::Unavailable(
                why.to_owned(),
            )),
        )))
    };
    app.event(fail(app.description_attempt()));
    assert_eq!(
        app.shared().message.as_ref().map(|m| m.line.as_str()),
        Some(why)
    );
    press(&mut app, plain(Code::F(1)));
    press(&mut app, plain(Code::Escape));
    app.event(Event::Helped(Helped::Unavailable(why.to_owned())));
    app.event(fail(app.description_attempt()));
    assert_ne!(
        app.shared().message.as_ref().map(|m| m.line.as_str()),
        Some(why)
    );
}
