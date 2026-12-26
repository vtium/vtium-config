//! The font states that every tab reads from the shared state, judged in
//! one place and worked out again by update after each message that
//! changes what they judge from.
//!
//! Each test runs the TUI the binary runs, the six tabs in
//! vtium-config-tui's App, over the screen map's machine with a family of
//! fonts more on disk in a folder of its own, and reads what the Fonts
//! tab and the Looks tab draw after one message: a change, Undo, F5's read
//! of the batch, the font helper's descriptions, or an install of the
//! person's own fonts of which some are installed already.
//!
//! References:
//! - ADR-1206 D2, its note of 2026-11-28: `shared` holds the font states, one step of update recomputes them, and no tab keeps a copy.
//! - ADR-1205 D5: Space activates the family and queues its missing system copies in one change.

#[path = "common/bench.rs"]
mod bench;

use bench::Bench;
use std::path::{Path, PathBuf};

use vtium_config_core::apply::Placement;
use vtium_config_core::batch::{Folders, Start, View};
use vtium_config_core::discover::{Described, Place};
use vtium_config_core::document::{Change, Edit, FontSetEdit};
use vtium_config_core::fixture;
use vtium_config_core::fontuse::State;
use vtium_config_core::found::fonts::{Filter, FontFile, Fonts};
use vtium_config_core::found::{Kind, Origin, Resource};
use vtium_config_core::ui::Shared;
use vtium_config_core::ui::shared::FontReads;
use vtium_config_tui::app::{Event, Size};
use vtium_config_tui::live::helper::Helped;
use vtium_config_tui::live::machine::{Readied, Ready};
use vtium_font_helper::describe::{Description, Face, Format};

/// The family of fonts the tests add, by the name a font set gives it.
const FAMILY: &str = "Test Cove";

/// The family's styles, each with its file's name.
const STYLES: [(&str, &str); 4] = [
    ("Regular", "TestCove-Regular.ttf"),
    ("Bold", "TestCove-Bold.ttf"),
    ("Italic", "TestCove-Italic.ttf"),
    ("ExtraLight", "TestCove-ExtraLight.ttf"),
];

/// The styles whose system copy is on disk already with the same bytes,
/// as an earlier install left them.
const COPIED: [&str; 2] = ["TestCove-Regular.ttf", "TestCove-ExtraLight.ttf"];

/// The machine's folders for one test: the person's own fonts and the
/// system fonts folder, under a folder of the test's own.
struct Disk {
    root: PathBuf,
}

