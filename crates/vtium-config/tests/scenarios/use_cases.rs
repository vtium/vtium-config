//! The stand-in runner of the use cases. vtium-config's use cases are
//! how-tos in the person's words, each an acceptance test case: one
//! `.case` file under `tests/acceptance/`, in three parts, `Given`, `When`
//! and `Then`. The use-case reader `vtium-use-cases` turns each one into a
//! plan: the machine's files, the steps as macro lines, label checks,
//! commands and restarts of vtium, and the checks after each step. This
//! runner plays each plan as tier 3's runner plays it in its VM, with
//! stand-ins where the VM has the real thing.
//!
//! - The machine is a folder of the case's own. Its `machine` folder
//!   stands for the system's folders: `machine/etc/vtium` is the system's
//!   configuration folder, and the case's fonts lie under the system font
//!   folder `machine/usr/local/share/fonts`, as they do in the VM. vtium's
//!   own pointer pictures lie where the package installs them,
//!   `machine/usr/share/vtium/pointers.svg`, as in the VM. Its `sys` and
//!   `udev` folders hold the case's displays and input devices as sysfs
//!   and udev's database show them. The person's home is a folder of its
//!   own, and so is the person's runtime folder, `XDG_RUNTIME_DIR`, where
//!   an install that runs as the person checks a draft's new font sets.
//! - vtium-config is the real binary, run on a pty whose far side is the
//!   stand-in console of `sim.rs`. It plays the plan's macro lines from a
//!   pipe as a live run, `--macro - --live --macro-debug DIR`, so Save and
//!   Use act on the case's machine. The runner names the configuration
//!   folder through `..`, so vtium-config takes it as a folder the person
//!   chose: Save installs into it as the person, and the person's own
//!   font files there pass the trust rule. The stand-in machine has no
//!   root, so the stand-in for sudo refuses, and the tests' stand-in for
//!   `vtium check-config` checks each draft.
//! - A command runs the real binary at the person's shell, on the same
//!   machine, once vtium-config has quit, with the console's pty as its
//!   controlling terminal, so `look use` asks the stand-in console for its
//!   trial as `u` does. The runner keeps what it printed and its exit
//!   status.
//! - A step that plays a macro by its name is the macro's own lines in the
//!   plan, which the runner plays as it plays any macro line.
//! - A restart of vtium is the stand-in console's restart, which reads
//!   the installed vtium.conf again.
//! - A logout and a login on the console is the stand-in console's new
//!   session, which reads the installed vtium.conf again only where
//!   vtium-config said with `next-session` that it waits for the next
//!   session, as a Save away from the console does.
//! - A program's request for a grid is XTWINOPS 8 written on the
//!   console's pty, which the stand-in console grants or refuses.
//! - An edit of vtium.conf in another editor writes the machine's
//!   installed vtium.conf with the step's text, while vtium-config runs
//!   on with what it shows.
//! - The person's editor, `$VISUAL`, is a script of the machine's that
//!   saves the file it is given with the text of the latest edit as text,
//!   and exits. Before none, it leaves the file as it is.
//!
//! A `Press` step that names a label checks the label before the key:
//! the runner reads the latest screen the player wrote, and plays the key
//! only when the screen's words hold `[KEY] Label`. Otherwise the step
//! fails, naming the key and the label.
//!
//! A case starts where its plan says. A task done at the shell starts
//! there, with no vtium-config open, and its first step runs at the
//! shell. A case whose first step is in the TUI starts with vtium-config
//! open on its first screen, after the checks at the start, so a label
//! check of the first step reads the screen vtium-config opened on. A
//! later step in the TUI starts vtium-config again where it does not run.
//!
//! After each macro line, the runner waits for the step's file that the
//! player writes once the TUI rests, then for the console to read every
//! byte the TUI wrote. Then it judges the checks of that step, in order.
//! A check of the screen reads the step's file; a check of a field reads
//! the fields file the player wrote beside it, and a check of the changes
//! not saved reads the step file's top row, both through
//! `vtium_use_cases::judge_screen`; a check of the console reads the
//! stand-in console; a check of a command reads the last command's exit
//! status; a check of the files reads the case's machine through
//! `vtium_use_cases::judge`, and `nothing changed` through
//! `vtium_use_cases::unchanged`. A check of the whole screen masks the
//! step's screen and compares it with the case's baseline for the step
//! through `vtium_use_cases::baselines`; with `VTIUM_CONFIG_BLESS` set,
//! the runner writes each baseline that is missing or moved and lists it
//! as unapproved. A case stops at its first
//! mismatch, and the failure names the case's line, the point, the step,
//! what it found, the screen and the console's log.
//!
//! A case with a `waits-for` line is expected to fail until the defect it
//! names is fixed, and the test fails once such a case passes.
//!
//! `VTIUM_USE_CASE=NAME` plays only the cases whose names begin with
//! NAME, such as `looks/create`, and keeps their folders for a look.
//!
//! References:
//! - ADR-1516 D1: one set of cases, and the stand-in runner in the
//!   scenario tests.
//! - ADR-1516 D4: what a check reads, and how the stand-in runner reads
//!   it.
//! - ADR-1516 D6: tier 3's runner, which this one plays as.
//! - ADR-1516 D7: a case stops at its first mismatch, with its evidence.
//! - ADR-1516 D9: the stand-in console refuses what the real console
//!   refuses.
//! - ADR-1518 D3: the runner checks a `Press` step's label, and reads the
//!   screen vtium-config opened on before the first step; a step plays a
//!   macro by its name.
//! - ADR-1518 D2, D4: a field read by its label from the fields file, the
//!   top row's count of the changes not saved, and a command's exit
//!   status.
//! - ADR-1518 D2, "The whole screen": the screen against the case's state
//!   baseline, judged by this runner alone.

use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::fd::AsFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{Winsize, tcsetwinsize};
use vtium_use_cases::baselines::{self, Judged, Store};
use vtium_use_cases::{Action, Case, Check, Device, Files, Plan, PlanCheck, Root, Start};

use crate::sim::Console;

#[path = "../common/checker.rs"]
pub(crate) mod checker;
#[path = "../common/font_helper.rs"]
mod font_helper;

const BIN: &str = env!("CARGO_BIN_EXE_vtium-config");

/// How long the runner waits for vtium-config to finish a step or to
/// leave. The bound only keeps a broken case from hanging the test; the
/// gates run many test binaries at once, so it is generous.
const PATIENCE: Duration = Duration::from_secs(60);

/// How long the runner waits for vtium-config to leave after the step
/// that quits it, as long as a check waits for a fact to hold.
const LEAVING: Duration = Duration::from_secs(10);

/// Now, for a wait bounded only so the test fails instead of hanging.
#[expect(
    clippy::disallowed_methods,
    reason = "the wait for vtium-config, another process, is bounded so the test fails instead of hanging"
)]
fn now() -> std::time::Instant {
    std::time::Instant::now()
}

/// A short pause before the runner looks again for a file vtium-config
/// writes. vtium-config is another process, which tells the runner
/// nothing, so the runner looks again until the file is there.
#[expect(
    clippy::disallowed_methods,
    reason = "the runner looks again for a file another process writes; time reaches no state under test"
)]
fn pause() {
    std::thread::sleep(Duration::from_millis(5));
}

/// The draft the case's machine starts with, made current.
const DRAFT: &str = "mine";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn cases_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/acceptance")
}

/// The stand-in for sudo, which refuses: the case's machine has no
/// root, as the scenario walk's stand-in machine has none. Save and
/// Install need none, since they install into the case's own folder as
/// the person.
const SUDO: &str = "#!/bin/sh\necho 'sudo: no root on the stand-in machine' >&2\nexit 1\n";

/// The stand-in for `vtium check-config` that the crate's tests share,
/// which also takes `--with-active PATH`, as vtium-config passes it for
/// each font file a draft activates. The stand-in names each line that
/// holds `BAD` as an error, so a case's own files pass its check. Here it
/// also warns of stations, as the check of tier 3's console does
/// ([`STATIONS`]).
fn check_config() -> String {
    let fonts = "\ninactive\n";
    assert!(
        checker::CHECKER.contains(fonts),
        "the stand-in checks the fonts"
    );
    checker::CHECKER.replacen(
        fonts,
        &format!("\n{STATIONS}{POLICY}inactive\nstations\npolicy\n"),
        1,
    )
}

/// The note on the policy, which the real check writes on standard output
/// for every file, outside its exit status. The stand-in writes the note's
/// first sentence for a file whose top level says `policy = open`, so a
/// case can read a note that needs no action in both runners.
///
/// References:
/// - crates/vtium-settings/src/messages/words.rs: the note's words, which
///   begin "The policy is open" whatever else the file holds.
const POLICY: &str = r#"# the note on an open policy that the file states
policy() {
  sed '/^[[:space:]]*\[/,$d' "$file" | grep -qE '^[[:space:]]*policy[[:space:]]*=[[:space:]]*open[[:space:]]*$' || return 0
  echo "$file: The policy is open. Input from a device that no rule matches goes to the active terminal."
}
"#;

/// The check of stations in the stand-in console. Tier 3's console runs
/// as one process, since the use cases judge one console process's state,
/// so its check warns of a file that sets up stations: two display groups
/// or more under the closed policy. The warning counts against the file,
/// with exit status 1, and its words are the real check's.
///
/// References:
/// - ADR-1400 D4, "Stations": check-config warns, with exit status 1, of
///   stations on a vtium that runs no session process for each console.
/// - crates/vtium/src/check/conf.rs, `stations`, and
///   crates/vtium/src/check/words.rs, `stations_share` and
///   `SESSIONS_NOT_BUILT`: when the check warns, and its words.
/// - tools/tier3/t3_scenario.py, `TREE_WITHOUT`: tier 3's use cases run a
///   tree built without session processes.
const STATIONS: &str = r#"# a file that sets up stations, on a console that runs as one process
stations() {
  sed '/^[[:space:]]*\[/,$d' "$file" | grep -qE '^[[:space:]]*policy[[:space:]]*=[[:space:]]*closed[[:space:]]*$' || return 0
  heads=$(grep -cE '^[[:space:]]*\[(display-group|head)[[:space:]]+[^]]*\]' "$file")
  [ "$heads" -ge 2 ] || return 0
  echo "$file: This file sets up stations. Under the closed policy, its $heads display groups let several people use one machine at once, each at their own display and keyboard. One process of this vtium reads the terminal output of every station and holds the terminals of every station. A program that takes control of that process reaches every station. vtium still starts with this file and runs its stations. This vtium runs no separate session process for each console, because this build of vtium leaves out the feature session-processes, which vtium's packages include." >&2
  failed=1
}
"#;

/// The person's editor on the case's machine: it saves the file it is
/// given with the text at `text`, where an edit as text left one, and
/// exits.
fn editor(text: &Path) -> String {
    format!(
        "#!/bin/sh\nif [ -f '{text}' ]; then cat '{text}' > \"$1\"; fi\n",
        text = text.display()
    )
}

/// The case's machine: the folders that stand for the system's and the
/// person's, under a folder of the case's own.
struct Machine {
    dir: PathBuf,
    /// The system's configuration folder, `/etc/vtium` to the binary.
    etc: PathBuf,
    /// The folder that stands for the rest of the system's folders.
    system: PathBuf,
    home: PathBuf,
    sys: PathBuf,
    udev: PathBuf,
    sudo: PathBuf,
    /// The stand-in for `vtium check-config`, which vtium-config checks
    /// a draft with.
    console: PathBuf,
    head: String,
    /// Whether vtium-config runs away from the console, as in tmux or
    /// over ssh, as a case's `session away` says.
    away: bool,
}

impl Machine {
    /// An empty machine for the case `name`.
    fn new(name: &str, head: &str) -> Machine {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("use-cases")
            .join(name.replace('/', "--"));
        let _ = std::fs::remove_dir_all(&dir);
        let m = Machine {
            etc: dir.join("machine/etc/vtium"),
            system: dir.join("machine"),
            home: dir.join("home"),
            sys: dir.join("sys"),
            udev: dir.join("udev"),
            sudo: dir.join("bin/sudo"),
            console: dir.join("bin/vtium"),
            head: head.to_owned(),
            away: false,
            dir,
        };
        for d in [
            &m.etc,
            &m.system,
            &m.home,
            &m.sys.join("class/drm"),
            &m.sys.join("class/input"),
            &m.udev,
            &m.dir.join("bin"),
            &m.dir.join("tmp"),
            &m.dir.join("xdg-run"),
            &m.dir.join("files"),
        ] {
            std::fs::create_dir_all(d).expect("the machine's folders");
        }
        // the judge reads the configuration folder as `etc` of a folder
        std::os::unix::fs::symlink(&m.etc, m.dir.join("files/etc")).expect("a link to etc");
        vtium_testscript::executable(&m.sudo, SUDO);
        vtium_testscript::executable(&m.console, &check_config());
        vtium_testscript::executable(&m.dir.join("bin/editor"), &editor(&m.editor_text()));
        // vtium's own pointer pictures, where the package installs them, as
        // tier 3's guest has them, so the Looks tab lists the theme
        let svg = m.system.join("usr/share/vtium/pointers.svg");
        std::fs::create_dir_all(svg.parent().expect("a folder")).expect("the package's folder");
        std::fs::copy(vtium_settings::tree::POINTERS, &svg).expect("vtium's own pointer pictures");
        m
    }

    /// Where the plan's `ROOT` lies on this machine: `ROOT/etc` is the
    /// system's configuration folder, and the rest of `ROOT` a folder
    /// under the system's font folder `/usr/local/share/fonts`, as in tier
    /// 3's guest.
    fn root(&self) -> Root {
        let text = |p: &Path| p.to_str().expect("a path in UTF-8").to_owned();
        Root {
            etc: text(&self.etc),
            rest: text(&self.system.join("usr/local/share/fonts/vtium-use-cases")),
        }
    }

