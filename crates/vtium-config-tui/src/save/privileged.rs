//! The step that saves. It runs the same steps as `vtium config install`:
//! the check, the install bundle built from the draft and its base, `sudo
//! vtium-config apply DIR`, and the history of the file it replaces. For
//! the system's vtium.conf it first reads where vtium runs, as the user,
//! and hands back the question whether to start vtium where a head needs
//! it and to restart it where a change waits for a restart; the answer
//! goes into the install bundle. `apply` itself, as root, asks each running
//! vtium to reload, then enables, starts and restarts vtium as the answer
//! chose (vtium-config-core's `vts::after_apply`).
//!
//! The loop runs the step with the TUI on screen, its terminal raw, so
//! sudo cannot ask for a password there: sudo runs with `-n`, and where it
//! needs the password the step hands back [`Step::Password`] having saved
//! nothing. The loop then steps aside and runs the step again, on the
//! terminal in its line mode, where sudo asks. What the commands print
//! never reaches the terminal: it comes back in [`Saved::said`] for
//! Save's last screen. `apply` tries the install on a running vtium before
//! it writes, and says meanwhile which VT to switch to and how long is
//! left to press `k` there. So each line goes to a [`Watch`] as it comes,
//! which ends the command, and so the trial, with [`Go::Stop`]; and where
//! the TUI has stepped aside for the password, the lines `apply` prints
//! while its trial runs show on the terminal, and nothing else does.
//!
//! [`installed`] reads what is installed now, for the review. [`step`] and
//! [`read`] take a [`Session`], so a test runs them over a machine in a
//! folder of its own, with a runner of its own in place of sudo.
//!
//! [`step_logged`] hands each command to a [`Before`] first, exactly as it
//! runs it, once the install bundle the command names is built. A macro's
//! live run logs the command there, and a command that cannot be logged
//! does not run.
//!
//! References:
//! - ADR-1403 D8, "Save: the review, then sudo once": Save saves through
//!   the steps of `vtium config install`, and sudo asks once; its note of
//!   2026-11-28 on Save's last screen: the question before sudo, the
//!   answer in the bundle, the TUI stepping aside only for the password,
//!   and the output kept off the terminal.
//! - ADR-1201 D5: `vtium-config apply DIR` through sudo, the root side's
//!   check of the file again before it writes it, and the step after it
//!   on the VTs.
//! - ADR-1206 D2: the loop, not update, runs the privileged step.
//! - ADR-1208 D5, "A live run says what it does": each real command is
//!   logged before it runs, naming the bundle's folder, and a command
//!   that cannot be logged does not run.
//! - ADR-1401 D12, its note of 2026-12-03: `apply` says which VT to
//!   switch to and counts down, and Ctrl-C ends the trial, which installs
//!   nothing.

use std::ffi::OsString;
use std::io::Write;

use vtium_config_core::apply::Runner;
use vtium_config_core::document::{Installed, OnDisk};
use vtium_config_core::draft::{Accepts, After, Plan};
use vtium_config_core::drafts::{Over, Session, Unchanged, Unrouted};
use vtium_config_core::outcome::Fail;
use vtium_config_core::places::Paths;
use vtium_config_core::store::Store;
use vtium_config_core::vts::{self, Outcome, Question};

use super::{Changed, Saved, Step, words};

/// What a save hands each command before it runs it, as the command is
/// shown: `Err` says why the command must not run, and the save stops
/// there and fails with that reason.
pub type Before<'a> = &'a mut dyn FnMut(&str) -> Result<(), String>;

/// Whether the command a save runs goes on, as a [`Watch`] answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Go {
    /// The command goes on.
    On,
    /// The command ends: it gets SIGTERM, which `apply` takes as Ctrl-C,
    /// ending its trial with nothing installed.
    Stop,
}

/// What a save hands each line its commands print, as it comes, and
/// `None` at each [`TICK`] with no line, so the TUI goes on drawing while
/// `apply` waits.
pub type Watch<'a> = &'a mut dyn FnMut(Option<&str>) -> Go;

/// The longest a save waits for a command's next line before it hands
/// the watch `None`.
pub const TICK: std::time::Duration = std::time::Duration::from_millis(200);

