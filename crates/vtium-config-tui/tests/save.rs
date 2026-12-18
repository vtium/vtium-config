//! Save: the review, the screen for a file changed on disk, settling the
//! lines both sides changed, and the privileged step. Each test drives the
//! App with a key, or with what the loop hands back, over the screen map's
//! machine or the large machine, and checks the state, the screen and the
//! effects that come out. One test drives the whole loop over a machine in
//! a folder of its own, with the stand-in privileged step: the binary's
//! `apply DIR`, run as the user into that folder.
//!
//! The screens are kept as snapshots under `tests/snapshots/`, each with
//! four screens: the screen map's machine and the large machine, each at
//! 100×30 and at 80×25.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use std::ffi::OsString;

use vtium_config_core::document::{Base, Change, Documents, Edit, Installed, OnDisk};
use vtium_config_core::draft::{Accepts, After, Plan};
use vtium_config_core::drafts::Session;
use vtium_config_core::effect::{Offer, Parts};
use vtium_config_core::flowmodel::Present;
use vtium_config_core::places::Paths;
use vtium_config_core::store::Store;
use vtium_config_core::ui::{Effect, Op, Shared};
use vtium_config_core::vts::Question;
use vtium_config_tui::BoxTab;
use vtium_config_tui::app::{App, Event, Size};
use vtium_config_tui::live::machine::{Machine as Loop, Ready};
use vtium_config_tui::port::{self, Wake};
use vtium_config_tui::save::review::Review;
use vtium_config_tui::save::{Came, Changed, Save, Saved, Screen, Step, privileged};
use vtium_config_tui::sheets::Sheet;
use vtium_config_tui::sheets::problems::{Goes, Problem};
use vtium_config_widgets::frame::{Options, Regions};
use vtium_config_widgets::keys::{Code, Key};

use common::{Log, Machine, SIZES, app, app_mono, draw, keys, plain, press, text};

/// `plan`, as Save hands it to the loop from a review of `app`'s open
/// document: with the draft the review showed.
fn reviewed_plan(app: &App, plan: Plan) -> Plan {
    Plan {
        reviewed: Some(Box::new(app.shared().document().content().clone())),
        ..plan
    }
}

/// Ctrl+S.
fn ctrl_s() -> Key {
    Key::ctrl('s')
}

/// What the open document counts against, as the loop reads it again.
fn installed(app: &App) -> Installed {
    app.shared().document().installed().clone()
}

/// The installed file as the loop reads it, with `text` as vtium.conf.
fn on_disk(app: &App, text: &str) -> Installed {
    Installed {
        text: Some(text.to_owned()),
        ..installed(app)
    }
}

/// Ctrl+S, then the loop's read of `read`: the review.
fn open(app: &mut App, read: Installed) {
    assert_eq!(press(app, ctrl_s()), vec![Effect::Desk(Op::Prepare)]);
    app.event(Event::Save(Came::Read(Ok(read))));
}

/// The installed file of `machine` with a change that touches none of the
/// person's lines: the top level's font size.
fn elsewhere(installed: &str) -> String {
    installed.replacen("font-size=12", "font-size=13", 1)
}

/// Each screen of `make` on both machines at both sizes, checked for its
/// width and its marks without color, kept as the snapshot `name`.
fn screens(name: &str, make: impl Fn(&mut App, Machine)) {
    let mut out = String::new();
    for machine in Machine::BOTH {
        for size in SIZES {
            let (mut color, _, _) = app(machine, size);
            make(&mut color, machine);
            let (mut mono, _, _) = app_mono(machine, size);
            make(&mut mono, machine);
            let what = format!("{name} on {} at {}x{}", machine.name(), size.0, size.1);
            let (a, b) = (draw(&color), draw(&mono));
            common::rows_fit(&a, &what);
            common::marks_survive_without_color(&a, &b, &what);
            out.push_str(&format!("== {what}\n{}", common::snapshot_text(&b)));
        }
    }
    common::snapshot(name, &out);
}

#[test]
fn ctrl_s_reads_the_installed_file_again_then_opens_the_review() {
    for machine in Machine::BOTH {
        for size in SIZES {
            let (mut app, _, _) = app(machine, size);
            let read = installed(&app);
            open(&mut app, read);
            assert_eq!(app.node(), "any.save");
            let screen = text(&app);
            assert!(screen.contains("Save to /etc/vtium/vtium.conf"), "{screen}");
            // the change in words; its line of vtium.conf waits behind [w]
            let heading = vtium_config_tui::save::words::CHANGES_HEADING;
            assert!(screen.contains(heading), "{screen}");
            assert!(screen.contains(" uses "), "{screen}");
            assert!(screen.contains(" at 11 pt."), "{screen}");
            assert!(!screen.contains("+font-size = 11"), "{screen}");
            assert!(screen.contains("[Ctrl+S] Save"), "{screen}");
        }
    }
    screens("save-review", |app, _| {
        let read = installed(app);
        open(app, read);
    });
}

#[test]
fn the_review_lists_each_color_scheme_the_save_changes() {
    use vtium_config_core::document::SchemeEdit;
    for machine in Machine::BOTH {
        let mut shared = machine.shared();
        let before = shared.document().count();
        shared
            .change(Change::new(
                "color scheme mine",
                Edit::Scheme {
                    scheme: "mine".to_owned(),
                    edit: SchemeEdit::Keep("background = #202020\n".to_owned()),
                },
            ))
            .expect("made");
        assert_eq!(shared.document().count(), before + 1, "one change more");
        let told: Vec<String> = Review::of(&shared)
            .lines()
            .into_iter()
            .map(|(line, _)| line)
            .collect();
        assert!(told.iter().any(|l| l == "   1 color scheme"), "{told:#?}");
        let lines = whole_lines(&shared);
        let at = lines
            .iter()
            .position(|l| l == " Color schemes that Save changes")
            .unwrap_or_else(|| panic!("no schemes in {lines:#?}"));
        assert_eq!(
            lines.get(at + 1).map(String::as_str),
            Some("        +mine  (added)")
        );
    }
}

/// The review's lines with `[w]` on: the whole file, then each font set,
/// color scheme and activation with its path.
fn whole_lines(shared: &Shared) -> Vec<String> {
    let mut review = Review::of(shared);
    review.toggle_whole();
    review.lines().into_iter().map(|(line, _)| line).collect()
}

/// The review's last lines, after the problems: when each part of the
/// change takes effect.
fn takes_effect(shared: &Shared) -> Vec<String> {
    let lines: Vec<String> = Review::of(shared)
        .lines()
        .into_iter()
        .map(|(line, _)| line)
        .collect();
    let after = lines
        .iter()
        .rposition(|l| l.is_empty())
        .expect("a blank line before the last part");
    lines.get(after + 1..).expect("the last part").to_vec()
}

/// The review's lines on when an install of `parts` takes effect, each
/// indented a column, as the review shows them: the system's files, saved
/// through sudo, with the restart offered before saving.
fn effect_lines(parts: Parts) -> Vec<String> {
    let mut out: Vec<String> = vtium_config_core::effect::words::takes_effect(Parts {
        system: true,
        sudo: false,
        offer: Offer::BeforeSaving,
        ..parts
    })
    .into_iter()
    .map(|line| format!(" {line}"))
    .collect();
    // the review names the command Save runs under sudo last
    out.push(format!(" {}", vtium_config_tui::save::words::RUNS_SUDO));
    out
}

/// The map machine's document with an activation of a font, the batch
/// file's change.
fn activate(shared: &mut Shared) {
    shared
        .change(Change::new(
            "Terminus active",
            Edit::Active {
                path: std::path::PathBuf::from("/usr/share/fonts/misc/ter-u16n.psf.gz"),
                change: Some(vtium_config_core::batch::Change::Activate),
            },
        ))
        .expect("activated");
}

/// A save that changes vtium.conf alone takes effect when each running
/// vtium reloads it, and vtium-config asks before saving to restart vtium
/// where a change waits for a restart.
#[test]
fn the_review_says_a_change_to_vtium_conf_applies_on_a_reload() {
    let shared = Machine::Map.shared();
    assert_eq!(
        takes_effect(&shared),
        effect_lines(Parts {
            conf: true,
            ..Parts::default()
        })
    );
}

/// A save that only activates or deactivates takes effect at once, when
/// each running vtium reloads, and vtium-config offers no restart.
#[test]
fn the_review_says_an_activation_alone_applies_at_once() {
    let mut shared = Machine::Map.shared();
    let installed = shared.document().installed().text.clone();
    shared
        .change(Change::new(
            "the installed text",
            Edit::Text(installed.unwrap_or_default()),
        ))
        .expect("taken back");
    activate(&mut shared);
    assert_eq!(
        takes_effect(&shared),
        effect_lines(Parts {
            batch: true,
            ..Parts::default()
        })
    );
}

/// A save that changes vtium.conf and activates a font says when each
/// part takes effect.
#[test]
fn the_review_says_when_each_part_of_a_mixed_save_applies() {
    let mut shared = Machine::Map.shared();
    activate(&mut shared);
    assert_eq!(
        takes_effect(&shared),
        effect_lines(Parts {
            conf: true,
            batch: true,
            ..Parts::default()
        })
    );
}

/// A save to the directory `--configdir` names, which the vtium on each VT
/// does not read, offers no restart and asks for no password.
#[test]
fn the_review_of_a_save_to_another_directory_offers_no_restart() {
    let mut shared = Machine::Map.shared();
    activate(&mut shared);
    shared.installs.target = std::path::PathBuf::from("/srv/tries/vtium.conf");
    assert_eq!(
        takes_effect(&shared),
        [format!(
            " {}",
            vtium_config_core::effect::words::elsewhere()
        )]
    );
}

/// Each line on when the change takes effect fits the sheet at 80
/// columns, inside its frame and its margins: 76 characters, whichever
/// way vtium-config offers the restart.
#[test]
fn every_line_on_when_a_save_applies_fits_at_80_columns() {
    use vtium_config_core::effect::words::takes_effect;
    use vtium_config_core::effect::{Offer, Parts};
    for offer in [
        Offer::BeforeSaving,
        Offer::AfterInstalling,
        Offer::PrintsCommands,
    ] {
        for bits in 0u8..64 {
            let parts = Parts {
                conf: bits & 1 != 0,
                font_sets: bits & 2 != 0,
                schemes: bits & 4 != 0,
                batch: bits & 8 != 0,
                system: bits & 16 != 0,
                sudo: bits & 32 != 0,
                offer,
            };
            for line in takes_effect(parts) {
                let shown = format!(" {line}");
                assert!(shown.chars().count() <= 76, "{parts:?}: {shown}");
            }
        }
    }
}

