//! The plan: what each step becomes, where the machine's files go, where
//! each check and each point to look at belongs, and the files a plan
//! writes.

use vtium_use_cases::{Action, Case, Check, Draft, Kind, Plan, Root};

fn root() -> Root {
    Root {
        etc: "/etc/vtium".to_owned(),
        rest: "/usr/local/share/fonts/vtium-use-cases".to_owned(),
    }
}

/// The plan of a case of `kind` whose lines after its machine, the rest
/// of `Given`, are `body`, which begins on line 21.
fn plan_of(kind: &str, body: &str) -> Result<Plan, String> {
    let title = match kind {
        "check-if" => "Check if it works.",
        "i-want-to" => "I want to work.",
        _ => "How do I work?",
    };
    let text = format!(
        "kind {kind}\ntitle {title}\n\nGiven\nfile etc/vtium.conf\n    version = 1\n    font-name = mono\n    [display-group console]\n    vt = 5\nfile etc/batch.conf\n    ROOT/fonts/mono.bdf\nfont fonts/mono.bdf 10x20\nfrit mono\n    source=bdf:ROOT/fonts/mono.bdf\ndevice keyboard 046d:c31c USB Keyboard\ndraft\n    version = 1\n    font-name = mono\n    # ROOT/etc/vtium.conf, ROOT and ROOTS\n\n{body}"
    );
    let case = Case::parse("looks/work", &text).map_err(|e| format!("the case: {e}"))?;
    Plan::of(&case, &root())
}

fn plan(kind: &str, body: &str) -> Plan {
    plan_of(kind, body).unwrap_or_else(|e| panic!("{e}"))
}

fn macros(lines: &[&str]) -> Vec<Action> {
    lines
        .iter()
        .map(|l| Action::Macro((*l).to_owned()))
        .collect()
}

#[test]
fn each_step_becomes_what_a_person_does() {
    let p = plan(
        "how-do-i",
        "When\n1. Go to the Looks tab.\n2. Choose New look.\n3. Highlight mono.\n4. Set Font set to mono.\n5. Erase the name.\n6. Type big.\n7. Press y for yes.\n8. Press Esc.\n9. Press Space to pick.\n10. Press Ctrl-C.\n11. Wait 5 seconds.\n12. Run `vtium-config activate ROOT/fonts/wide.bdf`.\n13. Restart vtium.\n14. Type say \"hi\".\n15. Choose \"New look\".\n16. Press PgDn.\n17. Press Ctrl-S to save.\n18. Pick HDMI-A-1.\n",
    );
    let actions: Vec<Vec<Action>> = p.steps.iter().map(|s| s.actions.clone()).collect();
    assert_eq!(
        actions,
        [
            macros(&["Click \"Looks\""]),
            macros(&["Choose \"New look\""]),
            macros(&["Click \"mono\""]),
            macros(&["Choose \"mono\" For \"Font set\""]),
            macros(&["Erase"]),
            macros(&["Type \"big\""]),
            offered("y", "Yes", "y"),
            macros(&["Escape"]),
            offered("Space", "Pick", "Space"),
            macros(&["Ctrl+C"]),
            macros(&["Sleep 5s"]),
            vec![Action::Command(
                "vtium-config activate /usr/local/share/fonts/vtium-use-cases/fonts/wide.bdf"
                    .to_owned()
            )],
            vec![Action::Restart],
            macros(&["Type 'say \"hi\"'"]),
            macros(&["Choose \"New look\""]),
            macros(&["PageDown"]),
            offered("Ctrl+S", "Save", "Ctrl+S"),
            macros(&["Click \"HDMI-A-1\"", "Click Mouse \"HDMI-A-1\""]),
        ]
    );
    let numbers: Vec<usize> = p.steps.iter().map(|s| s.number).collect();
    assert_eq!(numbers, (1..=18).collect::<Vec<_>>());
    assert_eq!(p.steps[0].sentence, "Go to the Looks tab.");
    assert_eq!(p.steps[0].line, 22);
}