    /// The variables every program on this machine runs with: the
    /// person's home and its folders, the folders a test build reads in
    /// place of the system's, the font helper that vtium-config describes
    /// the case's fonts through, and the console's terminal. No VT is named,
    /// so nothing reaches a real console. Away from the console, as over
    /// ssh, vtium gave the session neither its head nor its console.
    fn vars(&self) -> Vec<(&'static str, OsString)> {
        let mut vars = vec![
            ("HOME", self.home.clone().into()),
            ("XDG_CONFIG_HOME", self.home.join(".config").into()),
            ("XDG_STATE_HOME", self.home.join(".local/state").into()),
            ("XDG_CACHE_HOME", self.home.join(".cache").into()),
            ("XDG_DATA_HOME", self.home.join(".local/share").into()),
            (
                vtium_config_core::places::SYSTEM_CONFIGDIR,
                self.etc.clone().into(),
            ),
            (
                vtium_config_core::places::SYSTEM_ROOT,
                self.system.clone().into(),
            ),
            (
                vtium_config_core::places::TEST_FONT_HELPER,
                font_helper::program().into(),
            ),
            ("TMPDIR", self.dir.join("tmp").into()),
            ("XDG_RUNTIME_DIR", self.dir.join("xdg-run").into()),
            ("VTIUM_HEAD", self.head.clone().into()),
            ("VTIUM_CONSOLE", CONSOLE.to_string().into()),
            ("TERM", "xterm-256color".into()),
            ("LANG", "C.UTF-8".into()),
            ("VISUAL", self.dir.join("bin/editor").into()),
        ];
        if self.away {
            vars.retain(|(name, _)| !matches!(*name, "VTIUM_HEAD" | "VTIUM_CONSOLE"));
        }
        vars
    }

    /// The text the person's editor saves the file it is given with, at
    /// the latest edit as text.
    fn editor_text(&self) -> PathBuf {
        self.dir.join("editor-text")
    }

    /// The configuration folder as the runner names it to vtium-config:
    /// the system's, `/etc/vtium` to the binary, spelled through `..`, so
    /// vtium-config takes it as a folder the person named. It then saves
    /// into it as the person, and trusts the person's font files there,
    /// since the stand-in machine has no root to own them; on the real
    /// system, Save runs through sudo and the files belong to root. The
    /// path starts at the machine's folder, where every program of the
    /// machine runs, so the console's control socket under it,
    /// `run/tty5/control`, which vtium-config finds there for a folder the
    /// person named, has a path within a Unix socket's 108 bytes wherever
    /// the build's folder lies.
    fn configdir(&self) -> PathBuf {
        PathBuf::from("etc/../etc/vtium")
    }

    /// The folder of the stand-in console's VT in its run directory,
    /// which vtium-config looks for beside the configuration folder the
    /// person named.
    fn vt_dir(&self) -> PathBuf {
        self.etc.join("run").join(format!("tty{VT}"))
    }

    /// The binary, with this machine's variables and the options that
    /// name its folders, before `words`.
    fn binary(&self, words: &[&str]) -> Command {
        let mut c = Command::new(BIN);
        c.current_dir(&self.system);
        c.env_clear();
        c.env("PATH", std::env::var_os("PATH").unwrap_or_default());
        c.envs(self.vars());
        c.arg("--configdir")
            .arg(self.configdir())
            .arg("--frits")
            .arg(self.configdir().join("fonts"))
            .arg("--sys")
            .arg(&self.sys)
            .arg("--udev-data")
            .arg(&self.udev)
            .arg("--sudo")
            .arg(&self.sudo)
            .arg("--vtium")
            .arg(&self.console)
            .args(words);
        c
    }

    /// Writes `text` at the full path `path`, readable by all and
    /// writable by its owner alone, as vtium asks of an active font.
    fn write(&self, path: &str, text: &str) {
        use std::os::unix::fs::PermissionsExt;
        let at = Path::new(path);
        assert!(at.starts_with(&self.dir), "{path} is not on the machine");
        if let Some(dir) = at.parent() {
            std::fs::create_dir_all(dir).expect("the file's folder");
        }
        std::fs::write(at, text).expect("the machine's file");
        std::fs::set_permissions(at, std::fs::Permissions::from_mode(0o644)).expect("its mode");
    }

    /// The person's store of drafts.
    fn store(&self) -> vtium_config_core::store::Store {
        let vars = self.vars();
        vtium_config_core::store::Store::locate(
            rustix::process::geteuid().as_raw(),
            |name| {
                vars.iter()
                    .find(|(n, _)| *n == name)
                    .map(|(_, v)| v.clone())
            },
            |_| None,
        )
        .expect("the person's store")
    }

    /// The current draft's text, `None` when there is none.
    fn draft(&self) -> Option<String> {
        let store = self.store();
        let name = store.settings().ok()?.draft?;
        store.read_draft(&name).ok().flatten()
    }

    /// The files the checks read: every file under the configuration
    /// folder and the current draft.
    fn files(&self) -> Files {
        let mut files = Files::read(&self.dir.join("files")).expect("the machine's files");
        files.draft = self.draft();
        files
    }
}

/// A display's EDID base block naming `maker`, `product` and the serial
/// string `serial`, with its checksum.
fn edid(maker: &str, product: u16, serial: &str) -> Vec<u8> {
    let mut b = vec![0u8; 128];
    b.splice(..8, [0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0]);
    // three letters of five bits each, A being 1
    let id = maker.bytes().take(3).fold(0u16, |id, c| {
        (id << 5) | u16::from(c.saturating_sub(b'@') & 0x1f)
    });
    b.splice(8..10, id.to_be_bytes());
    b.splice(10..12, product.to_le_bytes());
    b.splice(54..59, [0, 0, 0, 0xff, 0]);
    let mut text = serial.as_bytes().to_vec();
    text.truncate(13);
    if text.len() < 13 {
        text.push(b'\n');
    }
    text.resize(13, b' ');
    b.splice(59..72, text);
    let sum = b.iter().fold(0u8, |s, &x| s.wrapping_add(x));
    b[127] = 0u8.wrapping_sub(sum);
    b
}

/// Writes the case's devices into the machine's sysfs and udev database,
/// as the kernel and udev lay them out: each display a connected
/// connector of the card at tier 3's guest's PCI address, or of a virtual
/// card, which has no path, where the case says so; and each keyboard and
/// mouse an input device on a USB port.
fn devices(m: &Machine, devices: &[Device]) {
    use std::os::unix::fs::symlink;
    let file = |path: &str, text: &[u8]| {
        let at = m.sys.join(path);
        std::fs::create_dir_all(at.parent().expect("a folder")).expect("sysfs");
        std::fs::write(at, text).expect("a sysfs file");
    };
    let link = |path: &str, target: &str| {
        let at = m.sys.join(path);
        std::fs::create_dir_all(at.parent().expect("a folder")).expect("sysfs");
        symlink(target, at).expect("a sysfs link");
    };
    // the card at tier 3's guest's PCI address (vtium_use_cases::CARD), and
    // a card under no bus, as a virtual card, for a display whose card has
    // no path
    let cards = [
        (
            "devices/pci0000:00/0000:00:01.0/drm/card0",
            0,
            Some(vtium_use_cases::CARD),
        ),
        ("devices/virtual/drm/card1", 1, None),
    ];
    let mut made = [false; 2];
    let mut displays = 0u32;
    let mut inputs = 0u32;
    for d in devices {
        let mut words = d.spec.split_whitespace();
        match words.next() {
            Some("display") => {
                let which = usize::from(d.identity.card.is_none());
                let (card, minor, path) = cards[which];
                if !made[which] {
                    made[which] = true;
                    file(&format!("{card}/dev"), format!("226:{minor}\n").as_bytes());
                    file(
                        &format!("{card}/uevent"),
                        format!(
                            "MAJOR=226\nMINOR={minor}\nDEVNAME=dri/card{minor}\nDEVTYPE=drm_minor\n"
                        )
                        .as_bytes(),
                    );
                    link(&format!("class/drm/card{minor}"), &format!("../../{card}"));
                    let entry = path.map_or_else(String::new, |p| format!("E:ID_PATH={p}\n"));
                    std::fs::write(m.udev.join(format!("c226:{minor}")), entry)
                        .expect("udev's entry for the card");
                }
                displays += 1;
                let conn = format!("{card}/card{minor}-{}", d.name);
                file(&format!("{conn}/status"), b"connected\n");
                file(
                    &format!("{conn}/connector_id"),
                    format!("{}\n", 30 + displays).as_bytes(),
                );
                file(&format!("{conn}/modes"), b"1920x1080\n");
                let block = d
                    .identity
                    .edid
                    .as_ref()
                    .map_or_else(Vec::new, |e| edid(&e.maker, e.product, &e.serial));
                file(&format!("{conn}/edid"), &block);
                link(
                    &format!("class/drm/card{minor}-{}", d.name),
                    &format!("../../{conn}"),
                );
            }
            Some(kind @ ("keyboard" | "mouse")) => {
                inputs += 1;
                let (vendor, product) = d.identity.id.expect("an input's id");
                let usb = format!("devices/pci0000:00/0000:00:14.0/usb1/1-{inputs}");
                let input = format!("input{inputs}");
                let event = format!("event{inputs}");
                let dir = format!("{usb}/input/{input}");
                let depth = dir.split('/').count();
                link(
                    &format!("{dir}/subsystem"),
                    &format!("{}class/input", "../".repeat(depth)),
                );
                let ev = if kind == "keyboard" { "120013" } else { "17" };
                for (name, value) in [
                    ("name", d.name.clone()),
                    ("id/vendor", format!("{vendor:04x}")),
                    ("id/product", format!("{product:04x}")),
                    ("capabilities/ev", ev.to_owned()),
                ] {
                    file(&format!("{dir}/{name}"), format!("{value}\n").as_bytes());
                }
                let node = format!("{dir}/{event}");
                let minor = 63 + inputs;
                file(&format!("{node}/dev"), format!("13:{minor}\n").as_bytes());
                file(
                    &format!("{node}/uevent"),
                    format!("MAJOR=13\nMINOR={minor}\nDEVNAME=input/{event}\n").as_bytes(),
                );
                link(&format!("{node}/device"), "..");
                link(
                    &format!("{node}/subsystem"),
                    &format!("{}class/input", "../".repeat(depth + 1)),
                );
                link(&format!("class/input/{event}"), &format!("../../{node}"));
                let class = if kind == "keyboard" {
                    "ID_INPUT_KEYBOARD=1\nE:ID_INPUT_KEY=1"
                } else {
                    "ID_INPUT_MOUSE=1"
                };
                // the path and the USB serial the case's line gives, else a
                // port of the machine's own and no serial
                let path = d
                    .identity
                    .path
                    .clone()
                    .unwrap_or_else(|| format!("pci-0000:00:14.0-usb-0:{inputs}:1.0"));
                let usb = match &d.identity.serial {
                    Some(s) => format!(
                        "E:ID_VENDOR_ID={:04x}\nE:ID_MODEL_ID={:04x}\nE:ID_SERIAL_SHORT={}\n",
                        s.vendor, s.product, s.serial
                    ),
                    None => format!("E:ID_VENDOR_ID={vendor:04x}\nE:ID_MODEL_ID={product:04x}\n"),
                };
                std::fs::write(
                    m.udev.join(format!("c13:{minor}")),
                    format!("I:1000\nE:ID_INPUT=1\nE:{class}\nE:ID_PATH={path}\n{usb}G:seat\n"),
                )
                .expect("udev's entry for the input");
            }
            _ => panic!("{}: an unknown device", d.spec),
        }
    }
}

/// The case's devices as the machine's sysfs and udev database report
/// them, read by the code vtium-config reads them with, each by the name
/// the case gives it.
fn present(m: &Machine, devices: &[Device]) -> Result<Vec<Device>, String> {
    let roots = vtium_platform::listing::Roots {
        sys: m.sys.clone(),
        udev_data: m.udev.clone(),
    };
    let read = vtium_config_core::flowmodel::present(&roots, &m.dir.join("no-udev-control"));
    devices
        .iter()
        .map(|d| {
            let found = read.devices.iter().find(|i| {
                if d.spec.starts_with("display") {
                    i.connector.as_deref() == Some(d.name.as_str())
                } else {
                    i.name.as_deref() == Some(d.name.as_str())
                }
            });
            match found {
                Some(identity) => Ok(Device {
                    name: d.name.clone(),
                    spec: d.spec.clone(),
                    identity: identity.clone(),
                }),
                None => Err(format!(
                    "the stand-in machine does not report {}: it reports {:?}",
                    d.spec, read.devices
                )),
            }
        })
        .collect()
}

/// A request to the console on the pty's far side, run on the console's
/// own thread.
type Job = Box<dyn FnOnce(&mut Console) + Send>;

/// Has the stand-in console reload the vtium.conf at a path: [`Pty::reloader`].
type Reloader = Box<dyn Fn(&Path) + Send>;

/// What asks the console, from the control socket's thread, whether it
/// runs every change of the candidate at the first path already, where
/// the installed vtium.conf is at the second (`Console::runs_already`).
/// A batch file staged beside the candidate must match the installed
/// batch file, as the real console compares the batch it would read with
/// the batch it runs.
type RunsCheck = Box<dyn Fn(&Path, &Path) -> bool + Send>;

