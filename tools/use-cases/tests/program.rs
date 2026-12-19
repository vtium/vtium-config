//! The program: `use-cases plan` writes the plans of every case or of the
//! cases it names, and `use-cases judge` judges a step's file checks over
//! a folder of files.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PROGRAM: &str = env!("CARGO_BIN_EXE_use-cases");

fn run(args: &[&str]) -> Output {
    Command::new(PROGRAM)
        .args(args)
        .output()
        .expect("the program runs")
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// A folder of this test's own under the test target's temporary folder.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("program")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the folder");
    dir
}

fn path(p: &Path) -> &str {
    p.to_str().expect("a UTF-8 path")
}

#[test]
fn plan_writes_a_plan_for_every_case() {
    let out_dir = scratch("all");
    let out = run(&["plan", "--out", path(&out_dir)]);
    assert!(out.status.success(), "{}", text(&out));
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cases =
        vtium_use_cases::read_all(&repo.join("crates/vtium-config/tests/acceptance"), &repo)
            .expect("the case files");
    for case in cases {
        let plan = out_dir.join(&case.name).join("plan.tsv");
        assert!(plan.is_file(), "no plan for {}", case.name);
    }
    // a played macro reaches tier 3's guest as the plan's macro lines, so
    // the guest reads no macro file of its own
    let played = std::fs::read_to_string(
        out_dir.join("fonts/check-if-the-built-in-font-can-be-turned-off/plan.tsv"),
    )
    .expect("the plan of the case that plays a macro");
    let lines: Vec<&str> = played
        .lines()
        .filter(|l| l.starts_with("macro\t"))
        .collect();
    assert_eq!(
        lines,
        [
            "macro\t1\tAlt+N",
            "macro\t1\tExpect At fonts",
            "macro\t1\tChoose \"File types\"",
            "macro\t1\tClick \"vtium-builtin\"",
            "macro\t1\tSpace",
            "macro\t1\tExpect At fonts",
        ],
        "{played}"
    );
    let plan = out_dir.join("looks/create-a-new-look/plan.tsv");
    let tsv = std::fs::read_to_string(&plan).expect("a plan");
    assert!(
        tsv.starts_with("plan\t1\ncase\tlooks/create-a-new-look\n"),
        "{tsv}"
    );
    // tier 3's folders by default
    assert!(tsv.contains("\nfile\t/etc/vtium/vtium.conf\n"), "{tsv}");
    assert!(
        out_dir
            .join("looks/create-a-new-look/machine/usr/local/share/fonts/vtium-use-cases/fonts/mono.bdf")
            .is_file()
    );
}

#[test]
fn plan_writes_the_cases_it_names_on_the_root_it_is_given() {
    let out_dir = scratch("named");
    let out = run(&[
        "plan",
        "--out",
        path(&out_dir),
        "--etc",
        "/srv/etc",
        "--root",
        "/srv",
        "looks/create-a-new-look",
        "fonts/check-what-activating-a-font-file-would-do",
    ]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("2 plans"), "{}", text(&out));
    let tsv = std::fs::read_to_string(
        out_dir.join("fonts/check-what-activating-a-font-file-would-do/plan.tsv"),
    )
    .expect("a plan");
    assert!(
        tsv.contains("\ncommand\t1\tvtium-config activate /srv/fonts/wide.bdf --dry-run\n"),
        "{tsv}"
    );
    assert!(
        !out_dir
            .join("looks/make-a-look-on-the-command-line")
            .exists()
    );
    let out = run(&["plan", "--out", path(&out_dir), "looks/no-such-case"]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out));
    assert!(
        text(&out).contains("no case looks/no-such-case"),
        "{}",
        text(&out)
    );
}

