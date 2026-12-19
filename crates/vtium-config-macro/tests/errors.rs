//! Each error the parser reports: the first one only, on one line, naming
//! the line and what the line should hold.
//!
//! References:
//! - ADR-1208 D1: the limits on a line, a file, a count and a pause.
//! - ADR-1208 D2: the error that names the file, the line and what the
//!   line should hold, and Set Live as the first step.

use vtium_config_macro::bounds::{FILE_MAX, LINE_MAX, STEPS_MAX};
use vtium_config_macro::{Parser, parse, parse_bytes, words};

/// The line and the message of the first error in a macro.
fn err(text: &str) -> (usize, String) {
    err_bytes(text.as_bytes())
}

fn err_bytes(data: &[u8]) -> (usize, String) {
    match parse_bytes(data) {
        Ok(m) => panic!("{:?} parsed as {m:?}", String::from_utf8_lossy(data)),
        Err(e) => (e.line(), e.message().to_owned()),
    }
}

/// The message of the error in a one-line macro, checked to be on line 1.
fn msg(line: &str) -> String {
    let (n, m) = err(line);
    assert_eq!(n, 1, "{line:?}: {m}");
    m
}

#[test]
fn the_error_names_the_file_and_the_line() {
    let e = parse("Enter\n# two\nClik \"Save\"\nNope\n").unwrap_err();
    assert_eq!(e.line(), 3);
    let message = words::not_a_step("Clik");
    assert_eq!(e.message(), message);
    assert_eq!(e.to_string(), format!("line 3: {message}"));
    assert_eq!(
        e.in_file("cullet-11.vtmacro").to_string(),
        format!("cullet-11.vtmacro:3: {message}")
    );
}

#[test]
fn an_unknown_word_is_not_a_step() {
    assert_eq!(msg("Clik"), words::not_a_step("Clik"));
    assert_eq!(msg("Enterr 3"), words::not_a_step("Enterr"));
    // A long word is cut short in the message, which stays one line.
    let long = "x".repeat(100);
    assert_eq!(
        msg(&long),
        words::not_a_step(&format!("{}…", "x".repeat(32)))
    );
}

#[test]
fn a_word_in_the_wrong_case_says_so() {
    assert_eq!(msg("type \"a\""), words::step_capitals("type", "Type"));
    assert_eq!(msg("enter"), words::step_capitals("enter", "Enter"));
    assert_eq!(msg("ESC"), words::step_capitals("ESC", "Esc"));
}

#[test]
fn steps_of_vhs_that_macros_lack_do_not_parse() {
    for word in [
        "Output", "Require", "Hide", "Show", "Wait", "Source", "Env", "Copy", "Paste",
    ] {
        assert_eq!(msg(&format!("{word} x")), words::vhs_step(word));
    }
    for line in ["Set FontSize 14", "Set", "Set Live now"] {
        assert_eq!(msg(line), words::SET_TAKES_ONLY_LIVE, "{line}");
    }
}

#[test]
fn a_key_name_must_be_one_the_format_has() {
    assert_eq!(msg("Insert"), words::key_not_pressable("Insert"));
    assert_eq!(msg("Ctrl+Insert"), words::key_not_pressable("Insert"));
    assert_eq!(msg("Ctrl+Foo"), words::not_a_key("Foo"));
    assert_eq!(msg("F13"), words::not_a_step("F13"));
    assert_eq!(msg("Alt+F0"), words::not_a_key("F0"));
}

