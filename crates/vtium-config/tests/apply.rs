//! `apply DIR` and the draft it installs (ADR-1201 D5, D8), in a temporary
//! directory standing in for `/etc/vtium` through the tool's path options,
//! never as root. The edited vtium.conf, both its parts, is judged by the
//! console's own `vtium check-config`, the binary this workspace builds.

#[path = "common/home.rs"]
mod home;
#[path = "common/pty.rs"]
mod pty;

use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use vtium_config::apply::{
    Route, Targets, invoking_tool, invoking_user, owner_trusted, route, save_argv, trusted_owners,
    write_draft,
};

#[path = "common/console.rs"]
mod console;
use console::vtium;
use vtium_config::draft::{Accepts, FileEdit, Plan, Removal};
use vtium_config_core::apply::words as aw;

/// A fixture: a configuration directory with `conf` as vtium.conf, a
/// frits directory, and a drafts directory, all of the test's own.
struct Fixture {
    root: PathBuf,
    targets: Targets,
}

fn fixture(name: &str, conf: Option<&str>) -> Fixture {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("apply")
        .join(name);
    if root.exists() {
        let _ = std::fs::set_permissions(root.join("etc"), std::fs::Permissions::from_mode(0o755));
        std::fs::remove_dir_all(&root).expect("a fresh fixture");
    }
    let etc = root.join("etc");
    let fonts = etc.join("fonts");
    std::fs::create_dir_all(&fonts).expect("the fixture");
    std::fs::write(fonts.join("tiny.vtfrit"), "source=builtin:unscii-8\n").expect("a frit");
    // the runtime folder where apply, run as the user, makes the private
    // folder for its check's copies of the draft's frits
    std::fs::create_dir(root.join("run")).expect("the runtime folder");
    std::fs::set_permissions(root.join("run"), std::fs::Permissions::from_mode(0o700))
        .expect("the runtime folder's mode");
    if let Some(conf) = conf {
        std::fs::write(etc.join("vtium.conf"), conf).expect("vtium.conf");
    }
    Fixture {
        targets: Targets {
            configdir: etc,
            frits: Ok(fonts),
            vtium: vtium().into(),
        },
        root,
    }
}

impl Fixture {
    /// The fixture's frits directory.
    fn fonts(&self) -> PathBuf {
        self.targets.configdir.join("fonts")
    }

    fn conf_path(&self) -> PathBuf {
        self.targets.configdir.join("vtium.conf")
    }

    fn conf(&self) -> String {
        std::fs::read_to_string(self.conf_path()).expect("vtium.conf")
    }

    /// A draft of `plan` under the fixture's drafts directory.
    fn draft(&self, plan: &Plan) -> PathBuf {
        write_draft(&self.root.join("drafts"), plan, &self.targets).expect("the draft")
    }

    /// `vtium-config apply DIR` with the fixture's path options.
    fn apply(&self, draft: &Path) -> (i32, String, String) {
        self.apply_with(draft, &[])
    }

    /// The command `vtium-config apply DIR` with the fixture's path
    /// options, and `env` set in its environment.
    fn apply_command(&self, draft: &Path, env: &[(&str, &Path)]) -> std::process::Command {
        let mut c = home::command(env!("CARGO_BIN_EXE_vtium-config"));
        c.args(self.targets.options())
            .arg("apply")
            .arg(draft)
            .env("XDG_RUNTIME_DIR", self.root.join("run"))
            .envs(env.iter().copied());
        c
    }

