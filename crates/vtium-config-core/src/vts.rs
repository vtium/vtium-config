//! What an install does after it writes `/etc/vtium/vtium.conf`. Each
//! running vtium reloads the new files when root asks it on its control
//! socket, and keeps its sessions, screens and scrollback. A change that
//! only a restart applies, such as `display-wait`, waits, and so does
//! every change on a VT whose vtium is older than the reload and has no
//! control socket. A head whose `vt` names VT N appears only on the vtium
//! of VT N, which runs only where vtium is enabled. So after an install
//! root asks each running vtium to reload ([`reload_all`]), then
//! vtium-config reads `vtium console status`, runs `vtium console enable`
//! on each VT a head names where vtium is not enabled, and asks whether to
//! start vtium on those VTs and to restart it where a change waits for a
//! restart. vtium-config never sends a signal, so it never ends an older
//! vtium.
//!
//! A Save away from the console runs no trial, so root asks no running
//! vtium to reload: it tells each one that the new file waits for its next
//! session ([`wait_all`]), and offers no restart, since a restart would
//! end the sessions of the people on that VT on a file nobody tried. Each
//! VT takes the change at its next login.
//!
//! In the TUI, Save asks before sudo instead ([`ahead`] reads what to
//! ask from the status, the new file and the installed one, and from
//! which VTs have a control socket), and `apply` takes the step the answer
//! chose as root ([`after_apply`]), printing what became of it in lines
//! that [`Outcome::read`] reads back for Save's last screen. Before it
//! writes, `apply` tries the install on a running vtium, and its `trial`
//! lines, which [`Trial`] reads back, say how that trial went. Root
//! runs the step's commands with no route, but the commands it prints for
//! the person to run later carry the route the person ran `apply`
//! through, such as sudo, since the person runs them as a user.
//!
//! `vtium console` decides whether vtium can have a VT, with its own
//! checks of what holds the VT; vtium-config checks nothing itself and
//! shows what `vtium console` prints, refusals included. Each command that
//! changes the system runs through `via`, the route that ran `apply DIR`:
//! sudo for a user, nothing for root. `systemctl` starts and restarts
//! vtium only after the person's yes, and runs by the path the build names,
//! [`SYSTEMCTL`]. As root, `apply` runs each command of the step with a
//! PATH of its own, [`ROOT_PATH`] ([`run_as_root`]), so neither a program
//! the caller put on PATH nor one that `vtium console` looks up on PATH
//! runs as root.
//!
//! References:
//! - ADR-1201 D5: the VTs a head names, and the start that applies the file there.
//! - ADR-1406 D1: vtium-config asks for a reload only on the control socket, never with a signal.
//! - ADR-1406 D9: Save and restore reload, and the restart question narrows to what waits for a restart.
//! - The UI spec's Fonts and looks, decision 2 (docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md): away from the console, Save leaves the running sessions, and the next login on a VT takes the change.
//! - ADR-1401 D12, its note of 2026-12-03: `apply` tries the install first, and vtium-config says what became of the trial.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Write;
use std::path::Path;
use std::time::Duration;

use vtium_settings::control::{self, Answer, Reason, Wait};
use vtium_settings::keys::reload::Reload as Class;

use crate::apply::{Ask, Runner};
use crate::draft::After;

/// The `systemctl` that starts and restarts vtium, set at build time with
/// `SYSTEMCTL_PROGRAM`.
pub const SYSTEMCTL: &str = match option_env!("SYSTEMCTL_PROGRAM") {
    Some(p) => p,
    None => "/usr/bin/systemctl",
};

/// The PATH each command of the step after an install runs with as root,
/// whatever PATH sudo carried over from the person who ran it.
pub const ROOT_PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin";

/// Runs `argv` as `apply` runs each command of the step after an install
/// as root: a plain child with the terminal's standard input and
/// [`ROOT_PATH`] as its PATH, so the program and every program it looks up
/// come from the system's own folders. Says whether it succeeded, and what
/// it printed.
pub fn run_as_root(argv: &[OsString]) -> std::io::Result<(bool, String)> {
    let argv = crate::host::argv(argv)?;
    let Some((program, args)) = argv.split_first() else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            crate::words::NO_INSTALL_COMMAND,
        ));
    };
    let ran = std::process::Command::new(program)
        .args(args)
        .env("PATH", ROOT_PATH)
        .stdin(std::process::Stdio::inherit())
        .output()?;
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr)
    );
    Ok((ran.status.success(), said))
}

/// How vtium runs on a VT (ADR-1400 D3), as `vtium console` names it:
/// its mode, and in seat mode which of the mode's two units it runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// vtium opens the screen and the keyboards itself, through
    /// `vtium@.service`.
    Direct,
    /// vtium takes the seat from logind as one process, through
    /// `vtium-seat@.service`.
    Seat,
    /// vtium takes the seat from logind split into a root process and a
    /// drawing process, through `vtium-seat-split@.service`. `vtium
    /// console enable --seat` turns this unit on where vtium can split.
    ///
    /// References:
    /// - ADR-1400 D4, "Seat mode under the split": the two seat units.
    SeatSplit,
}

/// Every unit of vtium's that `vtium console status` can name.
const MODES: [Mode; 3] = [Mode::Direct, Mode::Seat, Mode::SeatSplit];

impl Mode {
    /// The option of `vtium console enable` that names the mode.
    pub fn flag(self) -> &'static str {
        match self {
            Mode::Direct => "--direct",
            Mode::Seat | Mode::SeatSplit => "--seat",
        }
    }

    /// vtium's unit in this mode on VT `vt`, as systemd names it.
    pub fn unit(self, vt: u16) -> String {
        match self {
            Mode::Direct => format!("vtium@tty{vt}"),
            Mode::Seat => format!("vtium-seat@tty{vt}"),
            Mode::SeatSplit => format!("vtium-seat-split@tty{vt}"),
        }
    }
}

/// Where vtium is, as `vtium console status` says.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// Each VT where a unit of vtium's starts at boot or when the VT is
    /// switched to, with that unit's mode.
    pub enabled: BTreeMap<u16, Mode>,
    /// Each VT where vtium runs now, with its mode.
    pub running: BTreeMap<u16, Mode>,
    /// Each VT where something other than vtium runs now, as the status
    /// names it, such as `getty@tty12`.
    pub others: BTreeMap<u16, String>,
}

/// The titles of the columns of `vtium console status`'s table.
const AT_BOOT: &str = "at boot"; // not on screen: a title vtium console status prints, which vtium-config looks for
const SWITCHED: &str = "when switched to"; // not on screen: a title vtium console status prints, which vtium-config looks for
const RUNNING: &str = "running";

