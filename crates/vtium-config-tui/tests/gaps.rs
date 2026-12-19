//! Behaviours of the old TUI that the rebuilt one keeps and that no other
//! test checked: the end of the wait at start after XTVERSION alone, Use
//! while the terminal is still being asked, Use of a look whose font set
//! or color scheme the draft adds or changes, a picture that replaces
//! another, the install of a font of your own that is installed already or
//! replaces another file, and the machine's own reading of a font of your
//! own.
//!
//! The App runs over the screen map's machine with two stand-in tabs of
//! this file's own, as tests/live.rs and tests/helper.rs drive it.
//!
//! References:
//! - ADR-1201 D4, "Finding out what the terminal is": the one-second wait and what the answers that came decide.
//! - The UI spec's rules on every screen, rule 4 (docs/design-notes/vtium-config/ui-spec/every-screen.md): Use draws only active resources and offers Save first.
//! - ADR-1205 D5, its note of 2026-11-28: the install of a font of your own, readied by the machine and copied by Save.
//! - ADR-1206 D5, "ratatui draws what changed": a picture's cells are left alone by each frame.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use common::{Machine, press};
use ratatui_core::layout::Rect;
use ratatui_core::terminal::Frame;
use vtium_config_core::apply::Placement;
use vtium_config_core::document::{Change as DocChange, ConfEdit, Edit, FontSetEdit, SchemeEdit};
use vtium_config_core::preview::{Cell, Place, Previewed, Shows};
use vtium_config_core::specimen::Picture;
use vtium_config_core::ui::{Action, Change, Command, Effect, Live, Message, Shared};
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{App, Event, Size};
use vtium_config_tui::live::machine::{self, Helped, Readied, Ready};
use vtium_config_tui::live::{WAIT, words as live_words};
use vtium_config_widgets::keys::{Code, Key, Reply};
use vtium_config_widgets::tab::Tab;

/// The font a vtium console in these tests draws at start.
const START: &str = "vtium-builtin";

/// The size the tests run at.
const MAP: (u16, u16) = (100, 30);

/// A Looks tab whose `u` uses the document's first look, and whose
/// preview is the font `font` names, in a place of its viewer.
struct Looks {
    font: Rc<RefCell<&'static str>>,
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
    fn draw(&self, _shared: &Shared, _frame: &mut Frame<'_>, _area: Rect) {}
    fn update(&mut self, shared: &Shared, action: Action) -> Vec<Command> {
        let flow =
            vtium_config_core::flowmodel::build(shared.document().text(), &shared.present, None);
        match (action.row, flow.looks.first()) {
            ("u.view.looks", Some(look)) => vec![Command::Change(Change::Use(look.name.clone()))],
            _ => Vec::new(),
        }
    }
    fn preview<'a>(&self, _shared: &'a Shared) -> Option<Previewed<'a>> {
        Some(Previewed {
            article: Default::default(),
            font: Some((*self.font.borrow()).to_owned()),
            shows: Shows::Font { detail: false },
            in_document: None,
            place: Some(Place::new(2, 3, 40, 10)),
        })
    }
}

/// The App over `shared`, with the stand-in Looks tab, and the font the
/// tab previews.
fn app_on(shared: Shared) -> (App, Rc<RefCell<&'static str>>) {
    let font = Rc::new(RefCell::new(START));
    let tabs: Vec<BoxTab> = vec![Box::new(Looks {
        font: Rc::clone(&font),
    })];
    let app = App::new(tabs, shared, Size::grid(MAP.0, MAP.1), true);
    (app, font)
}

fn reply(app: &mut App, reply: Reply) -> Vec<Effect> {
    app.event(Event::Reply(reply))
}

