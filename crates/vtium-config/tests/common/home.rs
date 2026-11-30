//! A home and a machine of the tests' own: every test that runs
//! vtium-config's binary starts it through [`command`], which points
//! `HOME` and its `XDG_` folders at a directory under the test target's
//! temporary directory, so no test reads or writes the real user's drafts
//! or cache, and points the folders the test build reads in place of this
//! machine's `/usr/share/fonts` and the others at an empty `machine`
//! folder beside it, so no test finds this machine's fonts. A test that
//! needs a store or a machine of its own sets these again after.

use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::Command;

/// The variables [`command`] sets, each to a directory of the tests' own.
pub fn vars() -> [(&'static str, PathBuf); 6] {
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let home = tmp.join("home");
    [
        ("XDG_CONFIG_HOME", home.join(".config")),
        ("XDG_STATE_HOME", home.join(".local/state")),
        ("XDG_CACHE_HOME", home.join(".cache")),
        ("XDG_DATA_HOME", home.join(".local/share")),
        ("HOME", home),
        (vtium_config_core::places::SYSTEM_ROOT, tmp.join("machine")),
    ]
}

/// `program`, to run with the tests' own home.
pub fn command(program: impl AsRef<OsStr>) -> Command {
    let mut c = Command::new(program);
    c.envs(vars());
    c
}
