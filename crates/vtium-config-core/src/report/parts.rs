//! The report's parts, each gathered from the machine through
//! [`super::read`] and written as plain lines.

use std::io;

use super::Machine;
use super::edid::Edid;
use super::read::{FILE_MAX, indented};
use super::units::{Journal, Unit, Units, revision};
use super::words;

/// The packaged console, whose `console status` and `check-config` the
/// report runs.
const VTIUM: &str = "/usr/bin/vtium";

/// The value of `key` in an os-release file's `text`, its quotes taken
/// off.
fn os_release<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines()
        .filter_map(|l| l.split_once('='))
        .find(|(k, _)| k.trim() == key)
        .map(|(_, v)| v.trim().trim_matches('"').trim_matches('\''))
}

/// The system part: the kernel, the architecture, the distribution, and
/// whether systemd and logind run.
pub fn system(m: &Machine, _: &Units) -> String {
    let mut s = String::new();
    match m.text("/proc/sys/kernel/osrelease", 256) {
        Ok(r) => s.push_str(&format!("{}\n", words::kernel(r.trim()))),
        Err(e) => s.push_str(&format!(
            "{}\n",
            words::kernel(&m.cannot("/proc/sys/kernel/osrelease", &e))
        )),
    }
    match m.text("/proc/sys/kernel/arch", 256) {
        Ok(a) => s.push_str(&format!("{}\n", words::architecture(a.trim()))),
        Err(_) => s.push_str(&format!(
            "{}\n",
            words::architecture_of_build(std::env::consts::ARCH)
        )),
    }
    let release = ["/etc/os-release", "/usr/lib/os-release"]
        .iter()
        .find_map(|f| m.text(f, 64 * 1024).ok());
    match release {
        Some(text) => {
            let name = os_release(&text, "NAME").unwrap_or(words::NO_NAME);
            match os_release(&text, "VERSION_ID") {
                Some(v) => s.push_str(&format!("{}\n", words::distribution_version(name, v))),
                None => s.push_str(&format!("{}\n", words::distribution(name))),
            }
        }
        None => s.push_str(&format!("{}\n", words::DISTRIBUTION_UNKNOWN)),
    }
    let systemd = m.path("/run/systemd/system").is_dir();
    s.push_str(if systemd {
        words::SYSTEMD_INIT
    } else {
        words::SYSTEMD_NOT_INIT
    });
    s.push('\n');
    s.push_str(if m.path("/run/systemd/seats").is_dir() {
        words::LOGIND_RUNS
    } else {
        words::LOGIND_NOT_RUNNING
    });
    s.push('\n');
    s
}

/// Runs the packaged vtium's subcommand `words` when its `--help` names
/// it, and says what it printed under `label`; or says why it did not run.
fn vtium_subcommand(m: &Machine, words: &[&str], label: &str) -> String {
    let path = m.path(VTIUM);
    if !path.is_file() {
        return format!("{}\n", words::subcommand_not_installed(VTIUM, label));
    }
    let named = words.join(" ");
    let help = m.run(&path, &["--help"]).map(|r| r.out).unwrap_or_default();
    let listed = format!("vtium {named}"); // not on screen: the subcommand as vtium's help names it
    if !help.contains(&listed) {
        return format!("{}\n", words::subcommand_missing(label, &named));
    }
    match m.run(&path, words) {
        Ok(ran) => {
            let code = ran
                .code
                .map_or_else(|| words::STOPPED_BY_SIGNAL.to_owned(), words::exits);
            let both = format!("{}{}", ran.out, ran.err);
            let text = if both.trim().is_empty() {
                format!("    {}\n", words::PRINTED_NOTHING)
            } else {
                indented(&both)
            };
            format!("{label} {code}:\n{text}")
        }
        Err(e) => format!("{}\n", words::cannot_run(label, &e)),
    }
}

/// The value of `key` in `systemctl show`'s output.
fn property<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .find_map(|l| l.strip_prefix(key).and_then(|r| r.strip_prefix('=')))
        .unwrap_or_default()
        .trim()
}

