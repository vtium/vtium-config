//! The trial of an install onto a running vtium: `apply` tries the new
//! configuration on one VT before it writes `/etc/vtium`, and writes it
//! only once a person presses `k` at the machine.
//!
//! After step 3's checks, when the draft writes vtium.conf or the batch
//! file, `apply` picks the VT ([`order`]): the VT of the console the person
//! saved from, which the draft's manifest names, else the VT shown, else
//! the lowest VT, of those whose vtium has a control socket under the run
//! directory. It stages the candidate's vtium.conf and batch file, root's
//! own, mode 0644, in a folder `trial/` of mode 0755 in that VT's run
//! directory ([`Staged`]), puts the files the draft adds in place, and
//! sends `trial`. Until vtium answers its first `ok`, `apply` says which
//! VT to switch to; from that answer it says to press `k` there and waits
//! for the trial's outcome ([`Trial::run`]). vtium counts the countdown
//! in its banner, and `apply` counts nothing of its own.
//!
//! vtium answers `runs` in place of a first `ok` when that VT already runs
//! every change of the candidate, as after a person confirmed the same
//! look with Use. vtium then tries nothing, and `apply` installs as where
//! no trial runs, and says so.
//!
//! On `kept`, `apply` writes `/etc/vtium` and sends `installed`, then
//! asks that vtium to reload, so it reads the files written after `k`; or
//! it closes the trial's connection when a write fails before the new
//! vtium.conf and batch file are in place, which sends vtium back. A
//! removal that fails after them leaves the trial kept, since vtium then
//! runs what `/etc/vtium` holds. From `kept` to its own end, `apply` holds
//! Ctrl-C and the signals that would end it, so that none stops it half
//! way through the writes or the step on the VTs ([`Listen`]). When vtium
//! answers `error reverted` or `error timed-out`, or closes the
//! connection, or Ctrl-C stops `apply`, the trial ended without `k`:
//! `apply` writes nothing to `/etc/vtium`, removes what it staged and the
//! files it added, and says so. On Ctrl-C, `apply` closes its side of the
//! connection and waits a moment for vtium to close its own, so vtium has
//! gone back before the files go. A vtium that answers the trial with
//! `error unknown-request` is older than the trial, and `apply` installs
//! as it did before the trial, and says so. Any other answer refuses the
//! trial, and `apply` says the answer's sentence and cleans up.
//!
//! `apply` prints a line for each step of the trial, which the TUI's Save
//! reads back, as it reads the `vts` lines: `trial wait N` once it has
//! sent `trial` to the vtium on VT N, `trial shown N` at the first `ok`,
//! and one of `trial kept N`, `trial runs N`, `trial reverted N`, `trial
//! timed-out N`, `trial closed N`, `trial stopped N`, `trial refused N
//! ANSWER`, `trial older N`, `trial none` where no vtium with a control
//! socket runs, or `trial away` where the person saved away from the
//! console. Each line has a sentence beside it for the person.
//!
//! Where the manifest says that the person saved away from the console, as
//! in tmux or over ssh, no key of theirs reaches vtium's banner. `apply`
//! then tries nothing, installs, and asks no running vtium to reload, so
//! the running sessions keep what they run and the next login on a VT
//! takes the change.
//!
//! A preview of a path runs on the same staged candidate, with `preview`
//! in place of `trial` ([`Trial::preview`]), naming the session that asked:
//! vtium gives no first answer, and answers `ok` where `k` was pressed and
//! kept the candidate for that session. `apply` then writes nothing more,
//! and prints `preview wait N` and the preview's end ([`super::preview`]).
//!
//! References:
//! - ADR-1401 D12, its note of 2026-12-03: the trial, the VT it runs on, `kept` and `installed`, the files the draft adds, and the installs that run it.
//! - The UI spec's rules on every screen, rule 5 (docs/design-notes/vtium-config/ui-spec/every-screen.md): vtium counts the countdown, `apply` reads the outcome on the control socket, and Save installs with no trial when the session already runs every change.
//! - ADR-1401 D10: the trial's folder, which only root can write.
//! - ADR-1401 D12, "A preview is a trial that always goes back".
//! - The UI spec's Fonts and looks, decision 2 (docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md): away from the console, the install runs no trial and leaves the running sessions.

use std::io::{self, Write};
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use nix::sys::signal::SigSet;
use rustix::fs::{AtFlags, Mode, OFlags};
use vtium_platform::calloop::generic::Generic;
use vtium_platform::calloop::signals::{Signal, Signals};
use vtium_platform::calloop::{EventLoop, Interest, Mode as Trigger, PostAction};
use vtium_settings::control::{Answer, Request};

use super::words;

/// The folder in a VT's run directory that holds the candidate.
pub(super) const FOLDER: &str = "trial";

/// The candidate's vtium.conf in [`FOLDER`].
pub(super) const CONF: &str = "vtium.conf";

/// The candidate's batch file in [`FOLDER`].
pub(super) const BATCH: &str = "batch.conf";

