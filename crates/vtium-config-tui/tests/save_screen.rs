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
        trial: None,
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
            [Effect::Install(reviewed_plan(&app, Plan::default()))]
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
                [Effect::Install(reviewed_plan(&app, Plan::default()))]
            );
            app.event(asks(&app));
            assert_eq!(
                press(&mut app, Key::char(key)),
                [Effect::Install(reviewed_plan(
                    &app,
                    Plan {
                        after,
                        ..Plan::default()
                    }
                ))],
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
            trial: None,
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
            trial: None,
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
/// activated: all of them after the install's yes, none after its
/// Install only.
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
        for (key, activated) in [('y', 2), ('i', 0)] {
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
            assert_eq!(
                press(&mut app, Key::ctrl('s')),
                vec![Effect::Desk(Op::Prepare)]
            );
            app.event(Event::Save(Came::Read(Ok(installed(&app)))));
            let review = text(&app);
            for file in ["Mine-Regular.ttf", "Mine-Bold.ttf"] {
                assert!(
                    review.contains(&format!("/usr/local/share/fonts/{file}")),
                    "{review}"
                );
            }
            press(&mut app, Key::ctrl('s'));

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
/// `unifont`, and then vtium's banner kept a look in Terminus, which is not
/// saved yet.
fn kept_terminus() -> App {
    let mut shared = Machine::Map.shared();
    shared.console.live = Live::On;
    shared.console.start_font = Some("unifont".to_owned());
    shared.console.shown_font = Some("Terminus".to_owned());
    app_on(shared, (100, 30), true).0
}

// Leaving gives the console nothing back, after a save that went through
// and after one that failed: a look kept in vtium's banner stays in the
// session until the person logs out.
//
// References:
// - The UI spec's rules on every screen, rules 4 and 10 (docs/design-notes/vtium-config/ui-spec/every-screen.md): a confirmed Use stays for the session, and leaving gives nothing back.
#[test]
fn quitting_after_a_save_or_a_failed_one_puts_no_font_back() {
    let mut app = kept_terminus();
    review_and_save(&mut app);
    app.event(asks(&app));
    press(&mut app, Key::char('y'));
    app.event(restarted(&app, vec![3, 4, 5, 6, 12]));
    press(&mut app, plain(Code::Enter));
    assert_eq!(press(&mut app, Key::char('q')), [Effect::Exit(0)]);
    let mut app = kept_terminus();
    review_and_save(&mut app);
    app.event(Event::Save(Came::Saved(Err("stand-in".to_owned()))));
    press(&mut app, plain(Code::Enter));
    let effects = press(&mut app, Key::ctrl('c'));
    assert!(
        effects.iter().all(|e| !matches!(e, Effect::Write(_))),
        "{effects:?}"
    );
}

/// A machine whose step needs sudo's password until the loop steps
/// aside, and which counts its calls and whether each came while the
/// terminal was handed back.
struct Password {
    calls: Vec<bool>,
    authorized: bool,
    aside: std::rc::Rc<std::cell::Cell<bool>>,
    installed: Installed,
}

impl Loop for Password {
    fn check_sudo(&self, reply: Box<dyn FnOnce(bool) + Send>) {
        reply(self.authorized);
    }
    fn forget_sudo(&mut self) -> bool {
        self.authorized = false;
        true
    }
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
        if aside {
            self.authorized = true;
        } else if !self.authorized {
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
        authorized: false,
        aside: std::rc::Rc::clone(&aside),
        installed,
    };
    let wake = |bytes: &[u8]| vec![Wake::Bytes(bytes.to_vec())];
    // Ctrl+S opens the review, Ctrl+S saves, Enter closes the last screen,
    // and Ctrl+C quits; a Plan that already has its answer asks nothing
    let mut port = Aside {
        script: common::Script::new(
            Size::grid(100, 30),
            vec![
                wake(b"\x13"),
                wake(b"\x13"),
                wake(b"\r"),
                wake(b"\x13"),
                wake(b"\x13"),
                wake(b"\r"),
                wake(b"\x1ba"),
                wake(b"f"),
                wake(b"\x03"),
            ],
        ),
        aside: std::rc::Rc::clone(&aside),
    };
    let left = port::drive_on(&mut port, &mut machine, app).expect("the loop");
    assert_eq!(left.status, 130);
    let written = String::from_utf8_lossy(&port.script.written);
    assert!(
        written.contains("sudo active"),
        "Save shows the authorization"
    );
    assert_eq!(
        machine.calls,
        [false, true, false],
        "the next save reuses sudo"
    );
    assert!(!machine.authorized, "Actions forgets the authorization");
    assert_eq!(port.script.asides, 1);
}

/// The screen's words, the rows joined and each run of blanks and the
/// sheet's frame made one blank, so a sentence wrapped across rows reads
/// whole.
fn words_on(app: &App) -> String {
    text(app)
        .replace(['│', '┃', '║'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// What `apply` printed for a trial on VT 3 that went back after its
/// count, as the step hands it back after the failure's own line.
fn went_back_said() -> String {
    use vtium_config_core::apply::words as apply;
    [
        vtium_config_core::words::trial_went_back(3),
        "trial wait 3".to_owned(),
        apply::trial_switch(3),
        "trial shown 3".to_owned(),
        apply::trial_shown(3),
        "trial reverted 3".to_owned(),
        "vtium-config: The vtium on VT 3 went back.".to_owned(),
        apply::NOTHING_INSTALLED.to_owned(),
    ]
    .join("\n")
}

/// Save's screen follows the trial `apply` runs before it writes: which
/// VT to switch to while it waits, that k there keeps the configuration
/// once that VT shows it, with no count of its own, and Esc that ends it. A trial that went back saves
/// nothing, says so in the words `vtium config install` prints, and the
/// document keeps its changes, unsaved; one that k kept says so beside
/// the save. The trial screen is the key table's node `any.save.trial`.
///
/// References:
/// - ADR-1401 D12, its note of 2026-12-03: "Switch to VT N", and a trial that goes back installs nothing.
/// - The UI spec's rules on every screen, rule 5: vtium counts the countdown, and vtium-config draws none of its own.
#[test]
fn save_s_screen_follows_the_trial_and_a_trial_that_went_back_saves_nothing() {
    use vtium_config_core::vts::Trial;
    use vtium_settings::control::Answer;
    for size in SIZES {
        let (mut app, ..) = app(Machine::Map, size);
        assert_eq!(app.shared().document().count(), 1);
        review_and_save(&mut app);
        app.event(Event::Save(Came::Trial(Trial::Waiting(3))));
        // the trial screen has a node of its own, whose keys have no
        // buttons: the loop reads only the keys that end the trial
        assert_eq!(app.node(), "any.save.trial");
        assert!(
            vtium_config_widgets::contract::buttons(app.node()).is_empty(),
            "the trial screen's node gives no buttons"
        );
        let screen = words_on(&app);
        for line in [
            words::trying_title(3),
            words::trial_switch(3),
            words::TRIAL_ESC.to_owned(),
        ] {
            assert!(screen.contains(&line), "{line}\n{}", text(&app));
        }
        rows_fit(&draw(&app), "the trial's wait");
        // the VT shows the trial: vtium's banner counts there, and Save
        // shows no seconds of its own
        app.event(Event::Save(Came::Trial(Trial::Shown(3))));
        let screen = words_on(&app);
        assert!(
            screen.contains(&vtium_config_core::apply::words::trial_shown(3)),
            "{}",
            text(&app)
        );
        assert!(!screen.contains(" s left"), "{}", text(&app));
        rows_fit(&draw(&app), "the trial's banner");
        // the trial went back: nothing is saved, and the changes stay
        app.event(Event::Save(Came::Saved(Err(went_back_said()))));
        assert_eq!(app.node(), "any.save.done");
        let screen = words_on(&app);
        for line in [
            words::done_not_saved(&words::went_back(3)),
            vtium_config_core::words::trial_said(3, &Answer::Reverted),
            words::DONE_KEPT.to_owned(),
        ] {
            assert!(screen.contains(&line), "{line}\n{}", text(&app));
        }
        assert!(
            !screen.contains("so nothing was installed"),
            "{}",
            text(&app)
        );
        rows_fit(&draw(&app), "the trial that went back");
        press(&mut app, plain(Code::Enter));
        assert_eq!(app.shared().document().count(), 1, "the change is kept");
        let line = app.shared().message.clone().expect("the done line");
        assert_eq!(line.line, words::not_saved(&words::went_back(3)));
        // k keeps the trial: the save goes through, and says so
        review_and_save(&mut app);
        app.event(Event::Save(Came::Trial(Trial::Shown(3))));
        let Event::Save(Came::Saved(Ok(mut saved))) = restarted(&app, vec![3]) else {
            unreachable!("restarted hands back a save");
        };
        if let Step::Done(Some(outcome)) = &mut saved.step {
            outcome.trial = Some(Trial::Kept(3));
        }
        app.event(Event::Save(Came::Saved(Ok(saved))));
        let screen = words_on(&app);
        let kept = vtium_config_core::words::trial_said(3, &Answer::Kept);
        assert!(screen.contains(&kept), "{}", text(&app));
        assert_eq!(app.shared().document().count(), 0, "saved");
    }
}

/// A machine whose privileged step runs a trial on VT 3: it hands the
/// watch `apply`'s lines, waits while a key comes at the terminal, and
/// ends as `apply` ends a trial that a signal stopped.
struct Tried {
    installed: Installed,
    /// The key at the terminal, which the port hands over once set.
    key: std::rc::Rc<std::cell::Cell<bool>>,
    /// Whether `apply` waits on the trial's VT.
    waiting: std::rc::Rc<std::cell::Cell<bool>>,
    /// What the watch answered each time.
    answers: Vec<privileged::Go>,
}

impl Loop for Tried {
    fn devices(&mut self) -> Option<Present> {
        None
    }
    fn ready_font(&mut self, _source: &Path) -> Result<Ready, String> {
        Err(String::new())
    }
    fn installed(&mut self) -> Result<Installed, String> {
        Ok(self.installed.clone())
    }
    fn save_watched(
        &mut self,
        _name: &str,
        _plan: &Plan,
        _before: privileged::Before<'_>,
        watch: privileged::Watch<'_>,
    ) -> Result<Saved, String> {
        for line in [Some("checking vtium.conf"), Some("trial wait 3")] {
            self.answers.push(watch(line));
        }
        self.waiting.set(true);
        self.answers.push(watch(None));
        // Esc at the terminal while `apply` waits for VT 3
        self.key.set(true);
        while self.answers.last() != Some(&privileged::Go::Stop) && self.answers.len() < 10 {
            self.answers.push(watch(None));
        }
        self.answers.push(watch(Some("trial stopped 3")));
        self.waiting.set(false);
        Err(format!(
            "{}\ntrial wait 3\ntrial stopped 3\n{}",
            vtium_config_core::words::trial_went_back(3),
            vtium_config_core::apply::words::trial_stopped(3)
        ))
    }
}

/// A port with a key ready at the terminal once the machine sets `key`,
/// which counts the frames written while `apply` waits.
struct Keyed {
    script: common::Script,
    key: std::rc::Rc<std::cell::Cell<bool>>,
    waiting: std::rc::Rc<std::cell::Cell<bool>>,
    drawn_waiting: usize,
}

impl port::Port for Keyed {
    fn size(&mut self) -> Size {
        self.script.size()
    }
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        if self.waiting.get() {
            self.drawn_waiting += 1;
        }
        self.script.write(bytes)
    }
    fn arm(&mut self, after: std::time::Duration) {
        self.script.arm(after);
    }
    fn wait(&mut self) -> std::io::Result<Vec<Wake>> {
        if self.key.replace(false) {
            return Ok(vec![Wake::Bytes(b"\x03".to_vec())]);
        }
        self.script.wait()
    }
    fn pending(&mut self, _within: std::time::Duration) -> std::io::Result<bool> {
        Ok(self.key.get())
    }
    fn step_aside(
        &mut self,
        aside: &mut dyn FnMut() -> std::io::Result<()>,
    ) -> std::io::Result<()> {
        self.script.step_aside(aside)
    }
}

/// The loop goes on drawing while `apply` waits on the trial, Save's
/// screen saying which VT to switch to, and a key that ends the trial,
/// Ctrl+C here, ends the privileged step; the last screen then says that
/// nothing was saved.
///
/// References:
/// - ADR-1401 D12, its note of 2026-12-03: `apply` waits until vtium shows the trial, and Ctrl-C ends it.
#[test]
fn the_loop_draws_while_apply_waits_and_ctrl_c_ends_the_trial() {
    let (app, ..) = app(Machine::Map, (100, 30));
    let key = std::rc::Rc::new(std::cell::Cell::new(false));
    let waiting = std::rc::Rc::new(std::cell::Cell::new(false));
    let mut machine = Tried {
        installed: installed(&app),
        key: std::rc::Rc::clone(&key),
        waiting: std::rc::Rc::clone(&waiting),
        answers: Vec::new(),
    };
    let wake = |bytes: &[u8]| vec![Wake::Bytes(bytes.to_vec())];
    // Ctrl+S opens the review, Ctrl+S saves, Enter closes the last screen
    let mut port = Keyed {
        script: common::Script::new(
            Size::grid(100, 30),
            vec![wake(b"\x13"), wake(b"\x13"), wake(b"\r")],
        ),
        key,
        waiting,
        drawn_waiting: 0,
    };
    port::drive_on(&mut port, &mut machine, app).expect("the loop");
    use privileged::Go;
    assert_eq!(
        machine.answers,
        [Go::On, Go::On, Go::On, Go::Stop, Go::On],
        "the key read during the wait ends the trial"
    );
    // a frame for each tick while apply waits, and the key's
    assert!(port.drawn_waiting >= 2, "{}", port.drawn_waiting);
}

/// A vtium console on the far side of the port: the TUI's bytes go to a
/// vtium-term terminal, and its replies come back at the next wait. Once
/// `shrink` is set, the console's grid shrinks from 100×30 to 50×15, and
/// the next look at the terminal finds the resize, as SIGWINCH brings it.
struct Shrinking {
    term: vtium_term::Terminal,
    size: Size,
    replies: Vec<u8>,
    shrink: std::rc::Rc<std::cell::Cell<bool>>,
    /// A resize the next wait hands over.
    resized: bool,
    /// The waits with nothing to hand over, after which the loop leaves.
    idle: usize,
}

impl Shrinking {
    fn new(shrink: std::rc::Rc<std::cell::Cell<bool>>) -> Shrinking {
        let mut term = vtium_term::Terminal::new(100, 30, 0);
        term.set_version("vtium(test)").expect("printable");
        Shrinking {
            term,
            size: Size::grid(100, 30),
            replies: Vec::new(),
            shrink,
            resized: false,
            idle: 0,
        }
    }

    /// Shrinks the console once `shrink` is set: the terminal first, then
    /// the size the port reports, as vtium sizes the pty.
    fn follow(&mut self) {
        if self.shrink.get() && self.size.cols == 100 {
            self.term.resize(50, 15);
            self.size = Size::grid(50, 15);
            self.resized = true;
        }
    }

    /// The console's screen as text, a line for each row.
    fn screen(&self) -> String {
        let s = self.term.screen();
        (0..s.rows())
            .map(|r| {
                let line = s.line(r).expect("a row");
                let text: String = line
                    .cells()
                    .iter()
                    .map(|&c| match line.glyph(c) {
                        vtium_term::Glyph::Char(ch) => ch.to_string(),
                        vtium_term::Glyph::Cluster(s) => s.to_owned(),
                        vtium_term::Glyph::Empty => " ".to_owned(),
                    })
                    .collect();
                format!("{}\n", text.trim_end())
            })
            .collect()
    }
}

impl port::Port for Shrinking {
    fn size(&mut self) -> Size {
        self.size
    }
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        let mut rest = bytes;
        while !rest.is_empty() {
            let taken = self.term.input(rest);
            let _ = self.term.take_font_request();
            rest = rest.get(taken..).unwrap_or_default();
        }
        self.replies.extend(self.term.take_replies());
        Ok(())
    }
    fn arm(&mut self, _after: std::time::Duration) {}
    fn wait(&mut self) -> std::io::Result<Vec<Wake>> {
        self.follow();
        if std::mem::take(&mut self.resized) {
            return Ok(vec![Wake::Resize]);
        }
        if !self.replies.is_empty() {
            return Ok(vec![Wake::Bytes(std::mem::take(&mut self.replies))]);
        }
        // nothing comes: a hangup, and then the waits of a TUI leaving
        self.idle += 1;
        assert!(self.idle < 10, "the loop never left");
        Ok(vec![if self.idle == 1 {
            Wake::Signal(1)
        } else {
            Wake::Timeout
        }])
    }
    fn pending(&mut self, _within: std::time::Duration) -> std::io::Result<bool> {
        self.follow();
        Ok(self.resized || !self.replies.is_empty())
    }
    fn step_aside(
        &mut self,
        aside: &mut dyn FnMut() -> std::io::Result<()>,
    ) -> std::io::Result<()> {
        aside()
    }
}

/// A machine whose privileged step runs a trial on VT 3 that shrinks the
/// console under the TUI, as a look in a bigger font does, and is kept.
struct Shrinks {
    installed: Installed,
    shrink: std::rc::Rc<std::cell::Cell<bool>>,
    saved: std::rc::Rc<std::cell::Cell<bool>>,
}

impl Loop for Shrinks {
    fn devices(&mut self) -> Option<Present> {
        None
    }
    fn ready_font(&mut self, _source: &Path) -> Result<Ready, String> {
        Err(String::new())
    }
    fn installed(&mut self) -> Result<Installed, String> {
        Ok(self.installed.clone())
    }
    fn save_watched(
        &mut self,
        _name: &str,
        _plan: &Plan,
        _before: privileged::Before<'_>,
        watch: privileged::Watch<'_>,
    ) -> Result<Saved, String> {
        watch(Some("trial wait 3"));
        self.shrink.set(true);
        watch(Some("trial shown 3"));
        watch(Some("trial kept 3"));
        self.saved.set(true);
        Err("trial wait 3\ntrial shown 3\ntrial kept 3\n".to_owned())
    }
}

/// A source that presses Ctrl+S twice, which saves, and once the TUI
/// rests after the save, notes the size it rests at and leaves.
struct Saves {
    keys: std::collections::VecDeque<Key>,
    saved: std::rc::Rc<std::cell::Cell<bool>>,
    rested: Option<Size>,
}

impl port::Source for Saves {
    fn rested(&mut self, app: &App) -> port::Next {
        if let Some(key) = self.keys.pop_front() {
            return port::Next::Event(Event::Key(key));
        }
        if self.saved.get() {
            self.rested = Some(app.size());
            return port::Next::Leave(0);
        }
        port::Next::Idle
    }
    fn stop(&mut self) -> Option<vtium_config_core::ui::Message> {
        None
    }
    fn before_real(&mut self, _command: &str) -> Result<(), String> {
        Ok(())
    }
    fn left(&mut self, _app: &App, status: u8) -> u8 {
        status
    }
}

/// A console that shrinks to 50×15 while Save's privileged step runs a
/// trial, as a look in a bigger font shrinks it, leaves the TUI drawing
/// the whole screen for 50×15, and the TUI rests again once the step
/// ends: what the resize asks the console goes once the step ends, so
/// its answer comes, and a macro plays on. Before, the watch on the step
/// dropped what the resize asked, and the TUI waited for its answer for
/// good, so tier 3's use case stopped after the save (#524).
#[test]
fn a_console_that_shrinks_during_the_trial_gets_the_screen_for_its_size_and_the_tui_rests_after() {
    let (app, ..) = app(Machine::Map, (100, 30));
    let shrink = std::rc::Rc::new(std::cell::Cell::new(false));
    let saved = std::rc::Rc::new(std::cell::Cell::new(false));
    let mut machine = Shrinks {
        installed: installed(&app),
        shrink: std::rc::Rc::clone(&shrink),
        saved: std::rc::Rc::clone(&saved),
    };
    let mut port = Shrinking::new(shrink);
    let mut source = Saves {
        keys: [Key::ctrl('s'), Key::ctrl('s')].into(),
        saved,
        rested: None,
    };
    let left = port::drive_with(&mut port, &mut machine, app, Some(&mut source)).expect("the loop");
    assert_eq!(left.status, 0, "the source left once the TUI rested");
    assert_eq!(source.rested, Some(Size::grid(50, 15)));
    let line = vtium_config_tui::words::too_small(
        vtium_config_tui::app::MIN_SIZE.0,
        vtium_config_tui::app::MIN_SIZE.1,
        50,
        15,
    );
    let screen = port.screen();
    assert_eq!(screen.lines().count(), 15);
    assert!(reads_whole(&screen, &line), "{screen}");
}

/// Whether `screen` reads as the whole screen below the minimum size with
/// nothing else on it: `line`, broken between words over its first rows,
/// and every row after them empty.
fn reads_whole(screen: &str, line: &str) -> bool {
    let rows: Vec<&str> = screen.lines().collect();
    let shown = rows.iter().take_while(|r| !r.is_empty()).count();
    rows[..shown].join(" ") == line && rows[shown..].iter().all(|r| r.is_empty())
}

/// `plan`, as Save hands it to the loop from a review of `app`'s open
/// document: with the draft the review showed.
fn reviewed_plan(app: &App, plan: Plan) -> Plan {
    Plan {
        reviewed: Some(Box::new(app.shared().document().content().clone())),
        ..plan
    }
}