/// A label check, then the key: the runner reads the screen and presses
/// `key` only when it offers `[shown] label`.
fn offered(shown: &str, label: &str, key: &str) -> Vec<Action> {
    vec![
        Action::Offered {
            key: shown.to_owned(),
            label: label.to_owned(),
        },
        Action::Macro(key.to_owned()),
    ]
}

/// A macro line in a plan acts: the only check it holds is `Expect At`, a
/// synchronization point. A labelled `Press` reaches the runner as a check
/// of its label, which the plan writes as an `offered` record.
#[test]
fn a_plan_holds_no_expect_but_expect_at() {
    use vtium_config_macro::{Expectation, Step};
    let p = plan(
        "how-do-i",
        "When\n1. Press q to quit.\n2. Press y for yes.\n3. Press Ctrl-S to save.\n4. Press s to save, then quit.\n5. Press u.\n",
    );
    for step in &p.steps {
        for action in &step.actions {
            if let Action::Macro(line) = action {
                let m = vtium_config_macro::parse(line)
                    .unwrap_or_else(|e| panic!("{line:?} does not parse: {e}"));
                for s in m.steps() {
                    assert!(
                        !matches!(s, Step::Expect(e) if !matches!(e, Expectation::At(_))),
                        "step {}: {line:?} checks in a macro",
                        step.number
                    );
                }
            }
        }
    }
    let dir = scratch("offered");
    p.write(&dir).expect("the plan's files");
    let tsv = std::fs::read_to_string(dir.join("plan.tsv")).expect("plan.tsv");
    let steps: Vec<&str> = tsv
        .lines()
        .skip_while(|l| !l.starts_with("step\t"))
        .filter(|l| !l.starts_with("step\t"))
        .collect();
    assert_eq!(
        steps,
        [
            "offered\t1\tq\tQuit",
            "macro\t1\tq",
            "offered\t2\ty\tYes",
            "macro\t2\ty",
            "offered\t3\tCtrl+S\tSave",
            "macro\t3\tCtrl+S",
            "offered\t4\ts\tSave, then quit",
            "macro\t4\ts",
            "macro\t5\tu",
        ]
    );
}

#[test]
fn every_macro_line_parses_as_the_macro_it_writes() {
    // the format's own parser reads each line the plan writes back into
    // one step, which writes the same line again, so a label that needs
    // single quotes or backticks reads as the label the case gave
    let p = plan(
        "how-do-i",
        "When\n1. Go to the Looks tab.\n2. Highlight mono.\n3. Type big.\n4. Press y for yes.\n5. Press Esc.\n6. Press Ctrl-C.\n7. Wait 5 seconds.\n8. Press Shift-Tab.\n9. Choose New look.\n10. Set Font set to mono.\n11. Erase the name.\n12. Choose \"Say \"hi\"\".\n13. Set \"it's\" to \"say \"hi\"\".\n",
    );
    let mut lines = Vec::new();
    for step in &p.steps {
        for action in &step.actions {
            if let Action::Macro(line) = action {
                let m = vtium_config_macro::parse(line)
                    .unwrap_or_else(|e| panic!("{line:?} does not parse: {e}"));
                assert_eq!(m.steps().len(), 1, "{line:?}");
                assert_eq!(&m.steps()[0].to_string(), line, "{line:?}");
                lines.push(line.clone());
            }
        }
    }
    assert_eq!(
        lines[lines.len() - 5..],
        [
            "Choose \"New look\"",
            "Choose \"mono\" For \"Font set\"",
            "Erase",
            "Choose 'Say \"hi\"'",
            "Choose 'say \"hi\"' For \"it's\"",
        ]
    );
}

#[test]
fn a_key_or_a_label_the_macro_format_refuses_fails_the_plan() {
    for (body, says) in [
        ("When\n1. Press Hyper.\n", "Hyper"),
        ("When\n1. Press Ctrl-Hyper.\n", "Ctrl-Hyper"),
        ("When\n1. Press Down 3.\n", "is not one key"),
        ("When\n1. Choose New  look.\n", "New  look"),
        ("When\n1. Highlight \" mono\".\n", " mono"),
        ("When\n1. Set \"Font set \" to mono.\n", "Font set "),
        ("When\n1. Press q to \"go  away\".\n", "[q] Go  away"),
    ] {
        let e = plan_of("how-do-i", body).expect_err(body);
        assert!(e.contains("looks/work:22"), "{body}: {e}");
        assert!(e.contains(says), "{body}: {e}");
    }
}

