//! The parser's child, `vtium-config --parse`, draws and shapes what the
//! library does (ADR-1200 D14). vtium-font-helper's tests/outline.rs and
//! tests/shaping.rs check what that is.

#[path = "common/parser.rs"]
mod parser;
use vtium_testfont::ttf;

use std::path::Path;

use parser::Parser;
use ttf::{FAMILY, FLAG};
use vtium_config::frit::Hinting;
use vtium_config::outline::{OutlineRequest, mark_fixed_pitch, rasterise};
use vtium_config::shaping::{Ask, Kind};

fn child() -> Parser {
    Parser::with_program(Path::new(env!("CARGO_BIN_EXE_vtium-config")), &["--parse"])
}

fn request(family: &str, font: Vec<u8>, height: u32, clusters: Vec<Ask>) -> OutlineRequest {
    OutlineRequest {
        double_width: false,
        cluster_width: Default::default(),
        fit: false,
        synth: Default::default(),
        script: Default::default(),
        font: mark_fixed_pitch(font).into(),
        family: family.to_owned(),
        cells: vec![(0, height)],
        cover: Vec::new(),
        stretch: Vec::new(),
        clusters,
        baselines: Vec::new(),
        sizes: Vec::new(),
        reaches: Vec::new(),
        hinting: Hinting::Light,
    }
}

// The child rasterises what the library does, and a font that is no font
// fails its source with the child's message
#[test]
fn the_parsers_child_rasterises() {
    let req = request("Test Mono", ttf::test_mono().build(), 10, Vec::new());
    let o = child().rasterise(&req).expect("rasterised");
    assert_eq!(o, rasterise(&req).expect("rasterised"));
    let mut bad = req.clone();
    bad.font = vec![0; 64].into();
    let e = child().rasterise(&bad).expect_err("not a font");
    assert!(
        e.contains(vtium_font_helper::words::TRUETYPE_OPENTYPE_FONT),
        "{e}"
    );
}

// The child shapes what the library does
#[test]
fn the_parsers_child_shapes() {
    let ask = |cs: &[char]| Ask {
        key: cs.iter().map(|&c| u32::from(c)).collect(),
        kind: Kind::Emoji,
    };
    let clusters = vec![ask(&FAMILY), ask(&FLAG)];
    let req = request("Test Shaping", ttf::test_shaping().build(), 20, clusters);
    let o = child().rasterise(&req).expect("rasterised");
    assert_eq!(o, rasterise(&req).expect("rasterised"));
    assert_eq!(o.strikes[0].clusters.len(), 2);
}
