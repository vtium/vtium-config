//! The words of Save's screens and lines.

use std::path::Path;

use vtium_config_core::ui::Shared;
use vtium_config_widgets::canvas::{cells, fit};

/// The most cells the file Save writes takes in its title and its done
/// line: the title then fits the sheet's frame at 80 columns, the
/// minimum, and the done line names the file within them.
pub const PATH_CELLS: usize = 64;

/// The sheet's title, which names the file Save writes.
pub fn title(target: &Path) -> String {
    format!("Save to {}", shown(target))
}

/// `target` as Save names it: whole where it takes at most
/// [`PATH_CELLS`] cells, else the folders nearest the file name after
/// `…/`, so the file name always shows.
pub fn shown(target: &Path) -> String {
    let whole = target.display().to_string();
    if cells(&whole) <= PATH_CELLS {
        return whole;
    }
    let mut parts = whole.rsplit('/');
    let name = parts.next().unwrap_or_default();
    let mut kept = name.to_owned();
    if cells(&kept).saturating_add(2) > PATH_CELLS {
        return format!("…/{}", fit(name, PATH_CELLS.saturating_sub(2)));
    }
    for part in parts {
        let longer = format!("{part}/{kept}");
        if cells(&longer).saturating_add(2) > PATH_CELLS {
            break;
        }
        kept = longer;
    }
    format!("…/{kept}")
}

/// Save on a loop with no machine to save on.
pub const NO_MACHINE: &str = "vtium-config cannot save here: it has no machine to save on.";

/// Ctrl+S with nothing changed since the last save.
pub const NOTHING: &str = "Nothing to save.";

/// The review's line when the installed file changed and no change of
/// the person's meets it.
pub const TAKEN: &str =
    "The file changed on disk, and none of your changes touches it, so yours now build on it.";

/// The message after Revert on the screen for a file changed on disk.
pub const REVERTED: &str = "Reverted to the file on disk. [Ctrl+Z] brings your changes back.";

/// What a save changes, for the review's lines on when it takes
/// effect.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    /// vtium.conf's text differs from the installed file's.
    pub conf: bool,
    /// The save writes or removes a font set.
    pub font_sets: bool,
    /// The save writes or removes a color scheme.
    pub schemes: bool,
    /// The save activates or deactivates a resource: the batch file.
    pub batch: bool,
    /// The save writes the system's vtium.conf, which the vtium on
    /// each VT reads.
    pub system: bool,
    /// The save runs sudo, because vtium-config runs as a user other
    /// than root.
    pub sudo: bool,
}