/// Reads `vtium console status`'s table: its title row, which starts with
/// `VT` and names the three columns, and below it a row for each VT, which
/// starts with the VT's number. Each column starts where its title starts.
/// `None` when the text holds no such table.
pub fn read_status(text: &str) -> Option<Status> {
    let mut lines = text.lines();
    let title = lines.by_ref().find(|l| {
        l.starts_with("VT ") && [AT_BOOT, SWITCHED, RUNNING].iter().all(|c| l.contains(c))
    })?;
    let boot = title.find(AT_BOOT)?;
    let switched = title.find(SWITCHED)?;
    let running = title.find(RUNNING)?;
    let mut status = Status::default();
    for line in lines {
        let Some(vt) = line
            .split_whitespace()
            .next()
            .and_then(|w| w.parse::<u16>().ok())
        else {
            break;
        };
        let cell = |from: usize, to: Option<usize>| -> &str {
            let to = to.unwrap_or(line.len()).min(line.len());
            line.get(from..to).unwrap_or("").trim()
        };
        let enabled =
            mode_in(cell(boot, Some(switched)), vt).or(mode_in(cell(switched, Some(running)), vt));
        if let Some(mode) = enabled {
            status.enabled.insert(vt, mode);
        }
        let now = cell(running, None);
        if let Some(mode) = mode_in(now, vt) {
            status.running.insert(vt, mode);
        }
        let others: Vec<&str> = parts(now)
            .filter(|p| *p != "-" && MODES.iter().all(|m| *p != m.unit(vt)))
            .collect();
        if !others.is_empty() {
            status.others.insert(vt, others.join(", "));
        }
    }
    Some(status)
}

/// The parts of a cell of the table, which separates them with commas.
fn parts(cell: &str) -> impl Iterator<Item = &str> {
    cell.split(", ").map(str::trim).filter(|p| !p.is_empty())
}

/// The mode of the unit of vtium's that the cell names for VT `vt`, as a
/// part of its own: `vtium@tty2 masked` is not one.
fn mode_in(cell: &str, vt: u16) -> Option<Mode> {
    parts(cell).find_map(|part| MODES.into_iter().find(|m| part == m.unit(vt)))
}

/// The VTs the heads of vtium.conf's text `conf` name in their `vt`, each
/// with the heads that name it, as vtium reads the sections.
pub fn named(conf: &str) -> BTreeMap<u16, Vec<String>> {
    let mut out: BTreeMap<u16, Vec<String>> = BTreeMap::new();
    let Some(reading) = vtium_settings::sections(conf.as_bytes()) else {
        return out;
    };
    for head in &reading.parsed.config.heads {
        for vt in &head.vts {
            out.entry(*vt).or_default().push(head.name.clone());
        }
    }
    out
}

/// Why vtium-config enables vtium in the mode it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chosen {
    /// Every VT vtium is enabled on uses this mode.
    Shared,
    /// vtium is enabled on no VT, so direct mode.
    NoVt,
    /// vtium uses both modes, so direct mode.
    Mixed,
}

/// The mode vtium-config enables vtium in: the one the VTs vtium is
/// enabled on use, else direct mode. Seat mode's two units are one mode,
/// whose `--seat` lets `vtium console` choose the unit.
pub fn mode(status: &Status) -> (Mode, Chosen) {
    let mut modes = status.enabled.values();
    let Some(first) = modes.next() else {
        return (Mode::Direct, Chosen::NoVt);
    };
    if modes.all(|m| m.flag() == first.flag()) {
        (*first, Chosen::Shared)
    } else {
        (Mode::Direct, Chosen::Mixed)
    }
}

/// What the step after an install did, for the TUI's message line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// The VTs `vtium console` would not enable vtium on, each with the
    /// heads that name it.
    pub refused: Vec<(u16, Vec<String>)>,
    pub applied: Applied,
    /// `vtium console status` failed, so nothing was enabled, started or
    /// restarted.
    pub unread: bool,
    /// What became of the reload on each VT whose vtium has a control
    /// socket.
    pub reloaded: BTreeMap<u16, Reload>,
    /// What became of the trial `apply` ran before it wrote, `None` where
    /// it printed no `trial` line, as an install that runs none.
    pub trial: Option<Trial>,
}

/// The first word of each line `apply` prints for the trial.
const TRIAL: &str = "trial";

/// Where the trial of an install stands, or how it ended, as `apply`'s
/// `trial` lines say: `trial wait N` once it asked the vtium on VT N to
/// try the install, `trial shown N` once that VT shows the trial and its
/// banner counts down, then one of `trial kept N`, `trial runs N`, `trial
/// reverted N`, `trial timed-out N`, `trial closed N`, `trial stopped N`,
/// `trial refused N ANSWER` and `trial older N`, or `trial none` where no
/// vtium with a control socket runs.
///
/// References:
/// - ADR-1401 D12, its note of 2026-12-03: the trial's steps and its ends.
/// - The UI spec's rules on every screen, rule 5: the outcomes kept, reverted and timed out, and the install with no trial when the session already runs every change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trial {
    /// `apply` asked the vtium on the VT to try the install, and waits
    /// until that VT is shown.
    Waiting(u16),
    /// The VT shows the trial, and its banner counts down.
    Shown(u16),
    /// `k` kept the trial, and `apply` writes the files.
    Kept(u16),
    /// The VT already runs every change of the install, so vtium tried
    /// nothing, and the install ran without a trial.
    Runs(u16),
    /// The trial went back: another key, or a file that could not be
    /// written after `k`. Nothing new runs.
    Reverted(u16),
    /// The banner's countdown ended with no key, and the trial went back.
    /// Nothing new runs.
    TimedOut(u16),
    /// The connection to the vtium closed during the trial, which went
    /// back.
    Closed(u16),
    /// A signal stopped `apply` during the trial, such as Ctrl-C, and the
    /// trial went back.
    Stopped(u16),
    /// `k` kept the trial, then a file could not be written, so `apply`
    /// closed the trial's connection and the vtium went back.
    NotInstalled(u16),
    /// The vtium refused the trial with the answer.
    Refused(u16, Answer),
    /// The vtium is older than the trial: the install ran without one.
    Older(u16),
    /// No vtium with a control socket runs: the install ran without a
    /// trial.
    Nothing,
    /// The person saved away from the console, as over ssh:
    /// the install ran without a trial, and left the running sessions as
    /// they are, so the next login on a VT takes the change.
    Away,
}