/// The consoles part: `vtium console status`, and each unit's state.
pub fn consoles(m: &Machine, units: &Units) -> String {
    let mut s = vtium_subcommand(m, &["console", "status"], "vtium console status"); // not on screen: a command, not words
    s.push('\n');
    if let Some(why) = &units.listed {
        s.push_str(why);
        s.push('\n');
    }
    if units.units.is_empty() {
        s.push_str(&format!("{}\n", words::no_unit_loaded(m.boot_words())));
        return s;
    }
    let systemctl = m.program("systemctl");
    let journal = matches!(units.journal, Journal::Readable);
    for u in &units.units {
        let shown = systemctl.as_ref().map(|p| {
            m.run(
                p,
                &[
                    "show",
                    "--no-pager",
                    "-p",
                    "ActiveState",
                    "-p",
                    "SubState",
                    "-p",
                    "ActiveEnterTimestamp",
                    "-p",
                    "NRestarts",
                    &u.name,
                ],
            )
        });
        let mut line = format!("{}:", u.name);
        match shown {
            Some(Ok(ran)) => {
                let o = &ran.out;
                match (property(o, "ActiveState"), property(o, "SubState")) {
                    ("", _) => line.push_str(&format!(" {}", words::NO_STATE)),
                    (active, "") => line.push_str(&format!(" {active}")),
                    (active, sub) => line.push_str(&format!(" {active} ({sub})")),
                }
                let since = property(o, "ActiveEnterTimestamp");
                if !since.is_empty() {
                    line.push_str(&format!(" {}", words::since(since)));
                }
                let n = property(o, "NRestarts");
                if !n.is_empty() {
                    line.push_str(&format!(", {}", words::restarted(n)));
                }
            }
            Some(Err(e)) => line.push_str(&format!(" {}", words::cannot_run_systemctl(&e))),
            None => line.push_str(&format!(" {}", words::STATE_UNKNOWN)),
        }
        if journal
            && !u.name.contains("-getty@")
            && let Some(r) = revision(m, &u.name)
        {
            line.push_str(&format!(", {}", words::revision(&r)));
        }
        s.push_str(&line);
        s.push('\n');
    }
    s
}

/// The DRM cards in sysfs, by number.
fn cards(m: &Machine) -> io::Result<Vec<u32>> {
    let mut cards: Vec<u32> = m
        .names("/sys/class/drm")?
        .iter()
        .filter_map(|n| n.trim_end_matches('/').strip_prefix("card")?.parse().ok())
        .collect();
    cards.sort_unstable();
    Ok(cards)
}

/// The connectors in sysfs, of card `card` or of every card: each
/// connector's name, such as `DP-1`, and its directory's absolute path.
pub fn connectors(m: &Machine, card: Option<u32>) -> Vec<(String, String)> {
    let names = m.names("/sys/class/drm").unwrap_or_default();
    names
        .iter()
        .map(|n| n.trim_end_matches('/'))
        .filter_map(|n| {
            let rest = n.strip_prefix("card")?;
            let (number, name) = rest.split_once('-')?;
            let number: u32 = number.parse().ok()?;
            card.is_none_or(|c| c == number)
                .then(|| (name.to_owned(), format!("/sys/class/drm/{n}")))
        })
        .collect()
}

/// One line of a sysfs file of the connector or card directory `dir`.
fn line(m: &Machine, dir: &str, file: &str) -> Option<String> {
    let text = m.text(&format!("{dir}/{file}"), 4096).ok()?;
    let line = text.lines().next()?.trim().to_owned();
    (!line.is_empty()).then_some(line)
}

/// The displays part: each card's driver and render node, and each of its
/// connectors.
pub fn displays(m: &Machine, _: &Units) -> String {
    let cards = match cards(m) {
        Ok(c) if c.is_empty() => return format!("{}\n", words::NO_CARD),
        Ok(c) => c,
        Err(e) => return format!("{}\n", m.cannot("/sys/class/drm", &e)),
    };
    let mut s = String::new();
    for n in cards {
        let dir = format!("/sys/class/drm/card{n}");
        let driver = std::fs::read_link(m.path(&format!("{dir}/device/driver")))
            .ok()
            .and_then(|l| l.file_name().map(|f| f.to_string_lossy().into_owned()));
        let render = m
            .names(&format!("{dir}/device/drm"))
            .unwrap_or_default()
            .into_iter()
            .map(|r| r.trim_end_matches('/').to_owned())
            .find(|r| r.starts_with("renderD"));
        s.push_str(&format!(
            "card{n}: {}, {}\n",
            driver.map_or_else(|| words::NO_DRIVER.to_owned(), |d| words::driver(&d)),
            render.map_or_else(
                || words::NO_RENDER_NODE.to_owned(),
                |r| words::render_node(&r)
            ),
        ));
        for (name, dir) in connectors(m, Some(n)) {
            let mut said = vec![
                line(m, &dir, "status").unwrap_or_else(|| words::STATUS_UNKNOWN.to_owned()),
                line(m, &dir, "enabled").unwrap_or_else(|| words::ENABLED_UNKNOWN.to_owned()),
            ];
            if let Some(mode) = line(m, &dir, "modes") {
                said.push(words::preferred_mode(&mode));
            }
            if let Some(edid) = Edid::read(m, &dir) {
                said.push(
                    edid.name()
                        .map_or_else(|| words::MONITOR_NO_NAME.to_owned(), |n| words::monitor(&n)),
                );
                if let Some((w, h)) = edid.mm() {
                    said.push(words::size_mm(w, h));
                }
            }
            s.push_str(&format!("  {name}: {}\n", said.join(", ")));
        }
    }
    s
}