#[test]
fn the_root_names_the_machine_s_folders() {
    let p = plan("how-do-i", "When\n1. Press q.\n");
    let paths: Vec<&str> = p.files.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "/etc/vtium/vtium.conf",
            "/etc/vtium/batch.conf",
            "/etc/vtium/fonts/mono.vtfrit",
            "/usr/local/share/fonts/vtium-use-cases/fonts/mono.bdf",
        ]
    );
    let text = |path: &str| {
        p.files
            .iter()
            .find(|(p, _)| p == path)
            .map(|(_, t)| t.clone())
            .unwrap_or_default()
    };
    assert_eq!(
        text("/etc/vtium/batch.conf"),
        "/usr/local/share/fonts/vtium-use-cases/fonts/mono.bdf\n"
    );
    assert_eq!(
        text("/etc/vtium/fonts/mono.vtfrit"),
        "source=bdf:/usr/local/share/fonts/vtium-use-cases/fonts/mono.bdf\n"
    );
    assert_eq!(
        p.draft,
        Draft::Text(
            "version = 1\nfont-name = mono\n# /etc/vtium/vtium.conf, /usr/local/share/fonts/vtium-use-cases and ROOTS\n"
                .to_owned()
        )
    );
}

#[test]
fn a_font_line_writes_a_bitmap_font_of_its_cell() {
    let p = plan("how-do-i", "When\n1. Press q.\n");
    let (_, bdf) = p
        .files
        .iter()
        .find(|(path, _)| path.ends_with("mono.bdf"))
        .expect("the font");
    // the font helper's own reader reads the font at the case's cell
    let font = vtium_font_helper::bdf::font(bdf.as_bytes()).expect("a BDF font");
    assert_eq!((font.cell.width, font.cell.height), (10, 20));
    let rows = |c: char| &font.glyphs[font.map[&u32::from(c)] as usize].1;
    assert_eq!(font.map.len(), 95);
    assert!(rows(' ').iter().all(|&byte| byte == 0));
    assert_ne!(rows('A'), rows('B'));
    for c in ['A', 'B', 'a', 'M', '~'] {
        assert!(rows(c).iter().any(|&byte| byte != 0), "no ink for {c:?}");
    }
}

#[test]
fn each_check_belongs_to_the_step_it_follows() {
    let p = plan(
        "how-do-i",
        "Then\nat the start\ncheck console font mono\nWhen\n1. Go to the Looks tab.\nThen\ncheck screen shows \"Looks\"\nWhen\n2. Press s to save.\nThen\nat the save\ncheck draft has \"ROOT/fonts/mono.bdf\"\ncheck installed lacks \"big\"\nWhen\n3. Press q.\nThen\ncheck exited 0\n",
    );
    let names = |checks: &[vtium_use_cases::PlanCheck]| -> Vec<(usize, String, String)> {
        checks
            .iter()
            .map(|c| (c.line, c.at.clone(), c.text.clone()))
            .collect()
    };
    assert_eq!(
        names(&p.start),
        [(23, "the start".to_owned(), "console font mono".to_owned())]
    );
    assert_eq!(
        names(&p.steps[0].checks),
        [(
            27,
            "after step 1".to_owned(),
            "screen shows \"Looks\"".to_owned()
        )]
    );
    assert_eq!(
        names(&p.steps[1].checks),
        [
            (
                32,
                "the save".to_owned(),
                "draft has \"/usr/local/share/fonts/vtium-use-cases/fonts/mono.bdf\"".to_owned()
            ),
            (
                33,
                "the save".to_owned(),
                "installed lacks \"big\"".to_owned()
            ),
        ]
    );
    assert_eq!(
        names(&p.steps[2].checks),
        [(37, "after step 3".to_owned(), "exited 0".to_owned())]
    );
    assert!(matches!(
        &p.steps[1].checks[0].check,
        Check::File(vtium_use_cases::FileCheck::Text { text, .. })
            if text == "/usr/local/share/fonts/vtium-use-cases/fonts/mono.bdf"
    ));
}

