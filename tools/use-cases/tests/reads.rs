//! The checks that read a field, the top row's count of the changes not
//! saved and a command's exit status, and the step that plays a macro by
//! its name: how each reads, how a malformed one fails at its line, how a
//! name finds its macro, and how the reads judge a step file.

use std::path::PathBuf;

use vtium_use_cases::{Action, Case, Check, MACRO_FOLDERS, Plan, Root, Step, judge_screen};

/// A short case whose `Given` goes on with `body`, which begins on line 9.
fn case(body: &str) -> String {
    format!(
        "kind how-do-i\ntitle How do I do a thing?\n\nGiven\nfile etc/vtium.conf\n    version = 1\n    [display-group console]\n    vt = 5\n{body}"
    )
}

fn root() -> Root {
    Root {
        etc: "/etc/vtium".to_owned(),
        rest: "/usr/local/share/fonts/vtium-use-cases".to_owned(),
    }
}

/// A checkout of this test's own under the build's scratch folder, with
/// `files` at their paths from its top.
fn repo_with(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("use-cases-reads")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in files {
        let to = dir.join(path);
        std::fs::create_dir_all(to.parent().expect("a folder")).expect("the folder");
        std::fs::write(&to, text).expect("the file");
    }
    std::fs::create_dir_all(&dir).expect("the checkout");
    dir
}

#[test]
fn each_new_check_reads() {
    let c = |t: &str| Check::parse(t).unwrap_or_else(|e| panic!("{t}: {e}"));
    assert_eq!(
        c("field \"Font set\" shows \"mono\""),
        Check::Field {
            label: "Font set".to_owned(),
            value: "mono".to_owned()
        }
    );
    assert_eq!(
        c("field \"Size\" shows \"24 pt\""),
        Check::Field {
            label: "Size".to_owned(),
            value: "24 pt".to_owned()
        }
    );
    // an empty value, as a line being typed shows before any text is
    assert_eq!(
        c("field \"Name\" shows \"\""),
        Check::Field {
            label: "Name".to_owned(),
            value: String::new()
        }
    );
    assert_eq!(c("changes wait to be saved"), Check::Waiting(true));
    assert_eq!(c("no change waits to be saved"), Check::Waiting(false));
    assert_eq!(c("command exited 0"), Check::CommandExited(0));
    assert_eq!(c("command exited 3"), Check::CommandExited(3));
}

#[test]
fn a_malformed_new_check_fails_at_its_line() {
    for (check, says) in [
        (
            "field Font set shows \"mono\"",
            "field \"LABEL\" shows \"VALUE\"",
        ),
        (
            "field \"Font set\" is \"mono\"",
            "field \"LABEL\" shows \"VALUE\"",
        ),
        (
            "field \"Font set\" shows mono",
            "field \"LABEL\" shows \"VALUE\"",
        ),
        (
            "field \"\" shows \"mono\"",
            "field \"LABEL\" shows \"VALUE\"",
        ),
        (
            "field \"Font set\" shows \"mono\" twice",
            "nothing after the value",
        ),
        ("change waits to be saved", "unknown check"),
        ("no changes wait to be saved", "unknown check"),
        ("command exited", "unknown check"),
        ("command exited soon", "a status, 0 to 255"),
        ("command exited 256", "a status, 0 to 255"),
    ] {
        let text = case(&format!("When\n1. Press q.\nThen\ncheck {check}\n"));
        let e = Case::parse("a/b", &text).expect_err(check);
        assert!(e.starts_with("a/b:12: "), "{check}: {e}");
        assert!(e.contains(says), "{check}: {e}");
    }
}

#[test]
fn the_step_that_plays_a_macro_reads_and_a_malformed_one_fails_at_its_line() {
    assert_eq!(
        Step::parse("Play the macro refuse-builtin."),
        Ok(Step::Play("refuse-builtin".to_owned()))
    );
    for sentence in [
        "Play the macro .",
        "Play the macro Refuse-Builtin.",
        "Play the macro refuse builtin.",
        "Play the macro ../refuse-builtin.",
        "Play the macro refuse-builtin.vtmacro.",
    ] {
        let text = case(&format!("When\n1. {sentence}\n"));
        let e = Case::parse("a/b", &text).expect_err(sentence);
        assert!(e.starts_with("a/b:10: "), "{sentence}: {e}");
        assert!(e.contains("is not a macro's name"), "{sentence}: {e}");
    }
}

