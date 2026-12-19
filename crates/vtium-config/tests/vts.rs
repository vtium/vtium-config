//! The step after an install (ADR-1201 D5): vtium enabled on each VT a
//! head names where it is not, through `vtium console enable`, and the
//! start and restart that apply the new vtium.conf, run only after a yes.
//!
//! [`Machine`] stands in for sudo, `vtium console` and `systemctl`, and
//! checks what each real one checks: `vtium console enable` and
//! `systemctl start` and `restart` refuse a user who is not root, `vtium
//! console enable` refuses a VT another program holds and says when vtium
//! is enabled there already, and `vtium console status` prints its table
//! as the real one lays it out. The install itself runs through the
//! session and the TUI's save step with the system's directories, whose
//! privileged step, `sudo vtium-config apply DIR`, the stand-in sudo
//! answers without writing anything. Where the bundle records Save's
//! answer, the stand-in takes the step on the VTs as the real `apply`
//! does, through vtium-config-core's own `vts::after_apply`, as root.

#[path = "common/checker.rs"]
mod checker;

use vtium_testscript as script;

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use vtium_config::draft::{After, Plan};
use vtium_config::drafts::{Session, Unrouted};
use vtium_config::vts::{self, Applied, Mode, Outcome, Question, Status};
use vtium_config_core::words as cw;
use vtium_config_tui::save::Step;

/// The machine the commands act on.
#[derive(Clone, Debug, Default)]
struct Machine {
    /// The VTs where vtium's unit starts at boot, by mode.
    enabled: BTreeMap<u16, Mode>,
    /// The VTs vtium runs on now, by mode.
    running: BTreeMap<u16, Mode>,
    /// The VTs a graphical session holds, with its words.
    held: BTreeMap<u16, String>,
    /// What else runs on a VT, such as a getty.
    others: BTreeMap<u16, String>,
    /// Every command run, with `root` before it when sudo ran it.
    ran: Vec<String>,
    /// Whether vtium can split into a root process and a rendering process
    /// here, so `vtium console enable --seat` turns on the split's seat
    /// unit, as the real one does.
    split: bool,
    /// The folder of the VTs' run directories, where a stand-in vtium
    /// answers on a control socket; `None` where no vtium can reload.
    run_dir: Option<PathBuf>,
}

impl Machine {
    /// `vtium console status`'s table, laid out as the real one lays it
    /// out: each column but the last padded to its widest cell and two
    /// blanks.
    fn status(&self) -> String {
        let mut vts: Vec<u16> = (1..=6).collect();
        vts.extend(self.enabled.keys());
        vts.extend(self.running.keys());
        vts.extend(self.held.keys());
        vts.extend(self.others.keys());
        vts.sort_unstable();
        vts.dedup();
        let header = ["VT", "at boot", "when switched to", "running"].map(str::to_owned);
        let rows: Vec<[String; 4]> = vts
            .iter()
            .map(|&n| {
                let boot = match (n, self.enabled.get(&n)) {
                    (1, _) => "getty@tty1, display manager (sddm.service)".to_owned(),
                    (_, Some(m)) => format!("{}, getty to restore", m.unit(n)),
                    _ => String::new(),
                };
                let switched = match self.enabled.get(&n) {
                    Some(m) if (2..=6).contains(&n) => m.unit(n),
                    _ => String::new(),
                };
                let mut running: Vec<String> = Vec::new();
                if let Some(m) = self.running.get(&n) {
                    running.push(m.unit(n));
                }
                running.extend(self.others.get(&n).cloned());
                running.extend(self.held.get(&n).cloned());
                [n.to_string(), boot, switched, running.join(", ")]
                    .map(|c| if c.is_empty() { "-".to_owned() } else { c })
            })
            .collect();
        let mut widths = header.clone().map(|h| h.len());
        for row in &rows {
            for (w, cell) in widths.iter_mut().zip(row) {
                *w = (*w).max(cell.len());
            }
        }
        let mut out = String::from(
            "On a VT with no link of its own, logind starts vtium: autovt@.service links to vtium@.service.\n",
        );
        for row in std::iter::once(&header).chain(&rows) {
            let mut line = String::new();
            for (i, (cell, w)) in row.iter().zip(widths).enumerate() {
                if i == 3 {
                    line.push_str(cell);
                } else {
                    line.push_str(&format!("{cell:<w$}  "));
                }
            }
            out.push_str(line.trim_end());
            out.push('\n');
        }
        out.push_str("VT 1: the display manager sddm.service uses VT 1 at boot.\n");
        out
    }

    fn run(&mut self, argv: &[OsString]) -> io::Result<(bool, String)> {
        let words: Vec<String> = argv
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        let (root, words) = match words.split_first() {
            Some((sudo, rest)) if sudo == "sudo" => (true, rest.to_vec()),
            _ => (false, words.clone()),
        };
        self.ran.push(format!(
            "{}{}",
            if root { "root " } else { "" },
            words.join(" ")
        ));
        let w: Vec<&str> = words.iter().map(String::as_str).collect();
        match w.as_slice() {
            [_, "apply", dir] if root => {
                let dir = Path::new(dir);
                let manifest = std::fs::read_to_string(dir.join("MANIFEST")).expect("the bundle");
                let after = if manifest.lines().any(|l| l == "after\trestart") {
                    After::Restart
                } else if manifest.lines().any(|l| l == "after\tenable") {
                    After::Enable
                } else {
                    After::Caller
                };
                let conf = std::fs::read_to_string(dir.join("vtium.conf")).unwrap_or_default();
                let mut out = b"wrote /etc/vtium/vtium.conf\n".to_vec();
                // root asks each running vtium to reload, as the real
                // apply does once it wrote the files
                let reloaded = self
                    .run_dir
                    .as_deref()
                    .map(|run| vts::reload_all(run, None))
                    .unwrap_or_default();
                let mut as_root = |argv: &[OsString]| {
                    let mut argv = argv.to_vec();
                    argv.insert(0, "sudo".into());
                    self.run(&argv)
                };
                vts::after_apply(
                    after,
                    &conf,
                    &VTIUM.into(),
                    &["sudo".into()],
                    Outcome {
                        reloaded,
                        ..Outcome::default()
                    },
                    &mut as_root,
                    &mut out,
                );
                Ok((true, String::from_utf8(out).expect("UTF-8")))
            }
            [VTIUM, "console", "status"] => Ok((true, self.status())),
            [VTIUM, "console", "enable", flag, n] => {
                let words = format!("enable {flag} {n}");
                if !root {
                    return Ok((
                        false,
                        format!(
                            "vtium console {words}: this command needs root because the command changes systemd units. For example: sudo vtium console {words}\n"
                        ),
                    ));
                }
                let n: u16 = n.parse().expect("a VT");
                let mode = match (*flag, self.split) {
                    ("--seat", true) => Mode::SeatSplit,
                    ("--seat", false) => Mode::Seat,
                    _ => Mode::Direct,
                };
                if let Some(holder) = self.held.get(&n) {
                    return Ok((
                        false,
                        format!(
                            "vtium console {words}: VT {n} has a {holder}. vtium console does not enable vtium on VT {n}, because vtium must never take the VT or the display away. Give vtium another VT.\n"
                        ),
                    ));
                }
                if self.enabled.get(&n) == Some(&mode) {
                    return Ok((
                        true,
                        format!(
                            "vtium is already enabled in {} on VT {n}. Nothing changed.\n",
                            mode_words(mode)
                        ),
                    ));
                }
                self.enabled.insert(n, mode);
                Ok((
                    true,
                    format!(
                        "vtium is enabled in {} on VT {n}. systemd starts vtium there at the next boot. To start vtium now, run systemctl start {}.service. That command ends every session on VT {n}.\n",
                        mode_words(mode),
                        mode.unit(n)
                    ),
                ))
            }
            [vts::SYSTEMCTL, verb @ ("start" | "restart"), units @ ..] => {
                if !root {
                    return Ok((
                        false,
                        format!("Failed to {verb} {}: Access denied\n", units.join(" ")),
                    ));
                }
                for unit in units {
                    let (mode, n) =
                        unit_vt(unit).unwrap_or_else(|| panic!("{unit} is no unit of vtium's"));
                    self.running.insert(n, mode);
                    self.others.remove(&n);
                }
                Ok((true, String::new()))
            }
            _ => Err(io::Error::new(io::ErrorKind::NotFound, "no such command")),
        }
    }

