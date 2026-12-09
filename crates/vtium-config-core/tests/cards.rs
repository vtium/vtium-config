//! The help cards as they print: the three cards ADR-1407 D3 shows, the
//! root card, `library` and the leaf `library take look`, each compared
//! with its snapshot in `tests/cards/` at 80 columns and at 50, and every
//! card of the tree held to its width and to its parts' order.
//!
//! `VTIUM_CONFIG_BLESS=1` writes a snapshot that differs; a person reads
//! the change row by row before it is committed.
//!
//! References:
//! - ADR-1407 D3: a card's parts, their order, the width, and the root
//!   card's groups.
//! - ADR-1407 D11, C2: the three cards of D3 as snapshots.

use std::path::PathBuf;

use vtium_config_core::help::card;
use vtium_config_widgets::contract;

/// The snapshot `name` in `tests/cards/`.
fn snapshot(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/cards")
        .join(name)
}

/// Compares `text` with the snapshot `name`, or writes it under
/// `VTIUM_CONFIG_BLESS`.
fn check(name: &str, text: &str) {
    let path = snapshot(name);
    if std::env::var_os("VTIUM_CONFIG_BLESS").is_some() {
        std::fs::write(&path, text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        return;
    }
    let want = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "{}: {e}; rerun with VTIUM_CONFIG_BLESS=1 to write it",
            path.display()
        )
    });
    assert_eq!(
        text,
        want,
        "{} differs; rerun with VTIUM_CONFIG_BLESS=1 to write it",
        path.display()
    );
}

/// The node with the id `id`.
fn node(id: &str) -> &'static contract::CommandNode {
    contract::command(id).unwrap_or_else(|| panic!("no node {id}"))
}

#[test]
fn the_three_cards_of_d3_match_their_snapshots() {
    for (id, name) in [
        ("vtium-config", "root"),
        ("library", "library"),
        ("library.take.look", "library-take-look"),
    ] {
        for width in [80, 50] {
            check(&format!("{name}-{width}.txt"), &card::card(node(id), width));
        }
    }
}

/// The cards of two commands that keys of the TUI do too, `install` and
/// `look add`, name those keys under In the TUI, each with where it acts.
///
/// References:
/// - ADR-1407 D3, part 8: In the TUI, from the key-table rows that name
///   the node.
/// - ADR-1407 D11, C4: the card's In the TUI line.
#[test]
fn the_cards_of_install_and_look_add_name_their_keys_in_the_tui() {
    for (id, name) in [("install", "install"), ("look.add", "look-add")] {
        for width in [80, 50] {
            check(&format!("{name}-{width}.txt"), &card::card(node(id), width));
        }
    }
}

/// Every card at 80 columns, at 78 as a pipe gets it and at 50 keeps each
/// line within the width. At 50 an example, which is one command line,
/// and a usage line's first argument, which a usage line never breaks
/// before, may pass it.
#[test]
fn every_card_fits_its_width() {
    for n in contract::commands() {
        for width in [card::MAX_WIDTH, card::PIPE_WIDTH, 50] {
            let text = card::card(n, width);
            let mut after_example = false;
            for line in text.lines() {
                let unbroken =
                    after_example || ["Example:", "Usage:"].iter().any(|p| line.starts_with(p));
                after_example = line == "Example:";
                assert!(
                    line.chars().count() <= width || (width < 70 && unbroken),
                    "{} at {width}: {line:?}",
                    n.id
                );
            }
        }
    }
}

