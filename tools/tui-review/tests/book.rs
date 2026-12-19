//! The design notes book, drawn again: each chapter's macro under `book/`
//! played on the book's machine as that chapter starts, in a vtium
//! console, each of its screenshots compared with the chapter's own text,
//! so a change to the TUI that moves a screen the book shows fails here
//! until the book is drawn again. `VTIUM_CONFIG_BLESS=1` draws it again:
//! the test writes each moved screen into its chapter's block, as
//! [`each_chapter_s_screens_are_the_book_s`] says.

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
        file: "01-first-run.md",
        macro_file: "01-small.vtmacro",
        number: 1,
        size: (80, 25),
    },
    Chapter {
        file: "02-font-and-size.md",
        macro_file: "02-fonts.vtmacro",
        number: 2,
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
        macro_file: "05-schemes.vtmacro",
        number: 5,
        size: (100, 30),
    },
    Chapter {
        file: "05-looks-and-effects.md",
        macro_file: "05-effects.vtmacro",
        number: 5,
        size: (100, 30),
    },
    Chapter {
        file: "06-flow.md",
        macro_file: "06-flow.vtmacro",
        number: 6,
        size: (100, 30),
    },
    Chapter {
        file: "07-settings.md",
        macro_file: "07-settings.vtmacro",
        number: 7,
        size: (100, 30),
    },
    Chapter {
        file: "08-finding-things.md",
        macro_file: "08-search.vtmacro",
        number: 8,
        size: (100, 30),
    },
    Chapter {
        file: "09-history-and-configurations.md",
        macro_file: "09-history.vtmacro",
        number: 9,
        size: (100, 30),
    },
    Chapter {
        file: "10-problems-and-fonts.md",
        macro_file: "10-locate.vtmacro",
        number: 10,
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

/// A block of text that a chapter prints, between a ```` ```text ```` line
/// and the next ```` ``` ```` line.
struct Block {
    /// The block's rows, joined by `\n`, without their line endings.
    text: String,
    /// Where the rows sit in the chapter's bytes: from the start of the
    /// first row to the start of the closing line, so the two fence lines
    /// lie outside it.
    rows: std::ops::Range<usize>,
    /// The line ending of the opening fence line, `\n` or `\r\n`, which
    /// rows written into the block end with.
    eol: &'static str,
}

/// The chapter's screens: each block of text the chapter prints. A block
/// that the chapter never closes runs to the end of the chapter.
fn blocks(chapter: &str) -> Vec<Block> {
    fn bare(line: &str) -> &str {
        let line = line.strip_suffix('\n').unwrap_or(line);
        line.strip_suffix('\r').unwrap_or(line)
    }
    let mut at = 0;
    let mut lines = chapter.split_inclusive('\n').map(|line| {
        let start = at;
        at += line.len();
        (start, line)
    });
    let mut out = Vec::new();
    while let Some((_, line)) = lines.next() {
        if bare(line) != "```text" {
            continue;
        }
        let eol = if line.ends_with("\r\n") { "\r\n" } else { "\n" };
        let mut start = None;
        let mut end = chapter.len();
        let mut rows = Vec::new();
        for (from, line) in lines.by_ref() {
            start.get_or_insert(from);
            if bare(line) == "```" {
                end = from;
                break;
            }
            rows.push(bare(line));
        }
        out.push(Block {
            text: rows.join("\n"),
            rows: start.unwrap_or(end)..end,
            eol,
        });
    }
    out
}

/// Where each screenshot of `shots` finds its block in `printed`, a
/// chapter's blocks, or None where it finds none. Each screenshot, in the
/// order the macro takes it, takes the first block after the previous
/// screenshot's that prints it row for row and that `taken` does not
/// mark, and marks it, so a screenshot that draws what another one's block
/// prints finds none. `taken` holds one mark for each block, and the marks
/// stay for the next macro of the same chapter.
fn exact(printed: &[String], taken: &mut [bool], shots: &[(String, String)]) -> Vec<Option<usize>> {
    let mut from = 0;
    let mut out = Vec::new();
    for named in shots {
        let found = (from..printed.len())
            .find(|&i| !taken.get(i).copied().unwrap_or(true) && printed.get(i) == Some(&named.1));
        if let Some(i) = found {
            if let Some(t) = taken.get_mut(i) {
                *t = true;
            }
            from = i + 1;
        }
        out.push(found);
    }
    out
}

/// The screenshots of `shots` that find no block of their own in
/// `printed`, as [`exact`] places them.
fn unmatched<'a>(
    printed: &[String],
    taken: &mut [bool],
    shots: &'a [(String, String)],
) -> Vec<&'a (String, String)> {
    let found = exact(printed, taken, shots);
    shots
        .iter()
        .zip(found)
        .filter_map(|(named, at)| at.is_none().then_some(named))
        .collect()
}