/// Away from the console, as over ssh, the review says what this Save
/// does, each line whole at 80 columns: it installs with no trial, the
/// running sessions stay as they are, and the next login on each VT takes
/// the change. F1's list of the review's keys says the same of [Ctrl+S],
/// in place of the key table's live trial, which a Save at the console
/// runs.
///
/// References:
/// - The steering session's call on the hands-on walk of 2026-12-17, finding W6: every Save message and its help say what this Save will do.
#[test]
fn a_save_away_from_the_console_says_what_it_does_whole_at_80_columns() {
    use vtium_config_tui::save::words;
    let mut shared = Machine::Map.shared();
    shared.installs.away = true;
    let lines = takes_effect(&shared);
    for said in [words::AWAY, words::AWAY_NEXT_LOGIN] {
        assert!(lines.contains(&format!(" {said}")), "{lines:?}");
    }
    for line in &lines {
        assert!(line.chars().count() <= 76, "{line}");
    }
    let target = shared.installs.target.clone();
    let save = Save::new(
        Screen::Review(Review::of(&shared)),
        shared.document().installed().clone(),
        target.clone(),
    );
    let means = save.means("ctrl-s.layer.save").expect("Save's own words");
    assert_eq!(means, words::save_away_key(&target));
    assert!(!means.contains("live trial"), "{means}");
    assert_eq!(save.means("esc.layer.save"), None);
    // at the console, the key table's words stand
    shared.installs.away = false;
    let at_console = Save::new(
        Screen::Review(Review::of(&shared)),
        shared.document().installed().clone(),
        target,
    );
    assert_eq!(at_console.means("ctrl-s.layer.save"), None);
}

/// A new color scheme, which New activates in the same change, is listed
/// under the color schemes the save activates, and the heading counts it
/// as a change to the active color schemes, not to the active fonts.
#[test]
fn the_review_lists_a_color_scheme_s_activation_apart_from_the_fonts() {
    for machine in Machine::BOTH {
        let mut shared = machine.shared();
        let folder = shared.found.palettes.own_folder().to_path_buf();
        shared
            .change(Change::new(
                "make the color scheme mine",
                vtium_config_core::schemes::created("mine", "background = #202020\n", &folder),
            ))
            .expect("made");
        let told: Vec<String> = Review::of(&shared)
            .lines()
            .into_iter()
            .map(|(line, _)| line)
            .collect();
        assert!(
            told.iter().any(|l| l == "   1 color scheme activation"),
            "{told:#?}"
        );
        assert!(
            !told.iter().any(|l| l.contains("font activation")),
            "{told:#?}"
        );
        let lines = whole_lines(&shared);
        assert!(
            !lines
                .iter()
                .any(|l| l == " Fonts that Save activates or deactivates"),
            "{lines:#?}"
        );
        let at = lines
            .iter()
            .position(|l| l == " Color schemes that Save activates or deactivates")
            .unwrap_or_else(|| panic!("no activations in {lines:#?}"));
        assert_eq!(
            lines.get(at + 1),
            Some(&format!(
                "        +{}",
                folder.join("mine.palette").display()
            ))
        );
    }
}

/// Each kind of resource the save activates or deactivates has its own
/// heading behind `[w]`, told apart by the path alone: a pointer theme, a
/// color map and a shader are no fonts. The review in words counts the
/// activations of each kind on a line of its own, each line short enough
/// for 80 columns, as each heading is.
#[test]
fn the_review_gives_each_kind_of_resource_its_own_heading() {
    use vtium_config_core::batch::Change as Batch;
    let active = |path: &str, change: Batch| Edit::Active {
        path: std::path::PathBuf::from(path),
        change: Some(change),
    };
    let counts = |shared: &Shared| -> Vec<String> {
        let lines = Review::of(shared).lines();
        lines
            .into_iter()
            .map(|(l, _)| l)
            .filter(|l| l.ends_with("activation") || l.ends_with("activations"))
            .collect()
    };
    for machine in Machine::BOTH {
        let mut shared = machine.shared();
        shared
            .change(Change::new(
                "activate a pointer theme",
                active("/usr/share/icons/Test-Theme", Batch::Activate),
            ))
            .expect("made");
        assert_eq!(counts(&shared), ["   1 pointer theme activation"]);
        let mut shared = machine.shared();
        shared
            .change(Change::new(
                "activate an effect and a pointer theme",
                Edit::All(vec![
                    active("/usr/share/icons/Test-Theme", Batch::Activate),
                    active("/etc/vtium/looks/test-map.cube", Batch::Activate),
                    active("/etc/vtium/looks/test-crt.vtshader", Batch::Activate),
                    active("/etc/vtium/looks/test-glow.vtshader", Batch::Activate),
                ]),
            ))
            .expect("made");
        let told = counts(&shared);
        assert_eq!(
            told,
            [
                "   1 pointer theme activation",
                "   1 color map activation",
                "   2 shader activations",
            ]
        );
        assert!(told.iter().all(|l| l.chars().count() <= 80), "{told:#?}");
        let lines = whole_lines(&shared);
        assert!(
            !lines
                .iter()
                .any(|l| l == " Fonts that Save activates or deactivates"),
            "{lines:#?}"
        );
        for (heading, first) in [
            (
                " Pointer themes that Save activates or deactivates",
                "/usr/share/icons/Test-Theme",
            ),
            (
                " Color maps that Save activates or deactivates",
                "/etc/vtium/looks/test-map.cube",
            ),
            (
                " Shaders that Save activates or deactivates",
                "/etc/vtium/looks/test-crt.vtshader",
            ),
        ] {
            let at = lines
                .iter()
                .position(|l| l == heading)
                .unwrap_or_else(|| panic!("no {heading} in {lines:#?}"));
            assert_eq!(lines.get(at + 1), Some(&format!("        +{first}")));
        }
        assert!(
            lines
                .iter()
                .skip(1)
                .filter(|l| l.contains("activates or deactivates"))
                .all(|l| l.chars().count() <= 80),
            "{lines:#?}"
        );
    }
}

#[test]
fn w_shows_the_whole_file_and_esc_goes_back_without_saving() {
    let (mut app, _, _) = app(Machine::Map, (100, 30));
    let read = installed(&app);
    open(&mut app, read);
    keys(&mut app, &["w"]);
    let screen = text(&app);
    assert!(
        screen.contains(vtium_config_tui::save::words::WHOLE_FILE),
        "{screen}"
    );
    assert!(screen.contains("[display-group desk]"), "{screen}");
    keys(&mut app, &["w"]);
    assert!(!text(&app).contains(vtium_config_tui::save::words::WHOLE_FILE));
    assert!(press(&mut app, plain(Code::Escape)).is_empty());
    assert_eq!(app.node(), "fonts");
    assert_eq!(app.shared().document().count(), 1);
}

#[test]
fn ctrl_s_or_enter_on_the_review_saves_and_ctrl_z_does_nothing_there() {
    let (mut app, fonts, _) = app(Machine::Map, (100, 30));
    // a change of the person's, so Ctrl+Z would have a step to undo
    keys(&mut app, &["Space"]);
    let steps = app.shared().documents.history().to_undo().cloned();
    assert!(steps.is_some());
    let read = installed(&app);
    open(&mut app, read);
    let text_before = app.shared().document().text().to_owned();
    for key in [Key::ctrl('z'), Key::ctrl('y')] {
        assert!(press(&mut app, key).is_empty());
        assert_eq!(app.node(), "any.save");
        assert_eq!(app.shared().document().text(), text_before);
        assert_eq!(app.shared().documents.history().to_undo().cloned(), steps);
    }
    assert_eq!(
        press(&mut app, ctrl_s()),
        vec![Effect::Install(reviewed_plan(&app, Plan::default()))]
    );
    assert!(app.shared().installs.running);
    // Enter saves too
    let (mut app, _, _) = common::app(Machine::Large, (80, 25));
    let read = installed(&app);
    open(&mut app, read);
    assert_eq!(
        press(&mut app, plain(Code::Enter)),
        vec![Effect::Install(reviewed_plan(&app, Plan::default()))]
    );
    // no key of the review reached the tab
    assert!(fonts.borrow().iter().all(|a| !a.row.contains("save")));
}

#[test]
fn a_save_that_went_through_moves_the_base_and_the_mark_goes() {
    for machine in Machine::BOTH {
        let (mut app, _, _) = app(machine, (100, 30));
        let read = installed(&app);
        open(&mut app, read);
        press(&mut app, ctrl_s());
        let now = app.shared().document().text().to_owned();
        let saved = Saved::done(on_disk(&app, &now), "installed draft".to_owned());
        app.event(Event::Save(Came::Saved(Ok(saved))));
        // with nothing more to say, Save closes, and the message row says
        // that the configuration is saved
        let shared = app.shared();
        assert_eq!(shared.document().count(), 0);
        assert_eq!(shared.document().content().base, Base::of(Some(&now)));
        assert!(!shared.installs.running);
        assert_eq!(app.node(), "fonts");
        let message = shared.message.as_ref().expect("the done line");
        assert!(
            message
                .line
                .starts_with("Saved /etc/vtium/vtium.conf: 1 change. History keeps the old file."),
            "{}",
            message.line
        );
        assert_eq!(message.more.as_deref(), Some("installed draft"));
        assert!(!text(&app).contains("not saved"));
        assert_eq!(app.farewell(), None);
    }
}

/// The App over the screen map's machine, at `size`, with saves going to
/// `target`, as under `--configdir`.
fn saving_to(target: &str, size: (u16, u16)) -> App {
    let mut shared = Machine::Map.shared();
    shared.installs.target = target.into();
    let tabs: Vec<BoxTab> = vec![Box::new(common::Looks {
        log: Log::default(),
    })];
    App::new(tabs, shared, Size::grid(size.0, size.1), true)
}

/// Opens the review over `app` and saves, and returns the review's
/// screen and the done line.
fn review_and_save(app: &mut App) -> (String, String) {
    let read = installed(app);
    open(app, read);
    let review = text(app);
    press(app, ctrl_s());
    let now = app.shared().document().text().to_owned();
    let saved = Saved::done(on_disk(app, &now), "installed draft".to_owned());
    app.event(Event::Save(Came::Saved(Ok(saved))));
    let line = app.shared().message.as_ref().expect("the done line");
    (review, line.line.clone())
}

