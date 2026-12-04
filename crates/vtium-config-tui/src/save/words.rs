//! The words of Save's screens and lines: the review, the screen for a
//! file changed on disk, settling the lines both sides changed, the
//! question whether to restart vtium, and the screen that says what the
//! save did.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.

use std::path::Path;

use vtium_config_core::ui::Shared;

use super::shown;

/// The sheet's title, which names the file Save writes, `target`.
pub fn title(target: &Path) -> String {
    let target = shown(target);
    format!("Save to {target}")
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

/// `n` changes, as the review's title row counts them.
pub fn changes(n: usize) -> String {
    match n {
        1 => "1 change".to_owned(),
        n => format!("{n} changes"),
    }
}

/// The done line after a save of `n` changes to `target`: what it
/// wrote, and that History keeps the file it replaced. Save's last screen
/// says what each VT did with the file.
pub fn saved(n: usize, target: &Path) -> String {
    let target = shown(target);
    let changes = changes(n);
    format!("Saved {target}: {changes}. History keeps the old file. [F1] More")
}

/// The done line after a save of `n` changes on a macro's scratch
/// copy: the copy counts as saved, and `target` stays as it was. F1
/// names the command Save would have run.
///
/// References:
/// - ADR-1208 D5: on a scratch copy, Save changes nothing under /etc
///   and marks the scratch document saved.
pub fn saved_scratch(n: usize, target: &Path) -> String {
    let changes = changes(n);
    let target = shown(target);
    format!("Saved the scratch copy: {changes}. {target} is unchanged. [F1] More")
}

/// The done line after a save of `n` changes to `target` that installed
/// the file and could not record the install, so History may lack the
/// file it replaced. F1 shows why.
pub fn saved_unrecorded(n: usize, target: &Path) -> String {
    let target = shown(target);
    let changes = changes(n);
    format!("Saved {target}: {changes}, but History was not updated. [F1] More")
}

/// The line after a save that failed, from `why`, what the step said.
pub fn not_saved(why: &str) -> String {
    let first = why.lines().next().unwrap_or_default().trim();
    format!("Nothing saved: {first} [F1] More")
}

/// Revert's question on the screen for a file changed on disk, which
/// counts what is lost.
pub fn revert_question(shared: &Shared) -> String {
    let lost = vtium_config_core::versions::revert::lost(shared.document());
    let lost = vtium_config_core::versions::words::lost(&lost);
    format!("Reload the file from disk and drop your changes? {lost}")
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
/// - ADR-1406 D2: a running vtium does not reload a file with an error
///   that drops something, and keeps its running configuration.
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
            "  A running vtium does not reload a file it cannot use, and keeps its".to_owned(),
        );
        out.push("  configuration; you can decline any restart vtium-config offers.".to_owned());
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

/// VT numbers as Save's screens name them, a run of three or more as one
/// range: "VT 4", "VTs 4 and 5", "VTs 3 to 6", or "VTs 2, 3 to 6, and 12".
/// The restart question and the screen after a save name VTs through it.
fn vts(vts: &[u16]) -> String {
    let mut sorted = vts.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let mut runs: Vec<(u16, u16)> = Vec::new();
    for vt in sorted {
        match runs.last_mut() {
            Some((_, last)) if last.checked_add(1) == Some(vt) => *last = vt,
            _ => runs.push((vt, vt)),
        }
    }
    let mut parts: Vec<String> = Vec::new();
    for (first, last) in runs {
        match last.saturating_sub(first) {
            0 => parts.push(first.to_string()),
            1 => parts.extend([first.to_string(), last.to_string()]),
            _ => parts.push(format!("{first} to {last}")),
        }
    }
    let one = parts.len() == 1 && !parts.iter().any(|p| p.contains(' '));
    let list = match parts.as_slice() {
        [] => return String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a} and {b}"),
        [first @ .., last] => {
            let first = first.join(", ");
            format!("{first}, and {last}")
        }
    };
    if one {
        format!("VT {list}")
    } else {
        format!("VTs {list}")
    }
}

/// The restart question's title, the first line of its screen.
pub const RESTART_TITLE: &str = "Restart vtium so that the new file applies in full now?";

/// Why the question is asked, under its title, where a changed key waits
/// for a restart: the keys, `keys`, as vtium.conf names them.
pub fn restart_keys(keys: &[String]) -> String {
    let keys = listed(keys);
    format!("The change to {keys} takes effect only when vtium restarts.")
}