/// A name finds `NAME.vtmacro` in exactly one of the folders where cases
/// find macros; a name no folder holds, or two hold, fails at its step's
/// line, naming the name and the folders.
#[test]
fn a_macro_s_name_finds_its_one_file() {
    let [fixes, scenarios] = MACRO_FOLDERS;
    let macro_text = "# a macro\nAlt+N\nExpect At fonts\n";
    let repo = repo_with(
        "names",
        &[
            (&format!("{fixes}/a-fix.vtmacro"), macro_text),
            (&format!("{scenarios}/a-scenario.vtmacro"), macro_text),
            (&format!("{fixes}/both.vtmacro"), macro_text),
            (&format!("{scenarios}/both.vtmacro"), macro_text),
            (
                "crates/vtium-config-tui/tests/macros/elsewhere.vtmacro",
                macro_text,
            ),
        ],
    );
    for name in ["a-fix", "a-scenario"] {
        let text = case(&format!("When\n1. Play the macro {name}.\n"));
        let mut c = Case::parse("a/b", &text).expect("the case");
        c.read_macros(&repo)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(c.macros, [(name.to_owned(), macro_text.to_owned())]);
    }
    for (name, says) in [
        ("no-such-macro", "no macro is named no-such-macro: none of"),
        ("elsewhere", "no macro is named elsewhere: none of"),
        ("both", "the macro both is ambiguous: both"),
    ] {
        let text = case(&format!("When\n1. Press q.\n2. Play the macro {name}.\n"));
        let mut c = Case::parse("a/b", &text).expect("the case");
        let e = c.read_macros(&repo).expect_err(name);
        assert!(e.starts_with("a/b:11: "), "{name}: {e}");
        assert!(e.contains(says), "{name}: {e}");
        assert!(e.contains(fixes) && e.contains(scenarios), "{name}: {e}");
    }
}

/// The plan carries a played macro as it stands, each step that acts as
/// one macro line, but its `Set Live`: the runner plays live from its
/// first line.
#[test]
fn a_played_macro_becomes_its_own_macro_lines() {
    let [_, scenarios] = MACRO_FOLDERS;
    let repo = repo_with(
        "plays",
        &[(
            &format!("{scenarios}/live-one.vtmacro"),
            "# live\nSet Live\n\nAlt+N\nExpect At fonts\nType \"?\"\nSpace\n",
        )],
    );
    let text = case("When\n1. Go to the Fonts tab.\n2. Play the macro live-one.\n");
    let mut c = Case::parse("a/b", &text).expect("the case");
    c.read_macros(&repo).expect("the macro");
    let plan = Plan::of(&c, &root()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(plan.steps[1].sentence, "Play the macro live-one.");
    assert_eq!(
        plan.steps[1].actions,
        ["Alt+N", "Expect At fonts", "Type \"?\"", "Space"].map(|l| Action::Macro(l.to_owned()))
    );
}

/// A fix whose text holds a placeholder, which vtium-config fills from the
/// problem the fix answers, is refused at the step's line; so is a macro
/// that does not parse.
#[test]
fn a_fix_with_a_placeholder_or_a_broken_macro_is_refused() {
    let [fixes, _] = MACRO_FOLDERS;
    let repo = repo_with(
        "refused",
        &[
            (
                &format!("{fixes}/fills.vtmacro"),
                "Alt+L\nType \"^{look} ${look}\"\nEnter\n",
            ),
            (&format!("{fixes}/broken.vtmacro"), "Fly away\n"),
        ],
    );
    for (name, says) in [
        ("fills", "the macro fills holds the placeholder {look}"),
        ("broken", "the macro broken does not parse"),
    ] {
        let text = case(&format!("When\n1. Play the macro {name}.\n"));
        let mut c = Case::parse("a/b", &text).expect("the case");
        c.read_macros(&repo).expect("the macro's file");
        let e = Plan::of(&c, &root()).expect_err(name);
        assert!(e.starts_with("a/b:10: "), "{name}: {e}");
        assert!(e.contains(says), "{name}: {e}");
    }
    // a case that was not read from a checkout has no macro to play
    let c = Case::parse("a/b", &case("When\n1. Play the macro fills.\n")).expect("the case");
    let e = Plan::of(&c, &root()).expect_err("unread");
    assert!(e.contains("the macro fills was not read"), "{e}");
}

/// The macro that ADR-1518 D6's example plays exists in one folder only,
/// though the player's tests keep a macro of the same name.
#[test]
fn refuse_builtin_names_the_scenario_tests_macro() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut c =
        Case::parse("a/b", &case("When\n1. Play the macro refuse-builtin.\n")).expect("the case");
    c.read_macros(&repo).unwrap_or_else(|e| panic!("{e}"));
    let want = std::fs::read_to_string(
        repo.join("crates/vtium-config/tests/scenarios/macros/refuse-builtin.vtmacro"),
    )
    .expect("the macro");
    assert_eq!(c.macros, [("refuse-builtin".to_owned(), want)]);
}