#[test]
fn save_names_the_file_it_saves_under_a_configdir() {
    for size in SIZES {
        let mut app = saving_to("/home/me/try/vtium.conf", size);
        let (review, done) = review_and_save(&mut app);
        assert!(
            review.contains("┌ Save to /home/me/try/vtium.conf "),
            "{review}"
        );
        // the review names the folder vtium reads, and never the
        // system's file as the one it saves
        assert!(!review.contains(vtium_settings::CONF_FILE), "{review}");
        assert!(
            done.starts_with("Saved /home/me/try/vtium.conf: 1 change."),
            "{done}"
        );
    }
}

#[test]
fn a_long_path_is_cut_before_its_file_name_and_fits_80_columns() {
    let deep = format!("/home/me/{}vtium.conf", "a-folder-of-tries/".repeat(6));
    let mut app = saving_to(&deep, (80, 25));
    let read = installed(&app);
    open(&mut app, read);
    let buf = draw(&app);
    common::rows_fit(&buf, "the review with a long path");
    let title = text(&app)
        .lines()
        .find(|l| l.contains("Save to"))
        .map(str::to_owned);
    let title = title.expect("the title row");
    assert!(title.contains("Save to …/"), "{title}");
    assert!(title.contains("a-folder-of-tries/vtium.conf "), "{title}");
    let (_, done) = review_and_save(&mut saving_to(&deep, (80, 25)));
    let named = done.split(':').next().unwrap_or_default();
    assert!(named.starts_with("Saved …/"), "{done}");
    assert!(named.ends_with("/vtium.conf"), "{done}");
    assert!(
        vtium_config_widgets::canvas::cells(named) <= 70,
        "the done line names the file within 80 columns: {done}"
    );
}

#[test]
fn a_save_that_failed_keeps_the_changes_and_says_why() {
    let (mut app, _, _) = app(Machine::Map, (100, 30));
    let read = installed(&app);
    open(&mut app, read);
    press(&mut app, ctrl_s());
    let why =
        "Nothing installed: sudo refused to run vtium-config apply.\n[sudo] password for user:";
    app.event(Event::Save(Came::Saved(Err(why.to_owned()))));
    assert_eq!(app.shared().document().count(), 1);
    assert_eq!(app.node(), "any.save.done");
    press(&mut app, plain(Code::Enter));
    assert_eq!(app.node(), "fonts");
    let message = app.shared().message.as_ref().expect("the line");
    assert_eq!(
        message.line,
        "Nothing saved: Nothing installed: sudo refused to run vtium-config apply. [F1] More"
    );
    assert_eq!(message.more.as_deref(), Some(why));
}

#[test]
fn with_nothing_changed_ctrl_s_and_file_save_open_the_review() {
    for machine in Machine::BOTH {
        let (mut app, _, _) = app(machine, (100, 30));
        // the installed file now holds the person's change
        let now = app.shared().document().text().to_owned();
        let read = on_disk(&app, &now);
        open(&mut app, read);
        assert_eq!(app.node(), "any.save");
        assert_eq!(app.shared().document().count(), 0);
        let screen = text(&app);
        assert!(
            screen.contains(vtium_config_tui::save::words::SAME_AGAIN),
            "{screen}"
        );
        assert_eq!(
            press(&mut app, ctrl_s()),
            vec![Effect::Install(reviewed_plan(&app, Plan::default()))]
        );
        // File › Save… acts with nothing changed too
        keys(&mut app, &["Esc", "Alt-F"]);
        assert_eq!(
            press(&mut app, Key::char('s')),
            vec![Effect::Desk(Op::Prepare)]
        );
    }
    screens("save-nothing", |app, _| {
        let now = app.shared().document().text().to_owned();
        let read = on_disk(app, &now);
        open(app, read);
    });
}

#[test]
fn ctrl_s_saves_from_a_look_s_card() {
    for machine in Machine::BOTH {
        let (mut app, _, _) = app(machine, (80, 25));
        keys(&mut app, &["Alt-L", "Enter"]);
        let node = app.node();
        assert_eq!(node, "looks.look", "a look's card is open");
        assert_eq!(press(&mut app, ctrl_s()), vec![Effect::Desk(Op::Prepare)]);
    }
}

/// Ctrl+S opens Save's review from every sheet, with no Escape first:
/// Manage configurations, a snapshot of History and its changes, Problems,
/// Find, New… and F1's help. The review opens over the sheet, and Escape
/// there goes back to it. The sheet's bar offers `[Ctrl+S] Save` where it
/// has room for it, and leaves it off where it has none, as Manage's bar
/// at 80 columns.
#[test]
fn ctrl_s_saves_from_every_sheet() {
    let sheets: [(&[&str], &str); 7] = [
        (&["Alt-F", "o", "Up", "Enter"], "any.menu.file.manage"),
        (&["Alt-F", "h", "Enter"], "any.history.version"),
        (&["Alt-F", "h", "Enter", "v"], "any.history.view"),
        (&["Alt-P"], "any.problems"),
        (&["Alt-P", "Ctrl-F"], "any.find"),
        (&["Alt-F", "n"], "any.new"),
        (&["F1"], "any.about"),
    ];
    for machine in Machine::BOTH {
        for size in SIZES {
            for (opens, node) in sheets {
                let (mut app, _, _) = app(machine, size);
                keys(&mut app, opens);
                assert_eq!(app.node(), node, "{opens:?}");
                let shown = text(&app);
                let offered = shown.contains("[Ctrl+S] Save");
                if node == "any.menu.file.manage" {
                    assert!(!offered, "Manage's bar has no room:\n{shown}");
                } else if size.0 > 80 {
                    assert!(offered, "{node} at {size:?}:\n{shown}");
                }
                let read = installed(&app);
                open(&mut app, read);
                assert_eq!(app.node(), "any.save", "{node}");
                keys(&mut app, &["Esc"]);
                assert_eq!(app.node(), node, "Escape goes back to {node}");
            }
        }
    }
}

#[test]
fn a_file_changed_on_disk_is_saved_over_and_save_asks_nothing() {
    for machine in Machine::BOTH {
        let (mut app, _, _) = app(machine, (80, 25));
        let mine = app.shared().document().text().to_owned();
        let disk = elsewhere(&installed(&app).text.expect("installed"));
        let read = on_disk(&app, &disk);
        open(&mut app, read);
        // the review, with no question about the file on disk
        assert_eq!(app.node(), "any.save");
        assert_eq!(app.shared().document().text(), mine);
        assert_eq!(
            app.shared().document().content().base,
            Base::of(Some(&disk))
        );
        // the review counts the person's text against the file on disk
        assert!(
            text(&app).contains("The setting font-size is 12."),
            "{}",
            text(&app)
        );
        assert_eq!(
            press(&mut app, ctrl_s()),
            vec![Effect::Install(reviewed_plan(&app, Plan::default()))]
        );
    }
    // with no change of the person's, the change on disk goes too, since
    // Save writes what vtium-config shows
    let (mut app, _, _) = app(Machine::Map, (100, 30));
    let shown = installed(&app).text.expect("installed");
    let read = on_disk(&app, &shown);
    open(&mut app, read);
    keys(&mut app, &["Esc"]);
    let disk = elsewhere(&shown);
    let read = on_disk(&app, &disk);
    open(&mut app, read);
    assert_eq!(app.node(), "any.save");
    assert!(
        text(&app).contains("The setting font-size is 12."),
        "{}",
        text(&app)
    );
    screens("save-over-disk", |app, _| {
        let disk = elsewhere(&installed(app).text.expect("installed"));
        let read = on_disk(app, &disk);
        open(app, read);
    });
}

/// A file changed on disk whose new base cannot be recorded leaves the
/// review closed, and the message row says why, since a save would count
/// against the old base.
#[test]
fn a_base_that_cannot_be_recorded_leaves_the_review_closed_and_says_why() {
    use std::os::unix::fs::PermissionsExt;
    let (_paths, store, mut app) = changed("base-refused");
    let name = app.shared().document().name().to_owned();
    let draft = store.draft_path(&name).expect("the draft's path");
    let folder = draft.parent().expect("the drafts' folder").to_path_buf();
    let mode = |m: u32| {
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(m)).expect("mode");
    };
    mode(0o555);
    let read = on_disk(&app, DISK);
    open(&mut app, read);
    mode(0o755);
    assert_ne!(app.node(), "any.save");
    let message = app.shared().message.as_ref().expect("the line");
    assert!(
        message.line.contains(&folder.display().to_string()),
        "{}",
        message.line
    );
}

/// A problem of the check's, for the review.
fn problem(stops: bool, line: &str) -> Problem {
    Problem {
        stops,
        place: "Flow".to_owned(),
        line: line.to_owned(),
        more: None,
        goes: Goes::Item {
            tab: "flow",
            item: None,
        },
        fix: vtium_config_core::fixes::Fix::new(vtium_config_core::fixes::Kind::NoRoute),
        key: vtium_config_core::fixes::Kind::NoRoute.label().to_owned(),
    }
}

/// A review of `machine`'s document with `problems`, as the sheet Save
/// opens.
fn review_with(machine: Machine, problems: Vec<Problem>) -> Save {
    let shared = machine.shared();
    let review = Review::of(&shared).with_problems(problems);
    Save::new(
        Screen::Review(review),
        shared.document().installed().clone(),
        shared.installs.target.clone(),
    )
}

