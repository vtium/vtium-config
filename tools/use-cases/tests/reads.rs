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

const FIELDS: &str = "big\tused by the terminal console\nName\tbig\nFont set\tmono\nSize\tsame as every look: automatic\n";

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
    assert_eq!(j(&field("Size", "same as every look: automatic")), Ok(()));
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
        // the forms of crates/vtium-config-widgets/src/frame/top.rs's tests
        "LIVE 1 not saved, 1 problem",
        "LIVE ● 1284, 57 problems",
        "LIVE ● 99999, 9999",
        "● 99999999, 99999999",
    ] {
        assert_eq!(judge_screen(&wait, &screen(facts), None), Ok(()), "{facts}");
        let e = judge_screen(&none, &screen(facts), None).expect_err(facts);
        assert!(e.starts_with("the top row says that changes wait"), "{e}");
    }
    for facts in [
        "mine · LIVE",
        "LIVE",
        "mine · LIVE · 2 problems",
        "LIVE · 57",
    ] {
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
        "mine · LIVE ● 3, 1 problem",
        "LIVE ● 3 · 1 problem",
        "LIVE ● 3 not saved, 1 problem",
        "LIVE · 1 problem, 2",
        "Help 3, 1 problem",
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

/// The top row as vtium-config's frame draws it on a screen `cols` wide,
/// in a macro's live run of the draft mine on the Flow tab, with
/// `not_saved` changes not saved and `problems` problems.
fn drawn(cols: u16, not_saved: usize, problems: usize) -> String {
    use ratatui_core::buffer::Buffer;
    use ratatui_core::layout::Rect;
    use vtium_config_widgets::frame::{
        Bar, Count, Facts, FrameLayout, Mode, Options, TabName, TopRow,
    };
    let tabs = [
        ("Fonts", 'n'),
        ("Effects", 'e'),
        ("Looks", 'l'),
        ("Flow", 'o'),
        ("Settings", 's'),
        ("Help", 'h'),
    ]
    .map(|(name, letter)| TabName { name, letter });
    let top = TopRow {
        tabs: &tabs,
        open_tab: 3,
        open_menu: None,
        facts: Facts {
            name: "mine",
            mode: Some(Mode::Live),
            not_saved: Count::opening(not_saved),
            problems: Count::opening(problems),
        },
    };
    let area = Rect::new(0, 0, cols, 25);
    let frame = FrameLayout::new(area, Options::default(), &top, &Bar::default());
    let mut buf = Buffer::empty(area);
    frame.draw(&mut buf, None, false);
    let row: String = (0..cols)
        .map(|x| buf.cell((x, 0)).map_or("", |c| c.symbol()).to_owned())
        .collect();
    row.trim_end().to_owned()
}

/// The facts at the end of a drawn top row: what follows the last tab.
fn facts_of(row: &str) -> &str {
    row.rsplit_once("Help")
        .map_or(row, |(_, facts)| facts)
        .trim()
}

/// The comment at the head of `tests/top-rows`.
const TOP_ROWS_HEAD: &str = "# Each form of vtium-config's top row as its frame draws it, one row a line\n# after whether changes wait, `wait` or `none`, and a tab. The test\n# the_reader_reads_every_form_of_the_top_row_the_frame_draws in tests/reads.rs\n# writes it with VTIUM_CONFIG_BLESS=1, and tier 3's tests\n# (tools/tier3/test_t3.py) read each row with tier 3's runner.\n";

/// The forms of the facts with changes that wait, which the frame draws
/// as it makes room (crates/vtium-config-widgets/src/frame/top.rs, `Changes`).
const FORMS: [&str; 5] = [
    "● and the count with its words",
    "the counts with their words and no ●",
    "● and the number, then the problems with their word",
    "● and the numbers alone",
    "the numbers without the mode",
];

/// The form of `facts`, the end of a drawn top row, among [`FORMS`].
fn form(facts: &str) -> Option<&'static str> {
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    let [dot, words, number, numbers, no_mode] = FORMS;
    if !facts.contains('●') {
        return facts.contains(" not saved, ").then_some(words);
    }
    if facts.contains(" not saved") {
        return Some(dot);
    }
    if !facts.contains("LIVE") {
        return Some(no_mode);
    }
    let (_, last) = facts.rsplit_once(", ")?;
    Some(if digits(last) { numbers } else { number })
}

/// The rows of `tests/top-rows`, which tier 3's tests read: each distinct
/// end of the top row that [`drawn`] gives, after whether changes wait.
const TOP_ROWS: &str = "tests/top-rows";

/// The reader reads every form of the top row that vtium-config's frame
/// draws at 80 columns and wider: ● and the count not saved with the
/// problems after ` · `, the counts with their words and no ●, ● and the
/// number of changes with the problems' word, ● and the numbers alone,
/// and the numbers without the mode where even they do not fit. Each row
/// comes from the frame's own code, and the rows go to `tests/top-rows`
/// for tier 3's runner, whose tests read the same rows.
///
/// References:
/// - crates/vtium-config-widgets/src/frame/top.rs, `layout` and `facts`:
///   the forms of the row, widest first.
/// - The UI spec's every-screen.md, rule 18: at 80 columns the top row
///   keeps each count.
#[test]
fn the_reader_reads_every_form_of_the_top_row_the_frame_draws() {
    let wait = Check::Waiting(true);
    let none = Check::Waiting(false);
    let counts = [
        (0, 0),
        (1, 0),
        (0, 1),
        (3, 1),
        (35, 3),
        (1284, 57),
        (99_999, 9_999),
        (99_999_999, 99_999_999),
        (0, 99_999_999),
    ];
    let mut rows: Vec<(bool, String)> = Vec::new();
    for cols in 80..=130 {
        for (not_saved, problems) in counts {
            let row = drawn(cols, not_saved, problems);
            let screen = format!("{row}\n──────\n");
            let waits = not_saved > 0;
            let (holds, fails) = if waits {
                (&wait, &none)
            } else {
                (&none, &wait)
            };
            assert_eq!(judge_screen(holds, &screen, None), Ok(()), "{row}");
            let e = judge_screen(fails, &screen, None).expect_err(&row);
            assert!(e.starts_with("the top row says that"), "{row}: {e}");
            if !rows.iter().any(|(_, r)| facts_of(r) == facts_of(&row)) {
                rows.push((waits, row));
            }
        }
    }
    let drew: Vec<&str> = rows.iter().filter_map(|(_, r)| form(facts_of(r))).collect();
    for want in FORMS {
        assert!(
            drew.contains(&want),
            "the frame drew no row of the form {want}: {:#?}",
            rows.iter().map(|(_, r)| facts_of(r)).collect::<Vec<_>>()
        );
    }
    let text: String = std::iter::once(TOP_ROWS_HEAD.to_owned())
        .chain(
            rows.iter()
                .map(|(waits, row)| format!("{}\t{row}\n", if *waits { "wait" } else { "none" })),
        )
        .collect();
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(TOP_ROWS);
    if std::env::var_os(vtium_use_cases::baselines::BLESS).is_some() {
        std::fs::write(&path, &text).expect("the top rows");
    }
    let kept = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        kept == text,
        "{TOP_ROWS} differs from the rows the frame draws; with {}=1 the test writes it again",
        vtium_use_cases::baselines::BLESS
    );
}
