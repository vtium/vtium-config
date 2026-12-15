//! Every macro in the repository parses: each `.vtmacro` and `.tape` file
//! under `crates/`, `tools/` and `docs/`. So no macro in the tree holds a
//! step that left the grammar, such as `Expect Saved`, which the parser
//! refuses with its line.
//!
//! The walk passes over build folders named `target`, and over a fuzz
//! target's own `corpus` and `artifacts` folders, which hold generated
//! inputs that are not macros. A fuzz target's `seeds` are macros, and the
//! walk reads them.
//!
//! References:
//! - ADR-1518 D1: the parser refuses the five steps that leave, and every
//!   step that leaves is rewritten wherever it is written.
//! - ADR-1518 D7, slice 4: every macro in the tree still parses.

use std::path::{Path, PathBuf};

use vtium_config_macro::parse_bytes;

/// The folders of the repository that hold macros.
const ROOTS: [&str; 3] = ["crates", "tools", "docs"];

/// Folders the walk never enters: build output, and the inputs a fuzz run
/// generates.
const SKIP: [&str; 3] = ["target", "corpus", "artifacts"];

/// The folders that each hold macros today, each of which the walk must
/// find at least one macro in, so that a walk that reads nothing fails.
const KNOWN: [&str; 6] = [
    "crates/vtium-config-core/src/fixes",
    "crates/vtium-config-macro/fuzz/seeds/parse",
    "crates/vtium-config-tui/tests/macros",
    "crates/vtium-config/tests/scenarios/macros",
    "docs/scenarios",
    "tools/tui-review/book",
];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every macro file under `dir`, in a stable order.
fn macros(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let path = e.path();
        let name = e.file_name();
        let name = name.to_string_lossy();
        let Ok(kind) = e.file_type() else { continue };
        if kind.is_dir() {
            if !name.starts_with('.') && !SKIP.contains(&name.as_ref()) {
                macros(&path, out);
            }
        } else if kind.is_file() && (name.ends_with(".vtmacro") || name.ends_with(".tape")) {
            out.push(path);
        }
    }
}

#[test]
fn every_macro_in_the_tree_parses() {
    let repo = repo();
    let mut files = Vec::new();
    for root in ROOTS {
        macros(&repo.join(root), &mut files);
    }
    let shown = |p: &Path| {
        p.strip_prefix(&repo)
            .unwrap_or(p)
            .to_string_lossy()
            .into_owned()
    };
    for known in KNOWN {
        assert!(
            files.iter().any(|f| f.parent() == Some(&repo.join(known))),
            "the walk found no macro in {known}"
        );
    }
    let failures: Vec<String> = files
        .iter()
        .filter_map(|f| {
            let data = std::fs::read(f).unwrap_or_else(|e| panic!("{}: {e}", shown(f)));
            parse_bytes(&data)
                .err()
                .map(|e| e.in_file(&shown(f)).to_string())
        })
        .collect();
    assert!(
        failures.is_empty(),
        "{} of {} macros do not parse:\n{}",
        failures.len(),
        files.len(),
        failures.join("\n")
    );
}