#[test]
fn a_problem_the_check_refuses_keeps_save_and_says_what_to_do() {
    let stop = problem(true, "line 9: palette = solarised needs a built-in palette");
    let warn = problem(false, "1 keyboard and 2 pointers are in no path");
    let save = review_with(Machine::Map, vec![warn.clone(), stop]);
    let Screen::Review(review) = save.screen() else {
        panic!("the review");
    };
    assert!(review.refused());
    assert!(!review.no_route_only());
    // Save stays on the bar, since it asks before it saves anyway
    assert!(save.bar().buttons.iter().any(|b| b.key == "Ctrl+S"));
    let ok = review_with(Machine::Map, vec![warn]);
    assert!(ok.bar().buttons.iter().any(|b| b.key == "Ctrl+S"));
    let Screen::Review(ok) = ok.screen() else {
        panic!("the review");
    };
    assert!(!ok.refused());
    // the check's own words for a file with no complete route, which the
    // Problems list counts as a warning, still make Save ask
    let missing = vtium_settings::Missing::NoDisplay {
        display: vtium_settings::Quoted::path(std::path::Path::new("DP-8")),
        rule: Some(3),
    };
    for stops in [true, false] {
        let no_route = problem(stops, &missing.to_string());
        let Screen::Review(r) = review_with(Machine::Map, vec![no_route]).screen().clone() else {
            panic!("the review");
        };
        assert!(r.refused() && r.no_route_only(), "stops {stops}");
    }
    // the sheet alone, as it draws over the viewer
    let mut out = String::new();
    for machine in Machine::BOTH {
        for (cols, rows) in SIZES {
            let save = review_with(
                machine,
                vec![
                    problem(false, "1 keyboard and 2 pointers are in no path"),
                    problem(true, "line 9: palette = solarised needs a built-in palette"),
                ],
            );
            let sheet = Sheet::Save(Box::new(save));
            let area = ratatui_core::layout::Rect::new(0, 0, cols, rows);
            let regions = Regions::of(area, Options::default());
            let mut buf = ratatui_core::buffer::Buffer::empty(area);
            sheet.draw(&mut buf, &sheet.place(&regions), false);
            let what = format!("save-stopped on {} at {cols}x{rows}", machine.name());
            common::rows_fit(&buf, &what);
            let screen = common::rows(&buf).join("\n");
            let choices = vtium_config_tui::save::words::choices(1, false, false);
            let mut wanted = vec![vtium_config_tui::save::words::refused(1)];
            wanted.extend(choices.iter().take(4).map(|l| l.trim().to_owned()));
            wanted.push(vtium_config_tui::save::words::warnings(1));
            for words in &wanted {
                assert!(screen.contains(words.as_str()), "{what}: {words}\n{screen}");
            }
            out.push_str(&format!("== {what}\n{}", common::snapshot_text(&buf)));
        }
    }
    common::snapshot("save-stopped", &out);
}

/// The check's answer for the open document of `app`: it refuses the
/// file, for each of `lines`, a problem on a line of the file.
fn refused(app: &mut App, lines: &[&str]) {
    let document = app.shared().document().clone();
    let shown = vtium_config_core::fixture::shown(document.name());
    let checked = vtium_config_core::drafts::Checked {
        verdict: vtium_config_core::drafts::Verdict::Failed,
        problems: lines
            .iter()
            .map(|l| format!("{}:{l}", shown.display()))
            .collect(),
        notes: Vec::new(),
    };
    app.event(Event::Checked {
        document,
        found: Ok((checked, shown)),
    });
}

#[test]
fn save_asks_before_it_saves_a_file_the_check_refuses_and_a_yes_saves_it_anyway() {
    for machine in Machine::BOTH {
        for (cols, rows) in SIZES {
            let what = format!("{} at {cols}x{rows}", machine.name());
            let (mut app, _, _) = app(machine, (cols, rows));
            refused(
                &mut app,
                &["9: palette = solarised needs a built-in palette"],
            );
            let read = installed(&app);
            open(&mut app, read);
            assert_eq!(app.node(), "any.save", "{what}");
            // the loop draws a frame after each event
            let _ = text(&app);
            let before = app.shared().document().clone();
            // Ctrl+S asks, and saves nothing yet
            assert_eq!(press(&mut app, ctrl_s()), Vec::new(), "{what}");
            assert_eq!(app.node(), vtium_config_tui::save::QUESTION, "{what}");
            let screen = text(&app);
            let choices = vtium_config_tui::save::words::choices(1, false, true);
            for words in [
                vtium_config_core::anyway::question(vtium_config_core::anyway::Verb::Save, 1)
                    .as_str(),
                choices[2].as_str(),
                choices.last().map_or("", |l| l.trim()),
            ] {
                assert!(screen.contains(words), "{what}: {words}\n{screen}");
            }
            // Esc goes back to the review, and the draft is as it was
            keys(&mut app, &["Esc"]);
            assert_eq!(app.node(), "any.save", "{what}");
            assert_eq!(app.shared().document(), &before, "{what}");
            assert!(!app.shared().installs.running, "{what}");
            // the yes saves it, and the install bundle records the yes
            assert_eq!(press(&mut app, ctrl_s()), Vec::new(), "{what}");
            assert_eq!(
                press(&mut app, Key::char('y')),
                vec![Effect::Install(reviewed_plan(
                    &app,
                    Plan {
                        system_fonts: Vec::new(),
                        accepts: Accepts::Problems,
                        ..Plan::default()
                    }
                ))],
                "{what}"
            );
            assert!(app.shared().installs.running, "{what}");
            // the restart question keeps the yes for the save it starts
            app.event(Event::Save(Came::Saved(Ok(Saved {
                installed: installed(&app),
                said: String::new(),
                step: Step::Asks(Question {
                    restart: vec![2],
                    ..Question::default()
                }),
            }))));
            assert_eq!(app.node(), "any.save.restart", "{what}");
            assert_eq!(
                press(&mut app, Key::char('n')),
                vec![Effect::Install(reviewed_plan(
                    &app,
                    Plan {
                        accepts: Accepts::Problems,
                        after: After::Enable,
                        ..Plan::default()
                    }
                ))],
                "{what}"
            );
        }
    }
}

#[test]
fn the_question_scrolls_the_refused_problems_and_what_saving_anyway_means_into_view() {
    // a change of many lines, so the review's problems start below the
    // screen's last row at 80x25
    let mut shared = Machine::Map.shared();
    let long: String = (1..=40).map(|i| format!("# note {i}\n")).collect();
    let many = format!("{}{long}", shared.document().text());
    shared
        .change(Change::new("many lines", Edit::Text(many)))
        .expect("changed");
    let (mut app, _, _) = common::app_on(shared, (80, 25), true);
    refused(
        &mut app,
        &["9: palette = solarised needs a built-in palette"],
    );
    let read = installed(&app);
    open(&mut app, read);
    // the whole file holds the many lines, which the words leave out
    keys(&mut app, &["w"]);
    let screen = text(&app);
    assert!(!screen.contains("1 problem to fix"), "{screen}");
    assert_eq!(press(&mut app, ctrl_s()), Vec::new());
    let screen = text(&app);
    let choices = vtium_config_tui::save::words::choices(1, false, true);
    for words in [
        "1 problem to fix: vtium check-config refuses the file as it is.",
        choices.last().map_or("", |l| l.trim()),
        vtium_config_core::anyway::question(vtium_config_core::anyway::Verb::Save, 1).as_str(),
    ] {
        assert!(screen.contains(words), "{words}\n{screen}");
    }
}

#[test]
fn save_asks_the_same_question_for_a_file_with_no_complete_route() {
    let (mut app, _, _) = app(Machine::Map, (80, 25));
    let shown = vtium_config_core::fixture::shown(app.shared().document().name());
    // the check names the file and no line of it
    let document = app.shared().document().clone();
    let checked = vtium_config_core::drafts::Checked {
        verdict: vtium_config_core::drafts::Verdict::Failed,
        problems: vec![format!(
            "{}: {}",
            shown.display(),
            vtium_settings::Missing::NoDisplayRule
        )],
        notes: Vec::new(),
    };
    app.event(Event::Checked {
        document,
        found: Ok((checked, shown)),
    });
    let read = installed(&app);
    open(&mut app, read);
    assert_eq!(press(&mut app, ctrl_s()), Vec::new());
    assert_eq!(app.node(), vtium_config_tui::save::QUESTION);
    let screen = text(&app);
    let choices = vtium_config_tui::save::words::choices(1, true, false);
    for words in [
        vtium_config_core::anyway::question(vtium_config_core::anyway::Verb::Save, 1),
        choices
            .get(3)
            .map_or(String::new(), |l| l.trim().to_owned()),
    ] {
        assert!(screen.contains(words.as_str()), "{words}\n{screen}");
    }
    assert_eq!(
        press(&mut app, Key::char('y')),
        vec![Effect::Install(reviewed_plan(
            &app,
            Plan {
                system_fonts: Vec::new(),
                accepts: Accepts::Problems,
                ..Plan::default()
            }
        ))]
    );
}

/// The test machine's installed file, before anything changes.
const BASE: &str = "font-size=12\nversion = 1\n[look big]\nfont-name = proof\nfont-size = 10\n[display-group desk]\nlook = big\n[rules]\ndisplay * -> desk\ninput class:keyboard -> roaming\n";

/// The person's change: both sizes.
const MINE: &str = "font-size=14\nversion = 1\n[look big]\nfont-name = proof\nfont-size = 11\n[display-group desk]\nlook = big\n[rules]\ndisplay * -> desk\ninput class:keyboard -> roaming\n";

/// The change made on disk meanwhile: both sizes, otherwise.
const DISK: &str = "font-size=13\nversion = 1\n[look big]\nfont-name = proof\nfont-size = 12\n[display-group desk]\nlook = big\n[rules]\ndisplay * -> desk\ninput class:keyboard -> roaming\n";

/// A machine in the test's own folder, with `BASE` installed, a stand-in
/// console whose check passes every file, and an empty store.
fn folder(test: &str) -> (Paths, Store) {
    let root = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("save-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let etc = root.join("etc");
    std::fs::create_dir_all(&etc).expect("the folder");
    std::fs::write(etc.join("vtium.conf"), BASE).expect("vtium.conf");
    let vtium = root.join("vtium");
    vtium_testscript::executable(&vtium, "#!/bin/sh\nexit 0\n");
    let paths = Paths {
        configdir: etc,
        frits: Err("no font sets on this machine".to_owned()),
        drafts: root.join("bundles"),
        sudo: "sudo".into(),
        vtium: vtium.into(),
        helper: vtium_config_core::specimen::Helper::at(root.join("no-helper")),
        sys: root.join("sys"),
    };
    let store = Store {
        config: root.join("config"),
        state: root.join("state"),
    };
    (paths, store)
}

/// The machine of a folder: it reads the installed file there, and saves
/// through the stand-in privileged step, which runs `apply DIR` as the
/// binary runs it, as the user, into the folder.
struct Folder {
    paths: Paths,
    store: Store,
    /// Each command the step ran.
    ran: Vec<Vec<OsString>>,
}

impl Folder {
    fn session(&self) -> Session<'_> {
        Session {
            store: self.store.clone(),
            paths: &self.paths,
        }
    }
}