/// Why the question is asked, under its title, where vtium runs on the
/// VTs `old` with no control socket, a vtium older than the reload.
pub fn restart_old(old: &[u16]) -> String {
    let on = vts(old);
    format!("vtium on {on} cannot reload, so only a restart applies the new file there.")
}

/// Why the question is asked, under its title, where it only offers to
/// start vtium.
pub const RESTART_WHY: &str =
    "A terminal of the new file needs vtium on a VT where it does not run.";

/// Names as a person reads them: "a", "a and b", or "a, b, and c".
fn listed(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a} and {b}"),
        [first @ .., last] => {
            let first = first.join(", ");
            format!("{first}, and {last}")
        }
    }
}

/// What `[y]` does on the restart question: start vtium on the VTs
/// `start` and restart it on the VTs `restart`.
pub fn restart_yes(start: &[u16], restart: &[u16]) -> String {
    let (start_on, restart_on) = (vts(start), vts(restart));
    match (start.is_empty(), restart.is_empty()) {
        (false, false) => {
            format!("[y] Yes: start vtium on {start_on}, and restart it on {restart_on}.")
        }
        (false, true) => format!("[y] Yes: start vtium on {start_on}."),
        _ => format!("[y] Yes: restart vtium on {restart_on}."),
    }
}

/// What a restart does to the sessions, under `[y]` where it restarts
/// vtium somewhere.
pub const RESTART_KEEPS: &str = "    Sessions keep running, but each screen loses its scrollback.";

/// What starting vtium on VT `vt` stops: `other`, what runs there now.
pub fn restart_ends(vt: u16, other: &str) -> String {
    format!("    Starting vtium on VT {vt} stops {other} and ends its sessions.")
}

/// What `[n]` does on the restart question.
pub const RESTART_NO: &str = "[n] No: the rest waits until vtium next starts on each VT.";

/// What happens whatever the answer: the vtium on each of the VTs
/// `reload` reloads the new file, and keeps its sessions as a reload does.
pub fn restart_reloads(reload: &[u16]) -> String {
    let on = vts(reload);
    format!("Either way, vtium reloads the new file now on {on}.")
}

/// What happens whatever the answer: vtium-config enables vtium on each
/// VT of `enable` for the terminals, the heads of vtium.conf, that name
/// it.
pub fn restart_enables(enable: &[(u16, Vec<String>)]) -> String {
    let each: Vec<String> = enable
        .iter()
        .map(|(vt, heads)| {
            let terminals = match heads.as_slice() {
                [one] => format!("the terminal {one}"),
                many => {
                    let many = many.join(", ");
                    format!("the terminals {many}")
                }
            };
            format!("VT {vt} for {terminals}")
        })
        .collect();
    let each = each.join(", ");
    format!("Either way, vtium-config enables vtium on {each}.")
}

/// The restart question's last line, where vtium-config runs as a user
/// other than root: sudo asks once, after the answer.
pub const RESTART_SUDO: &str = "sudo asks for your password once, after you answer.";

/// The first line of the screen after a save of `n` changes to
/// `target`.
pub fn done_saved(n: usize, target: &Path) -> String {
    let target = shown(target);
    let changes = changes(n);
    format!("Saved {target}: {changes}.")
}

/// The first line of the screen after a save on a macro's scratch copy,
/// which leaves `target` as it was.
pub fn done_scratch(n: usize, target: &Path) -> String {
    let changes = changes(n);
    let target = shown(target);
    format!("Saved the scratch copy: {changes}. {target} is unchanged.")
}

/// The screen's line after a save that installed `installed` fonts of the
/// person's own as system fonts, and activated `activated` of them.
pub fn done_fonts(installed: usize, activated: usize) -> String {
    match (installed, activated) {
        (1, 1) => "Installed 1 font of your own as a system font and activated it.".to_owned(),
        (1, _) => "Installed 1 font of your own as a system font. It is not active.".to_owned(),
        (n, a) if a >= n => {
            format!("Installed {n} fonts of your own as system fonts and activated them.")
        }
        (n, 0) => format!("Installed {n} fonts of your own as system fonts. They are not active."),
        (n, a) => {
            format!("Installed {n} fonts of your own as system fonts and activated {a} of them.")
        }
    }
}