/// The run directory that holds each VT's for `targets`: for the system's
/// directories, [`crate::places::run_dir`], which is `/run/vtium` and
/// which a test build never takes from the host; for any other, such as a
/// test's, `run` in the configuration directory. A test build takes the
/// run directory that `places::with_run_dir` names on this thread first,
/// for any targets, so that a test's control sockets have paths short
/// enough for a Unix socket wherever its build sits. `None` where there is
/// none, as for the system's directories in a test that names none.
///
/// References:
/// - ADR-1401 D12, "A candidate is tried before it is kept": the trial is
///   staged in `/run/vtium/<tty>/trial/`.
pub(super) fn run_dir(targets: &super::Targets) -> Option<PathBuf> {
    #[cfg(any(test, feature = "test-hooks"))]
    if let Some(dir) = crate::places::run_dir() {
        return Some(dir);
    }
    if targets.is_system() {
        crate::places::run_dir()
    } else {
        Some(targets.configdir.join("run"))
    }
}

/// How long `apply` waits for vtium to close the trial's connection once
/// `apply` has closed its own side, or once it sent `installed`. vtium
/// goes back, or keeps the candidate, whether or not the wait sees it.
const END_WAIT: Duration = Duration::from_secs(2);

/// The first word of each line `apply` prints for the trial.
const LINE: &str = "trial";

/// The first word of each line `apply` prints for a preview.
pub(crate) const PREVIEW_LINE: &str = "preview";

/// The longest answer read: `ok` with an item for each key of the key
/// table, with room to spare.
const ANSWER_MAX: usize = 16 * 1024;

/// The time now, which the waits for the end of the trial's connection
/// are measured from.
#[expect(
    clippy::disallowed_methods,
    reason = "the waits for the end of the trial's connection are bounded in time (ADR-1401 D12)"
)]
fn now() -> Instant {
    Instant::now()
}

/// The VTs to try the trial on, in the order `apply` tries them, of
/// `running`, those whose vtium has a control socket: `own`, the VT of the
/// console the person saved from; then `shown`, the VT on screen; then the
/// others, lowest first.
pub(super) fn order(own: Option<u16>, shown: Option<u16>, running: &[u16]) -> Vec<u16> {
    let mut rest: Vec<u16> = running.to_vec();
    rest.sort_unstable();
    rest.dedup();
    let mut vts: Vec<u16> = [own, shown]
        .into_iter()
        .flatten()
        .filter(|vt| rest.contains(vt))
        .collect();
    vts.dedup();
    rest.retain(|vt| !vts.contains(vt));
    vts.extend(rest);
    vts
}

/// The VT number a run directory's name `ttyN` names.
pub(super) fn vt_of(tty: &str) -> Option<u16> {
    vtium_settings::run::valid_tty(tty)
        .then(|| tty.strip_prefix("tty")?.parse().ok())
        .flatten()
}

/// The VT on screen, as the kernel names it in
/// `/sys/class/tty/tty0/active`.
fn shown_vt() -> Option<u16> {
    let text = std::fs::read_to_string("/sys/class/tty/tty0/active").ok()?;
    vt_of(text.trim())
}

/// The VTs under `run` whose vtium has a control socket, lowest first.
fn running(run: &Path) -> Vec<u16> {
    let mut vts: Vec<u16> = std::fs::read_dir(run)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| vt_of(e.file_name().to_str()?))
        .filter(|vt| vtium_settings::control::socket_path(run, *vt).exists())
        .collect();
    vts.sort_unstable();
    vts
}

/// A connection to the control socket at `path`, `None` where no vtium
/// listens there.
fn connect(path: &Path) -> Option<OwnedFd> {
    use rustix::net::{
        AddressFamily, SocketAddrUnix, SocketFlags, SocketType, connect, socket_with,
    };
    let addr = SocketAddrUnix::new(path).ok()?;
    let conn = socket_with(
        AddressFamily::UNIX,
        SocketType::SEQPACKET,
        SocketFlags::CLOEXEC,
        None,
    )
    .ok()?;
    connect(&conn, &addr).ok()?;
    Some(conn)
}

/// The vtium a trial runs on: its VT, and a connection to its control
/// socket, on which `apply` has sent nothing yet.
pub(super) struct Console {
    pub(super) vt: u16,
    conn: OwnedFd,
}

impl Console {
    /// The vtium under the run directory `run` that the trial runs on, of
    /// the VTs in [`order`] with `own` the VT the manifest names: the
    /// first that answers a connection. `None` where none does.
    pub(super) fn find(run: &Path, own: Option<u16>) -> Option<Console> {
        order(own, shown_vt(), &running(run))
            .into_iter()
            .find_map(|vt| {
                let conn = connect(&vtium_settings::control::socket_path(run, vt))?;
                Some(Console { vt, conn })
            })
    }
}

/// The candidate staged in a VT's `trial/` folder, held open, until the
/// trial ends and [`Staged::remove`] takes it away.
pub(super) struct Staged {
    /// The VT's run directory, which holds the folder.
    vt_dir: OwnedFd,
    /// The folder itself.
    dir: OwnedFd,
}

