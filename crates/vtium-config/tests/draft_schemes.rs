//! A draft's color scheme changes: the folder beside the draft that keeps
//! the schemes it adds, replaces and removes, and the install that writes
//! them into the palette folder. The binary runs against a fixture whose
//! configuration directory stands in for `/etc/vtium`, so the install runs
//! `apply` as the user and writes the fixture's `etc/palettes`. The
//! stand-in `vtium` passes every vtium.conf. The tests put each change in
//! the folder as the TUI's document keeps it there.
//!
//! References:
//! - ADR-1205 D10, "Where palette files live": the administrator's palette folder, the name rule and the strict reader.
//! - ADR-1403 D8, "A draft's font set changes": the folder beside the draft and what install does with it, which the scheme folder copies.

#[path = "common/home.rs"]
mod home;
use vtium_config_core::schemes::words as sw;
use vtium_testscript as script;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use vtium_config::apply::{Targets, write_draft};
use vtium_config::draft::{FileEdit, Plan};

const BIN: &str = env!("CARGO_BIN_EXE_vtium-config");

/// The stand-in console: `check-config` passes every file.
const CHECKER: &str = "#!/bin/sh\n[ \"$1\" = check-config ] || exit 9\nexit 0\n";

const INSTALLED: &str = "font-size=12\nversion = 1\n[display-group desk]\n[rules]\ndisplay * -> desk\ninput class:keyboard -> roaming\n[look evening]\npalette = dusk\n";

/// The installed scheme dusk, which the look evening names.
const DUSK: &str = "background = #101010\nforeground = #e0e0e0\n";

/// An installed scheme nothing names.
const OLD: &str = "background = #000000\n";

/// A scheme of the person's own that vtium reads.
const MINE: &str = "palette = 0=#000000\npalette = 1=#aa0000\nbackground = #202020\n";

/// A scheme whose second line vtium cannot read: a color past 255.
const BROKEN: &str = "background = #202020\npalette = 300=#ffffff\n";

struct Fixture {
    root: PathBuf,
}

struct Ran {
    status: i32,
    out: String,
    err: String,
}

/// The fixture `name`: vtium.conf installed, and with `palettes` the
/// palette folder holding dusk and old; without it, no palette folder.
fn fixture(name: &str, palettes: bool) -> Fixture {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("draft-schemes")
        .join(name);
    if root.exists() {
        let _ = std::fs::set_permissions(
            root.join("etc/palettes"),
            std::fs::Permissions::from_mode(0o755),
        );
        std::fs::remove_dir_all(&root).expect("a fresh fixture");
    }
    for dir in ["etc/fonts", "home", "sys", "udev/data", "run", "bundles"] {
        std::fs::create_dir_all(root.join(dir)).expect("the fixture");
    }
    std::fs::set_permissions(root.join("run"), std::fs::Permissions::from_mode(0o700))
        .expect("the runtime folder's mode");
    std::fs::write(root.join("etc/vtium.conf"), INSTALLED).expect("vtium.conf");
    if palettes {
        std::fs::create_dir(root.join("etc/palettes")).expect("the palette folder");
        std::fs::write(root.join("etc/palettes/dusk.palette"), DUSK).expect("a scheme");
        std::fs::write(root.join("etc/palettes/old.palette"), OLD).expect("a scheme");
    }
    script::executable(&root.join("vtium"), CHECKER);
    Fixture { root }
}

impl Fixture {
    fn path(&self, p: &str) -> PathBuf {
        self.root.join(p)
    }

    fn targets(&self) -> Targets {
        Targets {
            configdir: self.path("etc"),
            frits: Ok(self.path("etc/fonts")),
            vtium: self.path("vtium").into(),
        }
    }

    fn run(&self, args: &[&str]) -> Ran {
        self.run_in(&self.targets(), args)
    }

