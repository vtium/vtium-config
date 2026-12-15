//! The two example macros of the record parse, step for step, and write
//! back as the same text. The record's earlier text of each, which
//! checked the screen and the saved state, is refused at its first check.
//!
//! References:
//! - ADR-1208 D2, "Two macros": the macro that sets Cullet Mono at 11 pt
//!   and the macro that presses Space on the built-in font.
//! - ADR-1518 D1: each part of a macro ends with `Expect At`, and the
//!   parser refuses the five steps that left the grammar.

use vtium_config_macro::{
    Character, Count, Expectation, Key, KeyPress, KeyStep, Label, Mods, Node, Step, parse, words,
};

const CULLET_11: &str = r#"# Make the console draw Cullet Mono at 11 pt, and save it.
# Run it with: vtium config tui --macro cullet-11.vtmacro --live
Set Live
Alt+L
Expect At looks
Click "console"
Enter
Click "Font set"
Enter
Click "cullet-mono"
Enter
Click "Size"
Enter
Click "11 pt"
Enter
Expect At looks.look
Escape
Ctrl+S
Enter
Expect At any.save.done
"#;

const REFUSE_BUILTIN: &str = r#"# The built-in font is always active, so Space on it changes nothing.
Alt+N
Expect At fonts
Click "built-in"
Space
Expect At fonts
"#;

fn key(mods: Mods, key: Key) -> Step {
    Step::Key(KeyStep::new(KeyPress { mods, key }, Count::ONE).unwrap())
}

fn letter(mods: Mods, c: char) -> Step {
    key(mods, Key::Char(Character::new(c).unwrap()))
}

fn click(l: &str) -> Step {
    Step::Click(Label::new(l).unwrap())
}

fn at(n: &str) -> Step {
    Step::Expect(Expectation::At(Node::new(n).unwrap()))
}

const ALT: Mods = Mods {
    alt: true,
    ..Mods::NONE
};
const CTRL: Mods = Mods {
    ctrl: true,
    ..Mods::NONE
};

#[test]
fn the_cullet_macro_parses_step_for_step() {
    let m = parse(CULLET_11).unwrap();
    let steps = m.steps();
    assert!(
        matches!(&steps[0], Step::Comment(c) if c.as_str() == " Make the console draw Cullet Mono at 11 pt, and save it.")
    );
    assert!(matches!(&steps[1], Step::Comment(_)));
    let enter = key(Mods::NONE, Key::Enter);
    let rest = [
        Step::SetLive,
        letter(ALT, 'L'),
        at("looks"),
        click("console"),
        enter.clone(),
        click("Font set"),
        enter.clone(),
        click("cullet-mono"),
        enter.clone(),
        click("Size"),
        enter.clone(),
        click("11 pt"),
        enter.clone(),
        at("looks.look"),
        key(Mods::NONE, Key::Escape),
        letter(CTRL, 'S'),
        enter,
        at("any.save.done"),
    ];
    assert_eq!(&steps[2..], rest);
    assert!(m.is_live());
    // Line 18 is the Ctrl+S that saves, the line a live run's journal names.
    assert_eq!(
        m.numbered().find(|(n, _)| *n == 18).map(|(_, s)| s.clone()),
        Some(letter(CTRL, 'S'))
    );
    assert_eq!(m.to_string(), CULLET_11);
}

#[test]
fn the_cullet_macro_without_set_live_rehearses() {
    let rehearsal = CULLET_11.replace("Set Live\n", "");
    let m = parse(&rehearsal).unwrap();
    assert!(!m.is_live());
    assert_eq!(m.steps().len(), 19);
}

#[test]
fn the_refusal_macro_parses_step_for_step() {
    let m = parse(REFUSE_BUILTIN).unwrap();
    let rest = [
        letter(ALT, 'N'),
        at("fonts"),
        click("built-in"),
        key(Mods::NONE, Key::Space),
        at("fonts"),
    ];
    assert_eq!(&m.steps()[1..], rest);
    assert!(!m.is_live());
    // Line 6 makes sure the TUI rests in Fonts once Space has played.
    assert_eq!(
        m.numbered().find(|(n, _)| *n == 6).map(|(_, s)| s.clone()),
        Some(at("fonts"))
    );
    assert_eq!(m.to_string(), REFUSE_BUILTIN);
}

/// The text of each macro as the record wrote it before ADR-1518, with
/// the line of its first check and that check's form.
const BEFORE: [(&str, usize, &str); 2] = [
    (
        "Set Live\nAlt+L\nExpect At looks\nClick \"console\"\nEnter\nClick \"Font set\"\nEnter\nClick \"cullet-mono\"\nEnter\nClick \"Size\"\nEnter\nClick \"11 pt\"\nEnter\nExpect \"cullet-mono\"\nExpect \"11 pt\"\nCtrl+S\nEnter\nExpect Saved\n",
        14,
        "Expect \"TEXT\"",
    ),
    (
        "Alt+N\nExpect At fonts\nClick \"built-in\"\nSpace\nExpect \"always active\"\nExpect Saved\n",
        5,
        "Expect \"TEXT\"",
    ),
];

#[test]
fn the_record_s_earlier_macros_are_refused_at_their_first_check() {
    for (text, line, form) in BEFORE {
        let e = parse(text).expect_err(text);
        assert_eq!(e.line(), line, "{text}");
        assert_eq!(e.message(), words::check_in_a_case(form), "{text}");
    }
    // Each check after the first is refused on its own line too.
    let e = parse("Alt+N\nExpect Saved\n").unwrap_err();
    assert_eq!(
        (e.line(), e.message()),
        (2, words::check_in_a_case("Expect Saved").as_str())
    );
}
