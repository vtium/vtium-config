//! The fixes table played against the TUI with the six tabs: each row's
//! macro, with the fixture's item in its placeholder, plays to its last
//! `Expect At` on both machines, at 100×30 and at the 80×25 minimum. An
//! automatic fix makes its change, and the message line then says what
//! it activated; the other fixes change nothing and say what to do. The
//! automatic fix makes its change as one step that Undo takes back, and
//! `[f]` on a line of the Problems list plays the line's fix in the open
//! session. The Fonts tab's bar names Activate needed fonts short, and
//! More names it in full.
//!
//! References:
//! - ADR-1208 D11: each macro of the fixes table parses, plays against the
//!   fixtures, and ends with an `Expect` at the screen it promises.
//! - ADR-1518 D1: a fix ends with `Expect At`, and this test checks the
//!   line that says what the fix did.
//! - ADR-1403 D11, "Problems and their fixes": `[f] Fix` on the Problems list.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated":
//!   the bar's `[A] Activate needed (3)`.

use vtium_config_core::document::{Change, Edit, FontSetEdit};
use vtium_config_core::fixes::{Fix, Item, Kind};
use vtium_config_core::ui::Shared;
use vtium_config_tui::player::fix::Playing;
use vtium_config_tui::player::{Outcome, Pace};
use vtium_config_tui::port::{Next, Source};
use vtium_config_widgets::keys::{Code, Key};

use crate::sim::{Machine, Sim, Term};

/// The sizes each fix plays at.
const SIZES: [(u16, u16); 2] = [(100, 30), (80, 25)];

/// The font set of the screen map's machine that look big uses, changed so
/// that one of its fonts is installed and trusted but not active, and one
/// fails the trust rule.
const PROOF: &str = "source=outline:/usr/share/fonts/misc/ter-u16n.otb\nsource=outline:/usr/local/share/fonts/NotoColorEmoji.ttf\n";

/// The screen map's machine with a font the configuration uses that is
/// not active.
fn not_active() -> Shared {
    let mut shared = Machine::Map.shared();
    shared
        .change(Change::new(
            "proof",
            Edit::FontSet {
                frit: "proof".to_owned(),
                edit: FontSetEdit::Keep(PROOF.to_owned()),
            },
        ))
        .expect("the change");
    shared
}