impl Trial {
    /// The trial one line of `apply`'s output names, `None` for a line
    /// that is not a trial's.
    pub fn parse(line: &str) -> Option<Trial> {
        let mut words = line.trim_end().splitn(4, ' ');
        if words.next() != Some(TRIAL) {
            return None;
        }
        let step = words.next()?;
        match step {
            "none" => return Some(Trial::Nothing),
            "away" => return Some(Trial::Away),
            _ => {}
        }
        let vt = words.next()?.parse::<u16>().ok()?;
        let rest = words.next();
        Some(match (step, rest) {
            ("wait", None) => Trial::Waiting(vt),
            ("shown", None) => Trial::Shown(vt),
            ("kept", None) => Trial::Kept(vt),
            ("runs", None) => Trial::Runs(vt),
            ("reverted", None) => Trial::Reverted(vt),
            ("timed-out", None) => Trial::TimedOut(vt),
            ("closed", None) => Trial::Closed(vt),
            ("stopped", None) => Trial::Stopped(vt),
            ("older", None) => Trial::Older(vt),
            ("refused", Some(answer)) => Trial::Refused(vt, Answer::parse(answer)),
            _ => return None,
        })
    }

    /// The last step of the trial that `said`, everything `apply`
    /// printed, names: how the trial ended, or where it stands while
    /// `apply` runs. `None` where `said` names no trial.
    pub fn read(said: &str) -> Option<Trial> {
        let mut kept = false;
        let mut last = None;
        for trial in said.lines().filter_map(Trial::parse) {
            last = Some(match trial {
                // `apply` reverts a kept trial only when a write failed
                Trial::Reverted(vt) if kept => Trial::NotInstalled(vt),
                trial => trial,
            });
            kept = matches!(last, Some(Trial::Kept(_)));
        }
        last
    }

    /// The VT the trial runs on, `None` where none ran.
    pub fn vt(&self) -> Option<u16> {
        match self {
            Trial::Waiting(vt)
            | Trial::Shown(vt)
            | Trial::Kept(vt)
            | Trial::Runs(vt)
            | Trial::Reverted(vt)
            | Trial::TimedOut(vt)
            | Trial::Closed(vt)
            | Trial::Stopped(vt)
            | Trial::NotInstalled(vt)
            | Trial::Refused(vt, _)
            | Trial::Older(vt) => Some(*vt),
            Trial::Nothing | Trial::Away => None,
        }
    }

    /// Whether the trial ran and ended without `k`, so that nothing was
    /// installed. A trial vtium refused never ran ([`Trial::Refused`]).
    pub fn went_back(&self) -> bool {
        matches!(
            self,
            Trial::Reverted(_)
                | Trial::TimedOut(_)
                | Trial::Closed(_)
                | Trial::Stopped(_)
                | Trial::NotInstalled(_)
        )
    }

    /// How the trial ended, in the sentence `apply` prints beside the
    /// line, so Save's screen and `vtium config install` say the same;
    /// `None` while it runs.
    pub fn sentence(&self) -> Option<String> {
        use crate::apply::words;
        Some(match self {
            Trial::Waiting(_) | Trial::Shown(_) => return None,
            Trial::Kept(vt) => crate::words::trial_said(*vt, &Answer::Kept),
            Trial::Runs(vt) => words::trial_runs(*vt),
            Trial::Reverted(vt) => crate::words::trial_said(*vt, &Answer::Reverted),
            Trial::TimedOut(vt) => crate::words::trial_said(*vt, &Answer::TimedOut),
            Trial::Closed(vt) => words::trial_closed(*vt),
            Trial::Stopped(vt) => words::trial_stopped(*vt),
            Trial::NotInstalled(vt) => words::trial_not_installed(*vt),
            Trial::Refused(vt, answer) => crate::words::trial_said(*vt, answer),
            Trial::Older(vt) => words::trial_older(*vt),
            Trial::Nothing => words::TRIAL_NO_CONSOLE.to_owned(),
            Trial::Away => words::TRIAL_AWAY.to_owned(),
        })
    }

    /// Whether `apply` still waits on the trial: for its VT to be shown,
    /// or for `k`.
    pub fn running(&self) -> bool {
        matches!(self, Trial::Waiting(_) | Trial::Shown(_))
    }
}

/// The first word of each line [`Outcome::write`] prints.
const OUTCOME: &str = "vts";

impl Outcome {
    /// Writes what became of the step to `out`, one line each, as
    /// `apply` prints it after its `wrote PATH` lines: `vts reloaded 2 ok
    /// restart=vt` with the answer of the vtium on each VT that answered,
    /// and `vts unanswered 3` for each that did not, or away from the
    /// console `vts waits 2 ok`, and `vts waits 3` with no answer; then `vts applied 2
    /// 12`, `vts declined`, `vts failed` or `vts nothing`, then `vts
    /// unread` where the status could not be read, and `vts refused 7`
    /// for each VT `vtium console` refused.
    pub fn write(&self, out: &mut dyn Write) {
        for (vt, reload) in &self.reloaded {
            let line = match reload {
                Reload::Answered(answer) => format!("{OUTCOME} reloaded {vt} {answer}"), // not on screen: a line of apply's output that the TUI reads back
                Reload::Unanswered => format!("{OUTCOME} unanswered {vt}"), // not on screen: a line of apply's output that the TUI reads back
                Reload::Waits(Some(answer)) => format!("{OUTCOME} waits {vt} {answer}"), // not on screen: a line of apply's output that the TUI reads back
                Reload::Waits(None) => format!("{OUTCOME} waits {vt}"), // not on screen: a line of apply's output that the TUI reads back
            };
            say(out, &line);
        }
        let applied = match &self.applied {
            Applied::Done(vts) => {
                let vts: Vec<String> = vts.iter().map(u16::to_string).collect();
                format!("{OUTCOME} applied {}", vts.join(" ")) // not on screen: a line of apply's output that the TUI reads back
            }
            Applied::Declined => format!("{OUTCOME} declined"), // not on screen: a line of apply's output that the TUI reads back
            Applied::Failed => format!("{OUTCOME} failed"), // not on screen: a line of apply's output that the TUI reads back
            Applied::Nothing => format!("{OUTCOME} nothing"), // not on screen: a line of apply's output that the TUI reads back
        };
        say(out, &applied);
        if self.unread {
            say(out, &format!("{OUTCOME} unread")); // not on screen: a line of apply's output that the TUI reads back
        }
        for (vt, _) in &self.refused {
            say(out, &format!("{OUTCOME} refused {vt}")); // not on screen: a line of apply's output that the TUI reads back
        }
    }