    /// `apply` with `env` set in its environment.
    fn apply_with(&self, draft: &Path, env: &[(&str, &Path)]) -> (i32, String, String) {
        let out = self
            .apply_command(draft, env)
            .output()
            .expect("the binary runs");
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    /// The plan that replaces vtium.conf with `new`.
    fn conf_plan(&self, new: &str) -> Plan {
        Plan {
            after: Default::default(),
            files: vec![FileEdit {
                path: self.conf_path(),
                old: std::fs::read_to_string(self.conf_path()).ok(),
                new: new.to_owned(),
            }],
            removals: Vec::new(),
            system_fonts: Vec::new(),
            accepts: Accepts::Nothing,
            reviewed: None,
            away: false,
        }
    }
}

/// The shipped example, with the fixture's frits directory set so the
/// check finds its frits.
fn example(fonts: &Path) -> String {
    vtium_settings::edit_conf(
        vtium_settings::EXAMPLE,
        &[vtium_settings::Edit::Set(
            "font-frits",
            fonts.to_str().expect("a path"),
        )],
    )
    .expect("the edit")
}

/// The console the tests check with is the one cargo builds from the
/// current sources, never a binary an earlier build left in the profile
/// directory (vtium/vtium#357). Cargo is the judge: asked to build the
/// console again into the tests' own directory, it reports the binary at
/// the path the tests run, and fresh, so there is nothing newer to build.
/// A run that names its console in `VTIUM_TEST_CONSOLE` builds none, so
/// there is nothing to check.
#[test]
fn the_console_the_tests_run_is_built_from_the_current_sources() {
    if vtium_config::places::given(console::TEST_CONSOLE).is_some() {
        eprintln!("skipped: {} names the console", console::TEST_CONSOLE);
        return;
    }
    let run = vtium();
    let out = std::process::Command::new(env!("CARGO"))
        .args([
            "build",
            "-q",
            "-p",
            "vtium",
            "--bin",
            "vtium",
            "--message-format=json",
            "--target-dir",
        ])
        .arg(console::own_target())
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .output()
        .expect("cargo runs");
    assert!(out.status.success(), "the console builds");
    let json = String::from_utf8(out.stdout).expect("cargo's messages are UTF-8");
    let path = run.to_str().expect("a UTF-8 target directory");
    let artifact = json
        .lines()
        .find(|l| l.contains(&format!("\"executable\":\"{path}\"")))
        .unwrap_or_else(|| panic!("cargo builds no console at {path}: {json}"));
    assert!(
        artifact.contains("\"fresh\":true"),
        "cargo had to rebuild the console the tests ran: {artifact}"
    );
}

#[test]
fn a_new_font_size_installs_with_one_line_changed_and_the_old_file_kept() {
    let f = fixture("one-line", None);
    let before = example(&f.fonts());
    std::fs::write(f.conf_path(), &before).expect("vtium.conf");
    let after = vtium_settings::edit_conf(&before, &[vtium_settings::Edit::Set("font-size", "12")])
        .expect("the edit");
    let draft = f.draft(&f.conf_plan(&after));
    let (status, out, err) = f.apply(&draft);
    assert_eq!(status, 0, "{out}{err}");
    assert_eq!(out, format!("wrote\t{}\n", f.conf_path().display()));
    assert_eq!(f.conf(), after);
    let lines = vtium_config::draft::changes(&before, &f.conf());
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0].old, None);
    assert_eq!(lines[0].new.as_deref(), Some("font-size=12"));
    assert_eq!(
        std::fs::read_to_string(f.targets.configdir.join("vtium.conf.bak")).expect("the old file"),
        before
    );
    assert_eq!(
        std::fs::metadata(f.conf_path())
            .expect("its mode")
            .permissions()
            .mode()
            & 0o777,
        0o644
    );
    // the draft stays, so it can be applied again
    assert!(draft.join("vtium.conf").is_file());
}

#[test]
fn a_draft_whose_target_changed_since_is_refused_with_nothing_written() {
    let f = fixture("changed", Some("font-size=10\n"));
    let draft = f.draft(&f.conf_plan("font-size=12\n"));
    std::fs::write(f.conf_path(), "font-size=11\n").expect("an edit by hand meanwhile");
    let (status, out, err) = f.apply(&draft);
    assert_eq!(status, 1, "{out}{err}");
    assert!(
        err.contains(vtium_config_core::apply::words::CHANGED),
        "{err}"
    );
    assert!(err.contains(&f.conf_path().display().to_string()), "{err}");
    // install reads apply's words to choose its exit code: 3, file changed
    assert_eq!(
        vtium_config::drafts::classify(&err, true).code(),
        3,
        "{err}"
    );
    assert_eq!(f.conf(), "font-size=11\n");
    assert!(!f.targets.configdir.join("vtium.conf.bak").exists());
}