#[test]
fn modifiers_need_a_key_and_come_once_each() {
    assert_eq!(msg("Ctrl"), words::modifier_alone("Ctrl"));
    assert_eq!(msg("Ctrl+"), words::no_key_after_plus("Ctrl+"));
    assert_eq!(msg("Ctrl+Alt+"), words::no_key_after_plus("Ctrl+Alt+"));
    assert_eq!(
        msg("Ctrl+Ctrl+S"),
        words::modifier_twice("Ctrl+Ctrl+S", "Ctrl")
    );
    // A chord holds each modifier once, on one side.
    for (line, name) in [
        ("RCtrl+Ctrl+S", "Ctrl"),
        ("Ctrl+RCtrl+S", "Ctrl"),
        ("LCtrl+Ctrl+S", "Ctrl"),
        ("RCtrl+RCtrl+S", "Ctrl"),
        ("LAlt+RAlt+N", "Alt"),
        ("Shift+Ctrl+RShift+Tab", "Shift"),
    ] {
        assert_eq!(msg(line), words::modifier_twice_sided(line, name));
    }
    assert_eq!(msg("Super+X"), words::not_a_modifier("Super"));
    // A modifier spelled with the wrong capitals.
    for (word, right) in [
        ("ctrl", "Ctrl"),
        ("Rctrl", "RCtrl"),
        ("rctrl", "RCtrl"),
        ("LALT", "LAlt"),
        ("rShift", "RShift"),
    ] {
        assert_eq!(
            msg(&format!("{word}+X")),
            words::modifier_capitals(word, right)
        );
    }
    assert_eq!(msg("RCtrl"), words::modifier_alone("RCtrl"));
    assert_eq!(msg("RCtrl+"), words::no_key_after_plus("RCtrl+"));
    assert_eq!(msg("rctrl"), words::step_capitals("rctrl", "RCtrl"));
}

#[test]
fn a_count_runs_from_1_to_100() {
    let m = words::key_count();
    for line in [
        "Down 0",
        "Down 101",
        "Down 3x",
        "Down -1",
        "Down +3",
        "Down 3 4",
        "Down 99999999999999999999",
        "Enter # a note",
    ] {
        assert_eq!(msg(line), m, "{line}");
    }
    assert!(parse("Down 1\nDown 100\n").is_ok());
}

#[test]
fn quoted_text_must_be_quoted_closed_and_alone() {
    let (text, label) = (words::QUOTED_TEXT, words::QUOTED_LABEL);
    assert_eq!(msg("Type cullet"), words::TYPE_NEEDS_QUOTES);
    assert_eq!(msg("Type"), words::TYPE_NEEDS_QUOTES);
    assert_eq!(msg("Type \"cullet"), words::no_closing_quote(text, "Type"));
    assert_eq!(
        msg("Type 'say \"hi\""),
        words::no_closing_quote(text, "Type")
    );
    assert_eq!(msg("Type \"a\" \"b\""), words::only_quoted_text("Type"));
    assert_eq!(msg("Type \"\""), words::quoted_empty(text, "Type"));
    assert_eq!(msg("Click Save"), words::CLICK_NEEDS_LABEL);
    assert_eq!(msg("Click"), words::CLICK_NEEDS_LABEL);
    assert_eq!(msg("Click Mouse Save"), words::CLICK_MOUSE_NEEDS_LABEL);
    assert_eq!(msg("Click \"Save\" now"), words::only_quoted_text("Click"));
    assert_eq!(msg("Click ''"), words::quoted_empty(label, "Click"));
    assert_eq!(
        msg("Click Mouse ''"),
        words::quoted_empty(label, "Click Mouse")
    );
    assert_eq!(msg("Choose ''"), words::quoted_empty(label, "Choose"));
    assert_eq!(
        msg("Click Mouse \"a"),
        words::no_closing_quote(label, "Click Mouse")
    );
}

#[test]
fn a_label_reads_as_the_screen_does() {
    let label = words::QUOTED_LABEL;
    assert_eq!(msg("Click \" Save\""), words::label_spacing(label, "Click"));
    assert_eq!(
        msg("Click Mouse \"Save \""),
        words::label_spacing(label, "Click Mouse")
    );
    assert_eq!(
        msg("Choose \"11  pt\""),
        words::label_spacing(label, "Choose")
    );
    assert_eq!(
        msg("Click \"a\tb\""),
        words::label_holds_tab(label, "Click")
    );
}

#[test]
fn type_text_holds_no_tab() {
    assert_eq!(msg("Type \"a\tb\""), words::TYPE_HOLDS_TAB);
}