    /// The commands that changed the machine: what root ran, but sudo's
    /// own `apply` and the status root reads before it acts.
    fn changes(&self) -> Vec<String> {
        self.ran
            .iter()
            .filter(|c| {
                c.starts_with("root ") && !c.contains(" apply ") && !c.ends_with(" console status")
            })
            .cloned()
            .collect()
    }
}

/// The stand-in console's path, as the session names it.
const VTIUM: &str = "/usr/bin/vtium";

/// A mode as `vtium console` names it.
fn mode_words(mode: Mode) -> &'static str {
    match mode {
        Mode::Direct => "direct mode",
        Mode::Seat => "seat mode",
        Mode::SeatSplit => "seat mode, split into a root process and a rendering process,",
    }
}

/// The VT and mode of a unit of vtium's, `vtium@tty12`.
fn unit_vt(unit: &str) -> Option<(Mode, u16)> {
    let (mode, n) = if let Some(n) = unit.strip_prefix("vtium-seat@tty") {
        (Mode::Seat, n)
    } else if let Some(n) = unit.strip_prefix("vtium-seat-split@tty") {
        (Mode::SeatSplit, n)
    } else {
        (Mode::Direct, unit.strip_prefix("vtium@tty")?)
    };
    Some((mode, n.parse().ok()?))
}

/// vtium on VTs 2 and 3 in direct mode, and a graphical session on VT 7.
fn laptop() -> Machine {
    let mut m = Machine::default();
    for n in [2, 3] {
        m.enabled.insert(n, Mode::Direct);
        m.running.insert(n, Mode::Direct);
    }
    m.held
        .insert(7, "graphical session of aaron (sddm, wayland)".into());
    m
}

const CONF: &str = "version = 1\n[look default]\n[display-group desk]\n[display-group terminal-1]\nvt = 12\n[rules]\ndisplay * -> desk\ninput class:keyboard -> roaming\n";

/// Runs `reach` on `conf` against `machine`, answering `answer`, with no
/// question when `answer` is `None`, where no vtium could reload: what it
/// printed, the questions it asked, and what it did.
fn reach(
    conf: &str,
    machine: &mut Machine,
    answer: Option<bool>,
) -> (String, Vec<String>, vts::Outcome) {
    reach_after(conf, machine, answer, BTreeMap::new())
}

/// [`reach`], after the vtium on each VT of `reloaded` answered the reload
/// as it says.
fn reach_after(
    conf: &str,
    machine: &mut Machine,
    answer: Option<bool>,
    reloaded: BTreeMap<u16, vts::Reload>,
) -> (String, Vec<String>, vts::Outcome) {
    let mut out = Vec::new();
    let mut asked = Vec::new();
    let mut ask = |out: &mut dyn io::Write, q: &str| -> bool {
        let _ = writeln!(out, "{q}");
        asked.push(q.to_owned());
        answer.unwrap_or(false)
    };
    let mut run = |argv: &[OsString]| machine.run(argv);
    let ask: Option<vtium_config::apply::Ask<'_>> = if answer.is_some() {
        Some(&mut ask)
    } else {
        None
    };
    let outcome = vts::reach(
        conf,
        &VTIUM.into(),
        &vts::Route::same(&["sudo".into()]),
        Outcome {
            reloaded,
            ..Outcome::default()
        },
        &mut run,
        ask,
        &mut out,
    );
    (String::from_utf8(out).expect("UTF-8"), asked, outcome)
}

#[test]
fn a_vt_a_head_names_where_vtium_is_not_enabled_is_enabled_and_started_after_a_yes() {
    let mut m = laptop();
    let (out, asked, outcome) = reach(CONF, &mut m, Some(true));
    assert_eq!(
        m.changes(),
        [
            "root /usr/bin/vtium console enable --direct 12",
            "root /usr/bin/systemctl start vtium@tty12",
            "root /usr/bin/systemctl restart vtium@tty2 vtium@tty3",
        ],
        "{out}"
    );
    // vtium console's own words reach the person
    assert!(
        out.contains(
            "vtium is enabled in direct mode on VT 12. systemd starts vtium there at the next boot."
        ),
        "{out}"
    );
    assert!(
        out.contains(&cw::not_enabled(12, &["terminal-1".to_owned()])),
        "{out}"
    );
    assert!(
        out.contains(&cw::mode_chosen(Mode::Direct, vts::Chosen::Shared)),
        "{out}"
    );
    assert!(
        out.contains("sudo /usr/bin/vtium console enable --direct 12\n"),
        "{out}"
    );
    assert_eq!(asked.len(), 1);
    assert!(
        asked[0].ends_with(&cw::start_and_restart(&[12], &[2, 3])),
        "{asked:?}"
    );
    assert!(asked[0].contains(cw::RESTART_KEEPS_SESSIONS), "{asked:?}");
    assert!(out.contains(&cw::running_on(&[2, 3, 12])), "{out}");
    assert_eq!(outcome.applied, Applied::Done(vec![2, 3, 12]));
    assert!(outcome.refused.is_empty());
}

#[test]
fn a_vt_vtium_is_enabled_on_already_is_not_enabled_again() {
    let mut m = laptop();
    let conf = CONF.replace("vt = 12", "vt = 3");
    let (out, asked, _) = reach(&conf, &mut m, Some(true));
    assert!(
        !m.ran.iter().any(|c| c.contains("console enable")),
        "{:?}\n{out}",
        m.ran
    );
    assert!(!out.contains(cw::WHAT_A_HEAD_IS), "{out}");
    // the restart is still offered: the new file applies only then
    assert_eq!(
        asked,
        [format!(
            "{} {} {}",
            cw::restart_old(&[2, 3]),
            cw::RESTART_KEEPS_SESSIONS,
            cw::restart_on(&[2, 3])
        )]
    );
}

