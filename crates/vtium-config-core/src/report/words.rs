//! What `vtium-config report` says: the report's title and the line under
//! it, the part that says what the report holds, each part's lines about
//! the vtium binaries, the system, the consoles, the displays, the
//! configuration, the logs and the kernel's display state, and the errors
//! of its own arguments on standard error.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - ADR-1200 D24: the report and its parts.

/// The report's title, on its first line.
pub const TITLE: &str = "vtium report";

/// The line under the title: the vtium-config that made the report, when
/// in UTC, whether root ran it, and which boot's logs it holds.
pub fn made(version: &str, time: &str, root: bool, boot: &str) -> String {
    if root {
        format!(
            "Made by vtium-config {version} at {time} UTC, run as root, with the logs of {boot}."
        )
    } else {
        format!(
            "Made by vtium-config {version} at {time} UTC, run as a user, with the logs of {boot}."
        )
    }
}

/// The boot whose logs the report holds, after `--previous-boot`, in the
/// line under the title and in the consoles and logs parts.
pub const PREVIOUS_BOOT: &str = "the previous boot";

/// The boot whose logs the report holds when `--previous-boot` is not
/// given.
pub const THIS_BOOT: &str = "this boot";

/// The heading of the opening part, which says what the report holds.
pub const CONTAINS: &str = "What this report contains";

/// The opening part: what the report holds and what to check before
/// sharing it.
pub const HOLDS: &str = "This report holds what a vtium bug report needs: the vtium builds installed and the features each was built with, the kernel and the distribution, the state of each vtium console, the displays the kernel sees, vtium's configuration, and the log of each vtium console. It leaves out the machine's hostname and each monitor's serial number. It can still name user accounts: a login writes the user's name to the log, vtium console status names the user of each graphical session, and a line of vtium.conf can hold a user's name or home directory. The logs' times show your time zone, and they hold what vtium logged about the programs it ran. Read the report through before you share it, and remove anything you would rather keep to yourself. Attach it to an issue at https://github.com/vtium/vtium/issues with what you saw and what you expected.";

/// The heading of the last part, debugfs's atomic state of each card.
pub const KERNEL_STATE: &str = "Kernel display state";

/// What vtium-config says when root asks `report` to save: root writes no
/// file, so that no rule that lets a user run the report as root lets that
/// user create a file wherever root can.
pub const ROOT_SAVES_NOTHING: &str = "as root, vtium-config report writes no file, so it takes no --save. Run sudo vtium-config report > vtium-report.txt instead, so that your own shell writes the file, as you";

/// A failure of `report` on standard error, after the program's name.
pub fn failed(why: &str) -> String {
    format!("vtium-config: {why}")
}

/// The line after a usage error of `report`, on standard error.
pub const TRY_HELP: &str = "Try vtium-config --help report.";

/// `--lines` given a value that is not a number in its range.
pub fn lines_range(max: u32, v: &str) -> String {
    format!("--lines takes a number from 1 to {max}, not {v}")
}

/// `--lines` given as the last argument, with no number after it.
pub const LINES_NEEDS_NUMBER: &str = "--lines needs a number";

/// `--save=` given with nothing after the `=`.
pub const SAVE_NEEDS_PATH: &str = "--save= needs a path";

/// An argument `report` does not take.
pub fn no_option(a: &str) -> String {
    format!("report has no option {a}")
}

/// The report could not be saved at `path`.
pub fn cannot_write(path: &str, e: &std::io::Error) -> String {
    format!("cannot write {path}: {e}")
}

/// The vtium part: a console binary that is not installed.
pub fn not_installed(path: &str) -> String {
    format!("{path}: not installed")
}

/// The vtium part: the version line a console binary's `--version` prints.
pub fn version(line: &str) -> String {
    format!("version: {line}")
}

/// The vtium part: the revision a console binary's `--version` names.
pub fn revision_line(r: &str) -> String {
    format!("revision: {r}")
}

/// The vtium part: the features a console binary was built with.
pub fn features(said: &str) -> String {
    format!("features: {said}")
}

/// The vtium part: a console binary that could not be run.
pub fn cannot_run_it(e: &std::io::Error) -> String {
    format!("cannot run it: {e}")
}

/// The vtium part: vtium-config's own version, on its last line.
pub fn own_version(version: &str) -> String {
    format!("vtium-config: {version}")
}

/// The features a binary's `--version` lists, as the features line says
/// them.
pub fn features_listed(listed: &str) -> String {
    format!("{listed}, as its --version lists them")
}

/// The features line when the binary could not be read.
pub fn features_unknown(e: &std::io::Error) -> String {
    format!("unknown: {e}")
}