/// The system's vtium.conf, where Save writes unless `--configdir` names
/// another directory; `Shared::installs` holds the file of the session.
pub const TARGET: &str = "/etc/vtium/vtium.conf";

/// What is installed now on this machine: vtium.conf and the font sets.
pub fn installed(paths: &Paths) -> Result<Installed, String> {
    let store = Store::system().map_err(|f| f.text().to_owned())?;
    read(&Session { store, paths })
}

/// What is installed now under `session`'s paths. It only reads: it
/// makes no draft and leaves the current one as it is.
pub fn read(session: &Session<'_>) -> Result<Installed, String> {
    OnDisk::installed(session).map_err(|f| f.text().to_owned())
}

/// Saves the configuration `name` on this machine. Where the terminal is
/// the TUI's, raw, sudo runs with `-n`, and a sudo that needs the password
/// hands back [`Step::Password`]; on the terminal the loop handed back, in
/// its line mode, sudo asks for the password there, and each line the
/// commands print shows there too. Each command goes to `before` first,
/// as [`step_logged`] says, and each line it prints to `watch`, as
/// `run_watched` says.
pub fn save(
    paths: &Paths,
    name: &str,
    plan: &Plan,
    before: Before<'_>,
    watch: Watch<'_>,
) -> Result<Saved, String> {
    let store = Store::system().map_err(|f| f.text().to_owned())?;
    let session = Session { store, paths };
    let asks = line_mode();
    let mut run =
        |argv: &[OsString]| run_watched(&crate::port::signals::released(argv), asks, watch);
    let sudo = if asks { Sudo::Asks } else { Sudo::Quiet };
    step_logged(&session, name, plan, sudo, &mut run, before)
}

/// sudo's option that has it fail where it would ask for a password.
const QUIET: &str = "-n";

/// How sudo runs in a save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sudo {
    /// sudo may ask for the password on the terminal.
    Asks,
    /// sudo runs with `-n`, because the terminal is the TUI's.
    Quiet,
}

/// Whether the terminal on standard input is in its line mode, as the
/// loop hands it back when it steps aside, so that sudo can read a
/// password there. The TUI holds it raw.
pub(crate) fn line_mode() -> bool {
    rustix::termios::tcgetattr(std::io::stdin())
        .is_ok_and(|t| t.local_modes.contains(rustix::termios::LocalModes::ICANON))
}

/// Whether what sudo printed says it needs a password, or another way to
/// tell who the person is, that `-n` forbade it to ask for: sudo's own
/// words, and those of sudo-rs and doas.
pub fn wants_password(said: &str) -> bool {
    said.lines().any(|l| {
        let l = l.to_ascii_lowercase();
        l.contains("a password is required") // not on screen: matched in what sudo printed
            || l.contains("authentication is required") // not on screen: matched in what sudo printed
            || l.contains("authentication required") // not on screen: matched in what sudo printed
    })
}

/// Runs `argv` as a child, with what it prints captured, never shown on
/// the terminal: whether it succeeded, and what it printed. Where `asks`
/// holds, its standard input is the terminal's, so sudo can ask there;
/// otherwise it reads nothing, since the TUI reads the terminal.
pub(crate) fn run_child(argv: &[OsString], asks: bool) -> std::io::Result<(bool, String)> {
    if asks {
        return vtium_config_core::drafts::run_child(argv);
    }
    let argv = vtium_config_core::host::argv(argv)?;
    let Some((program, args)) = argv.split_first() else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            words::NO_COMMAND,
        ));
    };
    let ran = std::process::Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()?;
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr)
    );
    Ok((ran.status.success(), said))
}

