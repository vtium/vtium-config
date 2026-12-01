//! What an install does after it writes `/etc/vtium/vtium.conf` (ADR-1201
//! D5). vtium reads vtium.conf only when it starts on a VT, and a head
//! whose `vt` names VT N appears only on the vtium of VT N (ADR-1401 D2),
//! which runs only where vtium is enabled (ADR-1500 D7). So after an
//! install vtium-config reads `vtium console status`, runs `vtium console
//! enable` on each VT a head names where vtium is not enabled, and asks
//! whether to start vtium on those VTs and restart it where it runs, so
//! that the new file applies now.
//!
//! In the TUI, Save asks before sudo instead ([`ahead`] reads what to
//! ask from the status and the new file), and `apply` takes the step the
//! answer chose as root ([`after_apply`]), printing what became of it in
//! lines that [`Outcome::read`] reads back for Save's last screen. Root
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

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Write;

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
}

/// The first word of each line [`Outcome::write`] prints.
const OUTCOME: &str = "vts";

impl Outcome {
    /// Writes what became of the step to `out`, one line each, as
    /// `apply` prints it after its `wrote PATH` lines: `vts applied 2 12`,
    /// `vts declined`, `vts failed` or `vts nothing`, then `vts unread`
    /// where the status could not be read, and `vts refused 7` for each
    /// VT `vtium console` refused.
    pub fn write(&self, out: &mut dyn Write) {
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
    /// the step applied. `None` where `said` holds none of them, as after
    /// an install that took no step on the VTs.
    pub fn read(said: &str, conf: &str) -> Option<Outcome> {
        let heads = named(conf);
        let mut outcome = None::<Outcome>;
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
    /// The VTs a yes restarts vtium on: each one it runs on now.
    pub restart: Vec<u16>,
    /// What else runs on a VT to start, which starting vtium stops.
    pub ends: Vec<(u16, String)>,
}

impl Question {
    /// Whether there is nothing to start or restart, so nothing to ask.
    pub fn is_empty(&self) -> bool {
        self.start.is_empty() && self.restart.is_empty()
    }
}

/// What Save asks before it installs the vtium.conf `conf` on a machine
/// whose `vtium console status` reads `status`: the same VTs that
/// [`reach`] enables, starts and restarts, where `vtium console` refuses
/// none.
pub fn ahead(conf: &str, status: &Status) -> Question {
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
    Question {
        enable,
        start,
        restart: status.running.keys().copied().collect(),
        ends,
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
/// the system's vtium.conf `conf`, as `after` recorded the person's answer
/// to Save's question: [`reach`] with the console `vtium` and no route,
/// answering its question with `after`, and then the lines of
/// [`Outcome::write`]. The commands it prints for the person to run later
/// carry `shown`, the route the person ran `apply` through, such as
/// `sudo`. Everything goes to `out`.
pub fn after_apply(
    after: After,
    conf: &str,
    vtium: &OsString,
    shown: &[OsString],
    run: Runner<'_>,
    out: &mut dyn Write,
) -> Outcome {
    let yes = match after {
        After::Caller => return Outcome::default(),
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
    let outcome = reach(conf, vtium, &route, run, Some(&mut answer), out);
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

/// After an install wrote `conf` as the system's vtium.conf: reads `vtium
/// console status` with the console `vtium`, enables vtium on each VT a
/// head names where it is not enabled, and offers to start vtium on those
/// VTs and restart it where it runs, asking through `ask`; with no `ask`,
/// it prints the commands that would. Each command runs through `route`'s
/// `run`, and each it prints for the person to run later carries its
/// `shown`. Everything it does and everything the commands print goes to
/// `out`.
pub fn reach(
    conf: &str,
    vtium: &OsString,
    route: &Route,
    run: Runner<'_>,
    ask: Option<Ask<'_>>,
    out: &mut dyn Write,
) -> Outcome {
    let mut outcome = Outcome::default();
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
        restart: status.running.iter().map(|(vt, m)| (*vt, *m)).collect(),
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
    say(out, crate::words::READ_AT_START);
    outcome.applied = match ask {
        None => {
            say(out, &later(&offer));
            Applied::Nothing
        }
        Some(ask) => {
            if ask(out, &question(&offer, &status)) {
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
/// else runs on the VTs to start.
fn question(offer: &Offer, status: &Status) -> String {
    let start: Vec<u16> = offer.start.iter().map(|(vt, _)| *vt).collect();
    let restart: Vec<u16> = offer.restart.iter().map(|(vt, _)| *vt).collect();
    let mut text = String::new();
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
    let mut text = match &outcome.applied {
        Applied::Done(vts) => crate::words::installed_running(name, vts),
        Applied::Failed => crate::words::installed_systemctl_failed(name),
        Applied::Nothing | Applied::Declined => crate::words::installed(name),
    };
    for (vt, heads) in &outcome.refused {
        text.push(' ');
        text.push_str(&crate::words::not_enabled_so_absent(*vt, heads));
    }
    text
}
