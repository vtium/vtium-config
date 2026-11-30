//! What an install says about when each of its parts takes effect: the
//! last lines of Save's review in the TUI, and the lines
//! `vtium config restore N --apply` prints before it installs.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

use super::{Offer, Parts};

/// When each part of the install that `parts` describes takes effect, a
/// line each, the longest 75 characters, so each fits Save's review at
/// 80 columns.
///
/// References:
/// - ADR-1201 D5: vtium reads vtium.conf when it starts on a VT, and
///   after an install of the system's file vtium-config offers to
///   start vtium on the VTs the file names and restart it where it
///   runs. vtium-config-core's `vts` decides the offer, and
///   `drafts::Ready::restarts` makes it for vtium.conf, a font set or
///   a color scheme, which vtium also reads when it starts.
/// - ADR-1205 D4, its note of 2026-11-19: an activation or a
///   deactivation takes effect at the next login, with no restart.
pub fn takes_effect(parts: Parts) -> Vec<String> {
    let mut out = Vec::new();
    let read: Vec<&str> = [
        (parts.conf, "vtium.conf"),
        (parts.font_sets, "font sets"),
        (parts.schemes, "color schemes"),
    ]
    .into_iter()
    .filter_map(|(changed, what)| changed.then_some(what))
    .collect();
    let read = match read.as_slice() {
        [] => None,
        [one] => Some((*one).to_owned()),
        [a, b] => Some(format!("{a} and {b}")),
        [first @ .., last] => {
            let first = first.join(", ");
            Some(format!("{first}, and {last}"))
        }
    };
    if let Some(read) = &read {
        out.push(format!("vtium reads {read} when it starts."));
    }
    if parts.system {
        if read.is_some() {
            out.push(
                match parts.offer {
                    Offer::BeforeSaving => {
                        "Before saving, vtium-config asks whether to restart vtium where it runs."
                    }
                    Offer::AfterInstalling => {
                        "After installing, vtium-config asks whether to restart vtium where it runs."
                    }
                    Offer::PrintsCommands => {
                        "After installing, vtium-config prints the commands that restart vtium."
                    }
                }
                .to_owned(),
            );
        }
        if parts.batch {
            out.push("What it activates or deactivates takes effect at the next login.".to_owned());
        }
        if parts.sudo {
            out.push("sudo asks for your password once.".to_owned());
        }
    } else {
        out.push("The vtium on each VT does not read this folder, so nothing restarts.".to_owned());
    }
    out
}