/// A folder of the files after a step: a copy of /etc/vtium as `etc/` and
/// the draft as `draft`.
fn files(name: &str, installed: &str, draft: &str) -> PathBuf {
    let dir = scratch(name);
    std::fs::create_dir_all(dir.join("etc")).expect("etc");
    std::fs::write(dir.join("etc/vtium.conf"), installed).expect("vtium.conf");
    std::fs::write(dir.join("draft"), draft).expect("the draft");
    dir
}

const INSTALLED: &str = "version = 1\nfont-name = vtium-builtin\n[display-group console]\nvt = 5\n";

#[test]
fn judge_judges_the_file_checks_after_a_step() {
    let saved = format!("{INSTALLED}[look Monoid-Nerd]\nfont-name = mono\nfont-size = 12\n");
    let dir = files("judge-ok", INSTALLED, &saved);
    let out = run(&[
        "judge",
        "--case",
        "looks/create-a-new-look",
        "--step",
        "6",
        "--files",
        path(&dir),
    ]);
    assert!(out.status.success(), "{}", text(&out));
    let said = text(&out);
    assert!(
        said.contains(
            "ok looks/create-a-new-look:34 at the new look's card: draft look Monoid-Nerd font-name mono"
        ),
        "{said}"
    );
    assert!(
        said.contains(
            "ok looks/create-a-new-look:36 at the new look's card: installed lacks \"Monoid-Nerd\""
        ),
        "{said}"
    );
    // a check of the screen is the runner's to read
    assert!(
        said.contains(
            "runner looks/create-a-new-look:30 at the new look's card: screen shows \"Monoid-Nerd\""
        ),
        "{said}"
    );

    let dir = files("judge-fail", INSTALLED, INSTALLED);
    let out = run(&[
        "judge",
        "--case",
        "looks/create-a-new-look",
        "--step",
        "6",
        "--files",
        path(&dir),
    ]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let said = text(&out);
    assert!(
        said.contains(
            "FAIL looks/create-a-new-look:34 at the new look's card: draft look Monoid-Nerd font-name mono"
        ),
        "{said}"
    );
    assert!(
        said.contains("the look Monoid-Nerd has font-name = none, not mono"),
        "{said}"
    );
}

#[test]
fn judge_places_the_devices_it_is_given() {
    // rules for the guest's devices, which the case names as its own
    let draft = "version = 1\n[display-group display-group-1]\nvt = 7\n[rules]\ndisplay edid:QEM:0x1234:GUEST01 -> display-group-1\ninput id:0627:0001 -> display-group-1\n";
    let dir = files("judge-devices", INSTALLED, draft);
    let step = [
        "judge",
        "--case",
        "heads-and-rules/show-a-terminal-on-a-display",
        "--step",
        "4",
        "--files",
        path(&dir),
    ];
    // the case's own devices are not the guest's, so the rules miss them
    let out = run(&step);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let devices = dir.join("devices");
    std::fs::write(
        &devices,
        "# the guest's devices, under the names the case gives them\ndisplay HDMI-A-1 QEM:0x1234:GUEST01\nkeyboard 0627:0001 USB Keyboard\n",
    )
    .expect("the devices");
    let mut args = step.to_vec();
    args.extend(["--devices", path(&devices)]);
    let out = run(&args);
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("ok heads-and-rules/show-a-terminal-on-a-display:32 at the new route: draft input USB Keyboard reaches display-group-1"),
        "{}",
        text(&out)
    );
}

#[test]
fn judge_needs_the_start_for_nothing_changed() {
    let dir = files("judge-start", INSTALLED, INSTALLED);
    let case = "looks/check-which-terminal-uses-a-look";
    let out = run(&[
        "judge",
        "--case",
        case,
        "--step",
        "3",
        "--files",
        path(&dir),
    ]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out));
    assert!(text(&out).contains("--start"), "{}", text(&out));
    let start = files("judge-start-before", INSTALLED, INSTALLED);
    let out = run(&[
        "judge",
        "--case",
        case,
        "--step",
        "3",
        "--files",
        path(&dir),
        "--start",
        path(&start),
    ]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("ok looks/check-which-terminal-uses-a-look at the end, against the start: nothing changed"), "{}", text(&out));
    let moved = files("judge-start-moved", INSTALLED, "version = 1\n");
    let out = run(&[
        "judge",
        "--case",
        case,
        "--step",
        "3",
        "--files",
        path(&moved),
        "--start",
        path(&start),
    ]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains("the draft is now"), "{}", text(&out));
}