    /// Reads the lines [`Outcome::write`] printed in `said`, with the
    /// heads that name each refused VT read from `conf`, the vtium.conf
    /// the step applied, and the trial from the `trial` lines ([`Trial`]).
    /// `None` where `said` holds none of them, as after an install that
    /// took no step on the VTs and ran no trial.
    pub fn read(said: &str, conf: &str) -> Option<Outcome> {
        let heads = named(conf);
        let mut outcome = None::<Outcome>;
        let trial = Trial::read(said);
        if trial.is_some() {
            outcome = Some(Outcome {
                trial,
                ..Outcome::default()
            });
        }
        for line in said.lines() {
            let mut words = line.split(' ');
            if words.next() != Some(OUTCOME) {
                continue;
            }
            let o = outcome.get_or_insert_with(Outcome::default);
            let numbers = |words: std::str::Split<'_, char>| -> Option<Vec<u16>> {
                words.map(|w| w.parse::<u16>().ok()).collect()
            };
            match words.next() {
                Some("reloaded") => {
                    let vt = words.next()?.parse::<u16>().ok()?;
                    let answer = words.collect::<Vec<_>>().join(" ");
                    o.reloaded
                        .insert(vt, Reload::Answered(Answer::parse(&answer)));
                }
                Some("unanswered") => {
                    let vt = numbers(words)?.first().copied()?;
                    o.reloaded.insert(vt, Reload::Unanswered);
                }
                Some("waits") => {
                    let vt = words.next()?.parse::<u16>().ok()?;
                    let answer = words.collect::<Vec<_>>().join(" ");
                    let answer = (!answer.is_empty()).then(|| Answer::parse(&answer));
                    o.reloaded.insert(vt, Reload::Waits(answer));
                }
                Some("applied") => o.applied = Applied::Done(numbers(words)?),
                Some("declined") => o.applied = Applied::Declined,
                Some("failed") => o.applied = Applied::Failed,
                Some("nothing") => o.applied = Applied::Nothing,
                Some("unread") => o.unread = true,
                Some("refused") => {
                    let vt = numbers(words)?.first().copied()?;
                    o.refused
                        .push((vt, heads.get(&vt).cloned().unwrap_or_default()));
                }
                _ => return None,
            }
        }
        outcome
    }
}

/// What Save asks before sudo: what the step after the install would do,
/// read from `vtium console status` and the heads of the new file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Question {
    /// Each VT a head names where vtium is not enabled, with the heads
    /// that name it: the step enables vtium there, whatever the answer.
    pub enable: Vec<(u16, Vec<String>)>,
    /// The VTs a yes starts vtium on: those it enables where vtium does
    /// not run yet.
    pub start: Vec<u16>,
    /// The VTs a yes restarts vtium on: each one it runs on now whose
    /// vtium cannot reload, and, where a changed key waits for a restart,
    /// every one it runs on.
    pub restart: Vec<u16>,
    /// What else runs on a VT to start, which starting vtium stops.
    pub ends: Vec<(u16, String)>,
    /// The changed keys that a reload leaves for a restart, as vtium.conf
    /// names them ([`restart_keys`]).
    pub keys: Vec<String>,
    /// The VTs where vtium runs with no control socket, a vtium older
    /// than the reload, which only a restart makes apply the new file.
    pub cannot_reload: Vec<u16>,
    /// The VTs where vtium runs and can reload, which reload the new file
    /// whatever the answer.
    pub reload: Vec<u16>,
}

impl Question {
    /// Whether there is nothing to start or restart, so nothing to ask.
    pub fn is_empty(&self) -> bool {
        self.start.is_empty() && self.restart.is_empty()
    }

    /// The question for a Save away from the console, which leaves every
    /// running vtium as it runs until its next session ([`wait_all`]): it
    /// restarts none and names nothing that reloads, and keeps the VTs it
    /// enables and starts.
    pub fn away(self) -> Question {
        Question {
            restart: Vec::new(),
            keys: Vec::new(),
            cannot_reload: Vec::new(),
            reload: Vec::new(),
            ..self
        }
    }
}

/// What Save asks before it installs the vtium.conf `conf` over the
/// installed one, `installed`, on a machine whose `vtium console status`
/// reads `status` and whose VTs keep their control sockets under `run`:
/// the same VTs that [`reach`] enables and starts, and those it restarts
/// after a yes, where `vtium console` refuses none and each vtium answers
/// the reload as the key table says. With no `run`, no vtium can reload.
pub fn ahead(conf: &str, installed: &str, status: &Status, run: Option<&Path>) -> Question {
    let enable = missing(conf, status);
    let start: Vec<u16> = enable
        .iter()
        .map(|(vt, _)| *vt)
        .filter(|vt| !status.running.contains_key(vt))
        .collect();
    let ends = start
        .iter()
        .filter_map(|vt| status.others.get(vt).map(|other| (*vt, other.clone())))
        .collect();
    let keys = restart_keys(installed, conf);
    let cannot_reload: Vec<u16> = status
        .running
        .keys()
        .copied()
        .filter(|vt| !run.is_some_and(|run| can_reload(run, *vt)))
        .collect();
    let restart = status
        .running
        .keys()
        .copied()
        .filter(|vt| !keys.is_empty() || cannot_reload.contains(vt))
        .collect();
    let reload = status
        .running
        .keys()
        .copied()
        .filter(|vt| !cannot_reload.contains(vt))
        .collect();
    Question {
        enable,
        start,
        restart,
        ends,
        keys,
        cannot_reload,
        reload,
    }
}

/// The keys whose change from the vtium.conf `installed` to `conf` a
/// reload leaves for a restart, by the class the key table gives each, as
/// vtium.conf names them, each once. Only a key of the restart class
/// waits: a reload starts a head again in place for a key such as `mode`
/// or `mouse`, and for a change to the heads or the rules, so those apply
/// with the sessions kept.
///
/// References:
/// - ADR-1406 D3: each key's class, and what a reload does for each.
pub fn restart_keys(installed: &str, conf: &str) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    for change in vtium_settings::keys::reload::changes(installed.as_bytes(), conf.as_bytes()) {
        let waits = change.key.reload == Class::Restart;
        if waits && !keys.iter().any(|k| k == change.key.name) {
            keys.push(change.key.name.to_owned());
        }
    }
    keys
}

/// Whether the vtium on VT `vt` has a control socket under `run`, so it
/// can reload.
pub fn can_reload(run: &Path, vt: u16) -> bool {
    vtium_settings::control::socket_path(run, vt).exists()
}

/// How long the step after an install waits for each vtium's answer to
/// the reload. A reload answers once it has applied, well within a
/// second; the bound only ends the wait on a vtium that stopped
/// answering.
const RELOAD_WAIT: Duration = Duration::from_secs(60);