impl Loop for Folder {
    fn devices(&mut self) -> Option<Present> {
        None
    }

    fn ready_font(&mut self, _source: &std::path::Path) -> Result<Ready, String> {
        Err("no fonts here".to_owned())
    }

    fn installed(&mut self) -> Result<Installed, String> {
        privileged::read(&self.session())
    }

    fn save(&mut self, name: &str, plan: &Plan) -> Result<Saved, String> {
        self.save_logged(name, plan, &mut |_| Ok(()))
    }

    fn save_logged(
        &mut self,
        name: &str,
        plan: &Plan,
        before: privileged::Before<'_>,
    ) -> Result<Saved, String> {
        let targets = self.paths.targets();
        let helper = self.paths.helper.clone();
        let mut ran = Vec::new();
        let mut run = |argv: &[OsString]| -> std::io::Result<(bool, String)> {
            ran.push(argv.to_vec());
            let dir = argv.last().map(|d| d.to_string_lossy().into_owned());
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let status = vtium_config_core::apply::command(
                &dir.into_iter().collect::<Vec<_>>(),
                &targets,
                &helper,
                &mut out,
                &mut err,
            );
            out.extend(err);
            Ok((status == 0, String::from_utf8_lossy(&out).into_owned()))
        };
        let session = Session {
            store: self.store.clone(),
            paths: &self.paths,
        };
        let done = privileged::step_logged(
            &session,
            name,
            plan,
            privileged::Sudo::Asks,
            &mut run,
            before,
        );
        self.ran.extend(ran);
        done
    }
}

#[test]
fn save_runs_the_stand_in_step_over_a_file_changed_on_disk() {
    let (paths, store) = folder("update");
    let session = Session {
        store: store.clone(),
        paths: &paths,
    };
    let document = OnDisk::open(&session).expect("opened");
    let name = document.name().to_owned();
    let mut documents = Documents::new(
        document,
        Box::new(OnDisk::new(
            store.clone(),
            paths.configdir.join("vtium.conf"),
        )),
    );
    documents
        .change(Change::new("both sizes", Edit::Text(MINE.to_owned())))
        .expect("changed");
    std::fs::write(session.installed_path(), DISK).expect("the change on disk");
    let shared = Shared::new(documents, Present::default());
    let tabs: Vec<BoxTab> = vec![Box::new(common::Looks {
        log: Log::default(),
    })];
    let app = App::new(tabs, shared, Size::grid(100, 30), false);
    let wake = |bytes: &[u8]| vec![Wake::Bytes(bytes.to_vec())];
    // Ctrl+S opens the review over the file changed on disk, and the
    // review's Ctrl+S saves the person's file in its place
    let mut script = common::Script::new(Size::grid(100, 30), vec![wake(b"\x13"), wake(b"\x13")]);
    let mut machine = Folder {
        paths: paths.clone(),
        store: store.clone(),
        ran: Vec::new(),
    };
    let left = port::drive_on(&mut script, &mut machine, app).expect("the loop");
    assert_eq!(
        script.asides, 0,
        "a save that needs no password runs with the TUI on screen"
    );
    assert_eq!(machine.ran.len(), 1, "{:?}", machine.ran);
    let apply = machine.ran.first().expect("the step");
    assert!(apply.iter().any(|a| a == "apply"), "{apply:?}");
    let now = std::fs::read_to_string(session.installed_path()).expect("installed");
    assert_eq!(now, MINE);
    // the base moved to the file the save installed, and ● went
    assert_eq!(
        store.base(&name).expect("the base"),
        Some(Some(vtium_config_core::store::hash(MINE.as_bytes())))
    );
    assert_eq!(left.line, None);
    // History keeps the file the save replaced
    let history = store.history().expect("the history");
    assert_eq!(history.len(), 1);
    let kept = std::fs::read_to_string(&history.first().expect("one").path).expect("kept");
    assert_eq!(kept, DISK);
}

/// A save with nothing changed is a real install: the step runs `apply`,
/// which writes the same vtium.conf again. History keeps nothing, since
/// the save replaced no file, and the done line does not say that it
/// does.
#[test]
fn a_save_with_nothing_changed_installs_the_same_file_again() {
    let (paths, store) = folder("again");
    let session = Session {
        store: store.clone(),
        paths: &paths,
    };
    let document = OnDisk::open(&session).expect("opened");
    let name = document.name().to_owned();
    let documents = Documents::new(
        document,
        Box::new(OnDisk::new(
            store.clone(),
            paths.configdir.join("vtium.conf"),
        )),
    );
    let mut machine = Folder {
        paths: paths.clone(),
        store: store.clone(),
        ran: Vec::new(),
    };
    let saved = machine.save(&name, &Plan::default()).expect("saved");
    let [apply] = machine.ran.as_slice() else {
        panic!("one command: {:?}", machine.ran);
    };
    assert!(apply.iter().any(|a| a == "apply"), "{apply:?}");
    assert!(
        !saved
            .said
            .contains(&vtium_config_core::words::nothing_to_install(&name)),
        "{}",
        saved.said
    );
    let now = std::fs::read_to_string(session.installed_path()).expect("installed");
    assert_eq!(now, BASE);
    assert_eq!(store.history().expect("the history"), Vec::new());
    let shared = Shared::new(documents, Present::default());
    let tabs: Vec<BoxTab> = vec![Box::new(common::Looks {
        log: Log::default(),
    })];
    let mut app = App::new(tabs, shared, Size::grid(100, 30), false);
    let read = installed(&app);
    open(&mut app, read);
    let target = app.shared().installs.target.clone();
    app.event(Event::Save(Came::Saved(Ok(saved))));
    let message = app.shared().message.as_ref().expect("the line");
    assert_eq!(
        message.line,
        vtium_config_tui::save::words::saved_same(0, &target)
    );
}

/// The stand-in console of [`folder`], which refuses a file that holds
/// `BROKEN`, naming its line as vtium check-config does, and passes every
/// other file.
fn refusing_console(paths: &Paths) {
    let script = "#!/bin/sh\nfor a; do file=$a; done\nn=$(grep -n BROKEN \"$file\" | cut -d: -f1 | head -n 1)\nif [ -n \"$n\" ]; then\n  printf '%s:%s: BROKEN is not a key vtium reads\\n' \"$file\" \"$n\" >&2\n  exit 1\nfi\nexit 0\n";
    vtium_testscript::executable(std::path::Path::new(&paths.vtium), script);
}

#[test]
fn save_anyway_installs_through_apply_a_file_the_check_refuses() {
    let (paths, store) = folder("anyway");
    refusing_console(&paths);
    let session = Session {
        store: store.clone(),
        paths: &paths,
    };
    let broken = format!("{BASE}BROKEN=1\n");
    let document = OnDisk::open(&session).expect("opened");
    let name = document.name().to_owned();
    let mut documents = Documents::new(
        document,
        Box::new(OnDisk::new(
            store.clone(),
            paths.configdir.join("vtium.conf"),
        )),
    );
    documents
        .change(Change::new("a broken key", Edit::Text(broken.clone())))
        .expect("changed");
    // without the yes, the step refuses the file and installs nothing
    let mut run = |_: &[OsString]| -> std::io::Result<(bool, String)> { Ok((true, String::new())) };
    let refused = privileged::step(&session, &name, &Plan::default(), &mut run);
    assert!(refused.is_err(), "{refused:?}");
    assert_eq!(
        std::fs::read_to_string(session.installed_path()).expect("installed"),
        BASE
    );
    // the check judges the document, as the loop's check does
    let shown = store.draft_path(&name).expect("the draft's path");
    let checked = session
        .check(&name, &broken, &shown)
        .expect("the check runs");
    let shared = Shared::new(documents, Present::default());
    let tabs: Vec<BoxTab> = vec![Box::new(common::Looks {
        log: Log::default(),
    })];
    let mut app = App::new(tabs, shared, Size::grid(80, 25), false);
    let document = app.shared().document().clone();
    app.event(Event::Checked {
        document,
        found: Ok((checked, shown)),
    });
    let wake = |bytes: &[u8]| vec![Wake::Bytes(bytes.to_vec())];
    // Ctrl+S opens the review, Ctrl+S asks, and y saves anyway
    let mut script = common::Script::new(
        Size::grid(80, 25),
        vec![wake(b"\x13"), wake(b"\x13"), wake(b"y")],
    );
    let mut machine = Folder {
        paths: paths.clone(),
        store: store.clone(),
        ran: Vec::new(),
    };
    let left = port::drive_on(&mut script, &mut machine, app).expect("the loop");
    assert_eq!(machine.ran.len(), 1, "{:?}", machine.ran);
    let now = std::fs::read_to_string(session.installed_path()).expect("installed");
    assert_eq!(now, broken, "apply installs what the person chose");
    let history = store.history().expect("the history");
    let kept = std::fs::read_to_string(&history.first().expect("one").path).expect("kept");
    assert_eq!(kept, BASE, "History keeps the file it replaced");
    assert_eq!(left.line, None);
}

/// The installed file changes on disk after the review showed it: the
/// step installs nothing, runs no command, and hands back that the file
/// changed, in place of the command line's advice, so the review opens
/// again against the file on disk.
#[test]
fn the_step_installs_nothing_over_a_file_that_changed_on_disk_after_the_review() {
    let (paths, store, app) = changed("refuse");
    let name = app.shared().document().name().to_owned();
    let session = Session {
        store: store.clone(),
        paths: &paths,
    };
    // the file changes on disk after the review showed it
    std::fs::write(session.installed_path(), DISK).expect("the change on disk");
    let mut ran = 0;
    let mut run = |_: &[OsString]| -> std::io::Result<(bool, String)> {
        ran += 1;
        Ok((true, String::new()))
    };
    let saved = privileged::step(&session, &name, &Plan::default(), &mut run).expect("handed back");
    assert_eq!(saved.step, Step::Changed(Changed::Disk));
    assert_eq!(saved.installed.text.as_deref(), Some(DISK));
    assert_eq!(ran, 0, "nothing reached sudo");
    let now = std::fs::read_to_string(session.installed_path()).expect("installed");
    assert_eq!(now, DISK);
    assert!(
        !saved.said.contains("vtium config update"),
        "{}",
        saved.said
    );
}

