//! The active resources beside a draft: `activate`, `deactivate` and
//! `active`, run as the binary against a fixture whose configuration
//! directory stands in for `/etc/vtium`, so the install runs `apply` as
//! the user and writes the fixture's `batch.conf`. The stand-in `vtium`
//! passes every vtium.conf.
//!
//! References:
//! - ADR-1205 D4: the batch, its file, the trust rule, and a draft keeping its changes to the batch beside it.

#[path = "common/home.rs"]
mod home;
use vtium_config_core::batch::words as w;
use vtium_testscript as script;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_vtium-config");

/// The stand-in console: `check-config` passes every file.
const CHECKER: &str = "#!/bin/sh\n[ \"$1\" = check-config ] || exit 9\nexit 0\n";

const INSTALLED: &str = "font-size=12\nversion = 1\n[display-group desk]\n[rules]\ndisplay * -> desk\ninput class:keyboard -> roaming\n";

struct Fixture {
    root: PathBuf,
}

struct Ran {
    status: i32,
    out: String,
    err: String,
}

fn fixture(name: &str) -> Fixture {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("batch")
        .join(name);
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("a fresh fixture");
    }
    for dir in ["etc/fonts", "home", "sys", "udev/data", "res"] {
        std::fs::create_dir_all(root.join(dir)).expect("the fixture");
    }
    std::fs::write(root.join("etc/vtium.conf"), INSTALLED).expect("vtium.conf");
    std::fs::write(root.join("res/mine.ttf"), "a font\n").expect("a font");
    std::fs::write(root.join("res/other.ttf"), "a font\n").expect("a font");
    script::executable(&root.join("vtium"), CHECKER);
    Fixture { root }
}

impl Fixture {
    fn path(&self, p: &str) -> PathBuf {
        self.root.join(p)
    }

    /// `p` under the fixture, as a command's argument.
    fn arg(&self, p: &str) -> String {
        self.path(p).to_string_lossy().into_owned()
    }

    fn run(&self, args: &[&str]) -> Ran {
        let mut c: Command = home::command(BIN);
        c.arg("--configdir")
            .arg(self.path("etc"))
            .arg("--frits")
            .arg(self.path("etc/fonts"))
            .arg("--vtium")
            .arg(self.path("vtium"))
            .arg("--sys")
            .arg(self.path("sys"))
            .arg("--udev-data")
            .arg(self.path("udev/data"))
            .args(args)
            .env("HOME", self.path("home"))
            .env("XDG_CONFIG_HOME", self.path("home/config"))
            .env("XDG_STATE_HOME", self.path("home/state"))
            .stdin(Stdio::null());
        let o = c.output().expect("the binary runs");
        let root = self.root.to_str().expect("a path");
        Ran {
            status: o.status.code().unwrap_or(-1),
            out: String::from_utf8_lossy(&o.stdout).replace(root, "ROOT"),
            err: String::from_utf8_lossy(&o.stderr).replace(root, "ROOT"),
        }
    }

    /// Runs `args` and fails the test unless the command exits 0.
    fn ok(&self, args: &[&str]) -> Ran {
        let ran = self.run(args);
        assert_eq!(ran.status, 0, "{args:?}\n{}{}", ran.out, ran.err);
        ran
    }

    /// The draft `desk`, made from the installed file and made current.
    fn desk(&self) {
        self.ok(&["draft", "new", "desk"]);
    }

    /// The file that keeps a draft's changes to the active resources.
    fn changes(&self, draft: &str) -> PathBuf {
        self.path(&format!("home/config/vtium/drafts/{draft}.batch"))
    }

    fn batch(&self) -> Option<String> {
        std::fs::read_to_string(self.path("etc/batch.conf")).ok()
    }

    /// The paths the installed batch file lists.
    fn listed(&self) -> Vec<String> {
        self.batch()
            .unwrap_or_default()
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(str::to_owned)
            .collect()
    }
}

/// Each font file of a fresh install, as the batch file lists it: in the
/// package's font folder of the tests' machine, where the test build reads
/// it ([`home::vars`]).
fn fresh_fonts() -> Vec<String> {
    let machine = home::vars()
        .into_iter()
        .find(|(var, _)| *var == vtium_config_core::places::SYSTEM_ROOT)
        .map(|(_, dir)| dir)
        .expect("the tests' machine");
    let folder = machine.join(vtium_settings::batch::PACKAGE_FONTS.trim_start_matches('/'));
    vtium_settings::batch::FRESH_FONTS
        .iter()
        .map(|f| folder.join(f).display().to_string())
        .collect()
}

/// `activate --dry-run` says what it would change and that it saved
/// nothing, and writes nothing. A real `activate` ends with the draft's
/// state line, which counts the change that waits for the install.
#[test]
fn a_dry_run_saves_nothing_and_says_so_and_a_real_run_prints_the_state() {
    let f = fixture("activate-dry");
    f.desk();
    let mine = f.arg("res/mine.ttf");
    let dry = f.ok(&["activate", &mine, "--dry-run"]);
    assert_eq!(
        dry.out,
        format!(
            "activate\tfont\tROOT/res/mine.ttf\n{}\n",
            w::DRY_RUN_SAVED_NOTHING
        )
    );
    assert!(!f.changes("desk").exists());
    let ran = f.ok(&["activate", &mine]);
    assert_eq!(
        ran.out,
        "activate\tfont\tROOT/res/mine.ttf\ndraft desk: 1 change to the active resources · no problems\n"
    );
    assert!(f.changes("desk").exists());
}

#[test]
fn an_activation_waits_in_the_draft_and_installs_with_it() {
    let f = fixture("activate");
    f.desk();
    let mine = f.arg("res/mine.ttf");
    let ran = f.ok(&["activate", &mine]);
    assert_eq!(
        ran.out,
        "activate\tfont\tROOT/res/mine.ttf\ndraft desk: 1 change to the active resources · no problems\n",
        "{}",
        ran.err
    );
    // a second activation says the draft already makes it
    let again = f.ok(&["activate", &mine]);
    assert_eq!(
        again.out,
        "already activates on install\tfont\tROOT/res/mine.ttf\n"
    );
    // the change waits beside the draft, and nothing is installed yet
    assert!(f.changes("desk").exists());
    assert_eq!(f.batch(), None);
    let active = f.ok(&["active"]);
    assert!(
        active
            .out
            .contains("font\tROOT/res/mine.ttf\tactivates on install\tthe draft\n"),
        "{}",
        active.out
    );
    assert!(
        active
            .out
            .starts_with("font\tbuilt-in\talways active\tbuilt in\n"),
        "{}",
        active.out
    );
    // the install writes the batch file and leaves the draft with no change
    let install = f.ok(&["install"]);
    assert!(
        install.out.contains("wrote\tROOT/etc/batch.conf"),
        "{}",
        install.out
    );
    assert!(f.listed().contains(&mine), "{:?}", f.batch());
    assert!(!f.changes("desk").exists());
    let mode = std::fs::metadata(f.path("etc/batch.conf"))
        .expect("the batch file")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o644);
    let active = f.ok(&["active"]);
    assert!(
        active
            .out
            .contains("font\tROOT/res/mine.ttf\tactive\tbatch.conf\n"),
        "{}",
        active.out
    );
    let again = f.ok(&["activate", &mine]);
    assert_eq!(again.out, "already active\tfont\tROOT/res/mine.ttf\n");
    // a deactivation installs the same way, and keeps every other line
    let before = f.listed();
    let ran = f.ok(&["deactivate", &mine]);
    assert_eq!(
        ran.out,
        "deactivate\tfont\tROOT/res/mine.ttf\ndraft desk: 1 change to the active resources · no problems\n",
        "{}",
        ran.err
    );
    assert_eq!(f.listed(), before);
    f.ok(&["install"]);
    let mut after = before.clone();
    after.retain(|p| *p != mine);
    assert_eq!(f.listed(), after);
    assert!(!f.changes("desk").exists());
}