/// How many rows `shot` and `block` print alike, each compared with the row
/// at the same place in the other. None when they have different numbers
/// of rows, or share fewer than half of them, because then the block is
/// another screen.
fn likeness(shot: &str, block: &str) -> Option<usize> {
    let shot: Vec<&str> = shot.split('\n').collect();
    let block: Vec<&str> = block.split('\n').collect();
    if shot.len() != block.len() {
        return None;
    }
    let same = shot.iter().zip(&block).filter(|(a, b)| a == b).count();
    (same * 2 >= shot.len()).then_some(same)
}

/// Gives each of `shots`, in order, one of `blocks`, in order: as many
/// screenshots as can be given a block that [`likeness`] accepts, and of
/// those choices the one whose blocks share the most rows with their
/// screenshots. Returns each screenshot's index into `blocks`, or None.
fn align(shots: &[(String, String)], blocks: &[&str]) -> Vec<Option<usize>> {
    let (m, n) = (shots.len(), blocks.len());
    // best[i][j]: the most screenshots given a block, then the most rows
    // alike, for the first i screenshots and the first j blocks
    let mut best = vec![vec![(0_usize, 0_usize); n + 1]; m + 1];
    for (i, (_, shot)) in shots.iter().enumerate() {
        for (j, block) in blocks.iter().enumerate() {
            let mut here = best[i][j + 1].max(best[i + 1][j]);
            if let Some(same) = likeness(shot, block) {
                let (count, rows) = best[i][j];
                here = here.max((count + 1, rows + same));
            }
            best[i + 1][j + 1] = here;
        }
    }
    let mut out = vec![None; m];
    let (mut i, mut j) = (m, n);
    while i > 0 && j > 0 {
        if best[i][j] == best[i - 1][j] {
            i -= 1;
        } else if best[i][j] == best[i][j - 1] {
            j -= 1;
        } else {
            out[i - 1] = Some(j - 1);
            i -= 1;
            j -= 1;
        }
    }
    out
}

/// Where a screenshot of a macro lands in its chapter.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Placed {
    /// The block at this index prints the screenshot row for row.
    Same(usize),
    /// No block prints the screenshot, and the block at this index is the
    /// one it moved from.
    Moved(usize),
    /// No block prints the screenshot, and none is the one it moved from.
    Lost,
}

/// Where each screenshot of `shots` lands among `printed`, a chapter's
/// blocks, with `taken` as [`exact`] keeps it. A screenshot that no block
/// prints moved from a block that `taken` does not mark, after the block
/// of the screenshot before it and before the block of the next one that
/// a block prints. Several such screenshots in a row take such blocks in
/// their order, as [`align`] chooses them.
fn place(printed: &[String], taken: &mut [bool], shots: &[(String, String)]) -> Vec<Placed> {
    let found = exact(printed, taken, shots);
    let mut out: Vec<Placed> = found
        .iter()
        .map(|at| at.map_or(Placed::Lost, Placed::Same))
        .collect();
    let mut i = 0;
    while i < found.len() {
        if found[i].is_some() {
            i += 1;
            continue;
        }
        let end = (i..found.len())
            .find(|&k| found[k].is_some())
            .unwrap_or(found.len());
        let after = i.checked_sub(1).and_then(|k| found[k]).map_or(0, |b| b + 1);
        let before = found.get(end).copied().flatten().unwrap_or(printed.len());
        let free: Vec<usize> = (after..before).filter(|&b| !taken[b]).collect();
        let texts: Vec<&str> = free.iter().map(|&b| printed[b].as_str()).collect();
        for (k, chosen) in align(&shots[i..end], &texts).into_iter().enumerate() {
            if let Some(c) = chosen {
                taken[free[c]] = true;
                out[i + k] = Placed::Moved(free[c]);
            }
        }
        i = end;
    }
    out
}