#[test]
fn a_wrong_call_says_how_to_call() {
    for args in [
        &[][..],
        &["fly"][..],
        &["plan", "--out"][..],
        &["judge", "--case", "looks/create-a-new-look"][..],
        &[
            "judge",
            "--case",
            "looks/create-a-new-look",
            "--step",
            "x",
            "--files",
            "/nonexistent-use-cases",
        ][..],
        &[
            "judge",
            "--case",
            "looks/create-a-new-look",
            "--step",
            "99",
            "--files",
            "/nonexistent-use-cases",
        ][..],
    ] {
        let out = run(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", text(&out));
        assert!(!text(&out).is_empty(), "{args:?}");
    }
}

/// The guest's devices, as tier 3's guest reports them.
const GUEST: &str = "# the guest's devices\ndisplay Virtual-1 RHT:0x1234:\ndisplay Virtual-2 RHT:0x1234:\nkeyboard 0001:0001 AT Translated Set 2 keyboard\n";

#[test]
fn plan_and_judge_name_the_guest_s_devices_once_given_them() {
    let dir = scratch("guest");
    let guest = dir.join("guest");
    std::fs::write(&guest, GUEST).expect("the guest's devices");
    let case = "heads-and-rules/show-a-terminal-on-a-display";
    let out = run(&[
        "plan",
        "--out",
        path(&dir.join("plans")),
        "--guest",
        path(&guest),
        case,
    ]);
    assert!(out.status.success(), "{}", text(&out));
    let tsv =
        std::fs::read_to_string(dir.join("plans").join(case).join("plan.tsv")).expect("a plan");
    assert!(
        tsv.contains("\ndevice\tdisplay Virtual-1 RHT:0x1234:\ndevice\tdisplay Virtual-2 RHT:0x1234:\ndevice\tkeyboard 0001:0001 AT Translated Set 2 keyboard\n"),
        "{tsv}"
    );
    assert!(tsv.contains("\nmacro\t2\tClick \"Virtual-1\"\n"), "{tsv}");
    assert!(
        tsv.contains("\tdraft input AT Translated Set 2 keyboard reaches display-group-1\n"),
        "{tsv}"
    );

    // the draft vtium-config wrote on the guest, its rules naming the
    // guest's display and keyboard
    let draft = "version = 1\n[display-group display-group-1]\nvt = 7\n[rules]\ndisplay edid:RHT:0x1234: -> display-group-1\ninput id:0001:0001 -> display-group-1\n";
    let files = files("guest-files", INSTALLED, draft);
    let out = run(&[
        "judge",
        "--case",
        case,
        "--step",
        "4",
        "--files",
        path(&files),
        "--guest",
        path(&guest),
    ]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains(&format!(
            "ok {case}:32 at the new route: draft input AT Translated Set 2 keyboard reaches display-group-1"
        )),
        "{}",
        text(&out)
    );
    // a guest that lacks a device the case names cannot run the case,
    // which exits 3, apart from a call that fails
    std::fs::write(
        &guest,
        "display Virtual-1 RHT:0x1234:\ndisplay Virtual-2 RHT:0x1234:\n",
    )
    .expect("the guest's devices");
    let out = run(&[
        "plan",
        "--out",
        path(&dir.join("plans")),
        "--guest",
        path(&guest),
        case,
    ]);
    assert_eq!(out.status.code(), Some(3), "{}", text(&out));
    assert!(
        text(&out).contains("keyboard 046d:c31c USB Keyboard"),
        "{}",
        text(&out)
    );
}
