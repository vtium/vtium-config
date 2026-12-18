//! Activate needed fonts on a fresh machine leaves no problem: vtium and
//! vtium-fonts just installed, with no vtium.conf and no batch.conf. A
//! person picks one of the font sets the console packages install, opens
//! the Problems list with Alt+P, and presses Enter on its line of fonts
//! that are not active, which plays the line's fix, Activate needed fonts, as
//! the loop plays it. The check runs again once the change is made, as
//! the loop runs it when the person pauses. The Problems list
//! then holds no problem, and Save's review lets Save run.
//!
//! The Fonts tab here stands in for the real one through the `Tab` trait
//! alone: its `[A]` makes the change and the message that vtium-config-core
//! makes for Activate needed fonts ([`Activated::of`]), which is all the real
//! tab's `[A]` does. The check is the fresh machine's stand-in, which says
//! of the fonts what the console's check says, judged against the batch
//! the system holds.
//!
//! References:
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated": the Problems list's line, and the line leaving the list once the fonts are active.
//! - ADR-1403 D11, "Problems and their fixes": Enter on a line plays its fix.
//! - ADR-1205 D4, "Fonts a configuration uses but has not activated": the batch the fonts are judged by holds the document's changes.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use vtium_config_core::fixes::{Fix, Kind};
use vtium_config_tui::player::fix::Playing;
use vtium_config_tui::player::{Outcome, Pace};
use vtium_config_tui::port::{Next, Source};

use ratatui_core::layout::Rect;
use ratatui_core::terminal::Frame;
use vtium_config_core::document::{Change as DocChange, Edit};
use vtium_config_core::fixture::{self, fresh};
use vtium_config_core::fontuse::Activated;
use vtium_config_core::ui::{Action, Change, Command, Effect, Op, Shared};
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{App, Event, Size};
use vtium_config_tui::save::Came;
use vtium_config_tui::sheets::problems::gather;
use vtium_config_widgets::keys::{Code, Key};
use vtium_config_widgets::tab::Tab;

use common::{plain, press, text};

/// The stand-in Fonts tab, whose `[A]` is Activate needed fonts.
struct Fonts;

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

    fn draw(&self, _shared: &Shared, _frame: &mut Frame<'_>, _area: Rect) {}

    fn update(&mut self, shared: &Shared, action: Action) -> Vec<Command> {
        if action.row != "shift-a.view.fonts" {
            return Vec::new();
        }
        let done = Activated::of(shared.fonts.used());
        let mut out = vec![Command::Change(Change::Say(done.message()))];
        out.extend(done.change().map(|c| Command::Change(Change::Document(c))));
        out
    }
}

/// The shell on the fresh machine at 100×30, with the top level's font
/// set set to `set`, as the Settings tab sets it, and the check run.
fn app(set: &str) -> App {
    let mut shared = fresh::shared();
    let text = format!("{}font-name = {set}\n", vtium_config_core::drafts::HEADER);
    shared
        .change(DocChange::new(
            format!("font-name = {set}"),
            Edit::Text(text),
        ))
        .expect("the change");
    let tabs: Vec<BoxTab> = vec![Box::new(Fonts)];
    let mut app = App::new(tabs, shared, Size::grid(100, 30), true);
    check(&mut app);
    app
}

/// Runs the fresh machine's stand-in check on the open document and hands
/// the shell what it found, as the loop does.
fn check(app: &mut App) {
    let document = app.shared().document().clone();
    let found = fresh::check(app.shared());
    app.event(Event::Checked {
        document,
        found: Ok((found, fixture::shown(fresh::NAME))),
    });
}

/// Plays `fix` against `app` until it ends, as the loop plays it once the
/// TUI rests.
fn play(app: &mut App, fix: Fix) {
    let mut playing = Playing::new(fix, Pace::Off).expect("the fix's macro");
    for _ in 0..100 {
        match playing.rested(app) {
            Next::Event(event) => {
                app.event(event);
            }
            Next::Pause(_) => {}
            Next::Idle | Next::Leave(_) => break,
        }
    }
    assert_eq!(*playing.outcome(), Outcome::Passed);
}

/// The problems of the open document, as the Problems list and Save's
/// review gather them, each as its place and its line.
fn problems(app: &App) -> Vec<String> {
    gather(app.shared())
        .iter()
        .map(|p| format!("{}: {}", p.place, p.line))
        .collect()
}

#[test]
fn activate_missing_from_the_problems_list_leaves_a_fresh_install_with_no_problem() {
    for set in fresh::CONSOLE_SETS {
        let mut app = app(set);
        let waiting = app.shared().fonts.used().to_activate();
        if !waiting.is_empty() {
            press(&mut app, Key::alt('p'));
            let first = gather(app.shared())
                .into_iter()
                .find(|p| p.place == "Fonts")
                .map(|p| p.line);
            assert_eq!(
                first,
                Some(vtium_config_tui::sheets::words::inactive_line(
                    waiting.len()
                )),
                "{set}"
            );
            press(&mut app, plain(Code::Enter));
            let fix = app.take_fix().expect("the line's fix");
            assert_eq!(fix, Fix::new(Kind::FontsNotActive), "{set}");
            play(&mut app, fix);
            assert_eq!(app.node(), "fonts", "{set}");
            let activated: Vec<_> = app
                .shared()
                .document()
                .content()
                .active
                .iter()
                .map(|(p, _)| p.to_path_buf())
                .collect();
            assert_eq!(activated, waiting, "{set}");
        }
        check(&mut app);
        assert_eq!(problems(&app), Vec::<String>::new(), "{set}");
        press(&mut app, Key::alt('p'));
        assert!(text(&app).contains("No problems"), "{set}: {}", text(&app));
        press(&mut app, plain(Code::Escape));

        // Save's review lets Save run
        assert_eq!(
            press(&mut app, Key::ctrl('s')),
            vec![Effect::Desk(Op::Prepare)]
        );
        let installed = app.shared().document().installed().clone();
        app.event(Event::Save(Came::Read(Ok(installed))));
        assert_eq!(app.node(), "any.save", "{set}");
        let screen = text(&app);
        assert!(screen.contains("[Ctrl+S] Save"), "{set}: {screen}");
    }
}