/// The pty that vtium-config runs on, with the stand-in console on its
/// master side. The console lives on a thread of its own, which reads
/// what vtium-config writes and answers it, since vtium-term's terminal
/// stays on the thread that made it. The runner keeps the slave open for
/// the whole case, so the console lives across vtium-config's runs and
/// vtium's restarts.
struct Pty {
    jobs: std::sync::mpsc::Sender<Job>,
    slave: File,
    /// Held while a request is queued and its mark written, so the marks
    /// come in the order of the queue whichever thread queues.
    marking: std::sync::Arc<std::sync::Mutex<()>>,
}

impl Pty {
    /// The pty at `terminal`'s size, with the console of the head `head`
    /// on the machine whose configuration lies in `etc`.
    fn open(etc: &Path, head: &str, terminal: (u16, u16)) -> Pty {
        let (cols, rows) = terminal;
        let master =
            openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC).expect("a pty");
        grantpt(&master).expect("grantpt");
        unlockpt(&master).expect("unlockpt");
        let name = ptsname(&master, Vec::new()).expect("ptsname");
        let slave = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(rustix::fs::OFlags::NOCTTY.bits() as i32)
            .open(name.to_str().expect("a path"))
            .expect("the slave");
        tcsetwinsize(
            &master,
            Winsize {
                ws_row: rows,
                ws_col: cols,
                ws_xpixel: 0,
                ws_ypixel: 0,
            },
        )
        .expect("the grid");
        let mut master = File::from(master);
        let (jobs, queue) = std::sync::mpsc::channel::<Job>();
        let (etc, head) = (etc.to_owned(), head.to_owned());
        std::thread::spawn(move || {
            let mut console = Console::start(&etc, &head, terminal);
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = master.read(&mut buf) {
                // each NUL is the mark of one request, written after the
                // request was queued: the console reads the bytes before
                // the mark, then runs the request, then reads the bytes
                // after it, so a request sees every byte written before it
                // was queued and none written after
                for (at, part) in buf[..n].split(|&b| b == 0).enumerate() {
                    if at > 0 {
                        match queue.recv() {
                            Ok(job) => job(&mut console),
                            Err(_) => return,
                        }
                    }
                    let (replies, _) = console.read(part);
                    if !replies.is_empty() && master.write_all(&replies).is_err() {
                        return;
                    }
                }
            }
        });
        Pty {
            jobs,
            slave,
            marking: std::sync::Arc::default(),
        }
    }

    /// Runs `f` on the console once it has read every byte written to the
    /// pty before now, and before it reads any byte written after, and
    /// returns what `f` returns. A NUL written to the slave, which
    /// vtium-config never writes, marks the place in what the console
    /// reads where `f` runs.
    fn with<R: Send + 'static>(&self, f: impl FnOnce(&mut Console) -> R + Send + 'static) -> R {
        let (done, answer) = std::sync::mpsc::channel();
        {
            let _marking = self.marking.lock().expect("the marks");
            self.jobs
                .send(Box::new(move |c: &mut Console| {
                    let _ = done.send(f(c));
                }))
                .expect("the console runs");
            (&self.slave).write_all(&[0]).expect("a mark");
        }
        answer
            .recv_timeout(PATIENCE)
            .expect("the console answers within the wait")
    }

    /// What asks the console from another thread, the control socket's,
    /// whether it runs every change of a candidate already, and waits for
    /// its answer.
    fn runs_check(&self) -> RunsCheck {
        let jobs = std::sync::Mutex::new(self.jobs.clone());
        let slave = self.slave.try_clone().expect("the slave");
        let marking = self.marking.clone();
        Box::new(move |candidate: &Path, installed: &Path| {
            let staged_batch = std::fs::read(candidate.with_file_name("batch.conf")).ok();
            let running_batch = std::fs::read(installed.with_file_name("batch.conf")).ok();
            if staged_batch.is_some() && staged_batch != running_batch {
                return false;
            }
            let candidate = std::fs::read_to_string(candidate).unwrap_or_default();
            let installed = std::fs::read_to_string(installed).unwrap_or_default();
            let (done, answer) = std::sync::mpsc::channel();
            let job: Job = Box::new(move |c: &mut Console| {
                let _ = done.send(c.runs_already(&installed, &candidate));
            });
            {
                let _marking = marking.lock().expect("the marks");
                let sent = jobs.lock().expect("the queue").send(job).is_ok();
                if !sent || (&slave).write_all(&[0]).is_err() {
                    return false;
                }
            }
            answer.recv_timeout(PATIENCE).unwrap_or(false)
        })
    }

    /// What has the console reload a vtium.conf from another thread, the
    /// control socket's, without waiting for it: the console reads the
    /// file at the path given and reloads its text, after every byte
    /// written to the pty before then and before any byte written after,
    /// such as a program's request for a grid that the reload allows.
    fn reloader(&self) -> Reloader {
        let jobs = self.jobs.clone();
        let slave = self.slave.try_clone().expect("the slave");
        let marking = self.marking.clone();
        Box::new(move |conf: &Path| {
            let text = std::fs::read_to_string(conf).unwrap_or_default();
            let job: Job = Box::new(move |c: &mut Console| c.reload(&text));
            let _marking = marking.lock().expect("the marks");
            if jobs.send(job).is_ok() {
                let _ = (&slave).write_all(&[0]);
            }
        })
    }

    /// Waits until the console has read every byte written to the pty
    /// before now.
    fn drained(&self) {
        self.with(|_| ());
    }
}

/// vtium-config running on the pty, playing the macro lines the runner
/// hands it on standard input.
struct Tui {
    child: Child,
    /// The pipe vtium-config reads the macro's lines from.
    lines: File,
    /// Debug mode's folder, where the player writes each step's screen.
    debug: PathBuf,
    /// Where its standard error goes.
    err: PathBuf,
    /// The lines handed so far.
    line: usize,
    /// Its exit status once it left.
    status: Option<i32>,
}