    /// Runs the binary with `args`, installing to `targets`.
    fn run_in(&self, targets: &Targets, args: &[&str]) -> Ran {
        let mut c: Command = home::command(BIN);
        c.args(targets.options())
            .arg("--sys")
            .arg(self.path("sys"))
            .arg("--udev-data")
            .arg(self.path("udev/data"))
            .args(args)
            .env("HOME", self.path("home"))
            .env("XDG_CONFIG_HOME", self.path("home/config"))
            .env("XDG_STATE_HOME", self.path("home/state"))
            .env("XDG_RUNTIME_DIR", self.path("run"))
            .stdin(Stdio::null());
        let o = c.output().expect("the binary runs");
        let root = self.root.to_str().expect("a path");
        Ran {
            status: o.status.code().unwrap_or(-1),
            out: String::from_utf8_lossy(&o.stdout).replace(root, "ROOT"),
            err: String::from_utf8_lossy(&o.stderr).replace(root, "ROOT"),
        }
    }

    fn ok(&self, args: &[&str]) -> Ran {
        let ran = self.run(args);
        assert_eq!(ran.status, 0, "{args:?}\n{}{}", ran.out, ran.err);
        ran
    }

    /// The draft `desk`, made from the installed file and made current.
    fn desk(&self) {
        self.ok(&["draft", "new", "desk"]);
    }

    /// The draft desk's color scheme folder.
    fn folder(&self) -> PathBuf {
        self.path("home/config/vtium/drafts/desk.palettes")
    }

    /// Puts `file` with `text` in the draft desk's color scheme folder, as
    /// the document keeps a change there.
    fn keep(&self, file: &str, text: &str) {
        std::fs::create_dir_all(self.folder()).expect("the folder");
        std::fs::write(self.folder().join(file), text).expect("a change");
    }