/// What became of the request to reload on one VT, or of the request
/// that tells it the new file waits for its next session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reload {
    /// The vtium there answered.
    Answered(Answer),
    /// The vtium there took the request, then closed the connection or
    /// kept it a minute with no answer.
    Unanswered,
    /// Away from the console, the vtium there was told that the new file
    /// waits for its next session ([`wait_all`]), with its answer, `None`
    /// where it gave none. Nothing restarts it.
    Waits(Option<Answer>),
}

/// Whether a restart is what applies the new file on a VT where vtium
/// runs, by what became of its reload, `None` where its vtium has no
/// control socket: a vtium older than the reload, one that does not know
/// the request or did not answer, a key that waits for a restart, and a
/// closed policy that the file would open.
fn needs_restart(reload: Option<&Reload>) -> bool {
    match reload {
        None | Some(Reload::Unanswered) => true,
        Some(Reload::Waits(_)) => false,
        Some(Reload::Answered(answer)) => match answer {
            Answer::Ok(_) => !answer.restart_keys().is_empty(),
            Answer::NotApplied(Reason::ClosedPolicy) | Answer::UnknownRequest => true,
            Answer::NotApplied(_)
            | Answer::NotAllowed
            | Answer::TrialRunning
            | Answer::Kept
            | Answer::Runs
            | Answer::NoCandidate
            | Answer::CandidateInvalid
            | Answer::NoSupervisor
            | Answer::NoSession
            | Answer::ClosesPolicy
            | Answer::Reverted
            | Answer::TimedOut
            | Answer::Other(_) => false,
        },
    }
}

/// Whether the vtium whose reload came to `reload` is older than the
/// reload: it has no control socket, `None`, or does not know the request.
fn older(reload: Option<&Reload>) -> bool {
    matches!(
        reload,
        None | Some(Reload::Answered(Answer::UnknownRequest))
    )
}

/// Asks the vtium on each VT that has a control socket under `run` to
/// reload, one after another, and waits for each answer, passing over
/// `tried`, the VT whose vtium ran the install's kept trial, which the
/// trial asked to reload as it ended. A socket where no vtium
/// listens, as a crashed vtium leaves it, is passed over too. Root runs
/// this once the new files are written, since a vtium takes the request
/// from root whoever logged in on it.
///
/// References:
/// - ADR-1406 D7: who may ask for a reload, and the answer.
/// - ADR-1401 D12, "The trial runs on one VT": the other VTs reload after `k`.
pub fn reload_all(run: &Path, tried: Option<u16>) -> BTreeMap<u16, Reload> {
    ask_all(run, tried, control::RELOAD)
}

/// Tells the vtium on each VT that has a control socket under `run` that
/// the new files wait for its next session, with `next-session`, one
/// after another, and waits for each answer, as [`reload_all`] asks. Root
/// runs this once the new files are written, after a Save away from the
/// console, so each VT takes the change at its next login.
///
/// References:
/// - The UI spec's Fonts and looks, decision 2 (docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md): the next login on a VT takes the change.
pub fn wait_all(run: &Path) -> BTreeMap<u16, Reload> {
    ask_all(run, None, control::NEXT_SESSION)
        .into_iter()
        .map(|(vt, reload)| {
            let answer = match reload {
                Reload::Answered(answer) => Some(answer),
                Reload::Unanswered | Reload::Waits(_) => None,
            };
            (vt, Reload::Waits(answer))
        })
        .collect()
}

/// Sends the request `line` to the vtium on each VT that has a control
/// socket under `run`, but `tried`, as [`reload_all`] says.
fn ask_all(run: &Path, tried: Option<u16>, line: &str) -> BTreeMap<u16, Reload> {
    let mut vts: Vec<u16> = std::fs::read_dir(run)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.strip_prefix("tty")?.parse().ok())
        .filter(|vt| Some(*vt) != tried)
        .collect();
    vts.sort_unstable();
    vts.into_iter()
        .filter_map(|vt| {
            let path = control::socket_path(run, vt);
            ask(&path, line, RELOAD_WAIT).map(|reload| (vt, reload))
        })
        .collect()
}

/// Asks the vtium whose control socket is at `path` to reload, as
/// [`reload_all`] asks each, and waits for its answer. `None` where
/// nothing listens there.
pub(crate) fn reload(path: &Path) -> Option<Reload> {
    ask(path, control::RELOAD, RELOAD_WAIT)
}

/// Sends the request `line` on the control socket at `path` and waits at
/// most `wait` for the answer. `None` where nothing listens there.
fn ask(path: &Path, line: &str, wait: Duration) -> Option<Reload> {
    use rustix::io::Errno;
    use rustix::net::{
        AddressFamily, RecvFlags, SendFlags, SocketAddrUnix, SocketFlags, SocketType, connect,
        recv, send, socket_with, sockopt,
    };
    let addr = SocketAddrUnix::new(path).ok()?;
    let Ok(conn) = socket_with(
        AddressFamily::UNIX,
        SocketType::SEQPACKET,
        SocketFlags::CLOEXEC,
        None,
    ) else {
        return Some(Reload::Unanswered);
    };
    match connect(&conn, &addr) {
        Ok(()) => {}
        Err(_) => return None,
    }
    let asked = sockopt::set_socket_timeout(&conn, sockopt::Timeout::Recv, Some(wait))
        .and_then(|()| send(&conn, line.as_bytes(), SendFlags::NOSIGNAL));
    if asked.is_err() {
        return Some(Reload::Unanswered);
    }
    let mut bytes = vec![0_u8; ANSWER_MAX];
    let got = loop {
        // A read that waits checks for an error and for a waiting answer
        // before it checks for the end, the same as one that does not
        // wait, so vtium's answer can wait behind a reset or the end here
        // too.
        match past_the_end(&mut || recv(&conn, &mut bytes, RecvFlags::empty()).map(|(got, _)| got))
        {
            Ok(got) => break got,
            Err(Errno::INTR) => {}
            Err(_) => return Some(Reload::Unanswered),
        }
    };
    match bytes.get(..got) {
        Some(b) if !b.is_empty() => {
            Some(Reload::Answered(Answer::parse(&String::from_utf8_lossy(b))))
        }
        _ => Some(Reload::Unanswered),
    }
}

/// The longest answer read: `ok` and an item for each key of the key
/// table, with room to spare.
const ANSWER_MAX: usize = 16 * 1024;