/// The item that `item` stands for on `shared`'s document: its first look,
/// the font set that look uses, a key every configuration has, or the
/// last font file the machine holds.
fn item(shared: &Shared, item: Item) -> String {
    let text = shared.document().text();
    let reading = vtium_settings::sections(text.as_bytes()).expect("the draft reads");
    let look = reading.parsed.config.looks.first().expect("a look");
    match item {
        Item::Look => look.name.clone(),
        Item::FontSet => look
            .settings
            .iter()
            .find(|s| s.key.name == "font-name")
            .map(|s| s.value.clone())
            .expect("the look's font set"),
        Item::Key => "font-size".to_owned(),
        Item::Font => shared
            .found
            .fonts
            .files()
            .last()
            .and_then(|f| f.path().file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .expect("a font file"),
    }
}

/// Plays `fix` on `sim` as the port's loop does once the TUI rests, with
/// the screen drawn after each step as the loop draws it after each turn,
/// and returns how it went and the line it said.
fn play(sim: &mut Sim, fix: Fix) -> (Outcome, Option<String>) {
    let mut playing = Playing::new(fix, Pace::Off).unwrap_or_else(|why| panic!("{why}"));
    let mut said = None;
    for _ in 0..1000 {
        match playing.rested(&sim.app) {
            Next::Event(vtium_config_tui::app::Event::Said(m)) if playing.over() => {
                said = Some(m.line.clone());
                let _ = sim.hand(vtium_config_tui::app::Event::Said(m));
            }
            Next::Event(event) => {
                let _ = sim.hand(event);
                let _ = sim.screen();
            }
            Next::Pause(_) => {}
            Next::Idle | Next::Leave(_) => break,
        }
    }
    (playing.outcome().clone(), said)
}

/// The machines each kind's macro plays on, and the state it starts from:
/// the automatic fixes need a font that is not active, which the screen
/// map's machine holds once its font set proof changes, and the missing
/// font's fix needs the font set to exist, which only the screen map's
/// machine holds.
fn starts(kind: Kind) -> Vec<(Machine, fn() -> Shared)> {
    match kind {
        Kind::FontsNotActive | Kind::LookFontsNotActive => vec![(Machine::Map, not_active)],
        // the fix opens the font set's form, and the large machine's looks
        // name a font set proof that it does not hold
        Kind::FontMissing => vec![(Machine::Map, || Machine::Map.shared())],
        _ => vec![
            (Machine::Map, || Machine::Map.shared()),
            (Machine::Large, || Machine::Large.shared()),
        ],
    }
}

#[test]
fn every_fix_of_the_table_plays_to_its_last_expect_at_and_does_what_it_says() {
    for kind in Kind::ALL {
        let row = kind.row();
        for (machine, shared) in starts(kind) {
            for (cols, rows) in SIZES {
                let shared = shared();
                let fix = Fix {
                    kind,
                    item: row.item.map(|i| item(&shared, i)),
                };
                let mut sim = Sim::start_on(Term::Vtium, machine, shared, cols, rows, true);
                let before = sim.app.shared().document().count();
                let (outcome, said) = play(&mut sim, fix);
                let what = format!("{} on {} at {cols}×{rows}", row.file, machine.name());
                match outcome {
                    Outcome::Passed => {}
                    Outcome::Failed { report, .. } => panic!("{what}:\n{report}"),
                    other => panic!("{what}: {other:?}"),
                }
                let after = sim.app.shared().document().count();
                if row.automatic {
                    assert!(after > before, "{what} makes its change");
                    assert_eq!(said, None, "{what} leaves its action's line");
                    let line = sim.app.shared().message.as_ref().map(|m| m.line.clone());
                    // the fixture's one font that is not active and trusted
                    let activated = vtium_config_core::fontuse::activate::words::activated(1);
                    assert!(
                        line.as_deref().is_some_and(|l| l.starts_with(&activated)),
                        "{what} says {activated:?}, and the message line is {line:?}"
                    );
                } else {
                    assert_eq!(after, before, "{what} changes nothing");
                    assert_eq!(said.as_deref(), row.then, "{what} says what to do");
                }
            }
        }
    }
}

#[test]
fn f_on_the_line_of_fonts_not_active_activates_them_as_one_change_that_undo_takes_back() {
    for (cols, rows) in SIZES {
        let mut sim = Sim::start_on(Term::Vtium, Machine::Map, not_active(), cols, rows, true);
        let before = sim.app.shared().document().count();
        assert_eq!(sim.app.shared().fonts.used().to_activate().len(), 1);
        let _ = sim.hand(vtium_config_tui::app::Event::Key(Key::alt('p')));
        assert_eq!(sim.app.node(), "any.problems");
        // the line of fonts not active comes first among the warnings
        // that the walk adds after the check's
        let text = sim.screen().join("\n");
        // its key says what the fix does
        assert!(
            text.contains(&format!(
                "[f] {}",
                vtium_config_core::fixes::words::ACTIVATE_FONT
            )),
            "{text}"
        );
        while sim
            .app
            .nav()
            .sheets()
            .last()
            .and_then(|s| match s {
                vtium_config_tui::sheets::Sheet::Problems(p) => p.highlighted(),
                _ => None,
            })
            .is_some_and(|p| p.fix.kind != Kind::FontsNotActive)
        {
            let _ = sim.hand(vtium_config_tui::app::Event::Key(Key::plain(Code::Down)));
        }
        let _ = sim.hand(vtium_config_tui::app::Event::Key(Key::char('f')));
        assert_eq!(sim.app.node(), "fonts", "the fix ends on the Fonts tab");
        assert_eq!(sim.app.shared().document().count(), before + 1);
        assert!(sim.app.shared().fonts.used().to_activate().is_empty());
        let _ = sim.hand(vtium_config_tui::app::Event::Key(Key::ctrl('z')));
        assert_eq!(sim.app.shared().document().count(), before);
        assert_eq!(sim.app.shared().fonts.used().to_activate().len(), 1);
    }
}

/// `[f]` on the Problems screen's line of a font that fails the trust
/// rule goes to the Fonts tab with the font highlighted, as its key's
/// label "Go to the font" says, and leaves no search open over the list.
#[test]
fn f_on_a_font_that_fails_trust_highlights_the_font_on_the_fonts_tab() {
    for (cols, rows) in SIZES {
        let mut sim = Sim::start_on(Term::Vtium, Machine::Map, not_active(), cols, rows, true);
        press(&mut sim, Key::alt('p'));
        let text = sim.screen().join("\n");
        assert!(
            text.contains(&format!(
                "[f] {}",
                vtium_config_core::fixes::words::GO_TO_FONT
            )),
            "{text}"
        );
        while sim
            .app
            .nav()
            .sheets()
            .last()
            .and_then(|s| match s {
                vtium_config_tui::sheets::Sheet::Problems(p) => p.highlighted(),
                _ => None,
            })
            .is_some_and(|p| p.fix.kind != Kind::FontFailsTrust)
        {
            press(&mut sim, Key::plain(Code::Down));
        }
        // the simulator plays the fix to its end, as the port's loop does
        press(&mut sim, Key::char('f'));
        assert_eq!(
            sim.app.node(),
            "fonts",
            "{cols}×{rows}\n{}",
            sim.screen().join("\n")
        );
        let lit = crate::sim::highlighted(&sim.draw());
        assert!(
            // at 80 columns the list cuts the name after its first letters
            lit.contains("NotoColo"),
            "{cols}×{rows}: the highlight is on {lit:?}\n{}",
            sim.screen().join("\n")
        );
    }
}

/// Hands `sim` `key`, then draws the screen, as the loop draws after
/// each turn: a tab reads what it lists when it is drawn.
fn press(sim: &mut Sim, key: Key) {
    let _ = sim.hand(vtium_config_tui::app::Event::Key(key));
    let _ = sim.screen();
}

#[test]
fn f_on_a_look_s_card_plays_the_same_fix_as_the_problems_list_and_the_card_shows_what_is_left() {
    for (cols, rows) in SIZES {
        let mut sim = Sim::start_on(Term::Vtium, Machine::Map, not_active(), cols, rows, true);
        let before = sim.app.shared().document().count();
        // the card of look big, whose font set proof has a font that is
        // not active and one that fails the trust rule
        press(&mut sim, Key::alt('l'));
        for c in "?^big $big".chars() {
            press(&mut sim, Key::char(c));
        }
        press(&mut sim, Key::plain(Code::Enter));
        press(&mut sim, Key::ESCAPE);
        press(&mut sim, Key::plain(Code::Enter));
        assert_eq!(sim.app.node(), "looks.look", "{cols}×{rows}");
        assert_eq!(
            sim.app.fix_here(),
            Some(Fix::with(Kind::LookFontsNotActive, "big"))
        );
        // the bar offers Fix, at 80×25 behind [.] More
        let bar = vtium_config_tui::view::layout(&sim.app).bar;
        assert!(
            bar.buttons.iter().any(|b| b.action == Some("f.layer.look")),
            "{cols}×{rows}"
        );
        // the look's fonts show behind More details, the card's sixth line
        for _ in 0..5 {
            press(&mut sim, Key::plain(Code::Down));
        }
        press(&mut sim, Key::plain(Code::Enter));
        let text = sim.screen().join("\n");
        assert!(text.contains("1 font not active · [A] Activate"), "{text}");
        // the fix plays the table's macro, which comes back to the card and
        // activates the font there, and the card shows at once what is left
        press(&mut sim, Key::char('f'));
        assert_eq!(
            sim.app.node(),
            "looks.look",
            "{cols}×{rows}\n{}",
            sim.screen().join("\n")
        );
        assert_eq!(sim.app.shared().document().count(), before + 1);
        let text = sim.screen().join("\n");
        assert!(!text.contains("not active · [A] Activate"), "{text}");
        assert_eq!(sim.app.fix_here(), Some(Fix::new(Kind::FontFailsTrust)));
        press(&mut sim, Key::ctrl('z'));
        assert_eq!(sim.app.shared().document().count(), before);
    }
}

#[test]
fn the_fonts_bar_says_activate_needed_and_more_names_it_in_full() {
    use vtium_config_core::fontuse::activate::words;
    for (cols, rows) in SIZES {
        let mut sim = Sim::start_on(Term::Vtium, Machine::Map, not_active(), cols, rows, true);
        press(&mut sim, Key::alt('n'));
        assert_eq!(sim.app.node(), "fonts", "{cols}×{rows}");
        let n = sim.app.shared().fonts.used().to_activate().len();
        let bottom = sim.screen().last().cloned().unwrap_or_default();
        assert!(
            bottom.contains(&format!("[A] {}", words::bar(n))),
            "{cols}×{rows}: {bottom}"
        );
        if cols == 100 {
            // Search fits beside Activate needed at 100 columns, and More
            // holds Open
            let search = vtium_config_widgets::contract::row("ctrl-f.view.search")
                .map(|r| format!("[{}] {}", r.bar_key, r.label))
                .expect("the key table's Search");
            for button in [search.as_str(), "[.] More"] {
                assert!(bottom.contains(button), "{bottom}");
            }
        }
        // where the bar has no room for the button, More names it in full
        let bar = vtium_config_tui::view::layout(&sim.app).bar;
        let activate = bar
            .buttons
            .iter()
            .find(|b| b.action == Some("shift-a.view.fonts"))
            .expect("the bar has Activate needed fonts");
        assert_eq!(activate.more, Some(words::button(n)), "{cols}×{rows}");
    }
}