/// The screen's line once vtium started or restarted on the VTs
/// `vts_now`.
pub fn done_applied(vts_now: &[u16]) -> String {
    let on = vts(vts_now);
    format!("vtium now runs with the new file on {on}.")
}

/// The screen's line after a no to the restart question.
pub const DONE_DECLINED: &str = "vtium was not restarted. What waits applies at its next start.";

/// The screen's line for VT `vt`, whose vtium reloaded the new file.
pub fn done_reloaded(vt: u16) -> String {
    format!("VT {vt} reloaded the new file now, and its sessions keep running.")
}

/// The screen's line for VT `vt`, where the change to the keys `keys`
/// waits for each console's next session.
pub fn done_next_session(vt: u16, keys: &[&str]) -> String {
    let keys = listed(&keys.iter().map(|k| (*k).to_owned()).collect::<Vec<_>>());
    format!("  VT {vt}: the change to {keys} takes effect at each next session.")
}

/// The screen's line for VT `vt`, where the change to the keys `keys`
/// waits for vtium to restart there.
pub fn done_waits_restart(vt: u16, keys: &[&str]) -> String {
    let keys = listed(&keys.iter().map(|k| (*k).to_owned()).collect::<Vec<_>>());
    format!("  VT {vt}: the change to {keys} waits until vtium restarts there.")
}

/// The screen's line for VT `vt`, where the head `head` keeps its running
/// configuration while its sessions last.
pub fn done_sessions_end(vt: u16, head: &str) -> String {
    format!("  VT {vt}: the head {head} keeps its configuration until its sessions end.")
}

/// The screen's line for VT `vt`, whose vtium answered `item` beside
/// `ok`, an item this vtium-config does not know.
pub fn done_also(vt: u16, item: &str) -> String {
    format!("  VT {vt} also answered {item}.")
}

/// The screen's line for VT `vt`, whose vtium did not reload because the
/// new vtium.conf has an error that drops part of it.
pub fn done_invalid(vt: u16) -> String {
    format!("VT {vt} did not reload: the new vtium.conf has an error. [o] shows more.")
}

/// The screen's line for VT `vt`, whose vtium did not reload because it
/// cannot read the new vtium.conf or does not trust it.
pub fn done_untrusted(vt: u16) -> String {
    format!("VT {vt} did not reload: it does not trust the new vtium.conf.")
}

/// The screen's line for VT `vt`, whose vtium did not reload because it
/// found no vtium.conf.
pub fn done_missing(vt: u16) -> String {
    format!("VT {vt} did not reload: it found no vtium.conf.")
}

/// The screen's line for VT `vt`, whose vtium did not reload because the
/// new vtium.conf opens the closed policy that runs there.
pub fn done_closed(vt: u16) -> String {
    format!("VT {vt} did not reload: only a restart leaves its closed policy.")
}

/// The screen's line for VT `vt`, whose vtium refused the request.
pub fn done_not_allowed(vt: u16) -> String {
    format!("VT {vt} refused to reload for this user.")
}

/// The screen's line for VT `vt`, whose vtium did not reload because a
/// trial of a configuration runs there.
pub fn done_trial(vt: u16) -> String {
    format!("VT {vt} did not reload, because a trial runs there. Save again after it.")
}

/// The screen's line for VT `vt`, whose vtium does not know the request.
pub fn done_unknown(vt: u16) -> String {
    format!("VT {vt} does not know the request to reload.")
}

/// The screen's line for VT `vt`, whose vtium answered `answer`, an
/// answer this vtium-config does not know.
pub fn done_answered(vt: u16, answer: &str) -> String {
    format!("VT {vt} answered the request to reload: {answer}")
}

/// The screen's line for VT `vt`, whose vtium gave no answer.
pub fn done_unanswered(vt: u16) -> String {
    format!("VT {vt} gave no answer to the reload. vtium's log says what happened.")
}

/// The screen's line when systemctl failed to start or restart vtium.
pub const DONE_FAILED: &str =
    "systemctl could not start or restart vtium on every VT. [o] shows what it printed.";

/// What to do after systemctl failed.
pub const DONE_FAILED_DO: &str = "Run vtium console status to see where vtium runs now.";

/// The screen's line when `vtium console status` failed.
pub const DONE_UNREAD: &str =
    "vtium-config cannot tell where vtium runs, so it started and restarted nothing.";

