//! vtium-config speaks in the words of the software, never in a book's.
//! The design notes describe the TUI as a book in chapters, and those
//! words stay there. Every string vtium-config's crates can put on a
//! screen, in a help page or in a message, every screen baseline, and the
//! tables that the TUI's keys, bars and help are generated from use none
//! of them.
//!
//! The test reads the string literals of every vtium-config crate's
//! source, skipping comments, so a doc comment may still name the design
//! notes.
//!
//! References:
//! - ADR-1403 D11: the tables the TUI's keys, bars and help pages come
//!   from.

use std::path::{Path, PathBuf};

/// The words of a book that no screen uses, matched whole and in any case.
const LITERARY: [&str; 14] = [
    "book",
    "books",
    "chapter",
    "chapters",
    "story",
    "stories",
    "tale",
    "tales",
    "novel",
    "prologue",
    "epilogue",
    "narrative",
    "narrator",
    "storybook",
];

/// The workspace's root, two folders above this crate.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the workspace's root")
}

/// Every file under `dir` whose name ends in `suffix`, sorted.
fn files(dir: &Path, suffix: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                todo.push(p);
            } else if p.to_string_lossy().ends_with(suffix) {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// The string literals of Rust source `text`, each with the line it starts
/// on. Line and block comments are skipped, and so are character literals
/// and lifetimes, so a `'"'` opens no string.
fn literals(text: &str) -> Vec<(usize, String)> {
    let b: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let mut line = 1;
    let at = |i: usize| b.get(i).copied().unwrap_or('\0');
    while i < b.len() {
        let c = at(i);
        if c == '\n' {
            line += 1;
            i += 1;
        } else if c == '/' && at(i + 1) == '/' {
            while i < b.len() && at(i) != '\n' {
                i += 1;
            }
        } else if c == '/' && at(i + 1) == '*' {
            i += 2;
            while i < b.len() && !(at(i) == '*' && at(i + 1) == '/') {
                if at(i) == '\n' {
                    line += 1;
                }
                i += 1;
            }
            i += 2;
        } else if c == 'r'
            && (at(i + 1) == '"' || at(i + 1) == '#')
            && !(i > 0 && (at(i - 1).is_alphanumeric() || at(i - 1) == '_'))
        {
            let mut j = i + 1;
            let mut hashes = 0;
            while at(j) == '#' {
                hashes += 1;
                j += 1;
            }
            if at(j) != '"' {
                i += 1;
                continue;
            }
            let start = line;
            let mut s = String::new();
            j += 1;
            while j < b.len() {
                if at(j) == '"' && (1..=hashes).all(|k| at(j + k) == '#') {
                    break;
                }
                if at(j) == '\n' {
                    line += 1;
                }
                s.push(at(j));
                j += 1;
            }
            out.push((start, s));
            i = j + 1 + hashes;
        } else if c == '"' {
            let start = line;
            let mut s = String::new();
            i += 1;
            while i < b.len() && at(i) != '"' {
                if at(i) == '\\' {
                    s.push(' ');
                    i += 1;
                }
                if at(i) == '\n' {
                    line += 1;
                }
                s.push(at(i));
                i += 1;
            }
            out.push((start, s));
            i += 1;
        } else if c == '\'' {
            if at(i + 1) == '\\' {
                i += 2;
                while i < b.len() && at(i) != '\'' {
                    i += 1;
                }
                i += 1;
            } else if at(i + 2) == '\'' {
                i += 3;
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    out
}

/// The literary words in `text`, matched as whole words in any case.
fn literary(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| LITERARY.contains(&w.to_lowercase().as_str()))
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_literal_scan_skips_comments_and_reads_every_kind_of_string() {
    let source = "// a book\n/* a chapter */ let a = \"one book\";\nlet c = '\"'; let r = r#\"a \"tale\"\"#;\nfn f<'a>() -> &'a str { \"\\\"novel\\\"\" }\n";
    let found: Vec<(usize, Vec<String>)> = literals(source)
        .into_iter()
        .map(|(n, s)| (n, literary(&s)))
        .filter(|(_, w)| !w.is_empty())
        .collect();
    assert_eq!(
        found,
        [
            (2, vec!["book".to_owned()]),
            (3, vec!["tale".to_owned()]),
            (4, vec!["novel".to_owned()]),
        ]
    );
}

#[test]
fn no_screen_help_page_or_message_uses_a_book_s_words() {
    let root = root();
    let mut found = Vec::new();
    let crates = std::fs::read_dir(root.join("crates")).expect("the crates folder");
    let mut sources: Vec<PathBuf> = crates
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("vtium-config"))
        })
        .flat_map(|p| files(&p.join("src"), ".rs"))
        .collect();
    sources.sort();
    assert!(
        sources.len() > 100,
        "the vtium-config crates' sources: {}",
        sources.len()
    );
    for path in &sources {
        let text = std::fs::read_to_string(path).expect("a source file");
        for (line, s) in literals(&text) {
            for w in literary(&s) {
                found.push(format!("{}:{line}: {w}", path.display()));
            }
        }
    }
    let mut pages = files(&root.join("crates/vtium-config/tests/screens"), ".txt");
    pages.extend(
        [
            "docs/architecture/platform/ADR-1403-keys.tsv",
            "docs/architecture/platform/ADR-1403-tree.tsv",
            "docs/architecture/font/ADR-1201-views.tsv",
        ]
        .map(|p| root.join(p)),
    );
    assert!(
        pages.len() > 100,
        "the screen baselines and the tables: {}",
        pages.len()
    );
    for path in &pages {
        let text = std::fs::read_to_string(path).expect("a baseline or a table");
        for (n, l) in text.lines().enumerate() {
            for w in literary(l) {
                found.push(format!("{}:{}: {w}", path.display(), n + 1));
            }
        }
    }
    assert!(
        found.is_empty(),
        "words of a book on vtium-config's screens:\n{}",
        found.join("\n")
    );
}
