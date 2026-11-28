//! The chords a key step may press: every Ctrl and Alt chord, with a
//! modifier on either side. Ctrl and I, M, H or [ send the same byte as
//! Tab, Enter, Backspace and Escape, so they parse as those keys and the
//! canonical text writes them that way. Every other chord parses as
//! written, Alt and [, ], _ or a capital P among them. A modifier is the
//! left-hand key unless the macro writes `R` before it, and a chord sends
//! the same bytes from either side.
//!
//! References:
//! - ADR-1208 D2: a macro may press any Ctrl and Alt chord, a modifier is
//!   the left-hand key by default, and `RCtrl`, `RAlt` and `RShift` name
//!   the right-hand one.
//! - ADR-1208 D3: a key reaches the TUI as a terminal sends it.
//! - ADR-1208 D10: the key type, a set of modifiers and a key.

use std::hash::{Hash, Hasher};

use vtium_config_macro::{
    Character, Count, Key, KeyPath, KeyPress, KeyStep, Mods, Side, Step, Unpressable, parse,
};

const CTRL: Mods = Mods {
    ctrl: true,
    ..Mods::NONE
};
const RCTRL: Mods = Mods {
    ctrl: true,
    right_ctrl: true,
    ..Mods::NONE
};
const ALT: Mods = Mods {
    alt: true,
    ..Mods::NONE
};
const ALT_SHIFT: Mods = Mods {
    alt: true,
    shift: true,
    ..Mods::NONE
};

fn ch(mods: Mods, c: char) -> KeyPress {
    KeyPress {
        mods,
        key: Key::Char(Character::new(c).unwrap()),
    }
}

fn one(line: &str) -> Step {
    let m = parse(line).unwrap_or_else(|e| panic!("{line:?}: {e}"));
    assert_eq!(m.steps().len(), 1, "{line:?}");
    m.steps()[0].clone()
}

fn plain(key: Key, n: u8) -> Step {
    Step::Key(KeyStep::new(KeyPress::plain(key), Count::new(n).unwrap()).unwrap())
}

fn press(line: &str) -> KeyPress {
    match one(line) {
        Step::Key(k) => k.press(),
        other => panic!("{line:?} is not a key step: {other:?}"),
    }
}

/// The canonical text of one line.
fn canonical(line: &str) -> String {
    parse(line)
        .unwrap_or_else(|e| panic!("{line:?}: {e}"))
        .to_string()
}

#[test]
fn ctrl_chords_that_share_a_byte_with_a_key_are_that_key() {
    for (chord, key) in [
        ("Ctrl+I", Key::Tab),
        ("Ctrl+M", Key::Enter),
        ("Ctrl+H", Key::Backspace),
        ("Ctrl+[", Key::Escape),
        ("Ctrl+i", Key::Tab),
        ("Ctrl+m", Key::Enter),
        ("Ctrl+h", Key::Backspace),
        // The right-hand Ctrl sends the same byte.
        ("RCtrl+I", Key::Tab),
        ("LCtrl+[", Key::Escape),
    ] {
        assert_eq!(one(chord), plain(key, 1), "{chord}");
        assert_eq!(one(&format!("{chord} 3")), plain(key, 3), "{chord} 3");
    }
    // The canonical text writes the key the TUI gets.
    assert_eq!(canonical("Ctrl+I\nCtrl+[ 2\n"), "Tab\nEscape 2\n");
    // A step built from the chord holds the same key.
    let built = KeyStep::new(ch(CTRL, 'M'), Count::ONE).unwrap();
    assert_eq!(built.press(), KeyPress::plain(Key::Enter));
    let built = KeyStep::new(ch(RCTRL, 'H'), Count::ONE).unwrap();
    assert_eq!(built.press(), KeyPress::plain(Key::Backspace));
    // Other Ctrl chords, and these letters with more modifiers, stay as written.
    assert_eq!(
        one("Ctrl+S"),
        Step::Key(KeyStep::new(ch(CTRL, 'S'), Count::ONE).unwrap())
    );
    assert_eq!(canonical("Ctrl+Alt+I\n"), "Ctrl+Alt+I\n");
}

#[test]
fn every_alt_chord_parses_as_written() {
    // Alt and the bytes that would open a control sequence or a control
    // string after ESC, which the player hands to the TUI's decoder.
    for (line, want) in [
        ("Alt+[", "Alt+[\n"),
        ("Alt+Shift+P", "Alt+Shift+P\n"),
        ("Alt+]", "Alt+]\n"),
        ("Alt+Shift+_", "Alt+Shift+_\n"),
        ("Alt+P", "Alt+P\n"),
        ("Shift+Alt+p", "Alt+Shift+p\n"),
        ("Alt+_", "Alt+_\n"),
        ("Alt+Shift+[ 2", "Alt+Shift+[ 2\n"),
        ("Alt+] 5", "Alt+] 5\n"),
        ("RAlt+[", "RAlt+[\n"),
        ("Alt+Shift+O", "Alt+Shift+O\n"),
        ("Alt+Shift+L", "Alt+Shift+L\n"),
        ("Alt+{", "Alt+{\n"),
        ("Alt+Enter", "Alt+Enter\n"),
        ("Alt+Escape", "Alt+Escape\n"),
        ("Ctrl+Alt+[", "Ctrl+Alt+[\n"),
    ] {
        assert_eq!(canonical(line), want, "{line}");
    }
    assert_eq!(press("Alt+["), ch(ALT, '['));
    assert_eq!(press("Alt+Shift+P"), ch(ALT_SHIFT, 'P'));
}