#[test]
fn a_missing_batch_file_starts_from_the_list_of_a_fresh_install() {
    let f = fixture("fresh");
    f.desk();
    assert_eq!(f.batch(), None);
    f.ok(&["activate", &f.arg("res/mine.ttf")]);
    f.ok(&["install"]);
    let listed = f.listed();
    for font in fresh_fonts() {
        assert!(listed.contains(&font), "{font} missing from {listed:?}");
    }
    assert_eq!(listed.last(), Some(&f.arg("res/mine.ttf")));
    // the file says what it is
    assert!(
        f.batch().expect("the batch file").starts_with("# "),
        "{:?}",
        f.batch()
    );

    // deactivating a font of a fresh install also writes the whole list
    // less that font
    let g = fixture("fresh-deactivate");
    g.desk();
    let terminus = fresh_fonts().into_iter().next().expect("a fresh font");
    g.ok(&["deactivate", &terminus]);
    g.ok(&["install"]);
    let listed = g.listed();
    assert!(!listed.contains(&terminus), "{listed:?}");
    for font in fresh_fonts().into_iter().skip(1) {
        assert!(listed.contains(&font), "{font} missing from {listed:?}");
    }

    // activating what a fresh install already holds changes nothing, so
    // the install writes no batch file
    let h = fixture("fresh-same");
    h.desk();
    let ran = h.ok(&["activate", &fresh_fonts()[1]]);
    assert!(
        ran.out
            .contains(vtium_config_core::batch::words::ALREADY_ACTIVE),
        "{}",
        ran.out
    );
    assert!(!h.changes("desk").exists());
}

#[test]
fn a_draft_that_never_touched_the_active_resources_leaves_the_batch_file_alone() {
    let f = fixture("untouched");
    let by_hand = "# root's own list\n/usr/share/vtium/fonts/ter-u16n.bdf.gz\n";
    std::fs::write(f.path("etc/batch.conf"), by_hand).expect("a batch file");
    f.desk();
    f.ok(&["set", "font-size", "14"]);
    let install = f.ok(&["install"]);
    assert!(!install.out.contains("batch.conf"), "{}", install.out);
    assert_eq!(f.batch().as_deref(), Some(by_hand));
}

#[test]
fn an_activation_keeps_the_hand_written_lines_of_the_batch_file() {
    let f = fixture("keep-lines");
    let by_hand = "# root's own list\n\n/usr/share/vtium/fonts/ter-u16n.bdf.gz\n";
    std::fs::write(f.path("etc/batch.conf"), by_hand).expect("a batch file");
    f.desk();
    f.ok(&["activate", &f.arg("res/mine.ttf")]);
    f.ok(&["install"]);
    assert_eq!(
        f.batch().expect("the batch file"),
        format!("{by_hand}{}\n", f.arg("res/mine.ttf"))
    );
}

#[test]
fn the_built_in_font_cannot_be_deactivated() {
    let f = fixture("builtin");
    f.desk();
    for word in [
        "vtium-builtin",
        "builtin:vtium-builtin",
        "builtin:unifont",
        "builtin",
    ] {
        let ran = f.run(&["deactivate", word]);
        assert_eq!(ran.status, 1, "{word}: {}{}", ran.out, ran.err);
        assert!(
            ran.err
                .contains(vtium_config_core::batch::words::BUILT_IN_CANNOT_DEACTIVATE),
            "{word}: {}",
            ran.err
        );
    }
    assert!(!f.changes("desk").exists());
}