/// A feature the features line cannot tell from the binary's text.
pub fn feature_unknown(feature: &str) -> String {
    format!("{feature} unknown")
}

/// The features line of an older binary whose `--version` lists none:
/// what the report found in the binary's text.
pub fn features_found(said: &str) -> String {
    format!("{said}, found in the binary, because its --version lists none")
}

/// The system part: the kernel's release, or why it could not be read.
pub fn kernel(release: &str) -> String {
    format!("kernel: {release}")
}

/// The system part: the architecture the kernel names.
pub fn architecture(arch: &str) -> String {
    format!("architecture: {arch}")
}

/// The system part: the architecture of vtium-config's build, where the
/// kernel does not name one.
pub fn architecture_of_build(arch: &str) -> String {
    format!(
        "architecture: {arch} (taken from vtium-config's build, because the kernel does not say)"
    )
}

/// The distribution's name, where its os-release file has no `NAME`.
pub const NO_NAME: &str = "no NAME";

/// The system part: the distribution and its version.
pub fn distribution_version(name: &str, v: &str) -> String {
    format!("distribution: {name}, version {v}")
}

/// The system part: a distribution whose os-release names no version.
pub fn distribution(name: &str) -> String {
    format!("distribution: {name}")
}

/// The system part: a machine with no os-release file.
pub const DISTRIBUTION_UNKNOWN: &str = "distribution: unknown (there is no /etc/os-release)";

/// The system part: systemd runs as the init system.
pub const SYSTEMD_INIT: &str = "systemd: running as the init system";

/// The system part: systemd is not the init system.
pub const SYSTEMD_NOT_INIT: &str = "systemd: not the init system";

/// The system part: logind runs.
pub const LOGIND_RUNS: &str = "logind: runs";

/// The system part: logind does not run.
pub const LOGIND_NOT_RUNNING: &str = "logind: not running";

/// The consoles and configuration parts: the packaged vtium is missing,
/// so the subcommand `label` names cannot run.
pub fn subcommand_not_installed(vtium: &str, label: &str) -> String {
    format!("{vtium} is not installed, so {label} cannot run.")
}

/// The consoles and configuration parts: the packaged vtium's `--help`
/// does not name the subcommand.
pub fn subcommand_missing(label: &str, named: &str) -> String {
    format!("{label}: this vtium has no {named}")
}

/// How a program that a part ran ended, where a signal stopped it.
pub const STOPPED_BY_SIGNAL: &str = "stopped by a signal";

/// How a program that a part ran ended, with its exit code.
pub fn exits(code: i32) -> String {
    format!("exits {code}")
}

/// What a subcommand printed, where it printed nothing.
pub const PRINTED_NOTHING: &str = "(it printed nothing)";

/// The consoles and configuration parts: a subcommand that could not be
/// run.
pub fn cannot_run(label: &str, e: &std::io::Error) -> String {
    format!("{label}: cannot run it: {e}")
}

/// The consoles part: no vtium unit is loaded or named in the journal of
/// `boot`.
pub fn no_unit_loaded(boot: &str) -> String {
    format!(
        "No vtium@, vtium-dev@, vtium-getty@ or vtium-dev-getty@ unit is loaded, and the journal of {boot} names none."
    )
}

/// The consoles part: a unit whose `systemctl show` gives no state.
pub const NO_STATE: &str = "systemctl gives no state";

/// The consoles part: when a unit entered its state.
pub fn since(since: &str) -> String {
    format!("since {since}")
}

/// The consoles part: how often systemd restarted a unit.
pub fn restarted(n: &str) -> String {
    match n {
        "1" => "restarted 1 time".to_owned(),
        n => format!("restarted {n} times"),
    }
}

/// systemctl could not be run, in the consoles part and where the report
/// lists the units.
pub fn cannot_run_systemctl(e: &std::io::Error) -> String {
    format!("cannot run systemctl: {e}")
}

/// The consoles part: a unit's state on a machine without systemctl.
pub const STATE_UNKNOWN: &str = "state unknown without systemctl";

/// The consoles part: the revision a console logged when it last started.
pub fn revision(r: &str) -> String {
    format!("revision {r}")
}

/// The displays and kernel display state parts on a machine with no DRM
/// card.
pub const NO_CARD: &str = "No DRM card in /sys/class/drm.";

/// The displays part: a card with no driver.
pub const NO_DRIVER: &str = "no driver";

/// The displays part: a card's driver.
pub fn driver(d: &str) -> String {
    format!("driver {d}")
}

/// The displays part: a card with no render node.
pub const NO_RENDER_NODE: &str = "no render node";

/// The displays part: a card's render node.
pub fn render_node(r: &str) -> String {
    format!("render node {r}")
}

/// The displays part: a connector whose status could not be read.
pub const STATUS_UNKNOWN: &str = "status unknown";

