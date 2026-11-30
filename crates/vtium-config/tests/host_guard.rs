//! No test reaches the host's programs that act on the machine. The tests
//! build vtium-config with its test hooks, and in that build each place
//! that starts a program refuses the host's sudo, pkexec, doas, systemctl,
//! vtium and vtium-config, by a bare name or by a path into the system's
//! folders, unless the test names a stand-in for it
//! (`vtium_config_core::host`). Each test here asks one of those places to
//! run a host program that changes nothing, such as `systemctl --version`,
//! and checks that it fails before it starts. One of these tests ran the
//! host's own systemctl once, through the root step, and opened a polkit
//! prompt on the desktop of the person who ran the tests.

#[path = "common/home.rs"]
mod home;

use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::PathBuf;

use vtium_config::drafts::Session;
use vtium_config::places::Paths;
use vtium_config::store::Store;
use vtium_config::vts;

/// The words a test build's refusal says.
const REFUSED: &str = "a test build never runs the host's";

/// The root step after an install, as root, refuses the `systemctl` the
/// build names, `/usr/bin/systemctl`.
#[test]
fn the_root_step_never_runs_the_host_s_systemctl() {
    let ran = vts::run_as_root(&[vts::SYSTEMCTL.into(), "--version".into()]);
    assert_eq!(
        ran.err().map(|e| e.kind()),
        Some(ErrorKind::PermissionDenied)
    );
}

/// The commands `install` runs after sudo's step, such as `sudo systemctl
/// start`, refuse a host program by its bare name.
#[test]
fn the_step_after_an_install_never_runs_a_host_program_by_its_name() {
    let ran = vtium_config::drafts::run_child(&["systemctl".into(), "--version".into()]);
    assert_eq!(
        ran.err().map(|e| e.kind()),
        Some(ErrorKind::PermissionDenied)
    );
}

/// The launcher that releases the TUI's signals, the binary run with
/// `--run-with-signals`, refuses the host's systemctl and exits 127, as
/// for a program that cannot run.
#[test]
fn the_launcher_never_runs_the_host_s_systemctl() {
    let out = home::command(env!("CARGO_BIN_EXE_vtium-config"))
        .arg(vtium_config_tui::port::signals::UNBLOCK_ARG)
        .args(["/usr/bin/systemctl", "--version"])
        .output()
        .expect("the binary runs");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(127), "{err}");
    assert!(err.contains(REFUSED), "{err}");
    assert!(out.stdout.is_empty(), "systemctl printed its version");
}

/// `check FILE` refuses the host's vtium as the console that checks the
/// file.
#[test]
fn check_never_runs_the_host_s_vtium() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("host-guard-check");
    std::fs::create_dir_all(&root).expect("the test's folder");
    let conf = root.join("vtium.conf");
    std::fs::write(&conf, "version = 1\n").expect("a vtium.conf");
    let out = home::command(env!("CARGO_BIN_EXE_vtium-config"))
        .arg("--configdir")
        .arg(&root)
        .args(["--vtium", "/usr/bin/vtium", "check"])
        .arg(&conf)
        .output()
        .expect("the binary runs");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_ne!(out.status.code(), Some(0), "{err}");
    assert!(err.contains(REFUSED), "{err}");
}

/// The check of a draft before Save and `install` refuses the host's
/// vtium, here by its bare name.
#[test]
fn the_check_of_a_draft_never_runs_the_host_s_vtium() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("host-guard-draft");
    let _ = std::fs::remove_dir_all(&root);
    let etc = root.join("etc");
    std::fs::create_dir_all(&etc).expect("the test's folder");
    let paths = Paths {
        configdir: etc,
        frits: Err("no font sets on this machine".to_owned()),
        drafts: root.join("bundles"),
        sudo: "sudo".into(),
        vtium: "vtium".into(),
        helper: vtium_config::specimen::Helper::at(root.join("no-helper")),
        sys: root.join("sys"),
    };
    let session = Session {
        store: Store {
            config: root.join("config"),
            state: root.join("state"),
        },
        paths: &paths,
    };
    let (name, text) = session.current().expect("a draft");
    let checked = session.check(&name, &text, std::path::Path::new("vtium.conf"));
    let why = checked
        .err()
        .map(|f| f.text().to_owned())
        .unwrap_or_default();
    assert!(why.contains(REFUSED), "{why}");
}

/// The words of the refusal name the program, so a test that forgot its
/// stand-in says which one.
#[test]
fn the_refusal_names_the_program() {
    let e = vtium_config_core::host::argv(&[OsString::from("/usr/bin/sudo"), "-n".into()])
        .expect_err("the host's sudo");
    assert!(e.to_string().contains("/usr/bin/sudo"), "{e}");
}