/// Every card has the title and the usage, and its parts come in the
/// order D3 gives: a node with children lists its commands and ends with
/// the line about their cards, a leaf lists its arguments before its
/// options, and every card below the root names its related commands
/// after its example.
#[test]
fn every_card_has_its_parts_in_order() {
    for n in contract::commands() {
        let text = card::card(n, card::MAX_WIDTH);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.first().copied(), Some(card::title(n).as_str()));
        let at = |heading: &str| lines.iter().position(|l| l.starts_with(heading));
        let usage = at("Usage: ").unwrap_or_else(|| panic!("{} has no usage", n.id));
        let commands = at("Commands:");
        let arguments = at("Arguments:");
        let options = at("Options:");
        let example = at("Example:");
        let in_the_tui = at("In the TUI: ");
        let see_also = at("See also: ");
        let closing = lines
            .iter()
            .position(|l| l.ends_with("COMMAND help shows a command's help card."));
        if n.is_leaf() {
            assert_eq!((commands, closing), (None, None), "{}", n.id);
            assert_eq!(arguments.is_some(), !n.args.is_empty(), "{}", n.id);
            assert_eq!(options.is_some(), !n.options.is_empty(), "{}", n.id);
        } else {
            assert!(closing.is_some(), "{}", n.id);
            assert_eq!(arguments.or(options), None, "{}", n.id);
            assert_eq!(commands.is_some(), n.parent != "-", "{}", n.id);
        }
        assert_eq!(see_also.is_some(), n.parent != "-", "{}", n.id);
        assert_eq!(
            in_the_tui.is_some(),
            !contract::rows_naming(n.id).is_empty(),
            "{}",
            n.id
        );
        let order: Vec<usize> = [
            Some(usage),
            commands,
            arguments,
            options,
            example,
            in_the_tui,
            see_also,
            closing,
        ]
        .into_iter()
        .flatten()
        .collect();
        assert!(order.is_sorted(), "{}: {order:?}", n.id);
    }
}

/// The root card lists each top command a person types, in its group,
/// and leaves out `apply` and `activate-shipped`, which nobody types.
#[test]
fn the_root_card_lists_the_commands_a_person_types() {
    let root = card::card(node("vtium-config"), card::MAX_WIDTH);
    for top in node("vtium-config").children() {
        let listed = root.lines().any(|l| {
            l.strip_prefix("  ")
                .and_then(|l| l.split_whitespace().next())
                .is_some_and(|w| w == top.word)
        });
        assert_eq!(listed, top.group != "steps", "{}", top.word);
    }
}

/// The topics print their lists, and a pipe's width wraps them.
#[test]
fn the_topics_print_the_options_and_the_exit_statuses() {
    let options = card::topic(card::Topic::Options, card::PIPE_WIDTH).unwrap_or_default();
    for o in vtium_config_core::options::VALUE_OPTIONS {
        assert!(options.contains(o.name), "{}", o.name);
    }
    assert!(options.contains("--help, -h"));
    let statuses = card::topic(card::Topic::ExitStatus, card::PIPE_WIDTH).unwrap_or_default();
    for (code, _) in vtium_config_core::help::EXIT_STATUS {
        assert!(statuses.contains(&format!("\n  {code} ")), "{code}");
    }
    assert_eq!(card::topic(card::Topic::About, 80), None);
    for text in [options, statuses] {
        assert!(text.lines().all(|l| l.chars().count() <= card::PIPE_WIDTH));
    }
}

/// A terminal's width up to 80 columns, and 78 in a pipe.
#[test]
fn a_card_wraps_to_the_terminal_up_to_80_and_to_78_in_a_pipe() {
    assert_eq!(card::width(None), 78);
    assert_eq!(card::width(Some(0)), 78);
    assert_eq!(card::width(Some(200)), 80);
    assert_eq!(card::width(Some(80)), 80);
    assert_eq!(card::width(Some(50)), 50);
}

/// Every row of the key table that names a command says where in the TUI
/// it acts, so no card's In the TUI line names a key without its place;
/// and the line names each key with its label, in brackets as the action
/// bar writes it, and each File menu item by its path.
///
/// References:
/// - ADR-1407 D1: the card adds the line `In the TUI: [Ctrl+S] Save, on any
///   tab`, built from the rows that name it, and a menu item that does what
///   a command does names it as a key does.
#[test]
fn every_key_that_names_a_command_has_a_place_on_its_card() {
    for row in contract::rows().iter().filter(|r| !r.commands.is_empty()) {
        assert!(
            card::tui_key(row).is_some(),
            "{} acts in {}, which has no place",
            row.id,
            row.state
        );
    }
    assert_eq!(
        card::in_the_tui(node("diff")).as_deref(),
        Some("In the TUI: File › Show changes")
    );
    assert_eq!(
        card::in_the_tui(node("revert")).as_deref(),
        Some(
            "In the TUI: File › Revert to saved…; [r] Revert, in Save's review when vtium.conf changed on disk"
        )
    );
    assert_eq!(
        card::in_the_tui(node("install")).as_deref(),
        Some(
            "In the TUI: [Ctrl+S] Save, on any tab; [o] Overwrite, in Save's review when vtium.conf changed on disk"
        )
    );
    assert_eq!(card::in_the_tui(node("report")), None);
}