/// The App in a vtium console that draws [`START`], its questions at
/// start answered.
fn on_vtium(shared: Shared) -> App {
    let (mut app, _) = app_on(shared);
    app.event(Event::Resize(app.size()));
    reply(&mut app, Reply::Version("vtium(0.1.0)".into()));
    reply(&mut app, Reply::Font(START.into()));
    reply(&mut app, Reply::Attributes);
    assert_eq!(app.shared().console.live, Live::On);
    app
}

/// A terminal that answers XTVERSION as a vtium console and leaves the
/// rest of the questions at start unanswered, DA1 included, is settled
/// when the wait ends: a vtium console that names no font has
/// `allow-font-ops` off. The DA1 that comes after the wait changes
/// nothing, and reaches nobody.
#[test]
fn xtversion_alone_then_the_end_of_the_wait_settles_a_console_with_font_ops_off() {
    let (mut app, _) = app_on(common::console_shared(Machine::Map));
    let out = app.event(Event::Resize(app.size()));
    assert!(matches!(out.last(), Some(Effect::Wait(w)) if *w == WAIT));
    reply(&mut app, Reply::Version("vtium(0.1.0)".into()));
    assert_eq!(app.shared().console.live, Live::Asking);
    app.event(Event::Timeout);
    assert_eq!(app.shared().console.live, Live::OpsOff);
    assert!(!app.awaiting(), "the queries are forgotten");
    let late = reply(&mut app, Reply::Attributes);
    assert!(
        late.iter().all(|e| !matches!(e, Effect::Write(_))),
        "{late:?}"
    );
    assert_eq!(app.shared().console.live, Live::OpsOff);
    assert_eq!(app.shared().console.start_font, None);
}

/// `u` before the terminal has answered says that Use waits for the
/// answers, and sends nothing to the terminal.
#[test]
fn u_while_the_terminal_is_still_being_asked_says_so_and_sends_nothing() {
    let (mut app, _) = app_on(common::console_shared(Machine::Map));
    app.event(Event::Resize(app.size()));
    assert_eq!(app.shared().console.live, Live::Asking);
    let out = common::use_look(&mut app);
    assert!(
        out.iter()
            .all(|e| !matches!(e, Effect::Write(_) | Effect::Trial { .. })),
        "{out:?}"
    );
    assert!(!app.trying());
    assert_eq!(
        app.shared().message,
        live_words::off(Live::Asking),
        "the message line says why"
    );
}

/// Makes `edits` in the screen map's document as one change, with `look`
/// the name of its first look, then presses `u` on that look: Use sends
/// nothing and says `want`.
fn u_waits_for_save(edits: impl FnOnce(&str) -> Vec<Edit>, want: Message) {
    let mut shared = common::console_shared(Machine::Map);
    let flow = vtium_config_core::flowmodel::build(shared.document().text(), &shared.present, None);
    let look = flow.looks.first().expect("a look").name.clone();
    let done = shared.change(DocChange::new("drafted", Edit::All(edits(&look))));
    assert!(done.is_ok(), "{done:?}");
    let mut app = on_vtium(shared);
    let out = common::use_look(&mut app);
    assert!(
        out.iter()
            .all(|e| !matches!(e, Effect::Write(_) | Effect::Trial { .. })),
        "{out:?}"
    );
    assert!(!app.trying());
    assert_eq!(app.shared().message, Some(want));
}

/// The edits that give the look `look` the font set `draftset`, whose
/// lines are `lines`, which only the draft holds.
fn draft_set(look: &str, lines: String) -> Vec<Edit> {
    vec![
        Edit::FontSet {
            frit: "draftset".to_owned(),
            edit: FontSetEdit::Keep(lines),
        },
        Edit::Conf(vec![ConfEdit::LookKey {
            name: look.to_owned(),
            key: "font-name",
            value: Some("draftset".to_owned()),
        }]),
    ]
}