impl Staged {
    /// Stages `files`, each a name in the folder and its bytes, in the
    /// folder `trial/` of the VT's run directory `vt_dir`. The folder is
    /// made with mode 0755 where it is missing, and must belong to the user
    /// `apply` runs as and be writable by nobody else; as root, the folder
    /// and the files are `root:root`. Each file goes in through a file of
    /// its own, mode 0644, renamed over the name. A candidate's file left
    /// from an earlier trial is removed first, so the folder holds only
    /// what this trial stages.
    pub(super) fn stage(vt_dir: &Path, files: &[(&str, &[u8])]) -> Result<Staged, String> {
        let path = vt_dir.join(FOLDER);
        let not_staged = |e: &dyn std::fmt::Display| words::trial_not_staged(path.display(), e);
        let staged = (|| -> io::Result<Staged> {
            let open = |at: &OwnedFd, name: &str| {
                rustix::fs::openat(
                    at,
                    name,
                    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                    Mode::empty(),
                )
            };
            let held = rustix::fs::open(
                vt_dir,
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::empty(),
            )?;
            match rustix::fs::mkdirat(&held, FOLDER, Mode::from_raw_mode(0o755)) {
                Ok(()) | Err(rustix::io::Errno::EXIST) => {}
                Err(e) => return Err(e.into()),
            }
            let dir = open(&held, FOLDER)?;
            let euid = rustix::process::geteuid();
            let stat = rustix::fs::fstat(&dir)?;
            if stat.st_uid != euid.as_raw() || stat.st_mode & 0o022 != 0 {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    words::RUN_FOLDER_UNSAFE,
                ));
            }
            if euid.is_root() {
                rustix::fs::fchown(&dir, Some(euid), Some(rustix::fs::Gid::ROOT))?;
            }
            rustix::fs::fchmod(&dir, Mode::from_raw_mode(0o755))?;
            for name in [CONF, BATCH] {
                match rustix::fs::unlinkat(&dir, name, AtFlags::empty()) {
                    Ok(()) | Err(rustix::io::Errno::NOENT) => {}
                    Err(e) => return Err(e.into()),
                }
            }
            for (name, bytes) in files {
                write_into(&dir, name, bytes, euid)?;
            }
            Ok(Staged { vt_dir: held, dir })
        })();
        staged.map_err(|e| not_staged(&e))
    }

    /// Removes what the trial staged, and the folder.
    pub(super) fn remove(self) {
        for name in [CONF, BATCH] {
            let _ = rustix::fs::unlinkat(&self.dir, name, AtFlags::empty());
        }
        let _ = rustix::fs::unlinkat(&self.vt_dir, FOLDER, AtFlags::REMOVEDIR);
    }
}

/// Writes `bytes` as `name` in the folder `dir`, mode 0644, through a new
/// file renamed over the name; as root, the file is `root:root`.
fn write_into(dir: &OwnedFd, name: &str, bytes: &[u8], euid: rustix::fs::Uid) -> io::Result<()> {
    let new = format!("{name}.new");
    match rustix::fs::unlinkat(dir, new.as_str(), AtFlags::empty()) {
        Ok(()) | Err(rustix::io::Errno::NOENT) => {}
        Err(e) => return Err(e.into()),
    }
    let file = rustix::fs::openat(
        dir,
        new.as_str(),
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::from_raw_mode(0o644),
    )?;
    if euid.is_root() {
        rustix::fs::fchown(&file, Some(euid), Some(rustix::fs::Gid::ROOT))?;
    }
    rustix::fs::fchmod(&file, Mode::from_raw_mode(0o644))?;
    let mut file = std::fs::File::from(file);
    file.write_all(bytes)?;
    file.sync_all()?;
    rustix::fs::renameat(dir, new.as_str(), dir, name)?;
    Ok(())
}

/// What a wait on the trial's connection heard.
#[derive(Debug, PartialEq, Eq)]
enum Heard {
    /// vtium answered.
    Said(Answer),
    /// vtium closed the connection.
    Closed,
    /// Ctrl-C, or a signal that ends `apply`, came.
    Stopped,
    /// The wait's end came first.
    Timeout,
}

/// What the event loop's sources saw in one turn.
#[derive(Default)]
struct Seen {
    readable: bool,
    stopped: bool,
}

/// The trial's connection, watched with the signals that end `apply`:
/// SIGINT, SIGTERM and SIGHUP are held while it lives, so one that comes
/// during the trial ends the trial in order instead of ending `apply`.
/// When it is dropped, it takes each of these signals that came and was
/// not heard, which nothing then acts on, and puts back the thread's mask
/// as it was before: so a signal that comes after `k`, while `apply`
/// writes the files and takes the step on the VTs, ends neither, and a
/// thread that held these signals before, as the TUI's does, still holds
/// them after.
struct Listen {
    conn: OwnedFd,
    /// `None` only while the listen is dropped.
    events: Option<EventLoop<'static, Seen>>,
    /// The thread's signal mask before the listen held its signals.
    before: SigSet,
}

impl Drop for Listen {
    fn drop(&mut self) {
        if let Some(mut events) = self.events.take() {
            let _ = events.dispatch(Some(Duration::ZERO), &mut Seen::default());
            // calloop takes the signals out of the mask as it drops them
            drop(events);
        }
        let _ = self.before.thread_set_mask();
    }
}

impl Listen {
    fn new(conn: OwnedFd) -> Result<Listen, String> {
        let before = SigSet::thread_get_mask().map_err(|e| e.to_string())?;
        let events: EventLoop<'static, Seen> = EventLoop::try_new().map_err(|e| e.to_string())?;
        let handle = events.handle();
        let watched = rustix::io::dup(&conn).map_err(|e| e.to_string())?;
        handle
            .insert_source(
                Generic::new(watched, Interest::READ, Trigger::Level),
                |_, _, seen: &mut Seen| {
                    seen.readable = true;
                    Ok(PostAction::Continue)
                },
            )
            .map_err(|e| e.error.to_string())?;
        let signals = Signals::new(&[Signal::SIGINT, Signal::SIGTERM, Signal::SIGHUP])
            .map_err(|e| e.to_string())?;
        handle
            .insert_source(signals, |_, _, seen: &mut Seen| seen.stopped = true)
            .map_err(|e| e.error.to_string())?;
        Ok(Listen {
            conn,
            events: Some(events),
            before,
        })
    }