/// `apply` never checks a draft with a host program named vtium in a
/// test: the test build refuses it, and nothing is written. The vtium
/// here is a link to the host's `true`, which would pass any draft.
#[test]
fn apply_never_checks_with_a_host_program_named_vtium() {
    let mut f = fixture("host-vtium", Some("font-size=10\n"));
    let host = f.root.join("vtium");
    std::os::unix::fs::symlink("/bin/true", &host).expect("the link");
    f.targets.vtium = host.into();
    let draft = f.draft(&f.conf_plan("font-size=12\n"));
    let (status, out, err) = f.apply(&draft);
    assert_ne!(status, 0, "{out}{err}");
    assert_eq!(f.conf(), "font-size=10\n");
}

#[test]
fn a_file_that_fails_its_check_stops_the_apply_before_anything_is_written() {
    let f = fixture("check", Some("font-size=10\n"));
    let frit = f.fonts().join("made.vtfrit");
    let plan = Plan {
        after: Default::default(),
        files: vec![
            FileEdit {
                path: frit.clone(),
                old: None,
                new: "source=builtin:unifont\n".to_owned(),
            },
            FileEdit {
                path: f.conf_path(),
                old: Some("font-size=10\n".into()),
                new: "font-size=lots\n".into(),
            },
        ],
        removals: Vec::new(),
        system_fonts: Vec::new(),
        accepts: Accepts::Nothing,
        reviewed: None,
        away: false,
    };
    let draft = f.draft(&plan);
    let (status, out, err) = f.apply(&draft);
    assert_eq!(status, 1, "{out}{err}");
    assert!(
        err.contains("vtium.conf line 1") && err.contains("font-size"),
        "{err}"
    );
    // The message names the draft's directory, which is under the
    // fixture's root, and the root's path holds whatever the build path
    // holds, such as a worktree named vtium-vt-slots. The planted value
    // is looked for in the message with that path taken out.
    let outside_the_paths = err.replace(&f.root.display().to_string(), "ROOT");
    assert!(
        !outside_the_paths.contains("lots"),
        "root quotes nothing it read for the user: {err}"
    );
    assert_eq!(f.conf(), "font-size=10\n");
    assert!(!frit.exists(), "nothing is written when any file fails");
}

// ADR-1403 D8, its note of 2026-11-28: after Save anyway, the bundle
// records the yes, and apply installs the file the console's check
// refuses; a bundle that accepts only a missing route still refuses it
#[test]
fn a_bundle_that_accepts_every_problem_installs_a_file_the_check_refuses() {
    let f = fixture("anyway", Some("font-size=10\n"));
    let plan = |accepts| Plan {
        system_fonts: Vec::new(),
        accepts,
        ..f.conf_plan("font-size=lots\n")
    };
    let (status, out, err) = f.apply(&f.draft(&plan(Accepts::NoRoute)));
    assert_eq!(status, 1, "{out}{err}");
    assert_eq!(f.conf(), "font-size=10\n");
    let (status, out, err) = f.apply(&f.draft(&plan(Accepts::Problems)));
    assert_eq!(status, 0, "{out}{err}");
    assert_eq!(f.conf(), "font-size=lots\n");
    assert!(
        out.contains("vtium.conf line 1: vtium check-config refused the key font-size"),
        "{out}"
    );
    assert!(
        out.contains(vtium_config::apply::words::ACCEPTED_PROBLEMS),
        "{out}"
    );
    let outside_the_paths = format!("{out}{err}").replace(&f.root.display().to_string(), "ROOT");
    assert!(
        !outside_the_paths.contains("lots"),
        "root quotes nothing it read for the user: {out}{err}"
    );
    assert_eq!(
        std::fs::read_to_string(f.targets.configdir.join("vtium.conf.bak")).expect("the old file"),
        "font-size=10\n"
    );
}