/// A look whose font set only the draft holds goes to the console with
/// Use's request, so `u` judges the set's fonts as it judges an installed
/// set's: a font that the draft does not activate stops Use, and `[f]`
/// fixes it.
///
/// References:
/// - The UI spec's fonts and looks page, the task "How do I switch my console to a font I name?", step 4: the console draws the look at once, though the pick made its font set in the draft.
#[test]
fn u_on_a_look_whose_font_set_only_the_draft_holds_judges_the_set_s_fonts() {
    u_waits_for_save(
        |look| draft_set(look, "source=font:Terminus\n".to_owned()),
        vtium_config_core::using::words::fonts_not_active("big", 1),
    );
}

/// A font set that only the draft holds and that is too long for Use's
/// request, which a pick never makes, cannot go to the console: `u` says
/// that Save installs it, and sends nothing.
#[test]
fn u_on_a_look_whose_draft_font_set_is_too_long_to_carry_says_save_installs_it_first() {
    let comment = format!("# {}\n", "x".repeat(vtium_term::LOOK_TRIAL_MAX));
    u_waits_for_save(
        |look| draft_set(look, format!("source=font:Terminus\n{comment}")),
        live_words::use_after_save("draftset"),
    );
}

/// A font set that the draft replaces draws as it is installed until
/// Save, so `u` on a look that uses it says that Save installs it.
///
/// References:
/// - The UI spec's rules on every screen, rule 4: Use draws only active resources, the installed ones.
#[test]
fn u_on_a_look_whose_installed_font_set_the_draft_replaces_says_save_installs_it_first() {
    let shared = common::console_shared(Machine::Map);
    assert!(shared.document().installed().frits.contains_key("proof"));
    u_waits_for_save(
        |look| {
            vec![
                Edit::FontSet {
                    frit: "proof".to_owned(),
                    edit: FontSetEdit::Keep("source=font:Terminus\n".to_owned()),
                },
                Edit::Conf(vec![ConfEdit::LookKey {
                    name: look.to_owned(),
                    key: "font-name",
                    value: Some("proof".to_owned()),
                }]),
            ]
        },
        live_words::use_after_save("proof"),
    );
}

/// The text of a color scheme of the tests' own.
const SCHEME: &str = "background = #102030\nforeground = #f0f0f0\n";