impl Tui {
    /// Starts vtium-config on `pty` for its `run`th run on the machine.
    fn start(m: &Machine, pty: &Pty, run: usize) -> Tui {
        let debug = m.dir.join(format!("debug-{run}"));
        let err = m.dir.join(format!("tui-{run}.err"));
        // the macro's lines come through a named pipe, since the pty is
        // standard input for setsid, which makes it vtium-config's
        // controlling terminal, where it draws and reads the key that
        // would stop the macro; the runner holds the pipe open for
        // reading and writing, so it never blocks and never ends
        let fifo = m.dir.join(format!("macro-{run}"));
        let made = Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "mkfifo {}", fifo.display());
        let lines = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&fifo)
            .expect("the macro's pipe");
        let tty = || Stdio::from(pty.slave.as_fd().try_clone_to_owned().expect("dup"));
        let mut c = m.binary(&[
            "--no-banner",
            "tui",
            "--macro",
            "-",
            "--live",
            "--macro-debug",
        ]);
        c.arg(&debug);
        let program = c.get_program().to_owned();
        let args: Vec<OsString> = c.get_args().map(ToOwned::to_owned).collect();
        let mut s = Command::new("setsid");
        s.current_dir(&m.system);
        s.env_clear();
        for (k, v) in c.get_envs() {
            if let Some(v) = v {
                s.env(k, v);
            }
        }
        let child = s
            .arg("--ctty")
            .arg("sh")
            .arg("-c")
            .arg("fifo=$1; shift; exec \"$@\" < \"$fifo\"")
            .arg("sh")
            .arg(&fifo)
            .arg(program)
            .args(args)
            .stdin(tty())
            .stdout(tty())
            .stderr(File::create(&err).expect("the error file"))
            .spawn()
            .expect("vtium-config starts");
        Tui {
            child,
            lines,
            debug,
            err,
            line: 0,
            status: None,
        }
    }

    /// Whether vtium-config still runs.
    fn running(&mut self) -> bool {
        if self.status.is_none()
            && let Ok(Some(status)) = self.child.try_wait()
        {
            self.status = Some(status.code().unwrap_or(-1));
        }
        self.status.is_none()
    }

    /// What vtium-config wrote on standard error.
    fn said(&self) -> String {
        std::fs::read_to_string(&self.err).unwrap_or_default()
    }

    /// The latest step file the player wrote, `step-NNNN.txt`.
    fn latest(&self) -> Option<PathBuf> {
        let mut steps: Vec<PathBuf> = std::fs::read_dir(&self.debug)
            .ok()?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("step-") && n.ends_with(".txt"))
            })
            .collect();
        steps.sort();
        steps.pop()
    }

    /// The screen after the latest step, from the player's step file.
    fn screen(&self) -> Option<String> {
        std::fs::read_to_string(self.latest()?).ok()
    }

    /// The fields of the screen after the latest step, from the fields
    /// file the player writes beside the step file, `step-NNNN.fields`.
    fn fields(&self) -> Option<String> {
        std::fs::read_to_string(self.latest()?.with_extension("fields")).ok()
    }

    /// Hands vtium-config the macro line `line` and waits until it has
    /// played it: its step's file is written, or its failure, or it left.
    fn play(&mut self, line: &str) -> Result<(), String> {
        self.hand(line)?;
        self.wait(line)
    }

    /// Hands vtium-config the macro line `line`.
    fn hand(&mut self, line: &str) -> Result<(), String> {
        if !self.running() {
            return Err(format!(
                "vtium-config left with {:?} before the macro line {line:?}:\n{}",
                self.status,
                self.said()
            ));
        }
        self.line += 1;
        writeln!(self.lines, "{line}").map_err(|e| format!("vtium-config's input: {e}"))
    }

    /// Waits until vtium-config has played the macro line `line`, the last
    /// it was handed.
    fn wait(&mut self, line: &str) -> Result<(), String> {
        let step = self.debug.join(format!("step-{:04}.txt", self.line));
        let failure = self.debug.join("failure.txt");
        let start = now();
        loop {
            if step.is_file() {
                return Ok(());
            }
            if failure.is_file() {
                let report = std::fs::read_to_string(&failure).unwrap_or_default();
                return Err(format!("the macro line {line:?} failed:\n{report}"));
            }
            if !self.running() {
                // a key that quits writes its step's file as the TUI leaves
                if step.is_file() {
                    return Ok(());
                }
                return Err(format!(
                    "vtium-config left with {:?} during the macro line {line:?}:\n{}",
                    self.status,
                    self.said()
                ));
            }
            if start.elapsed() > PATIENCE {
                return Err(format!(
                    "vtium-config did not finish the macro line {line:?} within {PATIENCE:?}"
                ));
            }
            pause();
        }
    }

    /// Waits for vtium-config to leave, and returns its status, or `None`
    /// when it still runs after the wait.
    fn left(&mut self) -> Option<i32> {
        let start = now();
        while self.running() && start.elapsed() < LEAVING {
            pause();
        }
        self.status
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        if self.running() {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}

/// The VT the stand-in console runs on, as each case's head runs on VT 5
/// in tier 3's guest.
const VT: u16 = 5;

/// The id of the stand-in console's one console, which vtium gives the
/// session as `VTIUM_CONSOLE`.
const CONSOLE: u64 = 1;

/// How long the stand-in console's trial waits for a key once its
/// countdown shows, as vtium counts it.
const TRIAL_COUNT: Duration = Duration::from_secs(10);

/// How long the runner waits for the console to show a trial that a
/// Save or an Install started.
const TRIAL_WAIT: Duration = Duration::from_secs(30);

/// Where the stand-in console's trial stands, which its control socket's
/// thread and the runner share.
#[derive(Default)]
struct Trying {
    /// The trial's countdown shows: vtium-config sent `trial`, and the
    /// console answered its first `ok`.
    shown: bool,
    /// The key pressed on the console while the countdown shows, which
    /// the console has not answered yet.
    key: Option<String>,
    /// What the console did, a line each, as its log would say.
    log: Vec<String>,
    /// vtium-config said with `next-session` that the installed files wait
    /// for the console's next session, as a Save away from the console
    /// does, and no login has taken them yet.
    next_session: bool,
}

type Shared = std::sync::Arc<(std::sync::Mutex<Trying>, std::sync::Condvar)>;

/// The stand-in console's control socket, where vtium-config sends the
/// trial of a Save or an Install, as on the real console. vtium-config
/// finds the socket at `run/tty5/control` beside a configuration folder the
/// person named, as it finds `/run/vtium/tty5/control` for `/etc/vtium`.
/// The console follows the real console's rules for the trial:
///
/// - `trial` takes the candidate vtium-config staged in the VT's `trial/`,
///   or answers `error no-candidate` where it staged no vtium.conf. Where
///   the console runs every change of the candidate already, as after a
///   confirmed Use, it answers `runs` and tries nothing. Otherwise its
///   countdown shows, and the console answers `ok`.
/// - While the countdown shows, a key pressed on the console is the
///   person's answer: `k` answers `kept`, and `installed` ends the trial
///   with the candidate kept; any other key goes back and answers `error
///   reverted`. A connection that closes goes back. A trial with no key
///   for 10 s goes back and answers `error timed-out`.
/// - `preview HEAD CONSOLE`, the live trial of a route, names the session
///   that asked, which must be the console's own, or it answers `error
///   no-session`. It takes the candidate as `trial` does and shows the
///   same countdown, and answers once, at its end. `k` answers `ok`, and
///   the console goes on running the candidate, as the session that asked
///   keeps it. Any other key and the end of the count answer `error
///   reverted`.
/// - `reload` answers `ok`.
/// - The console reloads the candidate once its countdown shows, the
///   installed vtium.conf again once a trial goes back, and the installed
///   vtium.conf at `reload`, so a key that a reload applies at once takes
///   effect then (`Console::reload`). The console has no logout, and lays
///   no kept candidate over a reload, so no case reloads after a kept
///   preview.
///
/// The console serves one connection at a time, which is enough for
/// vtium-config, which sends the trial and then each reload in turn.
///
/// References:
/// - ADR-1401 D12, its note of 2026-12-03: the trial on the control
///   socket, which only a key at the machine keeps.
/// - The UI spec's rules on every screen, rule 5: vtium counts the
///   countdown, and answers `runs` where the session already runs every
///   change.
/// - ADR-1516 D9: the stand-in console refuses what the real console
///   refuses.
/// - The UI spec's rules on every screen, rule 4: a confirmed route lasts
///   as long as a confirmed look.
struct Control {
    trying: Shared,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Control {
    /// The control socket of the stand-in console on the VT whose run
    /// directory is `vt_dir`, whose console runs the head `head`, the
    /// installed vtium.conf being `installed`, which reloads the console
    /// through `reload`.
    fn open(
        vt_dir: &Path,
        head: &str,
        installed: &Path,
        reload: Reloader,
        runs: RunsCheck,
    ) -> Control {
        use rustix::net::{
            AddressFamily, SocketAddrUnix, SocketFlags, SocketType, bind, listen, socket_with,
            sockopt,
        };
        std::fs::create_dir_all(vt_dir).expect("the VT's run directory");
        // the socket is bound through the folder's descriptor, so its path
        // is short whatever folder the machine lies in
        let dir = File::open(vt_dir).expect("the VT's run directory");
        let at = format!(
            "/proc/self/fd/{}/{}",
            std::os::fd::AsRawFd::as_raw_fd(&dir),
            vtium_settings::control::FILE
        );
        let socket = socket_with(
            AddressFamily::UNIX,
            SocketType::SEQPACKET,
            SocketFlags::CLOEXEC,
            None,
        )
        .expect("a socket");
        bind(
            &socket,
            &SocketAddrUnix::new(at.as_str()).expect("the address"),
        )
        .expect("bind");
        listen(&socket, 4).expect("listen");
        // accept wakes every tick, so the thread ends when the case does
        sockopt::set_socket_timeout(&socket, sockopt::Timeout::Recv, Some(TICK))
            .expect("a timeout");
        let trying: Shared = std::sync::Arc::default();
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (shared, ended) = (trying.clone(), stop.clone());
        let staged = vt_dir.join("trial");
        let installed = installed.to_owned();
        let head = head.to_owned();
        let thread = std::thread::spawn(move || {
            let files = Confs {
                head: &head,
                staged: &staged,
                installed: &installed,
                reload: &reload,
                runs: &runs,
            };
            while !ended.load(std::sync::atomic::Ordering::Relaxed) {
                if let Ok(conn) = rustix::net::accept(&socket) {
                    serve(&conn, &files, &shared, &ended);
                }
            }
        });
        Control {
            trying,
            stop,
            thread: Some(thread),
        }
    }

    /// Whether the trial's countdown shows.
    fn shown(&self) -> bool {
        self.trying.0.lock().expect("the trial").shown
    }

    /// Presses `key` on the console's keyboard, which answers the trial
    /// whose countdown shows; with none, the key reaches no trial.
    fn press(&self, key: &str) -> Result<(), String> {
        let (lock, woken) = &*self.trying;
        let mut t = lock.lock().expect("the trial");
        if !t.shown {
            return Err(format!(
                "{key} pressed on the console answers no trial: the console shows none"
            ));
        }
        t.key = Some(key.to_owned());
        woken.notify_all();
        Ok(())
    }

    /// Whether the installed files wait for the console's next session,
    /// which this takes: a login takes them once.
    fn take_next_session(&self) -> bool {
        std::mem::take(&mut self.trying.0.lock().expect("the trial").next_session)
    }

    /// What the console did with its trials.
    fn log(&self) -> Vec<String> {
        self.trying.0.lock().expect("the trial").log.clone()
    }
}

impl Drop for Control {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// How often the control socket's thread looks again for a request, a
/// key or the case's end.
const TICK: Duration = Duration::from_millis(50);

/// The next request on `conn`, `None` once it closed, or once the case
/// ended, waiting a tick at a time.
fn heard(conn: &impl AsFd, stop: &std::sync::atomic::AtomicBool) -> Option<String> {
    let mut bytes = [0u8; 256];
    loop {
        match rustix::net::recv(conn, &mut bytes, rustix::net::RecvFlags::empty()) {
            Ok((n @ 1.., _)) => {
                let line = String::from_utf8_lossy(bytes.get(..n).unwrap_or_default());
                return Some(line.trim_end().to_owned());
            }
            Err(rustix::io::Errno::AGAIN | rustix::io::Errno::INTR)
                if !stop.load(std::sync::atomic::Ordering::Relaxed) => {}
            _ => return None,
        }
    }
}

/// What the control socket's thread reloads the console from: the VT's
/// `trial/` folder, where vtium-config stages a candidate, and the
/// installed vtium.conf.
struct Confs<'a> {
    head: &'a str,
    staged: &'a Path,
    installed: &'a Path,
    reload: &'a Reloader,
    runs: &'a RunsCheck,
}

/// Serves one connection to the stand-in console's control socket.
fn serve(
    conn: &rustix::fd::OwnedFd,
    files: &Confs<'_>,
    shared: &Shared,
    stop: &std::sync::atomic::AtomicBool,
) {
    let staged = files.staged;
    use rustix::net::sockopt;
    let _ = sockopt::set_socket_timeout(conn, sockopt::Timeout::Recv, Some(TICK));
    let say = |answer: &str| {
        let _ = rustix::net::send(conn, answer.as_bytes(), rustix::net::SendFlags::NOSIGNAL);
    };
    let (lock, woken) = &**shared;
    let log = |line: String| lock.lock().expect("the trial").log.push(line);
    let Some(request) = heard(conn, stop) else {
        return;
    };
    // a preview names the session that asked
    let ours = format!("preview {} {CONSOLE}", files.head);
    let request = match request.as_str() {
        r if r == ours => "preview".to_owned(),
        r if r.starts_with("preview") => {
            log(format!("{r}: no session of the console asked"));
            say("error no-session");
            return;
        }
        _ => request,
    };
    match request.as_str() {
        "reload" => {
            (files.reload)(files.installed);
            say("ok");
        }
        "next-session" => {
            {
                let mut t = lock.lock().expect("the trial");
                t.next_session = true;
                t.log
                    .push("next-session: the installed files wait for the next login".to_owned());
            }
            say("ok");
        }
        kind @ ("trial" | "preview") => {
            let preview = kind == "preview";
            if !staged.join(CONF_STAGED).is_file() {
                log(format!("{kind}: no candidate staged"));
                say("error no-candidate");
                return;
            }
            if !preview && (files.runs)(&staged.join(CONF_STAGED), files.installed) {
                log(format!(
                    "{kind}: the console runs the candidate already, so nothing is tried"
                ));
                say("runs");
                return;
            }
            {
                let mut t = lock.lock().expect("the trial");
                t.shown = true;
                t.key = None;
                t.log.push(format!(
                    "{kind}: the countdown of the new configuration shows"
                ));
            }
            // the candidate runs while its countdown shows, and a preview
            // answers once, at its end
            (files.reload)(&staged.join(CONF_STAGED));
            if !preview {
                say("ok");
            }
            let start = now();
            let (kept, ended) = loop {
                let key = {
                    let t = lock.lock().expect("the trial");
                    let (mut t, _) = woken.wait_timeout(t, TICK).expect("the trial");
                    t.key.take()
                };
                if let Some(key) = key {
                    if preview && (key == "k" || key == "K") {
                        // the session that asked keeps the candidate
                        say("ok");
                        break (
                            true,
                            format!("{key} kept the preview for the session that asked"),
                        );
                    }
                    if key == "k" || key == "K" {
                        say("kept");
                        let after = heard(conn, stop);
                        break (
                            true,
                            format!("{key} kept the trial, and then came {after:?}"),
                        );
                    }
                    say("error reverted");
                    break (false, format!("{key} went back"));
                }
                if start.elapsed() > TRIAL_COUNT {
                    say(if preview {
                        "error reverted"
                    } else {
                        "error timed-out"
                    });
                    break (false, "no key came, and the trial went back".to_owned());
                }
                match rustix::net::recv(
                    conn,
                    &mut [0u8; 256],
                    rustix::net::RecvFlags::DONTWAIT | rustix::net::RecvFlags::PEEK,
                ) {
                    Ok((0, _)) => {
                        break (
                            false,
                            "the connection closed, and the trial went back".to_owned(),
                        );
                    }
                    Ok(_) => {
                        let other = heard(conn, stop);
                        say("error unknown-request");
                        break (
                            false,
                            format!("{other:?} came during the trial, which went back"),
                        );
                    }
                    Err(_) if stop.load(std::sync::atomic::Ordering::Relaxed) => {
                        break (false, "the case ended during the trial".to_owned());
                    }
                    Err(_) => {}
                }
            };
            // a trial that goes back runs the installed file again
            if !kept {
                (files.reload)(files.installed);
            }
            let mut t = lock.lock().expect("the trial");
            t.shown = false;
            t.key = None;
            t.log.push(format!("{kind}: {ended}"));
        }
        other => {
            log(format!(
                "{other:?}: a request the stand-in console does not know"
            ));
            say("error unknown-request");
        }
    }
}

/// The words of `command` as the person's shell splits them: at blanks,
/// apart from those inside double or single quotes, which go. So a case's
/// command names a part such as `"Left keyboard"` as the person types it,
/// and tier 3's runner, which hands the command to bash, reads it the same.
fn shell_words(command: &str) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut quote = None;
    for c in command.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => word.get_or_insert_with(String::new).push(c),
            (None, '"' | '\'') => {
                quote = Some(c);
                word.get_or_insert_with(String::new);
            }
            (None, c) if c.is_whitespace() => words.extend(word.take()),
            (None, c) => word.get_or_insert_with(String::new).push(c),
        }
    }
    if quote.is_some() {
        return Err(format!("`{command}` leaves a quote open"));
    }
    words.extend(word);
    Ok(words)
}

/// The candidate's vtium.conf in the VT's `trial/` folder.
const CONF_STAGED: &str = "vtium.conf";

/// A macro line or a command that a step left playing, since a key on
/// the console ends it: the trial of a Save or an Install.
enum Pending {
    Line(String),
    Command(String, Child),
}

/// A case being played: its machine, the console's pty, vtium-config
/// while it runs, and what the commands printed.
struct Run<'a> {
    plan: &'a Plan,
    m: Machine,
    pty: Pty,
    tui: Option<Tui>,
    runs: usize,
    /// The last screen vtium-config drew, kept once it left.
    screen: Option<String>,
    /// The fields of that screen, as the player wrote them beside it.
    fields: Option<String>,
    /// The last command the case ran, and its exit status.
    command: Option<(String, i32)>,
    /// Its exit status once it left.
    exited: Option<i32>,
    said: String,
    devices: Vec<Device>,
    start: (Files, String),
    control: Control,
    /// What a step left playing, which a key on the console ends.
    pending: Option<Pending>,
    /// The step whose checks the run judges, 0 for the start.
    step: usize,
    /// Where the screen's baselines are, and whether the run writes them.
    baselines: &'a Baselines,
}

/// The store of the screen baselines a run judges against, and whether
/// the run writes each one that is missing or moved, as it does when the
/// bless variable is set.
struct Baselines {
    store: Store,
    bless: bool,
}

impl Baselines {
    /// The store of the cases' folder, written when the bless variable is
    /// set.
    fn of_the_cases() -> Baselines {
        Baselines {
            store: Store::of(&cases_dir()),
            bless: std::env::var_os(baselines::BLESS).is_some(),
        }
    }
}

