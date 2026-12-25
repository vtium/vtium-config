//! The store of the acceptance test cases' screen baselines: how a screen
//! is masked, how it is judged against its baseline, how a bless run
//! writes and lists a baseline, and the strays the store refuses.

use std::collections::BTreeSet;
use std::path::PathBuf;

use vtium_use_cases::Check;
use vtium_use_cases::baselines::{
    self, BLESS, Judged, Store, TEMPORARY, TIME, UNAPPROVED, WRITTEN, mask,
};

/// A store of this test's own, empty, under the build's scratch folder.
fn store(name: &str) -> Store {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("use-cases-baselines")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the store's folder");
    Store { dir }
}

#[test]
fn the_check_reads_and_names_its_baseline_by_case_and_step() {
    assert_eq!(
        Check::parse("the screen matches its baseline"),
        Ok(Check::Baseline)
    );
    assert!(Check::parse("the screen matches its baselines").is_err());
    assert_eq!(
        baselines::name("looks/create-a-new-look", 6),
        "looks/create-a-new-look/step-6"
    );
    let s = Store::of(&PathBuf::from("/c/acceptance"));
    assert_eq!(
        s.path("looks/create-a-new-look/step-6"),
        PathBuf::from("/c/acceptance/baselines/looks/create-a-new-look/step-6.txt")
    );
}

/// Two runs of one case in two checkouts: the machine's folder differs,
/// in full and where the screen cuts it short, and so does the time of a
/// version. Masked, the two screens are one.
#[test]
fn the_masks_leave_two_runs_alike() {
    let run = |tmp: &str, time: &str| {
        let cut = format!("{}…", &tmp[..tmp.len() - 9]);
        format!(
            " Text   {cut} ● active \n File {tmp}/machine/etc/vtium/vtium.conf  \n The version of {time} ──\n tail …s/vtium-use-cases/fonts/mono.bdf\n"
        )
    };
    let a = run(
        "/data/1/cargo/auto/a1/49f2/tmp/use-cases/fonts--x",
        "2026-12-15 18:26",
    );
    let b = run(
        "/home/someone/vtium/target/tmp/use-cases/fonts--x",
        "2027-01-02 03:04",
    );
    assert_ne!(a, b);
    let ma = mask(&a, "/data/1/cargo/auto/a1/49f2/tmp/use-cases/fonts--x");
    let mb = mask(&b, "/home/someone/vtium/target/tmp/use-cases/fonts--x/");
    assert_eq!(ma, mb);
    // the cut path's room keeps its width, so what follows stays in place
    assert!(ma.contains(&format!(" Text   {TEMPORARY}…   ")), "{ma}");
    let column = |s: &str| {
        let row = s.lines().next().unwrap_or_default();
        row.find('●').map(|b| row[..b].chars().count())
    };
    assert_eq!(
        column(&a),
        column(&ma),
        "the column of ● after the cut path"
    );
    assert!(
        ma.contains(&format!(" File {TEMPORARY}/machine/etc/vtium/vtium.conf")),
        "{ma}"
    );
    assert!(ma.contains(&format!("The version of {TIME} ──")), "{ma}");
    // the tail of a path cut at its start is the case's own, and stays
    assert!(
        ma.contains(" tail …s/vtium-use-cases/fonts/mono.bdf"),
        "{ma}"
    );
    // each row keeps its width
    for (row, masked) in a.split('\n').zip(ma.split('\n')) {
        assert_eq!(row.chars().count(), masked.chars().count(), "{masked:?}");
    }
    // what is no time and no start of the folder stays as it is
    let plain = " 12026-12-15 18:26 /data/2 /…  /dx…\n";
    assert_eq!(mask(plain, "/data/1/x"), plain);
}

/// A path in the machine's folder that the screen cuts short in a room of
/// one width, as Save's whole file does. How much of the case's own
/// folders shows before the cut depends on the length of the machine's
/// folder, so masked, the row is the same for a folder of any length.
#[test]
fn a_path_cut_below_the_folder_reads_alike_whatever_the_folder_s_length() {
    let row = |folder: &str| {
        let path = format!("{folder}/machine/usr/local/share/fonts/wide.bdf");
        let shown: String = path.chars().take(50).collect();
        mask(&format!("│  +{shown}… │ ● active"), folder)
    };
    let want = format!("│  +{TEMPORARY}…{} │ ● active", " ".repeat(32));
    // cut in the case's folders, at the end of the machine's, and in it
    for len in [20, 35, 49, 50, 51, 80] {
        assert_eq!(row(&format!("/{}", "x".repeat(len - 1))), want, "{len}");
    }
    // a path that shows whole keeps what follows the folder, also in a row
    // that cuts something else short
    assert_eq!(
        mask("/tmp/x/etc is a lo… ", "/tmp/x"),
        format!("{TEMPORARY}/etc is a lo… ")
    );
}