/// A check written with more spaces between its words goes into the plan
/// in its one form, which both runners read: tier 3's runner matches a
/// check's whole text, where the stand-in runner reads its words.
#[test]
fn a_check_goes_into_the_plan_in_its_one_form() {
    let p = plan(
        "how-do-i",
        "When\n1. Go to the Looks tab.\nThen\ncheck changes  wait to be saved\ncheck the screen matches  its baseline\ncheck field  \"Font set\"  shows \"mono\"\ncheck draft has  \"ROOT/fonts/mono.bdf\"\n",
    );
    let texts: Vec<&str> = p.steps[0].checks.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "changes wait to be saved",
            "the screen matches its baseline",
            "field \"Font set\" shows \"mono\"",
            "draft has \"/usr/local/share/fonts/vtium-use-cases/fonts/mono.bdf\"",
        ]
    );
    let dir = scratch("one-form");
    p.write(&dir).unwrap_or_else(|e| panic!("{e}"));
    let tsv = std::fs::read_to_string(dir.join("plan.tsv")).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        tsv.contains("check\t1\t24\tafter step 1\tchanges wait to be saved\n"),
        "{tsv}"
    );
    assert!(
        tsv.contains("check\t1\t25\tafter step 1\tthe screen matches its baseline\n"),
        "{tsv}"
    );
}

#[test]
fn a_check_if_case_ends_with_nothing_changed() {
    let p = plan(
        "check-if",
        "When\n1. Go to the Looks tab.\nThen\ncheck screen shows \"Looks\"\n",
    );
    assert_eq!(p.kind, Kind::CheckIf);
    let last = p.steps[0].checks.last().expect("a check");
    assert_eq!(last.check, Check::Unchanged);
    assert_eq!(last.line, 0);
    assert_eq!(last.at, "the end, against the start");
    let p = plan("how-do-i", "When\n1. Go to the Looks tab.\n");
    assert!(p.steps[0].checks.is_empty());
}

#[test]
fn a_look_for_line_belongs_to_its_step() {
    let p = plan(
        "how-do-i",
        "When\n1. Go to the Looks tab.\n2. Press u to use the look.\nThen\nlook-for the look at 24 pt on the console\n",
    );
    assert!(p.steps[0].look_for.is_empty());
    assert_eq!(p.steps[1].look_for, ["the look at 24 pt on the console"]);
}

#[test]
fn the_plan_keeps_the_case_s_facts() {
    let p = plan("i-want-to", "When\n1. Press q.\n");
    assert_eq!(p.case, "looks/work");
    assert_eq!(p.kind, Kind::IWantTo);
    assert_eq!(p.title, "I want to work.");
    assert_eq!(p.terminal, (100, 30));
    assert_eq!(p.head, "console");
    assert_eq!(p.waits_for, None);
    assert_eq!(p.devices.len(), 1);
}

