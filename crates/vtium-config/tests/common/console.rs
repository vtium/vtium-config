//! The console binary, which `apply` checks configuration files with: the
//! one that `VTIUM_TEST_CONSOLE` names, or the one this workspace builds.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use vtium_config::places::given;

/// The variable that names the console the tests run, by its absolute
/// path.
pub const TEST_CONSOLE: &str = "VTIUM_TEST_CONSOLE";

/// The console binary the tests run. It is the same for every call.
pub fn vtium() -> PathBuf {
    static CONSOLE: OnceLock<PathBuf> = OnceLock::new();
    CONSOLE
        .get_or_init(|| {
            let Some(console) = given(TEST_CONSOLE) else {
                return built();
            };
            assert!(
                console.is_absolute() && console.is_file(),
                "{TEST_CONSOLE} must name a program by its absolute path, and it names {}",
                console.display()
            );
            console
        })
        .clone()
}

/// The target directory the tests build the console into, their own:
/// `vtium-config-console` beside the profile directory this test binary
/// runs from. The running cargo holds the lock of its own build directory,
/// so the tests cannot build the console there.
pub fn own_target() -> PathBuf {
    let exe = std::env::current_exe().expect("the test knows its own path");
    // The test binary is <target>/<profile>/deps/<name>.
    exe.ancestors()
        .nth(3)
        .expect("the test runs from a cargo target directory")
        .join("vtium-config-console")
}

/// The console of this workspace, built from the current sources with
/// cargo into [`own_target`]. cargo rebuilds whatever changed since the
/// last build, so the tests never run a console built from older sources,
/// such as a `target/debug/vtium` left from an earlier build
/// (vtium/vtium#357). Cargo's lock on the directory makes test binaries
/// that run at once build it one after another.
fn built() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let own = own_target();
    let status = Command::new(env!("CARGO"))
        .args([
            "build",
            "-q",
            "-p",
            "vtium",
            "--bin",
            "vtium",
            "--target-dir",
        ])
        .arg(&own)
        .current_dir(&root)
        .status()
        .expect("cargo runs");
    assert!(status.success(), "the console builds");
    own.join("debug/vtium")
}
