//! Fix handles the problem on the same keypress. The tests drive the
//! real tabs and check what changed in the document or the screen.
//!
//! References:
//! - ADR-1208 D11: an automatic fix edits the draft in one step.
//! - ADR-1403 D11, "Problems and their fixes": `[f] Fix` on the Problems list.

use vtium_config_core::document::{Change, Edit, FontSetEdit};
use vtium_config_core::fixes::{Fix, Kind};
use vtium_config_core::ui::Shared;
use vtium_config_widgets::keys::{Code, Key};

use crate::sim::{Machine, Sim, Term};

/// The terminal sizes the checks use.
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

/// The Problems list takes the person to the offending setting, look,
/// or file, leaving the choice of a replacement to them.
#[test]
fn f_opens_the_editor_at_the_problem_without_changing_the_draft() {
    use vtium_config_core::{
        drafts::{Checked, Verdict},
        fixture,
    };
    for (problem, node, item) in [
        (
            "`font-size` cannot be huge.",
            "settings.section",
            "font-size",
        ),
        ("Look big uses the font set absent.", "looks.look", "big"),
        ("Unrecognised line.", "any.changes", "vtium.conf"),
    ] {
        let mut shared = Machine::Map.shared();
        let shown = fixture::shown(fixture::padnoir::NAME);
        shared.checked(
            Checked {
                verdict: Verdict::Failed,
                problems: vec![format!("{}:3: {problem}", shown.display())],
                notes: Vec::new(),
            },
            shown,
        );
        let mut sim = Sim::start_on(Term::Vtium, Machine::Map, shared, 80, 25, true);
        let before = sim.app.shared().document().count();
        press(&mut sim, Key::alt('p'));
        press(&mut sim, Key::char('f'));
        let screen = sim.screen().join("\n");
        assert_eq!(sim.app.node(), node, "{screen}");
        assert!(screen.contains(item), "{screen}");
        assert_eq!(sim.app.shared().document().count(), before);
    }
}

#[test]
fn f_on_the_line_of_fonts_not_active_activates_them_as_one_change_that_undo_takes_back() {
    for (cols, rows) in SIZES {
        let mut sim = Sim::start_on(Term::Vtium, Machine::Map, not_active(), cols, rows, true);
        let before = sim.app.shared().document().count();
        assert_eq!(sim.app.shared().fonts.used().to_activate().len(), 1);
        let here = sim.app.node();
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
        assert_eq!(sim.app.node(), here, "the fix keeps the current tab");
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
fn f_on_the_card_activates_the_look_s_fonts_and_shows_what_is_left() {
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
        // the look's fonts show behind More details, the last line on the card
        for _ in 0..6 {
            press(&mut sim, Key::plain(Code::Down));
        }
        press(&mut sim, Key::plain(Code::Enter));
        let text = sim.screen().join("\n");
        assert!(text.contains("1 font not active · [A] Activate"), "{text}");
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
        assert_eq!(
            sim.app.fix_here(),
            Some(Fix::with(
                Kind::FontFailsTrust,
                "/usr/local/share/fonts/NotoColorEmoji.ttf"
            ))
        );
        press(&mut sim, Key::char('f'));
        assert_eq!(sim.app.node(), "fonts");
        assert!(crate::sim::highlighted(&sim.draw()).contains("NotoColo"));
        press(&mut sim, Key::ctrl('z'));
        assert_eq!(sim.app.shared().document().count(), before);
    }
}