#[test]
fn text_and_labels_have_a_longest() {
    let t = "a".repeat(1001);
    assert_eq!(msg(&format!("Type \"{t}\"")), words::type_too_long());
    assert!(parse(&format!("Type \"{}\"", "a".repeat(1000))).is_ok());
    let l = "a".repeat(257);
    assert_eq!(
        msg(&format!("Click \"{l}\"")),
        words::label_too_long(words::QUOTED_LABEL, "Click")
    );
    assert_eq!(
        msg(&format!("Choose \"{l}\"")),
        words::label_too_long(words::QUOTED_LABEL, "Choose")
    );
    assert!(parse(&format!("Click \"{}\"", "é".repeat(256))).is_ok());
}

#[test]
fn expect_takes_at_and_a_place() {
    assert_eq!(msg("Expect"), words::EXPECT_TAKES);
    assert_eq!(msg("Expect Done"), words::EXPECT_TAKES);
    let at = words::expect_at_needs_place();
    for line in [
        "Expect At",
        "Expect At Looks",
        "Expect At looks..look",
        "Expect At .looks",
        "Expect At looks look",
    ] {
        assert_eq!(msg(line), at, "{line}");
    }
    assert_eq!(msg(&format!("Expect At {}", "a".repeat(65))), at);
    assert!(parse(&format!("Expect At {}", "a".repeat(64))).is_ok());
}

/// Each of the five steps that left the grammar, as a macro could write
/// it, with the form the refusal names.
const CHECKS: [(&str, &str); 14] = [
    ("Expect \"11 pt\"", "Expect \"TEXT\""),
    ("Expect 'always active'", "Expect \"TEXT\""),
    ("Expect `it's`", "Expect \"TEXT\""),
    ("Expect ''", "Expect \"TEXT\""),
    ("Expect Not \"problems\"", "Expect Not \"TEXT\""),
    ("Expect Not", "Expect Not \"TEXT\""),
    ("Expect Saved", "Expect Saved"),
    ("Expect Saved now", "Expect Saved"),
    ("Expect Unsaved", "Expect Unsaved"),
    ("Expect Exited 0", "Expect Exited N"),
    ("Expect Exited 255", "Expect Exited N"),
    ("Expect Exited", "Expect Exited N"),
    ("Expect\tSaved", "Expect Saved"),
    ("  Expect   Unsaved  ", "Expect Unsaved"),
];

#[test]
fn the_parser_refuses_each_step_that_checks_with_its_line() {
    for (line, form) in CHECKS {
        let text = format!("Alt+N\n# a comment\nExpect At fonts\n{line}\nEnter\n");
        let e = parse(&text).expect_err(line);
        assert_eq!(e.line(), 4, "{line}");
        let message = words::check_in_a_case(form);
        assert_eq!(e.message(), message, "{line}");
        assert_eq!(e.to_string(), format!("line 4: {message}"), "{line}");
        assert_eq!(
            e.in_file("old.vtmacro").to_string(),
            format!("old.vtmacro:4: {message}"),
            "{line}"
        );
    }
    // Each of the five forms is among the lines above.
    for form in [
        "Expect \"TEXT\"",
        "Expect Not \"TEXT\"",
        "Expect Saved",
        "Expect Unsaved",
        "Expect Exited N",
    ] {
        assert!(CHECKS.iter().any(|(_, f)| *f == form), "{form}");
    }
}

#[test]
fn the_refusal_says_a_check_belongs_in_an_acceptance_test_case() {
    let message = words::check_in_a_case("Expect Saved");
    assert!(
        message.starts_with("Expect Saved is an expected result."),
        "{message}"
    );
    assert!(!message.contains("check"), "{message}");
    assert!(message.contains("acceptance test case"), "{message}");
    assert!(message.contains("Expect At"), "{message}");
}

#[test]
fn a_stream_refuses_a_step_that_checks_at_its_line() {
    let mut r = std::io::Cursor::new("Alt+N\nExpect Saved\nEnter\n");
    let mut p = Parser::new();
    assert!(p.read(&mut r).expect("a line").is_ok());
    let e = p.read(&mut r).expect("a line").expect_err("refused");
    assert_eq!(e.line(), 2);
    assert_eq!(e.message(), words::check_in_a_case("Expect Saved"));
    assert!(p.read(&mut r).is_none());
}

