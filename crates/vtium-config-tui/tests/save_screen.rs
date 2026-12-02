//! Save's last steps as screens of the TUI: the question whether to
//! restart vtium before sudo, the screen that says what the save did, the
//! loop stepping aside only where sudo needs the password, and leaving
//! after a save, which gives back only what a tryout changed since.
//!
//! References:
//! - ADR-1403 D8, its note of 2026-11-28 on Save's last screen.
//! - ADR-1201 D4, its note of 2026-11-28: leaving after a save.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use std::path::Path;

use vtium_config_core::document::Installed;
use vtium_config_core::draft::{After, Plan};
use vtium_config_core::flowmodel::Present;
use vtium_config_core::ui::{Effect, Live, Op};
use vtium_config_core::vts::{Applied, Outcome, Question};
use vtium_config_tui::app::{App, Event, Size};
use vtium_config_tui::live::machine::{Machine as Loop, Ready};
use vtium_config_tui::port::{self, Wake};
use vtium_config_tui::save::{Came, Saved, Step, privileged, words};
use vtium_config_widgets::keys::{Code, Key};

use common::{Machine, SIZES, app, app_on, draw, plain, press, rows_fit, text};

/// The question the stand-in step asks: a vtium older than the reload
/// runs on VTs 3 to 6, and a head names VT 12, where a getty runs.
fn question() -> Question {
    Question {
        enable: vec![(12, vec!["side".to_owned()])],
        start: vec![12],
        restart: vec![3, 4, 5, 6],
        ends: vec![(12, "getty@tty12".to_owned())],
        keys: Vec::new(),
        cannot_reload: vec![3, 4, 5, 6],
        reload: Vec::new(),
    }
}

/// What the open document counts against.
fn installed(app: &App) -> Installed {
    app.shared().document().installed().clone()
}

/// Opens Save's review over `app` and presses Ctrl+S on it: the step it
/// asks the loop for.
fn review_and_save(app: &mut App) -> Vec<Effect> {
    assert_eq!(press(app, Key::ctrl('s')), vec![Effect::Desk(Op::Prepare)]);
    let read = installed(app);
    app.event(Event::Save(Came::Read(Ok(read))));
    assert_eq!(app.node(), "any.save");
    press(app, Key::ctrl('s'))
}

/// The step's answer that asks [`question`], with nothing saved.
fn asks(app: &App) -> Event {
    Event::Save(Came::Saved(Ok(Saved {
        installed: installed(app),
        said: String::new(),
        step: Step::Asks(question()),
    })))
}

/// The step's answer after a save that restarted vtium on `vts`.
fn restarted(app: &App, vts: Vec<u16>) -> Event {
    let mut saved = Saved::done(
        Installed {
            text: Some(app.shared().document().text().to_owned()),
            ..installed(app)
        },
        "wrote /etc/vtium/vtium.conf\nvts applied 3 4 5 6 12\n".to_owned(),
    );
    saved.step = Step::Done(Some(Outcome {
        refused: Vec::new(),
        applied: Applied::Done(vts),
        unread: false,
        reloaded: Default::default(),
    }));
    Event::Save(Came::Saved(Ok(saved)))
}

#[test]
fn saving_the_system_s_file_asks_before_sudo_and_y_or_n_saves_with_the_answer() {
    for size in SIZES {
        let (mut app, ..) = app(Machine::Map, size);
        // the first step asks, and nothing is saved yet
        assert_eq!(
            review_and_save(&mut app),
            [Effect::Install(Plan::default())]
        );
        app.event(asks(&app));
        assert_eq!(app.node(), "any.save.restart");
        let screen = text(&app);
        for line in [
            words::RESTART_TITLE.to_owned(),
            words::restart_yes(&[12], &[3, 4, 5, 6]),
            words::restart_ends(12, "getty@tty12").trim().to_owned(),
            words::RESTART_NO.to_owned(),
        ] {
            assert!(screen.contains(&line), "{line}\n{screen}");
        }
        assert!(
            screen.contains("start vtium on VT 12, and restart it on VTs 3 to 6"),
            "{screen}"
        );
        rows_fit(&draw(&app), "the restart question");
        // Esc goes back to the review and saves nothing
        assert!(press(&mut app, plain(Code::Escape)).is_empty());
        assert_eq!(app.node(), "any.save");
        // y saves and restarts, n saves and restarts nothing
        for (key, after) in [('y', After::Restart), ('n', After::Enable)] {
            assert_eq!(
                press(&mut app, Key::ctrl('s')),
                [Effect::Install(Plan::default())]
            );
            app.event(asks(&app));
            assert_eq!(
                press(&mut app, Key::char(key)),
                [Effect::Install(Plan {
                    after,
                    ..Plan::default()
                })],
                "{key}"
            );
            assert!(app.shared().installs.running);
            app.event(Event::Save(Came::Saved(Err("stand-in".to_owned()))));
            press(&mut app, plain(Code::Enter));
            assert_eq!(
                press(&mut app, Key::ctrl('s')),
                vec![Effect::Desk(Op::Prepare)]
            );
            let read = installed(&app);
            app.event(Event::Save(Came::Read(Ok(read))));
        }
    }
}