#[test]
fn vtium_console_s_refusal_is_shown_and_the_head_s_vt_named() {
    let mut m = laptop();
    let conf = CONF.replace("vt = 12", "vt = 7");
    let (out, _, outcome) = reach(&conf, &mut m, Some(false));
    assert!(
        out.contains("vtium console enable --direct 7: VT 7 has a graphical session of aaron (sddm, wayland). vtium console does not enable vtium on VT 7"),
        "{out}"
    );
    assert!(
        out.contains(&cw::not_enabled_refused(
            7,
            &["terminal-1".to_owned()],
            "sudo /usr/bin/vtium console enable --direct 7"
        )),
        "{out}"
    );
    assert_eq!(outcome.refused, [(7, vec!["terminal-1".to_owned()])]);
    // nothing starts on the refused VT
    assert!(
        !m.ran.iter().any(|c| c.contains("vtium@tty7")),
        "{:?}",
        m.ran
    );
    assert_eq!(
        vts::message("desk", &outcome),
        format!(
            "{} {}",
            cw::installed("desk"),
            cw::not_enabled_so_absent(7, &["terminal-1".to_owned()])
        )
    );
}

#[test]
fn nothing_starts_or_restarts_without_a_yes() {
    for answer in [Some(false), None] {
        let mut m = laptop();
        let (out, asked, outcome) = reach(CONF, &mut m, answer);
        assert_eq!(
            m.changes(),
            ["root /usr/bin/vtium console enable --direct 12"],
            "{answer:?}: {out}"
        );
        assert_eq!(asked.len(), usize::from(answer.is_some()), "{answer:?}");
        assert!(
            out.ends_with("To apply the new vtium.conf now, run:\n  sudo /usr/bin/systemctl start vtium@tty12\n  sudo /usr/bin/systemctl restart vtium@tty2 vtium@tty3\n"),
            "{answer:?}: {out}"
        );
        let applied = if answer.is_some() {
            Applied::Declined
        } else {
            Applied::Nothing
        };
        assert_eq!(outcome.applied, applied);
    }
}

#[test]
fn the_mode_is_the_one_vtium_s_vts_use_else_direct_mode() {
    let mut seat = Machine::default();
    seat.enabled.insert(2, Mode::Seat);
    seat.running.insert(2, Mode::Seat);
    let (out, _, _) = reach(CONF, &mut seat, Some(true));
    assert_eq!(
        seat.changes(),
        [
            "root /usr/bin/vtium console enable --seat 12",
            "root /usr/bin/systemctl start vtium-seat@tty12",
            "root /usr/bin/systemctl restart vtium-seat@tty2",
        ],
        "{out}"
    );
    let mut mixed = seat.clone();
    mixed.ran.clear();
    mixed.enabled.insert(3, Mode::Direct);
    mixed.enabled.remove(&12);
    mixed.running.remove(&12);
    let (out, _, _) = reach(CONF, &mut mixed, None);
    assert!(
        out.contains(&cw::mode_chosen(Mode::Direct, vts::Chosen::Mixed)),
        "{out}"
    );
    let mut none = Machine::default();
    let (out, asked, _) = reach(CONF, &mut none, Some(true));
    assert!(
        out.contains(&cw::mode_chosen(Mode::Direct, vts::Chosen::NoVt)),
        "{out}"
    );
    assert_eq!(asked, ["Start vtium on VT 12?"]);
}

/// Seat mode's two units are one mode: on a machine whose VTs mix them,
/// vtium-config enables in seat mode, and `vtium console` chooses the
/// unit. vtium then starts on the unit it enabled, which status reads
/// back, and restarts on the unit each VT runs (ADR-1400 D4, "Seat mode
/// under the split").
#[test]
fn vtium_starts_on_the_seat_unit_vtium_console_enabled() {
    let mut m = Machine {
        split: true,
        ..Machine::default()
    };
    m.enabled.insert(2, Mode::Seat);
    m.running.insert(2, Mode::Seat);
    m.enabled.insert(4, Mode::SeatSplit);
    m.running.insert(4, Mode::SeatSplit);
    let (out, _, _) = reach(CONF, &mut m, Some(true));
    assert!(
        out.contains(&cw::mode_chosen(Mode::Seat, vts::Chosen::Shared)),
        "{out}"
    );
    assert_eq!(
        m.changes(),
        [
            "root /usr/bin/vtium console enable --seat 12",
            "root /usr/bin/systemctl start vtium-seat-split@tty12",
            "root /usr/bin/systemctl restart vtium-seat@tty2 vtium-seat-split@tty4",
        ],
        "{out}"
    );
    assert_eq!(m.running.get(&12), Some(&Mode::SeatSplit));
}

/// A status table that names the split's seat unit reads as vtium's, in
/// seat mode, and never as another program on the VT.
#[test]
fn the_split_seat_unit_reads_as_vtiums_own() {
    let text = "VT  at boot                                  when switched to       running
1   getty@tty1                               -                      -
3   vtium-seat-split@tty3, getty to restore  vtium-seat-split@tty3  vtium-seat-split@tty3
";
    let status = vts::read_status(text).expect("the table");
    assert_eq!(status.enabled, BTreeMap::from([(3, Mode::SeatSplit)]));
    assert_eq!(status.running, BTreeMap::from([(3, Mode::SeatSplit)]));
    assert!(status.others.is_empty(), "{:?}", status.others);
    assert_eq!(vts::mode(&status).0.flag(), "--seat");
}

#[test]
fn starting_vtium_where_a_getty_runs_says_it_ends_its_sessions() {
    let mut m = laptop();
    m.others.insert(12, "getty@tty12".into());
    let (_, asked, _) = reach(CONF, &mut m, Some(false));
    assert!(
        asked[0].contains(&cw::start_stops(12, "getty@tty12")),
        "{asked:?}"
    );
}

#[test]
fn a_status_that_cannot_be_read_enables_nothing_and_says_why() {
    let mut out = Vec::new();
    let mut ran = Vec::new();
    let mut run = |argv: &[OsString]| -> io::Result<(bool, String)> {
        ran.push(vts::shown(argv));
        Ok((
            false,
            "vtium console status: this host was not booted with systemd.\n".to_owned(),
        ))
    };
    let outcome = vts::reach(
        CONF,
        &VTIUM.into(),
        &vts::Route::same(&["sudo".into()]),
        Outcome::default(),
        &mut run,
        None,
        &mut out,
    );
    let out = String::from_utf8(out).expect("UTF-8");
    assert_eq!(ran, ["/usr/bin/vtium console status"]);
    assert_eq!(
        out,
        format!(
            "{}\n/usr/bin/vtium console status\nvtium console status: this host was not booted with systemd.\n",
            vtium_config_core::words::STATUS_UNREADABLE
        )
    );
    assert_eq!(
        outcome,
        vts::Outcome {
            unread: true,
            reloaded: Default::default(),
            ..vts::Outcome::default()
        }
    );
}

