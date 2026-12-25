//! `vtium-config-man write DIR` writes vtium-config(1) into DIR, and
//! `vtium-config-man check DIR` checks the page there, as `vtium-man`
//! writes and checks the console's pages.

mod page;

use std::process::ExitCode;

use vtium_man::{Page, Stamp};

/// The version the page names in its footer: vtium-config's own.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The day of that version's release, which the page carries as its date.
/// Whoever changes the version changes this too.
const DATE: &str = "2026-12-21";

fn main() -> ExitCode {
    // `vtium_man::stamp` writes the name vtium before the version
    let stamp = Stamp {
        date: DATE.to_owned(),
        source: format!("vtium-config {VERSION}"),
    };
    vtium_man::run(
        "vtium-config-man",
        &[Page {
            file: "vtium-config.1",
            text: page::page(&stamp),
        }],
    )
}