/// A command changes the draft after the review showed it, as `vtium
/// config set` does: the step installs nothing and hands back that the
/// draft changed, since the plan carries the draft the review showed.
#[test]
fn the_step_installs_nothing_when_the_draft_changed_after_the_review() {
    let (paths, store, app) = changed("draft-moved");
    let name = app.shared().document().name().to_owned();
    let session = Session {
        store: store.clone(),
        paths: &paths,
    };
    let plan = Plan {
        reviewed: Some(Box::new(app.shared().document().content().clone())),
        ..Plan::default()
    };
    store
        .write_draft(&name, DISK)
        .expect("the command's change");
    let mut ran = 0;
    let mut run = |_: &[OsString]| -> std::io::Result<(bool, String)> {
        ran += 1;
        Ok((true, String::new()))
    };
    let saved = privileged::step(&session, &name, &plan, &mut run).expect("handed back");
    assert_eq!(saved.step, Step::Changed(Changed::Draft));
    assert_eq!(ran, 0, "nothing reached sudo");
    let now = std::fs::read_to_string(session.installed_path()).expect("installed");
    assert_eq!(now, BASE);
    // the draft the review showed installs
    store
        .write_draft(&name, MINE)
        .expect("the draft as reviewed");
    let mut machine = Folder {
        paths: paths.clone(),
        store: store.clone(),
        ran: Vec::new(),
    };
    machine.save(&name, &plan).expect("saved");
    let now = std::fs::read_to_string(session.installed_path()).expect("installed");
    assert_eq!(now, MINE);
}

/// A step that installed nothing because what the review showed changed
/// closes the review, says why on the message row, and has the loop read
/// the installed file again for a new review. A draft a command changed
/// comes into the document as one change first.
#[test]
fn a_change_after_the_review_reopens_it_over_what_save_installs_now() {
    let (_paths, store, mut app) = changed("again-review");
    let name = app.shared().document().name().to_owned();
    let target = app.shared().installs.target.clone();
    let read = installed(&app);
    open(&mut app, read.clone());
    let changed_back = |app: &mut App, changed: Changed| {
        app.event(Event::Save(Came::Saved(Ok(Saved {
            installed: read.clone(),
            said: String::new(),
            step: Step::Changed(changed),
        }))))
    };
    assert_eq!(
        changed_back(&mut app, Changed::Disk),
        vec![Effect::Desk(Op::Prepare)]
    );
    assert!(!app.node().starts_with("any.save"), "{}", app.node());
    let message = app.shared().message.as_ref().expect("the line");
    assert_eq!(
        message.line,
        vtium_config_tui::save::words::changed_on_disk(&target)
    );
    // the draft a command changed comes into the document
    open(&mut app, read.clone());
    store
        .write_draft(&name, DISK)
        .expect("the command's change");
    assert_eq!(
        changed_back(&mut app, Changed::Draft),
        vec![Effect::Desk(Op::Prepare)]
    );
    assert_eq!(app.shared().document().text(), DISK);
    // as one change, which Ctrl+Z takes back
    assert_eq!(
        app.shared()
            .documents
            .history()
            .to_undo()
            .map(|step| step.name.as_str()),
        Some(vtium_config_tui::save::words::DRAFT_READ)
    );
    let message = app.shared().message.as_ref().expect("the line");
    assert_eq!(message.line, vtium_config_tui::save::words::DRAFT_CHANGED);
}

/// A command that changed only the draft's font set folder after the
/// review changed the draft as much as one that changed its text: the
/// font set comes into the document as one change, which Ctrl+Z takes
/// back, and the review that opens again lists it.
#[test]
fn a_font_set_a_command_added_after_the_review_comes_into_the_document() {
    let (_paths, store, mut app) = changed("again-font-set");
    let name = app.shared().document().name().to_owned();
    let read = installed(&app);
    open(&mut app, read.clone());
    store
        .keep_frit(&name, "mono", "source=font:Terminus\n")
        .expect("the command's change");
    app.event(Event::Save(Came::Saved(Ok(Saved {
        installed: read,
        said: String::new(),
        step: Step::Changed(Changed::Draft),
    }))));
    assert_eq!(
        app.shared().document().content().font_sets.kept.get("mono"),
        Some(&"source=font:Terminus\n".to_owned())
    );
    assert_eq!(
        app.shared()
            .documents
            .history()
            .to_undo()
            .map(|step| step.name.as_str()),
        Some(vtium_config_tui::save::words::DRAFT_READ)
    );
}

/// A command adds a color scheme to the draft after the review showed
/// it, and leaves its text as it was: the step installs nothing and hands
/// back that the draft changed, since the plan carries the whole draft
/// the review showed, not its text alone.
#[test]
fn the_step_installs_nothing_when_a_scheme_came_after_the_review() {
    let (paths, store, mut app) = changed("scheme-moved");
    let name = app.shared().document().name().to_owned();
    let session = Session {
        store: store.clone(),
        paths: &paths,
    };
    let read = installed(&app);
    open(&mut app, read);
    let plan = match press(&mut app, ctrl_s()).as_slice() {
        [Effect::Install(plan)] => plan.clone(),
        other => panic!("Save's plan: {other:?}"),
    };
    store
        .keep_scheme(&name, "mine", "background = #202020\n")
        .expect("the command's change");
    let mut ran = 0;
    let mut run = |_: &[OsString]| -> std::io::Result<(bool, String)> {
        ran += 1;
        Ok((true, String::new()))
    };
    let saved = privileged::step(&session, &name, &plan, &mut run).expect("handed back");
    assert_eq!(saved.step, Step::Changed(Changed::Draft));
    assert_eq!(ran, 0, "nothing reached sudo");
}

/// The machine of [`Folder`], with `meddle` run once, as the save starts:
/// an edit in another editor or a command's change to the draft while the
/// review is open.
struct Meddled {
    folder: Folder,
    meddle: Option<Box<dyn FnOnce()>>,
}

impl Loop for Meddled {
    fn devices(&mut self) -> Option<Present> {
        None
    }

    fn ready_font(&mut self, source: &std::path::Path) -> Result<Ready, String> {
        self.folder.ready_font(source)
    }

    fn installed(&mut self) -> Result<Installed, String> {
        self.folder.installed()
    }

    fn save(&mut self, name: &str, plan: &Plan) -> Result<Saved, String> {
        self.save_logged(name, plan, &mut |_| Ok(()))
    }

    fn save_logged(
        &mut self,
        name: &str,
        plan: &Plan,
        before: privileged::Before<'_>,
    ) -> Result<Saved, String> {
        if let Some(meddle) = self.meddle.take() {
            meddle();
        }
        self.folder.save_logged(name, plan, before)
    }
}

/// Through the whole loop: the installed file changes on disk, or a
/// command changes the draft, after the review showed it. The first save
/// installs nothing and the review opens again; with two Ctrl+S that end
/// there, the file on disk stays. The next save installs what the review
/// then shows: the person's file over the new one, or the draft as the
/// command left it.
#[test]
fn a_save_after_a_change_installs_what_the_new_review_shows() {
    const OTHER: &str = "font-size=15\nversion = 1\n";
    for (what, wakes) in [("disk", 2), ("disk", 3), ("draft", 2), ("draft", 3)] {
        let (paths, store, app) = changed(&format!("meddled-{what}-{wakes}"));
        let name = app.shared().document().name().to_owned();
        let session = Session {
            store: store.clone(),
            paths: &paths,
        };
        let conf = session.installed_path();
        let meddle: Box<dyn FnOnce()> = match what {
            "disk" => Box::new(move || std::fs::write(&conf, DISK).expect("the edit")),
            _ => {
                let store = store.clone();
                let name = name.clone();
                Box::new(move || store.write_draft(&name, OTHER).expect("the command"))
            }
        };
        let mut machine = Meddled {
            folder: Folder {
                paths: paths.clone(),
                store: store.clone(),
                ran: Vec::new(),
            },
            meddle: Some(meddle),
        };
        let wake = |bytes: &[u8]| vec![Wake::Bytes(bytes.to_vec())];
        let mut script = common::Script::new(Size::grid(100, 30), vec![wake(b"\x13"); wakes]);
        port::drive_on(&mut script, &mut machine, app).expect("the loop");
        let now = std::fs::read_to_string(session.installed_path()).expect("installed");
        let want = match (what, wakes) {
            ("disk", 2) => DISK,
            (_, 2) => BASE,
            ("disk", _) => MINE,
            _ => OTHER,
        };
        assert_eq!(now, want, "{what} {wakes}");
        let ran = machine.folder.ran.len();
        assert_eq!(ran, usize::from(wakes == 3), "{what} {wakes}");
    }
}

/// Quit and discard has the loop read the installed file again, and
/// reverts to it as it is now: where root edited vtium.conf while
/// vtium-config ran, the draft takes root's text and records it as its
/// base, so the next start counts no change not saved, and none that
/// would undo root's edit.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 7:
///   Quit and discard leaves the draft the installed file again.
#[test]
fn quit_and_discard_reverts_to_the_installed_file_as_it_is_now() {
    let (paths, store, mut app) = changed("discard-disk");
    let name = app.shared().document().name().to_owned();
    let session = Session {
        store: store.clone(),
        paths: &paths,
    };
    std::fs::write(session.installed_path(), DISK).expect("root's edit");
    assert!(press(&mut app, Key::char('q')).is_empty(), "q asks first");
    assert_eq!(
        press(&mut app, Key::char('q')),
        vec![Effect::Desk(Op::Prepare)],
        "Quit and discard reads the installed file again"
    );
    let read = privileged::read(&session).expect("the installed file");
    assert_eq!(
        app.event(Event::Save(Came::Read(Ok(read)))),
        vec![Effect::Exit(0)]
    );
    assert_eq!(
        store.read_draft(&name).expect("read").as_deref(),
        Some(DISK)
    );
    assert_eq!(
        store.base_text(&name).expect("read").as_deref(),
        Some(DISK),
        "the draft records root's file as its base"
    );
    let next = OnDisk::open(&session).expect("the next start");
    assert_eq!(next.count(), 0, "the next start counts nothing");
    assert_eq!(
        std::fs::read_to_string(session.installed_path()).expect("installed"),
        DISK,
        "the installed file stays as root left it"
    );
}