#[test]
fn an_activation_that_fails_the_trust_rule_is_refused_and_nothing_is_kept() {
    let f = fixture("untrusted");
    f.desk();
    let open = f.path("res/open.ttf");
    std::fs::write(&open, "a font\n").expect("a font");
    std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o664)).expect("its mode");
    let ran = f.run(&["activate", &f.arg("res/mine.ttf"), &f.arg("res/open.ttf")]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    assert!(
        ran.err
            .contains("ROOT/res/open.ttf: vtium treats this file as missing"),
        "{}",
        ran.err
    );
    assert!(!f.changes("desk").exists(), "nothing is kept");
    std::os::unix::fs::symlink(f.path("res/mine.ttf"), f.path("res/link.ttf")).expect("a link");
    let ran = f.run(&["activate", &f.arg("res/link.ttf")]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    for bad in [
        "relative.ttf",
        "/a/../b.ttf",
        "/a/\tb.ttf",
        "/a/\u{1b}b.ttf",
    ] {
        let ran = f.run(&["activate", bad]);
        assert_eq!(ran.status, 2, "{bad}: {}{}", ran.out, ran.err);
    }
    assert!(!f.changes("desk").exists(), "nothing is kept");
}

#[test]
fn apply_checks_each_path_the_install_activates() {
    let f = fixture("apply-checks");
    f.desk();
    f.ok(&["activate", &f.arg("res/mine.ttf")]);
    // the file becomes one others can write after it was activated
    std::fs::set_permissions(
        f.path("res/mine.ttf"),
        std::fs::Permissions::from_mode(0o666),
    )
    .expect("its mode");
    let ran = f.run(&["install"]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    assert!(
        ran.out
            .contains("ROOT/res/mine.ttf: vtium treats this file as missing")
            || ran
                .err
                .contains("ROOT/res/mine.ttf: vtium treats this file as missing"),
        "{}{}",
        ran.out,
        ran.err
    );
    assert_eq!(f.batch(), None);
    assert!(f.changes("desk").exists(), "the draft keeps its change");
}

#[test]
fn a_draft_s_changes_to_the_active_resources_go_with_the_draft() {
    let f = fixture("with-draft");
    f.desk();
    f.ok(&["activate", &f.arg("res/mine.ttf")]);
    // a copy of the draft takes its changes along
    f.ok(&["draft", "new", "copy", "--from", "desk"]);
    let lines = |draft: &str| -> Vec<String> {
        std::fs::read_to_string(f.changes(draft))
            .expect("the draft's changes")
            .lines()
            .filter(|l| !l.starts_with('#'))
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(
        lines("copy"),
        [format!("activate {}", f.arg("res/mine.ttf"))]
    );
    assert_eq!(lines("copy"), lines("desk"));
    // a draft made from the installed file has none
    f.ok(&["draft", "new", "plain"]);
    assert!(!f.changes("plain").exists());
    // removing a draft removes its changes
    f.ok(&["draft", "rm", "copy"]);
    assert!(!f.changes("copy").exists());
    assert!(f.changes("desk").exists());
}

#[test]
fn revert_and_new_drop_the_draft_s_changes_to_the_active_resources() {
    for command in ["revert", "new"] {
        let f = fixture(&format!("reset-{command}"));
        f.desk();
        f.ok(&["activate", &f.arg("res/mine.ttf")]);
        let dry = f.ok(&[command, "--dry-run"]);
        assert!(
            dry.out.contains("1 change to the active resources"),
            "{command}: {}",
            dry.out
        );
        assert!(f.changes("desk").exists());
        f.ok(&[command]);
        assert!(!f.changes("desk").exists(), "{command}");
        f.ok(&["install", "--force"]);
        assert_eq!(f.batch(), None, "{command}");
    }
}

#[test]
fn deactivating_a_font_that_a_look_uses_warns_and_names_the_look() {
    let f = fixture("warn");
    let mine = f.arg("res/mine.ttf");
    std::fs::write(f.path("etc/batch.conf"), format!("{mine}\n")).expect("a batch file");
    std::fs::write(
        f.path("etc/fonts/monoid.vtfrit"),
        format!("source=outline:{mine}\n"),
    )
    .expect("a frit");
    std::fs::write(
        f.path("etc/vtium.conf"),
        format!("{INSTALLED}[look big]\nfont-name = monoid\n"),
    )
    .expect("vtium.conf");
    f.desk();
    let ran = f.ok(&["deactivate", &mine]);
    assert!(
        ran.out.contains(&w::deactivate_font(Some("big"), "monoid")),
        "{}",
        ran.out
    );
    // a font no look uses deactivates without a warning
    let g = fixture("no-warn");
    let other = g.arg("res/other.ttf");
    std::fs::write(g.path("etc/batch.conf"), format!("{other}\n")).expect("a batch file");
    g.desk();
    let ran = g.ok(&["deactivate", &other]);
    assert_eq!(
        ran.out,
        "deactivate\tfont\tROOT/res/other.ttf\ndraft desk: 1 change to the active resources · no problems\n"
    );
    // a resource that is not active has nothing to deactivate
    let ran = g.run(&["deactivate", &g.arg("res/mine.ttf")]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
}

/// Deactivating the pointer theme that vtium.conf's pointer-theme names
/// warns that each look that names no pointer theme of its own shows
/// vtium's own pointer pictures once the change is installed. The key's value
/// matches the theme's folder with or without its last slash.
///
/// References:
/// - ADR-1205 D8: deactivating a resource warns and names what uses it.
#[test]
fn deactivating_the_pointer_theme_vtium_conf_names_warns() {
    let f = fixture("warn-pointer");
    std::fs::create_dir_all(f.path("res/theme/cursors")).expect("a cursor theme");
    std::fs::write(f.path("res/theme/cursors/default"), "a cursor\n").expect("a cursor");
    let theme = f.arg("res/theme");
    std::fs::write(f.path("etc/batch.conf"), format!("{theme}\n")).expect("a batch file");
    std::fs::write(
        f.path("etc/vtium.conf"),
        format!("pointer-theme = {theme}/\n{INSTALLED}"),
    )
    .expect("vtium.conf");
    f.desk();
    let ran = f.ok(&["deactivate", &theme]);
    assert!(
        ran.out.contains(&w::deactivate_pointer_theme(None)),
        "{}",
        ran.out
    );
}

/// Deactivating a pointer theme that a look names in its own
/// `pointer-theme` line warns that the look shows vtium's own pointer
/// pictures once the change is installed.
///
/// References:
/// - ADR-1205 D6: each look picks its own pointer theme.
/// - ADR-1205 D8: deactivating a resource warns and names the looks that
///   use it.
#[test]
fn deactivating_a_pointer_theme_a_look_names_warns_of_that_look() {
    let f = fixture("warn-look-pointer");
    std::fs::create_dir_all(f.path("res/theme/cursors")).expect("a cursor theme");
    std::fs::write(f.path("res/theme/cursors/default"), "a cursor\n").expect("a cursor");
    let theme = f.arg("res/theme");
    std::fs::write(f.path("etc/batch.conf"), format!("{theme}\n")).expect("a batch file");
    std::fs::write(
        f.path("etc/vtium.conf"),
        format!("{INSTALLED}[look big]\npointer-theme = {theme}\n"),
    )
    .expect("vtium.conf");
    f.desk();
    let ran = f.ok(&["deactivate", &theme]);
    assert!(
        ran.out.contains(&w::deactivate_pointer_theme(Some("big"))),
        "{}",
        ran.out
    );
}

/// A batch file that vtium refuses counts as missing: vtium uses the list
/// of a fresh install, `active` shows that list and says why, and the
/// install writes the fresh list with the draft's change, carrying none
/// of the refused file's lines.
#[test]
fn a_batch_file_that_vtium_refuses_counts_as_missing() {
    // a file others can write, which lists a font others can write
    let f = fixture("refused-mode");
    let evil = f.arg("res/evil.ttf");
    std::fs::write(f.path("res/evil.ttf"), "a font\n").expect("a font");
    std::fs::set_permissions(
        f.path("res/evil.ttf"),
        std::fs::Permissions::from_mode(0o666),
    )
    .expect("its mode");
    std::fs::write(f.path("etc/batch.conf"), format!("{evil}\n")).expect("a batch file");
    std::fs::set_permissions(
        f.path("etc/batch.conf"),
        std::fs::Permissions::from_mode(0o666),
    )
    .expect("its mode");
    f.desk();
    let active = f.ok(&["active"]);
    assert!(!active.out.contains("evil.ttf"), "{}", active.out);
    for font in fresh_fonts() {
        assert!(
            active
                .out
                .contains(&format!("font\t{font}\tactive\tfresh install\n")),
            "{font} missing from {}",
            active.out
        );
    }
    assert!(
        active.out.contains(
            "ROOT/etc/batch.conf: vtium uses the list of a fresh install. vtium ignores this list of active fonts, color schemes, effects and pointer themes, because"
        ),
        "{}",
        active.out
    );
    f.ok(&["activate", &f.arg("res/mine.ttf")]);
    let install = f.ok(&["install"]);
    assert!(
        install.out.contains("vtium ignores this list"),
        "the install says why it starts from the fresh list: {}",
        install.out
    );
    let listed = f.listed();
    assert!(!listed.contains(&evil), "{listed:?}");
    for font in fresh_fonts() {
        assert!(listed.contains(&font), "{font} missing from {listed:?}");
    }
    assert_eq!(listed.last(), Some(&f.arg("res/mine.ttf")));
    let mode = std::fs::metadata(f.path("etc/batch.conf"))
        .expect("the batch file")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o644);

    // a file larger than vtium reads
    let g = fixture("refused-large");
    let line = format!("{}\n", g.arg("res/other.ttf"));
    let lines = vtium_settings::batch::BATCH_MAX / line.len() + 1;
    std::fs::write(g.path("etc/batch.conf"), line.repeat(lines)).expect("a batch file");
    g.desk();
    let active = g.ok(&["active"]);
    assert!(!active.out.contains("other.ttf"), "{}", active.out);
    assert!(
        active.out.contains("vtium ignores this list"),
        "{}",
        active.out
    );
    g.ok(&["activate", &g.arg("res/mine.ttf")]);
    g.ok(&["install"]);
    let listed = g.listed();
    assert!(!listed.contains(&g.arg("res/other.ttf")), "{listed:?}");
    assert_eq!(listed.last(), Some(&g.arg("res/mine.ttf")));
}

/// A batch file with a line that is not UTF-8 is still read, as vtium
/// reads it: vtium ignores that line and uses the others.
#[test]
fn a_batch_file_with_a_line_that_is_not_utf_8_is_read_as_vtium_reads_it() {
    let f = fixture("not-utf8");
    let mine = f.arg("res/mine.ttf");
    let mut bytes = b"/res/\xff.ttf\n".to_vec();
    bytes.extend_from_slice(format!("{mine}\n").as_bytes());
    std::fs::write(f.path("etc/batch.conf"), bytes).expect("a batch file");
    f.desk();
    let active = f.ok(&["active"]);
    assert!(
        active
            .out
            .contains("font\tROOT/res/mine.ttf\tactive\tbatch.conf\n"),
        "{}",
        active.out
    );
    f.ok(&["deactivate", &mine]);
    // the install cannot keep that line in the file it writes, so it
    // stops and names the line for root to fix
    let ran = f.run(&["install"]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    assert!(
        ran.err
            .contains("ROOT/etc/batch.conf:1: this line is not UTF-8 text."),
        "{}",
        ran.err
    );
}

/// vtium-config reads the batch file to the same verdict as vtium's own
/// reader: the same batch, and for a file vtium refuses, the same words.
#[test]
fn vtium_config_reads_the_batch_file_as_vtium_reads_it() {
    use vtium_config::batch::{Folders, Installed, Start};
    use vtium_settings::batch::{Batch, Entry, Finding};
    let f = fixture("same-reader");
    let file = f.path("etc/batch.conf");
    let euid = rustix::process::geteuid().as_raw();
    let trust = vtium_settings::Trust::running_as(euid);
    let fresh = || Batch::new(vec![Entry::Path(PathBuf::from("/fresh/one.ttf"))]);
    // a package's list beside the batch file, which both readers add
    let (package, admin) = (f.path("etc/package-lists"), f.path("etc/batch.d"));
    std::fs::create_dir_all(&package).expect("the packages' folder");
    std::fs::write(
        package.join("vtium-fonts.conf"),
        format!("{}\n", f.arg("res/other.ttf")),
    )
    .expect("a package's list");
    let start = Start {
        fresh: fresh(),
        folders: Folders {
            package: package.clone(),
            admin: admin.clone(),
        },
        trust: trust.clone(),
    };
    let compare = |case: &str| {
        let ours = Installed::read(&file, euid);
        let mut theirs = Batch::read(&file, &trust, fresh());
        theirs.add_lists(&package, &admin, &trust);
        assert!(theirs.batch.holds(&f.path("res/other.ttf")), "{case}");
        assert_eq!(ours.base(&start), theirs.batch, "{case}");
        assert_eq!(ours.view(&start).list_files(), theirs.list_files, "{case}");
        match (&ours, theirs.findings.first()) {
            (Installed::Refused(why), Some(finding @ Finding::Refused { .. })) => {
                assert_eq!(*why, finding.to_string(), "{case}");
            }
            (Installed::Missing, Some(Finding::Missing { .. })) => {}
            (Installed::Read(_), None | Some(Finding::Line { .. })) => {}
            (ours, theirs) => panic!("{case}: {ours:?} against {theirs:?}"),
        }
    };
    compare("missing");
    std::fs::write(&file, format!("{}\nrelative\n", f.arg("res/mine.ttf"))).expect("a batch file");
    compare("read");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o664)).expect("its mode");
    compare("its group can write it");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("its mode");
    let line = format!("{}\n", f.arg("res/mine.ttf"));
    let lines = vtium_settings::batch::BATCH_MAX / line.len() + 1;
    std::fs::write(&file, line.repeat(lines)).expect("a batch file");
    compare("too large");
    std::fs::remove_file(&file).expect("the file goes");
    std::fs::create_dir(&file).expect("a folder in its place");
    compare("a folder");
}

/// A line of root's batch file that vtium ignores stays as root wrote it,
/// and does not stop an install that changes another line: vtium-config
/// adds no such line itself.
#[test]
fn a_line_vtium_ignores_in_root_s_batch_file_does_not_block_an_install() {
    let f = fixture("bad-line");
    let by_hand = "# root's own list\nfonts/x.ttf\n";
    std::fs::write(f.path("etc/batch.conf"), by_hand).expect("a batch file");
    f.desk();
    f.ok(&["activate", &f.arg("res/mine.ttf")]);
    f.ok(&["install"]);
    assert_eq!(
        f.batch().expect("the batch file"),
        format!("{by_hand}{}\n", f.arg("res/mine.ttf"))
    );
}

/// `diff` counts the draft's changes to the active resources on one
/// line, as Save's review does, and `diff --verbose` shows the edit an
/// install makes to the batch file in its place; `flow`'s state line
/// counts the changes too.
#[test]
fn diff_and_the_state_line_show_a_draft_s_changes_to_the_active_resources() {
    let f = fixture("diff");
    let by_hand = "# root's own list\n";
    std::fs::write(f.path("etc/batch.conf"), by_hand).expect("a batch file");
    f.desk();
    let mine = f.arg("res/mine.ttf");
    f.ok(&["activate", &mine]);
    let diff = f.ok(&["diff"]);
    let counted = vtium_config_core::document::words::activations(1, "font");
    assert!(
        diff.out.ends_with(&format!("\n{counted}\n")),
        "{}",
        diff.out
    );
    assert!(!diff.out.contains("batch.conf"), "{}", diff.out);
    let verbose = f.ok(&["diff", "--verbose"]);
    assert!(
        verbose.out.ends_with(
            "--- ROOT/etc/batch.conf\n+++ ROOT/etc/batch.conf (after install)\n@@ line 2\n+ROOT/res/mine.ttf\n"
        ),
        "{}",
        verbose.out
    );
    let flow = f.ok(&["flow"]);
    let first = flow.out.lines().next().unwrap_or_default();
    assert!(
        first.starts_with("draft desk: 1 change to the active resources · "),
        "{first}"
    );
    // a change to vtium.conf and one to the active resources together
    f.ok(&["set", "font-size", "14"]);
    let flow = f.ok(&["flow"]);
    let first = flow.out.lines().next().unwrap_or_default();
    assert!(
        first.starts_with(
            "draft desk: 1 line added, 1 removed, 1 change to the active resources · "
        ),
        "{first}"
    );
}

/// Activating a resource the system already holds takes a pending
/// deactivation back without judging the file again, as `apply` judges
/// only the paths the system does not hold.
#[test]
fn activating_takes_a_pending_deactivation_back_without_the_trust_rule() {
    let f = fixture("take-back");
    let gone = f.arg("res/gone.ttf");
    std::fs::write(f.path("etc/batch.conf"), format!("{gone}\n")).expect("a batch file");
    f.desk();
    f.ok(&["deactivate", &gone]);
    assert!(f.changes("desk").exists());
    f.ok(&["activate", &gone]);
    assert!(!f.changes("desk").exists(), "the draft makes no change");
}

/// Font files of the fixture's own, `res/many/NNNN.ttf`, enough of them
/// that their paths together pass the most bytes vtium reads of the batch
/// file.
fn many_fonts(f: &Fixture) -> Vec<String> {
    std::fs::create_dir_all(f.path("res/many")).expect("the folder");
    let one = f.arg("res/many/0000.ttf").len().saturating_add(1);
    let n = vtium_settings::batch::BATCH_MAX / one + 2;
    (0..n)
        .map(|i| {
            let path = f.path(&format!("res/many/{i:04}.ttf"));
            std::fs::write(&path, "a font\n").expect("a font");
            path.to_string_lossy().into_owned()
        })
        .collect()
}

/// An activation that would make the batch file longer than vtium reads
/// is refused at once, with the bound in the reader's words, and nothing
/// is kept. Without the check, `activate` kept them all and only
/// `install` refused, naming the draft's file.
#[test]
fn activating_more_than_the_batch_file_holds_is_refused_and_nothing_is_kept() {
    let f = fixture("too-many");
    f.desk();
    let fonts = many_fonts(&f);
    let mut args = vec!["activate"];
    args.extend(fonts.iter().map(String::as_str));
    let ran = f.run(&args);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    // the length the refusal names, which must be past the bound
    let len: usize = ran
        .err
        .split_once("the list is ")
        .and_then(|(_, rest)| rest.split_once(' '))
        .and_then(|(n, _)| n.parse().ok())
        .unwrap_or_else(|| panic!("no length in {}", ran.err));
    assert!(len > 64 * 1024, "{len}");
    assert_eq!(
        ran.err,
        format!(
            "{}\n{}\n",
            w::failed(&w::too_long(64, len)),
            w::nothing_changed("desk")
        )
    );
    assert_eq!(ran.err.lines().count(), 2, "said once: {}", ran.err);
    assert!(!f.changes("desk").exists(), "nothing is kept");
    // half of them fit
    let mut args = vec!["activate"];
    args.extend(fonts.iter().take(fonts.len() / 2).map(String::as_str));
    f.ok(&args);
    let install = f.ok(&["install"]);
    assert!(
        install.out.contains("wrote\tROOT/etc/batch.conf"),
        "{}",
        install.out
    );
}

/// The TUI's Space changes one resource through `Resources::set`, which
/// refuses an activation the batch file has no room for and keeps the
/// draft's other changes. A deactivation always passes, so a draft that
/// holds too many activations can be brought back within the bound.
#[test]
fn one_activation_past_the_bound_is_refused_and_the_draft_keeps_the_rest() {
    use vtium_config::batch::{Change, Done, Resources, State};
    let f = fixture("one-too-many");
    f.desk();
    let fonts = many_fonts(&f);
    let root = f.root.clone();
    let store = vtium_config::store::Store::locate(
        rustix::process::geteuid().as_raw(),
        move |name: &str| match name {
            "HOME" => Some(root.join("home").into()),
            "XDG_CONFIG_HOME" => Some(root.join("home/config").into()),
            "XDG_STATE_HOME" => Some(root.join("home/state").into()),
            _ => None,
        },
        |_| None,
    )
    .expect("the store");
    let paths = vtium_config::places::Paths {
        configdir: f.path("etc"),
        frits: Ok(f.path("etc/fonts")),
        drafts: f.path("home/drafts"),
        sudo: "sudo".into(),
        vtium: f.path("vtium").into(),
        helper: vtium_config::specimen::Helper::at(BIN),
        sys: f.path("sys"),
    };
    let session = vtium_config::drafts::Session {
        store,
        paths: &paths,
    };
    let mut resources = Resources::open(&session).expect("the draft's resources");
    let mut refused = None;
    for font in &fonts {
        match resources.set(Path::new(font), Change::Activate) {
            Ok(Done::Changed { .. }) => {}
            Ok(other) => panic!("{font}: {other:?}"),
            Err(why) => {
                refused = Some((font.clone(), why));
                break;
            }
        }
    }
    let (font, why) = refused.expect("an activation past the bound is refused");
    assert_eq!(why, w::list_full(64, "activate", "font"));
    assert_eq!(resources.state(Path::new(&font)), State::Inactive);
    let kept = resources.list().len();
    assert!(kept > fonts.len() / 2, "{kept}");
    // a deactivation always passes
    let first = Path::new(&fonts[0]);
    assert!(matches!(
        resources.set(first, Change::Deactivate),
        Ok(Done::Changed { .. })
    ));
    assert_eq!(resources.state(first), State::Inactive);
    resources.save().expect("the draft keeps its changes");
    let active = f.ok(&["active"]);
    assert!(!active.out.contains(&font), "{}", active.out);
}

/// `active` on the record's example machine: a package's list that
/// activates a font, names one that is not installed and names one that a
/// `-` line of batch.conf turns off; a second package's list that root
/// turns off with a link to /dev/null; and a font the draft activates.
/// Each line has four columns, the fourth saying where the state comes
/// from, and one line follows for each entry in the folders of lists.
///
/// References:
/// - ADR-1205 D4, as amended on 2026-11-27: what `vtium config active` prints, and its example.
#[test]
fn active_names_where_each_state_comes_from_and_lists_the_lists() {
    let f = fixture("active-lists");
    for dir in ["etc/package-lists", "etc/batch.d"] {
        std::fs::create_dir_all(f.path(dir)).expect("a folder of lists");
    }
    std::fs::write(f.path("res/tiny5.bdf"), "a font\n").expect("a font");
    std::fs::write(f.path("res/bold.ttf"), "a font\n").expect("a font");
    std::fs::write(
        f.path("etc/package-lists/vtium-fonts.conf"),
        format!(
            "# the fonts vtium-fonts activates\n{}\n{}\n{}\n",
            f.arg("res/tiny5.bdf"),
            f.arg("res/cjk.ttc"),
            f.arg("res/bold.ttf")
        ),
    )
    .expect("a package's list");
    std::fs::write(
        f.path("etc/package-lists/other-fonts.conf"),
        format!("{}\n", f.arg("res/other.ttf")),
    )
    .expect("a package's list");
    std::os::unix::fs::symlink("/dev/null", f.path("etc/batch.d/other-fonts.conf"))
        .expect("root's link to /dev/null");
    std::fs::write(
        f.path("etc/batch.conf"),
        format!("-{}\n", f.arg("res/bold.ttf")),
    )
    .expect("a batch file");
    f.desk();
    f.ok(&["activate", &f.arg("res/mine.ttf")]);
    let active = f.ok(&["active"]);
    assert_eq!(
        active.out,
        "\
font\tbuilt-in\talways active\tbuilt in
font\tROOT/res/tiny5.bdf\tactive\tvtium-fonts
font\tROOT/res/cjk.ttc\tnot installed\tvtium-fonts
font\tROOT/res/bold.ttf\tnot active\tbatch.conf
font\tROOT/res/mine.ttf\tactivates on install\tthe draft
list\tROOT/etc/package-lists/other-fonts.conf\tturned off\tROOT/etc/batch.d/other-fonts.conf
list\tROOT/etc/batch.d/other-fonts.conf\tturned off\tROOT/etc/batch.d/other-fonts.conf
list\tROOT/etc/package-lists/vtium-fonts.conf\tread\tROOT/etc/package-lists/vtium-fonts.conf
",
        "{}",
        active.err
    );
    // a font a list activates can be deactivated, and the draft says so
    f.ok(&["deactivate", &f.arg("res/tiny5.bdf")]);
    let active = f.ok(&["active"]);
    assert!(
        active
            .out
            .contains("font\tROOT/res/tiny5.bdf\tdeactivates on install\tthe draft\n"),
        "{}",
        active.out
    );
}

/// An install writes a `-` line to deactivate a font that a package's
/// list activates, and takes the line out to activate it again, adding no
/// line of its own; the first batch file, written from the list of a
/// fresh install, copies none of the list's paths.
///
/// References:
/// - ADR-1205 D4, as amended on 2026-11-27: how vtium-config deactivates a package's font, and never copies a package's list into batch.conf.
#[test]
fn an_install_turns_a_listed_font_off_with_a_dash_line_and_copies_no_list() {
    let f = fixture("install-lists");
    std::fs::create_dir_all(f.path("etc/package-lists")).expect("the packages' folder");
    std::fs::write(
        f.path("etc/package-lists/vtium-fonts.conf"),
        format!("{}\n{}\n", f.arg("res/mine.ttf"), f.arg("res/other.ttf")),
    )
    .expect("a package's list");
    f.desk();
    let mine = f.arg("res/mine.ttf");
    f.ok(&["deactivate", &mine]);
    f.ok(&["install"]);
    let listed = f.listed();
    assert!(listed.contains(&format!("-{mine}")), "{listed:?}");
    assert!(!listed.contains(&mine), "{listed:?}");
    assert!(!listed.contains(&f.arg("res/other.ttf")), "{listed:?}");
    for font in fresh_fonts() {
        assert!(listed.contains(&font), "{font} missing from {listed:?}");
    }
    let active = f.ok(&["active"]);
    assert!(
        active
            .out
            .contains("font\tROOT/res/mine.ttf\tnot active\tbatch.conf\n"),
        "{}",
        active.out
    );
    f.ok(&["activate", &mine]);
    f.ok(&["install"]);
    let listed = f.listed();
    assert!(
        !listed.iter().any(|l| l.ends_with("res/mine.ttf")),
        "{listed:?}"
    );
    let active = f.ok(&["active"]);
    assert!(
        active
            .out
            .contains("font\tROOT/res/mine.ttf\tactive\tvtium-fonts\n"),
        "{}",
        active.out
    );
}

/// The console this workspace builds, which judges a draft the way the
/// install's own check judges it.
#[path = "common/console.rs"]
mod console;

/// `activate --needed` activates, in the draft, each font that the
/// draft's font sets use and that is installed and trusted but not active,
/// as the TUI's Activate needed fonts does. A font turned off on purpose stays
/// off, and a font that is not installed cannot be activated: each gets a
/// line of its own. The check here is the console this workspace builds.
/// It counts each font the draft activates as active, through
/// `--with-active`, so neither `activate PATH` nor `activate --needed`
/// shows `PATH is not active` of a font the draft activates, while the
/// font turned off on purpose is still not active.
///
/// References:
/// - ADR-1205 D4, "Fonts a configuration uses but has not activated": Activate needed fonts through the normal activation path, and fonts turned off on purpose staying off.
#[test]
fn activate_needed_activates_the_fonts_the_draft_uses_and_lists_the_rest_apart() {
    let f = fixture("missing");
    script::executable(
        &f.path("vtium"),
        &format!("#!/bin/sh\nexec '{}' \"$@\"\n", console::vtium().display()),
    );
    let (mine, off, gone) = (
        f.arg("res/mine.ttf"),
        f.arg("res/off.ttf"),
        f.arg("res/gone.ttf"),
    );
    std::fs::write(f.path("res/off.ttf"), "a font\n").expect("a font");
    std::fs::write(f.path("etc/batch.conf"), format!("-{off}\n")).expect("a batch file");
    std::fs::write(
        f.path("etc/fonts/monoid.vtfrit"),
        format!("source=file:{mine}\nsource=file:{off}\nsource=file:{gone}\n"),
    )
    .expect("a frit");
    std::fs::write(
        f.path("etc/vtium.conf"),
        format!(
            "font-frits = {}\nfont-name = monoid\n{INSTALLED}",
            f.arg("etc/fonts")
        ),
    )
    .expect("vtium.conf");
    f.desk();
    let listed = "activate\tfont\tROOT/res/mine.ttf\nstays off\tfont\tROOT/res/off.ttf\tturned off on purpose in batch.conf\ncannot activate\tfont\tROOT/res/gone.ttf\tnot installed\n";
    let dry = f.ok(&["activate", "--needed", "--dry-run"]);
    assert_eq!(dry.out, format!("{listed}{}\n", w::DRY_RUN_SAVED_NOTHING));
    assert!(!f.changes("desk").exists(), "a dry run saves nothing");
    // the console's own words for a font that is not active, which the
    // check no longer says of a font the draft activates
    let not_active = "ROOT/res/mine.ttf is not active";
    let one = f.ok(&["activate", &mine]);
    assert!(!one.out.contains(not_active), "{}", one.out);
    f.ok(&["revert"]);
    let ran = f.ok(&["activate", "--needed"]);
    assert!(ran.out.starts_with(listed), "{}", ran.out);
    assert!(!ran.out.contains(not_active), "{}", ran.out);
    assert!(
        ran.out.contains("ROOT/res/off.ttf is not active"),
        "the check still warns of the font turned off on purpose: {}",
        ran.out
    );
    assert!(
        ran.out
            .contains("draft desk: 1 change to the active resources · "),
        "{}",
        ran.out
    );
    let active = f.ok(&["active"]);
    assert!(
        active
            .out
            .contains("font\tROOT/res/mine.ttf\tactivates on install\tthe draft"),
        "{}",
        active.out
    );
    // nothing is left to activate, and nothing more is saved
    let again = f.ok(&["activate", "--needed"]);
    assert_eq!(
        again.out,
        "Nothing to activate.\nstays off\tfont\tROOT/res/off.ttf\tturned off on purpose in batch.conf\ncannot activate\tfont\tROOT/res/gone.ttf\tnot installed\n"
    );
}

/// `check --fix` runs the fix that `[f]` runs on the problem of fonts that
/// are not active, Activate needed fonts, through the same code, and says
/// what the TUI's message line says. It lists each problem left, as the
/// check lists it, and exits 1 while one is left. The change is one step
/// that `undo` takes back. With nothing left to activate, it changes
/// nothing more.
///
/// References:
/// - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): Fix a problem gains `vtium-config check --fix`.
#[test]
fn check_fix_activates_the_needed_fonts_and_lists_the_problems_left() {
    use vtium_config_core::fontuse::Activated;
    let f = fixture("check-fix");
    script::executable(
        &f.path("vtium"),
        &format!("#!/bin/sh\nexec '{}' \"$@\"\n", console::vtium().display()),
    );
    let (mine, off, gone) = (
        f.arg("res/mine.ttf"),
        f.arg("res/off.ttf"),
        f.arg("res/gone.ttf"),
    );
    std::fs::write(f.path("res/off.ttf"), "a font\n").expect("a font");
    std::fs::write(f.path("etc/batch.conf"), format!("-{off}\n")).expect("a batch file");
    std::fs::write(
        f.path("etc/fonts/monoid.vtfrit"),
        format!("source=file:{mine}\nsource=file:{off}\nsource=file:{gone}\n"),
    )
    .expect("a frit");
    std::fs::write(
        f.path("etc/vtium.conf"),
        format!(
            "font-frits = {}\nfont-name = monoid\n{INSTALLED}",
            f.arg("etc/fonts")
        ),
    )
    .expect("vtium.conf");
    f.desk();
    let said = Activated {
        activated: vec![std::path::PathBuf::from(&mine)],
        turned_off: 1,
        cannot: vec![("gone".to_owned(), w::NOT_INSTALLED.to_owned())],
        home: Vec::new(),
    }
    .message()
    .line;
    let fixed = f.run(&["check", "--fix"]);
    assert_eq!(
        fixed.status, 1,
        "a problem is left: {}{}",
        fixed.out, fixed.err
    );
    assert!(fixed.out.starts_with(&format!("{said}\n")), "{}", fixed.out);
    assert!(
        !fixed.out.contains("ROOT/res/mine.ttf is not active"),
        "{}",
        fixed.out
    );
    assert!(
        fixed.out.contains("ROOT/res/off.ttf is not active"),
        "{}",
        fixed.out
    );
    let active = f.ok(&["active"]);
    assert!(
        active
            .out
            .contains("font\tROOT/res/mine.ttf\tactivates on install\tthe draft"),
        "{}",
        active.out
    );
    // nothing is left that the fix makes, and the problems left stay
    let again = f.run(&["check", "--fix"]);
    assert_eq!(again.status, 1, "{}{}", again.out, again.err);
    assert!(!again.out.contains(&said), "{}", again.out);
    assert!(
        again.out.contains("ROOT/res/off.ttf is not active"),
        "{}",
        again.out
    );
    // the fix is one step, which undo takes back
    let undo = f.ok(&["undo"]);
    assert!(undo.out.starts_with("Undone: "), "{}", undo.out);
    assert!(
        !f.changes("desk").exists(),
        "undo takes the activation back"
    );
}

/// `activate --needed` with every font active says so, takes no path,
/// and belongs to `activate` alone. The flag's old name, `--missing`, is
/// an unknown option, with no alias.
#[test]
fn activate_needed_says_when_every_font_is_active_and_takes_no_path() {
    let f = fixture("missing-none");
    f.desk();
    let ran = f.ok(&["activate", "--needed"]);
    assert_eq!(
        ran.out,
        format!(
            "{}\n",
            vtium_config_core::fontuse::activate::words::ALL_ACTIVE
        )
    );
    let both = f.run(&["activate", "--needed", &f.arg("res/mine.ttf")]);
    assert_eq!(both.status, 2, "{}{}", both.out, both.err);
    assert!(
        both.err
            .contains("activate takes either --needed or the paths of resources, not both"),
        "{}",
        both.err
    );
    let deactivate = f.run(&["deactivate", "--needed"]);
    assert_eq!(deactivate.status, 2, "{}{}", deactivate.out, deactivate.err);
    assert!(
        deactivate
            .err
            .contains("deactivate takes no option --needed"),
        "{}",
        deactivate.err
    );
    let old = f.run(&["activate", "--missing"]);
    assert_eq!(old.status, 2, "{}{}", old.out, old.err);
    assert!(
        old.err.contains("activate takes no option --missing"),
        "{}",
        old.err
    );
    assert!(
        !f.changes("desk").exists(),
        "the refused flag saves nothing"
    );
}

/// `activate` judges a resource by the installed batch file, not by the
/// list of a fresh install. A font of a fresh install that the installed
/// batch file does not list is not active, so `activate` takes it on, and
/// here refuses it because the file is not installed; it never says that
/// the font is already active.
///
/// References:
/// - ADR-1205 D4, "An upgrade activates what the package newly ships": `activate` compares with the installed batch.conf.
#[test]
fn activate_judges_by_the_installed_batch_file_not_the_fresh_list() {
    let f = fixture("installed-not-fresh");
    f.desk();
    std::fs::write(
        f.path("etc/batch.conf"),
        format!("{}\n", f.arg("res/other.ttf")),
    )
    .expect("the batch file");
    let terminus = fresh_fonts().into_iter().next().expect("a fresh font");
    let ran = f.run(&["activate", &terminus]);
    let said = format!("{}{}", ran.out, ran.err);
    assert!(
        !said.contains(vtium_config_core::batch::words::ALREADY_ACTIVE),
        "{said}"
    );
    assert_eq!(ran.status, 1, "{said}");
    assert!(said.contains(&terminus), "{said}");
    let active = f.ok(&["active"]);
    assert!(
        !active.out.contains(&format!("{terminus}\tactive")),
        "{}",
        active.out
    );
}

/// The check of a draft counts each resource the draft activates as
/// active, with `--with-active`, both when vtium-config checks the draft
/// and when `apply` checks the bundle. A draft whose vtium.conf uses a
/// resource it activates itself then installs. The stand-in console here
/// refuses every vtium.conf unless `--with-active` names the font, as the
/// console refuses a look whose shader is not active.
///
/// References:
/// - ADR-1205 D4, "An upgrade activates what the package newly ships": the check of a draft that activates a shader.
#[test]
fn the_check_accepts_a_draft_that_activates_what_its_vtium_conf_uses() {
    let f = fixture("with-active");
    let mine = f.arg("res/mine.ttf");
    let log = f.path("checks.log");
    script::executable(
        &f.path("vtium"),
        &format!(
            "#!/bin/sh\n[ \"$1\" = check-config ] || exit 9\necho \"$@\" >> '{log}'\nprev=\nfor a in \"$@\"; do\n  [ \"$prev\" = --with-active ] && [ \"$a\" = '{mine}' ] && exit 0\n  prev=$a\ndone\necho \"{mine} is not active\" >&2\nexit 1\n",
            log = log.display()
        ),
    );
    f.desk();
    f.ok(&["set", "font-size", "13"]);
    f.ok(&["activate", &mine]);
    let install = f.ok(&["install"]);
    assert!(
        install.out.contains("wrote\tROOT/etc/batch.conf"),
        "{}{}",
        install.out,
        install.err
    );
    assert!(f.listed().contains(&mine), "{:?}", f.batch());
    let checks = std::fs::read_to_string(&log).expect("the checks ran");
    let with = format!("--with-active {mine}");
    assert!(
        checks.lines().filter(|l| l.contains(&with)).count() >= 2,
        "the draft's check and apply's check each pass it:\n{checks}"
    );
}

/// Three draft commands that need the font's family. When the font
/// helper cannot tell them, none may guess from the filename.
#[test]
fn an_unknown_description_stops_each_change_before_it_reaches_the_draft() {
    let f = fixture("description");
    let helper = f.arg("other");
    script::executable(
        &f.path("other"),
        "#!/bin/sh\nprintf '\\003\\000\\000\\000\\003\\000\\000\\000old'\n",
    );
    let fonts = f.arg("etc/fonts");
    let files = f.arg("res");
    let mine = f.arg("res/mine.ttf");
    std::fs::write(
        f.path("etc/vtium.conf"),
        format!("font-frits = {fonts}\nfont-paths = {files}\nfont-name = monoid\n{INSTALLED}"),
    )
    .unwrap();
    std::fs::write(
        f.path("etc/fonts/monoid.vtfrit"),
        format!("source=font:mine\nsource=file:{mine}\n"),
    )
    .unwrap();
    std::fs::write(f.path("etc/batch.conf"), "").unwrap();
    f.desk();
    let draft = f.path("home/config/vtium/drafts/desk.conf");
    let before = std::fs::read(&draft).unwrap();
    for change in [
        &["activate", "--needed"][..],
        &["edit-frit", "monoid", "--text", "vtium-builtin"],
        &["look", "add", "new-look", "--font", "mine"],
    ] {
        let mut args = vec!["--helper", helper.as_str()];
        args.extend_from_slice(change);
        let ran = f.run(&args);
        assert_eq!(ran.status, 1, "{change:?}: {}{}", ran.out, ran.err);
        assert!(
            ran.err
                .contains(&vtium_config_core::words::older_helper("old")),
            "{change:?}: {}{}",
            ran.out,
            ran.err
        );
        assert_eq!(std::fs::read(&draft).unwrap(), before);
        assert!(!f.changes("desk").exists());
    }
}

#[path = "common/font_helper.rs"]
mod font_helper;

/// The first file's name looks like the family. Its helper starts and
/// then stalls. Only the next child describes a file.
fn stalled(first: &str, second: &str, case: &str, command: &[&str]) -> Ran {
    let f = fixture(case);
    let fonts = f.arg("etc/fonts");
    let files = f.arg("res");
    std::fs::write(
        f.path("etc/vtium.conf"),
        format!("font-frits = {fonts}\nfont-paths = {files}\nfont-name = monoid\n{INSTALLED}"),
    )
    .unwrap();
    std::fs::write(f.path("etc/fonts/monoid.vtfrit"), "source=font:Mine\n").unwrap();
    std::fs::write(f.path("etc/batch.conf"), "").unwrap();
    for (file, family) in [("mine", first), ("other", second)] {
        let mut font = vtium_testfont::ttf::test_mono();
        font.family = family.into();
        std::fs::write(f.path(&format!("res/{file}.ttf")), font.build()).unwrap();
    }
    f.desk();
    let helper = f.arg("stall");
    std::os::unix::fs::symlink(font_helper::program(), f.path("stall.real")).unwrap();
    script::executable(
        &f.path("stall"),
        r#"#!/bin/sh
if [ -f "$0.once" ]; then exec "$0.real" "$@"; fi
: > "$0.once"
printf '\027\000\000\000\011\000\000\000\001\000\000\000\001\000\000\000v'
exec sleep 30
"#,
    );
    let mut args = vec!["--helper", helper.as_str()];
    args.extend_from_slice(command);
    let ran = f.run(&args);
    assert!(!f.changes("desk").exists());
    ran
}

#[test]
fn an_unanswered_file_of_another_family_allows_activation() {
    let ran = stalled(
        "Elsewhere",
        "Mine",
        "unrelated",
        &["activate", "--needed", "--dry-run"],
    );
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert!(
        ran.out.contains("ROOT/res/other.ttf") && !ran.out.contains("ROOT/res/mine.ttf"),
        "{}",
        ran.out
    );
}

#[test]
fn an_unanswered_file_of_another_family_allows_a_pick() {
    let ran = stalled(
        "Elsewhere",
        "Mine",
        "unrelated-pick",
        &["look", "add", "my-look", "--font", "Mine", "--dry-run"],
    );
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
}

#[test]
fn an_unanswered_file_can_hide_the_family_or_another_face() {
    for (second, case) in [("Elsewhere", "only"), ("Mine", "possible-style")] {
        let ran = stalled("Mine", second, case, &["activate", "--needed", "--dry-run"]);
        assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
        assert!(
            ran.err.contains("Mine")
                && ran.err.contains("ROOT/res/mine.ttf")
                && ran.err.contains('1'),
            "{}",
            ran.err
        );
    }
}

/// A long list of unanswered files names only the first three.
#[test]
fn an_unanswered_family_names_the_first_files_and_counts_them_all() {
    let f = fixture("unanswered-list");
    let fonts = f.arg("etc/fonts");
    let files = f.arg("res");
    let helper = f.arg("ended");
    std::fs::write(
        f.path("etc/vtium.conf"),
        format!("font-frits = {fonts}\nfont-paths = {files}\nfont-name = monoid\n{INSTALLED}"),
    )
    .unwrap();
    std::fs::write(f.path("etc/fonts/monoid.vtfrit"), "source=font:Absent\n").unwrap();
    for name in ["a.ttf", "b.ttf", "z.ttf"] {
        std::fs::write(f.path(&format!("res/{name}")), "font").unwrap();
    }
    script::executable(
        &f.path("ended"),
        "#!/bin/sh\nprintf '\\027\\000\\000\\000\\011\\000\\000\\000\\001\\000\\000\\000\\001\\000\\000\\000v'\ndd bs=1 count=1 >/dev/null 2>&1\n",
    );
    f.desk();
    let ran = f.run(&["--helper", &helper, "activate", "--needed"]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    for text in [
        "vtium-config: cannot choose Absent.",
        "5 files",
        "a.ttf",
        "b.ttf",
        "mine.ttf",
    ] {
        assert!(ran.err.contains(text), "{text}: {}", ran.err);
    }
    assert!(
        !ran.err.contains("z.ttf") && !ran.err.contains("other.ttf"),
        "{}",
        ran.err
    );
    assert!(!f.changes("desk").exists());
}