// The UI spec's every screen rule 19, and docs/configure.md's promise
// that a sudo rule may allow exactly `apply DIR`: apply asks nothing, even
// at a terminal, and runs no editor, since it runs as root. It refuses a
// bundle the check refuses, and names `vtium-config install`, which asks
// the question as the person who runs it.
#[test]
fn apply_at_a_terminal_asks_nothing_and_runs_no_editor() {
    let f = fixture("at-a-terminal", Some("font-size=10\n"));
    let draft = f.draft(&f.conf_plan("font-size=lots\n"));
    let ran_editor = f.root.join("the editor ran");
    let editor = f.root.join("editor");
    std::fs::write(
        &editor,
        format!(
            "#!/bin/sh\ntouch '{}'\necho font-size=11 > \"$1\"\n",
            ran_editor.display()
        ),
    )
    .expect("the editor");
    std::fs::set_permissions(&editor, std::fs::Permissions::from_mode(0o755))
        .expect("the editor's mode");
    let c = f.apply_command(&draft, &[("VISUAL", &editor), ("EDITOR", &editor)]);
    let ran = pty::run(c, "e\ny\n", pty::Stdout::Terminal);
    let said = &ran.terminal;
    assert_eq!(ran.status, 1, "{said}");
    assert!(!said.contains("[y/N/p/e]"), "{said}");
    assert!(!ran_editor.exists(), "{said}");
    assert_eq!(f.conf(), "font-size=10\n");
    assert!(said.contains(aw::REFUSED_DRAFT_LIST), "{said}");
    assert!(said.contains(aw::INSTALL_ANYWAY_ASKS), "{said}");
}

// ADR-1403 D3: the check reads both parts of the draft's vtium.conf, so
// an error in its sections refuses it as one in its keys does
#[test]
fn a_vtium_conf_whose_sections_hold_errors_is_refused() {
    let old = format!("font-frits={}\n", fixture_fonts("heads"));
    let f = fixture("heads", Some(&old));
    let draft = f.draft(&f.conf_plan(&format!("{old}[display-group desk]\n")));
    let (status, out, err) = f.apply(&draft);
    assert_eq!(status, 1, "{out}{err}");
    assert!(
        err.contains(vtium_config_core::apply::words::REFUSED_DRAFT),
        "{err}"
    );
    assert_eq!(f.conf(), old);
}

fn fixture_fonts(name: &str) -> String {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("apply")
        .join(name)
        .join("etc/fonts")
        .display()
        .to_string()
}

/// A draft that changes vtium.conf's font-frits and also writes or
/// removes a frit is refused before anything is written: its frits would
/// go to the directory font-frits named before it.
#[test]
fn a_draft_that_moves_the_frits_and_changes_a_frit_is_refused() {
    let f = fixture("move-frits", None);
    let fonts = f.root.join("etc/fonts");
    let mut plan = f.conf_plan("font-frits=/srv/frits\n");
    plan.files.push(FileEdit {
        path: fonts.join("made.vtfrit"),
        old: None,
        new: "source=builtin:unifont\n".to_owned(),
    });
    let (status, out, err) = f.apply(&f.draft(&plan));
    assert_eq!(status, 1, "{out}{err}");
    assert!(err.contains("font-frits"), "{err}");
    assert!(!f.conf_path().exists(), "nothing written");
    assert!(!fonts.join("made.vtfrit").exists(), "nothing written");
    let mut plan = f.conf_plan("font-frits=/srv/frits\n");
    plan.removals.push(Removal {
        path: fonts.join("tiny.vtfrit"),
        old: std::fs::read(fonts.join("tiny.vtfrit")).expect("the frit"),
    });
    let (status, out, err) = f.apply(&f.draft(&plan));
    assert_eq!(status, 1, "{out}{err}");
    assert!(err.contains("font-frits"), "{err}");
    assert!(fonts.join("tiny.vtfrit").exists(), "nothing removed");
}

/// With no frits' directory, as when vtium.conf's font-frits is relative,
/// `apply` run as `sudo` runs it, with no `--frits`, refuses a draft that
/// writes a frit, naming vtium.conf and the key, and writes nothing.
#[test]
fn a_draft_with_a_frit_and_no_frits_directory_is_refused() {
    let f = fixture("no-frits-dir", Some("font-frits=fonts\n"));
    let fonts = f.fonts();
    let plan = Plan {
        after: Default::default(),
        files: vec![FileEdit {
            path: fonts.join("made.vtfrit"),
            old: None,
            new: "source=builtin:unifont\n".to_owned(),
        }],
        removals: Vec::new(),
        system_fonts: Vec::new(),
        accepts: Accepts::Nothing,
        reviewed: None,
        away: false,
    };
    let draft = f.draft(&plan);
    let mut bare = f.targets.clone();
    bare.frits = Err("no directory".to_owned());
    assert!(
        !bare.options().iter().any(|o| o == "--frits"),
        "{:?}",
        bare.options()
    );
    // run beside the fixture's fonts, where a relative font-frits would land
    let out = home::command(env!("CARGO_BIN_EXE_vtium-config"))
        .args(bare.options())
        .arg("apply")
        .arg(&draft)
        .current_dir(&f.targets.configdir)
        .output()
        .expect("the binary runs");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(
        err.contains("vtium.conf") && err.contains("font-frits"),
        "{err}"
    );
    assert!(!fonts.join("made.vtfrit").exists(), "nothing written");
}

