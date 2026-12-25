//! `vtium-config-man write DIR` writes vtium-config(1) into DIR, and
//! `vtium-config-man check DIR` checks the page there, as `vtium-man`
//! writes and checks the console's pages.

mod page;

use std::process::ExitCode;

use vtium_man::Page;

fn main() -> ExitCode {
    vtium_man::run(
        "vtium-config-man",
        &[Page {
            file: "vtium-config.1",
            text: page::page(&vtium_man::stamp()),
        }],
    )
}