#[test]
fn sleep_lasts_from_1_ms_to_60_s() {
    for line in [
        "Sleep",
        "Sleep 0.5ms",
        "Sleep .5",
        "Sleep 2.",
        "Sleep 1.2.3",
        "Sleep 2 s",
        "Sleep 2m",
        "Sleep ms",
        "Sleep 2s 3s",
        "Sleep -1s",
    ] {
        assert_eq!(msg(line), words::SLEEP_TAKES, "{line}");
    }
    let long = words::sleep_too_long(60);
    for line in [
        "Sleep 61s",
        "Sleep 61",
        "Sleep 60.001",
        "Sleep 60001ms",
        "Sleep 99999999999999999999s",
        "Sleep 99999999999999999999.5",
    ] {
        assert_eq!(msg(line), long, "{line}");
    }
    assert!(parse("Sleep 60\nSleep 60000ms\n").is_ok());
    for line in ["Sleep 0ms", "Sleep 0s", "Sleep 0", "Sleep 0.000"] {
        assert_eq!(msg(line), words::SLEEP_NO_TIME, "{line}");
    }
    assert_eq!(msg("Sleep 0.0005"), words::SLEEP_TOO_FINE);
}

#[test]
fn a_pace_after_a_steps_name_is_refused() {
    assert_eq!(
        msg("Type@500ms \"cullet\""),
        words::step_speed("Type@500ms", "Type", "500ms")
    );
    assert_eq!(
        msg("Down@100ms 3"),
        words::step_speed("Down@100ms", "Down", "100ms")
    );
    assert_eq!(
        msg("Ctrl+S@1s"),
        words::step_speed("Ctrl+S@1s", "Ctrl+S", "1s")
    );
    // Ctrl and @ is a key, and @ alone is one too.
    assert!(parse("Ctrl+@\n@\n").is_ok());
}

#[test]
fn screenshot_names_a_file_of_its_own() {
    let form = words::screenshot_needs_name();
    for line in [
        "Screenshot",
        "Screenshot .hidden",
        "Screenshot a/b",
        "Screenshot ../x",
        "Screenshot a b",
        "Screenshot \"a\"",
        "Screenshot é",
    ] {
        assert_eq!(msg(line), form, "{line}");
    }
    assert_eq!(msg(&format!("Screenshot {}", "a".repeat(65))), form);
    assert!(parse(&format!("Screenshot {}", "a".repeat(64))).is_ok());
    for name in ["failure", "step-0007", "step-one", "step-", "live"] {
        assert_eq!(
            msg(&format!("Screenshot {name}")),
            words::screenshot_name_reserved(name)
        );
    }
    // A name with a character a name cannot hold gets the form, even when
    // it starts like debug mode's own.
    assert_eq!(msg("Screenshot step-../x"), form);
}

#[test]
fn a_screenshot_name_is_used_once() {
    assert_eq!(
        err("Screenshot a\nEnter\n# c\nScreenshot b\nScreenshot a\n"),
        (5, words::screenshot_name_used("a", 1))
    );
    // A stream checks the names too.
    let mut p = Parser::new();
    p.line(b"Screenshot x").unwrap();
    assert_eq!(p.line(b"Screenshot x").unwrap_err().line(), 2);
}

#[test]
fn set_live_after_a_step_fails() {
    let m = words::SET_LIVE_FIRST.to_owned();
    assert_eq!(err("Enter\nSet Live\n"), (2, m.clone()));
    assert_eq!(err("# c\n\nSet Live\nSet Live\n"), (4, m));
}

#[test]
fn a_line_holds_no_control_character_and_is_utf8() {
    for line in ["Enter\u{7}", "# bell \u{7}", "Type \"a\rb\""] {
        assert_eq!(msg(line), words::LINE_HOLDS_CONTROL, "{line:?}");
    }
    assert_eq!(
        err_bytes(b"Enter\nType \"\xff\"\n"),
        (2, words::LINE_NOT_UTF8.to_owned())
    );
    // A byte-order mark counts only at the start of the file.
    assert_eq!(
        err("Enter\n\u{feff}Down\n").1,
        words::not_a_step("\u{feff}Down")
    );
}