/// What the reads of a connection to vtium find, where `recv` makes one
/// read and gives the length of the message it read, 0 at the end: the
/// first read's result, unless that read reported the end of the
/// connection while vtium's last answer still waited in front of the end.
///
/// Linux can report the end too soon. A read checks in turn for an error
/// that vtium's close left, for a waiting message, and whether vtium has
/// closed. vtium can send its answer and close between those checks, and
/// the read then reports the end with the answer still waiting. Where
/// vtium closed with a request of ours unread, its close also leaves a
/// reset error, which one read reports once, in front of the waiting
/// answer. The end is final, since vtium can send nothing after it, so the
/// reads after it see everything vtium sent: after an end or a reset, a
/// second read finds the waiting answer, and where that read reports the
/// reset instead, a third read finds it. Where they find no answer, the
/// first read's result stands.
pub(crate) fn past_the_end(
    recv: &mut dyn FnMut() -> rustix::io::Result<usize>,
) -> rustix::io::Result<usize> {
    use rustix::io::Errno;
    let first = recv();
    if !matches!(first, Ok(0) | Err(Errno::CONNRESET)) {
        return first;
    }
    let mut again = recv();
    if again == Err(Errno::CONNRESET) {
        again = recv();
    }
    match again {
        Ok(got) if got > 0 => again,
        _ => first,
    }
}

/// Each VT a head of `conf` names where `status` says vtium is not
/// enabled, with the heads that name it.
fn missing(conf: &str, status: &Status) -> Vec<(u16, Vec<String>)> {
    named(conf)
        .into_iter()
        .filter(|(vt, _)| !status.enabled.contains_key(vt))
        .collect()
}

/// The step after an install that `apply` takes as root, once it wrote
/// the system's vtium.conf `conf` and asked each running vtium to reload,
/// whose answers `outcome` records, as `after` recorded the person's answer to
/// Save's question: [`reach`] with the console `vtium` and no route,
/// answering its question with `after`, and then the lines of
/// [`Outcome::write`]. With [`After::Caller`], whoever ran `apply` takes
/// the step, so it writes only what became of the reloads. The commands
/// it prints for the person to run later carry `shown`, the route the
/// person ran `apply` through, such as `sudo`. Everything goes to `out`.
pub fn after_apply(
    after: After,
    conf: &str,
    vtium: &OsString,
    shown: &[OsString],
    outcome: Outcome,
    run: Runner<'_>,
    out: &mut dyn Write,
) -> Outcome {
    let yes = match after {
        After::Caller => {
            outcome.write(out);
            return outcome;
        }
        After::Enable => false,
        After::Restart => true,
    };
    let mut answer = |out: &mut dyn Write, _question: &str| -> bool {
        let chose = if yes {
            crate::words::RESTART_CHOSEN
        } else {
            crate::words::RESTART_DECLINED
        };
        say(out, chose);
        yes
    };
    let route = Route {
        run: Vec::new(),
        shown: shown.to_vec(),
    };
    let outcome = reach(conf, vtium, &route, outcome, run, Some(&mut answer), out);
    outcome.write(out);
    outcome
}

/// What became of the start and restart that apply the new file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Applied {
    /// There was none to offer, or nobody to ask.
    #[default]
    Nothing,
    /// The person answered no.
    Declined,
    /// vtium started or restarted on each of these VTs.
    Done(Vec<u16>),
    /// `systemctl` failed.
    Failed,
}

/// The route the step's commands run through, and the one the commands it
/// prints for the person to run later carry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Route {
    /// The route each command runs through: `sudo`, or nothing for root.
    pub run: Vec<OsString>,
    /// The route of the commands printed for the person to run: the one
    /// they run as, `sudo` for a user, though root ran the step itself.
    pub shown: Vec<OsString>,
}

impl Route {
    /// The route `via` for both: the step runs its commands as the person
    /// would type them.
    pub fn same(via: &[OsString]) -> Route {
        Route {
            run: via.to_vec(),
            shown: via.to_vec(),
        }
    }
}

/// The start and restart that apply a new vtium.conf.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Offer {
    pub route: Route,
    /// The VTs vtium was just enabled on, where it does not run yet.
    pub start: Vec<(u16, Mode)>,
    /// The VTs vtium runs on now.
    pub restart: Vec<(u16, Mode)>,
}

impl Offer {
    pub fn is_empty(&self) -> bool {
        self.start.is_empty() && self.restart.is_empty()
    }

    /// The commands that apply the file, through the route they run
    /// through: `systemctl start` on the VTs to start and `systemctl
    /// restart` on those to restart, with the `systemctl` the build names.
    pub fn commands(&self) -> Vec<Vec<OsString>> {
        self.commands_via(&self.route.run)
    }

    /// [`Offer::commands`] as the person would run them later, through
    /// the route shown.
    pub fn shown_commands(&self) -> Vec<Vec<OsString>> {
        self.commands_via(&self.route.shown)
    }

    fn commands_via(&self, via: &[OsString]) -> Vec<Vec<OsString>> {
        let mut out = Vec::new();
        for (verb, vts) in [("start", &self.start), ("restart", &self.restart)] {
            if vts.is_empty() {
                continue;
            }
            let mut argv = via.to_vec();
            argv.extend([SYSTEMCTL.into(), verb.into()]);
            argv.extend(vts.iter().map(|(vt, mode)| mode.unit(*vt).into()));
            out.push(argv);
        }
        out
    }

    /// Each VT the commands start vtium on or restart it on.
    fn vts(&self) -> Vec<u16> {
        let mut vts: Vec<u16> = self
            .start
            .iter()
            .chain(&self.restart)
            .map(|(vt, _)| *vt)
            .collect();
        vts.sort_unstable();
        vts
    }
}