/// The screen's line when the save took no step on the VTs, after a save
/// of the system's file.
pub const DONE_AT_START: &str = "vtium reads the new file when it next starts on a VT.";

/// The screen's line after a save to a folder that `--configdir` names.
pub const DONE_ELSEWHERE: &str =
    "The vtium on each VT does not read this folder, so nothing restarts.";

/// The screen's line for a VT `vtium console` did not enable vtium on,
/// with the terminals, the heads of vtium.conf, that name it.
pub fn done_refused(vt: u16, heads: &[String]) -> String {
    match heads {
        [] => format!(
            "vtium is not enabled on VT {vt}, so its terminals do not appear there until it is free."
        ),
        [one] => format!(
            "vtium is not enabled on VT {vt}, so the terminal {one} does not appear there until it is free."
        ),
        many => {
            let many = many.join(", ");
            format!(
                "vtium is not enabled on VT {vt}, so the terminals {many} do not appear there until it is free."
            )
        }
    }
}

/// The line under what the save did: History keeps the old file.
pub const DONE_HISTORY: &str = "History keeps the file this save replaced.";

/// The screen's first line after a save that failed: the first line of
/// what the step said.
pub fn done_not_saved(why: &str) -> String {
    let first = why.lines().next().unwrap_or_default().trim();
    format!("Nothing saved: {first}")
}

/// Why nothing was saved when the trial on VT `vt` went back, which
/// follows "Nothing saved:" on the last screen and the tab's message row.
pub fn went_back(vt: u16) -> String {
    format!("the trial on VT {vt} went back.")
}

/// The heading of Save's screen while `apply` tries the new file on the
/// vtium on VT `vt`, before it writes it.
pub fn trying_title(vt: u16) -> String {
    format!("Trying the new configuration on VT {vt} before it is saved")
}

/// Save's line while `apply` waits for VT `vt` to be shown, so the trial
/// there can start, with `seconds` to press k once it is: `vtium config
/// install` says the same, with Ctrl-C for [`TRIAL_ESC`].
pub fn trial_switch(vt: u16, seconds: u64) -> String {
    format!(
        "Switch to VT {vt} to try the new configuration there. The {seconds} s to press k start once VT {vt} is on screen."
    )
}

/// Save's line while the trial runs: the key that ends it from the TUI.
pub const TRIAL_ESC: &str = "[Esc] here ends the trial, and nothing is saved.";

/// The line under a failure.
pub const DONE_KEPT: &str = "Your changes are kept, and the next start opens them as they were.";

/// The hint at the foot of the screen, while the full output is hidden.
pub const DONE_MORE: &str = "[o] shows everything the save printed.";

/// The heading over everything the save printed, after `[o]`.
pub const DONE_OUTPUT: &str = "What the save printed:";

/// Why a save that needs sudo's password could not ask for it.
pub const NO_PASSWORD_TERMINAL: &str = "sudo needs your password, and vtium-config has no terminal it can ask on. Run vtium config install at a terminal, or as root.";

/// The first line of the screen for a file changed on disk, over the
/// installed file's own change.
pub const CHANGED_ON_DISK: &str = "The file changed on disk since you opened it. Its change:";

/// The screen for a file changed on disk, in place of the installed
/// file's change, where the base's text is lost.
pub const NO_BASE: &str =
    "vtium-config does not have the file yours started from, so it cannot show that change.";

/// The screen for a file changed on disk: whether the person's changes
/// touch the lines the installed file's change touched, in `n` places.
pub fn touch(n: usize) -> String {
    match n {
        0 => "Your changes do not touch those lines.".to_owned(),
        1 => "Your changes and its change touch the same lines in 1 place.".to_owned(),
        n => format!("Your changes and its change touch the same lines in {n} places."),
    }
}

/// The heading over the person's change on the screen for a file
/// changed on disk.
pub const YOUR_CHANGE: &str = "Your change:";

/// The choice `[u]` on the screen for a file changed on disk.
pub const UPDATE_CHOICE: &str =
    "[u] Update      bring the file's change into yours, then review again";

/// The line in place of `[u]` where Update is greyed out, for the reason
/// `why`.
pub fn update_greyed(why: &str) -> String {
    format!("Update is greyed out: {why}")
}

