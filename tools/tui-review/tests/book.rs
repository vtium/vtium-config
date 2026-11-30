//! The design notes book's first chapter, drawn again: chapter 1's macro
//! played on the book's machine in a vtium console at 100×30, each of its
//! screenshots compared with the chapter's own text, so a change to the
//! TUI that moves a screen the book shows fails here until the book is
//! drawn again.

use std::path::{Path, PathBuf};

use vtium_config_tui::app::Size;
use vtium_tui_review::book::{self, Setup};
use vtium_tui_review::{Console, Play};

/// Chapter 1 of the book, and the macro that plays it.
const CHAPTER: &str = "docs/design-notes/vtium-config/01-first-run.md";
const MACRO: &str = "book/01-first-run.vtmacro";

/// A folder of this test's own, removed when the guard drops.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch(name: &str) -> Scratch {
    let dir = std::env::temp_dir().join(format!(
        "vtium-tui-review-book-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        panic!("{}: {e}", dir.display());
    }
    Scratch(dir)
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Plays chapter 1's macro in `console`, its screenshots written under
/// `dir`, and returns each screenshot's name and text, its rows without the
/// spaces at their ends, as the book prints them.
fn chapter_one(console: Console, dir: &Path) -> Vec<(String, String)> {
    // the player writes its screens into a folder it makes itself
    let out = dir.join("shots");
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = read(&here.join(MACRO));
    let (shared, mut machine) = book::book(Setup::chapter_one());
    let played = vtium_tui_review::play(
        &Play {
            text: &text,
            name: "01-first-run.vtmacro",
            size: Size::grid(100, 30),
            console,
            out: &out,
            scratch: dir,
        },
        shared,
        &mut machine,
    )
    .unwrap_or_else(|e| panic!("{MACRO}: {e}"));
    assert_eq!(played.status, 0, "{MACRO} stopped: {:?}", played.line);
    let names = text
        .lines()
        .filter_map(|l| l.trim().strip_prefix("Screenshot "))
        .map(str::to_owned);
    names
        .map(|name| {
            let shot = read(&out.join(format!("{name}.txt")));
            let rows: Vec<&str> = shot
                .trim_end_matches('\n')
                .lines()
                .map(str::trim_end)
                .collect();
            (name, rows.join("\n"))
        })
        .collect()
}

/// The chapter's screens: each block of text the chapter prints.
fn blocks(chapter: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut lines = chapter.lines();
    while let Some(line) = lines.next() {
        if line == "```text" {
            let block: Vec<&str> = lines.by_ref().take_while(|l| *l != "```").collect();
            out.push(block.join("\n"));
        }
    }
    out
}

/// Every screenshot chapter 1's macro takes is a screen the chapter prints,
/// row for row.
#[test]
fn chapter_one_s_screens_are_the_book_s() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let printed = blocks(&read(&root.join(CHAPTER)));
    let out = scratch("vtium");
    let shots = chapter_one(Console::Vtium, &out.0);
    assert!(
        shots.len() >= 8,
        "the macro takes {} screenshots",
        shots.len()
    );
    let moved: Vec<String> = shots
        .iter()
        .filter(|(_, shot)| !printed.contains(shot))
        .map(|(name, shot)| format!("{name}, which the TUI now draws as:\n{shot}"))
        .collect();
    assert!(
        moved.is_empty(),
        "{CHAPTER} does not print these screens as the TUI draws them; draw the book again with tools/tui-review/README.md's commands:\n{}",
        moved.join("\n\n")
    );
}

/// The Actions menu offers the same items in a vtium console and in
/// another terminal, and no Try live: a look reaches the console through
/// Use, on the Looks tab.
#[test]
fn the_actions_menu_is_the_same_in_every_terminal_and_offers_no_try_live() {
    let actions = |console, name| {
        let out = scratch(name);
        chapter_one(console, &out.0)
            .into_iter()
            .find(|(n, _)| n == "01-actions")
            .map(|(_, shot)| shot)
            .unwrap_or_default()
    };
    let on_vtium = actions(Console::Vtium, "on-vtium");
    assert!(on_vtium.contains("Read devices again"), "{on_vtium}");
    assert!(!on_vtium.contains("Try live"), "{on_vtium}");
    assert_eq!(on_vtium, actions(Console::Other, "on-other"));
}

/// The book's laptop asks Save's restart question only where the save
/// writes what vtium reads when it starts, as the real step decides: a
/// draft whose vtium.conf is the installed one, and that changes no font
/// set or color scheme, saves at once and takes no step on the VTs.
#[test]
fn the_book_s_laptop_asks_about_a_restart_only_for_what_vtium_reads_at_start() {
    use vtium_config_core::draft::Plan;
    use vtium_config_tui::live::machine::Machine;
    use vtium_config_tui::save::Step;
    let changed = format!("{}# one more line\n", book::PADNOIR_CONF);
    let setup = Setup {
        drafts: vec![
            ("same".to_owned(), book::PADNOIR_CONF.to_owned()),
            ("changed".to_owned(), changed),
        ],
        ..Setup::chapter_one()
    };
    let (_shared, mut machine) = book::book(setup);
    let same = machine
        .save("same", &Plan::default())
        .expect("the save of the same file");
    assert_eq!(same.step, Step::Done(None));
    let changed = machine
        .save("changed", &Plan::default())
        .expect("the question");
    assert!(
        matches!(changed.step, Step::Asks(ref q) if q.restart == [1]),
        "{:?}",
        changed.step
    );
}
