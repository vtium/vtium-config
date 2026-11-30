//! The font helper the tests start: its own program, `vtium-font-helper`,
//! which vtium-config finds beside its binary, as a package installs both.
//! cargo builds it beside vtium-config's binary when the run builds the
//! package vtium-font-helper too, as a run of the workspace does.

use std::path::{Path, PathBuf};

/// `vtium-font-helper` beside the vtium-config binary the tests run, where
/// vtium-config looks for it. A run that did not build it fails here with
/// what to build, not at the first request.
pub fn program() -> PathBuf {
    let helper = Path::new(env!("CARGO_BIN_EXE_vtium-config"))
        .with_file_name(vtium_config::places::FONT_HELPER);
    assert!(
        helper.is_file(),
        "{} is not built: run the tests with -p vtium-font-helper too, or over the workspace",
        helper.display()
    );
    helper
}
