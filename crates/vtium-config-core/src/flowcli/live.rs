//! What each command that installs shows while `apply` runs: `install`
//! and `restore`, `install --overwrite`, the `--install` forms of the
//! commands that change a draft, and the batch's own ([`installing`]).
//! `apply` tries an install on a running vtium before it writes
//! `/etc/vtium`, and says meanwhile which VT to switch to and how many
//! seconds are left to press `k` there. So at a terminal, the command shows each line `apply`
//! prints as it prints it ([`run`]), and [`Unshown`] keeps the install
//! from printing those lines a second time once `apply` ends, when it
//! passes on all `apply` printed.
//!
//! A Ctrl-C at the terminal reaches the command as well as `apply`, which
//! ends the trial in order before `k` and goes on to its end after it. So
//! the command holds the signals that end it while each child runs
//! ([`Held`]), and once `apply` ends it reports how the install went and,
//! after `k`, keeps the install's records, History among them.
//!
//! References:
//! - ADR-1401 D12, its note of 2026-12-03: `apply` says "Switch to VT N" until vtium shows the trial, then counts down; Ctrl-C ends the trial, and after `kept`, apply writes `/etc/vtium`.

use std::cell::RefCell;
use std::ffi::OsString;
use std::io::{self, BufRead, Write};
use std::time::Duration;

use nix::sys::signal::SigSet;
use vtium_platform::calloop::EventLoop;
use vtium_platform::calloop::signals::{Signal, Signals};

/// Runs `argv` as [`crate::drafts::run_child`] runs it, its standard input
/// the terminal's, so sudo can ask for the password, and writes each line
/// the child prints, on its standard output or its error output, to
/// `live` as it comes, and to `shown`, with the signals that end the
/// command held while it runs ([`Held`]). Says whether it succeeded, and
/// what it printed.
pub(super) fn run(
    argv: &[OsString],
    live: &mut dyn Write,
    shown: &RefCell<Vec<u8>>,
) -> io::Result<(bool, String)> {
    let argv = crate::host::argv(argv)?;
    let Some((program, args)) = argv.split_first() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            crate::words::NO_INSTALL_COMMAND,
        ));
    };
    let (read, write) = io::pipe()?;
    let mut command = std::process::Command::new(program);
    command
        .args(args)
        .stdin(std::process::Stdio::inherit())
        .stdout(write.try_clone()?)
        .stderr(write);
    let mut child = command.spawn()?;
    let _held = Held::new(INSTALL_SIGNALS);
    // the command holds the pipe's write ends, which must close for the
    // read to end once the child has
    drop(command);
    let mut read = io::BufReader::new(read);
    let mut said = Vec::new();
    let mut line = Vec::new();
    loop {
        line.clear();
        if read.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        let _ = live.write_all(&line);
        let _ = live.flush();
        shown.borrow_mut().extend_from_slice(&line);
        said.extend_from_slice(&line);
    }
    let status = child.wait()?;
    Ok((
        status.success(),
        String::from_utf8_lossy(&said).into_owned(),
    ))
}

/// Runs `argv` as [`crate::drafts::run_child`] runs it, and hands back
/// what it printed once it ends, with the signals that end the command
/// held while it runs ([`Held`]).
fn run_unseen(argv: &[OsString]) -> io::Result<(bool, String)> {
    let argv = crate::host::argv(argv)?;
    let Some((program, args)) = argv.split_first() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            crate::words::NO_INSTALL_COMMAND,
        ));
    };
    let child = std::process::Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::inherit())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()?;
    let _held = Held::new(INSTALL_SIGNALS);
    let ran = child.wait_with_output()?;
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr)
    );
    Ok((ran.status.success(), said))
}