/// `vtium console status` as it ran on the maintainer's machine, read as
/// the real table lays it out: a masked unit is not enabled, and a VT
/// only logind starts vtium on when switched to is.
#[test]
fn the_real_status_table_reads_as_vtium_console_lays_it_out() {
    let text = "On a VT with no link of its own, logind starts vtium: autovt@.service links to vtium@.service.
The display manager is sddm.service (/etc/systemd/system/display-manager.service links to sddm.service).
VT  at boot                                     when switched to  running
1   getty@tty1, display manager (sddm.service)  -                 -
2   vtium@tty2, getty to restore                vtium@tty2        vtium@tty2
3   vtium@tty3 masked                           -                 -
4   -                                           vtium-seat@tty4   vtium-seat@tty4
5   vtium-dev@tty5                              vtium-dev@tty5    vtium-dev@tty5
6   vtium@tty6, getty to restore                vtium@tty6        vtium@tty6
7   -                                           -                 graphical session of aaron (sddm, wayland)
VT 1: the display manager sddm.service uses VT 1 at boot.
";
    let status = vts::read_status(text).expect("the table");
    assert_eq!(
        status,
        Status {
            enabled: BTreeMap::from([(2, Mode::Direct), (4, Mode::Seat), (6, Mode::Direct)]),
            running: BTreeMap::from([(2, Mode::Direct), (4, Mode::Seat), (6, Mode::Direct)]),
            others: BTreeMap::from([
                (5, "vtium-dev@tty5".to_owned()),
                (7, "graphical session of aaron (sddm, wayland)".to_owned()),
            ]),
        }
    );
    assert_eq!(vts::read_status("vtium console status: no systemd\n"), None);
    // the stand-in's table reads the same way
    let m = laptop();
    let status = vts::read_status(&m.status()).expect("the stand-in's table");
    assert_eq!(status.enabled, m.enabled);
    assert_eq!(status.running, m.running);
}

/// A store and paths of the test's own, with the system's configuration
/// directory, so the install takes sudo's route and the step after it runs.
struct Bench {
    root: PathBuf,
}

fn bench(name: &str) -> Bench {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("vts")
        .join(name);
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("a fresh bench");
    }
    std::fs::create_dir_all(root.join("home")).expect("the bench");
    script::executable(&root.join("vtium"), checker::CHECKER);
    Bench { root }
}

impl Bench {
    fn store(&self) -> vtium_config::store::Store {
        let root = self.root.clone();
        vtium_config::store::Store::locate(
            1000,
            move |name: &str| match name {
                "HOME" => Some(root.join("home").into()),
                "XDG_CONFIG_HOME" => Some(root.join("home/config").into()),
                "XDG_STATE_HOME" => Some(root.join("home/state").into()),
                _ => None,
            },
            |_| None,
        )
        .expect("the store")
    }

    fn paths(&self) -> vtium_config::places::Paths {
        let system = vtium_config::apply::Targets::system();
        vtium_config::places::Paths {
            configdir: system.configdir,
            frits: system.frits,
            drafts: self.root.join("home/bundles"),
            sudo: "sudo".into(),
            vtium: self.root.join("vtium").into(),
            helper: vtium_config::specimen::Helper {
                program: "/bin/false".into(),
                options: Vec::new(),
            },
            sys: self.root.join("sys"),
        }
    }

    /// The draft `bench`, current, holding `text`, a vtium.conf no machine
    /// has installed.
    fn draft(&self, text: &str) {
        let store = self.store();
        store.write_draft("bench", text).expect("the draft");
        store.set_current(Some("bench")).expect("the settings");
    }
}

/// `machine`'s runner, with the stand-in console's path as the session
/// names it read as [`VTIUM`].
fn runner<'a>(
    machine: &'a mut Machine,
    vtium: &'a OsString,
) -> impl FnMut(&[OsString]) -> io::Result<(bool, String)> + 'a {
    move |argv: &[OsString]| {
        let argv: Vec<OsString> = argv
            .iter()
            .map(|a| if a == vtium { VTIUM.into() } else { a.clone() })
            .collect();
        machine.run(&argv)
    }
}

/// A draft that adds a comment line, so it differs from whatever the
/// machine running the test has installed.
fn conf(name: &str) -> String {
    format!("# the {name} test's draft\n{CONF}")
}

/// The command line's install and the TUI's save run the same commands
/// on the VTs. The command line asks at the terminal after the install,
/// and runs them through sudo; the TUI asks before it saves, reading where
/// vtium runs as the user and changing nothing, and its privileged step
/// runs them as root once it wrote the file.
#[test]
fn the_tui_s_save_and_the_command_line_install_do_the_same_after_the_install() {
    let mut said: Vec<(Vec<String>, String, Vec<String>)> = Vec::new();
    // the command line's install
    {
        let b = bench("cli");
        let text = conf("cli-tui");
        b.draft(&text);
        let paths = b.paths();
        let session = Session {
            store: b.store(),
            paths: &paths,
        };
        let mut m = laptop();
        let mut out = Vec::new();
        let mut asked = Vec::new();
        let mut ask = |out: &mut dyn io::Write, q: &str| -> bool {
            let _ = writeln!(out, "{q}");
            asked.push(q.to_owned());
            true
        };
        let mut run = runner(&mut m, &paths.vtium);
        session
            .install(
                "bench",
                &text,
                Unrouted::Refuse,
                &mut run,
                Some(&mut ask),
                &mut out,
            )
            .expect("installed");
        drop(run);
        let out = String::from_utf8(out).expect("UTF-8");
        let after = out[out
            .find(cw::WHAT_A_HEAD_IS)
            .expect("the step after the install")..]
            .replace(&*paths.vtium.to_string_lossy(), VTIUM);
        said.push((m.changes(), after, asked));
    }
    let [(cli, cli_after, cli_asked)] = said.as_slice() else {
        panic!("one install");
    };
    assert_eq!(
        cli,
        &[
            "root /usr/bin/vtium console enable --direct 12",
            "root /usr/bin/systemctl start vtium@tty12",
            "root /usr/bin/systemctl restart vtium@tty2 vtium@tty3",
        ]
    );
    assert_eq!(cli_asked.len(), 1, "{cli_after}");
    // the TUI's save: the question first, read as the user, with nothing
    // changed
    let b = bench("tui");
    let text = conf("cli-tui");
    b.draft(&text);
    let paths = b.paths();
    let session = Session {
        store: b.store(),
        paths: &paths,
    };
    let mut m = laptop();
    let mut run = runner(&mut m, &paths.vtium);
    let asked =
        vtium_config_tui::save::privileged::step(&session, "bench", &Plan::default(), &mut run)
            .expect("asked");
    // the keys that wait for a restart are those the draft changes from
    // the file this machine has installed
    let installed = session
        .installed()
        .expect("the installed file")
        .unwrap_or_default();
    drop(run);
    assert_eq!(
        asked.step,
        Step::Asks(Question {
            enable: vec![(12, vec!["terminal-1".to_owned()])],
            start: vec![12],
            restart: vec![2, 3],
            ends: Vec::new(),
            keys: vts::restart_keys(&installed, &text),
            cannot_reload: vec![2, 3],
            reload: Vec::new(),
        })
    );
    assert_eq!(m.ran, ["/usr/bin/vtium console status"]);
    // a yes saves, and the privileged step itself enables, starts and
    // restarts vtium, as the command line's install does
    let yes = Plan {
        after: After::Restart,
        ..Plan::default()
    };
    let mut run = runner(&mut m, &paths.vtium);
    let saved =
        vtium_config_tui::save::privileged::step(&session, "bench", &yes, &mut run).expect("saved");
    drop(run);
    assert_eq!(&m.changes(), cli);
    assert_eq!(
        saved.step,
        Step::Done(Some(Outcome {
            refused: Vec::new(),
            applied: Applied::Done(vec![2, 3, 12]),
            unread: false,
            reloaded: Default::default(),
            trial: None,
        }))
    );
    let after = &saved.said[saved
        .said
        .find(cw::WHAT_A_HEAD_IS)
        .expect("the step after the install")..];
    assert!(
        after.contains(vtium_config_core::words::RESTART_CHOSEN),
        "{after}"
    );
    assert!(
        after.contains("vtium is enabled in direct mode on VT 12."),
        "{after}"
    );
}

