//! The cases vtium-config has: every one reads in three parts and has a
//! plan, and the folder of cases reads as a whole, with its `see` lines
//! checked, and its screen baselines each named by a case's check.

use std::path::{Path, PathBuf};

use vtium_use_cases::baselines::{self, Store};
use vtium_use_cases::{Action, Check, Kind, Plan, Root, read_all};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn cases_dir() -> PathBuf {
    repo().join("crates/vtium-config/tests/acceptance")
}

fn root() -> Root {
    Root {
        etc: "/etc/vtium".to_owned(),
        rest: "/usr/local/share/fonts/vtium-use-cases".to_owned(),
    }
}

#[test]
fn every_case_reads_and_has_a_plan() {
    let cases = read_all(&cases_dir(), &repo()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(cases.len(), 69, "the cases are 69 files today");
    let folders: std::collections::BTreeSet<&str> = cases
        .iter()
        .filter_map(|c| c.name.split('/').next())
        .collect();
    assert_eq!(
        folders.into_iter().collect::<Vec<_>>(),
        [
            "effects",
            "fonts",
            "heads-and-rules",
            "install-and-restore",
            "looks"
        ]
    );
    for kind in [Kind::HowDoI, Kind::IWantTo, Kind::CheckIf] {
        assert!(cases.iter().any(|c| c.kind == kind), "no case of {kind:?}");
    }
    let mut names: Vec<&str> = cases.iter().map(|c| c.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        cases.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
        "the cases come sorted by name"
    );
    for case in &cases {
        let plan = Plan::of(case, &root()).unwrap_or_else(|e| panic!("{e}"));
        assert!(!plan.steps.is_empty(), "{}", case.name);
        for (path, _) in &plan.files {
            assert!(
                path.starts_with("/etc/vtium/")
                    || path.starts_with("/usr/local/share/fonts/vtium-use-cases/"),
                "{}: {path}",
                case.name
            );
        }
    }
}

/// Every screen baseline in the store is named by a case's check `the
/// screen matches its baseline` after its step, and every row of the
/// store's unapproved list names a baseline. A check whose baseline is
/// missing fails in the stand-in runner, not here.
#[test]
fn every_screen_baseline_belongs_to_a_case_s_check() {
    let cases = read_all(&cases_dir(), &repo()).unwrap_or_else(|e| panic!("{e}"));
    let mut named = std::collections::BTreeSet::new();
    for case in &cases {
        let plan = Plan::of(case, &root()).unwrap_or_else(|e| panic!("{e}"));
        for step in &plan.steps {
            if step.checks.iter().any(|c| c.check == Check::Baseline) {
                named.insert(baselines::name(&case.name, step.number));
            }
        }
    }
    assert!(named.len() >= 3, "the cases check {} screens", named.len());
    let strays = Store::of(&cases_dir())
        .strays(&named)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(strays.is_empty(), "{}", strays.join("\n"));
}

#[test]
fn a_case_s_plan_is_the_steps_a_person_takes() {
    let cases = read_all(&cases_dir(), &repo()).unwrap_or_else(|e| panic!("{e}"));
    let case = cases
        .iter()
        .find(|c| c.name == "looks/use-a-bigger-font-on-the-console")
        .expect("the README's example");
    let plan = Plan::of(case, &root()).unwrap_or_else(|e| panic!("{e}"));
    let lines: Vec<String> = plan
        .steps
        .iter()
        .flat_map(|s| s.actions.iter())
        .map(|a| match a {
            Action::Offered { key, label } => format!("offered [{key}] {label}"),
            Action::Macro(m) => m.clone(),
            Action::Command(c) => format!("$ {c}"),
            Action::Restart => "restart".to_owned(),
            Action::Login => "login".to_owned(),
            Action::Grid { cols, rows } => format!("grid {cols}x{rows}"),
            Action::Edit { path, .. } => format!("edit {path}"),
            Action::Editor { .. } => "editor".to_owned(),
            Action::Trial => "trial".to_owned(),
            Action::Console(k) => format!("console {k}"),
        })
        .collect();
    assert_eq!(
        lines,
        [
            "Click \"Looks\"",
            "Choose \"New look\"",
            "Type \"big\"",
            "Enter",
            "Choose \"mono\" For \"Text font\"",
            "Choose \"24 pt\" For \"Size\"",
            "u",
            "trial",
            "console k",
            "offered [Ctrl+S] Save",
            "Ctrl+S",
            "offered [Ctrl+S] Save",
            "Ctrl+S",
        ]
    );
    let after = |n: usize| -> Vec<&str> {
        plan.steps[n - 1]
            .checks
            .iter()
            .map(|c| c.text.as_str())
            .collect()
    };
    assert_eq!(
        after(8),
        [
            "console draws mono",
            "console cell 16x32",
            "draft head console look big"
        ]
    );
    assert_eq!(
        after(10),
        [
            "installed head console look big",
            "installed head console font-name mono",
            "installed head console font-size 24",
            "console draws mono",
            "console cell 16x32"
        ]
    );
}

/// Every case reads in three parts, each under its heading: Given, then
/// When and Then. A Then may follow Given, as the case that checks the
/// console before its first step does, and the plan holds those checks at
/// the start.
#[test]
fn every_case_reads_in_three_parts() {
    let mut files = Vec::new();
    for folder in std::fs::read_dir(cases_dir()).expect("the cases' folder") {
        let folder = folder.expect("a folder").path();
        // the screens' baselines lie beside the folders of the cases
        if folder.ends_with(baselines::BASELINES) {
            continue;
        }
        for file in std::fs::read_dir(&folder).expect("a folder of cases") {
            files.push(file.expect("a case").path());
        }
    }
    assert_eq!(files.len(), 69, "the cases are 69 files today");
    for path in &files {
        let text = std::fs::read_to_string(path).expect("the case");
        let headings: Vec<&str> = text
            .lines()
            .filter(|l| matches!(*l, "Given" | "When" | "Then"))
            .collect();
        assert_eq!(headings.first(), Some(&"Given"), "{}", path.display());
        assert!(headings.contains(&"When"), "{}", path.display());
    }
    let cases = read_all(&cases_dir(), &repo()).unwrap_or_else(|e| panic!("{e}"));
    let first = cases
        .iter()
        .find(|c| c.name == "fonts/use-a-font-file-that-is-not-active")
        .expect("the case with checks before its first step");
    let plan = Plan::of(first, &root()).unwrap_or_else(|e| panic!("{e}"));
    let start: Vec<(&str, &str)> = plan
        .start
        .iter()
        .map(|c| (c.at.as_str(), c.text.as_str()))
        .collect();
    assert_eq!(
        start,
        [
            ("the start", "console font wide"),
            ("the start", "console fell-back yes"),
            ("the start", "console cell 8x16"),
        ]
    );
}

/// A repository of its own for one test, under the test target's
/// temporary folder, with `files` written under it.
fn repo_with(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("cases")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("the folder");
        std::fs::write(path, text).expect("the file");
    }
    dir
}

