//! The font helper the tests start: the program that
//! `VTIUM_TEST_FONT_HELPER` names, or `vtium-font-helper` beside
//! vtium-config's binary, where a package installs both. `make programs`
//! builds it there from the vtium that this workspace pins.

use std::path::{Path, PathBuf};

use vtium_config::places::{FONT_HELPER, TEST_FONT_HELPER, given};

/// The font helper the tests start, by its absolute path. vtium-config's
/// binary starts the same one, because its test build reads
/// [`TEST_FONT_HELPER`] too. A run that has none fails here with what to
/// do, not at the first request.
pub fn program() -> PathBuf {
    if let Some(helper) = given(TEST_FONT_HELPER) {
        assert!(
            helper.is_absolute() && helper.is_file(),
            "{TEST_FONT_HELPER} must name a program by its absolute path, and it names {}",
            helper.display()
        );
        return helper;
    }
    let helper = Path::new(env!("CARGO_BIN_EXE_vtium-config")).with_file_name(FONT_HELPER);
    assert!(
        helper.is_file(),
        "{} is not built: run make programs, or name a font helper in {TEST_FONT_HELPER}",
        helper.display()
    );
    helper
}