const FIELDS: &str = "big\tused by the terminal console\nName\tbig\nFont set\tmono\nSize\tautomatic, from vtium.conf\n";

fn field(label: &str, value: &str) -> Check {
    Check::Field {
        label: label.to_owned(),
        value: value.to_owned(),
    }
}

/// A field check reads the fields file: the value there must be the value
/// the check states, whole. The player writes it without the marks the
/// view draws beside it, so a mark left in fails the check.
#[test]
fn a_field_check_reads_the_value_its_label_shows() {
    let j = |c: &Check| judge_screen(c, "", Some(FIELDS));
    assert_eq!(j(&field("Font set", "mono")), Ok(()));
    assert_eq!(j(&field("Name", "big")), Ok(()));
    assert_eq!(j(&field("Size", "automatic, from vtium.conf")), Ok(()));
    let e = j(&field("Font set", "wide")).expect_err("wide");
    assert_eq!(e, "the field \"Font set\" shows \"mono\", not \"wide\"");
    // a mark the player left in the value is part of it
    let marked = judge_screen(&field("Font set", "mono"), "", Some("Font set\tmono ◂ ▸\n"));
    assert!(marked.is_err(), "{marked:?}");
    // a part of the value is not the value
    let e = j(&field("Size", "automatic")).expect_err("a part");
    assert!(e.contains("not \"automatic\""), "{e}");
    let e = j(&field("Font sets", "mono")).expect_err("no such label");
    assert_eq!(
        e,
        "the screen has no field \"Font sets\"; its fields are \"big\", \"Name\", \"Font set\", \"Size\""
    );
    // the line being typed with nothing typed: the label, a tab and no value
    let typed = Some("Name\t\nFont set\tmono\n");
    assert_eq!(judge_screen(&field("Name", ""), "", typed), Ok(()));
    let e = judge_screen(&field("Name", "big"), "", typed).expect_err("empty");
    assert_eq!(e, "the field \"Name\" shows \"\", not \"big\"");
    let e = j(&field("Name", "")).expect_err("not empty");
    assert_eq!(e, "the field \"Name\" shows \"big\", not \"\"");
    let e = judge_screen(&field("Name", "big"), "", Some("")).expect_err("no fields");
    assert!(e.contains("no field \"Name\", and no field at all"), "{e}");
    let e = judge_screen(&field("Name", "big"), "", None).expect_err("no file");
    assert!(e.contains("no fields file"), "{e}");
}

const BAR: &str = " File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help";

/// The top row's facts as the frame draws them: the mode, then ● and the
/// count not saved when changes wait, or ● alone where the row is short,
/// then the problems. A row whose end is in no such form fails.
#[test]
fn the_top_row_says_whether_changes_wait() {
    let wait = Check::Waiting(true);
    let none = Check::Waiting(false);
    let screen = |facts: &str| format!("{BAR}      {facts}\n──────\n body ● 3 not saved\n");
    for facts in [
        "mine · LIVE ● 4 not saved",
        "LIVE ● 1 not saved",
        "LIVE ●",
        "mine · LIVE ● 12 not saved · 2 problems",
        "LIVE ● · 1 problem",
        "mine · scratch copy ● 2 not saved",
    ] {
        assert_eq!(judge_screen(&wait, &screen(facts), None), Ok(()), "{facts}");
        let e = judge_screen(&none, &screen(facts), None).expect_err(facts);
        assert!(e.starts_with("the top row says that changes wait"), "{e}");
    }
    for facts in ["mine · LIVE", "LIVE", "mine · LIVE · 2 problems"] {
        assert_eq!(judge_screen(&none, &screen(facts), None), Ok(()), "{facts}");
        let e = judge_screen(&wait, &screen(facts), None).expect_err(facts);
        assert!(
            e.starts_with("the top row says that no change waits"),
            "{e}"
        );
    }
    // a count that moved off the row's end, or a row with no facts, reads
    // as neither
    for facts in [
        "● 4 not saved · mine · LIVE",
        "mine · LIVE 4 not saved",
        "mine · LIVE ● 0 not saved",
        "mine",
        "",
    ] {
        for check in [&wait, &none] {
            let e = judge_screen(check, &screen(facts), None).expect_err(facts);
            assert!(
                e.starts_with("the top row does not end with the document's facts"),
                "{facts:?}: {e}"
            );
        }
    }
    let e = judge_screen(&none, "", None).expect_err("no screen");
    assert!(e.contains("does not end with the document's facts"), "{e}");
}