/// Where every running vtium can reload, the restart question names the
/// keys that wait for a restart, says that the other VTs reload either
/// way, and fits each size. After a yes, the last screen says per VT what
/// applied now and what waits: the restarted VT no longer waits.
///
/// References:
/// - ADR-1406 D9: the question names the keys that wait for a restart,
///   and the last screen says per VT what applied now and what waits.
#[test]
fn the_restart_question_names_the_keys_that_wait_and_the_last_screen_each_vt() {
    use vtium_config_core::vts::Reload;
    use vtium_settings::control::Answer;
    for size in SIZES {
        let (mut app, ..) = app(Machine::Map, size);
        review_and_save(&mut app);
        let question = Question {
            enable: Vec::new(),
            start: Vec::new(),
            restart: vec![2, 3],
            ends: Vec::new(),
            keys: vec!["cluster-width".to_owned()],
            cannot_reload: Vec::new(),
            reload: vec![2, 3],
        };
        app.event(Event::Save(Came::Saved(Ok(Saved {
            installed: installed(&app),
            said: String::new(),
            step: Step::Asks(question),
        }))));
        assert_eq!(app.node(), "any.save.restart");
        let screen = text(&app);
        for line in [
            words::restart_keys(&["cluster-width".to_owned()]),
            words::restart_yes(&[], &[2, 3]),
            words::restart_reloads(&[2, 3]),
        ] {
            assert!(screen.contains(&line), "{line}\n{screen}");
        }
        assert!(!screen.contains(words::RESTART_WHY), "{screen}");
        rows_fit(&draw(&app), "the restart question");
        press(&mut app, Key::char('y'));
        let mut saved = Saved::done(installed(&app), String::new());
        saved.step = Step::Done(Some(Outcome {
            refused: Vec::new(),
            applied: Applied::Done(vec![2]),
            unread: false,
            reloaded: [
                (
                    2,
                    Reload::Answered(Answer::parse("ok restart=cluster-width")),
                ),
                (
                    3,
                    Reload::Answered(Answer::parse("ok next-session=login restart=vt")),
                ),
            ]
            .into(),
        }));
        app.event(Event::Save(Came::Saved(Ok(saved))));
        assert_eq!(app.node(), "any.save.done");
        let screen = text(&app);
        for line in [
            words::done_reloaded(2),
            words::done_reloaded(3),
            words::done_next_session(3, &["login"]),
            words::done_waits_restart(3, &["vt"]),
            words::done_applied(&[2]),
        ] {
            assert!(screen.contains(line.trim()), "{line}\n{screen}");
        }
        assert!(
            !screen.contains(words::done_waits_restart(2, &["cluster-width"]).trim()),
            "{screen}"
        );
        rows_fit(&draw(&app), "the last screen");
    }
}

/// A head the reload kept while its sessions run, which the answer names
/// as `sessions-end=head:NAME`, is said in words on the last screen, as a
/// change that waits for those sessions and no restart.
///
/// References:
/// - ADR-1406 D7: vtium-config says each code of the answer in words.
#[test]
fn the_last_screen_says_in_words_that_a_head_keeps_its_configuration_until_its_sessions_end() {
    use vtium_config_core::vts::Reload;
    use vtium_settings::control::Answer;
    for size in SIZES {
        let (mut app, ..) = app(Machine::Map, size);
        review_and_save(&mut app);
        let mut saved = Saved::done(installed(&app), String::new());
        saved.step = Step::Done(Some(Outcome {
            refused: Vec::new(),
            applied: Applied::Nothing,
            unread: false,
            reloaded: [(
                2,
                Reload::Answered(Answer::parse("ok sessions-end=head:desk")),
            )]
            .into(),
        }));
        app.event(Event::Save(Came::Saved(Ok(saved))));
        assert_eq!(app.node(), "any.save.done");
        let screen = text(&app);
        for line in [words::done_reloaded(2), words::done_sessions_end(2, "desk")] {
            assert!(screen.contains(line.trim()), "{line}\n{screen}");
        }
        assert!(!screen.contains("sessions-end"), "{screen}");
        rows_fit(&draw(&app), "the last screen");
    }
}