/// A color scheme that the draft adds, or one it changes, draws only once
/// Save installs it: vtium reads schemes from the installed folder. So
/// `u` on a look that uses it, by its own `palette` or by the top
/// level's, says that Save installs the scheme.
///
/// References:
/// - The UI spec's rules on every screen, rule 4: Use draws only active resources, the installed ones.
/// - ADR-1403 D5: a look's keys sit over the top level's, so a look that sets no palette draws the top level's.
#[test]
fn u_on_a_look_whose_color_scheme_the_draft_adds_or_changes_says_save_installs_it_first() {
    let shared = common::console_shared(Machine::Map);
    assert!(shared.document().installed().schemes.contains_key("dusk"));
    for scheme in ["mine", "dusk"] {
        u_waits_for_save(
            |look| {
                vec![
                    Edit::Scheme {
                        scheme: scheme.to_owned(),
                        edit: SchemeEdit::Keep(SCHEME.to_owned()),
                    },
                    Edit::Conf(vec![ConfEdit::LookKey {
                        name: look.to_owned(),
                        key: "palette",
                        value: Some(scheme.to_owned()),
                    }]),
                ]
            },
            live_words::scheme_after_save(scheme),
        );
    }
    u_waits_for_save(
        |look| {
            vec![
                Edit::Scheme {
                    scheme: "dusk".to_owned(),
                    edit: SchemeEdit::Keep(SCHEME.to_owned()),
                },
                Edit::Conf(vec![
                    ConfEdit::LookKey {
                        name: look.to_owned(),
                        key: "palette",
                        value: None,
                    },
                    ConfEdit::Top {
                        key: "palette",
                        value: Some("dusk".to_owned()),
                    },
                ]),
            ]
        },
        live_words::scheme_after_save("dusk"),
    );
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

/// Answers the step the preview asked for with the picture of one pixel:
/// the cell, then the picture; returns what the picture's arrival writes.
fn pictured(app: &mut App, asked: &[Effect]) -> Vec<Effect> {
    let [Effect::Cell { font, height, .. }] = asked else {
        panic!("the preview asks for the cell first: {asked:?}");
    };
    let shot = app.event(Event::Helped(Helped::Celled {
        font: font.clone(),
        height: *height,
        cell: Ok((CELL, 16)),
    }));
    assert!(
        matches!(shot.as_slice(), [Effect::ScreenPicture(_)]),
        "{shot:?}"
    );
    app.event(Event::Helped(Helped::Pictured(Ok(pixel()))))
}

/// A picture that replaces the one on the screen deletes the old one
/// first and then shows the new one, in that order, so the new picture is
/// never the one deleted; and the next frame leaves the new picture's
/// cell alone.
#[test]
fn a_picture_that_replaces_another_deletes_it_first_then_shows() {
    let mut shared = Machine::Map.shared();
    shared.console.live = Live::NotVtium;
    shared.console.graphics = true;
    let (mut app, font) = app_on(shared);
    let asked = press(&mut app, Key::plain(Code::Down));
    let first = pictured(&mut app, &asked);
    assert!(
        matches!(first.as_slice(), [Effect::Write(b)] if b.starts_with(b"\x1b[4;3H\x1b_Ga=T")),
        "the first picture shows without a delete: {first:?}"
    );
    // a font set the map's machine installs, which the font helper reads
    *font.borrow_mut() = "proof";
    let asked = press(&mut app, Key::plain(Code::Down));
    let second = pictured(&mut app, &asked);
    let delete = b"\x1b_Ga=d,d=I,i=1201,q=2\x1b\\".to_vec();
    match second.as_slice() {
        [Effect::Write(d), Effect::Write(show)] => {
            assert_eq!(*d, delete, "the old picture goes first");
            assert!(show.starts_with(b"\x1b[4;3H\x1b_Ga=T"), "{show:?}");
        }
        other => panic!("a delete, then the new picture: {other:?}"),
    }
    let mut terminal = ratatui_core::terminal::Terminal::new(
        ratatui_core::backend::TestBackend::new(MAP.0, MAP.1),
    )
    .expect("a terminal");
    let frame = terminal
        .draw(|f| vtium_config_tui::view::draw(&app, f))
        .expect("a frame");
    assert_eq!(
        frame.buffer[(2, 3)].diff_option,
        ratatui_core::buffer::CellDiffOption::Skip,
        "the frame leaves the new picture's cell alone"
    );
}

/// The font of your own that the fonts tab highlights.
const OWN: &str = "/home/user/.local/share/fonts/Mine-Regular.ttf";

/// Where the stand-in machine's system fonts folder holds its copy.
const TARGET: &str = "/usr/local/share/fonts/Mine-Regular.ttf";

/// The fonts readied for the install, one font placed as `placement`.
fn readied(placement: Placement) -> Result<Readied, String> {
    Ok(Readied {
        name: "Mine-Regular.ttf".to_owned(),
        fonts: vec![Ready {
            source: PathBuf::from(OWN),
            target: PathBuf::from(TARGET),
            placement,
        }],
    })
}

/// A font of your own that the system fonts folder already holds with
/// the same bytes needs no install: no question opens, the message line
/// says so, and the document is as it was.
#[test]
fn a_font_installed_already_with_the_same_bytes_asks_nothing_and_says_so() {
    let mut app = on_vtium(common::console_shared(Machine::Map));
    let before = app.shared().document().count();
    app.event(Event::FontReady(readied(Placement::Identical)));
    assert!(app.nav().question().is_none());
    assert_eq!(
        app.shared().message,
        Some(live_words::system_font_identical(TARGET))
    );
    assert_eq!(app.shared().document().count(), before);
}

/// A font of your own whose name another file in the system fonts folder
/// holds asks before it replaces it: the sheet says which file the copy
/// replaces, the question counts it as a copy, and the yes installs it
/// over that file as one change.
#[test]
fn a_font_that_replaces_another_file_says_so_and_the_yes_installs_it_over_it() {
    let mut app = on_vtium(common::console_shared(Machine::Map));
    let ready = readied(Placement::Replaces).expect("readied");
    app.event(Event::FontReady(Ok(ready.clone())));
    assert_eq!(
        app.nav().question().map(|q| q.text.clone()),
        Some(live_words::system_font_question("Mine-Regular.ttf", 1))
    );
    let screen = common::text(&app);
    let line = live_words::system_font_copy(&ready.fonts[0]);
    assert!(
        line.contains(TARGET) && screen.contains(&line),
        "{line:?}:\n{screen}"
    );
    assert_ne!(
        line,
        live_words::system_font_copy(&Ready {
            placement: Placement::New,
            ..ready.fonts[0].clone()
        }),
        "a replacing copy reads apart from a new one"
    );
    press(&mut app, Key::char('y'));
    let active = &app.shared().document().content().active;
    assert_eq!(active.install_of(Path::new(OWN)), Some(Path::new(TARGET)));
}

/// This machine's own reading of a font of your own, in a folder of the
/// test's: a file the system fonts folder lacks is new, one it holds with
/// the same bytes is installed already, one of the same name with other
/// bytes is replaced, and a package's font is refused with the reason.
#[test]
fn the_machine_readies_a_font_as_new_installed_already_or_replacing_another() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("gaps-ready-font-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let etc = root.join("etc");
    let own = root.join("home/fonts");
    let local = etc.join("local-fonts");
    for d in [&etc, &own, &local] {
        std::fs::create_dir_all(d).expect("a folder");
    }
    let paths = vtium_config_core::places::Paths {
        configdir: etc.clone(),
        frits: Err("no font sets here".to_owned()),
        drafts: root.join("drafts"),
        sudo: "sudo".into(),
        vtium: root.join("vtium").into(),
        helper: vtium_config_core::specimen::Helper::at(root.join("no-helper")),
        sys: root.join("sys"),
    };
    let roots = vtium_platform::listing::Roots {
        sys: root.join("sys"),
        udev_data: root.join("udev"),
    };
    let mut system = machine::System::new(paths.clone(), roots, root.join("control"));
    let font = own.join("Mine-Regular.ttf");
    std::fs::write(&font, b"the font's bytes").expect("the font");
    let ready = machine::Machine::ready_font(&mut system, &font).expect("readied");
    assert_eq!(ready.placement, Placement::New);
    assert_eq!(ready.source, font);
    assert_eq!(
        ready.target,
        vtium_config_core::apply::local_fonts(&paths.targets()).join("Mine-Regular.ttf")
    );
    std::fs::write(&ready.target, b"the font's bytes").expect("the copy");
    let again = machine::Machine::ready_font(&mut system, &font).expect("readied");
    assert_eq!(again.placement, Placement::Identical);
    std::fs::write(&ready.target, b"another font").expect("another file");
    let other = machine::Machine::ready_font(&mut system, &font).expect("readied");
    assert_eq!(other.placement, Placement::Replaces);
    // a font of vtium's own is a system font already
    let vtium_fonts = etc.join("vtium-fonts");
    std::fs::create_dir_all(&vtium_fonts).expect("vtium's fonts");
    let theirs = vtium_fonts.join("A.ttf");
    std::fs::write(&theirs, b"vtium's").expect("vtium's font");
    let why = machine::Machine::ready_font(&mut system, &theirs).expect_err("refused");
    assert!(why.contains(&vtium_fonts.display().to_string()), "{why}");
    let _ = std::fs::remove_dir_all(&root);
}