impl Run<'_> {
    /// Plays one action of a step.
    fn act(&mut self, action: &Action) -> Result<(), String> {
        match action {
            Action::Offered { key, label } => {
                let tui = self.running()?;
                let screen = tui.screen().ok_or("vtium-config has drawn no screen yet")?;
                let offered = format!("[{key}] {label}");
                let words = screen.split_whitespace().collect::<Vec<_>>().join(" ");
                if !words.contains(&offered) {
                    self.screen = Some(screen.clone());
                    return Err(format!(
                        "the screen does not offer the key {key} with the label {label:?}, as {offered:?}, so the key is not pressed:\n{screen}"
                    ));
                }
            }
            Action::Macro(line) => {
                let tui = self.running()?;
                let played = tui.play(line);
                if let Some(screen) = tui.screen() {
                    self.fields = tui.fields();
                    self.screen = Some(screen);
                }
                played?;
            }
            Action::Command(command) => {
                // the step before may have quit vtium-config, which then
                // takes a moment to leave
                self.leave();
                if self.exited.is_none() && self.runs > 0 {
                    return Err(format!(
                        "the command `{command}` comes while vtium-config still runs; a case quits it first"
                    ));
                }
                let words = shell_words(command)?;
                let Some(("vtium-config", words)) =
                    words.split_first().map(|(w, rest)| (w.as_str(), rest))
                else {
                    return Err(format!("`{command}` is not a command of vtium-config"));
                };
                let words: Vec<&str> = words.iter().map(String::as_str).collect();
                let out = self
                    .at_shell(&words)
                    .output()
                    .map_err(|e| format!("`{command}`: {e}"))?;
                self.said.push_str(&String::from_utf8_lossy(&out.stdout));
                self.said.push_str(&String::from_utf8_lossy(&out.stderr));
                self.command = Some((command.clone(), out.status.code().unwrap_or(-1)));
            }
            Action::Restart => self.pty.with(Console::restart),
            Action::Login => {
                let waits = self.control.take_next_session();
                self.pty.with(move |c| c.login(waits));
            }
            Action::Grid { cols, rows } => self.grid(*cols, *rows)?,
            Action::Edit { path, text } => self.edit(path, text),
            Action::Editor { text } => {
                std::fs::write(self.m.editor_text(), text)
                    .map_err(|e| format!("the editor's text: {e}"))?;
            }
            Action::Trial => self.trial()?,
            // a key on the console answers the trial that it shows: the
            // trial of a look in the terminal, or else the trial of the new
            // configuration on the control socket
            Action::Console(key) => {
                if self.pty.with(Console::trial_runs) {
                    let key = key.clone();
                    self.pty.with(move |c| c.press(&key));
                } else {
                    self.control.press(key)?;
                }
            }
        }
        self.pty.drained();
        Ok(())
    }

    /// vtium-config with `words`, as the person's shell runs it on the
    /// console: the console's pty is its controlling terminal, the
    /// `/dev/tty` that Use writes its request to and reads vtium's answers
    /// from, as `u` does in the TUI. Standard input reads nothing, so a
    /// command that asks a question at a terminal asks none, as before.
    fn at_shell(&self, words: &[&str]) -> Command {
        let c = self.m.binary(words);
        let mut s = Command::new("setsid");
        s.current_dir(&self.m.system);
        s.env_clear();
        for (k, v) in c.get_envs() {
            if let Some(v) = v {
                s.env(k, v);
            }
        }
        // setsid takes the controlling terminal from standard input, the
        // pty, and the shell then reads standard input from nothing
        s.arg("--ctty")
            .arg("sh")
            .arg("-c")
            .arg("exec \"$@\" < /dev/null")
            .arg("sh")
            .arg(c.get_program())
            .args(c.get_args())
            .stdin(Stdio::from(
                self.pty.slave.as_fd().try_clone_to_owned().expect("dup"),
            ));
        s
    }

    /// A program on the console asks for a grid of `cols` by `rows`: it
    /// writes XTWINOPS 8, `CSI 8 ; ROWS ; COLS t`, on the console's pty,
    /// as any program of the session writes to its terminal, and the
    /// console grants it or refuses it by its own rules.
    fn grid(&mut self, cols: u16, rows: u16) -> Result<(), String> {
        (&self.pty.slave)
            .write_all(format!("\x1b[8;{rows};{cols}t").as_bytes())
            .map_err(|e| format!("the program's request for a grid: {e}"))
    }

    /// Another editor saves the installed vtium.conf at `path` with
    /// `text`, as the person who owns the machine's files, while
    /// vtium-config goes on with what it shows.
    fn edit(&mut self, path: &str, text: &str) {
        self.m.write(path, text);
    }

    /// vtium-config, started for a live run where it does not run.
    fn running(&mut self) -> Result<&mut Tui, String> {
        if self.tui.as_mut().is_none_or(|t| !t.running()) {
            self.leave();
            self.runs += 1;
            let mut tui = Tui::start(&self.m, &self.pty, self.runs);
            tui.play("Set Live")?;
            self.tui = Some(tui);
            self.exited = None;
        }
        self.tui
            .as_mut()
            .ok_or_else(|| "vtium-config runs".to_owned())
    }

    /// Starts the macro line or the command `action` and leaves it
    /// playing, since a key on the console ends what it started: the
    /// trial of a Save or an Install.
    fn start(&mut self, action: &Action) -> Result<(), String> {
        match action {
            Action::Macro(line) => {
                self.running()?.hand(line)?;
                self.pending = Some(Pending::Line(line.clone()));
            }
            Action::Command(command) => {
                self.leave();
                let words = shell_words(command)?;
                let words: Vec<&str> = words.iter().skip(1).map(String::as_str).collect();
                let child = self
                    .at_shell(&words)
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .map_err(|e| format!("`{command}`: {e}"))?;
                self.pending = Some(Pending::Command(command.clone(), child));
            }
            other => self.act(other)?,
        }
        Ok(())
    }

    /// Waits for what the step before left playing to end, once the key
    /// on the console has answered its trial.
    fn finish(&mut self) -> Result<(), String> {
        match self.pending.take() {
            Some(Pending::Line(line)) => {
                let tui = self.tui.as_mut().ok_or("vtium-config runs")?;
                let played = tui.wait(&line);
                if let Some(screen) = tui.screen() {
                    self.fields = tui.fields();
                    self.screen = Some(screen);
                }
                played?;
            }
            Some(Pending::Command(command, child)) => {
                let out = child
                    .wait_with_output()
                    .map_err(|e| format!("`{command}`: {e}"))?;
                self.said.push_str(&String::from_utf8_lossy(&out.stdout));
                self.said.push_str(&String::from_utf8_lossy(&out.stderr));
                self.command = Some((command, out.status.code().unwrap_or(-1)));
            }
            None => {}
        }
        self.pty.drained();
        Ok(())
    }

    /// Waits until the console shows a trial: the trial of a look that
    /// Use asked for in the terminal, or the trial of the new
    /// configuration, whose screen in vtium-config, while it runs, says
    /// that the console runs it, as a person sees both before pressing k.
    fn trial(&mut self) -> Result<(), String> {
        const SAYS: &str = "runs the new configuration";
        let start = now();
        loop {
            if self.pty.with(Console::trial_runs) {
                return Ok(());
            }
            let screen = self.pty.with(|c| c.text());
            let flat = screen.split_whitespace().collect::<Vec<_>>().join(" ");
            let drawn = !matches!(self.pending, Some(Pending::Line(_))) || flat.contains(SAYS);
            if self.control.shown() && drawn {
                return Ok(());
            }
            if start.elapsed() > TRIAL_WAIT {
                return Err(format!(
                    "the console shows no trial of the new configuration within {TRIAL_WAIT:?}{}:\n{screen}",
                    if self.control.shown() {
                        format!(", and the screen does not say {SAYS:?}")
                    } else {
                        String::new()
                    }
                ));
            }
            pause();
        }
    }

    /// The console's log and its trials, for a failure's report.
    fn log(&self) -> String {
        let mut log = self.pty.with(|c| c.log.clone());
        log.extend(self.control.log());
        log.join("\n  ")
    }

    /// vtium-config has left, or is left behind: its status and its last
    /// screen stay.
    fn leave(&mut self) {
        if let Some(mut tui) = self.tui.take() {
            self.exited = tui.left();
            if let Some(screen) = tui.screen() {
                self.fields = tui.fields();
                self.screen = Some(screen);
            }
        }
    }

    /// Whether `check` holds now, or what was found instead.
    fn check(&mut self, check: &Check) -> Result<(), String> {
        let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
        match check {
            Check::Screen { shows, text } => {
                let screen = self
                    .screen
                    .clone()
                    .ok_or("vtium-config has drawn no screen yet")?;
                if flat(&screen).contains(text.as_str()) != *shows {
                    let verb = if *shows { "does not show" } else { "shows" };
                    return Err(format!("the screen {verb} {text:?}:\n{screen}"));
                }
            }
            Check::Said { shows, text } => {
                if flat(&self.said).contains(text.as_str()) != *shows {
                    let verb = if *shows { "never said" } else { "said" };
                    return Err(format!("the commands {verb} {text:?}:\n{}", self.said));
                }
            }
            Check::File(file) => {
                vtium_use_cases::judge(file, &self.m.files(), &self.devices)?;
            }
            Check::Console { fact, value } => {
                let fact = *fact;
                let got = self.pty.with(move |c| c.fact(fact));
                if !fact.holds(&got, value) {
                    return Err(format!("the console's {fact:?} is {got}, not {value}"));
                }
            }
            Check::Received { has, text } => {
                let got = self
                    .pty
                    .with(|c| String::from_utf8_lossy(&c.received).into_owned());
                if got.contains(text.as_str()) != *has {
                    let verb = if *has { "never received" } else { "received" };
                    let osc: Vec<&str> = got.split('\x1b').filter(|s| s.starts_with(']')).collect();
                    // where it came, with what came around it
                    let around = got.find(text.as_str()).map_or_else(String::new, |at| {
                        let mut from = at.saturating_sub(24);
                        while !got.is_char_boundary(from) {
                            from -= 1;
                        }
                        let mut to = at.saturating_add(text.len() + 24).min(got.len());
                        while !got.is_char_boundary(to) {
                            to += 1;
                        }
                        format!(" in {:?}", &got[from..to])
                    });
                    return Err(format!(
                        "the console {verb} {:?}{around}; the OSC strings it received: {osc:?}",
                        text.replace('\x1b', "\\e")
                    ));
                }
            }
            Check::Exited(status) => {
                let got = match status {
                    // what still runs is read at once; where vtium-config
                    // never opened, or left with no status, it does not
                    // run, which a check that it runs cannot take for one
                    None => {
                        if self.tui.as_mut().is_some_and(Tui::running) {
                            None
                        } else if self.exited.is_none() {
                            return Err(
                                "vtium-config does not run: no step of the case opened it, or it left with no status".to_owned(),
                            );
                        } else {
                            self.exited
                        }
                    }
                    Some(_) => {
                        self.leave();
                        self.exited
                    }
                };
                let want = status.map(i32::from);
                if got != want {
                    let say = |s: Option<i32>| s.map_or_else(|| "no".to_owned(), |s| s.to_string());
                    return Err(format!(
                        "vtium-config exited {}, not {}",
                        say(got),
                        say(want)
                    ));
                }
            }
            Check::Field { .. } | Check::Waiting(_) => {
                let screen = self
                    .screen
                    .as_deref()
                    .ok_or("vtium-config has drawn no screen yet")?;
                vtium_use_cases::judge_screen(check, screen, self.fields.as_deref())?;
            }
            Check::Baseline => {
                let screen = self
                    .screen
                    .as_deref()
                    .ok_or("vtium-config has drawn no screen yet")?;
                let temporary = self.m.dir.to_str().ok_or("a path in UTF-8")?;
                let name = baselines::name(&self.plan.case, self.step);
                let masked = baselines::mask(screen, temporary);
                match self
                    .baselines
                    .store
                    .judge(&name, &masked, self.baselines.bless)?
                {
                    Judged::Matches => {}
                    Judged::Written => eprintln!(
                        "wrote the baseline {name}, unapproved, at {}",
                        self.baselines.store.path(&name).display()
                    ),
                    Judged::Moved(rows) => eprintln!(
                        "the screen moved from its baseline {name}, which is unapproved, so it fails nothing:\n{rows}"
                    ),
                }
            }
            Check::CommandExited(status) => {
                let (command, got) = self.command.as_ref().ok_or("the case has run no command")?;
                if *got != i32::from(*status) {
                    return Err(format!(
                        "the command `{command}` exited {got}, not {status}"
                    ));
                }
            }
            Check::Unchanged => {
                vtium_use_cases::unchanged(&self.start.0, &self.m.files())?;
                let now = self.pty.with(|c| c.facts());
                if now != self.start.1 {
                    return Err(format!(
                        "a lookup changed the console: it was {}, it is {now}",
                        self.start.1
                    ));
                }
            }
        }
        Ok(())
    }

    /// The failure of `check` at the step `step`, with its evidence.
    fn failed(&self, check: &PlanCheck, step: &str, why: &str) -> String {
        let log = self.log();
        format!(
            "{}:{}, at {} ({step}), check {}: {why}\nthe console's log:\n  {log}\nwhat the commands printed:\n{}\n{}",
            self.plan.case,
            check.line,
            check.at,
            check.text,
            self.said,
            self.evidence()
        )
    }

    /// What vtium-config and the machine hold now, for a failure's report:
    /// the player's files of the latest run, as they read now, with the
    /// size each had, what vtium-config wrote on standard error, the
    /// console's screen, the draft and the configuration folder's files.
    fn evidence(&self) -> String {
        let mut out = Vec::new();
        let debug = self.m.dir.join(format!("debug-{}", self.runs));
        let mut names: Vec<PathBuf> = std::fs::read_dir(&debug)
            .map(|d| d.filter_map(Result::ok).map(|e| e.path()).collect())
            .unwrap_or_default();
        names.sort();
        let sizes: Vec<String> = names
            .iter()
            .map(|p| {
                let size = p.metadata().map_or(0, |m| m.len());
                format!("{} {size}", p.file_name().unwrap_or_default().display())
            })
            .collect();
        out.push(format!(
            "the player's files now, with their sizes: {}",
            sizes.join(", ")
        ));
        if let Some(last) = names.iter().rfind(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("step-") && n.ends_with(".txt"))
        }) {
            out.push(format!(
                "{} as it reads now:\n{}",
                last.display(),
                std::fs::read_to_string(last).unwrap_or_default()
            ));
        }
        if let Ok(text) = std::fs::read_to_string(debug.join("live.log")) {
            out.push(format!("live.log:\n{text}"));
        }
        let err = self.m.dir.join(format!("tui-{}.err", self.runs));
        out.push(format!(
            "vtium-config's standard error:\n{}",
            std::fs::read_to_string(err).unwrap_or_default()
        ));
        out.push(format!(
            "the console's screen:\n{}",
            self.pty.with(|c| c.text())
        ));
        let files = self.m.files();
        out.push(format!(
            "the draft:\n{}",
            files.draft.as_deref().unwrap_or("(none)")
        ));
        for (name, text) in &files.etc {
            out.push(format!("etc/{name}:\n{text}"));
        }
        out.join("\n")
    }
}