#[test]
fn the_last_screen_says_what_the_save_did_and_o_shows_everything_it_printed() {
    for size in SIZES {
        let (mut app, ..) = app(Machine::Map, size);
        review_and_save(&mut app);
        app.event(asks(&app));
        press(&mut app, Key::char('y'));
        app.event(restarted(&app, vec![3, 4, 5, 6, 12]));
        assert_eq!(app.node(), "any.save.done");
        let screen = text(&app);
        assert!(
            screen.contains("Saved /etc/vtium/vtium.conf: 1 change."),
            "{screen}"
        );
        assert!(
            screen.contains("vtium now runs with the new file on VTs 3 to 6 and 12."),
            "{screen}"
        );
        assert!(screen.contains(words::DONE_MORE), "{screen}");
        assert!(!screen.contains("vts applied"), "{screen}");
        rows_fit(&draw(&app), "the last screen");
        // o shows what the step printed, and o again the summary alone
        assert!(press(&mut app, Key::char('o')).is_empty());
        let all = text(&app);
        assert!(all.contains(words::DONE_OUTPUT), "{all}");
        assert!(all.contains("wrote /etc/vtium/vtium.conf"), "{all}");
        press(&mut app, Key::char('o'));
        assert!(!text(&app).contains("wrote /etc/vtium"));
        // Enter goes back to the tab with the done line
        assert!(press(&mut app, plain(Code::Enter)).is_empty());
        assert_eq!(app.node(), "fonts");
        let line = app.shared().message.clone().expect("the done line");
        assert!(
            line.line.starts_with("Saved /etc/vtium/vtium.conf"),
            "{}",
            line.line
        );
    }
}

/// A save that installs fonts of the person's own as system fonts says on
/// its last screen how many it installed and how many of them it
/// activated: all of them after the install's yes, none after its no.
///
/// References:
/// - ADR-1205 D5, its note of 2026-11-28: the install travels with the draft, and Save makes it real.
#[test]
fn the_last_screen_counts_the_fonts_of_your_own_the_save_installed() {
    use vtium_config_core::apply::Placement;
    use vtium_config_tui::live::machine::Readied;
    let ready = |source: &str, target: &str| Ready {
        source: source.into(),
        target: target.into(),
        placement: Placement::New,
    };
    for size in SIZES {
        for (key, activated) in [('y', 2), ('n', 0)] {
            let (mut app, ..) = app(Machine::Map, size);
            app.event(Event::FontReady(Ok(Readied {
                name: "Mine".to_owned(),
                fonts: vec![
                    ready(
                        "/home/user/.local/share/fonts/Mine-Regular.ttf",
                        "/usr/local/share/fonts/Mine-Regular.ttf",
                    ),
                    ready(
                        "/home/user/.local/share/fonts/Mine-Bold.ttf",
                        "/usr/local/share/fonts/Mine-Bold.ttf",
                    ),
                ],
            })));
            assert!(press(&mut app, Key::char(key)).is_empty(), "{key}");
            review_and_save(&mut app);
            app.event(asks(&app));
            press(&mut app, Key::char('y'));
            app.event(restarted(&app, vec![3, 4, 5, 6, 12]));
            assert_eq!(app.node(), "any.save.done");
            let screen = text(&app);
            assert!(
                screen.contains(&words::done_fonts(2, activated)),
                "{key}:\n{screen}"
            );
            rows_fit(&draw(&app), "the last screen after an install");
        }
    }
}

#[test]
fn a_save_that_failed_says_why_on_the_last_screen() {
    let (mut app, ..) = app(Machine::Map, (80, 25));
    review_and_save(&mut app);
    let why =
        "Nothing installed: sudo refused to run vtium-config apply.\nsudo: a terminal is required";
    app.event(Event::Save(Came::Saved(Err(why.to_owned()))));
    assert_eq!(app.node(), "any.save.done");
    let screen = text(&app);
    assert!(
        screen
            .contains("Nothing saved: Nothing installed: sudo refused to run vtium-config apply."),
        "{screen}"
    );
    assert!(screen.contains(words::DONE_KEPT), "{screen}");
    press(&mut app, Key::char('o'));
    assert!(text(&app).contains("sudo: a terminal is required"));
    assert_eq!(app.shared().document().count(), 1);
}

#[test]
fn vt_numbers_read_as_runs() {
    // the screen after a save names the VTs as Save's screens list them
    let on = |vts: &[u16]| words::done_applied(vts);
    assert!(on(&[4]).ends_with(" on VT 4."), "{}", on(&[4]));
    assert!(on(&[5, 4]).ends_with(" on VTs 4 and 5."));
    assert!(on(&[3, 4, 5, 6]).ends_with(" on VTs 3 to 6."));
    assert!(on(&[2, 3, 4, 5, 6, 12]).ends_with(" on VTs 2 to 6 and 12."));
    assert!(on(&[2, 7, 9]).ends_with(" on VTs 2, 7, and 9."));
}