#[test]
fn a_moved_screen_fails_with_the_rows_that_moved() {
    let s = store("moved");
    let name = "looks/a/step-2";
    std::fs::create_dir_all(s.path(name).parent().expect("a folder")).expect("the folder");
    std::fs::write(s.path(name), "Looks\n  Name  big\n[q] Quit\n").expect("the baseline");
    assert_eq!(
        s.judge(name, "Looks\n  Name  big\n[q] Quit\n", false),
        Ok(Judged::Matches)
    );
    let e = s
        .judge(name, "Looks\n  Name  small\n[q] Quit\n", false)
        .expect_err("the screen moved");
    assert!(
        e.starts_with("the screen moved from its baseline looks/a/step-2, at "),
        "{e}"
    );
    assert!(
        e.contains(&format!("with {BLESS}=1 the run writes it again")),
        "{e}"
    );
    assert!(e.ends_with("row 2:\n-   Name  big\n+   Name  small"), "{e}");
}

#[test]
fn a_missing_baseline_fails_and_a_bless_run_writes_it_unapproved() {
    let s = store("missing");
    let name = "fonts/b/step-7";
    let e = s.judge(name, "Fonts\n", false).expect_err("no baseline");
    assert!(
        e.starts_with("the screen has no baseline fonts/b/step-7, at "),
        "{e}"
    );
    assert!(!s.path(name).exists());
    assert_eq!(s.judge(name, "Fonts\n", true), Ok(Judged::Written));
    assert_eq!(
        std::fs::read_to_string(s.path(name)).expect("written"),
        "Fonts\n"
    );
    assert_eq!(s.unapproved(), Ok(vec![name.to_owned()]));
    let list = std::fs::read_to_string(s.dir.join(UNAPPROVED)).expect("the list");
    assert!(list.starts_with("# "), "{list}");
    assert!(list.ends_with(&format!("\n{name}\t{WRITTEN}\n")), "{list}");
    // the next run matches, and a bless run that writes it again lists it once
    assert_eq!(s.judge(name, "Fonts\n", false), Ok(Judged::Matches));
    assert_eq!(s.judge(name, "Fonts 2\n", true), Ok(Judged::Written));
    assert_eq!(s.unapproved(), Ok(vec![name.to_owned()]));
}

/// An unapproved baseline that moved is reported and fails nothing; once
/// the maintainer approves it, its row goes, and a move fails.
#[test]
fn an_unapproved_baseline_that_moved_is_reported_and_fails_nothing() {
    let s = store("unapproved");
    let name = "install/c/step-3";
    assert_eq!(s.judge(name, "one\n", true), Ok(Judged::Written));
    assert_eq!(
        s.judge(name, "two\n", false),
        Ok(Judged::Moved("row 1:\n- one\n+ two".to_owned()))
    );
    // approved: the row goes
    std::fs::write(s.dir.join(UNAPPROVED), "# head\n").expect("the list");
    assert!(s.judge(name, "two\n", false).is_err());
    // a row that is not the key, a tab and why fails
    std::fs::write(s.dir.join(UNAPPROVED), "install/c/step-3\n").expect("the list");
    let e = s.unapproved().expect_err("a row without why");
    assert!(
        e.ends_with(":1: this row has no tab. A row is the key, a tab and the reason."),
        "{e}"
    );
}

#[test]
fn a_baseline_no_check_names_and_a_row_that_names_no_baseline_are_strays() {
    let s = store("strays");
    assert_eq!(s.judge("looks/a/step-2", "a\n", true), Ok(Judged::Written));
    assert_eq!(s.judge("looks/a/step-5", "b\n", true), Ok(Judged::Written));
    let named: BTreeSet<String> = ["looks/a/step-2".to_owned(), "looks/a/step-5".to_owned()].into();
    assert_eq!(s.strays(&named), Ok(Vec::new()));
    let one: BTreeSet<String> = ["looks/a/step-2".to_owned()].into();
    let strays = s.strays(&one).expect("the store reads");
    assert_eq!(strays.len(), 1, "{strays:?}");
    assert!(
        strays[0].starts_with("the baseline looks/a/step-5, at ")
            && strays[0].ends_with("is named by no case's check `the screen matches its baseline`"),
        "{strays:?}"
    );
    std::fs::remove_file(s.path("looks/a/step-5")).expect("removed");
    let strays = s.strays(&named).expect("the store reads");
    assert_eq!(strays.len(), 1, "{strays:?}");
    assert!(
        strays[0].ends_with("lists looks/a/step-5, which is no baseline"),
        "{strays:?}"
    );
}
