//! The text of a check: the one form the reader writes into a plan, which
//! both runners read.

use vtium_use_cases::{Check, FileCheck};

/// The lines of `canonical-checks`, each a check in its one form.
fn canonical() -> Vec<&'static str> {
    include_str!("canonical-checks")
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect()
}

#[test]
fn each_check_writes_back_as_the_text_it_was_read_from() {
    for line in canonical() {
        let check = Check::parse(line).unwrap_or_else(|e| panic!("{line}: {e}"));
        assert_eq!(check.to_string(), line);
    }
}

/// The list names every form of check: the match below names each one, so
/// a new form fails to build here until the list gives its text.
#[test]
fn the_canonical_list_holds_every_form_of_check() {
    let mut kinds: Vec<&str> = canonical()
        .into_iter()
        .map(
            |line| match Check::parse(line).unwrap_or_else(|e| panic!("{e}")) {
                Check::Screen { .. } => "screen",
                Check::Said { .. } => "said",
                Check::File(FileCheck::Text { .. }) => "file text",
                Check::File(FileCheck::Value { .. }) => "file value",
                Check::File(FileCheck::Reaches { .. }) => "file reaches",
                Check::Console { .. } => "console",
                Check::Received { .. } => "received",
                Check::Exited(_) => "exited",
                Check::Field { .. } => "field",
                Check::Waiting(_) => "waiting",
                Check::CommandExited(_) => "command exited",
                Check::Baseline => "baseline",
                Check::Unchanged => "unchanged",
            },
        )
        .collect();
    kinds.sort_unstable();
    kinds.dedup();
    assert_eq!(
        kinds,
        [
            "baseline",
            "command exited",
            "console",
            "exited",
            "field",
            "file reaches",
            "file text",
            "file value",
            "received",
            "said",
            "screen",
            "unchanged",
            "waiting",
        ]
    );
}

/// Spacing carries no meaning between a check's words, so a check written
/// with more spaces reads as the same check, and writes as its one form.
/// The spaces inside a quoted text stay.
#[test]
fn a_check_with_more_spaces_writes_its_one_form() {
    for (written, form) in [
        ("changes  wait to be saved", "changes wait to be saved"),
        (
            " no change waits  to be saved ",
            "no change waits to be saved",
        ),
        (
            "the screen  matches its   baseline",
            "the screen matches its baseline",
        ),
        (
            "field  \"Font set\"   shows  \"mono\"",
            "field \"Font set\" shows \"mono\"",
        ),
        ("screen  shows \"a  b\"", "screen shows \"a  b\""),
        ("console   draws\tmono", "console draws mono"),
        ("command exited  2", "command exited 2"),
        (
            "draft  head  console  font-name   mono",
            "draft head console font-name mono",
        ),
        (
            "draft input  USB   Keyboard reaches  roams",
            "draft input USB Keyboard reaches roams",
        ),
    ] {
        let check = Check::parse(written).unwrap_or_else(|e| panic!("{written}: {e}"));
        assert_eq!(check.to_string(), form, "{written:?}");
    }
}

// `console runs NAME` holds where the console runs a display group of
// that name among others, and every other fact of the console holds only
// as its whole value.
#[test]
fn a_runs_check_holds_for_any_display_group_the_console_runs() {
    use vtium_use_cases::Fact;
    assert!(Fact::Runs.holds("console display-group-1", "display-group-1"));
    assert!(!Fact::Runs.holds("console display-group-10", "display-group-1"));
    assert!(!Fact::Runs.holds("", "console"));
    assert!(Fact::Palette.holds("vga", "vga"));
    assert!(!Fact::Palette.holds("vga nord", "vga"));
}