/// Runs `argv` as a child, as [`run_child`] does, and hands `watch` each
/// line it prints, on its standard output or its error output, as it
/// comes, and `None` after each [`TICK`] with no line. Where `asks` holds,
/// the lines `apply` prints while its trial runs, between `trial wait N`
/// and the trial's end, are written to the terminal as well, which the
/// TUI has handed back. Once `watch` answers [`Go::Stop`], the child gets SIGTERM, which
/// sudo passes on to the command it runs. The output ends where the
/// child has ended and a tick passes with no line. Says whether the child
/// succeeded, and what it printed.
pub(crate) fn run_watched(
    argv: &[OsString],
    asks: bool,
    watch: Watch<'_>,
) -> std::io::Result<(bool, String)> {
    use std::io::BufRead;
    use std::sync::mpsc::RecvTimeoutError;
    let argv = vtium_config_core::host::argv(argv)?;
    let Some((program, args)) = argv.split_first() else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            words::NO_COMMAND,
        ));
    };
    let (read, write) = std::io::pipe()?;
    let mut command = std::process::Command::new(program);
    command
        .args(args)
        .stdin(if asks {
            std::process::Stdio::inherit()
        } else {
            std::process::Stdio::null()
        })
        .stdout(write.try_clone()?)
        .stderr(write);
    let mut child = command.spawn()?;
    // the command holds the pipe's write ends, which must close for the
    // read to end once the child has
    drop(command);
    // the lines come from a thread of their own, so the wait for the next
    // one ends after a tick and the watch goes on drawing
    let (lines, came) = std::sync::mpsc::channel::<Vec<u8>>();
    let reader = std::thread::spawn(move || {
        let mut read = std::io::BufReader::new(read);
        loop {
            let mut line = Vec::new();
            match read.read_until(b'\n', &mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    if lines.send(line).is_err() {
                        break;
                    }
                }
            }
        }
    });
    let mut said = Vec::new();
    let mut stopped = false;
    // whether `apply`'s trial runs, so its words show where the TUI has
    // stepped aside
    let mut trying = false;
    loop {
        let go = match came.recv_timeout(TICK) {
            Ok(line) => {
                said.extend_from_slice(&line);
                let text = String::from_utf8_lossy(&line);
                let text = text.trim_end_matches(['\n', '\r']);
                match vtium_config_core::vts::Trial::parse(text) {
                    Some(trial) => trying = trial.running(),
                    None if asks && trying => {
                        let mut out = std::io::stdout();
                        let _ = out.write_all(&line);
                        let _ = out.flush();
                    }
                    None => {}
                }
                watch(Some(text))
            }
            // a tick with no line once the child has ended is the end of
            // what it printed, even where a process it started still holds
            // the pipe
            Err(RecvTimeoutError::Timeout) if child.try_wait()?.is_some() => break,
            Err(RecvTimeoutError::Timeout) => watch(None),
            Err(RecvTimeoutError::Disconnected) => break,
        };
        if go == Go::Stop && !stopped {
            stopped = true;
            let pid = rustix::process::Pid::from_child(&child);
            let _ = rustix::process::kill_process(pid, rustix::process::Signal::TERM);
        }
    }
    // the reader ends once the pipe closes, which a process the child
    // started may hold open past the child's end
    drop(reader);
    let status = child.wait()?;
    Ok((
        status.success(),
        String::from_utf8_lossy(&said).into_owned(),
    ))
}

/// The question Save asks before it saves the draft `name` through
/// `session`, read from `vtium console status` run through `run` as the
/// user, from the keys the draft changes, and from which running vtium
/// has a control socket: `None` where there is nothing to ask, because
/// the save does not write the system's files, writes only the batch,
/// which every running vtium reloads, finds nothing to start or restart,
/// or cannot read where vtium runs. The status command goes to `before`
/// first.
fn question(
    session: &Session<'_>,
    name: &str,
    text: &str,
    run: Runner<'_>,
    before: Before<'_>,
) -> Result<Option<Question>, String> {
    if session.via().is_none() || !restarts(session, name, text)? {
        return Ok(None);
    }
    let argv: Vec<OsString> = vec![
        session.paths.vtium.clone(),
        "console".into(),
        "status".into(),
    ];
    before(&vts::shown(&argv))?;
    let status = match run(&argv) {
        Ok((true, printed)) => vts::read_status(&printed),
        _ => None,
    };
    let installed = session
        .installed()
        .map_err(|f| f.text().to_owned())?
        .unwrap_or_default();
    let run_dir = vtium_config_core::places::run_dir();
    Ok(status
        .map(|status| vts::ahead(text, &installed, &status, run_dir.as_deref()))
        .filter(|q| !q.is_empty()))
}