    /// What the draft desk's color scheme folder holds, by name, sorted.
    fn held(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.folder())
            .map(|entries| {
                entries
                    .flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names
    }

    fn read(&self, p: &str) -> Option<String> {
        std::fs::read_to_string(self.path(p)).ok()
    }

    fn mode(&self, p: &str) -> u32 {
        std::fs::metadata(self.path(p))
            .expect(p)
            .permissions()
            .mode()
            & 0o7777
    }

    /// `apply DIR` on a bundle of `plan`, as the install hands it over.
    fn apply(&self, plan: &Plan) -> Ran {
        let bundle = write_draft(&self.path("bundles"), plan, &self.targets()).expect("a bundle");
        self.run(&["apply", bundle.to_str().expect("a path")])
    }
}

/// A new scheme goes into the palette folder, which the install makes
/// with mode 0755 when it is missing, as a file of mode 0644, before the
/// batch file that activates it in the same install. The draft's folder
/// then holds nothing.
#[test]
fn a_new_scheme_installs_in_a_folder_made_for_it_and_is_activated_with_it() {
    let f = fixture("new", false);
    f.desk();
    f.keep("mine.palette", MINE);
    // the document's change that activates the new scheme in the same save
    let mine = f.path("etc/palettes/mine.palette");
    std::fs::write(
        f.path("home/config/vtium/drafts/desk.batch"),
        format!("activate {}\n", mine.display()),
    )
    .expect("the draft's changes to the active resources");
    let install = f.ok(&["install"]);
    let at = |line: &str| {
        install
            .out
            .lines()
            .position(|l| l == line)
            .unwrap_or_else(|| panic!("no line {line:?} in\n{}{}", install.out, install.err))
    };
    assert!(
        at("wrote\tROOT/etc/palettes/mine.palette") < at("wrote\tROOT/etc/batch.conf"),
        "{}",
        install.out
    );
    assert_eq!(f.read("etc/palettes/mine.palette").as_deref(), Some(MINE));
    assert_eq!(f.mode("etc/palettes"), 0o755);
    assert_eq!(f.mode("etc/palettes/mine.palette"), 0o644);
    assert!(
        f.read("etc/batch.conf")
            .unwrap_or_default()
            .lines()
            .any(|l| l == mine.to_str().expect("a path")),
        "{:?}",
        f.read("etc/batch.conf")
    );
    assert_eq!(
        f.held(),
        Vec::<String>::new(),
        "the install leaves no change"
    );
}

/// A replaced scheme and a removed one each keep the file they replace as
/// `NAME.bak`, which vtium never reads as a scheme.
#[test]
fn install_replaces_and_removes_schemes_and_keeps_the_old_files() {
    let f = fixture("replace", true);
    f.desk();
    f.keep("dusk.palette", MINE);
    f.keep("old.removed", "");
    let install = f.ok(&["install"]);
    assert!(
        install
            .out
            .contains("wrote\tROOT/etc/palettes/dusk.palette\n"),
        "{}",
        install.out
    );
    assert!(
        install
            .out
            .contains("removed\tROOT/etc/palettes/old.palette\n"),
        "{}",
        install.out
    );
    assert_eq!(f.read("etc/palettes/dusk.palette").as_deref(), Some(MINE));
    assert_eq!(
        f.read("etc/palettes/dusk.palette.bak").as_deref(),
        Some(DUSK)
    );
    assert_eq!(f.read("etc/palettes/old.palette"), None);
    assert_eq!(f.read("etc/palettes/old.palette.bak").as_deref(), Some(OLD));
    assert_eq!(f.held(), Vec::<String>::new());
}

/// A scheme the strict reader refuses keeps the draft from installing,
/// and the message names the scheme and the line; nothing is written.
#[test]
fn install_refuses_a_scheme_vtium_cannot_read() {
    let f = fixture("broken", true);
    f.desk();
    f.keep("mine.palette", BROKEN);
    let ran = f.run(&["install"]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    assert!(
        ran.out
            .contains(&sw::unreadable_line("mine", 2, "The color number")),
        "{}{}",
        ran.out,
        ran.err
    );
    // the install's own check refuses the draft before the privileged step
    assert!(
        ran.err
            .contains(&vtium_config_core::words::scheme_refused("desk")),
        "{}{}",
        ran.out,
        ran.err
    );
    assert!(!f.path("etc/palettes/mine.palette").exists());
    assert_eq!(f.held(), ["mine.palette"], "the draft keeps the change");
}

/// The privileged step reads each scheme with the strict reader itself,
/// so a bundle made by hand cannot install a scheme vtium would not read,
/// and it makes no palette folder for it.
#[test]
fn apply_refuses_a_bundle_whose_scheme_vtium_cannot_read() {
    let f = fixture("apply-broken", false);
    let plan = Plan {
        files: vec![FileEdit {
            path: f.path("etc/palettes/mine.palette"),
            old: None,
            new: BROKEN.to_owned(),
        }],
        ..Plan::default()
    };
    let ran = f.apply(&plan);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    assert!(
        ran.err.contains(&sw::unreadable_line("mine", 2, "")),
        "{}{}",
        ran.out,
        ran.err
    );
    assert!(!f.path("etc/palettes").exists(), "no folder is made");
    let fine = Plan {
        files: vec![FileEdit {
            path: f.path("etc/palettes/mine.palette"),
            old: None,
            new: MINE.to_owned(),
        }],
        ..Plan::default()
    };
    let ran = f.apply(&fine);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert_eq!(f.read("etc/palettes/mine.palette").as_deref(), Some(MINE));
}

/// A scheme a look cannot name, one with a built-in scheme's name, is no
/// change the draft's folder can hold, and a bundle that writes one is
/// refused whole.
#[test]
fn a_scheme_with_a_built_in_scheme_s_name_is_refused() {
    let f = fixture("built-in", true);
    f.desk();
    f.keep("nord.palette", MINE);
    let ran = f.run(&["install"]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    assert!(
        ran.out.contains(
            "ROOT/home/config/vtium/drafts/desk.palettes/nord.palette: this file is not a color scheme change"
        ),
        "{}{}",
        ran.out,
        ran.err
    );
    assert!(!f.path("etc/palettes/nord.palette").exists());
    let plan = Plan {
        files: vec![FileEdit {
            path: f.path("etc/palettes/nord.palette"),
            old: None,
            new: MINE.to_owned(),
        }],
        ..Plan::default()
    };
    let bundle = write_draft(&f.path("bundles"), &plan, &f.targets());
    assert!(bundle.is_err(), "no bundle holds a built-in scheme's name");
}

/// A scheme that vtium.conf still names is not removed, by the install's
/// own check and by the privileged step's.
#[test]
fn install_refuses_to_remove_a_scheme_a_look_names() {
    let f = fixture("named", true);
    f.desk();
    f.keep("dusk.removed", "");
    let ran = f.run(&["install"]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    let named = sw::named(
        "dusk",
        &vtium_config_core::apply::words::named_in_look("palette", "evening", 8),
    );
    assert!(ran.out.contains(&named), "{}{}", ran.out, ran.err);
    let plan = Plan {
        removals: vec![vtium_config::draft::Removal {
            path: f.path("etc/palettes/dusk.palette"),
            old: DUSK.as_bytes().to_vec(),
        }],
        ..Plan::default()
    };
    let ran = f.apply(&plan);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    assert!(ran.err.contains(&named), "{}{}", ran.out, ran.err);
    assert_eq!(f.read("etc/palettes/dusk.palette").as_deref(), Some(DUSK));
}

/// The privileged step checks the palette folder with the console's walk
/// and installs nothing in one that other users can write.
#[test]
fn install_refuses_a_palette_folder_others_can_write() {
    let f = fixture("writable", true);
    f.desk();
    f.keep("mine.palette", MINE);
    let palettes = f.path("etc/palettes");
    std::fs::set_permissions(&palettes, std::fs::Permissions::from_mode(0o777)).expect("the mode");
    let ran = f.run(&["install"]);
    std::fs::set_permissions(&palettes, std::fs::Permissions::from_mode(0o755)).expect("the mode");
    assert_ne!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert!(
        format!("{}{}", ran.out, ran.err).contains(&sw::folder_refused(
            &"ROOT/etc/palettes",
            &"ROOT/etc/palettes",
            &""
        )),
        "{}{}",
        ran.out,
        ran.err
    );
    assert!(
        !palettes.join("mine.palette").exists(),
        "nothing is installed"
    );
    assert_eq!(f.held(), ["mine.palette"]);
}

/// `revert` drops the folder, `draft new --from` copies it, and `draft rm`
/// removes it with the draft.
#[test]
fn revert_copy_and_rm_carry_the_scheme_folder_with_the_draft() {
    let f = fixture("carry", true);
    f.desk();
    f.keep("mine.palette", MINE);
    f.ok(&["draft", "new", "copy", "--from", "desk"]);
    let copied = f.path("home/config/vtium/drafts/copy.palettes/mine.palette");
    assert_eq!(std::fs::read_to_string(&copied).ok().as_deref(), Some(MINE));
    f.ok(&["draft", "rm", "copy"]);
    assert!(!f.path("home/config/vtium/drafts/copy.palettes").exists());
    f.ok(&["draft", "switch", "desk"]);
    f.ok(&["revert"]);
    assert!(!f.folder().exists());
}

/// Both checks of an install count the draft's color schemes: vtium-config's
/// check of the draft passes `--with-palette` with each scheme's file in
/// the draft's folder and `--without-palette` with each removed scheme's
/// name, and the check that `apply DIR` runs passes the same options, with
/// a copy of each scheme the install writes in place of the draft's file.
///
/// References:
/// - ADR-1403 D8, "A draft's font set changes": the check counts the draft's color schemes as it counts its font sets.
#[test]
fn both_checks_of_an_install_count_the_draft_s_color_schemes() {
    let f = fixture("check-args", true);
    // the stand-in console appends each run's words, and for each
    // --with-palette the text of the file it names
    let log = f.path("log");
    script::executable(
        &f.path("vtium"),
        &format!(
            concat!(
                "#!/bin/sh\n[ \"$1\" = check-config ] || exit 9\n",
                "{{ echo ---; prev=; for a in \"$@\"; do echo \"$a\"; ",
                "if [ \"$prev\" = --with-palette ]; then cat \"$a\"; fi; ",
                "prev=$a; done; }} >> '{}'\nexit 0\n",
            ),
            log.display()
        ),
    );
    f.desk();
    f.ok(&["set", "font-size", "14"]);
    f.keep("mine.palette", MINE);
    f.keep("old.removed", "");
    std::fs::write(&log, "").expect("the log");
    f.ok(&["install"]);
    let said = std::fs::read_to_string(&log).expect("the log");
    let root = f.root.to_str().expect("a path");
    let runs: Vec<Vec<String>> = said
        .split("---\n")
        .filter(|r| !r.is_empty())
        .map(|r| r.lines().map(|w| w.replace(root, "ROOT")).collect())
        .collect();
    let options = |words: &[String]| -> Vec<String> {
        let at = words
            .iter()
            .position(|w| w == "--with-palette")
            .unwrap_or_else(|| panic!("a --with-palette in {words:?}"));
        words[at..at + 7].to_vec()
    };
    let first = runs.first().expect("the check of the draft");
    let mut expected = vec![
        "--with-palette".to_owned(),
        "ROOT/home/config/vtium/drafts/desk.palettes/mine.palette".to_owned(),
    ];
    expected.extend(MINE.lines().map(str::to_owned));
    expected.extend(["--without-palette".to_owned(), "old".to_owned()]);
    assert_eq!(options(first), expected, "{first:?}");
    let last = runs.last().expect("the install's own check");
    let copied = options(last);
    assert!(
        copied[1].starts_with("/tmp/vtium-config-apply-") && copied[1].ends_with("/mine.palette"),
        "the install's check reads a copy of its own: {last:?}"
    );
    assert_eq!(copied[2..], expected[2..], "{last:?}");
    assert_eq!(runs.len(), 2, "{said}");
}

/// The console this workspace builds, which judges a draft the way the
/// install's own check judges it.
#[path = "common/console.rs"]
mod console;

/// A draft whose look names a color scheme that only the draft adds
/// installs: both vtium-config's check of the draft and the check that
/// `apply DIR` runs count the folder's scheme as installed and active. A
/// draft whose look names a scheme that nothing adds is still refused. The
/// console here is the one this workspace builds, not a stand-in, so the
/// check reads the scheme the way the console does.
///
/// References:
/// - ADR-1403 D8, "What `install` does": the check of `apply DIR` passes `--with-palette` and `--without-palette` for the bundle's color schemes.
#[test]
fn a_look_that_names_a_scheme_only_the_draft_adds_installs() {
    let f = fixture("look-new-scheme", false);
    script::executable(
        &f.path("vtium"),
        &format!("#!/bin/sh\nexec '{}' \"$@\"\n", console::vtium().display()),
    );
    let draft = f.path("home/config/vtium/drafts/desk.conf");
    let naming = |scheme: &str| {
        format!(
            "font-size=12\nversion = 1\n[look big]\npalette = {scheme}\n[display-group desk]\nlook = big\n[rules]\ndisplay * -> desk\ninput class:keyboard -> roaming\n"
        )
    };
    f.desk();
    // a look that names a scheme nobody adds is refused
    std::fs::write(&draft, naming("vtium-test-nobody")).expect("the draft");
    let refused = f.run(&["install", "--force"]);
    assert_eq!(refused.status, 1, "{}{}", refused.out, refused.err);
    assert!(
        refused
            .out
            .contains("The color scheme vtium-test-nobody does not exist."),
        "{}{}",
        refused.out,
        refused.err
    );
    assert!(!f.path("etc/palettes").exists(), "nothing is installed");
    // the same look naming a scheme the draft adds, and activates as New
    // does, installs
    std::fs::write(&draft, naming("mine")).expect("the draft");
    f.keep("mine.palette", MINE);
    let mine = f.path("etc/palettes/mine.palette");
    std::fs::write(
        f.path("home/config/vtium/drafts/desk.batch"),
        format!("activate {}\n", mine.display()),
    )
    .expect("the draft's changes to the active resources");
    let checked = f.run(&["flow"]);
    assert!(
        !format!("{}{}", checked.out, checked.err).contains("color scheme mine"),
        "{}{}",
        checked.out,
        checked.err
    );
    let install = f.run(&["install", "--force"]);
    assert_eq!(install.status, 0, "{}{}", install.out, install.err);
    assert_eq!(f.read("etc/palettes/mine.palette").as_deref(), Some(MINE));
    assert!(
        f.read("etc/vtium.conf")
            .unwrap_or_default()
            .contains("palette = mine")
    );
}

/// The command line counts a draft's color scheme changes as it counts
/// its font set changes: `flow`'s first line counts them, `flow --json`
/// lists each under `"schemes"` by its name, `diff` prints each under its
/// path in the palette folder, and `revert --dry-run` says it would lose
/// them. A scheme whose text is the installed one's is no change.
///
/// References:
/// - ADR-1403 D8, "A draft's font set changes": flow, diff and flow --json, which count the color scheme changes too.
#[test]
fn flow_diff_and_flow_json_count_the_draft_s_color_schemes() {
    let f = fixture("flow", true);
    f.desk();
    f.keep("mine.palette", MINE);
    f.keep(
        "dusk.palette",
        "background = #101010\nforeground = #ffffff\n",
    );
    f.keep("old.removed", "");
    // a scheme whose text is the installed scheme's is no change
    f.keep("same.palette", OLD);
    std::fs::write(f.path("etc/palettes/same.palette"), OLD).expect("a scheme");
    let first = |f: &Fixture| {
        f.ok(&["flow"])
            .out
            .lines()
            .next()
            .unwrap_or_default()
            .to_owned()
    };
    assert!(
        first(&f).starts_with("draft desk: 3 color scheme changes · "),
        "{}",
        first(&f)
    );
    let diff = f.ok(&["diff"]).out;
    assert!(
        diff.ends_with(concat!(
            "--- ROOT/etc/palettes/dusk.palette\n+++ ROOT/etc/palettes/dusk.palette (after install)\n",
            "@@ line 2\n-foreground = #e0e0e0\n+foreground = #ffffff\n",
            "--- ROOT/etc/palettes/mine.palette\n+++ ROOT/etc/palettes/mine.palette (after install)\n",
            "@@ line 1\n+palette = 0=#000000\n@@ line 2\n+palette = 1=#aa0000\n@@ line 3\n+background = #202020\n",
            "--- ROOT/etc/palettes/old.palette\n+++ ROOT/etc/palettes/old.palette (after install)\n",
            "@@ line 1\n-background = #000000\n",
        )),
        "{diff}"
    );
    let json = f.ok(&["flow", "--json"]).out;
    assert!(
        json.contains(concat!(
            r#""frits":[],"schemes":[{"name":"dusk","change":"replace"},"#,
            r#"{"name":"mine","change":"add"},{"name":"old","change":"remove"}],"#
        )),
        "{json}"
    );
    f.ok(&["set", "font-size", "14"]);
    assert!(
        first(&f).starts_with("draft desk: 1 line added, 1 removed, 3 color scheme changes · "),
        "{}",
        first(&f)
    );
    let lost = f.ok(&["revert", "--dry-run"]).out;
    assert!(lost.contains(", and 3 color scheme changes"), "{lost}");
}

/// `scheme keep` takes back the mark that `scheme rm` puts on a scheme of
/// the person's own, with the change and the sentence of `r` on a marked
/// scheme in the Looks tab. On a scheme with no mark it writes nothing, and
/// it refuses a name that no scheme has.
///
/// References:
/// - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): every action has a command, and both run the same code.
#[test]
fn scheme_keep_takes_back_the_mark_of_scheme_rm() {
    let f = fixture("keep", true);
    f.desk();
    let removed = f.ok(&["scheme", "rm", "old"]);
    assert!(removed.out.contains(&sw::removed("old")), "{}", removed.out);
    assert_eq!(f.held(), ["old.removed"]);
    let kept = f.ok(&["scheme", "keep", "old"]);
    assert!(
        kept.out.contains(&sw::removal_taken_back("old")),
        "{}",
        kept.out
    );
    assert_eq!(f.held(), Vec::<String>::new());
    assert!(
        !f.read("home/config/vtium/drafts/desk.batch")
            .unwrap_or_default()
            .contains("old.palette"),
        "the deactivation goes with the mark"
    );
    let again = f.ok(&["scheme", "keep", "old"]);
    assert!(again.out.contains(&sw::unchanged("old")), "{}", again.out);
    let none = f.run(&["scheme", "keep", "nosuch"]);
    assert_eq!(none.status, 1, "{}{}", none.out, none.err);
    assert!(
        none.err.contains(&sw::no_such_scheme("nosuch")),
        "{}",
        none.err
    );
}

/// `--dry-run` on a scheme command prints each color scheme file the
/// change moves, as the draft leaves the file before the change and after
/// it, below the difference to vtium.conf, and writes nothing: a new
/// scheme as added lines, a removed one as removed lines, and a changed
/// color as its line before and after.
#[test]
fn a_dry_run_of_a_scheme_command_shows_each_scheme_file_it_moves() {
    let f = fixture("dry-run", true);
    f.desk();
    let add = f.ok(&["scheme", "add", "mine", "--dry-run"]);
    assert!(
        add.out.contains(concat!(
            "--- ROOT/etc/palettes/mine.palette\n",
            "+++ ROOT/etc/palettes/mine.palette (after)\n",
        )),
        "{}",
        add.out
    );
    assert!(add.out.contains("\n+palette = 1=#"), "{}", add.out);
    assert_eq!(f.held(), Vec::<String>::new());
    let rm = f.ok(&["scheme", "rm", "old", "--dry-run"]);
    assert!(
        rm.out.contains(concat!(
            "--- ROOT/etc/palettes/old.palette\n",
            "+++ ROOT/etc/palettes/old.palette (after)\n",
            "@@ line 1\n-background = #000000\n",
        )),
        "{}",
        rm.out
    );
    assert_eq!(f.held(), Vec::<String>::new());
    f.ok(&["scheme", "add", "mine"]);
    let made = std::fs::read_to_string(f.folder().join("mine.palette")).expect("the new scheme");
    let set = f.ok(&["scheme", "set", "mine", "--color", "1=#ff5555", "--dry-run"]);
    assert!(
        set.out.contains("--- ROOT/etc/palettes/mine.palette\n"),
        "{}",
        set.out
    );
    assert!(set.out.contains("\n+palette = 1=#ff5555\n"), "{}", set.out);
    assert!(set.out.contains("\n-palette = 1=#"), "{}", set.out);
    assert_eq!(
        std::fs::read_to_string(f.folder().join("mine.palette")).ok(),
        Some(made),
        "a dry run writes nothing"
    );
}

/// A configuration directory named through a symbolic link and `..` names
/// the palette folder the kernel reaches, so the draft's activation of a
/// new scheme is a line that the batch reader takes, and the draft opens
/// again. One that does not exist and holds `..` refuses the scheme
/// command, and says why.
///
/// References:
/// - ADR-1205 D4: a batch line names a file by an absolute path with no `..`.
#[test]
fn a_configuration_directory_through_a_link_and_dots_names_the_folder_the_kernel_reaches() {
    let f = fixture("link-dots", true);
    f.desk();
    std::fs::create_dir_all(f.path("deep/x")).expect("a folder");
    std::os::unix::fs::symlink(f.path("deep/x"), f.path("hop")).expect("a link");
    let through = Targets {
        configdir: f.path("hop/../../etc"),
        ..f.targets()
    };
    let added = f.run_in(&through, &["scheme", "add", "mine"]);
    assert_eq!(added.status, 0, "{}{}", added.out, added.err);
    let palette = std::fs::canonicalize(f.path("etc"))
        .expect("etc")
        .join("palettes/mine.palette");
    let batch = f
        .read("home/config/vtium/drafts/desk.batch")
        .unwrap_or_default();
    assert!(batch.contains(palette.to_str().expect("a path")), "{batch}");
    let flow = f.run_in(&through, &["flow"]);
    assert_eq!(flow.status, 0, "{}{}", flow.out, flow.err);
    let missing = Targets {
        configdir: f.path("gone/../nowhere"),
        ..f.targets()
    };
    let refused = f.run_in(&missing, &["scheme", "add", "other"]);
    assert_eq!(refused.status, 1, "{}{}", refused.out, refused.err);
    assert!(
        refused
            .err
            .contains(&sw::dotted_configdir(&"ROOT/gone/../nowhere")),
        "{}",
        refused.err
    );
}