/// The displays part: a connector whose enabled state could not be read.
pub const ENABLED_UNKNOWN: &str = "enabled state unknown";

/// The displays part: a connector's preferred mode.
pub fn preferred_mode(mode: &str) -> String {
    format!("preferred mode {mode}")
}

/// The displays part: a monitor whose EDID names it not.
pub const MONITOR_NO_NAME: &str = "monitor has no name";

/// The displays part: the monitor's name, from its EDID.
pub fn monitor(name: &str) -> String {
    format!("monitor {name}")
}

/// The displays part: the monitor's size, from its EDID.
pub fn size_mm(w: u32, h: u32) -> String {
    format!("{w}x{h} mm")
}

/// The configuration part: the heading over vtium.conf's lines.
pub fn conf_kept(conf: &str) -> String {
    format!("{conf}, without comments and blank lines:")
}

/// The configuration part: a vtium.conf with only comments and blank lines.
pub const SETS_NOTHING: &str = "(it sets nothing)";

/// The configuration part: there is no vtium.conf.
pub fn no_conf(conf: &str) -> String {
    format!("There is no {conf}, so vtium uses its defaults.")
}

/// The configuration part: an empty folder of vtium's configuration.
pub fn dir_empty(dir: &str) -> String {
    format!("{dir} is empty.")
}

/// The configuration part: the files in a folder of vtium's configuration.
pub fn files_in(dir: &str, names: &str) -> String {
    format!("Files in {dir}: {names}")
}

/// The configuration part: a folder of vtium's configuration that is not
/// there.
pub fn no_dir(dir: &str) -> String {
    format!("There is no {dir}.")
}

/// The logs part's first line: where the helpers' lines are.
pub const HELPERS_IN_UNIT: &str = "The font helper and the image helper run inside their console's unit, so their lines are in its log.";

/// The logs part on a machine without journalctl.
pub const NO_JOURNALCTL: &str = "journalctl is not on this machine, so the report has no log.";

/// The logs part when the user cannot read the journal, with what
/// journalctl said.
pub fn journal_unreadable(said: &str) -> String {
    format!(
        "You cannot read the journal. Run the report as root (sudo vtium-config report > vtium-report.txt), or have root add your user to the systemd-journal group, whose members can read the whole journal: usermod -aG systemd-journal followed by your user name, and log in again. journalctl said: {said}"
    )
}

/// The logs part after `--previous-boot` when the journal holds no earlier
/// boot, with what journalctl said.
pub fn no_previous_boot(said: &str) -> String {
    format!(
        "The journal has no earlier boot, so there is no log of the previous boot. journald keeps logs across a reboot only when /var/log/journal exists. journalctl said: {said}"
    )
}

/// The logs part when no vtium unit logged anything in `boot`.
pub fn nothing_logged(boot: &str) -> String {
    format!(
        "No vtium@, vtium-dev@, vtium-getty@ or vtium-dev-getty@ unit logged anything in {boot}."
    )
}

/// The logs part: the line over a unit's log lines.
pub fn last_lines(unit: &str, n: u32, boot: &str) -> String {
    format!("{unit}, its last {n} lines in {boot}:")
}

/// What would read a part that needs root, alone as the kernel display
/// state part and after an error that root would not meet.
pub const NEEDS_ROOT: &str = "needs root: sudo vtium-config report > vtium-report.txt";

/// The kernel display state part: the line over a card's state.
pub fn card_state(n: u32, path: &str) -> String {
    format!("card{n}, from {path}:")
}

/// The line before a program's output that was cut to its newest bytes.
pub fn left_out(cut: usize) -> String {
    format!("[the first {cut} bytes left out]")
}

/// Why root cannot read debugfs, after the error.
pub const LOCKDOWN: &str =
    "the kernel refuses it even to root, because its lockdown mode blocks debugfs";

/// A file the report could not read, its error, and what would read it
/// where something would.
pub fn cannot_read(what: &str, e: &std::io::Error, why: Option<&str>) -> String {
    match why {
        Some(why) => format!("cannot read {what}: {e}; {why}"),
        None => format!("cannot read {what}: {e}"),
    }
}

/// A log of a unit when journalctl could not be run.
pub fn cannot_run_journalctl(e: &std::io::Error) -> String {
    format!("cannot run journalctl: {e}")
}

/// A log of a unit when journalctl failed and printed nothing: how it
/// ended and what it said on standard error.
pub fn journalctl_failed(code: &str, err: &str) -> String {
    format!("journalctl {code}: {err}")
}

/// Where the report lists the units, on a machine without systemctl.
pub const NO_SYSTEMCTL: &str = "systemctl is not on this machine, so there is no list of units.";