/// The configuration part: vtium.conf without its comments, the files in
/// `/etc/vtium` and its fonts directory, and `vtium check-config`.
pub fn configuration(m: &Machine, _: &Units) -> String {
    let conf = "/etc/vtium/vtium.conf";
    let mut s = String::new();
    match m.text(conf, FILE_MAX) {
        Ok(text) => {
            let kept: String = text
                .lines()
                .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
                .map(|l| format!("    {l}\n"))
                .collect();
            s.push_str(&format!("{}\n", words::conf_kept(conf)));
            if kept.is_empty() {
                s.push_str(&format!("    {}\n", words::SETS_NOTHING));
            } else {
                s.push_str(&kept);
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            s.push_str(&format!("{}\n", words::no_conf(conf)));
        }
        Err(e) => s.push_str(&format!("{}\n", m.cannot(conf, &e))),
    }
    for dir in ["/etc/vtium", "/etc/vtium/fonts"] {
        match m.names(dir) {
            Ok(names) if names.is_empty() => s.push_str(&format!("{}\n", words::dir_empty(dir))),
            Ok(names) => s.push_str(&format!("{}\n", words::files_in(dir, &names.join(", ")))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                s.push_str(&format!("{}\n", words::no_dir(dir)));
            }
            Err(e) => s.push_str(&format!("{}\n", m.cannot(dir, &e))),
        }
    }
    s.push_str(&vtium_subcommand(
        m,
        &["check-config"],
        "vtium check-config", // not on screen: a command, not words
    ));
    s
}

/// The logs part: each unit's latest log lines in the boot the report
/// reads.
pub fn logs(m: &Machine, units: &Units) -> String {
    let mut s = format!("{}\n", words::HELPERS_IN_UNIT);
    match &units.journal {
        Journal::Missing => {
            s.push_str(&format!("{}\n", words::NO_JOURNALCTL));
            return s;
        }
        Journal::Unreadable(said) => {
            s.push_str(&format!("{}\n", words::journal_unreadable(said)));
            return s;
        }
        Journal::NoPreviousBoot(said) => {
            s.push_str(&format!("{}\n", words::no_previous_boot(said)));
            return s;
        }
        Journal::Readable => {}
    }
    let logged: Vec<&Unit> = units.units.iter().filter(|u| u.log.is_some()).collect();
    if logged.is_empty() {
        s.push_str(&format!("{}\n", words::nothing_logged(m.boot_words())));
    }
    for u in logged {
        s.push_str(&format!(
            "\n{}\n{}",
            words::last_lines(&u.name, m.lines, m.boot_words()),
            indented(u.log.as_deref().unwrap_or_default())
        ));
    }
    s
}

/// The kernel display state part: debugfs's atomic state of each card, as
/// root.
pub fn kernel_state(m: &Machine, _: &Units) -> String {
    if m.euid != 0 {
        return format!("{}\n", words::NEEDS_ROOT);
    }
    let cards = match cards(m) {
        Ok(c) if c.is_empty() => return format!("{}\n", words::NO_CARD),
        Ok(c) => c,
        Err(e) => return format!("{}\n", m.cannot("/sys/class/drm", &e)),
    };
    let mut s = String::new();
    for n in cards {
        // debugfs names a card's directory by its minor number, and newer
        // kernels by its device's PCI address too
        let mut tried = vec![format!("/sys/kernel/debug/dri/{n}/state")];
        if let Some(pci) = std::fs::read_link(m.path(&format!("/sys/class/drm/card{n}/device")))
            .ok()
            .and_then(|l| l.file_name().map(|f| f.to_string_lossy().into_owned()))
        {
            tried.push(format!("/sys/kernel/debug/dri/{pci}/state"));
        }
        let mut first_error = None;
        let mut read = None;
        for path in &tried {
            match m.text(path, FILE_MAX) {
                Ok(text) => {
                    read = Some((path, text));
                    break;
                }
                Err(e) => {
                    first_error.get_or_insert(e);
                }
            }
        }
        match (read, first_error) {
            (Some((path, text)), _) => {
                s.push_str(&format!(
                    "{}\n{}",
                    words::card_state(n, path),
                    indented(&text)
                ));
            }
            (None, Some(e)) => s.push_str(&format!(
                "card{n}: {}\n",
                m.cannot(tried.first().map_or("", String::as_str), &e)
            )),
            (None, None) => {}
        }
    }
    s
}
