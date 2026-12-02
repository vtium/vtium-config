//! The design notes book, drawn again: each chapter's macro under `book/`
//! played on the book's machine as that chapter starts, in a vtium
//! console, each of its screenshots compared with the chapter's own text,
//! so a change to the TUI that moves a screen the book shows fails here
//! until the book is drawn again.

use std::path::{Path, PathBuf};

use vtium_config_tui::app::Size;
use vtium_tui_review::book::{self, Setup};
use vtium_tui_review::{Console, Play};

/// A macro that draws screens of a chapter of the book.
struct Chapter {
    /// The chapter's file under `docs/design-notes/vtium-config/`.
    file: &'static str,
    /// The macro's file under `book/`.
    macro_file: &'static str,
    /// The chapter's number, which [`Setup::chapter`] starts the book's
    /// machine at.
    number: u8,
    /// The terminal's size, columns and rows.
    size: (u16, u16),
}

/// Every macro that draws the book's screens.
const CHAPTERS: &[Chapter] = &[
    Chapter {
        file: "01-first-run.md",
        macro_file: "01-first-run.vtmacro",
        number: 1,
        size: (100, 30),
    },
    Chapter {
        file: "02-font-and-size.md",
        macro_file: "02-font-and-size.vtmacro",
        number: 2,
        size: (100, 30),
    },
    Chapter {
        file: "02-font-and-size.md",
        macro_file: "02-small.vtmacro",
        number: 2,
        size: (80, 25),
    },
    Chapter {
        file: "03-saving.md",
        macro_file: "03-saving.vtmacro",
        number: 3,
        size: (100, 30),
    },
    Chapter {
        file: "04-changed-on-disk.md",
        macro_file: "04-changed-on-disk.vtmacro",
        number: 4,
        size: (100, 30),
    },
    Chapter {
        file: "05-looks-and-effects.md",
        macro_file: "05-effects.vtmacro",
        number: 5,
        size: (100, 30),
    },
    Chapter {
        file: "10-problems-and-fonts.md",
        macro_file: "10-problems-and-fonts.vtmacro",
        number: 10,
        size: (100, 30),
    },
    Chapter {
        file: "11-macros.md",
        macro_file: "11-live.vtmacro",
        number: 11,
        size: (100, 30),
    },
];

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

/// Plays `chapter`'s macro in `console`, on the book's machine as the
/// chapter starts, its screenshots written under `dir`, and returns each
/// screenshot's name and text, its rows without the spaces at their ends,
/// as the book prints them.
fn play(chapter: &Chapter, console: Console, dir: &Path) -> Vec<(String, String)> {
    let name = chapter.macro_file;
    // the player writes its screens into a folder it makes itself
    let out = dir.join("shots");
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = read(&here.join("book").join(name));
    let setup = Setup::chapter(chapter.number)
        .unwrap_or_else(|| panic!("{name}: no setup for chapter {}", chapter.number));
    let (shared, mut machine) = book::book(setup);
    let (cols, rows) = chapter.size;
    let played = vtium_tui_review::play(
        &Play {
            text: &text,
            name,
            size: Size::grid(cols, rows),
            console,
            out: &out,
            scratch: dir,
        },
        shared,
        &mut machine,
    )
    .unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(played.status, 0, "{name} stopped: {:?}", played.line);
    let names = text
        .lines()
        .filter_map(|l| l.trim().strip_prefix("Screenshot "))
        .map(str::to_owned);
    names
        .map(|shot_name| {
            let shot = read(&out.join(format!("{shot_name}.txt")));
            let rows: Vec<&str> = shot
                .trim_end_matches('\n')
                .lines()
                .map(str::trim_end)
                .collect();
            (shot_name, rows.join("\n"))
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

/// The screenshots of `shots` that find no block of their own in
/// `printed`, a chapter's blocks. Each screenshot, in the order the macro
/// takes it, takes the first block after the previous screenshot's that
/// prints it row for row and that `taken` does not mark, and marks it, so
/// a screenshot that draws what another one's block prints finds none.
/// `taken` holds one mark for each block, and the marks stay for the next
/// macro of the same chapter.
fn unmatched<'a>(
    printed: &[String],
    taken: &mut [bool],
    shots: &'a [(String, String)],
) -> Vec<&'a (String, String)> {
    let mut from = 0;
    let mut out = Vec::new();
    for named in shots {
        let found = (from..printed.len())
            .find(|&i| !taken.get(i).copied().unwrap_or(true) && printed.get(i) == Some(&named.1));
        match found {
            Some(i) => {
                if let Some(t) = taken.get_mut(i) {
                    *t = true;
                }
                from = i + 1;
            }
            None => out.push(named),
        }
    }
    out
}

/// A screenshot finds its own block: one that draws an earlier block's
/// screen, or the screen another screenshot took, finds none.
#[test]
fn a_screenshot_matches_only_its_own_block() {
    let printed: Vec<String> = ["flow", "save", "done"].map(str::to_owned).to_vec();
    let shot = |name: &str, text: &str| (name.to_owned(), text.to_owned());
    let names = |left: Vec<&(String, String)>| -> Vec<String> {
        left.into_iter().map(|(n, _)| n.clone()).collect()
    };
    // in order, each on its own block
    let shots = [shot("01-flow", "flow"), shot("01-save", "save")];
    let mut taken = vec![false; printed.len()];
    assert!(unmatched(&printed, &mut taken, &shots).is_empty());
    // the save screenshot draws what the chapter prints for the flow
    let shots = [shot("01-flow", "flow"), shot("01-save", "flow")];
    let mut taken = vec![false; printed.len()];
    assert_eq!(names(unmatched(&printed, &mut taken, &shots)), ["01-save"]);
    // a block that comes before the previous screenshot's
    let shots = [shot("01-save", "save"), shot("01-flow", "flow")];
    let mut taken = vec![false; printed.len()];
    assert_eq!(names(unmatched(&printed, &mut taken, &shots)), ["01-flow"]);
    // a second macro of the chapter cannot take a block the first took
    let mut taken = vec![false; printed.len()];
    let first = [shot("02-card", "save")];
    assert!(unmatched(&printed, &mut taken, &first).is_empty());
    let second = [shot("02-small", "save")];
    assert_eq!(
        names(unmatched(&printed, &mut taken, &second)),
        ["02-small"]
    );
}

/// Every screenshot each chapter's macro takes is a screen the chapter
/// prints, row for row, in the block of its own: the screenshots of a
/// macro come in the order of the chapter's blocks, and no two take the
/// same block.
#[test]
fn each_chapter_s_screens_are_the_book_s() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut moved = Vec::new();
    let mut taken: std::collections::BTreeMap<&str, Vec<bool>> = std::collections::BTreeMap::new();
    for chapter in CHAPTERS {
        let file = format!("docs/design-notes/vtium-config/{}", chapter.file);
        let printed = blocks(&read(&root.join(&file)));
        let out = scratch(chapter.macro_file);
        let shots = play(chapter, Console::Vtium, &out.0);
        assert!(
            !shots.is_empty(),
            "{} takes no screenshot",
            chapter.macro_file
        );
        let marks = taken
            .entry(chapter.file)
            .or_insert_with(|| vec![false; printed.len()]);
        moved.extend(
            unmatched(&printed, marks, &shots)
                .into_iter()
                .map(|(name, shot)| format!("{file}: {name}, which the TUI now draws as:\n{shot}")),
        );
    }
    assert!(
        moved.is_empty(),
        "the book does not print these screens as the TUI draws them; draw the book again with tools/tui-review/README.md's commands:\n{}",
        moved.join("\n\n")
    );
}

