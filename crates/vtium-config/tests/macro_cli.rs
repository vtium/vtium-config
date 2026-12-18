//! The real binary plays a macro with no terminal: `vtium-config tui
//! --macro FILE` under `setsid`, which starts it in a session of its own
//! with no controlling terminal, as under ssh with no terminal on the far
//! side. The macro then plays headless, on a scratch copy, and prints
//! each step's line and its result. Each test checks the binary's output,
//! the step files that debug mode leaves, and its exit status. No test
//! runs a live run: each one that names `--live` is refused before the
//! first step.
//!
//! References:
//! - ADR-1208 D8: one test plays a macro headless through the binary and
//!   checks its output and exit status.
//! - ADR-1208 D4: headless play with no terminal, and the exit statuses
//!   0, 1 and 2.
//! - ADR-1208 D5: `--live` and `Set Live` both, and the lock read from the
//!   installed vtium.conf whatever `--configdir` names.
//! - ADR-1518 D1: a macro acts, and a test reads what the screen shows
//!   from the step files.

#[path = "common/home.rs"]
mod home;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// The fonts the fixture's machine holds in its `/usr/share/fonts`, from
/// the tests' fixtures: the Fonts tab finds these two and no other.
const MACHINE_FONTS: [&str; 2] = ["DejaVuSansMono-ascii.ttf", "NotoNaskhArabic-beh-fatha.ttf"];

/// A folder of the test's own, with a vtium.conf and an empty font set
/// directory, and the devices of none. The machine the binary reads is
/// the fixture's too: its system configuration directory `etc`, empty,
/// in place of `/etc/vtium`; its folders under `machine`, where
/// `usr/share/fonts` holds [`MACHINE_FONTS`], in place of this machine's
/// `/usr/share/fonts`, kbd's folders and the others; and its person's
/// home, cache and data under `home`. So the screen a macro checks is the
/// same on every machine that runs the test.
fn fixture(test: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("macro-cli-{test}"));
    let _ = std::fs::remove_dir_all(&root);
    for dir in [
        "conf/fonts",
        "state",
        "config",
        "etc",
        "home",
        "machine/usr/share/fonts",
    ] {
        std::fs::create_dir_all(root.join(dir)).expect("the fixture");
    }
    std::fs::write(root.join("conf/vtium.conf"), "font-name=unifont\n").expect("vtium.conf");
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    for font in MACHINE_FONTS {
        std::fs::copy(
            fixtures.join(font),
            root.join("machine/usr/share/fonts").join(font),
        )
        .expect("a font of the fixture's machine");
    }
    root
}