#[test]
fn every_ctrl_chord_parses_as_written() {
    for c in ('A'..='Z').chain(['@', '\\', ']', '^', '_', '?', '2', '8']) {
        let line = format!("Ctrl+{c}");
        let step = one(&line);
        if matches!(c, 'I' | 'M' | 'H') {
            assert!(
                matches!(step, Step::Key(k) if k.press().mods.is_empty()),
                "{line}"
            );
        } else {
            assert_eq!(canonical(&line), format!("{line}\n"));
        }
    }
    assert_eq!(canonical("Ctrl+Space\n"), "Ctrl+Space\n");
}

#[test]
fn a_step_built_from_any_chord_is_taken_and_only_a_bare_hash_is_refused() {
    for press in [ch(ALT, '['), ch(ALT_SHIFT, 'p'), ch(ALT, ']'), ch(ALT, '_')] {
        let step = KeyStep::new(press, Count::ONE).unwrap();
        assert_eq!(step.press(), press);
    }
    // A bare # writes a line that reads as a comment.
    assert_eq!(
        KeyStep::new(ch(Mods::NONE, '#'), Count::ONE),
        Err(Unpressable::Hash)
    );
    // With a modifier it is a chord like any other.
    assert!(KeyStep::new(ch(ALT, '#'), Count::ONE).is_ok());
    assert_eq!(canonical("Ctrl+#\n"), "Ctrl+#\n");
}

#[test]
fn a_key_path_with_any_chord_becomes_a_macro() {
    let mut p = KeyPath::new();
    p.push(KeyPress::plain(Key::Down));
    p.push(ch(ALT, ']'));
    p.push(ch(RCTRL, 'S'));
    assert_eq!(p.to_string(), "Down Alt+] RCtrl+S");
    let m = p.to_macro().unwrap();
    assert_eq!(m.to_string(), "Down\nAlt+]\nRCtrl+S\n");
    assert_eq!(parse(&m.to_string()).unwrap(), m);
    // Ctrl+I in a path plays back as Tab.
    let mut p = KeyPath::new();
    p.push(ch(CTRL, 'I'));
    assert_eq!(p.to_macro().unwrap().to_string(), "Tab\n");
    // A key path reads the sides too.
    let p: KeyPath = "RAlt+N LShift+Tab".parse().unwrap();
    assert_eq!(p.to_string(), "RAlt+N Shift+Tab");
}

#[test]
fn each_modifier_names_its_side_and_defaults_to_the_left() {
    for (line, ctrl, alt, shift) in [
        ("Ctrl+S", Some(Side::Left), None, None),
        ("LCtrl+S", Some(Side::Left), None, None),
        ("RCtrl+S", Some(Side::Right), None, None),
        ("Alt+N", None, Some(Side::Left), None),
        ("LAlt+N", None, Some(Side::Left), None),
        ("RAlt+N", None, Some(Side::Right), None),
        ("Shift+Tab", None, None, Some(Side::Left)),
        ("LShift+Tab", None, None, Some(Side::Left)),
        ("RShift+Tab", None, None, Some(Side::Right)),
        (
            "RCtrl+LAlt+RShift+X",
            Some(Side::Right),
            Some(Side::Left),
            Some(Side::Right),
        ),
        ("x", None, None, None),
    ] {
        let mods = press(line).mods;
        assert_eq!(
            (mods.ctrl_side(), mods.alt_side(), mods.shift_side()),
            (ctrl, alt, shift),
            "{line}"
        );
    }
    // The held modifiers are the same on either side.
    let right = press("RCtrl+RAlt+RShift+X").mods;
    assert!(right.ctrl && right.alt && right.shift);
    assert_eq!(right.on_the_left(), press("Ctrl+Alt+Shift+X").mods);
    assert_ne!(right, press("Ctrl+Alt+Shift+X").mods);
}

#[test]
fn the_canonical_text_writes_the_left_side_plainly_and_the_right_with_r() {
    for (line, want) in [
        ("LCtrl+S", "Ctrl+S\n"),
        ("RCtrl+S", "RCtrl+S\n"),
        ("LAlt+N", "Alt+N\n"),
        ("RAlt+N", "RAlt+N\n"),
        ("LShift+Tab", "Shift+Tab\n"),
        ("RShift+Tab", "RShift+Tab\n"),
        // In the order Ctrl, Alt, Shift, whatever the order written.
        ("RShift+LAlt+RCtrl+X 3", "RCtrl+Alt+RShift+X 3\n"),
        ("RAlt+Ctrl+Up", "Ctrl+RAlt+Up\n"),
    ] {
        assert_eq!(canonical(line), want, "{line}");
        assert_eq!(canonical(want), want, "{want} is its own canonical text");
    }
}

#[test]
fn a_right_flag_counts_only_while_its_modifier_is_held() {
    // A right-hand flag with its modifier released names no key, so the
    // two sets are the same set, and the canonical text agrees.
    let stray = Mods {
        right_alt: true,
        ..CTRL
    };
    assert_eq!(stray, CTRL);
    assert_eq!(stray.alt_side(), None);
    let step = KeyStep::new(ch(stray, 'S'), Count::ONE).unwrap();
    assert_eq!(step.to_string(), "Ctrl+S");
    // Equal sets hash the same.
    let hash = |m: Mods| {
        let mut h = std::hash::DefaultHasher::new();
        m.hash(&mut h);
        h.finish()
    };
    assert_eq!(hash(stray), hash(CTRL));
}