/// A command that writes the draft while the quit question is open is not
/// discarded unseen: the next key takes the draft in as one change and
/// asks again, the question naming that change, and the key does nothing
/// else, since the person pressed it at a question that no longer held.
/// The next Quit and discard drops the command's change with the rest.
#[test]
fn quit_and_discard_asks_again_when_a_command_wrote_the_draft() {
    const OTHER: &str = "font-size=15\nversion = 1\n";
    let (paths, store, mut app) = changed("discard-draft");
    let name = app.shared().document().name().to_owned();
    let session = Session {
        store: store.clone(),
        paths: &paths,
    };
    assert!(press(&mut app, Key::char('q')).is_empty(), "q asks first");
    store.write_draft(&name, OTHER).expect("the command");
    assert!(
        press(&mut app, Key::char('q')).is_empty(),
        "vtium-config stays"
    );
    assert_eq!(app.node(), "any.question.quit", "and asks again");
    assert_eq!(app.shared().document().text(), OTHER);
    assert_eq!(
        store.read_draft(&name).expect("read").as_deref(),
        Some(OTHER),
        "the command's change stays in the draft"
    );
    assert!(
        text(&app).contains(vtium_config_tui::save::words::DRAFT_READ),
        "the question names the command's change:\n{}",
        text(&app)
    );
    let read = privileged::read(&session).expect("the installed file");
    assert_eq!(
        press(&mut app, Key::char('q')),
        vec![Effect::Desk(Op::Prepare)]
    );
    assert_eq!(
        app.event(Event::Save(Came::Read(Ok(read)))),
        vec![Effect::Exit(0)]
    );
    assert_eq!(
        store.read_draft(&name).expect("read").as_deref(),
        Some(BASE)
    );
}

/// A TUI left open sees what a command did to the draft: the person's
/// next key takes the draft in and shows it, with the message row naming
/// the change, and does nothing else, since the screen it was pressed at
/// no longer held. Where the command took every change back, nothing
/// waits to be saved, and q quits with no question naming changes that
/// are gone.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 9: the TUI and the commands change the same draft.
#[test]
fn the_next_key_takes_in_the_draft_a_command_changed_and_shows_it() {
    const OTHER: &str = "font-size=15\nversion = 1\n";
    let (paths, store, mut app) = changed("reload-draft");
    let name = app.shared().document().name().to_owned();
    refused(&mut app, &["1: size outside range"]);
    press(&mut app, Key::alt('p'));
    assert!(text(&app).contains("size outside range"));
    let before = app.node();
    store.write_draft(&name, OTHER).expect("the command");
    assert!(press(&mut app, plain(Code::Down)).is_empty());
    assert_eq!(app.node(), before, "the key does nothing else");
    assert_eq!(app.shared().document().text(), OTHER);
    assert_eq!(
        app.shared().message.as_ref().map(|m| m.line.clone()),
        Some(vtium_config_tui::app::words::DRAFT_TAKEN.to_owned())
    );
    assert!(
        !text(&app).contains("size outside range"),
        "discard stale Fix targets"
    );
    refused(&mut app, &["1: new finding"]);
    assert!(text(&app).contains("new finding"));
    press(&mut app, plain(Code::Escape));
    // another run of vtium-config, as a command, keeps its change as an
    // undo step: the next key takes the step up, and Ctrl+Z takes back
    // that run's change
    const THIRD: &str = "font-size=16\nversion = 1\n";
    let session = Session {
        store: store.clone(),
        paths: &paths,
    };
    let mut other = Documents::new(
        OnDisk::open(&session).expect("opened"),
        Box::new(OnDisk::new(
            store.clone(),
            paths.configdir.join("vtium.conf"),
        )),
    );
    other
        .change(Change::new(
            "the other run's change",
            Edit::Text(THIRD.to_owned()),
        ))
        .expect("the other run");
    assert!(press(&mut app, plain(Code::Down)).is_empty());
    assert_eq!(app.shared().document().text(), THIRD);
    assert_eq!(
        app.shared().message.as_ref().map(|m| m.line.clone()),
        Some(vtium_config_tui::app::words::draft_taken(
            "the other run's change"
        ))
    );
    press(&mut app, Key::ctrl('z'));
    assert_eq!(app.shared().document().text(), OTHER);
    // the command takes every change back
    store.write_draft(&name, BASE).expect("the command");
    let quit = press(&mut app, Key::char('q'));
    assert_eq!(app.shared().document().count(), 0, "{}", text(&app));
    assert_ne!(app.node(), "any.question.quit", "{}", text(&app));
    assert!(
        quit.is_empty(),
        "the key that read the draft does nothing else"
    );
    assert!(
        press(&mut app, Key::char('q')).contains(&Effect::Exit(0)),
        "q then quits at once"
    );
}

/// The folder `test`'s document with the person's change, and the App
/// over it, on the Looks tab of the test's own.
fn changed(test: &str) -> (Paths, Store, App) {
    let (paths, store) = folder(test);
    let session = Session {
        store: store.clone(),
        paths: &paths,
    };
    let document = OnDisk::open(&session).expect("opened");
    let mut documents = Documents::new(
        document,
        Box::new(OnDisk::new(
            store.clone(),
            paths.configdir.join("vtium.conf"),
        )),
    );
    documents
        .change(Change::new("both sizes", Edit::Text(MINE.to_owned())))
        .expect("changed");
    let shared = Shared::new(documents, Present::default());
    let tabs: Vec<BoxTab> = vec![Box::new(common::Looks {
        log: Log::default(),
    })];
    let app = App::new(tabs, shared, Size::grid(100, 30), false);
    (paths, store, app)
}

/// What a step did, in order: each command handed to `before`, with
/// whether the folder it names last was there then, and each command run.
type Did = std::rc::Rc<std::cell::RefCell<Vec<String>>>;

/// The command `argv` as a save shows it.
fn shown(argv: &[OsString]) -> String {
    vtium_config_core::vts::shown(argv)
}

/// Whether the last word of `command`, the install bundle's folder, is
/// there.
fn bundle_there(command: &str) -> bool {
    command
        .rsplit(' ')
        .next()
        .is_some_and(|dir| std::path::Path::new(dir).is_dir())
}

/// The step hands its exact command to `before` once the install bundle
/// is built, so the line a live run logs names the bundle's folder, and
/// before the command runs.
#[test]
fn the_step_hands_its_command_to_before_once_the_bundle_is_built() {
    let (paths, store, app) = changed("before");
    let name = app.shared().document().name().to_owned();
    let session = Session {
        store: store.clone(),
        paths: &paths,
    };
    let did = Did::default();
    let mut run = |argv: &[OsString]| -> std::io::Result<(bool, String)> {
        did.borrow_mut().push(format!("run {}", shown(argv)));
        Ok((true, String::new()))
    };
    let mut before = |command: &str| -> Result<(), String> {
        did.borrow_mut()
            .push(format!("before {command} {}", bundle_there(command)));
        Ok(())
    };
    privileged::step_logged(
        &session,
        &name,
        &Plan::default(),
        privileged::Sudo::Asks,
        &mut run,
        &mut before,
    )
    .expect("saved");
    let did = did.borrow();
    let [first, second] = did.as_slice() else {
        panic!("one command, handed to before then run: {did:?}");
    };
    let command = second.strip_prefix("run ").expect("the command ran");
    assert!(command.contains(" apply "), "{command}");
    assert_eq!(first, &format!("before {command} true"));
}

/// A command that `before` refuses does not run, and the step fails with
/// the refusal's reason; the installed file stays as it was.
#[test]
fn a_command_before_refuses_does_not_run_and_the_step_fails_with_why() {
    let (paths, store, app) = changed("refused");
    let name = app.shared().document().name().to_owned();
    let session = Session {
        store: store.clone(),
        paths: &paths,
    };
    let mut ran = 0;
    let mut run = |_: &[OsString]| -> std::io::Result<(bool, String)> {
        ran += 1;
        Ok((true, String::new()))
    };
    let mut before = |_: &str| -> Result<(), String> { Err("the journal is gone".to_owned()) };
    let done = privileged::step_logged(
        &session,
        &name,
        &Plan::default(),
        privileged::Sudo::Asks,
        &mut run,
        &mut before,
    );
    assert_eq!(done, Err("the journal is gone".to_owned()));
    assert_eq!(ran, 0, "nothing reached sudo");
    let now = std::fs::read_to_string(session.installed_path()).expect("installed");
    assert_eq!(now, BASE);
}

/// History keeps the file a save replaces before `apply` writes anything:
/// the snapshot is there when the command runs. A save that then installs
/// nothing leaves no snapshot of the file that is still installed.
#[test]
fn history_keeps_the_replaced_file_before_apply_runs() {
    let (paths, store, app) = changed("kept-first");
    let name = app.shared().document().name().to_owned();
    let session = Session {
        store: store.clone(),
        paths: &paths,
    };
    let history = |store: &Store| -> Vec<String> {
        store
            .history()
            .expect("the history")
            .iter()
            .map(|h| std::fs::read_to_string(&h.path).expect("kept"))
            .collect()
    };
    // apply fails: History keeps nothing
    let mut seen = Vec::new();
    let mut run = |_: &[OsString]| -> std::io::Result<(bool, String)> {
        seen.push(history(&store));
        Ok((false, "failed /etc/vtium/vtium.conf: no room\n".to_owned()))
    };
    let done = privileged::step(&session, &name, &Plan::default(), &mut run);
    assert!(done.is_err(), "{done:?}");
    assert_eq!(seen, [vec![BASE.to_owned()]], "kept before apply ran");
    assert_eq!(
        history(&store),
        Vec::<String>::new(),
        "nothing was replaced"
    );
    // apply installs: History keeps the file it replaced
    let mut machine = Folder {
        paths: paths.clone(),
        store: store.clone(),
        ran: Vec::new(),
    };
    machine.save(&name, &Plan::default()).expect("saved");
    let now = std::fs::read_to_string(session.installed_path()).expect("installed");
    assert_eq!(now, MINE);
    assert_eq!(history(&store), [BASE.to_owned()]);
}

/// A save whose replaced file History cannot keep installs nothing, and
/// says why: the file it would replace stays, and no command runs.
#[test]
fn a_save_whose_replaced_file_history_cannot_keep_installs_nothing() {
    let (paths, store, app) = changed("not-kept");
    let name = app.shared().document().name().to_owned();
    let session = Session {
        store: store.clone(),
        paths: &paths,
    };
    // History's folder is a file, so the install cannot keep the file it
    // replaces
    std::fs::create_dir_all(&store.config).expect("the store");
    std::fs::write(store.installed_dir(), "").expect("a file where History goes");
    let mut machine = Folder {
        paths: paths.clone(),
        store: store.clone(),
        ran: Vec::new(),
    };
    let why = machine
        .save(&name, &Plan::default())
        .expect_err("nothing saved");
    let path = session.installed_path();
    let said = vtium_config_core::words::not_kept(path.display(), "");
    let (head, _) = said.split_once(": .").expect("the reason's place");
    assert!(why.starts_with(head), "{why}");
    assert!(machine.ran.is_empty(), "{:?}", machine.ran);
    let now = std::fs::read_to_string(&path).expect("installed");
    assert_eq!(now, BASE, "the file stays");
}