/// A folder of this test's own under the test target's temporary folder.
fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("plan")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn a_plan_writes_its_steps_its_machine_and_its_draft() {
    let p = plan(
        "check-if",
        "Then\nat the start\ncheck console font mono\nWhen\n1. Go to the Looks tab.\nThen\nlook-for the list of looks\nWhen\n2. Press y for yes.\nThen\nat the end\ncheck said shows \"done\"\nWhen\n3. Run `vtium-config install`.\n4. Restart vtium.\n",
    );
    let dir = scratch("written");
    p.write(&dir).expect("the plan's files");
    let tsv = std::fs::read_to_string(dir.join("plan.tsv")).expect("plan.tsv");
    let want = [
        "plan\t1",
        "case\tlooks/work",
        "kind\tcheck-if",
        "title\tCheck if it works.",
        "terminal\t100x30",
        "head\tconsole",
        "starts\ttui",
        "file\t/etc/vtium/vtium.conf",
        "file\t/etc/vtium/batch.conf",
        "file\t/etc/vtium/fonts/mono.vtfrit",
        "file\t/usr/local/share/fonts/vtium-use-cases/fonts/mono.bdf",
        "device\tkeyboard 046d:c31c USB Keyboard",
        "draft\tdraft",
        "check\t0\t23\tthe start\tconsole font mono",
        "step\t1\t25\tGo to the Looks tab.",
        "macro\t1\tClick \"Looks\"",
        "look-for\t1\tthe list of looks",
        "step\t2\t29\tPress y for yes.",
        "offered\t2\ty\tYes",
        "macro\t2\ty",
        "check\t2\t32\tthe end\tsaid shows \"done\"",
        "step\t3\t34\tRun `vtium-config install`.",
        "command\t3\tvtium-config install",
        "step\t4\t35\tRestart vtium.",
        "restart\t4",
        "check\t4\t0\tthe end, against the start\tnothing changed",
    ];
    assert_eq!(tsv.lines().collect::<Vec<_>>(), want);
    let conf =
        std::fs::read_to_string(dir.join("machine/etc/vtium/vtium.conf")).expect("vtium.conf");
    assert!(conf.starts_with("version = 1\n"), "{conf}");
    assert!(
        dir.join("machine/usr/local/share/fonts/vtium-use-cases/fonts/mono.bdf")
            .is_file()
    );
    let draft = std::fs::read_to_string(dir.join("draft")).expect("the draft");
    assert!(
        draft.starts_with("version = 1\nfont-name = mono\n"),
        "{draft}"
    );
}

/// A task done at the shell starts there. vtium-config is open before
/// the first step only for a case whose first step is in the TUI, and
/// the plan says which, so every runner starts the case in one place.
#[test]
fn a_case_starts_where_its_first_step_is() {
    for (n, (body, starts)) in [
        (
            "When\n1. Run `vtium-config look add big`.\n2. Go to the Looks tab.\n",
            "shell",
        ),
        (
            "When\n1. Restart vtium.\n2. Go to the Looks tab.\n",
            "shell",
        ),
        (
            "When\n1. Go to the Looks tab.\n2. Press q to quit.\n3. Run `vtium-config install`.\n",
            "tui",
        ),
        ("When\n1. Press Ctrl-S to save.\n", "tui"),
    ]
    .into_iter()
    .enumerate()
    {
        let p = plan("how-do-i", body);
        assert_eq!(p.starts.word(), starts, "{body}");
        let dir = scratch(&format!("starts-{n}"));
        p.write(&dir).expect("the plan's files");
        let tsv = std::fs::read_to_string(dir.join("plan.tsv")).expect("plan.tsv");
        let records: Vec<&str> = tsv.lines().filter(|l| l.starts_with("starts\t")).collect();
        assert_eq!(records, [format!("starts\t{starts}")], "{body}\n{tsv}");
    }
}

/// A program's request for a grid and an edit in another editor each
/// have a record of their own. The edit names the installed vtium.conf by
/// its full path, and its text, with ROOT replaced, goes in `edits/N`,
/// since a record holds no line break.
#[test]
fn a_plan_writes_a_program_s_grid_and_an_edit_in_another_editor() {
    let p = plan(
        "how-do-i",
        "When\n1. Go to the Looks tab.\n2. Edit vtium.conf in another editor.\n    version = 1\n    font-name = ROOT/fonts/mono.bdf\n3. A program asks for a grid of 100x40.\n",
    );
    let actions: Vec<Vec<Action>> = p.steps.iter().map(|s| s.actions.clone()).collect();
    assert_eq!(
        actions[1..],
        [
            vec![Action::Edit {
                path: "/etc/vtium/vtium.conf".to_owned(),
                text: "version = 1\nfont-name = /usr/local/share/fonts/vtium-use-cases/fonts/mono.bdf\n"
                    .to_owned()
            }],
            vec![Action::Grid {
                cols: 100,
                rows: 40
            }],
        ]
    );
    let dir = scratch("grid-and-edit");
    p.write(&dir).expect("the plan's files");
    let tsv = std::fs::read_to_string(dir.join("plan.tsv")).expect("plan.tsv");
    let records: Vec<&str> = tsv
        .lines()
        .filter(|l| l.starts_with("edit\t") || l.starts_with("grid\t"))
        .collect();
    assert_eq!(
        records,
        ["edit\t2\t/etc/vtium/vtium.conf", "grid\t3\t100x40"],
        "{tsv}"
    );
    let text = std::fs::read_to_string(dir.join("edits/2")).expect("the edit's text");
    assert_eq!(
        text,
        "version = 1\nfont-name = /usr/local/share/fonts/vtium-use-cases/fonts/mono.bdf\n"
    );
    // a plan written again leaves no edit of the plan before
    let q = plan("how-do-i", "When\n1. Go to the Looks tab.\n");
    q.write(&dir).expect("the plan's files");
    assert!(!dir.join("edits").exists());
    // a case that starts with either starts at the shell
    for body in [
        "When\n1. A program asks for a grid of 80x24.\n",
        "When\n1. Edit vtium.conf in another editor.\n    version = 1\n",
    ] {
        assert_eq!(plan("how-do-i", body).starts.word(), "shell", "{body}");
    }
}