/// The choice `[o]` on the screen for a file changed on disk.
pub const OVERWRITE_CHOICE: &str =
    "[o] Overwrite   save yours; the version they replace stays in History";

/// The choice `[r]` on the screen for a file changed on disk.
pub const REVERT_CHOICE: &str = "[r] Revert      reload the file from disk and drop your changes";

/// The first line of the screen that settles the lines both sides
/// changed: in how many places, `n`, and how many of them are `settled`.
pub fn both_changed(n: usize, settled: usize) -> String {
    match n {
        1 => format!("Both sides changed the same lines in 1 place: {settled} of 1 settled."),
        n => format!("Both sides changed the same lines in {n} places: {settled} of {n} settled."),
    }
}

/// Where one side's lines are empty on the screen that settles them.
pub const NO_LINES: &str = "(no lines)";

/// The keys of the screen that settles the lines both sides changed.
pub const SETTLE_KEYS: &str =
    "[m] keeps mine and [i] takes the installed lines, one place at a time.";

/// When Save returns on the screen that settles the lines, and how to
/// leave it.
pub const SETTLE_SAVE: &str = "Save appears once every place is settled. [Esc] cancels the update.";

/// The review's first line, after the count of changes, where the save
/// changes no font set, no color scheme and nothing active.
pub const FONTS_UNCHANGED: &str = "fonts unchanged";

/// The review's heading over the whole file, after `[w]`.
pub const WHOLE_FILE: &str = "The whole file:";

/// The review's line where vtium.conf's text is unchanged.
pub const CONF_UNCHANGED: &str = "vtium.conf is unchanged.";

/// The review's heading over the font sets the save changes.
pub const FONT_SETS_CHANGED: &str = "Font sets it changes";

/// The review's heading over the color schemes the save changes.
pub const SCHEMES_CHANGED: &str = "Color schemes it changes";

/// The review's line where the check reports nothing.
pub const NO_PROBLEMS: &str = "The check reports no problems.";

/// The review's first line's count of the `n` changes to what is active:
/// by the kind's name, `kinds`, where they are all of one kind, as "2
/// changes to the active fonts", and else together, as "3 changes to what
/// is active".
pub fn active_changes(n: usize, kinds: Option<&str>) -> String {
    match (n, kinds) {
        (1, Some(kinds)) => format!("1 change to the active {kinds}"),
        (n, Some(kinds)) => format!("{n} changes to the active {kinds}"),
        (1, None) => "1 change to what is active".to_owned(),
        (n, None) => format!("{n} changes to what is active"),
    }
}

/// The review's heading over the resources the save activates or
/// deactivates, of the kind `kinds`, its first letter a capital, as
/// "Pointer themes it activates or deactivates".
pub fn activates_heading(kinds: &str) -> String {
    format!("{kinds} it activates or deactivates")
}

/// Why the save could not run: it has no command to install with.
pub const NO_COMMAND: &str = "no command to install with";

/// The first line of what the save printed, which `[o]` shows: it saves
/// the configuration `name` to `target`.
pub fn saving(name: &str, target: &Path) -> String {
    let target = target.display();
    format!("vtium-config is saving {name} to {target}. It runs:")
}

/// The step a save as root takes in place of a command, as a live run
/// logs it: it saves the configuration `name` to `target`.
pub fn saving_as_root(name: &str, target: &Path) -> String {
    let target = target.display();
    format!("vtium-config apply as root, saving {name} to {target}")
}

/// The heading at the top of Save's review over the fonts that font sets
/// name and this machine lacks.
pub fn lacks(n: usize) -> String {
    match n {
        1 => "A font set names a font this machine lacks:".to_owned(),
        n => format!("Font sets name {n} fonts this machine lacks:"),
    }
}

/// One font a font set names and this machine lacks, at the top of Save's
/// review.
pub fn lacks_font(font: &str, set: &str) -> String {
    format!("{font}, in the font set {set}")
}

/// What the keys of Save's review do about a font set that lacks a font,
/// under the fonts it lacks, in one line at 80 columns.
pub const LACKS_CHOICES: &str = "[Enter] Save anyway · [f] Go to the font set · [Esc] Cancel";

/// What saving anyway means for a font set that lacks a font, under the
/// keys at the top of Save's review.
pub const LACKS_MEANS: &str = "Saved anyway, vtium draws the set's text from its other fonts.";