    /// Sends `request` on the connection; whether it went.
    fn send(&self, request: Request) -> bool {
        rustix::net::send(
            &self.conn,
            request.to_string().as_bytes(),
            rustix::net::SendFlags::NOSIGNAL,
        )
        .is_ok()
    }

    /// Closes `apply`'s side of the connection, which vtium reads as the
    /// connection's end: a trial whose candidate `installed` has not kept
    /// goes back.
    fn close(&self) {
        let _ = rustix::net::shutdown(&self.conn, rustix::net::Shutdown::Write);
    }

    /// An answer already waiting on the connection, without waiting.
    fn take(&self) -> Option<Heard> {
        take_from(&mut |bytes| {
            rustix::net::recv(&self.conn, bytes, rustix::net::RecvFlags::DONTWAIT)
                .map(|(got, _)| got)
        })
    }

    /// Waits for the next thing the trial hears, until `until` where it is
    /// given.
    fn hear(&mut self, until: Option<Instant>) -> Heard {
        loop {
            if let Some(heard) = self.take() {
                return heard;
            }
            let now = now();
            let left = until.map(|u| u.saturating_duration_since(now));
            if left == Some(Duration::ZERO) {
                return Heard::Timeout;
            }
            let wait = left.map_or(Duration::from_millis(250), |l| {
                l.min(Duration::from_millis(250))
            });
            let mut seen = Seen::default();
            let Some(events) = &mut self.events else {
                return Heard::Closed;
            };
            if events.dispatch(Some(wait), &mut seen).is_err() {
                return Heard::Closed;
            }
            if seen.stopped {
                return Heard::Stopped;
            }
        }
    }
}

/// What one look at the trial's connection, without waiting, finds:
/// `recv` reads one message into the buffer it is given and says its
/// length, 0 once the connection has ended. `None` where nothing waits.
///
/// vtium's last answer can wait behind the end that a read reports, as
/// `error reverted` does, or a preview's `ok`, when vtium answers and
/// closes at once; and behind a reset, when vtium closes with a request of
/// the trial's unread. [`crate::vts::past_the_end`] reads on past both, so
/// the answer is heard before the end.
fn take_from(recv: &mut dyn FnMut(&mut [u8]) -> rustix::io::Result<usize>) -> Option<Heard> {
    use rustix::io::Errno;
    let mut bytes = vec![0_u8; ANSWER_MAX];
    match crate::vts::past_the_end(&mut || recv(&mut bytes)) {
        Ok(0) => Some(Heard::Closed),
        Ok(got) => Some(Heard::Said(Answer::parse(&String::from_utf8_lossy(
            bytes.get(..got).unwrap_or_default(),
        )))),
        Err(Errno::AGAIN | Errno::INTR) => None,
        Err(_) => Some(Heard::Closed),
    }
}

/// How the trial ended, for `apply`.
pub(super) enum Ran {
    /// A person pressed `k`: `apply` writes `/etc/vtium`, then ends the
    /// trial with [`Trial::installed`], or with [`Trial::revert`] when a
    /// write fails before the new vtium.conf and batch file are in place.
    Kept,
    /// The vtium is older than the trial, or already runs every change of
    /// the candidate, so it tried nothing: `apply` installs as where no
    /// trial runs.
    Untried,
    /// The trial ended without `k`, or vtium refused it: `apply` writes
    /// nothing, removes what it added, and fails with the sentence.
    Ended(String),
}

/// A trial on one VT, from the candidate staged to its end. Once `k`
/// kept it, `apply` holds it until `apply` ends, so the signals it holds
/// stay held while the files are written and the VTs reload ([`Listen`]).
pub(super) struct Trial {
    pub(super) vt: u16,
    /// The control socket of the vtium the trial runs on.
    socket: PathBuf,
    listen: Listen,
    /// The candidate, until the trial ends and it is removed.
    staged: Option<Staged>,
    /// vtium's first `ok`, which names each change that waits, as a
    /// reload's does.
    pub(super) first: Option<Answer>,
}

impl Trial {
    /// Stages `files` in the VT's run directory under `run` for the trial
    /// on `console`, and watches its connection. `Err` says why nothing
    /// was staged.
    pub(super) fn stage(
        console: Console,
        run: &Path,
        files: &[(&str, &[u8])],
    ) -> Result<Trial, String> {
        let listen = Listen::new(console.conn)?;
        let vt_dir = run.join(format!("tty{}", console.vt));
        let staged = Staged::stage(&vt_dir, files)?;
        Ok(Trial {
            vt: console.vt,
            socket: vtium_settings::control::socket_path(run, console.vt),
            listen,
            staged: Some(staged),
            first: None,
        })
    }