/// A save whose files are installed and whose records after them fail,
/// here the draft's base, went through: the console's file changed, so
/// Save says it saved, says what it could not record, and the top row's
/// count falls to nothing.
#[test]
fn a_save_whose_records_fail_after_the_install_is_saved_and_says_so() {
    let (paths, store, mut app) = changed("unrecorded");
    let name = app.shared().document().name().to_owned();
    let session = Session {
        store: store.clone(),
        paths: &paths,
    };
    // the base's text is a folder, so the install cannot record the base
    let base_text = store.state.join("bases").join(format!("{name}.conf"));
    let _ = std::fs::remove_file(&base_text);
    std::fs::create_dir_all(base_text.join("in-the-way")).expect("a folder where the base goes");
    let mut machine = Folder {
        paths: paths.clone(),
        store: store.clone(),
        ran: Vec::new(),
    };
    let done = machine.save(&name, &Plan::default());
    let now = std::fs::read_to_string(session.installed_path()).expect("installed");
    assert_eq!(now, MINE, "the file is installed");
    let saved = done.expect("the save went through");
    let Step::Unrecorded { why, .. } = &saved.step else {
        panic!("{:?}", saved.step);
    };
    let path = session.installed_path();
    assert!(
        why.starts_with(&vtium_config_core::words::unrecorded(path.display(), "")),
        "{why}"
    );
    assert!(saved.said.contains(why.as_str()), "{}", saved.said);
    let read = installed(&app);
    open(&mut app, read);
    let n = app.shared().document().count();
    assert_eq!(n, 1);
    let target = app.shared().installs.target.clone();
    app.event(Event::Save(Came::Saved(Ok(saved.clone()))));
    assert_eq!(app.node(), "any.save.done");
    assert_eq!(app.shared().document().count(), 0, "the save is counted");
    // a path wider than the box wraps, so the box's rows are read as one
    // run to find the path whole
    let screen = text(&app);
    let run: String = screen
        .lines()
        .map(|l| l.trim().trim_matches('│').trim())
        .collect();
    assert!(run.contains(&path.display().to_string()), "{screen}");
    press(&mut app, plain(Code::Enter));
    let message = app.shared().message.as_ref().expect("the line");
    assert_eq!(
        message.line,
        vtium_config_tui::save::words::saved_unrecorded(n, &target)
    );
    assert_eq!(message.more.as_deref(), Some(saved.said.as_str()));
}

/// A second source of events that plays nothing and records each real
/// command the loop hands it, as a live run's log does.
struct Logs {
    did: Did,
}

impl port::Source for Logs {
    fn rested(&mut self, _app: &App) -> port::Next {
        port::Next::Idle
    }

    fn stop(&mut self) -> Option<vtium_config_core::ui::Message> {
        None
    }

    fn before_real(&mut self, command: &str) -> Result<(), String> {
        self.did
            .borrow_mut()
            .push(format!("log {command} {}", bundle_there(command)));
        Ok(())
    }

    fn left(&mut self, _app: &App, status: u8) -> u8 {
        status
    }
}

/// The loop hands the source the command Save runs, as the step runs it:
/// `sudo vtium-config apply DIR` with the install bundle's real folder,
/// logged once the bundle is built and before the command runs.
#[test]
fn a_live_save_logs_the_command_with_the_bundle_s_folder_before_it_runs() {
    let (paths, store, app) = changed("logged");
    let wake = |bytes: &[u8]| vec![Wake::Bytes(bytes.to_vec())];
    // Ctrl+S opens the review, and its Ctrl+S saves
    let mut script = common::Script::new(Size::grid(100, 30), vec![wake(b"\x13"), wake(b"\x13")]);
    let mut machine = Folder {
        paths: paths.clone(),
        store: store.clone(),
        ran: Vec::new(),
    };
    let did = Did::default();
    let mut logs = Logs {
        did: std::rc::Rc::clone(&did),
    };
    port::drive_with(&mut script, &mut machine, app, Some(&mut logs)).expect("the loop");
    let [apply] = machine.ran.as_slice() else {
        panic!("one command ran: {:?}", machine.ran);
    };
    assert!(apply.iter().any(|a| a == "apply"), "{apply:?}");
    assert_eq!(*did.borrow(), vec![format!("log {} true", shown(apply))]);
    let session = Session {
        store,
        paths: &paths,
    };
    let now = std::fs::read_to_string(session.installed_path()).expect("installed");
    assert_eq!(now, MINE);
}

/// The configuration File › New… makes becomes the current draft, so
/// deleting the one the TUI started with, then saving, brings no draft
/// back and makes no stray one: Save reads what is installed without
/// making a draft, and the command line and the next start act on the
/// configuration the person edited.
///
/// References:
/// - ADR-1403 D8, "One draft is current": every edit from the TUI changes the current draft.
#[test]
fn a_save_after_new_and_a_delete_keeps_the_new_configuration_current_and_makes_no_draft() {
    use vtium_config_tui::sheets::{new::Start, open};
    let (paths, store) = folder("current");
    let session = Session {
        store: store.clone(),
        paths: &paths,
    };
    let document = OnDisk::open(&session).expect("opened");
    let first = document.name().to_owned();
    let documents = Documents::new(
        document,
        Box::new(OnDisk::new(
            store.clone(),
            paths.configdir.join("vtium.conf"),
        )),
    );
    let mut shared = Shared::new(documents, Present::default());
    open::make(&mut shared, "spare", Start::Saved).expect("File › New… makes spare");
    assert_eq!(
        store.settings().expect("the settings").draft.as_deref(),
        Some("spare"),
        "the configuration New… opened is current"
    );
    shared
        .change(Change::new("both sizes", Edit::Text(MINE.to_owned())))
        .expect("changed");
    shared
        .documents
        .remove(&first)
        .expect("Manage configurations deletes the first");
    let tabs: Vec<BoxTab> = vec![Box::new(common::Looks {
        log: Log::default(),
    })];
    let app = App::new(tabs, shared, Size::grid(100, 30), false);
    let wake = |bytes: &[u8]| vec![Wake::Bytes(bytes.to_vec())];
    // Ctrl+S opens the review, and its Ctrl+S saves
    let mut script = common::Script::new(Size::grid(100, 30), vec![wake(b"\x13"), wake(b"\x13")]);
    let mut machine = Folder {
        paths: paths.clone(),
        store: store.clone(),
        ran: Vec::new(),
    };
    let left = port::drive_on(&mut script, &mut machine, app).expect("the loop");
    assert_eq!(left.line, None);
    assert_eq!(
        std::fs::read_to_string(session.installed_path()).expect("installed"),
        MINE
    );
    assert_eq!(
        store.drafts().expect("the drafts"),
        ["spare"],
        "the deleted draft stays deleted"
    );
    assert_eq!(
        store.settings().expect("the settings").draft.as_deref(),
        Some("spare")
    );
}

/// Reading what is installed, as Ctrl+S and Save's last step do, writes
/// nothing to the store: with no current draft it makes none.
#[test]
fn reading_what_is_installed_makes_no_draft() {
    let (paths, store) = folder("read-only");
    let session = Session {
        store: store.clone(),
        paths: &paths,
    };
    let installed = privileged::read(&session).expect("read");
    assert_eq!(installed.text.as_deref(), Some(BASE));
    assert!(store.drafts().expect("the drafts").is_empty());
    assert_eq!(store.settings().expect("the settings").draft, None);
}

// ADR-1520 D8: for one release vtium reads the old spellings of
// vtium.conf's words, and Save writes the new spelling over them.

/// A draft that still says `[head NAME]` and `head-consoles-max`, with a
/// comment above the heading, as a person wrote it before the rename.
const OLD_SPELLING: &str = "# mine\nfont-size=12\nhead-consoles-max = 4\nversion = 1\n[look big]\nfont-name = proof\n# the desk by the window\n[head desk]\nlook = big\n[head panel]\n[rules]\ndisplay * -> desk\ninput path:pci-0:3.3 -> panel\ninput class:keyboard -> roaming\n";

/// The same draft as Save writes it: every other byte, the comments and
/// the order of the lines as they were.
const NEW_SPELLING: &str = "# mine\nfont-size=12\ndisplay-group-consoles-max = 4\nversion = 1\n[look big]\nfont-name = proof\n# the desk by the window\n[display-group desk]\nlook = big\n[display-group panel]\n[rules]\ndisplay * -> desk\ninput path:pci-0:3.3 -> panel\ninput class:keyboard -> roaming\n";

/// Save writes `[head desk]` as `[display-group desk]` and
/// `head-consoles-max` as `display-group-consoles-max`, and keeps the
/// comment above the heading. The review shows the new spelling, so Save
/// saves what it showed, and the draft on disk holds it before the
/// privileged step reads it.
#[test]
fn save_writes_the_new_spelling_of_an_old_heading_and_key() {
    let mut shared = Machine::Map.shared();
    shared
        .change(Change::new(
            "an old draft",
            Edit::Text(OLD_SPELLING.to_owned()),
        ))
        .expect("the old draft");
    let (mut app, _, _) = common::app_on(shared, (100, 30), true);
    let read = installed(&app);
    open(&mut app, read);
    assert_eq!(app.node(), "any.save");
    assert_eq!(app.shared().document().text(), NEW_SPELLING);
    let screen = text(&app);
    assert!(
        screen.contains("The setting display-group-consoles-max is 4."),
        "{screen}"
    );
    assert!(!screen.contains("head"), "{screen}");
    assert_eq!(
        app.shared()
            .documents
            .desk()
            .read(vtium_config_core::fixture::padnoir::NAME)
            .expect("the draft")
            .map(|c| c.text),
        Some(NEW_SPELLING.to_owned())
    );
    assert_eq!(
        press(&mut app, ctrl_s()),
        vec![Effect::Install(reviewed_plan(&app, Plan::default()))]
    );
}