/// A command as the person would type it.
pub fn shown(argv: &[OsString]) -> String {
    argv.iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether a command may ask the person a question: its standard input
/// and its standard output are both a terminal. Each command that asks
/// tests this one thing, so a command whose output goes to a file, or
/// whose input comes from a pipe, never writes a question nobody sees or
/// reads an answer nobody typed.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 19: a command on a terminal asks the one question, and with no terminal asks nothing.
pub fn at_terminal() -> bool {
    use std::io::IsTerminal;
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

/// Asks `question` on standard input, the terminal: writes it to `out`
/// and takes `y` or `yes` as yes, and anything else as no.
pub fn ask_line(out: &mut dyn Write, question: &str) -> bool {
    let _ = write!(out, "{question} [y/N] ");
    let _ = out.flush();
    let mut answer = String::new();
    let _ = std::io::BufRead::read_line(&mut std::io::stdin().lock(), &mut answer);
    matches!(answer.trim(), "y" | "Y" | "yes")
}

/// Writes `text` to `out` as a line.
fn say(out: &mut dyn Write, text: &str) {
    let _ = writeln!(out, "{text}");
}

/// Writes what a command printed to `out`, when it printed anything.
fn said(out: &mut dyn Write, printed: &str) {
    let printed = printed.trim_end();
    if !printed.is_empty() {
        say(out, printed);
    }
}

/// After an install wrote `conf` as the system's vtium.conf and root
/// asked each running vtium to reload, whose answers `outcome` records: says
/// what each reload did, reads `vtium console status` with the console
/// `vtium`, enables vtium on each VT a head names where it is not enabled,
/// and offers to start vtium on those VTs and to restart it where it runs
/// and a restart is what applies the new file, asking through `ask`; with
/// no `ask`, it prints the commands that would. The question names each
/// key that waits for a restart, from the answers. Each command runs
/// through `route`'s `run`, and each it prints for the person to run
/// later carries its `shown`. Everything it does and everything the
/// commands print goes to `out`.
pub fn reach(
    conf: &str,
    vtium: &OsString,
    route: &Route,
    mut outcome: Outcome,
    run: Runner<'_>,
    ask: Option<Ask<'_>>,
    out: &mut dyn Write,
) -> Outcome {
    for (vt, reload) in &outcome.reloaded {
        for line in crate::words::reload_said(*vt, reload) {
            say(out, &line);
        }
    }
    let argv: Vec<OsString> = vec![vtium.clone(), "console".into(), "status".into()];
    let ran = run(&argv);
    let status = match &ran {
        Ok((true, printed)) => read_status(printed),
        _ => None,
    };
    let Some(status) = status else {
        outcome.unread = true;
        say(out, crate::words::STATUS_UNREADABLE);
        say(out, &shown(&argv));
        match ran {
            Ok((_, printed)) => said(out, &printed),
            Err(e) => say(out, &cannot_run(&argv, &e)),
        }
        return outcome;
    };
    let missing = missing(conf, &status);
    let mut offer = Offer {
        route: route.clone(),
        start: Vec::new(),
        restart: status
            .running
            .iter()
            // A running VT without a socket cannot answer the wait request.
            // A Save away from the console must leave it running too.
            .filter(|(vt, _)| {
                outcome.trial != Some(Trial::Away) && needs_restart(outcome.reloaded.get(vt))
            })
            .map(|(vt, m)| (*vt, *m))
            .collect(),
    };
    if !missing.is_empty() {
        let (mode, chosen) = mode(&status);
        say(out, crate::words::WHAT_A_HEAD_IS);
        for (vt, heads) in &missing {
            say(out, &crate::words::not_enabled(*vt, heads));
        }
        say(out, &crate::words::mode_chosen(mode, chosen));
        for (vt, heads) in missing {
            let enable: [OsString; 5] = [
                vtium.clone(),
                "console".into(),
                "enable".into(),
                mode.flag().into(),
                vt.to_string().into(),
            ];
            let argv: Vec<OsString> = route.run.iter().chain(&enable).cloned().collect();
            let later: Vec<OsString> = route.shown.iter().chain(&enable).cloned().collect();
            say(out, &shown(&argv));
            let enabled = match run(&argv) {
                Ok((ok, printed)) => {
                    said(out, &printed);
                    ok
                }
                Err(e) => {
                    say(out, &cannot_run(&argv, &e));
                    false
                }
            };
            if !enabled {
                say(
                    out,
                    &crate::words::not_enabled_refused(vt, &heads, &shown(&later)),
                );
                outcome.refused.push((vt, heads));
            } else if !status.running.contains_key(&vt) {
                offer.start.push((vt, mode));
            }
        }
        units_enabled(&mut offer.start, vtium, run);
    }
    if offer.is_empty() {
        return outcome;
    }
    outcome.applied = match ask {
        None => {
            say(out, &later(&offer));
            Applied::Nothing
        }
        Some(ask) => {
            if ask(out, &question(&offer, &status, &outcome.reloaded)) {
                apply(&offer, run, out)
            } else {
                say(out, crate::words::NOT_RESTARTED);
                say(out, &later(&offer));
                Applied::Declined
            }
        }
    };
    outcome
}

/// Puts in `start` the unit `vtium console enable` turned on on each VT,
/// as `vtium console status` reads it now. In seat mode `vtium console`
/// chooses between the mode's two units by what this machine can do, so
/// the unit to start is the one it enabled, not the one the other VTs
/// use. A VT the status does not name keeps the mode asked for.
///
/// References:
/// - ADR-1400 D4, "Seat mode under the split": the two seat units, and
///   the choice that `vtium console enable --seat` makes.
fn units_enabled(start: &mut [(u16, Mode)], vtium: &OsString, run: Runner<'_>) {
    if start.is_empty() {
        return;
    }
    let argv: Vec<OsString> = vec![vtium.clone(), "console".into(), "status".into()];
    let Some(now) = run(&argv)
        .ok()
        .filter(|(ok, _)| *ok)
        .and_then(|(_, printed)| read_status(&printed))
    else {
        return;
    };
    for (vt, mode) in start {
        if let Some(enabled) = now.enabled.get(vt) {
            *mode = *enabled;
        }
    }
}

/// Runs `offer`'s commands through `run`, showing each and what it
/// prints.
pub fn apply(offer: &Offer, run: Runner<'_>, out: &mut dyn Write) -> Applied {
    for argv in offer.commands() {
        say(out, &shown(&argv));
        match run(&argv) {
            Ok((true, printed)) => said(out, &printed),
            Ok((false, printed)) => {
                said(out, &printed);
                say(out, crate::words::SYSTEMCTL_FAILED);
                return Applied::Failed;
            }
            Err(e) => {
                say(out, &cannot_run(&argv, &e));
                say(out, crate::words::SYSTEMCTL_FAILED);
                return Applied::Failed;
            }
        }
    }
    let vts = offer.vts();
    say(out, &crate::words::running_on(&vts));
    Applied::Done(vts)
}

/// A command that could not start.
fn cannot_run(argv: &[OsString], e: &std::io::Error) -> String {
    let program = argv
        .first()
        .map(|a| a.to_string_lossy().into_owned())
        .unwrap_or_default();
    crate::words::cannot_run(&program, e)
}

/// The question that offers the start and restart; `status` says what
/// else runs on the VTs to start, and `reloaded` why each VT to restart
/// needs it: the keys that wait for a restart there, or that its vtium
/// cannot reload.
fn question(offer: &Offer, status: &Status, reloaded: &BTreeMap<u16, Reload>) -> String {
    let start: Vec<u16> = offer.start.iter().map(|(vt, _)| *vt).collect();
    let restart: Vec<u16> = offer.restart.iter().map(|(vt, _)| *vt).collect();
    let mut text = String::new();
    // the VTs whose vtium cannot reload share one sentence
    let old: Vec<u16> = restart
        .iter()
        .copied()
        .filter(|vt| older(reloaded.get(vt)))
        .collect();
    if !old.is_empty() {
        text.push_str(&crate::words::restart_old(&old));
        text.push(' ');
    }
    for vt in restart.iter().filter(|vt| !old.contains(vt)) {
        if let Some(reload) = reloaded.get(vt) {
            text.push_str(&crate::words::restart_because(*vt, reload));
            text.push(' ');
        }
    }
    if !restart.is_empty() {
        text.push_str(crate::words::RESTART_KEEPS_SESSIONS);
        text.push(' ');
    }
    for (vt, _) in &offer.start {
        if let Some(other) = status.others.get(vt) {
            text.push_str(&crate::words::start_stops(*vt, other));
            text.push(' ');
        }
    }
    let ask = match (start.is_empty(), restart.is_empty()) {
        (false, false) => crate::words::start_and_restart(&start, &restart),
        (false, true) => crate::words::start_on(&start),
        _ => crate::words::restart_on(&restart),
    };
    text.push_str(&ask);
    text
}

/// The commands that apply the new file later, one a line, as the person
/// runs them.
fn later(offer: &Offer) -> String {
    let mut text = crate::words::LATER.to_owned();
    for argv in offer.shown_commands() {
        text.push_str("\n  ");
        text.push_str(&shown(&argv));
    }
    text
}

/// The TUI's message after an install of the draft `name` that ran this
/// step.
pub fn message(name: &str, outcome: &Outcome) -> String {
    let reloaded: Vec<u16> = outcome
        .reloaded
        .iter()
        .filter(|(_, r)| matches!(r, Reload::Answered(Answer::Ok(_))))
        .map(|(vt, _)| *vt)
        .collect();
    let mut text = match &outcome.applied {
        Applied::Done(vts) => crate::words::installed_running(name, vts),
        Applied::Failed => crate::words::installed_systemctl_failed(name),
        Applied::Nothing | Applied::Declined if !reloaded.is_empty() => {
            crate::words::installed_reloaded(name, &reloaded)
        }
        Applied::Nothing | Applied::Declined => crate::words::installed(name),
    };
    for (vt, heads) in &outcome.refused {
        text.push(' ');
        text.push_str(&crate::words::not_enabled_so_absent(*vt, heads));
    }
    text
}

/// The changes that wait on a VT after its reload, sorted by what they
/// wait for: the keys each console takes at its next session, the keys
/// that wait for a restart, the heads kept until their sessions end, and
/// the items of a later vtium, as they came.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Waiting<'a> {
    pub next_session: Vec<&'a str>,
    pub restart: Vec<&'a str>,
    pub sessions_end: Vec<&'a str>,
    pub other: Vec<&'a str>,
}

impl<'a> Waiting<'a> {
    /// The changes `waits` sorted.
    pub fn of(waits: &'a [Wait]) -> Waiting<'a> {
        let mut out = Waiting::default();
        for wait in waits {
            match wait {
                Wait::NextSession(key) => out.next_session.push(key),
                Wait::Restart(key) => out.restart.push(key),
                Wait::SessionsEnd(head) => out.sessions_end.push(head),
                Wait::Other(item) => out.other.push(item),
            }
        }
        out
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    // Each line `apply` prints for the trial reads back as the step it
    // names, the last one counts, and an outcome carries it.
    #[test]
    fn apply_s_trial_lines_read_back_as_the_trial() {
        for (line, trial) in [
            ("trial wait 3", Trial::Waiting(3)),
            ("trial shown 3", Trial::Shown(3)),
            ("trial kept 3", Trial::Kept(3)),
            ("trial reverted 3", Trial::Reverted(3)),
            ("trial closed 3", Trial::Closed(3)),
            ("trial stopped 3", Trial::Stopped(3)),
            ("trial older 3", Trial::Older(3)),
            ("trial none", Trial::Nothing),
            ("trial away", Trial::Away),
            (
                "trial refused 3 error no-supervisor",
                Trial::Refused(3, Answer::NoSupervisor),
            ),
        ] {
            assert_eq!(Trial::parse(line), Some(trial), "{line}");
        }
        for line in [
            "trial",
            "trial wait",
            "trial wait x",
            "trials wait 3",
            "Switch to VT 3",
        ] {
            assert_eq!(Trial::parse(line), None, "{line}");
        }
        let said = "trial wait 3\nSwitch to VT 3.\ntrial shown 3\n9 s left to press k.\ntrial reverted 3\n";
        assert_eq!(Trial::read(said), Some(Trial::Reverted(3)));
        // a revert after `kept` is a write that failed after k
        let said = "trial wait 3\ntrial shown 3\ntrial kept 3\ntrial reverted 3\n";
        assert_eq!(Trial::read(said), Some(Trial::NotInstalled(3)));
        assert!(Trial::Reverted(3).went_back());
        assert!(!Trial::Kept(3).went_back());
        // a trial vtium refused never ran, so it did not go back
        assert!(!Trial::Refused(3, Answer::NoSupervisor).went_back());
        assert!(Trial::Waiting(3).running());
        let outcome = Outcome::read("trial wait 3\ntrial kept 3\nvts applied 3\n", "").unwrap();
        assert_eq!(outcome.trial, Some(Trial::Kept(3)));
        assert_eq!(outcome.applied, Applied::Done(vec![3]));
        assert_eq!(Outcome::read("wrote /etc/vtium/vtium.conf\n", ""), None);
    }

    // A vtium that answers the reload and closes without reading the
    // request leaves a reset, which Linux reports in front of the answer.
    // The answer is still read.
    #[test]
    fn an_answer_behind_the_reset_of_an_unread_request_is_read() {
        use rustix::net::{
            AddressFamily, RecvFlags, SendFlags, SocketAddrUnix, SocketFlags, SocketType, accept,
            bind, listen, recv, send, socket_with,
        };
        let dir = std::env::temp_dir().join(format!("vtium-reload-reset-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("control");
        let vtium = socket_with(
            AddressFamily::UNIX,
            SocketType::SEQPACKET,
            SocketFlags::CLOEXEC,
            None,
        )
        .unwrap();
        bind(&vtium, &SocketAddrUnix::new(&path).unwrap()).unwrap();
        listen(&vtium, 1).unwrap();
        let answering = std::thread::spawn(move || {
            let conn = accept(&vtium).unwrap();
            // a peek waits for the request and leaves it unread, so it
            // still waits when vtium answers and closes
            recv(&conn, &mut [0_u8; 16], RecvFlags::PEEK).unwrap();
            send(&conn, b"ok", SendFlags::empty()).unwrap();
        });
        let reload = ask(&path, control::RELOAD, Duration::from_secs(10));
        answering.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(reload, Some(Reload::Answered(Answer::Ok(Vec::new()))));
    }
}