/// Runs `install`, an install that runs `apply`, with the runner each
/// command that installs passes it: at a terminal, where standard output
/// is one, [`run`], so the person reads each line `apply` prints as it
/// comes, "Switch to VT N" and the trial's outcome among them;
/// otherwise [`run_unseen`], which hands back what `apply`
/// printed once it ends. `out` is where the install writes.
///
/// References:
/// - ADR-1401 D12, its note of 2026-12-03: `apply` says "Switch to VT N" and waits until vtium shows the trial.
pub(crate) fn installing<T>(
    out: &mut dyn Write,
    install: impl FnOnce(crate::apply::Runner<'_>, &mut dyn Write) -> T,
) -> T {
    let mut stdout = io::stdout();
    let live = io::IsTerminal::is_terminal(&stdout).then_some(&mut stdout as &mut dyn Write);
    installing_to(live, out, install)
}

/// [`installing`], with `live` the terminal the lines `apply` prints go
/// to as they come, `None` where there is none.
fn installing_to<T>(
    live: Option<&mut dyn Write>,
    out: &mut dyn Write,
    install: impl FnOnce(crate::apply::Runner<'_>, &mut dyn Write) -> T,
) -> T {
    let Some(live) = live else {
        return install(&mut run_unseen, out);
    };
    let _ = out.flush();
    let shown = RefCell::new(Vec::new());
    let mut run = |argv: &[OsString]| run(argv, &mut *live, &shown);
    let mut out = Unshown { out, shown: &shown };
    install(&mut run, &mut out)
}

/// The signals an install holds while a child of the install runs:
/// SIGINT, SIGTERM and SIGHUP ([`Held`]).
const INSTALL_SIGNALS: &[Signal] = &[Signal::SIGINT, Signal::SIGTERM, Signal::SIGHUP];

/// The signals vtium-config holds while the person's editor runs: SIGINT
/// and SIGQUIT, the ones the keyboard sends, as a shell holds them while a
/// program it ran has the terminal ([`Held`]).
pub(super) const EDITOR_SIGNALS: &[Signal] = &[Signal::SIGINT, Signal::SIGQUIT];

/// The signals vtium-config holds back while the edit copy it gave the
/// person's editor exists: SIGTERM and SIGHUP, which end it, and which a
/// hangup of the terminal sends ([`Deferred`]).
pub(super) const COPY_SIGNALS: &[nix::sys::signal::Signal] = &[
    nix::sys::signal::Signal::SIGTERM,
    nix::sys::signal::Signal::SIGHUP,
];

/// Signals blocked in this thread until it is dropped, when one that came
/// meanwhile acts as it would have: the command holds back
/// [`COPY_SIGNALS`] while the edit copy exists, so a SIGTERM or a SIGHUP
/// ends it only once the copy is removed. It blocks them once the editor
/// has started, since a child inherits the signals its parent blocks, and
/// the editor must hear them itself. Where they cannot be blocked, the
/// command runs all the same, as it did before it blocked them.
pub(super) struct Deferred {
    /// The thread's signal mask before it blocked the signals.
    before: SigSet,
}

impl Deferred {
    /// Blocks `signals` in this thread until it is dropped.
    pub(super) fn new(signals: &[nix::sys::signal::Signal]) -> Option<Deferred> {
        let mut blocked = SigSet::empty();
        for signal in signals {
            blocked.add(*signal);
        }
        let before = blocked
            .thread_swap_mask(nix::sys::signal::SigmaskHow::SIG_BLOCK)
            .ok()?;
        Some(Deferred { before })
    }
}

impl Drop for Deferred {
    fn drop(&mut self) {
        let _ = self.before.thread_set_mask();
    }
}

/// Signals held in this thread while a child runs, so that a Ctrl-C at
/// the terminal, which reaches vtium-config as well as the child, does not
/// end vtium-config while the child goes on. While a child of the install
/// runs, it holds [`INSTALL_SIGNALS`]: `apply` hears the signal itself,
/// and before `k` it ends the trial and fails, and after `k` it writes the
/// files and takes the step on the VTs all the same. Either way the
/// command then reports what `apply` did, and after `k` keeps the
/// install's records. While the person's editor runs, it holds
/// [`EDITOR_SIGNALS`], and once the editor exits the command checks what
/// it left. When it is dropped, it takes each of the held signals that
/// came, which nothing then acts on, as `apply` takes those that come
/// after `k`, and puts back the thread's mask as it was. It holds them
/// once the child has started, since a child inherits the signals its
/// parent holds, and the child must hear the Ctrl-C itself.
///
/// Where the signals cannot be held, the child runs all the same, as it
/// did before the command held them.
///
/// References:
/// - ADR-1401 D12, its note of 2026-12-03: Ctrl-C ends the trial, and after `kept`, apply writes `/etc/vtium` and sends `installed`.
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 19: `e` runs the person's editor, and vtium-config checks the file again when the editor exits.
pub(super) struct Held {
    /// `None` only while it is dropped.
    events: Option<EventLoop<'static, ()>>,
    /// The thread's signal mask before it held the signals.
    before: SigSet,
}

impl Held {
    /// Holds `signals` in this thread until it is dropped.
    pub(super) fn new(signals: &[Signal]) -> Option<Held> {
        let before = SigSet::thread_get_mask().ok()?;
        let events: EventLoop<'static, ()> = EventLoop::try_new().ok()?;
        let signals = Signals::new(signals).ok()?;
        let held = Held {
            events: Some(events),
            before,
        };
        held.events
            .as_ref()?
            .handle()
            .insert_source(signals, |_, _, _| {})
            .ok()?;
        Some(held)
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Some(mut events) = self.events.take() {
            let _ = events.dispatch(Some(Duration::ZERO), &mut ());
            // calloop takes the signals out of the mask as it drops them
            drop(events);
        }
        let _ = self.before.thread_set_mask();
    }
}

/// A writer that passes on to `out` everything but what [`run`] already
/// showed, which `shown` holds: the install passes on all `apply` printed
/// once `apply` ends, and the person saw those lines as they came.
pub(super) struct Unshown<'a> {
    pub(super) out: &'a mut dyn Write,
    pub(super) shown: &'a RefCell<Vec<u8>>,
}

impl Write for Unshown<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut shown = self.shown.borrow_mut();
        let same = shown.iter().zip(buf).take_while(|(a, b)| a == b).count();
        if same < buf.len() {
            // what is written now was not shown: nothing after it was either
            shown.clear();
            self.out.write_all(buf.get(same..).unwrap_or_default())?;
        } else {
            shown.drain(..same);
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    // At a terminal, the install's runner shows each line apply prints
    // as it comes, and the install's copy of those lines once apply ended
    // is not shown again; with no terminal, the lines come back only once
    // apply ends, in what the install writes.
    //
    // References:
    // - ADR-1401 D12, its note of 2026-12-03: `apply` says "Switch to VT N" and waits until vtium shows the trial.
    #[test]
    fn an_install_at_a_terminal_shows_apply_s_lines_as_they_come() {
        let apply = |run: crate::apply::Runner<'_>, out: &mut dyn Write| {
            let (ok, said) = run(&["sh".into(), "-c".into(), "echo trial wait 3".into()]).unwrap();
            let _ = write!(out, "{said}");
            let _ = writeln!(out, "done");
            ok
        };
        let (mut live, mut out) = (Vec::new(), Vec::new());
        assert!(installing_to(Some(&mut live), &mut out, apply));
        assert_eq!(String::from_utf8_lossy(&live), "trial wait 3\n");
        assert_eq!(String::from_utf8_lossy(&out), "done\n");
        let mut out = Vec::new();
        assert!(installing_to(None, &mut out, apply));
        assert_eq!(String::from_utf8_lossy(&out), "trial wait 3\ndone\n");
    }

    /// A terminal that, as it shows the line `trial kept`, gets SIGINT,
    /// sent to this thread alone, as a Ctrl-C at the terminal reaches the
    /// command while `apply` runs after `k`.
    struct CtrlCAfterK(Vec<u8>);

    impl Write for CtrlCAfterK {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if buf.starts_with(b"trial kept") {
                use nix::sys::pthread::{pthread_kill, pthread_self};
                pthread_kill(pthread_self(), nix::sys::signal::Signal::SIGINT).unwrap();
            }
            self.0.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// Whether SIGINT is in this thread's signal mask.
    fn int_held() -> bool {
        nix::sys::signal::SigSet::thread_get_mask()
            .unwrap()
            .contains(nix::sys::signal::Signal::SIGINT)
    }

    // A Ctrl-C at the terminal after k reaches the command as well as
    // apply. The command holds it while apply runs, so it does not die of
    // it: once apply ends, the install goes on to keep its records, as
    // History, and the signal ends nothing. The thread's mask is as it was
    // before: SIGINT not held where it was not, held where it was. apply
    // starts with no signal the command held for it, so it hears the
    // Ctrl-C itself.
    //
    // References:
    // - ADR-1401 D12, its note of 2026-12-03: Ctrl-C ends the trial, and after `kept`, apply writes `/etc/vtium` and sends `installed`.
    #[test]
    fn a_ctrl_c_while_apply_runs_does_not_end_the_install() {
        use nix::sys::signal::{SigSet, Signal};
        let apply = |run: crate::apply::Runner<'_>, out: &mut dyn Write| {
            // the child prints its own mask of held signals. It is awk, not
            // a shell: dash, Ubuntu's sh, empties the mask it starts with,
            // where bash, Arch's, keeps it
            let argv = [
                "awk".into(),
                concat!(
                    r#"BEGIN { print "trial kept 3"; fflush(); "#,
                    r#"while ((getline l < "/proc/self/status") > 0) if (l ~ /^SigBlk/) print l; "#,
                    r#"print "installed" }"#
                )
                .into(),
            ];
            let (ok, said) = run(&argv).unwrap();
            let _ = write!(out, "{said}");
            let _ = writeln!(out, "History keeps the file it replaced.");
            ok
        };
        for held_before in [false, true] {
            let mut mask = SigSet::empty();
            mask.add(Signal::SIGINT);
            if held_before {
                mask.thread_block().unwrap();
            } else {
                mask.thread_unblock().unwrap();
            }
            let (mut live, mut out) = (CtrlCAfterK(Vec::new()), Vec::new());
            assert!(installing_to(Some(&mut live), &mut out, apply));
            // the child holds only what the caller held: SIGINT is 0x2 there
            let blk = if held_before { 2 } else { 0 };
            assert_eq!(
                String::from_utf8_lossy(&live.0),
                format!("trial kept 3\nSigBlk:\t{blk:016x}\ninstalled\n")
            );
            assert_eq!(
                String::from_utf8_lossy(&out),
                "History keeps the file it replaced.\n"
            );
            assert_eq!(int_held(), held_before);
        }
        let mut mask = SigSet::empty();
        mask.add(Signal::SIGINT);
        mask.thread_unblock().unwrap();
    }

    // Away from a terminal, the child also starts with no signal held, so
    // apply hears a Ctrl-C itself, and its outputs come back once it ends,
    // its standard output first; the thread's mask is as it was.
    #[test]
    fn away_from_a_terminal_apply_starts_with_no_signal_held() {
        let before = nix::sys::signal::SigSet::thread_get_mask().unwrap();
        // awk, which keeps the mask it starts with, as the test above says
        let argv = [
            "awk".into(),
            concat!(
                r#"BEGIN { print "held" > "/dev/stderr"; "#,
                r#"while ((getline l < "/proc/self/status") > 0) if (l ~ /^SigBlk/) print l }"#
            )
            .into(),
        ];
        let (ok, said) = run_unseen(&argv).unwrap();
        assert!(ok);
        assert_eq!(said, "SigBlk:\t0000000000000000\nheld\n");
        assert_eq!(nix::sys::signal::SigSet::thread_get_mask().unwrap(), before);
    }

    // Each line the child prints reaches the person as it comes, both its
    // outputs, and the install's later copy of those lines is not printed
    // again, while what the install says itself is.
    #[test]
    fn what_apply_prints_is_shown_once_as_it_comes() {
        let shown = RefCell::new(Vec::new());
        let mut live = Vec::new();
        let (ok, said) = run(
            &["sh".into(), "-c".into(), "echo one; echo two >&2".into()],
            &mut live,
            &shown,
        )
        .unwrap();
        assert!(ok);
        assert_eq!(said, "one\ntwo\n");
        assert_eq!(live, b"one\ntwo\n");
        let mut out = Vec::new();
        let mut unshown = Unshown {
            out: &mut out,
            shown: &shown,
        };
        writeln!(unshown, "one").unwrap();
        write!(unshown, "two\nInstalled.\n").unwrap();
        writeln!(unshown, "one").unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "Installed.\none\n");
    }
}