// ADR-1403 D3, D4: a vtium.conf whose sections give a head a look is
// checked and installed whole, as one file
#[test]
fn a_vtium_conf_with_sections_installs_as_one_file() {
    let f = fixture(
        "both",
        Some(&format!("font-frits={}\n", fixture_fonts("both"))),
    );
    let conf = format!(
        "font-frits={}\nversion = 1\n[look small]\nfont-name = tiny\n[display-group desk]\nlook = small\n[rules]\ndisplay * -> desk\ninput * -> desk\n",
        fixture_fonts("both")
    );
    let draft = f.draft(&f.conf_plan(&conf));
    let (status, out, err) = f.apply(&draft);
    assert_eq!(status, 0, "{out}{err}");
    assert_eq!(out, format!("wrote\t{}\n", f.conf_path().display()));
    assert_eq!(f.conf(), conf);
}

#[test]
fn a_write_that_fails_before_its_rename_leaves_the_old_file_whole() {
    let f = fixture("readonly", Some("font-size=10\n"));
    let draft = f.draft(&f.conf_plan("font-size=12\n"));
    std::fs::set_permissions(&f.targets.configdir, std::fs::Permissions::from_mode(0o555))
        .expect("read-only");
    let (status, out, err) = f.apply(&draft);
    std::fs::set_permissions(&f.targets.configdir, std::fs::Permissions::from_mode(0o755))
        .expect("writable");
    assert_eq!(status, 1, "{out}{err}");
    assert!(
        out.starts_with(&format!("failed\t{}\t", f.conf_path().display())),
        "{out}"
    );
    assert_eq!(f.conf(), "font-size=10\n");
    let left: Vec<_> = std::fs::read_dir(&f.targets.configdir)
        .expect("the directory")
        .map(|e| e.expect("an entry").file_name())
        .collect();
    assert_eq!(
        left.len(),
        2,
        "vtium.conf and fonts, nothing half written: {left:?}"
    );
}

#[test]
fn a_draft_holding_a_link_or_a_file_it_does_not_know_is_refused() {
    let f = fixture("symbolic", Some("font-size=10\n"));
    let draft = f.draft(&f.conf_plan("font-size=12\n"));
    // a valid vtium.conf of the user's own outside the draft, so only the
    // refusal to follow a link stops it
    let elsewhere = f.root.join("elsewhere.conf");
    std::fs::write(&elsewhere, "font-size=12\n").expect("the file");
    let file = draft.join("vtium.conf");
    std::fs::remove_file(&file).expect("the draft's file");
    std::os::unix::fs::symlink(&elsewhere, &file).expect("a link");
    let (status, out, err) = f.apply(&draft);
    assert_eq!(status, 1, "{out}{err}");
    assert!(err.contains("vtium.conf") && err.contains("link"), "{err}");
    assert!(out.is_empty(), "nothing is written: {out}");
    assert_eq!(f.conf(), "font-size=10\n");

    let draft = f.draft(&f.conf_plan("font-size=12\n"));
    let manifest = draft.join("MANIFEST");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(&manifest, text.replace("vtium.conf", "../../evil")).expect("a bad name");
    let (status, out, err) = f.apply(&draft);
    assert_eq!(status, 1, "{out}{err}");
    assert!(err.contains("MANIFEST line 1"), "{err}");
    assert!(
        !err.contains("evil"),
        "root quotes nothing it read for the user: {err}"
    );
    assert_eq!(f.conf(), "font-size=10\n");
}

#[test]
fn a_draft_file_past_its_bound_is_refused() {
    let f = fixture("large", Some("font-size=10\n"));
    let big = format!("font-size=12\n{}", "#\n".repeat(600_000));
    let draft = f.draft(&f.conf_plan(&big));
    let (status, out, err) = f.apply(&draft);
    assert_eq!(status, 1, "{out}{err}");
    assert!(err.contains("larger than"), "{err}");
    assert_eq!(f.conf(), "font-size=10\n");
}