/// Whether saving the draft `name`, `text`, writes something that may
/// call for a start or a restart: vtium.conf, a font set or a color
/// scheme.
fn restarts(session: &Session<'_>, name: &str, text: &str) -> Result<bool, String> {
    let fail = |f: vtium_config_core::outcome::Fail| f.text().to_owned();
    if session.installed().map_err(fail)?.as_deref() != Some(text) {
        return Ok(true);
    }
    let (frits, _) = session.frit_changes(name).map_err(fail)?;
    let schemes = session.scheme_changes(name).map_err(fail)?;
    Ok(!frits.is_empty() || !schemes.is_empty())
}

/// Saves the draft `name` through `session`, as [`step_logged`] does,
/// with sudo free to ask and nothing to hand each command to first.
pub fn step(
    session: &Session<'_>,
    name: &str,
    plan: &Plan,
    run: Runner<'_>,
) -> Result<Saved, String> {
    step_logged(session, name, plan, Sudo::Asks, run, &mut |_| Ok(()))
}

/// Saves the draft `name` through `session`. Where `plan.after` is
/// [`After::Caller`], the person has not answered the restart question:
/// for the system's file the step first reads where vtium runs, and
/// hands the question back with nothing saved where there is something
/// to start or restart. Otherwise it names the save and its first
/// command, then installs the draft as `vtium config install` does,
/// through `run`, with the answer in the install bundle, so the
/// privileged step takes the step on the VTs. With [`Sudo::Quiet`], sudo
/// runs with `-n`, and where it says it needs the password the step hands
/// back [`Step::Password`], having installed nothing. A yes to Save
/// anyway is `plan.accepts`.
///
/// Each command goes to `before` as it runs, once the install bundle it
/// names is built, and runs only once `before` lets it; run as root, the
/// step that writes the files goes to `before` first instead. Where
/// `before` refuses the first command, nothing is installed and the step
/// fails with the refusal's reason. Returns what is installed after the
/// save, everything the step printed, and what became of vtium on the
/// VTs, which it reads from what the privileged step printed. A save that
/// installed the files and then could not keep its records of them, such
/// as the file it replaced in History, went through all the same, and
/// hands back [`Step::Unrecorded`]. A save installs nothing and hands back
/// [`Step::Changed`] where the draft is no longer the text the review
/// showed, `plan.reviewed`, or where the installed file changed after the
/// review showed it, before the step or during its trial.
pub fn step_logged(
    session: &Session<'_>,
    name: &str,
    plan: &Plan,
    sudo: Sudo,
    run: Runner<'_>,
    before: Before<'_>,
) -> Result<Saved, String> {
    let text = session
        .store
        .read_draft(name)
        .map_err(|f| f.text().to_owned())?
        .unwrap_or_default();
    // only the text the review showed is installed: a draft a command
    // changed since goes back to the review
    if plan
        .reviewed
        .as_ref()
        .is_some_and(|reviewed| *reviewed != vtium_config_core::store::hash(text.as_bytes()))
    {
        return Ok(Saved {
            installed: read(session)?,
            said: String::new(),
            step: Step::Changed(Changed::Draft),
        });
    }
    // the question comes first, and nothing is saved until the person
    // answers it; with nothing to ask, the privileged step still enables
    // vtium on the VTs the heads name
    let after = match plan.after {
        After::Caller => match question(session, name, &text, run, before)? {
            Some(question) => {
                return Ok(Saved {
                    installed: read(session)?,
                    said: String::new(),
                    step: Step::Asks(question),
                });
            }
            None if session.via().is_some() => After::Enable,
            None => After::Caller,
        },
        after => after,
    };
    let mut out = Vec::new();
    let _ = writeln!(out, "{}", words::saving(name, &session.installed_path()));
    // the first command is the privileged step, which the output names
    // before what it prints
    let mut first = true;
    let shown = std::cell::RefCell::new(Vec::new());
    // why `before` refused the first command, which the step then fails
    // with in place of the install's own words for a command that did not
    // start
    let mut refused = None;
    // sudo, run with -n, said it needs the password
    let mut password = false;
    let mut named = |argv: &[OsString]| {
        // sudo runs with -n where the terminal is the TUI's, and `before`
        // sees the command as it runs
        let mut argv = argv.to_vec();
        let quiet = sudo == Sudo::Quiet && argv.first() == Some(&session.paths.sudo);
        if quiet {
            argv.insert(1, QUIET.into());
        }
        let command = vts::shown(&argv);
        if let Err(why) = before(&command) {
            if first {
                refused = Some(why.clone());
            }
            return Err(std::io::Error::other(why));
        }
        if first {
            first = false;
            let _ = writeln!(shown.borrow_mut(), "  {command}");
        }
        let ran = run(&argv);
        if quiet && let Ok((false, said)) = &ran {
            password = password || wants_password(said);
        }
        ran
    };
    let unrouted = match plan.accepts {
        Accepts::Nothing => Unrouted::Refuse,
        Accepts::NoRoute => Unrouted::Install,
        Accepts::Problems => Unrouted::Anyway,
    };
    let mut buffered = Buffered {
        shown: &shown,
        out: &mut out,
    };
    let installed = session.install_after(
        name,
        &text,
        Over::Refuse,
        Unchanged::Again,
        unrouted,
        after,
        &mut named,
        None,
        &mut buffered,
    );
    if let Some(why) = refused {
        return Err(why);
    }
    if password {
        return Ok(Saved {
            installed: read(session)?,
            said: String::new(),
            step: Step::Password,
        });
    }
    let mut said = String::from_utf8_lossy(&out).into_owned();
    let unrecorded = match installed {
        Ok(unrecorded) => unrecorded,
        // the installed file changed after the review showed it, before
        // the step or during its trial: nothing is installed, and the
        // review opens again against the file on disk
        Err(Fail::Changed(_)) => {
            return Ok(Saved {
                installed: read(session)?,
                said,
                step: Step::Changed(Changed::Disk),
            });
        }
        Err(f) => return Err(format!("{}\n{}", f.text(), said.trim_end())),
    };
    let outcome = match after {
        After::Caller => None,
        After::Enable | After::Restart => Outcome::read(&said, &text),
    };
    // the files are installed even where their records are not, so the
    // save went through, and what it could not record ends what it said
    let step = match unrecorded {
        None => Step::Done(outcome),
        Some(f) => {
            let why = f.text().to_owned();
            said.push_str(&why);
            said.push('\n');
            Step::Unrecorded { outcome, why }
        }
    };
    Ok(Saved {
        installed: read(session)?,
        said,
        step,
    })
}

