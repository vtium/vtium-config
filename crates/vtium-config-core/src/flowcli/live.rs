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
//! References:
//! - ADR-1401 D12, its note of 2026-12-03: `apply` says "Switch to VT N" until vtium shows the trial, then counts down.

use std::cell::RefCell;
use std::ffi::OsString;
use std::io::{self, BufRead, Write};

/// Runs `argv` as [`crate::drafts::run_child`] runs it, its standard input
/// the terminal's, so sudo can ask for the password, and writes each line
/// the child prints, on its standard output or its error output, to
/// `live` as it comes, and to `shown`. Says whether it succeeded, and what
/// it printed.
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

/// Runs `install`, an install that runs `apply`, with the runner each
/// command that installs passes it: at a terminal, where standard output
/// is one, [`run`], so the person reads each line `apply` prints as it
/// comes, "Switch to VT N" and the seconds left to press `k` among them;
/// otherwise [`crate::drafts::run_child`], which hands back what `apply`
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
        return install(&mut crate::drafts::run_child, out);
    };
    let _ = out.flush();
    let shown = RefCell::new(Vec::new());
    let mut run = |argv: &[OsString]| run(argv, &mut *live, &shown);
    let mut out = Unshown { out, shown: &shown };
    install(&mut run, &mut out)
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