/// The binary with no controlling terminal, on the fixture at `root`,
/// with `args` after `tui`.
fn binary(root: &Path, args: &[&str]) -> Command {
    let mut c = home::command("setsid");
    c.arg("-w")
        .arg(env!("CARGO_BIN_EXE_vtium-config"))
        .arg("--configdir")
        .arg(root.join("conf"))
        .arg("--frits")
        .arg(root.join("conf/fonts"))
        .arg("--sys")
        .arg(root.join("sys"))
        .arg("--udev-data")
        .arg(root.join("udev/data"))
        .arg("tui")
        .args(args)
        .env("HOME", root.join("home"))
        .env("XDG_STATE_HOME", root.join("state"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("XDG_CACHE_HOME", root.join("home/.cache"))
        .env("XDG_DATA_HOME", root.join("home/.local/share"))
        .env(
            vtium_config_core::places::SYSTEM_CONFIGDIR,
            root.join("etc"),
        )
        .env(vtium_config_core::places::SYSTEM_ROOT, root.join("machine"))
        .env("TMPDIR", root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    c
}

/// Runs the macro `text` from a file through the binary, with `extra`
/// options after `--macro FILE`.
fn play(test: &str, text: &str, extra: &[&str]) -> Output {
    play_at(&fixture(test), test, text, extra)
}

/// Runs the macro `text` from the file `test.vtmacro` through the binary
/// on the fixture at `root`, with `extra` options after `--macro FILE`.
fn play_at(root: &Path, test: &str, text: &str, extra: &[&str]) -> Output {
    let file = root.join(format!("{test}.vtmacro"));
    std::fs::write(&file, text).expect("the macro");
    let file = file.to_string_lossy().into_owned();
    let mut args = vec!["--macro", file.as_str()];
    args.extend_from_slice(extra);
    binary(root, &args)
        .stdin(Stdio::null())
        .output()
        .expect("setsid runs")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// What a test says when the binary did not do as it expects.
fn said(out: &Output) -> String {
    format!(
        "status {:?}\nstdout:\n{}\nstderr:\n{}",
        out.status.code(),
        text(&out.stdout),
        text(&out.stderr)
    )
}

/// A macro that passes prints each step's line and exits 0, and leaves no
/// scratch folder behind. The Fonts tab finds the fixture machine's two
/// fonts and no other, beside vtium's built-in font, which is always
/// active, as the step file of its `Expect At` shows.
#[test]
fn a_macro_plays_headless_and_every_step_passes() {
    let root = fixture("passes");
    let dir = root.join("debug");
    let dir_arg = dir.to_string_lossy().into_owned();
    let out = play_at(
        &root,
        "passes",
        "# the Fonts tab, all fonts by file type\nAlt+N\nExpect At fonts\nChoose 'File types' For \"Show\"\nExpect At fonts\n",
        &["--macro-debug", &dir_arg],
    );
    let stdout = text(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(
        stdout.lines().collect::<Vec<_>>(),
        [
            "passes.vtmacro:2: Alt+N: ok",
            "passes.vtmacro:3: Expect At fonts: ok",
            "passes.vtmacro:4: Choose \"File types\" For \"Show\": ok",
            "passes.vtmacro:5: Expect At fonts: ok",
        ],
        "{}",
        said(&out)
    );
    let screen = step_words(&dir, 5);
    // the filter line counts the two font files once, and the facts beside
    // it say that the font helper still reads them
    for shown in [
        "File types ▾ 2 files · 0 active",
        "│ vtium-config is still reading 2",
    ] {
        assert!(screen.contains(shown), "{shown:?} in {screen}");
    }
    // the scratch copy, made under TMPDIR, goes with the run
    let mut left: Vec<String> = std::fs::read_dir(&root)
        .expect("the fixture")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    left.sort();
    assert_eq!(
        left,
        [
            "conf",
            "config",
            "debug",
            "etc",
            "home",
            "machine",
            "passes.vtmacro",
            "state"
        ]
    );
}

/// The screen of the step on `line` in the debug folder `dir`, read as
/// words with one space between each, as the player reads a screen.
fn step_words(dir: &Path, line: usize) -> String {
    let path = dir.join(format!("step-{line:04}.txt"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The TUI opens on Flow, as `vtium config tui` does.
#[test]
fn a_macro_starts_where_the_tui_opens_on_flow() {
    let out = play("flow", "Expect At flow\n", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
}

/// A step that fails prints the failure report, with the keys from the
/// start, and exits 1.
#[test]
fn a_failing_step_prints_its_report_and_exits_1() {
    let out = play("fails", "Alt+N\nExpect At looks\n", &[]);
    let stdout = text(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    let words = |node| vtium_config_tui::player::words::place(node);
    let report = vtium_config_tui::player::words::expected_at(
        "fails.vtmacro",
        2,
        &words("looks"),
        &words("fonts"),
    );
    assert!(stdout.contains(&report), "{}", said(&out));
    assert!(
        stdout.contains(&vtium_config_macro::words::keys_from_start("Alt+N")),
        "{}",
        said(&out)
    );
}

/// A macro that does not parse exits 2 before anything plays, naming the
/// file and the line.
#[test]
fn a_macro_that_does_not_parse_exits_2() {
    let out = play("typo", "Alt+N\nClik \"Save\"\n", &[]);
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    assert!(
        text(&out.stderr).contains("typo.vtmacro:2: "),
        "{}",
        said(&out)
    );
    assert_eq!(text(&out.stdout), "", "{}", said(&out));
}

/// Wrong options exit 2: `--live` or `--macro-debug` without `--macro`,
/// and an option `tui` does not take.
#[test]
fn wrong_options_exit_2() {
    let root = fixture("options");
    for args in [
        &["--live"][..],
        &["--macro-debug", "d"],
        &["--macro"],
        &["--fast"],
    ] {
        let out = binary(&root, args)
            .stdin(Stdio::null())
            .output()
            .expect("setsid runs");
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", said(&out));
        assert!(
            text(&out.stderr).contains(&vtium_config_core::help::words::try_card(
                "vtium-config tui"
            )),
            "{args:?}: {}",
            said(&out)
        );
    }
}

/// `--live` without `Set Live`, and `Set Live` without `--live`, are each
/// refused before the first step, with the line that names what is
/// missing, and exit 1.
#[test]
fn a_live_run_needs_live_and_set_live_both() {
    let out = play("flag-only", "Alt+N\n", &["--live"]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(
        text(&out.stderr).contains(
            "--live asks for a live run, but flag-only.vtmacro does not start with Set Live."
        ),
        "{}",
        said(&out)
    );
    let out = play("set-only", "Set Live\nAlt+N\n", &[]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(
        text(&out.stderr)
            .contains("set-only.vtmacro asks for a live run with Set Live, but --live is missing."),
        "{}",
        said(&out)
    );
    assert!(!text(&out.stdout).contains(": ok"), "{}", said(&out));
}

/// The lock is read from the installed vtium.conf, never from the folder
/// `--configdir` names: a vtium.conf there that turns live runs off is
/// not what refuses this run, which is refused for its missing Set Live.
#[test]
fn configdir_s_vtium_conf_is_not_the_lock() {
    let root = fixture("configdir");
    std::fs::write(
        root.join("conf/vtium.conf"),
        "font-name=unifont\nno-allow-macro-live\n",
    )
    .expect("vtium.conf");
    let file = root.join("lock.vtmacro");
    std::fs::write(&file, "Alt+N\n").expect("the macro");
    let file = file.to_string_lossy().into_owned();
    let out = binary(&root, &["--macro", &file, "--live"])
        .stdin(Stdio::null())
        .output()
        .expect("setsid runs");
    let stderr = text(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(
        !stderr.contains(&root.join("conf").to_string_lossy().into_owned()),
        "the lock came from --configdir: {}",
        said(&out)
    );
}

/// A test build reads the lock from the vtium.conf of the test's own
/// machine, the fixture's `etc` in place of `/etc/vtium`, and never from
/// this machine's: the fixture's turns live runs off, and the run is
/// refused with the line that names that file.
#[test]
fn the_lock_is_read_from_the_test_s_machine() {
    use std::os::unix::fs::PermissionsExt;
    let root = fixture("lock");
    let etc = root.join("etc");
    let conf = etc.join("vtium.conf");
    std::fs::write(&conf, "no-allow-macro-live\n").expect("vtium.conf");
    // the test's user owns both, and nobody else may write them
    std::fs::set_permissions(&etc, std::fs::Permissions::from_mode(0o755)).expect("its mode");
    std::fs::set_permissions(&conf, std::fs::Permissions::from_mode(0o644)).expect("its mode");
    let out = play_at(&root, "lock", "Set Live\nAlt+N\n", &["--live"]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    let off = vtium_config::words::live_runs_off(vtium_config::macros::LOCK_KEY, &conf);
    assert!(text(&out.stderr).contains(&off), "{}", said(&out));
    assert!(!text(&out.stdout).contains(": ok"), "{}", said(&out));
}

/// `--macro -` plays the steps that arrive on standard input.
#[test]
fn a_macro_from_standard_input_plays_headless() {
    let root = fixture("stdin");
    let mut child = binary(&root, &["--macro", "-"])
        .stdin(Stdio::piped())
        .spawn()
        .expect("setsid runs");
    child
        .stdin
        .take()
        .expect("standard input")
        .write_all(b"Alt+N\nExpect At fonts\n")
        .expect("the steps");
    let out = child.wait_with_output().expect("the run");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(
        text(&out.stdout).lines().collect::<Vec<_>>(),
        ["-:1: Alt+N: ok", "-:2: Expect At fonts: ok"],
        "{}",
        said(&out)
    );
}

/// `--macro-debug DIR` writes each step's screen into DIR, and refuses a
/// DIR that exists already.
#[test]
fn debug_mode_writes_each_step_and_refuses_a_folder_that_exists() {
    let root = fixture("debug");
    let dir = root.join("debug");
    let file = root.join("d.vtmacro");
    std::fs::write(&file, "Alt+N\nScreenshot fonts\n").expect("the macro");
    let file = file.to_string_lossy().into_owned();
    let dir_arg = dir.to_string_lossy().into_owned();
    let run = || {
        binary(&root, &["--macro", &file, "--macro-debug", &dir_arg])
            .stdin(Stdio::null())
            .output()
            .expect("setsid runs")
    };
    let out = run();
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(dir.join("step-0001.txt").is_file(), "{}", said(&out));
    assert!(dir.join("fonts.txt").is_file(), "{}", said(&out));
    let out = run();
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
}

/// The lines of the fields file of the step on `line` in the debug folder
/// `dir`, each a label, a tab and a value.
fn fields_file(dir: &Path, line: usize) -> Vec<(String, String)> {
    let path = dir.join(format!("step-{line:04}.fields"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines()
        .map(|l| {
            let (label, value) = l.split_once('\t').expect("a label, a tab and a value");
            (label.to_owned(), value.to_owned())
        })
        .collect()
}

/// Debug mode writes the screen the TUI opened on as step 0, before the
/// macro's first line, and beside each step's screen a fields file, which
/// gives a field the value the step's screen shows on the field's line.
///
/// References:
/// - ADR-1518 D3: the screen of step 0, `step-0000.txt`.
/// - ADR-1518 D4: the fields file beside each step file.
#[test]
fn debug_mode_writes_the_first_screen_and_each_step_s_fields() {
    let root = fixture("fields");
    let dir = root.join("debug");
    let dir_arg = dir.to_string_lossy().into_owned();
    let out = play_at(
        &root,
        "fields",
        "Alt+L\nExpect At looks\nEnter\n",
        &["--macro-debug", &dir_arg],
    );
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let mut files: Vec<String> = std::fs::read_dir(&dir)
        .expect("the folder")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    files.sort();
    assert_eq!(
        files,
        [
            "step-0000.fields",
            "step-0000.txt",
            "step-0001.fields",
            "step-0001.txt",
            "step-0002.fields",
            "step-0002.txt",
            "step-0003.fields",
            "step-0003.txt",
        ]
    );
    // step 0 is the screen the TUI opened on, before Alt+L changed it
    let screen = |n: usize| {
        std::fs::read_to_string(dir.join(format!("step-{n:04}.txt"))).expect("a step's screen")
    };
    assert_eq!(screen(0).lines().count(), 30);
    assert_ne!(screen(0), screen(1));
    // the look's card: the fields file gives Size the value its line
    // shows on the step's screen
    let label = vtium_config_tab_looks::words::LINE_SIZE;
    let fields = fields_file(&dir, 3);
    let size = fields
        .iter()
        .find(|(l, _)| l == label)
        .map(|(_, v)| v.as_str());
    assert_eq!(size, Some("same as every look: automatic"), "{fields:?}");
    let shown = screen(3)
        .lines()
        .find_map(|l| l.trim_start().strip_prefix(label))
        .map(str::trim)
        .map(str::to_owned);
    assert_eq!(size.map(str::to_owned), shown, "{}", screen(3));
}