#[test]
fn a_line_holds_at_most_line_max_bytes() {
    let ok = format!("#{}", "a".repeat(LINE_MAX - 1));
    assert!(parse(&ok).is_ok());
    let long = format!("Enter\n#{}\n", "a".repeat(LINE_MAX));
    assert_eq!(err(&long), (2, words::line_too_long()));
    // A carriage return before the newline is not part of the line.
    assert!(parse(&format!("{ok}\r\n")).is_ok());
}

#[test]
fn a_macro_holds_at_most_steps_max_lines() {
    let ok = "\n".repeat(STEPS_MAX);
    assert_eq!(parse(&ok).unwrap().steps().len(), STEPS_MAX);
    let over = format!("{ok}Enter\n");
    assert_eq!(err(&over), (STEPS_MAX + 1, words::macro_too_long()));
}

#[test]
fn a_macro_holds_at_most_file_max_bytes() {
    // Lines of 4000 bytes and a newline each; the line that crosses the
    // bound is the one named.
    let row = format!("#{}\n", "a".repeat(3999));
    let rows = FILE_MAX / row.len();
    let mut text = row.repeat(rows);
    assert!(parse(&text).is_ok());
    text.push_str(&row);
    assert_eq!(err(&text), (rows + 1, words::macro_too_large(1)));
    // A huge single line stops at the bound without reading the rest.
    let huge = vec![b'a'; 64 * FILE_MAX];
    assert_eq!(err_bytes(&huge), (1, words::macro_too_large(1)));
}

#[test]
fn the_parser_reads_a_macro_line_by_line() {
    // As `--macro -` does: each line parses as it arrives, with its number.
    let mut p = Parser::new();
    assert!(p.line(b"# streamed").is_ok());
    assert!(p.line(b"Enter").is_ok());
    let e = p.line(b"Set Live").unwrap_err();
    assert_eq!(e.line(), 3);
    let e = p.line(b"Clik").unwrap_err();
    assert_eq!(
        e.to_string(),
        format!("line 4: {}", words::not_a_step("Clik"))
    );
}

#[test]
fn choose_needs_a_label_and_for_needs_a_field() {
    assert_eq!(msg("Choose"), words::CHOOSE_NEEDS_LABEL);
    assert_eq!(msg("Choose New look"), words::CHOOSE_NEEDS_LABEL);
    assert_eq!(
        msg("Choose \"New look"),
        words::no_closing_quote(words::QUOTED_LABEL, "Choose")
    );
    assert_eq!(
        msg("Choose \"\""),
        words::quoted_empty(words::QUOTED_LABEL, "Choose")
    );
    assert_eq!(
        msg("Choose \" New\""),
        words::label_spacing(words::QUOTED_LABEL, "Choose")
    );
    // After the label, only For and a field.
    assert_eq!(msg("Choose \"mono\" Font set"), words::CHOOSE_TAKES);
    assert_eq!(msg("Choose \"mono\" for \"Font set\""), words::CHOOSE_TAKES);
    assert_eq!(msg("Choose \"mono\" For"), words::FOR_NEEDS_FIELD);
    assert_eq!(msg("Choose \"mono\" For Font"), words::FOR_NEEDS_FIELD);
    assert_eq!(
        msg("Choose \"mono\" For \"Font set"),
        words::no_closing_quote(words::QUOTED_FIELD, "For")
    );
    assert_eq!(
        msg("Choose \"mono\" For \"Font  set\""),
        words::label_spacing(words::QUOTED_FIELD, "For")
    );
    assert_eq!(
        msg("Choose \"mono\" For \"Font set\" now"),
        words::only_quoted_text("For")
    );
}

#[test]
fn erase_takes_nothing_after_it() {
    assert_eq!(msg("Erase 3"), words::ERASE_TAKES_NOTHING);
    assert_eq!(msg("Erase \"name\""), words::ERASE_TAKES_NOTHING);
    assert_eq!(msg("erase"), words::step_capitals("erase", "Erase"));
    assert_eq!(
        msg("choose \"a\""),
        words::step_capitals("choose", "Choose")
    );
    assert_eq!(
        msg("Erase@1s"),
        words::step_speed("Erase@1s", "Erase", "1s")
    );
}