/// A writer that writes first the lines the runner kept, the command the
/// save runs, so it shows before what the command prints.
struct Buffered<'a> {
    shown: &'a std::cell::RefCell<Vec<u8>>,
    out: &'a mut dyn Write,
}

impl Write for Buffered<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let shown = std::mem::take(&mut *self.shown.borrow_mut());
        self.out.write_all(&shown)?;
        self.out.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.out.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each line a command prints reaches the watch as it comes, a tick
    /// with none reaches it as `None`, and a stop ends the command, as
    /// Esc ends `apply`'s trial.
    #[test]
    #[expect(clippy::expect_used, reason = "a test fails by panicking")]
    fn the_watch_sees_each_line_as_it_comes_and_a_stop_ends_the_command() {
        let argv: Vec<OsString> = vec![
            "sh".into(),
            "-c".into(),
            "echo one; echo two >&2; sleep 30; echo three".into(),
        ];
        let mut seen = Vec::new();
        let mut watch = |line: Option<&str>| {
            seen.push(line.map(str::to_owned));
            if line.is_none() { Go::Stop } else { Go::On }
        };
        let (ok, said) = run_watched(&argv, false, &mut watch).expect("sh runs");
        assert!(!ok, "the stop ended it");
        assert_eq!(said, "one\ntwo\n");
        assert_eq!(
            seen.get(..3),
            Some(&[Some("one".to_owned()), Some("two".to_owned()), None][..])
        );
    }

    /// What Save runs without the terminal never reaches the host's
    /// systemctl in a test: the test build refuses it before it starts.
    #[test]
    fn a_test_build_s_save_runs_no_host_systemctl() {
        let argv = [OsString::from("/usr/bin/systemctl"), "--version".into()];
        for asks in [false, true] {
            let ran = run_child(&argv, asks);
            assert_eq!(
                ran.err().map(|e| e.kind()),
                Some(std::io::ErrorKind::PermissionDenied),
                "{asks}"
            );
        }
    }
}