    /// Runs the trial, saying on `out` what happens: sends `trial`, says
    /// which VT to switch to until vtium answers its first `ok`, then that
    /// `k` there keeps the new configuration, and waits for vtium's
    /// outcome: `kept`, `error reverted` or `error timed-out`. vtium counts
    /// the countdown, so the wait has no end of its own. A vtium that
    /// already runs every change answers `runs` and tries nothing. On
    /// anything else it ends the trial: it closes the connection where
    /// vtium may still run the candidate, and says why the trial ended.
    pub(super) fn run(&mut self, out: &mut dyn Write) -> Ran {
        let vt = self.vt;
        if !self.listen.send(Request::Trial) {
            return self.closed(out);
        }
        line(out, &format!("{LINE} wait {vt}")); // not on screen: a line of apply's output that the TUI reads back
        if shown_vt() != Some(vt) {
            line(out, &words::trial_switch(vt));
        }
        match self.listen.hear(None) {
            Heard::Said(answer @ Answer::Ok(_)) => self.first = Some(answer),
            Heard::Said(Answer::Kept) => return self.kept(out),
            Heard::Said(Answer::Runs) => {
                line(out, &format!("{LINE} runs {vt}")); // not on screen: a line of apply's output that the TUI reads back
                line(out, &words::trial_runs(vt));
                return Ran::Untried;
            }
            Heard::Said(Answer::UnknownRequest) => {
                line(out, &format!("{LINE} older {vt}")); // not on screen: a line of apply's output that the TUI reads back
                line(out, &words::trial_older(vt));
                return Ran::Untried;
            }
            Heard::Said(Answer::Reverted) => return self.reverted(out),
            Heard::Said(Answer::TimedOut) => return self.timed_out(out),
            Heard::Said(answer) => {
                line(out, &format!("{LINE} refused {vt} {answer}")); // not on screen: a line of apply's output that the TUI reads back
                return Ran::Ended(crate::words::trial_said(vt, &answer));
            }
            Heard::Closed | Heard::Timeout => return self.closed(out),
            Heard::Stopped => return self.stopped(out),
        }
        line(out, &format!("{LINE} shown {vt}")); // not on screen: a line of apply's output that the TUI reads back
        line(out, &words::trial_shown(vt));
        match self.listen.hear(None) {
            Heard::Said(Answer::Kept) => self.kept(out),
            Heard::Said(Answer::Reverted) => self.reverted(out),
            Heard::Said(Answer::TimedOut) => self.timed_out(out),
            Heard::Closed | Heard::Timeout => self.closed(out),
            Heard::Stopped => self.stopped(out),
            Heard::Said(_) => {
                self.go_back();
                self.reverted(out)
            }
        }
    }

    fn kept(&self, out: &mut dyn Write) -> Ran {
        line(out, &format!("{LINE} kept {}", self.vt)); // not on screen: a line of apply's output that the TUI reads back
        line(out, &crate::words::trial_said(self.vt, &Answer::Kept));
        Ran::Kept
    }

    fn reverted(&self, out: &mut dyn Write) -> Ran {
        line(out, &format!("{LINE} reverted {}", self.vt)); // not on screen: a line of apply's output that the TUI reads back
        Ran::Ended(crate::words::trial_said(self.vt, &Answer::Reverted))
    }

    fn timed_out(&self, out: &mut dyn Write) -> Ran {
        line(out, &format!("{LINE} timed-out {}", self.vt)); // not on screen: a line of apply's output that the TUI reads back
        Ran::Ended(crate::words::trial_said(self.vt, &Answer::TimedOut))
    }

    fn closed(&self, out: &mut dyn Write) -> Ran {
        line(out, &format!("{LINE} closed {}", self.vt)); // not on screen: a line of apply's output that the TUI reads back
        Ran::Ended(words::trial_closed(self.vt))
    }

    fn stopped(&mut self, out: &mut dyn Write) -> Ran {
        self.go_back();
        line(out, &format!("{LINE} stopped {}", self.vt)); // not on screen: a line of apply's output that the TUI reads back
        Ran::Ended(words::trial_stopped(self.vt))
    }

    /// Closes `apply`'s side of the trial's connection, which sends vtium
    /// back, and waits a moment for vtium to close its own, so vtium runs
    /// what it ran before once `apply` removes the files the draft added.
    /// A signal that comes meanwhile ends nothing more.
    fn go_back(&mut self) {
        self.listen.close();
        let until = now().checked_add(END_WAIT);
        while !matches!(self.listen.hear(until), Heard::Closed | Heard::Timeout) {}
    }

    /// Ends a kept trial once `/etc/vtium` holds the candidate: sends
    /// `installed`, waits a moment for vtium to close the connection, as it
    /// does once it keeps the candidate, removes what was staged, and asks
    /// that vtium to reload, so it reads the font sets and color schemes
    /// written after `k`, which it tried as they were before. A vtium that
    /// answered `error reverted` instead, having gone back as the trial's
    /// time ran out, then runs what `/etc/vtium` holds too, and `apply`
    /// says so on `out`. What became of the trial's VT, for the step on
    /// the VTs ([`record`]); `None` where no vtium answers there any more.
    ///
    /// References:
    /// - ADR-1401 D12, its note of 2026-12-03: `installed` ends the trial, and vtium never runs a configuration that `/etc/vtium` does not hold.
    pub(super) fn installed(&mut self, out: &mut dyn Write) -> Option<crate::vts::Reload> {
        let ended = if self.listen.send(Request::Installed) {
            let until = now().checked_add(END_WAIT);
            loop {
                match self.listen.hear(until) {
                    // a signal after k ends nothing
                    Heard::Stopped => {}
                    heard => break heard,
                }
            }
        } else {
            Heard::Closed
        };
        self.unstage();
        let kept = ended == Heard::Closed;
        if ended == Heard::Said(Answer::Reverted) {
            line(out, &words::trial_back_before_installed(self.vt));
        }
        record(kept, self.first.as_ref(), crate::vts::reload(&self.socket))
    }