/// The review's last lines: when each part of the change takes
/// effect, a line each, the longest 75 characters, so each fits the
/// sheet at 80 columns.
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
        [first @ .., last] => Some(format!("{}, and {last}", first.join(", "))),
    };
    if let Some(read) = &read {
        out.push(format!("vtium reads {read} when it starts."));
    }
    if parts.system {
        if read.is_some() {
            out.push(
                "After saving, vtium-config offers to restart vtium where it runs.".to_owned(),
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

/// `n` changes, as the review's title row counts them.
pub fn changes(n: usize) -> String {
    match n {
        1 => "1 change".to_owned(),
        n => format!("{n} changes"),
    }
}

/// The done line after a save of `n` changes to `target`: what it
/// wrote, and where vtium reads the file.
///
/// References:
/// - ADR-1201 D5: vtium reads vtium.conf when it starts on a VT.
pub fn saved(n: usize, target: &Path) -> String {
    format!(
        "Saved {}: {}. vtium reads it when it starts on a VT; History keeps the old file. [F1] More",
        shown(target),
        changes(n)
    )
}

/// The done line after a save of `n` changes on a macro's scratch
/// copy: the copy counts as saved, and `target` stays as it was. F1
/// names the command Save would have run.
///
/// References:
/// - ADR-1208 D5: on a scratch copy, Save changes nothing under /etc
///   and marks the scratch document saved.
pub fn saved_scratch(n: usize, target: &Path) -> String {
    format!(
        "Saved the scratch copy: {}. {} is unchanged. [F1] More",
        changes(n),
        shown(target)
    )
}

/// The line after a save that failed, from what the step said.
pub fn not_saved(why: &str) -> String {
    let first = why.lines().next().unwrap_or_default().trim();
    format!("Nothing saved: {first} [F1] More")
}

/// Revert's question, which counts what is lost.
pub fn revert_question(shared: &Shared) -> String {
    let lost = vtium_config_core::versions::revert::lost(shared.document());
    format!(
        "Reload the file from disk and drop your changes? {}",
        vtium_config_core::versions::words::lost(&lost)
    )
}

/// The review's heading over the `n` problems the check refuses the
/// file for.
pub fn refused(n: usize) -> String {
    match n {
        1 => "1 problem to fix: vtium check-config refuses the file as it is.".to_owned(),
        n => format!("{n} problems to fix: vtium check-config refuses the file as it is."),
    }
}

/// The review's heading over `n` warnings.
pub fn warnings(n: usize) -> String {
    match n {
        1 => "1 warning: you can save with it, or fix it first.".to_owned(),
        n => format!("{n} warnings: you can save with them, or fix them first."),
    }
}

/// The review's line on how to fix the problems, where the check
/// passes the file. Alt+P opens the Problems list from a tab.
pub const TO_FIX: &str = "[Esc] goes back, and [Alt+P] there lists the problems to fix.";

/// What the person can do about the `n` problems the check refuses
/// the file for, under them in the review, a line each: fix them, come
/// back later, or save anyway, and what saving anyway means. Where
/// `no_route` holds, the one problem is a missing complete route.
/// Where `system` holds, the save writes the file the consoles read.
/// The longest line is 74 characters, so each fits the sheet at 80
/// columns.
///
/// References:
/// - ADR-1403 D8, its note of 2026-11-28: the draft keeps every change,
///   so nothing is lost by stopping; Save anyway installs what the
///   person chose, and vtium may fall back to its defaults.
/// - ADR-1403 D3: with no complete route, nobody at the machine may be
///   able to type into vtium.
/// - ADR-1201 D5: vtium reads vtium.conf when it starts, and
///   vtium-config offers to restart it after the install.
pub fn choices(n: usize, no_route: bool, system: bool) -> Vec<String> {
    let them = if n == 1 { "it" } else { "them" };
    let mut out = vec![
        format!("To fix {them}: [Esc] goes back, and [Alt+P] there lists the problems."),
        "To come back later, stop here: your changes are kept and open next time.".to_owned(),
        "To save anyway, press [Ctrl+S] again, and vtium-config asks first.".to_owned(),
    ];
    out.push(if no_route {
        "  After a restart, nobody at this machine may be able to type into vtium.".to_owned()
    } else {
        "  If vtium cannot use the file, it may fall back to its defaults.".to_owned()
    });
    if system {
        out.push(
            "  The consoles running now keep their configuration until vtium restarts,".to_owned(),
        );
        out.push(
            "  and you can decline the restart that vtium-config offers after saving.".to_owned(),
        );
    }
    out.push(
        "  History keeps the file this replaces, and Use this version puts it back.".to_owned(),
    );
    out
}

/// The question before Save saves a file the check refuses, on the
/// message row under the review, which shows the problems and what
/// saving anyway means: how many problems there are, and the worst
/// that can follow. The longest is 79 characters, so it fits the
/// message row at 80 columns.
///
/// References:
/// - ADR-1403 D8, its note of 2026-11-28: the question says plainly
///   that vtium may fall back to its defaults.
/// - ADR-1403 D3: with no complete route, nobody at the machine may be
///   able to type into vtium.
pub fn anyway_question(review: &super::review::Review) -> String {
    if review.no_route_only() {
        return "Save anyway, with no complete path? Nobody at this machine may be able to type."
            .to_owned();
    }
    let problems = match review.refusing().len() {
        1 => "1 problem".to_owned(),
        n => format!("{n} problems"),
    };
    format!("Save anyway, with {problems}? vtium may fall back to its defaults.")
}