/// A chapter with the block of each screen that moved written again.
struct Redrawn<'a> {
    /// The chapter's new text: every byte outside the rewritten blocks'
    /// rows is the chapter's own.
    text: String,
    /// Each screenshot that no block prints row for row.
    moved: Vec<&'a (String, String)>,
    /// Each moved screenshot whose block was written again, and the line of
    /// the chapter, counted from 1, that its block's first row is on.
    written: Vec<(&'a str, usize)>,
    /// Each moved screenshot whose block cannot be found, as [`place`]
    /// finds it, so nothing was written for it.
    lost: Vec<&'a str>,
}

/// Plays `macros`, the screenshots of each macro that draws `chapter`, in
/// order, against the chapter's blocks, and writes each moved screenshot
/// into the block it moved from. The rows written end with the block's own
/// line ending. Nothing outside those blocks' rows changes: not the fence
/// lines, the prose, other blocks, or the *Marks* line that follows a
/// block, which describes what a text screenshot does not carry.
fn redraw<'a>(chapter: &str, macros: &'a [Vec<(String, String)>]) -> Redrawn<'a> {
    let found = blocks(chapter);
    let printed: Vec<String> = found.iter().map(|b| b.text.clone()).collect();
    let mut taken = vec![false; printed.len()];
    let mut moved = Vec::new();
    let mut lost = Vec::new();
    let mut writes = std::collections::BTreeMap::new();
    for shots in macros {
        for (named, placed) in shots.iter().zip(place(&printed, &mut taken, shots)) {
            match placed {
                Placed::Same(_) => continue,
                Placed::Moved(b) => {
                    writes.insert(b, named);
                }
                Placed::Lost => lost.push(named.0.as_str()),
            }
            moved.push(named);
        }
    }
    let mut text = String::with_capacity(chapter.len());
    let mut at = 0;
    let mut written = Vec::new();
    for (b, (name, shot)) in writes {
        let block = &found[b];
        text.push_str(&chapter[at..block.rows.start]);
        for row in shot.split('\n') {
            text.push_str(row);
            text.push_str(block.eol);
        }
        at = block.rows.end;
        let line = chapter[..block.rows.start].matches('\n').count() + 1;
        written.push((name.as_str(), line));
    }
    text.push_str(&chapter[at..]);
    Redrawn {
        text,
        moved,
        written,
        lost,
    }
}