    /// Ends a kept trial whose candidate could not all be written: closes
    /// the connection, which sends vtium back, says so on `out`, and
    /// removes what was staged.
    pub(super) fn revert(&mut self, out: &mut dyn Write) {
        self.go_back();
        line(out, &format!("{LINE} reverted {}", self.vt)); // not on screen: a line of apply's output that the TUI reads back
        line(out, &words::trial_not_installed(self.vt));
        self.unstage();
    }

    /// Ends a kept trial whose candidate `apply` does not write, because
    /// `path` changed while the trial ran: closes the connection, which
    /// sends vtium back, says so on `out`, and removes what was staged. Returns the sentence that says
    /// why nothing was installed.
    pub(super) fn changed(&mut self, path: &Path, out: &mut dyn Write) -> String {
        self.go_back();
        line(out, &format!("{LINE} reverted {}", self.vt)); // not on screen: a line of apply's output that the TUI reads back
        self.unstage();
        words::changed_during_trial(path.display(), self.vt)
    }

    /// Removes what was staged, once.
    fn unstage(&mut self) {
        if let Some(staged) = self.staged.take() {
            staged.remove();
        }
    }

    /// Runs a preview of the staged candidate for `session`, the session
    /// that asked, saying on `out` what happens: sends `preview` with the
    /// session, says which VT to switch to while that VT is not on screen,
    /// and waits for vtium's answer, which comes once its 10 s end or a key
    /// is pressed. `Ok` where `k` was pressed, which vtium answers `ok`:
    /// vtium then runs the candidate for that session until it ends.
    /// Otherwise vtium went back, and this says why the path is not kept.
    /// Ctrl-C, or a signal that ends `apply`, closes the connection, which
    /// sends vtium back unless `k` came first.
    ///
    /// References:
    /// - The UI spec's rules on every screen, rule 4 (docs/design-notes/vtium-config/ui-spec/every-screen.md): a confirmed route lasts as long as a confirmed look.
    /// - ADR-1401 D12, its dated note of 2026-12-16: the preview's `k` keeps the change as rules 4 and 5 say.
    pub(super) fn preview(
        &mut self,
        session: Option<vtium_settings::control::Session>,
        out: &mut dyn Write,
    ) -> Result<(), String> {
        let vt = self.vt;
        if !self.listen.send(Request::Preview(session)) {
            return Err(self.preview_ended(out, "closed", words::preview_closed(vt)));
        }
        line(out, &format!("{PREVIEW_LINE} wait {vt}")); // not on screen: a line of apply's output that vtium-config reads back
        if shown_vt() != Some(vt) {
            line(out, &words::preview_switch(vt));
        }
        match self.listen.hear(None) {
            Heard::Said(Answer::Ok(_)) => {
                line(out, &format!("{PREVIEW_LINE} kept {vt}")); // not on screen: a line of apply's output that vtium-config reads back
                line(out, &words::preview_kept(vt));
                Ok(())
            }
            Heard::Said(Answer::Reverted) => {
                Err(self.preview_ended(out, "reverted", words::preview_reverted(vt)))
            }
            Heard::Said(Answer::UnknownRequest) => {
                Err(self.preview_ended(out, "older", words::preview_older(vt)))
            }
            Heard::Said(answer) => {
                line(out, &format!("{PREVIEW_LINE} refused {vt} {answer}")); // not on screen: a line of apply's output that vtium-config reads back
                Err(crate::words::trial_said(vt, &answer))
            }
            Heard::Closed | Heard::Timeout => {
                Err(self.preview_ended(out, "closed", words::preview_closed(vt)))
            }
            Heard::Stopped => {
                self.go_back();
                Err(self.preview_ended(out, "stopped", words::preview_stopped(vt)))
            }
        }
    }

    /// Prints the preview's last line, `preview HOW N`, and hands back
    /// `why`, the sentence that says why the path is not kept.
    fn preview_ended(&self, out: &mut dyn Write, how: &str, why: String) -> String {
        line(out, &format!("{PREVIEW_LINE} {how} {}", self.vt)); // not on screen: a line of apply's output that vtium-config reads back
        why
    }

    /// Ends a trial that `apply` does not go on with, and removes what was
    /// staged. Closing the connection reverts what vtium tried.
    pub(super) fn end(mut self) {
        self.unstage();
    }
}

/// What the step on the VTs records of the trial's VT once `installed`
/// ended the trial, as [`crate::vts::reload_all`] records the others:
/// where vtium `kept` the candidate and its reload applied what it already
/// runs, the trial's `first` answer, which names each change that waits
/// as a reload of the candidate would have; otherwise, as where vtium went
/// back before `installed` came, the answer of its `reload`.
pub(super) fn record(
    kept: bool,
    first: Option<&Answer>,
    reload: Option<crate::vts::Reload>,
) -> Option<crate::vts::Reload> {
    use crate::vts::Reload;
    match reload {
        Some(Reload::Answered(Answer::Ok(_))) if kept => Some(Reload::Answered(
            first.cloned().unwrap_or_else(|| Answer::Ok(Vec::new())),
        )),
        reload => reload,
    }
}