const GO: &str = "kind how-do-i\ntitle How do I go?\nGiven\nWhen\n1. Press q.\n";

#[test]
fn a_see_line_names_a_case_or_a_page_that_exists() {
    let see = |target: &str| {
        format!("kind how-do-i\ntitle How do I go?\nsee {target}\nGiven\nWhen\n1. Press q.\n")
    };
    let dir = repo_with(
        "see",
        &[
            ("cases/a/one.case", &see("b/two")),
            ("cases/b/two.case", &see("docs/page.md")),
            ("docs/page.md", "# A page\n"),
        ],
    );
    let cases = read_all(&dir.join("cases"), &dir).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        cases.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
        ["a/one", "b/two"]
    );
    for (target, says) in [
        ("b/three", "see b/three: no such case or page"),
        ("docs/gone.md", "see docs/gone.md: no such case or page"),
        (
            "../../etc/passwd.md",
            "see ../../etc/passwd.md: no such case or page",
        ),
    ] {
        let dir = repo_with("see-missing", &[("cases/a/one.case", &see(target))]);
        let e = read_all(&dir.join("cases"), &dir).expect_err(target);
        assert!(e.contains("a/one:3: "), "{e}");
        assert!(e.contains(says), "{e}");
    }
}

#[test]
fn a_case_lives_in_the_folder_of_its_type_of_task() {
    let dir = repo_with("loose", &[("cases/loose.case", GO)]);
    let e = read_all(&dir.join("cases"), &dir).expect_err("a loose case");
    assert!(e.contains("loose.case is not in a folder"), "{e}");
    let dir = repo_with(
        "other",
        &[("cases/a/one.case", GO), ("cases/a/notes.txt", "x")],
    );
    let cases = read_all(&dir.join("cases"), &dir).expect("a folder with another file");
    assert_eq!(cases.len(), 1);
    let dir = repo_with("broken", &[("cases/a/one.case", "kind how-do-i\n")]);
    let e = read_all(&dir.join("cases"), &dir).expect_err("a broken case");
    assert!(e.starts_with("a/one:"), "{e}");
    let dir = repo_with("empty", &[("README.md", "")]);
    let e = read_all(&dir.join("cases"), &dir).expect_err("no folder");
    assert!(e.contains("cases"), "{e}");
}