/// A no to Save's question saves and enables vtium on the VT a head names,
/// and starts and restarts nothing; the privileged step says so in lines
/// the save reads back.
#[test]
fn a_no_before_the_save_enables_and_restarts_nothing() {
    let b = bench("tui-no");
    let text = conf("tui-no");
    b.draft(&text);
    let paths = b.paths();
    let session = Session {
        store: b.store(),
        paths: &paths,
    };
    let mut m = laptop();
    let no = Plan {
        after: After::Enable,
        ..Plan::default()
    };
    let mut run = runner(&mut m, &paths.vtium);
    let saved =
        vtium_config_tui::save::privileged::step(&session, "bench", &no, &mut run).expect("saved");
    drop(run);
    assert_eq!(
        m.changes(),
        ["root /usr/bin/vtium console enable --direct 12"]
    );
    assert_eq!(
        saved.step,
        Step::Done(Some(Outcome {
            refused: Vec::new(),
            applied: Applied::Declined,
            unread: false,
            reloaded: Default::default(),
            trial: None,
        }))
    );
    assert!(saved.said.contains("vts declined"), "{}", saved.said);
}

/// What the privileged step prints of what became of the VTs reads back
/// as it was, each refused VT with the heads that name it.
#[test]
fn the_outcome_lines_read_back_as_they_were_written() {
    let conf = CONF.replace("vt = 12", "vt = 7");
    for outcome in [
        Outcome {
            refused: vec![(7, vec!["terminal-1".to_owned()])],
            applied: Applied::Done(vec![2, 3]),
            unread: false,
            reloaded: Default::default(),
            trial: None,
        },
        Outcome {
            refused: Vec::new(),
            applied: Applied::Failed,
            unread: false,
            reloaded: Default::default(),
            trial: None,
        },
        Outcome {
            refused: Vec::new(),
            applied: Applied::Nothing,
            unread: true,
            reloaded: Default::default(),
            trial: None,
        },
        Outcome {
            refused: Vec::new(),
            applied: Applied::Declined,
            unread: false,
            reloaded: Default::default(),
            trial: None,
        },
    ] {
        let mut out = b"wrote /etc/vtium/vtium.conf\n".to_vec();
        outcome.write(&mut out);
        let said = String::from_utf8(out).expect("UTF-8");
        assert_eq!(Outcome::read(&said, &conf), Some(outcome), "{said}");
    }
    assert_eq!(Outcome::read("wrote /etc/vtium/vtium.conf\n", &conf), None);
}

/// Save's question names what starting vtium on a VT stops.
#[test]
fn the_question_before_the_save_names_what_a_start_stops() {
    let mut m = laptop();
    m.others.insert(12, "getty@tty12".into());
    let status = vts::read_status(&m.status()).expect("the table");
    let q = vts::ahead(CONF, CONF, &status, None);
    assert_eq!(q.start, [12]);
    assert_eq!(q.restart, [2, 3]);
    assert_eq!(q.ends, [(12, "getty@tty12".to_owned())]);
    // vtium enabled on VT 12 already, and running there: nothing to start
    m.enabled.insert(12, Mode::Direct);
    m.running.insert(12, Mode::Direct);
    m.others.clear();
    let status = vts::read_status(&m.status()).expect("the table");
    let q = vts::ahead(CONF, CONF, &status, None);
    assert!(q.enable.is_empty() && q.start.is_empty(), "{q:?}");
    assert_eq!(q.restart, [2, 3, 12]);
}

/// A refusal from `vtium console` leaves the install done: the command
/// line's install succeeds, the draft is recorded as installed, and the
/// refusal is on screen.
#[test]
fn a_refused_vt_leaves_the_install_in_place() {
    let b = bench("refused");
    let text = conf("refused").replace("vt = 12", "vt = 7");
    b.draft(&text);
    let paths = b.paths();
    let session = Session {
        store: b.store(),
        paths: &paths,
    };
    let mut m = laptop();
    let mut out = Vec::new();
    let mut run = runner(&mut m, &paths.vtium);
    let done = session.install("bench", &text, Unrouted::Refuse, &mut run, None, &mut out);
    drop(run);
    let out = String::from_utf8(out).expect("UTF-8");
    assert!(done.is_ok(), "{done:?}\n{out}");
    assert!(out.contains("installed draft bench\n"), "{out}");
    assert!(
        out.contains("VT 7 has a graphical session of aaron"),
        "{out}"
    );
    assert!(
        out.contains(&cw::not_enabled_refused(
            7,
            &["terminal-1".to_owned()],
            &format!("sudo {} console enable --direct 7", paths.vtium.display())
        )),
        "{out}"
    );
}

/// An install into directories that are not the system's, as a test or a
/// trial names them, enables nothing and offers nothing: no vtium on a VT
/// reads that vtium.conf.
#[test]
fn an_install_into_other_directories_leaves_the_vts_alone() {
    let b = bench("other");
    let mut paths = b.paths();
    paths.configdir = b.root.join("etc");
    let session = Session {
        store: b.store(),
        paths: &paths,
    };
    assert_eq!(session.via(), None);
    let mut m = laptop();
    let mut out = Vec::new();
    let mut run = runner(&mut m, &paths.vtium);
    assert_eq!(
        session.after(CONF, Outcome::default(), &mut run, None, &mut out),
        None
    );
    drop(run);
    assert!(m.ran.is_empty(), "{:?}", m.ran);
    assert!(out.is_empty());
    // the system's directories take sudo's route
    let paths = b.paths();
    let session = Session {
        store: b.store(),
        paths: &paths,
    };
    assert_eq!(session.via(), Some(vec![OsString::from("sudo")]));
}

/// As root, `apply` runs `vtium console` and `systemctl` with a PATH of
/// its own, whatever PATH the person who ran sudo carried over, so that a
/// program of the person's own named `systemctl`, or one that `vtium
/// console` looks up, never runs as root.
#[test]
fn the_step_as_root_runs_its_programs_with_a_path_of_its_own() {
    let b = bench("root-path");
    let console = b.root.join("console");
    let status = Machine::default().status();
    script::executable(
        &console,
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$PATH\" >> \"$0.path\"\nif [ \"$2\" = status ]; then\ncat <<'EOF'\n{status}EOF\nfi\nexit 0\n"
        ),
    );
    let mut out = Vec::new();
    let outcome = vts::after_apply(
        After::Enable,
        CONF,
        &console.clone().into(),
        &[],
        Outcome::default(),
        &mut vts::run_as_root,
        &mut out,
    );
    let out = String::from_utf8(out).expect("UTF-8");
    // the status, the enable on VT 12 and the status that reads back the
    // unit it enabled ran, and nothing started
    assert_eq!(outcome.applied, Applied::Declined, "{out}");
    let paths = std::fs::read_to_string(b.root.join("console.path")).expect("the console ran");
    let paths: Vec<&str> = paths.lines().collect();
    assert_eq!(paths, [vts::ROOT_PATH; 3], "{out}");
}