/// The Actions menu offers the same items in a vtium console and in
/// another terminal, and no Try live: a look reaches the console through
/// Use, on the Looks tab.
#[test]
fn the_actions_menu_is_the_same_in_every_terminal_and_offers_no_try_live() {
    let first = CHAPTERS
        .iter()
        .find(|c| c.macro_file == "01-first-run.vtmacro")
        .expect("chapter 1's macro");
    let actions = |console, name| {
        let out = scratch(name);
        play(first, console, &out.0)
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

/// The book's laptop runs a vtium that reloads, as the real step finds
/// it: every Save asks it to reload, and Save asks whether to restart
/// vtium only where a changed key waits for a restart, which the question
/// names. A key that takes effect in place asks nothing.
#[test]
fn the_book_s_laptop_reloads_and_asks_about_a_restart_only_for_a_key_that_waits() {
    use vtium_config_core::draft::{After, Plan};
    use vtium_config_core::vts::{Applied, Reload};
    use vtium_config_tui::live::machine::Machine;
    use vtium_config_tui::save::Step;
    use vtium_settings::control::{Answer, Wait};
    // a top-level key goes under `version = 1`, above the first section
    let draft = |line: &str| {
        book::PADNOIR_CONF.replacen("version = 1\n", &format!("version = 1\n{line}\n"), 1)
    };
    let setup = Setup {
        drafts: vec![
            ("size".to_owned(), book::SAVING_CONF.to_owned()),
            ("login".to_owned(), draft("login = /bin/sh")),
            ("width".to_owned(), draft("cluster-width = single")),
        ],
        ..Setup::chapter_one()
    };
    let (_shared, mut machine) = book::book(setup);
    let reloaded = |step: &Step| match step {
        Step::Done(Some(outcome)) => outcome.reloaded.get(&1).cloned(),
        _ => None,
    };
    // a size reloads in place, so nothing is asked
    let size = machine
        .save("size", &Plan::default())
        .expect("the save of a size");
    assert_eq!(
        reloaded(&size.step),
        Some(Reload::Answered(Answer::Ok(Vec::new())))
    );
    // a key of the next session reloads too, and the answer names it
    let login = machine
        .save("login", &Plan::default())
        .expect("the save of login");
    assert_eq!(
        reloaded(&login.step),
        Some(Reload::Answered(Answer::Ok(vec![Wait::NextSession(
            "login".to_owned()
        )])))
    );
    // a key that waits for a restart asks first, saving nothing yet
    let width = machine
        .save("width", &Plan::default())
        .expect("the question");
    match &width.step {
        Step::Asks(q) => {
            assert_eq!(q.restart, [1]);
            assert_eq!(q.keys, ["cluster-width"]);
            assert_eq!(q.reload, [1]);
        }
        other => panic!("{other:?}"),
    }
    // a yes restarts vtium there, once it reloaded
    let yes = Plan {
        after: After::Restart,
        ..Plan::default()
    };
    let restarted = machine.save("width", &yes).expect("the save after a yes");
    match &restarted.step {
        Step::Done(Some(outcome)) => assert_eq!(outcome.applied, Applied::Done(vec![1])),
        other => panic!("{other:?}"),
    }
}