/// A frit that vtium.conf's font-name names, at its top level or in a
/// look's section, is never removed, so a hand-made or stale draft cannot
/// take the font a console draws; and nothing is removed. apply refuses
/// the removal in its own words, which name the setting, and the look and
/// its line, before the console's check, which would refuse it only as a
/// font-name that names no font.
#[test]
fn a_frit_a_font_name_of_vtium_conf_names_is_not_removed() {
    // font-frits names the fixture's frits' directory, so the console's
    // check finds the frits there
    let conf = format!(
        "font-name=tiny\nfont-frits={}\nversion = 1\n[look big]\nfont-name = desk\n[display-group desk]\nlook = big\n[rules]\ndisplay * -> desk\n",
        fixture_fonts("named-frit")
    );
    let f = fixture("named-frit", Some(&conf));
    let fonts = f.fonts();
    std::fs::write(fonts.join("desk.vtfrit"), "source=builtin:unifont\n").expect("a frit");
    std::fs::write(fonts.join("spare.vtfrit"), "source=builtin:unifont\n").expect("a frit");
    let removal = |name: &str| Plan {
        after: Default::default(),
        files: Vec::new(),
        removals: vec![Removal {
            path: fonts.join(format!("{name}.vtfrit")),
            old: std::fs::read(fonts.join(format!("{name}.vtfrit"))).expect("the frit"),
        }],
        system_fonts: Vec::new(),
        accepts: Accepts::Nothing,
        reviewed: None,
        away: false,
    };
    for (name, says) in [
        ("tiny", aw::named_at_top("font-name")),
        ("desk", aw::named_in_look("font-name", "big", 5)),
    ] {
        let says = aw::not_removed(fonts.join(format!("{name}.vtfrit")).display(), &says);
        let (status, out, err) = f.apply(&f.draft(&removal(name)));
        assert_eq!(status, 1, "{name}: {out}{err}");
        assert!(err.contains(&says), "{name}: {err}");
        assert!(!err.contains("check-config"), "{name}: {err}");
        assert!(fonts.join(format!("{name}.vtfrit")).exists(), "{name} kept");
        assert!(!fonts.join(format!("{name}.vtfrit.bak")).exists(), "{name}");
    }
    let (status, out, err) = f.apply(&f.draft(&removal("spare")));
    assert_eq!(status, 0, "{out}{err}");
    assert!(!fonts.join("spare.vtfrit").exists());
}

