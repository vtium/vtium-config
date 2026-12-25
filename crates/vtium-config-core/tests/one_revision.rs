//! vtium's crates are all of one revision of vtium. Cargo keeps a crate
//! once for each revision that a manifest names, and Rust then sees two
//! unrelated copies of each of its types.
//!
//! The first test hands a value of one crate's type to another crate, so
//! it does not compile when the two come from different revisions. The
//! second reads Cargo.lock, and so covers the crates that share no type,
//! such as vtium's tools.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

use std::collections::BTreeSet;
use std::path::Path;

#[test]
fn a_value_of_one_vtium_crate_fits_another() {
    // vtium-settings reads a palette of vtium-term
    let (palette, ..) =
        vtium_settings::palette::parse(b"background = #102030\n").expect("a palette");
    let palette: vtium_term::Palette = palette;
    assert_eq!(
        vtium_config_core::schemes::change::parsed("background = #102030\n"),
        Ok(palette)
    );
    // vtium-widgets gives the width rule that vtium-font-helper measures by
    let rule: vtium_term::ClusterWidth = vtium_config_widgets::canvas::rule();
    assert_eq!(vtium_font_helper::shaping::cells(&[0x4e00], rule), 2);
    // vtium-font-helper reads a cell of vtium-font
    let cell: Option<vtium_font::Cell> = vtium_font_helper::frit::parse_cell("8x16");
    assert_eq!(cell.map(|c| (c.width, c.height)), Some((8, 16)));
    // vtium-devices reads a listing of vtium-platform into vtium-settings'
    // devices
    let listing = vtium_platform::listing::Listing::default();
    let devices: Vec<vtium_settings::Identity> = vtium_devices::devices(&listing);
    assert!(devices.is_empty());
}

#[test]
fn cargo_lock_names_one_revision_of_vtium() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock");
    let lock = std::fs::read_to_string(&path).expect("Cargo.lock");
    let sources: BTreeSet<&str> = lock
        .lines()
        .filter_map(|line| line.strip_prefix("source = "))
        // The ? ends the address, so vtium-tools is not one of them.
        .filter(|source| source.contains("github.com/vtium/vtium?"))
        .collect();
    assert_eq!(sources.len(), 1, "revisions of vtium: {sources:#?}");
}