/// Plays `case`, judging its screens against `baselines`, and gives its
/// first failure with its evidence.
fn play(case: &Case, baselines: &Baselines) -> Result<(), String> {
    let mut m = Machine::new(&case.name, &case.head);
    m.away = case.away;
    let plan = Plan::of(case, &m.root())?;
    for (path, text) in &plan.files {
        m.write(path, text);
    }
    devices(&m, &plan.devices);
    let found = present(&m, &plan.devices)?;
    // the person's draft, made from the installed vtium.conf and current
    let made = m
        .binary(&["draft", "new", DRAFT])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("draft new: {e}"))?;
    if !made.status.success() {
        return Err(format!(
            "{}: vtium-config cannot make the draft {DRAFT}:\n{}{}",
            case.name,
            String::from_utf8_lossy(&made.stdout),
            String::from_utf8_lossy(&made.stderr)
        ));
    }
    if let vtium_use_cases::Draft::Text(text) = &plan.draft {
        m.store()
            .write_draft(DRAFT, text)
            .map_err(|e| format!("the draft's text: {}", e.text()))?;
    }
    let pty = Pty::open(&m.etc, &plan.head, plan.terminal);
    let control = Control::open(
        &m.vt_dir(),
        &plan.head,
        &m.etc.join("vtium.conf"),
        pty.reloader(),
        pty.runs_check(),
    );
    let start = (m.files(), pty.with(|c| c.facts()));
    let mut run = Run {
        plan: &plan,
        m,
        pty,
        tui: None,
        runs: 0,
        screen: None,
        fields: None,
        command: None,
        exited: None,
        said: String::new(),
        devices: found,
        start,
        control,
        pending: None,
        step: 0,
        baselines,
    };
    for check in &plan.start {
        run.check(&check.check)
            .map_err(|why| run.failed(check, "the start", &why))?;
    }
    if plan.starts == Start::Tui {
        run.running()
            .map_err(|why| format!("{}: vtium-config does not open: {why}", plan.case))?;
    }
    for (n, step) in plan.steps.iter().enumerate() {
        run.step = step.number;
        let named = format!("step {} {:?}", step.number, step.sentence);
        let fail = |run: &Run, why: String| {
            format!(
                "{}:{}, {named}: {why}\nthe last screen:\n{}\nthe console's log:\n  {}",
                plan.case,
                step.line,
                run.screen.as_deref().unwrap_or_default(),
                run.log()
            )
        };
        // a step that a key on the console follows leaves its last action
        // playing, since that key ends the trial it starts
        let left = plan
            .steps
            .get(n + 1)
            .is_some_and(|next| next.actions.first().is_some_and(Action::on_console));
        for (i, action) in step.actions.iter().enumerate() {
            let played = if left && i + 1 == step.actions.len() {
                run.start(action)
            } else {
                run.act(action)
            };
            played.map_err(|why| fail(&run, why))?;
        }
        if step.actions.first().is_some_and(Action::on_console) {
            run.finish().map_err(|why| fail(&run, why))?;
        }
        for check in &step.checks {
            run.check(&check.check)
                .map_err(|why| run.failed(check, &named, &why))?;
        }
    }
    Ok(())
}

/// Plays `case` against `baselines`, then removes its machine unless
/// `keep`.
fn play_and_clear(case: &Case, keep: bool, baselines: &Baselines) -> Result<(), String> {
    let played = play(case, baselines);
    if !keep {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("use-cases")
            .join(case.name.replace('/', "--"));
        let _ = std::fs::remove_dir_all(dir);
    }
    played
}