impl Disk {
    fn new(name: &str) -> Disk {
        let root =
            std::env::temp_dir().join(format!("vtium-font-states-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for dir in ["own", "system"] {
            std::fs::create_dir_all(root.join(dir)).unwrap_or_else(|e| panic!("{dir}: {e}"));
        }
        Disk { root }
    }

    fn own(&self, file: &str) -> PathBuf {
        self.root.join("own").join(file)
    }

    fn system(&self, file: &str) -> PathBuf {
        self.root.join("system").join(file)
    }
}

impl Drop for Disk {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// A font file the scan found at `path`, trusted, in the person's own
/// folder where `own` holds and else in the system's.
fn file(path: &Path, own: bool) -> FontFile {
    file_judged(path, own, Ok(()))
}

/// A font file the scan found at `path`, with the trust rule's verdict
/// `trust`, in the person's own folder where `own` holds and else in the
/// system's.
fn file_judged(path: &Path, own: bool, trust: Result<(), String>) -> FontFile {
    FontFile {
        resource: Resource {
            path: path.to_path_buf(),
            kind: Kind::Font,
            trust,
            own,
            hidden: false,
            origin: Origin::Nothing,
        },
        place: if own { Place::User } else { Place::System },
        duplicate: None,
        described: None,
        asked: false,
    }
}

/// What the font helper says of a file of the family in `style`.
fn described(style: &str) -> Described {
    Described::Font(Description {
        format: Format::OpenType,
        faces: vec![Face {
            family: FAMILY.to_owned(),
            style: style.to_owned(),
            version: Some("1.0".to_owned()),
            outline: true,
            monospaced: true,
            scripts: vec!["Latin"],
            groups: Vec::new(),
            strikes: Vec::new(),
            codepoints: 200,
            coverage: vec![(0x20, 0x7e)],
            coverage_cut: false,
        }],
    })
}

/// What the loop reads of the machine whose fonts are `fonts`: the
/// fixture's batch as `base` reads it, with `listed` activated by the
/// batch file too, and the system fonts folder `system`.
fn reads(base: &FontReads, fonts: &Fonts, system: &Path, listed: &[PathBuf]) -> FontReads {
    let mut batch = String::new();
    for f in fonts.files() {
        let path = f.path();
        if base.view.batch().holds(path) || listed.iter().any(|l| l == path) {
            batch.push_str(&format!("{}\n", path.display()));
        } else if base.view.off(path) == Some(vtium_config_core::batch::Off::BatchFile)
            && let Some(line) = vtium_settings::batch::off_line(path)
        {
            batch.push_str(&format!("{line}\n"));
        }
    }
    let start = Start {
        fresh: vtium_settings::batch::Batch::default(),
        folders: Folders {
            package: PathBuf::from("/nonexistent/vtium-fixture/package-lists"),
            admin: PathBuf::from("/nonexistent/vtium-fixture/batch.d"),
        },
        trust: vtium_settings::Trust::running_as(0),
    };
    FontReads {
        view: View::new(Some(batch.as_bytes()), &start),
        system_fonts: Some(system.to_path_buf()),
        ..base.clone()
    }
}

/// Where the family's files are on the machine of a test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    /// In the person's own folder, with a system copy of the same bytes
    /// of the styles in [`COPIED`].
    Own,
    /// In the system fonts folder, trusted, none of them active.
    System,
    /// In the person's home folder, with no system copy, each file
    /// judged by the trust rule as the scan judged a font there before:
    /// the home folder belongs to the person, not to root.
    Home,
}

/// The screen map's machine with the family on disk as `family` says,
/// every file described by the font helper where `described_too` holds,
/// and the look `cove`, whose font set `cove` names the family.
fn machine(dirs: &Disk, family: Family, described_too: bool) -> Shared {
    let mut shared = fixture::padnoir::shared();
    let mut files = shared.found.fonts.files().to_vec();
    let mut answers: Vec<(PathBuf, Described)> = files
        .iter()
        .filter_map(|f| Some((f.path().to_path_buf(), f.described.clone()?)))
        .collect();
    for (style, name) in STYLES {
        let bytes = format!("the bytes of {name}");
        let path = match family {
            Family::Own => {
                let own = dirs.own(name);
                std::fs::write(&own, &bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
                if COPIED.contains(&name) {
                    let copy = dirs.system(name);
                    std::fs::write(&copy, &bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
                    files.push(file(&copy, false));
                    answers.push((copy, described(style)));
                }
                files.push(file(&own, true));
                own
            }
            Family::Home => {
                let own = dirs.own(name);
                std::fs::write(&own, &bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
                files.push(file_judged(&own, true, Err(home_refusal(dirs, &own))));
                own
            }
            Family::System => {
                let path = dirs.system(name);
                std::fs::write(&path, &bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
                files.push(file(&path, false));
                path
            }
        };
        if described_too {
            answers.push((path, described(style)));
        }
    }
    let mut fonts = Fonts::new(files);
    fonts.describe(answers);
    shared.found.fonts = fonts;
    let base = shared
        .fonts
        .reads()
        .cloned()
        .unwrap_or_else(|| panic!("the fixture's reads"));
    let first = reads(&base, &shared.found.fonts, &dirs.root.join("system"), &[]);
    shared.read_fonts(first);
    let text = format!(
        "{}[look cove]\nfont-name = cove\n",
        shared.document().text()
    );
    let made = shared.change(Change::new(
        "the look cove",
        Edit::All(vec![
            Edit::Text(text),
            Edit::FontSet {
                frit: "cove".to_owned(),
                edit: FontSetEdit::Keep(format!("source=font:{FAMILY}\n")),
            },
        ]),
    ));
    assert!(made.is_ok(), "{made:?}");
    shared
}

/// The rows of the Fonts tab's list that show a file of the family, once
/// `?` filters the list to it and Enter keeps the filter, and how many of
/// its files Active fonts lists below the divider.
fn family_rows(bench: &mut Bench) -> (Vec<String>, usize) {
    bench.keys("1 Home");
    // Close All families if a previous search opened it. File types
    // sits one row above it.
    if !bench
        .screen()
        .contains(vtium_config_tab_fonts::words::show(Filter::All))
    {
        bench.keys("End Left Up Enter");
    }
    bench.keys("?");
    bench.typing("TestCove");
    bench.keys("Enter");
    let screen = bench.screen();
    let tree = file_rows(&screen);
    let listed = screen
        .lines()
        .map(|l| l.split('│').next().unwrap_or_default())
        .find_map(|l| {
            l.split_once(vtium_config_tab_fonts::words::ACTIVE_FONTS)
                .map(|(_, rest)| rest.to_owned())
        })
        .and_then(|rest| rest.split_whitespace().next()?.parse().ok())
        .unwrap_or(0);
    bench.keys("Esc");
    (tree, listed)
}

/// The rows of `screen`'s list that name a file of the family, the list's
/// pane alone.
fn file_rows(screen: &str) -> Vec<String> {
    screen
        .lines()
        .map(|l| l.split('│').next().unwrap_or_default().to_owned())
        .filter(|l| l.contains("TestCove-"))
        .collect()
}

/// The Looks tab's row of the look `cove`, with its mark where its fonts
/// are not all active, and the side card's line of its fonts, empty where
/// the card shows none, as it shows none while every font is active. The
/// list starts with the look big, so one Down from Home highlights cove.
/// The menu bar's row is passed over, since its tabs start with Fonts.
fn look_rows(bench: &mut Bench) -> (String, String) {
    bench.keys("3 Home Down");
    let screen = bench.screen();
    let row = screen
        .lines()
        .find(|l| l.trim_start().starts_with("cove"))
        .map(|l| l.split('│').next().unwrap_or_default().trim().to_owned())
        .unwrap_or_else(|| panic!("no row of the look cove:\n{screen}"));
    let fonts = screen
        .lines()
        .skip(1)
        .find_map(|l| {
            l.split('│')
                .nth(1)
                .filter(|c| c.trim_start().starts_with("Fonts"))
        })
        .map(|c| c.trim().to_owned())
        .unwrap_or_default();
    (row, fonts)
}

/// Whether every row of `rows` marks its font active.
fn all_active(rows: &[String]) -> bool {
    use vtium_config_core::fontuse::words;
    !rows.is_empty()
        && rows.iter().all(|r| {
            r.contains(words::ACTIVE)
                && !r.contains(words::NOT_ACTIVE)
                && !r.contains(words::NOT_USABLE_YET)
        })
}

/// Whether no row of `rows` marks its font active.
fn none_active(rows: &[String]) -> bool {
    use vtium_config_core::fontuse::words;
    !rows.is_empty() && rows.iter().all(|r| !r.contains(words::ACTIVE))
}

/// The look's row and its card's line of fonts say every font of the
/// look is active: no mark beside the name, and no count on the card.
fn look_all_active(row: &str, fonts: &str) -> bool {
    use vtium_config_tab_looks::words::fonts_not_active;
    row == "cove" && !(1..=STYLES.len() + 2).any(|n| fonts.contains(&fonts_not_active(n)))
}

/// The family of the person's own fonts, two of whose styles have a copy
/// with the same bytes in the system fonts folder already, as an earlier
/// install left them. One Space activates every style in the Fonts tree,
/// under Active fonts and on the card of the look whose font set names
/// the family. The install copies only the two styles with no copy, and
/// activates all four copies.
#[test]
fn a_family_installed_where_some_copies_exist_shows_every_style_active() {
    let dirs = Disk::new("copies");
    let mut bench = Bench::new(machine(&dirs, Family::Own, true), (100, 30));
    bench.keys("1 Home ?");
    bench.typing("Test Cove");
    bench.keys("Enter");
    let original = bench.app.shared().document().content().active.clone();
    bench.keys("Space");
    assert_eq!(bench.app.node(), "fonts");
    let active = &bench.app.shared().document().content().active;
    assert_eq!(active.installs().count(), 2, "{}", bench.screen());
    for (_, name) in STYLES {
        assert_eq!(
            active.install_of(&dirs.own(name)).is_none(),
            COPIED.contains(&name)
        );
    }
    // The draft already uses this font. Deactivation asks first.
    bench.keys("Space y");
    assert_eq!(bench.app.shared().document().content().active, original);
    bench.keys("Ctrl-Z");
    for (_, name) in STYLES {
        assert_eq!(
            bench.app.shared().font_state(&dirs.own(name)),
            Some(&State::Active),
            "{name}"
        );
    }
    let (tree, listed) = family_rows(&mut bench);
    assert_eq!(
        tree.len(),
        6,
        "four files of your own, two copies: {tree:#?}"
    );
    assert!(all_active(&tree), "{tree:#?}");
    assert_eq!(listed, 6, "every file under Active fonts");
    let (row, fonts) = look_rows(&mut bench);
    assert!(look_all_active(&row, &fonts), "{row} | {fonts}");
}

/// Activate on the look's card activates Regular, Bold and Italic in
/// both tabs. ExtraLight stays off. Undo puts both tabs back.
#[test]
fn a_change_and_its_undo_reach_both_tabs() {
    let dirs = Disk::new("change");
    let mut bench = Bench::new(machine(&dirs, Family::System, true), (100, 30));
    let (tree, _) = family_rows(&mut bench);
    assert!(none_active(&tree), "{tree:#?}");
    bench.keys("3 Home Down Enter");
    bench.keys("A");
    bench.keys("Esc");
    let (row, fonts) = look_rows(&mut bench);
    assert!(look_all_active(&row, &fonts), "{row} | {fonts}");
    let (tree, listed) = family_rows(&mut bench);
    let (extra, used): (Vec<_>, Vec<_>) = tree.into_iter().partition(|r| r.contains("ExtraLight"));
    assert!(none_active(&extra), "{extra:#?}");
    assert!(all_active(&used), "{used:#?}");
    assert_eq!(listed, 3, "only the styles the look uses");
    bench.keys("Ctrl-Z");
    let (row, fonts) = look_rows(&mut bench);
    assert!(!look_all_active(&row, &fonts), "{row} | {fonts}");
    let (tree, listed) = family_rows(&mut bench);
    assert!(none_active(&tree), "{tree:#?}");
    assert_eq!(listed, 0, "none under Active fonts");
}

/// F5 reads the batch again, and a batch that now activates the family,
/// as a package's install may, shows it active in both tabs after the
/// read alone.
#[test]
fn f5_s_read_of_the_batch_reaches_both_tabs() {
    let dirs = Disk::new("f5");
    let shared = machine(&dirs, Family::System, true);
    let base = shared
        .fonts
        .reads()
        .cloned()
        .unwrap_or_else(|| panic!("the reads"));
    let listed: Vec<PathBuf> = STYLES.iter().map(|(_, n)| dirs.system(n)).collect();
    let reread = reads(
        &base,
        &shared.found.fonts,
        &dirs.root.join("system"),
        &listed,
    );
    let mut bench = Bench::new(shared, (100, 30));
    let (row, fonts) = look_rows(&mut bench);
    assert!(!look_all_active(&row, &fonts), "{row} | {fonts}");
    bench.reread = Some(reread);
    bench.keys("1 F5");
    let (tree, _) = family_rows(&mut bench);
    assert!(all_active(&tree), "{tree:#?}");
    let (row, fonts) = look_rows(&mut bench);
    assert!(look_all_active(&row, &fonts), "{row} | {fonts}");
}

/// Before the font helper describes the family's files, only the file
/// named for the family's Regular stands for it, and the batch activates
/// it, so the look's fonts are all active. Once the descriptions arrive,
/// the look counts Bold and Italic as inactive. The Fonts tab names
/// the look as their user.
#[test]
fn the_font_helper_s_descriptions_reach_both_tabs() {
    let dirs = Disk::new("helper");
    let mut shared = machine(&dirs, Family::System, false);
    let base = shared
        .fonts
        .reads()
        .cloned()
        .unwrap_or_else(|| panic!("the reads"));
    let regular = dirs.system("TestCove-Regular.ttf");
    let first = reads(
        &base,
        &shared.found.fonts,
        &dirs.root.join("system"),
        &[regular],
    );
    shared.read_fonts(first);
    let mut bench = Bench::new(shared, (100, 30));
    let (row, fonts) = look_rows(&mut bench);
    assert!(look_all_active(&row, &fonts), "{row} | {fonts}");
    let bold = |tree: &[String]| {
        tree.iter()
            .find(|r| r.contains("TestCove-Bold"))
            .cloned()
            .unwrap_or_default()
    };
    let (tree, _) = family_rows(&mut bench);
    assert!(!bold(&tree).contains("cove"), "{tree:#?}");
    let answers = STYLES
        .iter()
        .map(|(style, name)| (dirs.system(name), described(style)))
        .collect();
    bench.event(Event::Helped(Helped::Described(
        vtium_config_core::discover::Update::Rows(bench.app.description_attempt(), answers),
    )));
    let (row, fonts) = look_rows(&mut bench);
    // the look's name, and its state in a column of its own
    let state = vtium_config_tab_looks::words::fonts_not_active(2);
    assert!(
        row.starts_with("cove  ") && row.ends_with(&state),
        "{row} | {fonts}"
    );
    let (tree, _) = family_rows(&mut bench);
    assert!(bold(&tree).contains("cove"), "{tree:#?}");
}

/// What the trust rule says of the font file `path` in the person's home
/// folder `dirs`, which the person owns: the words of `vtium
/// check-config`, with the command that would give the home folder to
/// root.
fn home_refusal(dirs: &Disk, path: &Path) -> String {
    let home = dirs.root.display();
    format!(
        "{}: vtium treats this file as missing because \"{home}\" belongs to user 1000, not to root. Run `chown root:root {home}` to make root the owner.",
        path.display()
    )
}

/// The words of `screen`'s side pane, right of the list's divider, one
/// space apart, so a sentence the pane wraps reads whole.
fn side(screen: &str) -> String {
    screen
        .lines()
        .skip(2)
        .filter_map(|l| l.split('│').nth(1))
        .flat_map(str::split_whitespace)
        .collect::<Vec<_>>()
        .join(" ")
}

/// The words of `screen`, one space apart.
fn flat(screen: &str) -> String {
    screen.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A font in the person's home folder is no trust problem. The home
/// folder belongs to the person, so the trust rule refuses each file
/// there and names `chown root:root` on the home folder, which would give
/// the person's home to root. vtium-config says instead, once, that vtium
/// draws only fonts installed for everyone and that Space installs the
/// font for everyone when the person saves; the top row counts no problem
/// for it, and no screen gives the chown advice.
#[test]
fn a_font_in_your_home_folder_is_nothing_to_fix_and_gets_no_chown_advice() {
    let dirs = Disk::new("home");
    let shared = machine(&dirs, Family::Home, true);
    let problems: Vec<String> = vtium_config_tui::sheets::problems::gather(&shared)
        .into_iter()
        .map(|p| format!("{} {}", p.line, p.more.unwrap_or_default()))
        .filter(|p| p.contains("TestCove"))
        .collect();
    assert_eq!(problems, Vec::<String>::new(), "no problem to fix");
    let mut bench = Bench::new(shared, (100, 30));
    let mut screens: Vec<(String, String)> = Vec::new();
    // the configuration's row, under the filter line, and its facts
    bench.keys("1 Home Down");
    let row = bench.screen();
    screens.push(("the configuration's row".to_owned(), row.clone()));
    let top = row.lines().next().unwrap_or_default();
    assert!(
        !top.contains("problem"),
        "the top row counts no problem: {top}"
    );
    let mark = row
        .lines()
        .map(|l| l.split('│').next().unwrap_or_default())
        .find(|l| l.contains("not all active"))
        .unwrap_or_default();
    assert!(
        !mark.contains("trust") && mark.contains("fonts: 1 in your home"),
        "the configuration's row: {mark}"
    );
    let facts = side(&row);
    let once = vtium_config_core::fontuse::words::HOME_DRAWS;
    assert_eq!(facts.matches(once).count(), 1, "{facts}");
    assert_eq!(
        facts.matches("Test Cove").count(),
        1,
        "the font once: {facts}"
    );
    // Activate needed fonts' message, and the message in full
    bench.keys("A");
    screens.push(("Activate needed fonts".to_owned(), bench.screen()));
    bench.keys("F1");
    let full = bench.screen();
    assert_eq!(flat(&full).matches(once).count(), 1, "{full}");
    screens.push(("the message in full".to_owned(), full));
    bench.keys("Esc");
    // each file of the family in the tree by file type, and its detail
    bench.keys("End Up Enter ?");
    bench.typing("TestCove");
    bench.keys("Enter Home");
    for n in 0..8 {
        bench.keys("Down");
        screens.push((format!("the tree, {n} down"), bench.screen()));
    }
    for (at, screen) in &screens {
        let words = flat(screen);
        assert!(!words.contains("chown"), "{at}:\n{screen}");
        let fails = vtium_config_core::fontuse::words::FAILS_TRUST;
        assert!(!words.contains(fails), "{at}:\n{screen}");
        assert!(!words.contains("fail trust"), "{at}:\n{screen}");
    }
}

/// The question before the person's own fonts are installed for everyone
/// shows each copy it makes, or counts those it has no room for, and its
/// last line, at 80 by 25.
#[test]
fn the_install_question_shows_each_copy_or_counts_the_rest() {
    let dirs = Disk::new("question");
    let mut bench = Bench::new(machine(&dirs, Family::Home, true), (100, 30));
    bench.event(Event::Resize(Size::grid(80, 25)));
    let name = |i: usize| format!("TestCove-Style{i}.ttf");
    let fonts = (0..12)
        .map(|i| Ready {
            source: dirs.own(&name(i)),
            target: dirs.system(&name(i)),
            placement: Placement::New,
        })
        .collect();
    bench.event(Event::FontReady(Ok(Readied {
        name: FAMILY.to_owned(),
        fonts,
    })));
    let screen = bench.screen();
    let words = flat(&screen);
    let shown = (0..12)
        .filter(|&i| words.contains(&format!("Copy {} to", name(i))))
        .count();
    assert!(shown > 0, "{screen}");
    if shown < 12 {
        let more = format!("{} more fonts.", 12 - shown);
        assert!(
            words.contains(&more),
            "{shown} of 12 shown, and no {more:?}:\n{screen}"
        );
    }
    assert!(words.contains("Nothing is copied yet."), "{screen}");
}

#[path = "common/scan.rs"]
mod scan;

#[test]
fn a_withdrawn_batch_cannot_replace_a_new_answer_or_change_the_draft() {
    use vtium_config_core::discover::Update;
    use vtium_config_core::specimen::Helper;
    use vtium_config_core::ui::Effect;

    for last in [2, 3] {
        let dirs = Disk::new("withdraw");
        let mut shared = machine(&dirs, Family::System, false);
        shared.found.fonts = Fonts::new(
            (0..257)
                .map(|i| file(&dirs.system(&format!("TestCove-{i:03}.ttf")), false))
                .collect(),
        );
        let draft = shared.document().clone();
        let mut bench = Bench::new(shared, (110, 32));
        let scan = bench
            .app
            .event(Event::Timeout)
            .into_iter()
            .chain(bench.app.event(Event::FirstShown(None)))
            .find_map(|e| {
                if let Effect::Describe(s) = e {
                    Some(s)
                } else {
                    None
                }
            })
            .expect("the tab asks");
        let first = scan.attempt;
        let program = dirs.root.join("helper");
        scan::helper(&program, &[1, 2, 2, last]);
        let selected = |bench: &Bench| {
            let tab = bench.app.tabs()[0].searchable().unwrap();
            let at = tab.highlighted().expect("a highlighted file");
            let file = tab.text(at, 1).expect("the file");
            assert!(file.contains("TestCove-011"), "{file}");
        };
        let mut reset = false;
        let mut late = None;
        scan.show(&Helper::at(program), None, |update| {
            if matches!(update, Update::Reset(_)) {
                assert!(!reset);
                reset = true;
                bench.keys("1 End Enter ?");
                bench.typing("TestCove-011");
                bench.keys("Enter");
                let shown = bench.screen();
                selected(&bench);
                assert!(
                    shown.contains("TestCove-011") && shown.contains("OLD"),
                    "{shown}"
                );
                bench.event(Event::Helped(Helped::Described(update)));
                assert_eq!(bench.app.shared().found.fonts.waiting().count(), 257);
                assert!(!bench.screen().contains("OLD"), "{}", bench.screen());
                assert!(side(&bench.screen()).contains(vtium_config_tab_fonts::words::DESCRIBING));
                selected(&bench);
                bench.event(Event::Helped(Helped::Described(late.clone().unwrap())));
                assert_eq!(
                    bench.app.shared().found.fonts.waiting().count(),
                    257,
                    "late first batch"
                );
            } else {
                if matches!(&update,Update::Rows(a,_) if *a == first) && late.is_none() {
                    late = Some(update.clone());
                }
                bench.event(Event::Helped(Helped::Described(update)));
            }
            assert_eq!(bench.app.shared().document(), &draft);
        });
        assert!(reset);
        selected(&bench);
        bench.event(Event::Helped(Helped::Described(late.unwrap())));
        let files = bench.app.shared().found.fonts.files();
        assert!(
            files[..256]
                .iter()
                .all(|f| matches!(&f.described,Some(Described::NotAFont(s)) if s=="NEW"))
        );
        let expected = if last == 2 {
            Described::NotAFont("NEW".into())
        } else {
            Described::Unknown(vtium_config_core::words::HELPER_CHANGED.into())
        };
        assert_eq!(files[256].described.as_ref(), Some(&expected));
        let shown = bench.screen();
        assert!(
            shown.contains("TestCove-011") && shown.contains("NEW"),
            "{shown}"
        );
        assert_eq!(bench.app.shared().document(), &draft);
    }
}