/// What root's step prints for the person to run later, after a no to
/// Save's question or a VT that `vtium console` refused, carries the route
/// the person ran `apply` through, since the person runs it as a user:
/// root itself ran the step's own commands with no route.
#[test]
fn the_commands_root_s_step_prints_for_later_carry_the_person_s_route() {
    let mut m = laptop();
    let conf = CONF.replace("vt = 12\n", "vt = 12\n[display-group terminal-2]\nvt = 7\n");
    let mut out = Vec::new();
    let mut as_root = |argv: &[OsString]| {
        let mut argv = argv.to_vec();
        argv.insert(0, "sudo".into());
        m.run(&argv)
    };
    let outcome = vts::after_apply(
        After::Enable,
        &conf,
        &VTIUM.into(),
        &["sudo".into()],
        Outcome::default(),
        &mut as_root,
        &mut out,
    );
    let out = String::from_utf8(out).expect("UTF-8");
    assert_eq!(
        outcome.refused,
        [(7, vec!["terminal-2".to_owned()])],
        "{out}"
    );
    // root ran the enable on VT 12 itself, with no route
    assert!(
        out.contains("\n/usr/bin/vtium console enable --direct 12\n"),
        "{out}"
    );
    assert!(
        out.contains(&format!(
            "{}\n",
            cw::not_enabled_refused(
                7,
                &["terminal-2".to_owned()],
                "sudo /usr/bin/vtium console enable --direct 7"
            )
        )),
        "{out}"
    );
    assert!(
        out.contains("To apply the new vtium.conf now, run:\n  sudo /usr/bin/systemctl start vtium@tty12\n  sudo /usr/bin/systemctl restart vtium@tty2 vtium@tty3\n"),
        "{out}"
    );
}

/// A stand-in vtium's control socket on VT `vt` under the run directory
/// `run`. Like the real one it takes one connection, reads one request,
/// and answers `reload` with `answer` and anything else with `error
/// unknown-request`. The handle gives back the request it read. It waits
/// at most ten seconds for the connection, so that a step that never asks
/// fails the test instead of hanging it.
fn serve(run: &Path, vt: u16, answer: &'static str) -> std::thread::JoinHandle<String> {
    use rustix::net::{
        AddressFamily, RecvFlags, SendFlags, SocketAddrUnix, SocketFlags, SocketType, accept, bind,
        listen, recv, send, socket_with, sockopt,
    };
    let path = vtium_settings::control::socket_path(run, vt);
    std::fs::create_dir_all(path.parent().expect("the VT's run directory")).expect("made");
    let socket = socket_with(
        AddressFamily::UNIX,
        SocketType::SEQPACKET,
        SocketFlags::CLOEXEC,
        None,
    )
    .expect("a socket");
    bind(&socket, &SocketAddrUnix::new(&path).expect("a path")).expect("bound");
    listen(&socket, 4).expect("listening");
    sockopt::set_socket_timeout(
        &socket,
        sockopt::Timeout::Recv,
        Some(std::time::Duration::from_secs(10)),
    )
    .expect("a bound on the wait");
    std::thread::spawn(move || {
        let conn = accept(&socket).expect("a connection");
        let mut bytes = [0_u8; 64];
        let (got, _) = recv(&conn, &mut bytes, RecvFlags::empty()).expect("a request");
        let request = String::from_utf8_lossy(bytes.get(..got).unwrap_or_default()).into_owned();
        let said = if request == vtium_settings::control::RELOAD {
            answer
        } else {
            "error unknown-request"
        };
        send(&conn, said.as_bytes(), SendFlags::NOSIGNAL).expect("answered");
        request
    })
}

/// A run directory of the test's own, empty. It lies under the system's
/// temporary directory, not cargo's, because a stand-in control socket
/// under it must fit the 108 bytes of a Unix socket address, as one under
/// the real `/run/vtium` does, wherever cargo builds.
fn run_dir(name: &str) -> PathBuf {
    let run = std::env::temp_dir()
        .join(format!("vtium-vts-{}", std::process::id()))
        .join(name);
    if run.exists() {
        std::fs::remove_dir_all(&run).expect("a fresh run directory");
    }
    std::fs::create_dir_all(&run).expect("the run directory");
    run
}

/// The answer `line` as the reload on a VT came to it.
fn answered(line: &str) -> vts::Reload {
    vts::Reload::Answered(vtium_settings::control::Answer::parse(line))
}

/// A draft that changes only the look's font size from what this machine
/// has installed, so that each running vtium applies it at once: the
/// installed file with one more `font-size` line on top, whose value the
/// file's own `font-size` line, if it has one, overrides.
fn look_draft(session: &Session<'_>) -> String {
    let installed = session
        .installed()
        .expect("the installed file")
        .unwrap_or_default();
    format!("font-size = 23\n{installed}")
}

/// A machine where vtium runs on VTs 2 and 3 and on every VT a head of
/// `conf` names, so Save has nothing to start.
fn running_for(conf: &str) -> Machine {
    let mut m = laptop();
    for vt in vts::named(conf).into_keys() {
        m.enabled.insert(vt, Mode::Direct);
        m.running.insert(vt, Mode::Direct);
    }
    m
}

/// Save of a look on consoles that run a vtium that can reload asks no
/// restart before sudo. Its privileged step sends `reload` to each one,
/// restarts nothing, and the last screen says that the new file applies
/// now on each VT.
///
/// References:
/// - ADR-1406 D9: Save reloads in place of `systemctl restart`, and the
///   last screen says per VT what applied now.
#[test]
fn a_save_of_a_look_reloads_each_running_console_and_asks_no_restart() {
    let b = bench("reload-look");
    let paths = b.paths();
    let session = Session {
        store: b.store(),
        paths: &paths,
    };
    let text = look_draft(&session);
    b.draft(&text);
    let run = run_dir("reload-look");
    let mut m = running_for(&text);
    let vts_running: Vec<u16> = m.running.keys().copied().collect();
    let served: Vec<_> = vts_running
        .iter()
        .map(|vt| serve(&run, *vt, "ok"))
        .collect();
    m.run_dir = Some(run.clone());
    let mut runner = runner(&mut m, &paths.vtium);
    let saved = vtium_config::places::with_run_dir(&run, || {
        vtium_config_tui::save::privileged::step(&session, "bench", &Plan::default(), &mut runner)
    })
    .expect("saved");
    drop(runner);
    for handle in served {
        assert_eq!(handle.join().expect("served"), "reload");
    }
    // no question, and no systemctl: the reload applied the file
    let Step::Done(Some(outcome)) = &saved.step else {
        panic!("{:?}\n{}", saved.step, saved.said);
    };
    assert!(
        !m.ran.iter().any(|c| c.contains("systemctl")),
        "{:?}",
        m.ran
    );
    assert_eq!(outcome.applied, Applied::Nothing, "{}", saved.said);
    let reloaded: BTreeMap<u16, vts::Reload> =
        vts_running.iter().map(|vt| (*vt, answered("ok"))).collect();
    assert_eq!(outcome.reloaded, reloaded, "{}", saved.said);
    // the last screen says, for each VT, that the new file applies now
    let done = vtium_config_tui::save::done::Done::saved(
        "Saved.".to_owned(),
        Some(outcome.clone()),
        true,
        saved.said.clone(),
    );
    let lines: Vec<String> = done.lines().into_iter().map(|(l, _)| l).collect();
    for vt in &vts_running {
        let line = format!(" {}", vtium_config_tui::save::words::done_reloaded(*vt));
        assert!(lines.contains(&line), "{line}\n{lines:#?}");
    }
    assert!(
        !lines
            .iter()
            .any(|l| l.contains(vtium_config_tui::save::words::DONE_AT_START)),
        "{lines:#?}"
    );
}