#[test]
fn apply_takes_one_draft() {
    let f = fixture("usage", None);
    let out = home::command(env!("CARGO_BIN_EXE_vtium-config"))
        .args(f.targets.options())
        .arg("apply")
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn the_privileged_step_is_sudo_vtium_config_apply_dir_and_nothing_else() {
    let draft = PathBuf::from("/home/me/.local/state/vtium/drafts/1 2;rm -rf");
    let program = Path::new("/usr/bin/vtium-config");
    let f = fixture("argv", None);
    let sudo = save_argv(&Route::Sudo("sudo".into()), program, &f.targets, &draft);
    let want: Vec<OsString> = vec![
        "sudo".into(),
        program.into(),
        "apply".into(),
        draft.clone().into(),
    ];
    assert_eq!(sudo, want);
    assert!(
        sudo.iter().all(|a| !a.to_string_lossy().starts_with('-')),
        "no option reaches root: {sudo:?}"
    );
    // directories not the system's install as the user, with their options
    let user = save_argv(&Route::User, program, &f.targets, &draft);
    let mut want: Vec<OsString> = vec![program.into()];
    want.extend(f.targets.options());
    want.extend(["apply".into(), draft.clone().into()]);
    assert_eq!(user, want);
}

#[test]
fn only_the_system_s_directories_are_installed_through_sudo() {
    let f = fixture("route", None);
    let system = Targets {
        configdir: PathBuf::from("/etc/vtium"),
        frits: vtium_config::switch::frits_dir(Path::new("/etc/vtium")),
        vtium: vtium_config::apply::VTIUM.into(),
    };
    let sudo: OsString = "sudo".into();
    assert_eq!(route(&system, &sudo), Route::Sudo(sudo.clone()));
    assert_eq!(route(&f.targets, &sudo), Route::User);
    // the system's directories with another console to check with still
    // need root, and sudo's step checks with its own
    let other = Targets {
        vtium: "/opt/vtium".into(),
        ..system.clone()
    };
    assert_eq!(route(&other, &sudo), Route::Sudo(sudo.clone()));
}

#[test]
fn a_draft_file_hard_linked_elsewhere_is_refused_and_nothing_is_quoted() {
    let f = fixture("second-name", Some("font-size=10\n"));
    let draft = f.draft(&f.conf_plan("font-size=12\n"));
    // a file of the user's own outside the draft, linked in by a second name
    let elsewhere = f.root.join("elsewhere.conf");
    // a valid file, so only the second name refuses it
    std::fs::write(&elsewhere, "font-size=12 # SECRET-TOKEN-7731\n").expect("the file");
    let file = draft.join("vtium.conf");
    std::fs::remove_file(&file).expect("the draft's file");
    std::fs::hard_link(&elsewhere, &file).expect("a hard link");
    let (status, out, err) = f.apply(&draft);
    assert_eq!(status, 1, "{out}{err}");
    assert!(
        err.contains("vtium.conf") && err.contains("hard link"),
        "{err}"
    );
    assert!(!format!("{out}{err}").contains("SECRET"), "{out}{err}");
    assert_eq!(f.conf(), "font-size=10\n");
}

#[test]
fn the_owners_a_draft_may_have_are_root_and_the_user_sudo_ran_for() {
    assert_eq!(trusted_owners(0, Some(1000)), [0, 1000]);
    assert_eq!(trusted_owners(0, None), [0]);
    // run as a user, the user's own files, whatever SUDO_UID says
    assert_eq!(trusted_owners(1000, Some(5)), [0, 1000]);
    assert_eq!(trusted_owners(1000, None), [0, 1000]);
}

/// The commands root's step prints for later go through the tool that
/// ran `apply`, which its own variable names, and through none when root
/// ran it or when the variables disagree.
#[test]
fn the_route_printed_for_later_is_the_tool_that_ran_apply() {
    let env = |pairs: &'static [(&'static str, &'static str)]| {
        move |k: &str| {
            pairs
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| (*v).to_owned())
        }
    };
    assert_eq!(invoking_tool(env(&[("SUDO_UID", "1000")])), Some("sudo"));
    assert_eq!(
        invoking_tool(env(&[("PKEXEC_UID", "1000")])),
        Some("pkexec")
    );
    assert_eq!(invoking_tool(env(&[("DOAS_USER", "alice")])), Some("doas"));
    assert_eq!(invoking_tool(env(&[])), None);
    assert_eq!(
        invoking_tool(env(&[("SUDO_UID", "1000"), ("DOAS_USER", "alice")])),
        None
    );
}

#[test]
fn the_user_a_draft_belongs_to_comes_from_sudo_pkexec_or_doas() {
    let env = |pairs: &'static [(&'static str, &'static str)]| {
        move |k: &str| {
            pairs
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| (*v).to_owned())
        }
    };
    let users = |name: &str| (name == "alice").then_some(1001);
    assert_eq!(
        invoking_user(env(&[("SUDO_UID", "1000")]), users),
        Ok(Some(1000))
    );
    assert_eq!(
        invoking_user(env(&[("PKEXEC_UID", "1002")]), users),
        Ok(Some(1002))
    );
    assert_eq!(
        invoking_user(env(&[("DOAS_USER", "alice")]), users),
        Ok(Some(1001))
    );
    assert_eq!(
        invoking_user(env(&[("DOAS_USER", "mallory")]), users),
        Ok(None)
    );
    assert_eq!(invoking_user(env(&[("SUDO_UID", "lots")]), users), Ok(None));
    assert_eq!(invoking_user(env(&[]), users), Ok(None));
    // each tool sets its own variable, so a second one was kept or forged:
    // doas with keepenv keeps a SUDO_UID the user set, which must not win
    for (pairs, named) in [
        (
            &[("SUDO_UID", "1000"), ("DOAS_USER", "alice")][..],
            &["SUDO_UID", "DOAS_USER"][..],
        ),
        (
            &[("SUDO_UID", "1000"), ("PKEXEC_UID", "1002")],
            &["SUDO_UID", "PKEXEC_UID"],
        ),
        (
            &[("PKEXEC_UID", "1002"), ("DOAS_USER", "alice")],
            &["PKEXEC_UID", "DOAS_USER"],
        ),
        (
            &[
                ("SUDO_UID", "1000"),
                ("PKEXEC_UID", "2"),
                ("DOAS_USER", "alice"),
            ],
            &["SUDO_UID", "PKEXEC_UID", "DOAS_USER"],
        ),
        // set but unreadable still counts as set
        (
            &[("SUDO_UID", "lots"), ("DOAS_USER", "alice")],
            &["SUDO_UID", "DOAS_USER"],
        ),
    ] {
        let why = invoking_user(env(pairs), users).expect_err("more than one is refused");
        for name in named {
            assert!(why.contains(name), "{pairs:?}: {why}");
        }
        let refusal = aw::several_set("\0");
        let (before, after) = refusal.split_once('\0').expect("the names' place");
        assert!(why.starts_with(before) && why.ends_with(after), "{why}");
    }
}

