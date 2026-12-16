//! A behaviour of the old TUI's Flow view that the rebuilt Flow tab keeps
//! and that no other test checked: a rule whose terminal the
//! configuration does not define belongs to no path, and the page counts
//! it on a grey line, at both sizes.
//!
//! References:
//! - ADR-1403 D7, "A path": a path runs from a display or an input through a rule to a terminal.

#![allow(clippy::panic, reason = "a test fails by panicking")]

mod common;

use common::{SIZES, machine, rows_of, screen};
use vtium_config_core::fixture;
use vtium_config_tab_flow::{FlowTab, words};

/// The configuration the test starts from: one terminal, desk, which
/// every display shows and every keyboard types into.
const TEXT: &str = "version = 1\n[look big]\nfont-name = proof\n[display-group desk]\nlook = big\n[rules]\ndisplay * -> desk\ninput class:keyboard -> desk\n";

#[test]
fn a_rule_to_a_terminal_that_does_not_exist_is_counted_as_in_no_path() {
    let ghost = TEXT.replace(
        "input class:keyboard -> desk\n",
        "input class:keyboard -> desk\ninput class:pointer -> ghost\n",
    );
    for (cols, rows) in SIZES {
        let clean = machine("flow-gaps", TEXT, fixture::padnoir::present());
        let tab = FlowTab::new(true);
        let _ = screen(&clean, &tab, cols, rows, true);
        let lines = rows_of(&screen(&clean, &tab, cols, rows, false));
        assert!(
            !lines.iter().any(|l| l.contains(&words::unfit_rules(1))),
            "{cols}×{rows}: every rule has its terminal:\n{}",
            lines.join("\n")
        );
        let shared = machine("flow-gaps", &ghost, fixture::padnoir::present());
        let tab = FlowTab::new(true);
        let _ = screen(&shared, &tab, cols, rows, true);
        let lines = rows_of(&screen(&shared, &tab, cols, rows, false));
        assert!(
            lines.iter().any(|l| l.contains(&words::unfit_rules(1))),
            "{cols}×{rows}: the rule to ghost is counted:\n{}",
            lines.join("\n")
        );
    }
}