/// A key that waits for a restart makes the restart question name it. The
/// command line asks after the reload, from the answer: it restarts only
/// the VT whose vtium named the key, after a yes. The TUI asks before
/// sudo, naming the keys the key table says wait, and its yes restarts the
/// VTs whose answer named one.
///
/// References:
/// - ADR-1406 D9: the restart question narrows to the keys that wait for
///   a restart, and names them.
#[test]
fn a_key_that_waits_for_a_restart_is_named_in_the_restart_question() {
    let conf = CONF.replace("vt = 12", "vt = 3");
    // the command line: VT 2 answered restart=cluster-width, VT 3 plain ok
    let mut m = laptop();
    let reloaded = BTreeMap::from([
        (2, answered("ok next-session=login restart=cluster-width")),
        (3, answered("ok")),
    ]);
    let (out, asked, outcome) = reach_after(&conf, &mut m, Some(true), reloaded.clone());
    assert_eq!(asked.len(), 1, "{out}");
    assert!(
        asked[0].starts_with(&cw::restart_because(2, &reloaded[&2])),
        "{asked:?}"
    );
    assert!(asked[0].ends_with("Restart vtium on VT 2?"), "{asked:?}");
    assert_eq!(
        m.changes(),
        ["root /usr/bin/systemctl restart vtium@tty2"],
        "{out}"
    );
    // the reload's own lines, the change that waits for the next session
    // among them
    let said = cw::reload_said(2, &reloaded[&2]);
    assert_eq!(said.len(), 2, "{said:?}");
    for line in said {
        assert!(out.contains(&line), "{line}\n{out}");
    }
    assert_eq!(outcome.applied, Applied::Done(vec![2]));
    // the TUI: the question before sudo names the key from the key table
    let run = run_dir("restart-key");
    for vt in [2, 3] {
        std::fs::create_dir_all(run.join(format!("tty{vt}"))).expect("made");
        std::fs::write(vtium_settings::control::socket_path(&run, vt), "").expect("a socket");
    }
    let status = vts::read_status(&laptop().status()).expect("the table");
    let draft = format!("display-wait = 9\n{conf}");
    let q = vts::ahead(&draft, &conf, &status, Some(&run));
    assert_eq!(q.keys, ["display-wait"]);
    assert_eq!(q.restart, [2, 3]);
    assert!(q.cannot_reload.is_empty());
    assert_eq!(q.reload, [2, 3]);
    // a change that applies in place asks nothing
    let draft = format!("font-size = 23\n{conf}");
    assert!(vts::ahead(&draft, &conf, &status, Some(&run)).is_empty());
    // root's yes restarts the VT whose vtium named a key, and no other
    let mut m = laptop();
    let mut out = Vec::new();
    let mut as_root = |argv: &[OsString]| {
        let mut argv = argv.to_vec();
        argv.insert(0, "sudo".into());
        m.run(&argv)
    };
    let outcome = vts::after_apply(
        After::Restart,
        &conf,
        &VTIUM.into(),
        &["sudo".into()],
        Outcome {
            reloaded,
            ..Outcome::default()
        },
        &mut as_root,
        &mut out,
    );
    let out = String::from_utf8(out).expect("UTF-8");
    assert_eq!(outcome.applied, Applied::Done(vec![2]), "{out}");
    assert_eq!(m.changes(), ["root /usr/bin/systemctl restart vtium@tty2"]);
}

/// Away from the console, root tells each running vtium that the new file
/// waits for its next session, and nothing restarts: neither a key that
/// waits for a restart, nor an older vtium that does not know the
/// request, nor one that did not answer, since a restart would end the
/// sessions of the people on those VTs on a file nobody tried. Save's
/// question before sudo asks no restart either.
///
/// References:
/// - The UI spec's Fonts and looks, decision 2: away from the console, Save installs with no trial and leaves the running sessions.
#[test]
fn away_from_the_console_no_running_vtium_restarts() {
    let conf = CONF.replace("vt = 12", "vt = 3");
    let draft = format!("display-wait = 9\n{conf}");
    // VT 2 has no socket. Accepting a start on VT 12 must not restart it.
    let waits = BTreeMap::from([(3, vts::Reload::Waits(None))]);
    let mut m = laptop();
    let mut out = Vec::new();
    let mut as_root = |argv: &[OsString]| {
        let mut argv = argv.to_vec();
        argv.insert(0, "sudo".into());
        m.run(&argv)
    };
    let outcome = vts::after_apply(
        After::Restart,
        CONF,
        &VTIUM.into(),
        &["sudo".into()],
        Outcome {
            reloaded: waits.clone(),
            ..Outcome::read("trial away", CONF).expect("remote save")
        },
        &mut as_root,
        &mut out,
    );
    let out = String::from_utf8(out).expect("UTF-8");
    assert_eq!(
        m.changes(),
        [
            "root /usr/bin/vtium console enable --direct 12",
            "root /usr/bin/systemctl start vtium@tty12",
        ],
        "{:?}\n{out}",
        m.changes()
    );
    assert_eq!(outcome.applied, Applied::Done(vec![12]), "{out}");
    for (vt, wait) in &waits {
        for line in cw::reload_said(*vt, wait) {
            assert!(out.contains(&line), "{line}\n{out}");
        }
    }
    // apply's lines read back as the waits they were
    let read = Outcome::read(&out, CONF).expect("the outcome");
    assert_eq!(read.reloaded, waits);
    // the TUI's question before sudo
    let run = run_dir("away");
    for vt in [2, 3] {
        std::fs::create_dir_all(run.join(format!("tty{vt}"))).expect("made");
        std::fs::write(vtium_settings::control::socket_path(&run, vt), "").expect("a socket");
    }
    let status = vts::read_status(&laptop().status()).expect("the table");
    let q = vts::ahead(&draft, &conf, &status, Some(&run));
    assert_eq!(q.restart, [2, 3], "on the console");
    assert!(q.away().is_empty(), "away");
}

/// A Save that changes a key whose head a reload starts again in place,
/// such as `mode`, `mouse` or a head's `consoles`, or that changes the
/// heads and the rules, asks no restart where vtium can reload: the
/// reload applies the change and keeps the sessions. A key of the restart
/// class still asks, and is the only key named.
///
/// References:
/// - ADR-1406 D3: a reload starts a head again in place for these keys.
/// - ADR-1406 D9: the restart question narrows to the keys that wait for
///   a restart.
#[test]
fn a_save_that_changes_a_heads_mode_or_rules_asks_no_restart() {
    let conf = CONF.replace("vt = 12", "vt = 3");
    let run = run_dir("head-rebuilt");
    for vt in [2, 3] {
        std::fs::create_dir_all(run.join(format!("tty{vt}"))).expect("made");
        std::fs::write(vtium_settings::control::socket_path(&run, vt), "").expect("a socket");
    }
    let status = vts::read_status(&laptop().status()).expect("the table");
    let rebuilt = format!("mode = 1024x768\nno-mouse\nno-hwaccel\n{conf}")
        .replace(
            "[display-group desk]\n",
            "[display-group desk]\nconsoles = 3\n",
        )
        .replace(
            "display * -> desk",
            "display connector:HDMI-A-1 -> terminal-1\ndisplay * -> desk",
        );
    assert_ne!(rebuilt, conf);
    assert_eq!(vts::restart_keys(&conf, &rebuilt), Vec::<String>::new());
    let q = vts::ahead(&rebuilt, &conf, &status, Some(&run));
    assert!(q.is_empty(), "{q:?}");
    assert_eq!(q.reload, [2, 3]);
    let with_restart = format!("display-wait = 5\n{rebuilt}");
    let q = vts::ahead(&with_restart, &conf, &status, Some(&run));
    assert_eq!(q.keys, ["display-wait"]);
    assert_eq!(q.restart, [2, 3]);
}