/// Says that no vtium with a control socket runs, so nothing can show a
/// preview.
pub(super) fn no_preview(out: &mut dyn Write) {
    line(out, &format!("{PREVIEW_LINE} none")); // not on screen: a line of apply's output that vtium-config reads back
}

/// Says that no vtium with a control socket runs, so the install runs
/// without a trial.
pub(super) fn none(out: &mut dyn Write) {
    line(out, &format!("{LINE} none")); // not on screen: a line of apply's output that the TUI reads back
    line(out, words::TRIAL_NO_CONSOLE);
}

/// Says that the person saved away from the console, so the install runs
/// without a trial and leaves the running sessions as they are.
pub(super) fn away(out: &mut dyn Write) {
    line(out, &format!("{LINE} away")); // not on screen: a line of apply's output that the TUI reads back
    line(out, words::TRIAL_AWAY);
}

fn line(out: &mut dyn Write, text: &str) {
    let _ = writeln!(out, "{text}");
    let _ = out.flush();
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    // A test build's system targets never reach the host's run directory:
    // with no run directory named on the thread they have none, and with
    // one named they have that one, so no test connects to or stages under
    // a running vtium's `/run/vtium`.
    #[test]
    fn a_test_build_s_system_targets_reach_no_host_run_directory() {
        let system = super::super::Targets::system();
        assert!(system.is_system());
        assert_eq!(run_dir(&system), None);
        let base = std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .join(format!("vtium-config-run-dir-{}", std::process::id()));
        let named = crate::places::with_run_dir(&base, || run_dir(&system));
        assert_eq!(named.as_deref(), Some(base.as_path()));
        for dir in [run_dir(&system), named].into_iter().flatten() {
            assert!(!dir.starts_with("/run"), "{}", dir.display());
        }
    }

    // The trial runs on the console's own VT where its vtium runs, else
    // on the VT shown where a vtium runs, else on the lowest VT that runs
    // one; a VT with no vtium is never tried.
    //
    // References:
    // - ADR-1401 D12, "The trial runs on one VT".
    #[test]
    fn the_trial_runs_on_the_own_vt_then_the_shown_one_then_the_lowest() {
        assert_eq!(order(Some(4), Some(2), &[7, 2, 4]), vec![4, 2, 7]);
        assert_eq!(order(Some(5), Some(2), &[7, 2, 4]), vec![2, 4, 7]);
        assert_eq!(order(None, Some(1), &[7, 3]), vec![3, 7]);
        assert_eq!(order(Some(3), Some(3), &[3, 9]), vec![3, 9]);
        assert!(order(Some(3), None, &[]).is_empty());
        assert_eq!(vt_of("tty12"), Some(12));
        assert_eq!(vt_of("tty0"), None);
        assert_eq!(vt_of("pts"), None);
    }

    /// What [`take_from`] finds where the reads without waiting give
    /// `reads` in turn: a message's bytes, or an error.
    fn taken(reads: &[rustix::io::Result<&[u8]>]) -> Option<Heard> {
        let mut reads = reads.iter();
        take_from(&mut |buf| {
            let read = reads.next().copied().unwrap_or(Ok(b""))?;
            buf.get_mut(..read.len()).unwrap().copy_from_slice(read);
            Ok(read.len())
        })
    }

    // vtium's last answer, which Linux can report behind the end of the
    // connection when vtium answers and closes at once, is still heard:
    // `error reverted` after `installed`, and a preview's `ok`. An end with
    // nothing in front of it, or an error, is the end.
    #[test]
    fn an_answer_queued_in_front_of_the_end_is_heard() {
        use rustix::io::Errno;
        for (answer, said) in [
            (&b"error reverted"[..], Answer::Reverted),
            (b"ok", Answer::Ok(Vec::new())),
        ] {
            assert_eq!(
                taken(&[Ok(b""), Ok(answer)]),
                Some(Heard::Said(said.clone()))
            );
            assert_eq!(taken(&[Ok(answer)]), Some(Heard::Said(said)));
        }
        assert_eq!(taken(&[Ok(b""), Ok(b"")]), Some(Heard::Closed));
        assert_eq!(
            taken(&[Ok(b""), Err(Errno::CONNRESET)]),
            Some(Heard::Closed)
        );
        assert_eq!(taken(&[Err(Errno::CONNRESET)]), Some(Heard::Closed));
        assert_eq!(taken(&[Err(Errno::AGAIN)]), None);
        assert_eq!(taken(&[Err(Errno::INTR)]), None);
    }

    // Where vtium closes with a request of the trial's unread, Linux
    // reports a reset once, in front of vtium's last answer, and can also
    // report the end in front of that reset. The answer is still heard;
    // a reset or an end with nothing behind it is the end.
    #[test]
    fn an_answer_behind_a_reset_is_heard() {
        use rustix::io::Errno;
        let reset = Err(Errno::CONNRESET);
        assert_eq!(
            taken(&[reset, Ok(b"error reverted")]),
            Some(Heard::Said(Answer::Reverted))
        );
        assert_eq!(
            taken(&[Ok(b""), reset, Ok(b"error reverted")]),
            Some(Heard::Said(Answer::Reverted))
        );
        assert_eq!(taken(&[reset, Ok(b"")]), Some(Heard::Closed));
        assert_eq!(taken(&[reset, Err(Errno::AGAIN)]), Some(Heard::Closed));
        assert_eq!(taken(&[Ok(b""), reset, Ok(b"")]), Some(Heard::Closed));
    }

    // Over a real socket pair: vtium answers `error reverted` and closes
    // while the trial's `installed` waits unread on its side. Once the
    // close has reached the trial's side, the trial hears the answer, then
    // the end.
    #[test]
    fn vtium_s_answer_with_the_trial_s_request_unread_is_heard() {
        let (listen, vtium) = listen();
        assert!(listen.send(Request::Installed));
        rustix::net::send(&vtium, b"error reverted", rustix::net::SendFlags::empty()).unwrap();
        drop(vtium);
        hung_up(&listen.conn);
        assert_eq!(listen.take(), Some(Heard::Said(Answer::Reverted)));
        assert_eq!(listen.take(), Some(Heard::Closed));
    }

    /// Waits until the other end of `conn` has closed, as the reset and
    /// the end that its close leaves on `conn` show, and fails the test
    /// after a hundred waits of a tenth of a second instead of hanging.
    ///
    /// Dropping the test's end does not close it at once where another
    /// test's thread has just started a program: the child holds a copy of
    /// every descriptor until it runs the program, which closes the copies
    /// marked close-on-exec. A watch that asks for no event still hears the
    /// hang-up and the error, and it leaves both unread.
    fn hung_up(conn: &OwnedFd) {
        let mut events: EventLoop<'static, bool> = EventLoop::try_new().unwrap();
        let watched = rustix::io::dup(conn).unwrap();
        events
            .handle()
            .insert_source(
                Generic::new(watched, Interest::EMPTY, Trigger::Level),
                |_, _, hung: &mut bool| {
                    *hung = true;
                    Ok(PostAction::Remove)
                },
            )
            .unwrap();
        let mut hung = false;
        let mut waits = 0;
        while !hung && waits < 100 {
            events
                .dispatch(Some(Duration::from_millis(100)), &mut hung)
                .unwrap();
            waits += 1;
        }
        assert!(hung, "the other end never closed");
    }

    /// Whether SIGTERM is in this thread's signal mask.
    fn term_held() -> bool {
        SigSet::thread_get_mask()
            .unwrap()
            .contains(nix::sys::signal::Signal::SIGTERM)
    }

    /// The trial's connection held open, with the signals that end
    /// `apply` held while it lives.
    fn listen() -> (Listen, OwnedFd) {
        let (a, b) = rustix::net::socketpair(
            rustix::net::AddressFamily::UNIX,
            rustix::net::SocketType::SEQPACKET,
            rustix::net::SocketFlags::CLOEXEC,
            None,
        )
        .unwrap();
        (Listen::new(a).unwrap(), b)
    }

    /// SIGTERM sent to this thread alone, as a signal that comes while
    /// the trial's signals are held.
    fn term_here() {
        use nix::sys::pthread::{pthread_kill, pthread_self};
        pthread_kill(pthread_self(), nix::sys::signal::Signal::SIGTERM).unwrap();
    }

    // A signal that ends apply, which comes after k while apply writes the
    // files, is taken when the trial's listen ends, so it ends nothing; and
    // the thread's mask is as it was before the listen: SIGTERM not held
    // where it was not, held where it was, as the TUI's thread holds it.
    //
    // References:
    // - ADR-1401 D12, its note of 2026-12-03: Ctrl-C ends the trial, and after `kept`, apply writes `/etc/vtium` and sends `installed`.
    #[test]
    fn a_signal_after_k_ends_nothing_and_the_mask_is_put_back() {
        for held_before in [false, true] {
            let mut mask = SigSet::empty();
            mask.add(nix::sys::signal::Signal::SIGTERM);
            if held_before {
                mask.thread_block().unwrap();
            } else {
                mask.thread_unblock().unwrap();
            }
            let (listen, _peer) = listen();
            assert!(term_held());
            term_here();
            drop(listen);
            assert_eq!(term_held(), held_before);
        }
        let mut mask = SigSet::empty();
        mask.add(nix::sys::signal::Signal::SIGTERM);
        mask.thread_unblock().unwrap();
    }

    // The candidate goes into a folder of its own in the VT's run
    // directory, mode 0755, each file mode 0644, and a file a crashed
    // trial left is gone; the folder goes when the trial ends.
    #[test]
    fn the_candidate_is_staged_alone_and_removed_after() {
        use std::os::unix::fs::PermissionsExt;
        let base = std::env::temp_dir().join(format!("vtium-trial-stage-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let vt = base.join("tty9");
        std::fs::create_dir_all(vt.join(FOLDER)).unwrap();
        std::fs::write(vt.join(FOLDER).join(BATCH), "left").unwrap();
        let staged = Staged::stage(&vt, &[(CONF, b"font-size=13\n")]).unwrap();
        let folder = vt.join(FOLDER);
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o7777;
        assert_eq!(mode(&folder), 0o755);
        assert_eq!(mode(&folder.join(CONF)), 0o644);
        assert!(!folder.join(BATCH).exists());
        assert_eq!(std::fs::read(folder.join(CONF)).unwrap(), b"font-size=13\n");
        staged.remove();
        assert!(!folder.exists());
        assert!(vt.exists());
        // a folder that others can write is refused
        std::fs::create_dir(&folder).unwrap();
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o777)).unwrap();
        assert!(Staged::stage(&vt, &[(CONF, b"x")]).is_err());
        std::fs::remove_dir_all(&base).unwrap();
    }
}