/// A vtium console's state as the TUI found it at start, drawing
/// `unifont`, and then Enter kept a look in Terminus, which is not saved
/// yet.
fn kept_terminus() -> App {
    let mut shared = Machine::Map.shared();
    shared.console.live = Live::On;
    shared.console.start_font = Some("unifont".to_owned());
    shared.console.shown_font = Some("Terminus".to_owned());
    app_on(shared, (100, 30), true).0
}

/// The bytes of a switch to `font` and its query, DA1 last.
fn switch(font: &str) -> Vec<u8> {
    format!("\x1b]50;{font}\x1b\\\x1b]50;?\x1b\\\x1b[c").into_bytes()
}

#[test]
fn quitting_after_a_save_puts_no_font_back_and_after_a_failed_one_it_does() {
    // the save went through: the console's font is the saved one now
    let mut app = kept_terminus();
    review_and_save(&mut app);
    app.event(asks(&app));
    press(&mut app, Key::char('y'));
    app.event(restarted(&app, vec![3, 4, 5, 6, 12]));
    press(&mut app, plain(Code::Enter));
    assert_eq!(press(&mut app, Key::char('q')), [Effect::Exit(0)]);
    // the save failed: the font Enter kept goes back, on Ctrl+C, which
    // quits without asking
    let mut app = kept_terminus();
    review_and_save(&mut app);
    app.event(Event::Save(Came::Saved(Err("stand-in".to_owned()))));
    press(&mut app, plain(Code::Enter));
    let effects = press(&mut app, Key::ctrl('c'));
    assert_eq!(effects.first(), Some(&Effect::Write(switch("unifont"))));
}

/// A machine whose step needs sudo's password until the loop steps
/// aside, and which counts its calls and whether each came while the
/// terminal was handed back.
struct Password {
    calls: Vec<bool>,
    aside: std::rc::Rc<std::cell::Cell<bool>>,
    installed: Installed,
}

impl Loop for Password {
    fn devices(&mut self) -> Option<Present> {
        None
    }
    fn ready_font(&mut self, _source: &Path) -> Result<Ready, String> {
        Err(String::new())
    }
    fn installed(&mut self) -> Result<Installed, String> {
        Ok(self.installed.clone())
    }
    fn save_logged(
        &mut self,
        _name: &str,
        _plan: &Plan,
        _before: privileged::Before<'_>,
    ) -> Result<Saved, String> {
        let aside = self.aside.get();
        self.calls.push(aside);
        let mut saved = Saved::done(self.installed.clone(), "wrote".to_owned());
        if !aside {
            saved.step = Step::Password;
        }
        Ok(saved)
    }
}

/// A port that says whether the loop has stepped aside.
struct Aside {
    script: common::Script,
    aside: std::rc::Rc<std::cell::Cell<bool>>,
}

impl port::Port for Aside {
    fn size(&mut self) -> Size {
        self.script.size()
    }
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.script.write(bytes)
    }
    fn arm(&mut self, after: std::time::Duration) {
        self.script.arm(after);
    }
    fn wait(&mut self) -> std::io::Result<Vec<Wake>> {
        self.script.wait()
    }
    fn step_aside(
        &mut self,
        aside: &mut dyn FnMut() -> std::io::Result<()>,
    ) -> std::io::Result<()> {
        self.aside.set(true);
        let done = self.script.step_aside(aside);
        self.aside.set(false);
        done
    }
}

#[test]
fn the_loop_steps_aside_only_where_sudo_needs_the_password() {
    let (app, ..) = app(Machine::Map, (100, 30));
    let installed = installed(&app);
    let aside = std::rc::Rc::new(std::cell::Cell::new(false));
    let mut machine = Password {
        calls: Vec::new(),
        aside: std::rc::Rc::clone(&aside),
        installed,
    };
    let wake = |bytes: &[u8]| vec![Wake::Bytes(bytes.to_vec())];
    // Ctrl+S opens the review, Ctrl+S saves, Enter closes the last screen,
    // and Ctrl+C quits; a Plan that already has its answer asks nothing
    let mut port = Aside {
        script: common::Script::new(
            Size::grid(100, 30),
            vec![wake(b"\x13"), wake(b"\x13"), wake(b"\r"), wake(b"\x03")],
        ),
        aside: std::rc::Rc::clone(&aside),
    };
    let left = port::drive_on(&mut port, &mut machine, app).expect("the loop");
    assert_eq!(left.status, 0);
    assert_eq!(machine.calls, [false, true], "once on screen, once aside");
    assert_eq!(port.script.asides, 1);
}