/// The answer `sessions-end=head:NAME`, a head the reload kept while its
/// sessions run, is said in words on the command line, and is no reason
/// to restart.
///
/// References:
/// - ADR-1406 D6: a head kept for its sessions.
/// - ADR-1406 D7: vtium-config says each code of the answer in words.
#[test]
fn a_head_kept_for_its_sessions_is_said_in_words_and_asks_no_restart() {
    let conf = CONF.replace("vt = 12", "vt = 3");
    let kept = answered("ok next-session=login sessions-end=head:desk");
    let said = vtium_config_core::words::reload_said(2, &kept);
    assert_eq!(said.len(), 3, "{said:?}");
    assert!(said[2].contains("desk"), "{said:?}");
    assert!(!said[2].contains("sessions-end"), "{said:?}");
    let mut m = laptop();
    let reloaded = BTreeMap::from([(2, kept), (3, answered("ok"))]);
    let (out, asked, outcome) = reach_after(&conf, &mut m, Some(true), reloaded);
    assert_eq!(asked, Vec::<String>::new(), "{out}");
    for line in &said {
        assert!(out.contains(line.as_str()), "{line}\n{out}");
    }
    assert!(!out.contains("also answered"), "{out}");
    assert_eq!(m.changes(), Vec::<String>::new(), "{out}");
    assert_eq!(outcome.applied, Applied::Nothing);
}

/// A VT whose vtium has no control socket, one older than the reload,
/// keeps today's restart question, beside a VT that reloads.
///
/// References:
/// - ADR-1406 D9: the question is asked for a VT whose vtium has no
///   control socket, as before the reload.
#[test]
fn a_vtium_with_no_control_socket_keeps_the_restart_question() {
    let conf = CONF.replace("vt = 12", "vt = 3");
    let run = run_dir("no-socket");
    std::fs::create_dir_all(run.join("tty3")).expect("made");
    std::fs::write(vtium_settings::control::socket_path(&run, 3), "").expect("a socket");
    let status = vts::read_status(&laptop().status()).expect("the table");
    let q = vts::ahead(&conf, &conf, &status, Some(&run));
    assert_eq!(q.cannot_reload, [2]);
    assert_eq!(q.restart, [2]);
    assert_eq!(q.reload, [3]);
    assert!(q.keys.is_empty());
    // with no run directory, no vtium can reload
    let q = vts::ahead(&conf, &conf, &status, None);
    assert_eq!(q.cannot_reload, [2, 3]);
    // the command line: VT 3 reloaded, VT 2 has no socket
    let mut m = laptop();
    let reloaded = BTreeMap::from([(3, answered("ok"))]);
    let (out, asked, outcome) = reach_after(&conf, &mut m, Some(true), reloaded);
    assert_eq!(
        asked,
        [format!(
            "{} {} Restart vtium on VT 2?",
            vtium_config_core::words::restart_old(&[2]),
            vtium_config_core::words::RESTART_KEEPS_SESSIONS
        )],
        "{out}"
    );
    assert_eq!(m.changes(), ["root /usr/bin/systemctl restart vtium@tty2"]);
    assert_eq!(outcome.applied, Applied::Done(vec![2]));
}

/// A vtium that refuses the reload, or does not apply the file, keeps its
/// configuration, and both the command line and Save's last screen say
/// why; neither is a reason to restart.
///
/// References:
/// - ADR-1406 D7: the answers `not-allowed` and `not-applied` with their
///   reasons.
#[test]
fn a_refused_reload_and_a_file_not_applied_say_why_and_restart_nothing() {
    use vtium_config_tui::save::words;
    let conf = CONF.replace("vt = 12", "vt = 3");
    let reloaded = BTreeMap::from([
        (2, answered("error not-allowed")),
        (3, answered("error not-applied invalid")),
    ]);
    let mut m = laptop();
    let (out, asked, outcome) = reach_after(&conf, &mut m, Some(true), reloaded.clone());
    assert!(asked.is_empty(), "{asked:?}");
    assert!(m.changes().is_empty(), "{:?}", m.ran);
    for vt in [2, 3] {
        for line in cw::reload_said(vt, &reloaded[&vt]) {
            assert!(out.contains(&line), "{line}\n{out}");
        }
    }
    assert_eq!(outcome.reloaded, reloaded);
    let done =
        vtium_config_tui::save::done::Done::saved("Saved.".to_owned(), Some(outcome), true, out);
    let lines: Vec<String> = done.lines().into_iter().map(|(l, _)| l).collect();
    for line in [words::done_not_allowed(2), words::done_invalid(3)] {
        assert!(lines.contains(&format!(" {line}")), "{line}\n{lines:#?}");
    }
}

/// `vtium config restore N --apply` installs through the same install as
/// `install --overwrite`, so root asks each running vtium to reload, the
/// command line says what each did, and a reload that applied asks no
/// restart.
///
/// References:
/// - ADR-1406 D9: restore takes the same step as Save.
#[test]
fn restore_s_install_reloads_each_running_console_as_save_does() {
    let b = bench("restore-reload");
    let paths = b.paths();
    let session = Session {
        store: b.store(),
        paths: &paths,
    };
    let text = look_draft(&session);
    b.draft(&text);
    let run = run_dir("restore-reload");
    let mut m = running_for(&text);
    let vts_running: Vec<u16> = m.running.keys().copied().collect();
    let served: Vec<_> = vts_running
        .iter()
        .map(|vt| serve(&run, *vt, "ok"))
        .collect();
    m.run_dir = Some(run);
    let mut out = Vec::new();
    let mut asked = Vec::new();
    let mut ask = |out: &mut dyn io::Write, q: &str| -> bool {
        let _ = writeln!(out, "{q}");
        asked.push(q.to_owned());
        true
    };
    let mut run = runner(&mut m, &paths.vtium);
    session
        .install_over(
            "bench",
            &text,
            vtium_config::drafts::Over::Overwrite,
            Unrouted::Refuse,
            &mut run,
            Some(&mut ask),
            &mut out,
        )
        .expect("installed");
    drop(run);
    for handle in served {
        assert_eq!(handle.join().expect("served"), "reload");
    }
    let out = String::from_utf8(out).expect("UTF-8");
    assert!(asked.is_empty(), "{asked:?}\n{out}");
    assert!(
        !m.ran.iter().any(|c| c.contains("systemctl")),
        "{:?}",
        m.ran
    );
    for vt in vts_running {
        assert!(
            out.contains(&cw::reload_said(vt, &answered("ok"))[0]),
            "{out}"
        );
    }
}