/// Every use case: a case with no `waits-for` line passes all its checks,
/// and a case with one fails at least one, until the defect it names is
/// fixed. The test prints each case's outcome, grouped by its folder.
#[test]
fn every_use_case_does_what_the_person_asked() {
    let only = std::env::var("VTIUM_USE_CASE")
        .ok()
        .filter(|s| !s.is_empty());
    let cases: Vec<Case> = vtium_use_cases::read_all(&cases_dir(), &repo())
        .unwrap_or_else(|e| panic!("{e}"))
        .into_iter()
        .filter(|c| only.as_ref().is_none_or(|o| c.name.starts_with(o.as_str())))
        .collect();
    assert!(!cases.is_empty(), "no case is named {only:?}");
    let baselines = Baselines::of_the_cases();
    let played = crate::par::map(&cases, |case| {
        play_and_clear(case, only.is_some(), &baselines)
    });
    let mut wrong = Vec::new();
    let mut table = Vec::new();
    let mut folder = "";
    for (case, outcome) in cases.iter().zip(&played) {
        let (group, file) = case.name.split_once('/').unwrap_or(("", &case.name));
        if group != folder {
            folder = group;
            table.push(format!("{folder}/"));
        }
        let said = match (&case.waits_for, outcome) {
            (None, Ok(())) => "passes".to_owned(),
            (Some(w), Err(_)) => format!("fails as expected, waiting for {w}"),
            (None, Err(why)) => {
                wrong.push(format!("{} ({}) fails:\n{why}", case.name, case.title));
                "FAILS".to_owned()
            }
            (Some(w), Ok(())) => {
                wrong.push(format!(
                    "{} passes now, so the defect it waits for is fixed: take out its line waits-for {w}",
                    case.name
                ));
                "PASSES, but waits for a fix".to_owned()
            }
        };
        table.push(format!("  {file}: {said}"));
    }
    println!("{}", table.join("\n"));
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// A machine for the stand-in console's own tests, laid out as the use
/// cases' machine is: `etc/vtium/vtium.conf` with `conf` as its text, and
/// the font sets mono, of an 8×16 font that batch.conf lists as active,
/// and wide, of a 10×20 font it does not, both under the system font
/// folder `usr/local/share/fonts` ([`console_fonts`]). Returns the
/// configuration folder.
fn console_machine(name: &str, conf: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("use-case-console")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let etc = dir.join("machine/etc/vtium");
    std::fs::create_dir_all(etc.join("fonts")).expect("etc");
    let rest = console_fonts(&etc);
    let text = "kind how-do-i\ntitle How do I draw?\nGiven\nfont fonts/mono.bdf 8x16\nfont fonts/wide.bdf 10x20\nWhen\n1. Press q.\n";
    let case = Case::parse("console/fonts", text).expect("the fonts' case");
    let root = Root {
        etc: etc.to_str().expect("a path").to_owned(),
        rest: rest.to_str().expect("a path").to_owned(),
    };
    let plan = Plan::of(&case, &root).expect("the fonts' plan");
    for (path, bdf) in &plan.files {
        std::fs::create_dir_all(Path::new(path).parent().expect("a folder")).expect("fonts");
        std::fs::write(path, bdf).expect("a font");
    }
    for set in ["mono", "wide"] {
        std::fs::write(
            etc.join(format!("fonts/{set}.vtfrit")),
            format!("source=bdf:{}/fonts/{set}.bdf\n", rest.display()),
        )
        .expect("a font set");
    }
    std::fs::write(
        etc.join("batch.conf"),
        format!("{}/fonts/mono.bdf\n", rest.display()),
    )
    .expect("batch.conf");
    std::fs::write(etc.join("vtium.conf"), conf).expect("vtium.conf");
    etc
}

/// The folder of the fonts of the machine whose configuration folder is
/// `etc` ([`console_machine`]), as the use cases' `ROOT`.
fn console_fonts(etc: &Path) -> PathBuf {
    etc.parent()
        .and_then(Path::parent)
        .expect("the machine")
        .join("usr/local/share/fonts/vtium-use-cases")
}

/// What the console answers and does for the bytes `bytes`.
fn feed(console: &mut Console, bytes: &str) -> String {
    let (replies, _) = console.read(bytes.as_bytes());
    String::from_utf8_lossy(&replies).into_owned()
}

fn fact(console: &mut Console, fact: vtium_use_cases::Fact) -> String {
    console.fact(fact)
}

const SET: &str = "version = 1\n[display-group console]\nvt = 5\n";

#[test]
fn the_stand_in_console_takes_font_switches_only_while_allow_font_ops_is_on() {
    use vtium_use_cases::Fact;
    let etc = console_machine(
        "ops-off",
        "version = 1\nno-allow-font-ops\n[display-group console]\n",
    );
    let mut c = Console::start(&etc, "console", (100, 30));
    assert_eq!(
        feed(&mut c, "\x1b]50;?\x1b\\"),
        "",
        "the query goes unanswered"
    );
    feed(&mut c, "\x1b]50;mono\x1b\\");
    assert_eq!(fact(&mut c, Fact::Draws), "vtium-builtin");
    assert_eq!(fact(&mut c, Fact::Font), "vtium-builtin");
    let etc = console_machine("ops-on", SET);
    let mut c = Console::start(&etc, "console", (100, 30));
    assert!(feed(&mut c, "\x1b]50;?\x1b\\").contains("vtium-builtin"));
    feed(&mut c, "\x1b]50;mono\x1b\\");
    assert_eq!(fact(&mut c, Fact::Draws), "mono");
    assert!(feed(&mut c, "\x1b]50;?\x1b\\").contains("mono"));
}

#[test]
fn the_stand_in_console_draws_the_built_in_font_for_a_set_whose_font_is_not_active() {
    use vtium_use_cases::Fact;
    let etc = console_machine("inactive", SET);
    let mut c = Console::start(&etc, "console", (100, 30));
    feed(&mut c, "\x1b]50;wide\x1b\\");
    assert_eq!(fact(&mut c, Fact::Font), "wide");
    assert_eq!(fact(&mut c, Fact::Draws), "vtium-builtin");
    assert_eq!(fact(&mut c, Fact::FellBack), "yes");
    assert_eq!(fact(&mut c, Fact::Cell), "8x16");
    feed(&mut c, "\x1b]50;gone\x1b\\");
    assert_eq!(fact(&mut c, Fact::FellBack), "yes", "a set with no file");
    feed(&mut c, "\x1b]50;mono\x1b\\");
    assert_eq!(fact(&mut c, Fact::FellBack), "no");
}

/// OSC 50's request for the trial of the look whose vtium.conf section
/// is `section`.
fn look_request(section: &str) -> String {
    let encoded = vtium_config_core::preview::kitty::base64(section.as_bytes());
    format!("\x1b]50;trial:look:{encoded}\x1b\\")
}

#[test]
fn the_stand_in_console_draws_a_bitmap_font_at_the_whole_multiple_its_size_reaches() {
    use vtium_use_cases::Fact;
    let etc = console_machine(
        "sizes",
        "version = 1\nfont-name = mono\n[display-group console]\n",
    );
    let mut c = Console::start(&etc, "console", (100, 30));
    assert_eq!(fact(&mut c, Fact::Cell), "8x16");
    assert_eq!(fact(&mut c, Fact::Grid), "100x30");
    // 24 pt is 32 pixels, twice the font's 16
    feed(
        &mut c,
        &look_request("version = 1\n[look big]\nfont-name = mono\nfont-size = 24\n"),
    );
    assert_eq!(fact(&mut c, Fact::Cell), "16x32");
    assert_eq!(fact(&mut c, Fact::Grid), "50x15");
    assert!(feed(&mut c, "\x1b]50;trial:?\x1b\\").contains("trial:running:big"));
    // a key other than k puts the console back
    c.press("Esc");
    assert_eq!(fact(&mut c, Fact::Cell), "8x16");
    assert_eq!(fact(&mut c, Fact::Grid), "100x30");
    assert!(feed(&mut c, "\x1b]50;trial:?\x1b\\").contains("trial:reverted:big"));
    // 20 pt is 27 pixels, which holds the font once; k keeps it
    feed(
        &mut c,
        &look_request("version = 1\n[look mid]\nfont-name = mono\nfont-size = 20\n"),
    );
    c.press("k");
    assert!(!c.trial_runs());
    assert_eq!(fact(&mut c, Fact::Cell), "8x16");
    assert!(feed(&mut c, "\x1b]50;trial:?\x1b\\").contains("trial:kept:mid"));
}

/// The stand-in console takes the trial of a look with font operations
/// off, as vtium does, and refuses one whose font set it cannot draw from
/// the installed files, here a font that batch.conf turns off, one while
/// another trial runs, and a text that holds no look.
#[test]
fn the_stand_in_console_takes_a_look_s_trial_with_font_ops_off_and_refuses_what_vtium_refuses() {
    use vtium_use_cases::Fact;
    let etc = console_machine(
        "look-trial",
        "version = 1\nno-allow-font-ops\n[display-group console]\n",
    );
    let batch = etc.join("batch.conf");
    let wide = console_fonts(&etc).join("fonts/wide.bdf");
    let text = std::fs::read_to_string(&batch).expect("batch.conf");
    std::fs::write(&batch, format!("{text}-{}\n", wide.display())).expect("batch.conf");
    let mut c = Console::start(&etc, "console", (100, 30));
    assert_eq!(
        feed(&mut c, "\x1b]50;trial:?\x1b\\"),
        "",
        "silent before a trial"
    );
    feed(
        &mut c,
        &look_request("version = 1\n[look roomy]\nfont-name = wide\n"),
    );
    assert!(feed(&mut c, "\x1b]50;trial:?\x1b\\").contains("trial:inactive:roomy"));
    assert_eq!(fact(&mut c, Fact::Draws), "vtium-builtin");
    feed(
        &mut c,
        &look_request("version = 1\n[look plain]\nfont-name = mono\npalette = vga\n"),
    );
    assert!(c.trial_runs());
    assert_eq!(fact(&mut c, Fact::Draws), "mono");
    assert_eq!(fact(&mut c, Fact::Palette), "vga");
    feed(
        &mut c,
        &look_request("version = 1\n[look other]\nfont-name = mono\n"),
    );
    assert!(feed(&mut c, "\x1b]50;trial:?\x1b\\").contains("trial:busy:other"));
    c.press("k");
    feed(&mut c, &look_request("version = 1\n"));
    assert!(feed(&mut c, "\x1b]50;trial:?\x1b\\").contains("trial:invalid:"));
    assert_eq!(fact(&mut c, Fact::Draws), "mono", "the kept look stays");
}

/// The stand-in console's trial of a look draws a font that batch.conf
/// neither lists nor turns off, as vtium draws a font installed for
/// everyone that is not active yet, and `k` keeps it.
///
/// References:
/// - The UI spec's fonts and looks page, decision 1 (docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md): Use draws a font that is installed for everyone and trusted but not active yet.
#[test]
fn the_stand_in_console_s_trial_draws_a_font_that_is_not_active_yet() {
    use vtium_use_cases::Fact;
    let etc = console_machine(
        "look-trial-not-active",
        "version = 1\n[display-group console]\n",
    );
    let mut c = Console::start(&etc, "console", (100, 30));
    feed(
        &mut c,
        &look_request("version = 1\n[look roomy]\nfont-name = wide\n"),
    );
    assert!(feed(&mut c, "\x1b]50;trial:?\x1b\\").contains("trial:running:roomy"));
    assert_eq!(fact(&mut c, Fact::Draws), "wide");
    c.press("k");
    assert_eq!(fact(&mut c, Fact::Draws), "wide", "k keeps it");
}

/// The stand-in console's trial of a look refuses a font that batch.conf
/// does not list where vtium refuses it: a `-` line turns off a folder
/// above the font, root's empty list of the same name turns off a
/// package's list that names it, or `font-paths` leaves its folder out of
/// the font folders.
///
/// References:
/// - ADR-1205 D4: a `-` line turns a folder off, and a list root turned off is turned off on purpose.
/// - ADR-1200 D25: `font-paths` replaces the system font folders.
#[test]
fn the_stand_in_console_s_trial_refuses_a_font_vtium_refuses() {
    let conf = "version = 1\n[display-group console]\n";
    let outside = "version = 1\nfont-paths = /nonexistent/vtium-fonts\n[display-group console]\n";
    for (name, conf) in [
        ("folder-off", conf),
        ("list-off", conf),
        ("outside", outside),
    ] {
        let etc = console_machine(&format!("look-trial-refused-{name}"), conf);
        let fonts = console_fonts(&etc).join("fonts");
        let wide = fonts.join("wide.bdf");
        match name {
            "folder-off" => {
                let batch = etc.join("batch.conf");
                let text = std::fs::read_to_string(&batch).expect("batch.conf");
                std::fs::write(&batch, format!("{text}-{}\n", fonts.display()))
                    .expect("batch.conf");
            }
            "list-off" => {
                let machine = etc.parent().and_then(Path::parent).expect("the machine");
                let package = machine.join("usr/share/vtium/batch.d");
                std::fs::create_dir_all(&package).expect("the package's lists");
                std::fs::create_dir_all(etc.join("batch.d")).expect("root's lists");
                std::fs::write(package.join("extra.conf"), format!("{}\n", wide.display()))
                    .expect("the package's list");
                std::fs::write(etc.join("batch.d/extra.conf"), "").expect("root's list");
            }
            _ => {}
        }
        let mut c = Console::start(&etc, "console", (100, 30));
        feed(
            &mut c,
            &look_request("version = 1\n[look roomy]\nfont-name = wide\n"),
        );
        let said = feed(&mut c, "\x1b]50;trial:?\x1b\\");
        assert!(said.contains("trial:inactive:roomy"), "{name}: {said:?}");
    }
}

/// The look `look` that names the font set `set`, with that set's lines
/// `lines` carried after it, as vtium-config writes the text of a trial
/// whose set exists only in its draft.
fn carrying(look: &str, set: &str, lines: &str) -> String {
    let section = format!("version = 1\n[look {look}]\nfont-name = {set}\n");
    vtium_settings::trial::with_set(&section, set, lines).expect("a set with no section")
}

/// The stand-in console's trial of a look draws the font set its request
/// carries, which no file in the frits' directory holds, and judges the
/// set's font as vtium does: a font that batch.conf turns off refuses the
/// trial. A carried set the look does not name is no trial it takes.
///
/// References:
/// - The UI spec's fonts and looks page, the task "How do I switch my console to a font I name?", step 4 (docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md): the console draws the look at once, though the pick made its font set in the draft.
/// - ADR-1516 D9: the stand-in console refuses what the real console refuses.
#[test]
fn the_stand_in_console_s_trial_draws_the_font_set_its_request_carries() {
    use vtium_use_cases::Fact;
    let etc = console_machine(
        "look-trial-carried",
        "version = 1\n[display-group console]\n",
    );
    let wide = console_fonts(&etc).join("fonts/wide.bdf");
    let lines = format!("source=bdf:{}\n", wide.display());
    let mut c = Console::start(&etc, "console", (100, 30));
    feed(&mut c, &look_request(&carrying("roomy", "made", &lines)));
    assert!(feed(&mut c, "\x1b]50;trial:?\x1b\\").contains("trial:running:roomy"));
    assert_eq!(fact(&mut c, Fact::Draws), "made");
    assert_eq!(fact(&mut c, Fact::Cell), "10x20");
    c.press("k");
    assert_eq!(fact(&mut c, Fact::Draws), "made", "k keeps it");

    let mut c = Console::start(&etc, "console", (100, 30));
    let other = vtium_settings::trial::with_set(
        "version = 1\n[look roomy]\nfont-name = made\n",
        "other",
        &lines,
    )
    .expect("a set with no section");
    feed(&mut c, &look_request(&other));
    let said = feed(&mut c, "\x1b]50;trial:?\x1b\\");
    assert!(said.contains("trial:invalid:roomy"), "{said:?}");

    let batch = etc.join("batch.conf");
    let text = std::fs::read_to_string(&batch).expect("batch.conf");
    std::fs::write(&batch, format!("{text}-{}\n", wide.display())).expect("batch.conf");
    let mut c = Console::start(&etc, "console", (100, 30));
    feed(&mut c, &look_request(&carrying("roomy", "made", &lines)));
    let said = feed(&mut c, "\x1b]50;trial:?\x1b\\");
    assert!(said.contains("trial:inactive:roomy"), "{said:?}");
    assert_eq!(fact(&mut c, Fact::FellBack), "no");
}

#[test]
fn the_stand_in_console_grants_a_grid_only_while_allow_window_ops_is_on() {
    use vtium_use_cases::Fact;
    let etc = console_machine("grid", SET);
    let mut c = Console::start(&etc, "console", (100, 30));
    feed(&mut c, "\x1b[8;20;60t");
    assert_eq!(
        fact(&mut c, Fact::Grid),
        "100x30",
        "allow-window-ops is off"
    );
    std::fs::write(
        etc.join("vtium.conf"),
        "version = 1\nallow-window-ops\n[display-group console]\n",
    )
    .expect("vtium.conf");
    c.restart();
    feed(&mut c, "\x1b[8;20;60t");
    assert_eq!(fact(&mut c, Fact::Grid), "60x20");
    // a grid the display cannot hold gets the largest that fits
    feed(&mut c, "\x1b[8;99;500t");
    assert_eq!(fact(&mut c, Fact::Grid), "100x30");
}

#[test]
fn the_stand_in_console_follows_osc_4_and_osc_104_and_reads_its_palette_again_at_a_restart() {
    use vtium_use_cases::Fact;
    // a head takes its palette from its look, else from the top level
    let etc = console_machine(
        "palette",
        "version = 1\n[look warm]\npalette = vga\n[display-group console]\nlook = warm\n",
    );
    let mut c = Console::start(&etc, "console", (100, 30));
    assert_eq!(fact(&mut c, Fact::Palette), "vga");
    feed(&mut c, "\x1b]4;1;rgb:12/34/56\x1b\\");
    assert_eq!(fact(&mut c, Fact::Palette), "custom");
    feed(&mut c, "\x1b]104\x1b\\");
    assert_eq!(fact(&mut c, Fact::Palette), "vga");
    feed(&mut c, "\x1b]4;1;rgb:12/34/56\x1b\\");
    std::fs::write(
        etc.join("vtium.conf"),
        "version = 1\nfont-name = mono\nfont-size = 24\npalette = nord\n[display-group console]\n",
    )
    .expect("vtium.conf");
    c.restart();
    assert_eq!(fact(&mut c, Fact::Palette), "nord");
    assert_eq!(fact(&mut c, Fact::Draws), "mono");
    assert_eq!(fact(&mut c, Fact::Cell), "16x32");
}

/// A case of the runner's own, played as the cases under `acceptance/`
/// are: the font set mono, of an active 8×16 font, on a machine whose
/// console draws the built-in font, and `parts` after `Given`, from line
/// 14 on.
fn own(name: &str, parts: &str) -> Result<(), String> {
    own_against(name, parts, &no_baselines())
}

/// [`own`], judging its screens against `baselines`.
fn own_against(name: &str, parts: &str, baselines: &Baselines) -> Result<(), String> {
    let text = format!(
        "kind how-do-i\ntitle How do I plant a check?\nGiven\nfile etc/vtium.conf\n    version = 1\n    font-name = vtium-builtin\n    [display-group console]\n    vt = 5\nfile etc/batch.conf\n    ROOT/fonts/mono.bdf\nfont fonts/mono.bdf 8x16\nfrit mono\n    source=bdf:ROOT/fonts/mono.bdf\n{parts}"
    );
    let mut case = Case::parse(&format!("planted/{name}"), &text).expect("the planted case");
    case.read_macros(&repo())?;
    play_and_clear(&case, false, baselines)
}

/// A store of screen baselines of the test `name`'s own, empty, under the
/// test target's temporary folder, written only when `bless`.
fn baselines_of(name: &str, bless: bool) -> Baselines {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("use-case-baselines")
        .join(name);
    Baselines {
        store: Store { dir },
        bless,
    }
}

/// The store of a case of the runner's own that checks no screen against
/// a baseline.
fn no_baselines() -> Baselines {
    baselines_of("none", false)
}

/// A case of the runner's own whose one step goes to the Looks tab, with
/// `checks` after it from line 16 on.
fn planted(name: &str, checks: &str) -> Result<(), String> {
    own(
        name,
        &format!("When\n1. Go to the Looks tab.\nThen\n{checks}"),
    )
}

/// The runner fails a case at the first check that does not hold, and
/// names the check's line and what it found, for each kind of fact it
/// reads; the same case with checks that hold passes.
#[test]
fn a_check_that_does_not_hold_fails_the_case_at_its_line() {
    planted(
        "holds",
        "check screen shows \"Font sets\"\ncheck console draws vtium-builtin\ncheck installed has \"vt = 5\"\ncheck exited no\n",
    )
    .unwrap_or_else(|e| panic!("checks that hold: {e}"));
    for (name, check, says) in [
        (
            "console",
            "check console draws mono",
            "the console's Draws is vtium-builtin, not mono",
        ),
        (
            "screen",
            "check screen shows \"No such words\"",
            "the screen does not show \"No such words\"",
        ),
        (
            "file",
            "check installed has \"vt = 6\"",
            "the installed vtium.conf lacks \"vt = 6\"",
        ),
        ("exited", "check exited 0", "vtium-config exited no, not 0"),
    ] {
        let e =
            planted(name, &format!("{check}\ncheck screen shows \"Looks\"\n")).expect_err(check);
        assert!(
            e.starts_with(&format!("planted/{name}:17, ")),
            "{check}: {e}"
        );
        assert!(e.contains(says), "{check}: {e}");
    }
}

/// `check exited no` holds only while vtium-config runs: a case whose step
/// runs at the shell never opens vtium-config, so the check fails there.
#[test]
fn a_check_that_vtium_config_runs_fails_where_it_never_opened() {
    let e = own(
        "never-opened",
        "When\n1. Run `vtium-config --version`.\nThen\ncheck exited no\n",
    )
    .expect_err("vtium-config never opened");
    assert!(e.starts_with("planted/never-opened:17, "), "{e}");
    assert!(e.contains("vtium-config does not run"), "{e}");
}

/// A check of the whole screen compares the screen after its step, masked,
/// with the case's baseline for that step. Without the bless variable, a
/// missing baseline fails at the check's line; a bless run writes it and
/// lists it as unapproved, and the next run matches it. A screen that
/// moved from an unapproved baseline fails nothing, and from an approved
/// one fails at the check's line, naming the rows that moved.
#[test]
fn a_screen_check_compares_the_whole_screen_with_its_baseline() {
    let parts = "When\n1. Go to the Looks tab.\nThen\ncheck the screen matches its baseline\n";
    let judged = baselines_of("whole-screen", false);
    let _ = std::fs::remove_dir_all(&judged.store.dir);
    let name = "planted/whole-screen/step-1";
    let e = own_against("whole-screen", parts, &judged).expect_err("no baseline yet");
    assert!(e.starts_with("planted/whole-screen:17, "), "{e}");
    assert!(
        e.contains(&format!("the screen has no baseline {name}, at ")),
        "{e}"
    );
    own_against("whole-screen", parts, &baselines_of("whole-screen", true))
        .unwrap_or_else(|e| panic!("the bless run: {e}"));
    let path = judged.store.path(name);
    let written = std::fs::read_to_string(&path).expect("the bless run wrote the baseline");
    assert!(written.contains("[q] Quit"), "{written}");
    assert_eq!(judged.store.unapproved(), Ok(vec![name.to_owned()]));
    own_against("whole-screen", parts, &judged).unwrap_or_else(|e| panic!("the baseline: {e}"));
    // the baseline says Lookz where the screen says Looks
    let row = written
        .lines()
        .position(|r| r.contains("Looks"))
        .expect("a row that says Looks");
    std::fs::write(&path, written.replacen("Looks", "Lookz", 1)).expect("a moved baseline");
    own_against("whole-screen", parts, &judged)
        .unwrap_or_else(|e| panic!("a move from an unapproved baseline: {e}"));
    std::fs::write(judged.store.dir.join(baselines::UNAPPROVED), "# approved\n")
        .expect("the baseline approved");
    let e = own_against("whole-screen", parts, &judged).expect_err("the screen moved");
    assert!(e.starts_with("planted/whole-screen:17, "), "{e}");
    assert!(
        e.contains(&format!("the screen moved from its baseline {name}, at ")),
        "{e}"
    );
    assert!(e.contains(&format!("row {}:\n- ", row + 1)), "{e}");
    assert!(e.contains("Lookz"), "{e}");
}

/// A `Press` step that names a label plays its key only when the screen
/// offers the key with that label. A case may start with one, since a
/// case whose first step is in the TUI starts with vtium-config open on
/// its first screen, which the runner reads; a label the screen
/// lacks fails the step at its line, naming the key and the label, and
/// the key is not pressed.
#[test]
fn a_press_plays_its_key_only_when_the_screen_offers_it_with_its_label() {
    own("quit", "When\n1. Press q to quit.\nThen\ncheck exited 0\n")
        .unwrap_or_else(|e| panic!("q is offered as Quit: {e}"));
    let e = own(
        "no-such-label",
        "When\n1. Go to the Looks tab.\n2. Press q to fly away.\nThen\ncheck exited no\n",
    )
    .expect_err("no key is offered as Fly away");
    assert!(
        e.starts_with("planted/no-such-label:16, step 2 \"Press q to fly away.\": "),
        "{e}"
    );
    assert!(
        e.contains("the screen does not offer the key q with the label \"Fly away\""),
        "{e}"
    );
    // the key was not pressed, so vtium-config still runs on the Looks tab
    assert!(e.contains("[q] Quit"), "{e}");
}

/// The steps of a case of the runner's own that makes the look big, of
/// the font set mono, and leaves its card open: lines 15 to 20.
const MAKES_A_LOOK: &str = "When\n1. Go to the Looks tab.\n2. Choose New look.\n3. Erase the name.\n4. Type big.\n5. Press Enter.\n6. Set Text font to mono.\n";

/// A field check reads the value of the field its label names, from the
/// fields file the player wrote beside the latest screen. A value the
/// field does not show fails at the check's line, naming the label and
/// the value; a label the screen lacks fails naming the label and the
/// labels the screen has.
#[test]
fn a_field_check_reads_the_field_its_label_names() {
    own(
        "field",
        &format!("{MAKES_A_LOOK}Then\ncheck field \"Text font\" shows \"mono\"\ncheck field \"Name\" shows \"big\"\n"),
    )
    .unwrap_or_else(|e| panic!("the fields hold: {e}"));
    let e = own(
        "field-value",
        &format!("{MAKES_A_LOOK}Then\ncheck field \"Text font\" shows \"wide\"\n"),
    )
    .expect_err("Font shows mono");
    assert!(e.starts_with("planted/field-value:22, "), "{e}");
    assert!(
        e.contains(
            "check field \"Text font\" shows \"wide\": the field \"Text font\" shows \"mono"
        ),
        "{e}"
    );
    assert!(e.contains(", not \"wide\""), "{e}");
    let e = own(
        "field-label",
        &format!("{MAKES_A_LOOK}Then\ncheck field \"Font sets\" shows \"mono\"\n"),
    )
    .expect_err("no field Font sets");
    assert!(e.starts_with("planted/field-label:22, "), "{e}");
    assert!(
        e.contains("the screen has no field \"Font sets\"; its fields are "),
        "{e}"
    );
    assert!(
        e.contains("\"Name\", \"Font set\", \"Text font\", \"Size\""),
        "{e}"
    );
}

/// The top row counts the changes not saved: an edit leaves one waiting,
/// and a Save leaves none. The look no display group uses changes nothing
/// the console runs, so Save installs it with no trial. Each check fails
/// where the other holds.
#[test]
fn the_unsaved_check_reads_the_top_row_s_count() {
    let saves = "7. Press Esc.\n8. Press Ctrl-S to save.\n9. Press Ctrl-S to save.\nThen\n";
    own(
        "unsaved",
        &format!("{MAKES_A_LOOK}Then\ncheck changes wait to be saved\nWhen\n{saves}check no change waits to be saved\n"),
    )
    .unwrap_or_else(|e| panic!("an edit waits, and the save leaves none: {e}"));
    let e = own(
        "unsaved-edit",
        &format!("{MAKES_A_LOOK}Then\ncheck no change waits to be saved\n"),
    )
    .expect_err("the edit waits");
    assert!(e.starts_with("planted/unsaved-edit:22, "), "{e}");
    assert!(
        e.contains("the top row says that changes wait to be saved: ") && e.contains("not saved"),
        "{e}"
    );
    let e = own(
        "unsaved-save",
        &format!("{MAKES_A_LOOK}{saves}check changes wait to be saved\n"),
    )
    .expect_err("the save leaves none");
    assert!(e.starts_with("planted/unsaved-save:25, "), "{e}");
    assert!(
        e.contains("the top row says that no change waits to be saved: "),
        "{e}"
    );
}

/// A command's exit status is the case's to check: a status the command
/// did not exit with fails at the check's line, naming the command.
#[test]
fn a_command_s_exit_status_is_checked() {
    own(
        "command",
        "When\n1. Run `vtium-config --version`.\nThen\ncheck command exited 0\nWhen\n2. Run `vtium-config fly-away`.\nThen\ncheck command exited 2\n",
    )
    .unwrap_or_else(|e| panic!("each status holds: {e}"));
    let e = own(
        "command-status",
        "When\n1. Run `vtium-config fly-away`.\nThen\ncheck command exited 0\n",
    )
    .expect_err("fly-away is no command");
    assert!(e.starts_with("planted/command-status:17, "), "{e}");
    assert!(
        e.contains("the command `vtium-config fly-away` exited 2, not 0"),
        "{e}"
    );
    let e = own(
        "command-none",
        "When\n1. Press q to quit.\nThen\ncheck command exited 0\n",
    )
    .expect_err("no command ran");
    assert!(e.contains("the case has run no command"), "{e}");
}

/// A task done at the shell starts there: its first step runs a command
/// with no vtium-config open. A later step in the TUI opens vtium-config
/// where it does not run.
#[test]
fn a_task_at_the_shell_starts_with_no_vtium_config_open() {
    own(
        "at-the-shell",
        "When\n1. Run `vtium-config --version`.\nThen\ncheck command exited 0\nWhen\n2. Go to the Looks tab.\nThen\ncheck screen shows \"Font sets\"\n",
    )
    .unwrap_or_else(|e| panic!("the command runs at the shell: {e}"));
}

/// A step that plays a macro by a name no folder holds fails the case at
/// the step's line, naming the name.
#[test]
fn a_macro_no_folder_holds_fails_naming_it() {
    let e = own("no-macro", "When\n1. Play the macro no-such-macro.\n")
        .expect_err("no macro is named so");
    assert!(
        e.starts_with("planted/no-macro:15: ")
            && e.contains("scenarios/macros/no-such-macro.vtmacro"),
        "{e}"
    );
}

#[test]
fn the_stand_in_console_takes_the_density_display_dpi_states() {
    use vtium_use_cases::Fact;
    // 24 pt at 144 DPI is 48 pixels, three times the font's 16
    let etc = console_machine(
        "dpi",
        "version = 1\nfont-name = mono\nfont-size = 24\ndisplay-dpi = 144\n[display-group console]\n",
    );
    let mut c = Console::start(&etc, "console", (100, 30));
    assert_eq!(fact(&mut c, Fact::Cell), "24x48");
}

/// A case of the runner's own that installs the font set mono from the
/// command line, and `steps` after it: the rest of its When, then a Then.
fn installs(name: &str, steps: &str) -> Result<(), String> {
    let text = format!(
        "kind how-do-i\ntitle How do I install?\nGiven\nfile etc/vtium.conf\n    version = 1\n    font-name = vtium-builtin\n    [display-group console]\n    vt = 5\nfile etc/batch.conf\n    ROOT/fonts/mono.bdf\nfont fonts/mono.bdf 8x16\nfrit mono\n    source=bdf:ROOT/fonts/mono.bdf\nWhen\n1. Run `vtium-config set font-name mono`.\n2. Run `vtium-config install`.\n{steps}"
    );
    let mut case = Case::parse(&format!("planted/{name}"), &text).expect("the planted case");
    case.read_macros(&repo())?;
    play_and_clear(&case, false, &no_baselines())
}

/// An install tries the new configuration on the stand-in console, as
/// on a real one, and writes it only once k is pressed on the console:
/// another key, or none within the trial's count, goes back and installs
/// nothing.
#[test]
fn the_stand_in_console_keeps_an_install_only_with_k_on_the_console() {
    installs(
        "kept",
        "3. Press k on the console to keep the new configuration.\nThen\ncheck installed has \"font-name = mono\"\ncheck said shows \"VT 5 runs the new configuration.\"\n",
    )
    .unwrap_or_else(|e| panic!("k keeps it: {e}"));
    installs(
        "other-key",
        "3. Press Esc on the console.\nThen\ncheck installed lacks \"font-name = mono\"\ncheck said shows \"restored the previous configuration\"\n",
    )
    .unwrap_or_else(|e| panic!("Esc goes back: {e}"));
    installs(
        "no-key",
        "Then\ncheck installed lacks \"font-name = mono\"\ncheck said shows \"restored the previous configuration\"\n",
    )
    .unwrap_or_else(|e| panic!("no key goes back: {e}"));
}

/// The stand-in console's check warns of stations as the check of tier
/// 3's console does: two display groups or more under the closed policy
/// count against the file, and one display group, or the open policy,
/// does not.
#[test]
fn the_stand_in_console_warns_of_stations_as_a_console_of_one_process_does() {
    let m = Machine::new("console/stations", "console");
    let check = |name: &str, text: &str| {
        let file = m.dir.join(format!("files/{name}.conf"));
        std::fs::write(&file, text).expect("the file");
        let out = Command::new(&m.console)
            .arg("check-config")
            .arg("--configdir")
            .arg(&m.etc)
            .arg(&file)
            .output()
            .expect("the stand-in runs");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    let groups = "[display-group console]\nvt = 5\n[display-group left]\n[display-group right]\n";
    let (status, said) = check("closed", &format!("version = 1\npolicy=closed\n{groups}"));
    assert_eq!(status, Some(1), "{said}");
    assert!(
        said.contains(
            "closed.conf: This file sets up stations. Under the closed policy, its 3 display groups"
        ),
        "{said}"
    );
    for (name, text) in [
        ("open", format!("version = 1\n{groups}")),
        ("set-open", format!("version = 1\npolicy = open\n{groups}")),
        (
            "one",
            "version = 1\npolicy = closed\n[display-group console]\n".to_owned(),
        ),
        (
            "in-a-section",
            format!("version = 1\n{groups}[look policy]\npolicy = closed\n"),
        ),
    ] {
        let (status, said) = check(name, &text);
        assert_eq!(status, Some(0), "{name}: {said}");
    }
}

/// The stand-in console applies allow-window-ops at a reload, as the key
/// table says: an install that a trial keeps lets a program resize the
/// grid at once, with no restart, and a trial that goes back leaves the
/// request refused.
#[test]
fn the_stand_in_console_applies_allow_window_ops_once_an_install_is_kept() {
    let case = |name: &str, key: &str, grid: &str| {
        let text = format!(
            "kind how-do-i\ntitle How do I resize?\nGiven\nterminal 100x30\nfile etc/vtium.conf\n    version = 1\n    [display-group console]\n    vt = 5\nWhen\n1. Run `vtium-config set allow-window-ops on`.\n2. Run `vtium-config install`.\n3. Press {key} on the console.\n4. A program asks for a grid of 60x20.\nThen\ncheck console grid {grid}\n"
        );
        let mut case = Case::parse(&format!("planted/{name}"), &text).expect("the planted case");
        case.read_macros(&repo()).expect("no macro");
        play_and_clear(&case, false, &no_baselines())
    };
    case("window-ops-kept", "k", "60x20").unwrap_or_else(|e| panic!("k keeps it: {e}"));
    case("window-ops-back", "Esc", "100x30").unwrap_or_else(|e| panic!("Esc goes back: {e}"));
}

/// A display on a card with no path sits on a card that the stand-in
/// machine's sysfs places under no bus, as a virtual card, so vtium-config
/// reads no path for it.
#[test]
fn the_stand_in_machine_puts_a_display_on_a_card_with_no_path() {
    let m = Machine::new("console/no-path", "console");
    let list: Vec<Device> = [
        "display HDMI-A-1 GSM:0x5b88:LEFT0001",
        "display Virtual-1 on a card with no path",
    ]
    .iter()
    .map(|d| Device::parse(d).expect("a device"))
    .collect();
    devices(&m, &list);
    let found = present(&m, &list).unwrap_or_else(|e| panic!("{e}"));
    let cards: Vec<Option<&str>> = found.iter().map(|d| d.identity.card.as_deref()).collect();
    assert_eq!(cards, [Some("pci-0000:00:01.0"), None]);
}

#[test]
fn the_stand_in_machine_reports_the_path_and_serial_a_device_line_gives() {
    let m = Machine::new("console/keys", "console");
    let list: Vec<Device> = [
        "keyboard 0627:0001 path:pci-0000:00:11.0-usb-0:3.2:1.0 serial:0627:0001:68284-3.2 USB Keyboard",
        "keyboard 0627:0001 Virtio Keyboard",
    ]
    .iter()
    .map(|d| Device::parse(d).expect("a device"))
    .collect();
    devices(&m, &list);
    let found = present(&m, &list).unwrap_or_else(|e| panic!("{e}"));
    let keys: Vec<Vec<String>> = found
        .iter()
        .map(|d| vtium_settings::state::match_keys(&d.identity))
        .collect();
    assert!(
        keys[0].contains(&"path:pci-0000:00:11.0-usb-0:3.2:1.0".to_owned()),
        "{keys:?}"
    );
    assert!(
        keys[0].contains(&"serial:0627:0001:68284-3.2".to_owned()),
        "{keys:?}"
    );
    assert!(
        !keys[1].iter().any(|k| k.starts_with("serial:")),
        "{keys:?}"
    );
}