/// An edit as text checks that the screen offers the key as Edit as
/// text, then hands the runner the text the person's editor saves, then
/// presses the key. Its record names the step, and its text, with ROOT
/// replaced, goes in `edits/N`, as an edit in another editor's does.
#[test]
fn a_plan_writes_an_edit_as_text_before_the_key_that_runs_the_editor() {
    let p = plan(
        "how-do-i",
        "When\n1. Go to the Looks tab.\n2. Press e to edit as text.\n    version = 1\n    font-name = ROOT/fonts/mono.bdf\n",
    );
    let text = "version = 1\nfont-name = /usr/local/share/fonts/vtium-use-cases/fonts/mono.bdf\n";
    assert_eq!(
        p.steps[1].actions,
        [
            Action::Offered {
                key: "e".to_owned(),
                label: "Edit as text".to_owned()
            },
            Action::Editor {
                text: text.to_owned()
            },
            Action::Macro("e".to_owned()),
        ]
    );
    let dir = scratch("edit-as-text");
    p.write(&dir).expect("the plan's files");
    let tsv = std::fs::read_to_string(dir.join("plan.tsv")).expect("plan.tsv");
    assert!(tsv.contains("\neditor\t2\n"), "{tsv}");
    let written = std::fs::read_to_string(dir.join("edits/2")).expect("the editor's text");
    assert_eq!(written, text);
}

#[test]
fn a_plan_whose_draft_starts_from_the_installed_file_writes_no_draft() {
    let text = "kind how-do-i\ntitle How do I go?\nwaits-for the fix of the grid\nGiven\nfile etc/vtium.conf\n    version = 1\nWhen\n1. Press q.\n";
    let case = Case::parse("looks/go", text).expect("the case");
    let p = Plan::of(&case, &root()).expect("the plan");
    let dir = scratch("from-installed");
    p.write(&dir).expect("the plan's files");
    let tsv = std::fs::read_to_string(dir.join("plan.tsv")).expect("plan.tsv");
    assert!(tsv.contains("\nwaits-for\tthe fix of the grid\n"), "{tsv}");
    assert!(tsv.contains("\ndraft\tfrom-installed\n"), "{tsv}");
    assert!(!dir.join("draft").exists());
}

#[test]
fn a_plan_refuses_a_root_that_is_not_a_full_path() {
    let text = "kind how-do-i\ntitle How do I go?\nGiven\nfile etc/vtium.conf\n    version = 1\nWhen\n1. Press q.\n";
    let case = Case::parse("looks/go", text).expect("the case");
    let root = Root {
        etc: "etc/vtium".to_owned(),
        rest: "/srv".to_owned(),
    };
    let e = Plan::of(&case, &root).expect_err("a relative root");
    assert!(e.contains("full path"), "{e}");
}

