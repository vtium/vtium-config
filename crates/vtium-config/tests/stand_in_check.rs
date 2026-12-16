//! The stand-in for `vtium check-config` that the crate's tests share
//! ([`checker::CHECKER`]) refuses what the real check refuses of a font
//! that is not active. The real check reads each font set that vtium.conf
//! names with `font-name`, and names each font file a `source=` line of it
//! names by its path that neither batch.conf lists nor `--with-active`
//! names: "The font PATH is not active", with exit status 6 where that is
//! all it found. A font set that `--with-frit` names counts in place of
//! the installed one, one that `--without-frit` names counts as not
//! installed, and a font file that does not exist is left to the font
//! helper.
//!
//! References:
//! - ADR-1205 D4: a font draws only while the batch holds it, and
//!   `--with-active` counts a resource the draft activates as active.
//! - ADR-1403 D8, "A draft's font set changes": `--with-frit` and
//!   `--without-frit`.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

#[path = "common/checker.rs"]
mod checker;

use std::path::{Path, PathBuf};
use std::process::Command;

/// A machine for the stand-in: its configuration folder with vtium.conf
/// naming the font set mono, which reads the font file mono.bdf, and
/// batch.conf listing `active`.
struct Machine {
    dir: PathBuf,
}

impl Machine {
    fn new(name: &str, active: &[&str]) -> Machine {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("stand-in-check")
            .join(name);
        let _ = std::fs::remove_dir_all(&dir);
        let m = Machine { dir };
        for d in ["etc/fonts", "fonts", "draft", "bin"] {
            std::fs::create_dir_all(m.dir.join(d)).expect("the machine's folders");
        }
        std::fs::write(m.font("mono"), "STARTFONT 2.1\n").expect("the font");
        std::fs::write(m.font("wide"), "STARTFONT 2.1\n").expect("the font");
        let mono = format!("source=bdf:{}\n", m.font("mono").display());
        std::fs::write(m.dir.join("etc/fonts/mono.vtfrit"), mono).expect("the font set");
        // a font set no vtium.conf line names, of a font that is not active
        let wide = format!("source=bdf:{}\n", m.font("wide").display());
        std::fs::write(m.dir.join("etc/fonts/wide.vtfrit"), wide).expect("the font set");
        std::fs::write(
            m.dir.join("etc/vtium.conf"),
            "version = 1\nfont-name = mono\n[display-group console]\nvt = 5\n",
        )
        .expect("vtium.conf");
        let batch: String = active.iter().map(|a| format!("{a}\n")).collect();
        std::fs::write(m.dir.join("etc/batch.conf"), batch).expect("batch.conf");
        vtium_testscript::executable(&m.dir.join("bin/vtium"), checker::CHECKER);
        m
    }

    fn font(&self, name: &str) -> PathBuf {
        self.dir.join(format!("fonts/{name}.bdf"))
    }

    fn text(path: &Path) -> String {
        path.to_str().expect("a path in UTF-8").to_owned()
    }

    /// The stand-in's exit status and what it wrote on standard error,
    /// run on the machine's vtium.conf with `args` before it.
    fn check(&self, args: &[&str]) -> (Option<i32>, String) {
        let out = Command::new(self.dir.join("bin/vtium"))
            .arg("check-config")
            .arg("--configdir")
            .arg(self.dir.join("etc"))
            .args(args)
            .arg(self.dir.join("etc/vtium.conf"))
            .output()
            .expect("the stand-in runs");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }
}

#[test]
fn a_font_that_neither_batch_conf_nor_with_active_names_is_not_active() {
    let m = Machine::new("inactive", &[]);
    let mono = Machine::text(&m.font("mono"));
    let (status, said) = m.check(&[]);
    assert_eq!(status, Some(6), "{said}");
    assert!(
        said.contains(&format!("The font {mono} is not active")),
        "{said}"
    );
    // the font set wide is no font set vtium.conf names
    let wide = Machine::text(&m.font("wide"));
    assert!(!said.contains(&wide), "{said}");
    // --with-active names it, in either form
    assert_eq!(m.check(&["--with-active", &mono]), (Some(0), String::new()));
    let with = format!("--with-active={mono}");
    assert_eq!(m.check(&[&with]), (Some(0), String::new()));
    // another font named active leaves mono's not active
    let (status, said) = m.check(&["--with-active", &wide]);
    assert_eq!(status, Some(6), "{said}");
}

#[test]
fn a_font_batch_conf_lists_is_active() {
    let m = Machine::new("listed", &[]);
    let mono = Machine::text(&m.font("mono"));
    let m = Machine::new("listed", &[&mono]);
    assert_eq!(m.check(&[]), (Some(0), String::new()));
}

#[test]
fn a_draft_s_font_set_counts_in_place_of_the_installed_one() {
    let m = Machine::new("draft", &[]);
    let mono = Machine::text(&m.font("mono"));
    let wide = Machine::text(&m.font("wide"));
    // the draft's mono reads wide.bdf, which --with-active names, so the
    // installed mono's font no longer counts
    let draft = m.dir.join("draft/mono.vtfrit");
    std::fs::write(&draft, format!("source=bdf:{wide}\n")).expect("the draft's font set");
    let draft = Machine::text(&draft);
    let (status, said) = m.check(&["--with-frit", &draft]);
    assert_eq!(status, Some(6), "{said}");
    assert!(
        said.contains(&format!("The font {wide} is not active")),
        "{said}"
    );
    assert!(!said.contains(&mono), "{said}");
    assert_eq!(
        m.check(&["--with-frit", &draft, "--with-active", &wide]),
        (Some(0), String::new())
    );
    // a font set the draft removes is not read
    assert_eq!(
        m.check(&["--without-frit", "mono"]),
        (Some(0), String::new())
    );
}

#[test]
fn a_font_file_that_does_not_exist_is_left_to_the_font_helper() {
    let m = Machine::new("missing", &[]);
    std::fs::remove_file(m.font("mono")).expect("the font goes");
    assert_eq!(m.check(&[]), (Some(0), String::new()));
}
