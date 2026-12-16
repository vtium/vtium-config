//! What an install says about when each of its parts takes effect: the
//! last lines of Save's review in the TUI, and the lines
//! `vtium config restore N --apply` prints before it installs.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

use super::{Offer, Parts};

/// What an install to a folder that `--configdir` names says, in Save's
/// review, on Save's last screen and from `vtium config restore N
/// --apply`: the fact first, then the folder vtium reads, the folder of
/// [`vtium_settings::CONF_FILE`]. 75 characters, so it fits Save's review
/// at 80 columns.
pub fn elsewhere() -> String {
    let conf = std::path::Path::new(vtium_settings::CONF_FILE);
    let configdir = conf.parent().unwrap_or(conf).display();
    format!("Console will not restart. vtium reads only the configuration in {configdir}.")
}

/// When each part of the install that `parts` describes takes effect, a
/// line each, the longest 75 characters, so each fits Save's review at
/// 80 columns.
///
/// References:
/// - ADR-1406 D9: after an install of the system's files, each running
///   vtium reloads them, and vtium-config offers a restart only where a
///   change waits for one or a vtium cannot reload. vtium-config-core's
///   `vts` decides the offer.
/// - ADR-1406 D3: the batch, the font sets and the color schemes reload
///   in place.
pub fn takes_effect(parts: Parts) -> Vec<String> {
    let mut out = Vec::new();
    if !parts.system {
        out.push(elsewhere());
        return out;
    }
    let read: Vec<&str> = [
        (parts.conf, "vtium.conf"),
        (parts.font_sets, "font sets"),
        (parts.schemes, "color schemes"),
    ]
    .into_iter()
    .filter_map(|(changed, what)| changed.then_some(what))
    .collect();
    let reloads = match read.as_slice() {
        [] => None,
        [one] => Some((*one).to_owned()),
        [a, b] => Some(format!("{a} and {b}")),
        [first @ .., last] => {
            let first = first.join(", ");
            Some(format!("{first}, and {last}"))
        }
    };
    if let Some(reloads) = &reloads {
        out.push(format!("vtium on each VT reloads the new {reloads}."));
    }
    if parts.batch {
        out.push("Activations and deactivations apply at once.".to_owned());
    }
    if reloads.is_some() {
        out.push(
            match parts.offer {
                Offer::BeforeSaving => {
                    "Before the install, vtium-config offers a restart where a change needs one."
                }
                Offer::AfterInstalling => {
                    "After the install, vtium-config offers a restart where a change needs one."
                }
                Offer::PrintsCommands => {
                    "After the install, vtium-config prints the restarts that a change needs."
                }
            }
            .to_owned(),
        );
    }
    if parts.sudo {
        out.push("sudo asks for your password once.".to_owned());
    }
    out
}