#[test]
fn a_key_on_the_console_waits_for_the_trial_and_presses_it_there() {
    let p = plan(
        "how-do-i",
        "When\n1. Press Ctrl-S to save.\n2. Press k on the console to keep the new configuration.\nThen\ncheck installed has \"font-name = mono\"\nWhen\n3. Run `vtium-config install`.\n4. Press Esc on the console.\n",
    );
    let actions: Vec<Vec<Action>> = p.steps.iter().map(|s| s.actions.clone()).collect();
    assert_eq!(
        actions,
        [
            offered("Ctrl+S", "Save", "Ctrl+S"),
            vec![Action::Trial, Action::Console("k".to_owned())],
            vec![Action::Command("vtium-config install".to_owned())],
            vec![Action::Trial, Action::Console("Esc".to_owned())],
        ]
    );
    let dir = scratch("console");
    p.write(&dir).expect("the plan's files");
    let tsv = std::fs::read_to_string(dir.join("plan.tsv")).expect("plan.tsv");
    let steps: Vec<&str> = tsv
        .lines()
        .skip_while(|l| !l.starts_with("step\t2\t"))
        .collect();
    assert_eq!(
        steps,
        [
            "step\t2\t23\tPress k on the console to keep the new configuration.",
            "trial\t2",
            "console\t2\tk",
            "check\t2\t25\tafter step 2\tinstalled has \"font-name = mono\"",
            "step\t3\t27\tRun `vtium-config install`.",
            "command\t3\tvtium-config install",
            "step\t4\t28\tPress Esc on the console.",
            "trial\t4",
            "console\t4\tEsc",
        ]
    );
}

#[test]
fn a_key_on_the_console_follows_the_step_it_ends_which_has_no_checks() {
    // the save goes on until the console's key ends its trial, so a check
    // after it would read a moment in the middle of the trial
    let e = plan_of(
        "how-do-i",
        "When\n1. Press Ctrl-S to save.\nThen\ncheck screen shows \"saved\"\nWhen\n2. Press k on the console to keep the new configuration.\n",
    )
    .expect_err("a check in the middle of the trial");
    assert!(e.contains("looks/work:26:"), "{e}");
    assert!(e.contains("the check on line 24"), "{e}");
    assert!(
        e.contains("step 1 goes on until the key on the console"),
        "{e}"
    );
    // a key on the console ends what the step before started
    let e = plan_of(
        "how-do-i",
        "When\n1. Press k on the console to keep the new configuration.\n",
    )
    .expect_err("nothing before it");
    assert!(e.contains("follows a step that saves or installs"), "{e}");
    let e = plan_of(
        "how-do-i",
        "When\n1. Restart vtium.\n2. Press k on the console.\n",
    )
    .expect_err("a restart before it");
    assert!(e.contains("follows a step that saves or installs"), "{e}");
    // and the key is one key
    let e = plan_of(
        "how-do-i",
        "When\n1. Press Ctrl-S.\n2. Press k k on the console.\n",
    )
    .expect_err("two keys");
    assert!(e.contains("not one key"), "{e}");
}

/// A case that runs vtium-config away from the console, as over
/// ssh, says `session away`, and its plan says so to each runner. A
/// case on the console writes no such record. A logout and a login on the
/// console is a step of its own, `login`.
#[test]
fn a_case_away_from_the_console_says_so_in_its_plan() {
    let text = |session: &str| {
        format!(
            "kind how-do-i\ntitle How do I work?\n\nGiven\n{session}file etc/vtium.conf\n    version = 1\n\nWhen\n1. Press q.\n2. Log out of the console and log in again.\n"
        )
    };
    let record = |session: &str| {
        let case = Case::parse("looks/work", &text(session)).expect("the case");
        let p = Plan::of(&case, &root()).expect("the plan");
        let dir = scratch(if p.away {
            "session-away"
        } else {
            "session-console"
        });
        p.write(&dir).expect("the plan's files");
        let tsv = std::fs::read_to_string(dir.join("plan.tsv")).expect("plan.tsv");
        assert!(tsv.lines().any(|l| l == "login\t2"), "{tsv}");
        tsv.lines()
            .filter(|l| l.starts_with("session\t"))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(record("session away\n"), ["session\taway"]);
    assert!(record("session console\n").is_empty());
    assert!(record("").is_empty());
    let refused = Case::parse("looks/work", &text("session tmux\n")).unwrap_err();
    assert!(
        refused.contains("session console, or session away"),
        "{refused}"
    );
}