#[test]
fn a_file_of_another_owner_is_refused() {
    assert!(owner_trusted(1000, &[0, 1000]));
    assert!(owner_trusted(0, &[0, 1000]));
    assert!(!owner_trusted(1234, &[0, 1000]));
    assert!(!owner_trusted(1000, &[0]));
}

#[test]
fn the_check_s_copies_never_go_where_tmpdir_points() {
    let f = fixture("tmpdir", Some("font-size=10\n"));
    let theirs = f.root.join("theirs");
    std::fs::create_dir_all(&theirs).expect("a directory of the user's");
    // read-only, so a copy made there fails the apply as well as lands
    std::fs::set_permissions(&theirs, std::fs::Permissions::from_mode(0o555)).expect("read-only");
    let draft = f.draft(&f.conf_plan("font-size=12\n"));
    let (status, out, err) = f.apply_with(&draft, &[("TMPDIR", &theirs)]);
    assert_eq!(status, 0, "{out}{err}");
    assert_eq!(f.conf(), "font-size=12\n");
    let left: Vec<_> = std::fs::read_dir(&theirs).expect("the directory").collect();
    assert!(
        left.is_empty(),
        "nothing lands where TMPDIR points: {left:?}"
    );
}

#[test]
fn a_draft_reached_through_a_link_with_a_trailing_slash_is_refused() {
    let f = fixture("slash", Some("font-size=10\n"));
    let draft = f.draft(&f.conf_plan("font-size=12\n"));
    let link = f.root.join("linked");
    std::os::unix::fs::symlink(&draft, &link).expect("a link to the draft");
    let mut through = link.into_os_string();
    through.push("/");
    let (status, out, err) = f.apply(Path::new(&through));
    assert_eq!(status, 1, "{out}{err}");
    assert_eq!(f.conf(), "font-size=10\n");
    // the draft itself, named with a trailing slash, installs
    let mut direct = draft.into_os_string();
    direct.push("/");
    let (status, out, err) = f.apply(Path::new(&direct));
    assert_eq!(status, 0, "{out}{err}");
    assert_eq!(f.conf(), "font-size=12\n");
}

#[test]
fn a_frit_the_reader_refuses_quotes_nothing_it_holds() {
    let f = fixture("frit-secret", Some("font-size=10\n"));
    let frit = f.fonts().join("leaky.vtfrit");
    let draft = f.draft(&Plan {
        after: Default::default(),
        files: vec![FileEdit {
            path: frit.clone(),
            old: None,
            new: "source=builtin:unscii-8\ncover=SECRET-TOKEN-4242\n".into(),
        }],
        removals: Vec::new(),
        system_fonts: Vec::new(),
        accepts: Accepts::Nothing,
        reviewed: None,
        away: false,
    });
    let (status, out, err) = f.apply(&draft);
    assert_eq!(status, 1, "{out}{err}");
    assert!(err.contains("fonts/leaky.vtfrit line 2"), "{err}");
    assert!(!format!("{out}{err}").contains("SECRET"), "{out}{err}");
    assert!(!frit.exists());
}