/// Writes the chapter at `path` again, as [`redraw`] draws it from
/// `macros`, and returns each screenshot whose block was written and the
/// line it starts on. Where a moved screenshot's block cannot be found, it
/// writes nothing and returns the names of those screenshots.
fn bless(
    path: &Path,
    macros: &[Vec<(String, String)>],
) -> Result<Vec<(String, usize)>, Vec<String>> {
    let chapter = read(path);
    let redrawn = redraw(&chapter, macros);
    if !redrawn.lost.is_empty() {
        return Err(redrawn.lost.iter().map(|n| (*n).to_owned()).collect());
    }
    if redrawn.text != chapter
        && let Err(e) = std::fs::write(path, &redrawn.text)
    {
        panic!("{}: {e}", path.display());
    }
    Ok(redrawn
        .written
        .iter()
        .map(|(n, line)| ((*n).to_owned(), *line))
        .collect())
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

/// A copy of `name`, a chapter of the book, in a folder of the test's own,
/// with its line endings made `eol`, and the copy's path.
fn chapter_copy(dir: &Path, name: &str, eol: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = read(&root.join("docs/design-notes/vtium-config").join(name));
    let path = dir.join(name);
    if let Err(e) = std::fs::write(&path, text.replace('\n', eol)) {
        panic!("{}: {e}", path.display());
    }
    path
}

/// The screenshots a macro would take of the copy at `path`: the blocks
/// at `at` among its blocks, each named for its index.
fn shots_of(path: &Path, at: &[usize]) -> Vec<(String, String)> {
    let found = blocks(&read(path));
    at.iter()
        .map(|&i| (format!("shot-{i}"), found[i].text.clone()))
        .collect()
}

/// The lines of `before` and `after` that differ, counted from 1, when
/// both have the same number of lines.
fn changed_lines(before: &str, after: &str) -> Vec<usize> {
    let (b, a): (Vec<&str>, Vec<&str>) =
        (before.split('\n').collect(), after.split('\n').collect());
    assert_eq!(b.len(), a.len(), "the number of lines changed");
    (1..=b.len()).filter(|&n| b[n - 1] != a[n - 1]).collect()
}

/// The line of `chapter`, counted from 1, that the first row of its block
/// number `index` is on, found from the fence lines alone.
fn first_row_line(chapter: &str, index: usize) -> usize {
    chapter
        .split('\n')
        .enumerate()
        .filter(|(_, l)| l.trim_end_matches('\r') == "```text")
        .nth(index)
        .map(|(n, _)| n + 2)
        .unwrap_or_else(|| panic!("no block {index}"))
}

/// The bless writes a moved screen into the block it moved from, row for
/// row with the chapter's own line endings, and leaves every other byte of
/// the chapter as it was: the prose, the fence lines, the *Marks* line
/// after the block and the other blocks.
#[test]
fn the_bless_writes_a_moved_screen_into_its_block_and_nothing_else() {
    for (eol, name) in [("\n", "lf"), ("\r\n", "crlf")] {
        let dir = scratch(&format!("bless-moved-{name}"));
        let path = chapter_copy(&dir.0, "10-problems-and-fonts.md", eol);
        let before = read(&path);
        // three screens of the chapter,
        // the second of them moved on its top row and on row 6
        let mut shots = shots_of(&path, &[1, 3, 4]);
        let mut rows: Vec<String> = shots[1].1.split('\n').map(str::to_owned).collect();
        rows[0] = format!("{} ●", rows[0]);
        rows[5] = " A row the TUI draws now".to_owned();
        shots[1].1 = rows.join("\n");
        let written = bless(&path, &[shots.clone()]).expect("the bless");
        let after = read(&path);
        let top = first_row_line(&before, 3);
        assert_eq!(written, [("shot-3".to_owned(), top)]);
        assert_eq!(changed_lines(&before, &after), [top, top + 5], "{name}");
        assert!(
            !after.replace(eol, "").contains('\n'),
            "{name}: a line ending changed"
        );
        assert_eq!(blocks(&after)[3].text, shots[1].1);
        // the chapter now prints every screen, so a second bless writes nothing
        assert_eq!(bless(&path, &[shots]).expect("the second bless"), []);
        assert_eq!(read(&path), after);
    }
}

/// A chapter that prints every screenshot of its macros, row for row,
/// stays byte for byte as it was after the bless, with Windows line endings
/// too.
#[test]
fn the_bless_leaves_a_chapter_whose_screens_did_not_move_byte_for_byte() {
    for (eol, name) in [("\n", "lf"), ("\r\n", "crlf")] {
        let dir = scratch(&format!("bless-same-{name}"));
        let path = chapter_copy(&dir.0, "02-font-and-size.md", eol);
        let before = std::fs::read(&path).expect("the copy");
        // two macros, as chapter 2 has: the second draws the 80×25 block
        let macros = [shots_of(&path, &[0, 2, 3, 8]), shots_of(&path, &[9])];
        assert_eq!(bless(&path, &macros).expect("the bless"), []);
        assert_eq!(std::fs::read(&path).expect("the copy"), before, "{name}");
    }
}

/// A moved screenshot whose block cannot be found fails with its name and
/// writes nothing: the chapter has no free block of its size, or none
/// that shares half its rows with it.
#[test]
fn the_bless_fails_with_the_name_of_a_screenshot_whose_block_it_cannot_find() {
    let dir = scratch("bless-lost");
    let path = chapter_copy(&dir.0, "01-first-run.md", "\n");
    let before = read(&path);
    let mut shots = shots_of(&path, &[0, 1, 2]);
    // a screen at 100×30 that shares no row with the chapter's
    shots[1].1 = vec!["x"; 30].join("\n");
    // a screen at 90×20, a size no block of the chapter prints
    shots.push(("01-small".to_owned(), vec!["y"; 20].join("\n")));
    assert_eq!(
        bless(&path, &[shots]),
        Err(vec!["shot-1".to_owned(), "01-small".to_owned()])
    );
    assert_eq!(read(&path), before);
}

/// Every screenshot each chapter's macro takes is a screen the chapter
/// prints, row for row, in the block of its own: the screenshots of a
/// macro come in the order of the chapter's blocks, and no two take the
/// same block.
///
/// With `VTIUM_CONFIG_BLESS` set, as `VTIUM_CONFIG_BLESS=1 cargo test -p
/// vtium-tui-review --test book`, the test writes each moved screen into
/// its chapter, in place, and passes. A moved screen's block is a block
/// that no other screenshot takes, after the block of the screenshot
/// before it and before the next one's, with the screen's number of rows
/// and at least half of those rows alike. The bless rewrites only that
/// block's rows. The *Marks* line under a block says which letters are
/// bold and which row is highlighted, which a text screenshot does not
/// show, so the bless keeps it as written and a person checks it against
/// the screen. Where a moved screen finds no block, the test names it,
/// leaves its chapter as it was, and fails.
#[test]
fn each_chapter_s_screens_are_the_book_s() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let blessing = std::env::var_os("VTIUM_CONFIG_BLESS").is_some();
    // each chapter's screenshots, a list for each macro in CHAPTERS' order
    let mut drawn: std::collections::BTreeMap<&str, Vec<Vec<(String, String)>>> =
        std::collections::BTreeMap::new();
    for chapter in CHAPTERS {
        let out = scratch(chapter.macro_file);
        let shots = play(chapter, Console::Vtium, &out.0);
        assert!(
            !shots.is_empty(),
            "{} takes no screenshot",
            chapter.macro_file
        );
        drawn.entry(chapter.file).or_default().push(shots);
    }
    let mut moved = Vec::new();
    let mut lost = Vec::new();
    for (name, macros) in &drawn {
        let file = format!("docs/design-notes/vtium-config/{name}");
        if blessing {
            match bless(&root.join(&file), macros) {
                Ok(written) => {
                    for (shot, line) in written {
                        eprintln!("{file}:{line}: wrote {shot}; check the Marks line under it");
                    }
                }
                Err(names) => lost.extend(names.into_iter().map(|n| format!("{file}: {n}"))),
            }
        } else {
            let chapter = read(&root.join(&file));
            moved.extend(
                redraw(&chapter, macros)
                    .moved
                    .into_iter()
                    .map(|(n, shot)| format!("{file}: {n}, which the TUI now draws as:\n{shot}")),
            );
        }
    }
    assert!(
        lost.is_empty(),
        "the bless finds no block for these screens, so it left their chapters as they were; replace each screen's block by hand:\n{}",
        lost.join("\n")
    );
    assert!(
        moved.is_empty(),
        "the book does not print these screens as the TUI draws them; rerun with VTIUM_CONFIG_BLESS=1 to write them into their chapters:\n{}",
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
            ("wait".to_owned(), draft("display-wait = 9")),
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
    let wait = machine
        .save("wait", &Plan::default())
        .expect("the question");
    match &wait.step {
        Step::Asks(q) => {
            assert_eq!(q.restart, [1]);
            assert_eq!(q.keys, ["display-wait"]);
            assert_eq!(q.reload, [1]);
        }
        other => panic!("{other:?}"),
    }
    // a yes restarts vtium there, once it reloaded
    let yes = Plan {
        after: After::Restart,
        ..Plan::default()
    };
    let restarted = machine.save("wait", &yes).expect("the save after a yes");
    match &restarted.step {
        Step::Done(Some(outcome)) => assert_eq!(outcome.applied, Applied::Done(vec![1])),
        other => panic!("{other:?}"),
    }
}
