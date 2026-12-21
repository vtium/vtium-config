//! Play once on a confirmed vtium console. The CLI always prints the
//! static banner afterwards, even if the preview cannot start.
//!
//! References:
//! - ADR-1526 D6: the About preview and its static fallback.
//! - ADR-1407 D5: the terminal probe runs before the preview.

use nix::sys::signal::SigSet;
use nix::sys::signalfd::SignalFd;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::{Mode, OFlags, open};
use rustix::termios::{tcgetpgrp, tcgetwinsize};
use std::fs::File;
use std::io::{self, Write};
use std::os::fd::AsFd;
use std::time::{Duration, Instant};
use vtium_config_terminal::query::SCREEN_MODES;
use vtium_config_terminal::raw::{Raw, Timed, ask, deadline};
use vtium_spectrum::{FRAMES, Grid, PAGES};

pub(crate) fn preview(out: &mut dyn Write) {
    if std::env::var("TERM_PROGRAM").as_deref() == Ok("vtium")
        && std::env::var_os("NO_COLOR").is_none()
    {
        let mut pending: &[u8] = &[];
        let _ = out.flush().and_then(|()| play(&mut pending));
        // Raw has released the terminal. If the output queue stayed full,
        // send the rest of the cleanup on the same stream as the banner.
        let _ = out.write_all(pending);
    }
}

struct Screen<'a> {
    tty: &'a File,
    pending: &'a mut &'static [u8],
}

impl Drop for Screen<'_> {
    fn drop(&mut self) {
        // A stopped reader can leave the queue full even during cleanup.
        // Never let a blocked write prevent Raw from restoring input.
        let _ = send_remaining(self.tty, None, self.pending);
    }
}

fn send(tty: &File, signals: &SignalFd, mut bytes: &[u8]) -> io::Result<()> {
    send_remaining(tty, Some(signals), &mut bytes)
}

// A frame can exceed the tty queue. Wait for room only while the
// reader keeps up and no signal is waiting for Raw to unblock it.
#[expect(
    clippy::disallowed_methods,
    reason = "A stalled display must not hold the terminal in raw mode."
)]
fn send_remaining(mut tty: &File, signals: Option<&SignalFd>, bytes: &mut &[u8]) -> io::Result<()> {
    let until = deadline();
    while !bytes.is_empty() {
        match tty.write(bytes) {
            Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(n) => *bytes = bytes.get(n..).unwrap_or_default(),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                let output = PollFd::new(&tty, PollFlags::OUT);
                let left = until.saturating_duration_since(Instant::now());
                let timeout = Timespec::try_from(left).map_err(|_| io::ErrorKind::InvalidInput)?;
                if left.is_zero() {
                    return Err(io::ErrorKind::TimedOut.into());
                }
                let ready = if let Some(signals) = signals {
                    let mut fds = [output, PollFd::new(signals, PollFlags::IN)];
                    poll(&mut fds, Some(&timeout))?;
                    let [output, signal] = fds;
                    if !signal.revents().is_empty() {
                        return Err(io::ErrorKind::Interrupted.into());
                    }
                    output
                } else {
                    // Cleanup gets one bounded chance even when a
                    // signal has already stopped playback.
                    let mut fds = [output];
                    poll(&mut fds, Some(&timeout))?;
                    let [output] = fds;
                    output
                };
                if ready.revents() != PollFlags::OUT {
                    return Err(io::ErrorKind::TimedOut.into());
                }
            }
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

fn grid() -> io::Result<Option<Grid>> {
    let size = tcgetwinsize(io::stdout())?;
    Ok([Grid::Large, Grid::Compact].into_iter().find(|grid| {
        let (cols, rows) = grid.size();
        usize::from(size.ws_col) >= cols && usize::from(size.ws_row) >= rows
    }))
}

#[expect(
    clippy::disallowed_methods,
    reason = "The CLI paces an optional preview."
)]
fn play(pending: &mut &'static [u8]) -> io::Result<()> {
    let Some(chosen) = grid()? else { return Ok(()) };
    // The probe already checked stdout. Only read keys on the same
    // foreground terminal, leaving any earlier input for the shell.
    if tcgetpgrp(io::stdin())? != rustix::process::getpgrp() {
        return Ok(());
    }
    // Open a separate description so nonblocking writes never change
    // the flags on the descriptors inherited from the shell.
    let tty = File::from(open(
        "/dev/tty",
        OFlags::RDWR | OFlags::CLOEXEC | OFlags::NONBLOCK | OFlags::NOCTTY,
        Mode::empty(),
    )?);
    let mut raw = Raw::new(&tty)?;
    if raw.typed_ahead() {
        return Ok(());
    }
    // Entering 1049 clears the alternate screen even when already active.
    // Check visibility too so playback leaves saved mode 25 untouched.
    let until = deadline();
    let answers = ask(&mut Timed::new(tty.as_fd(), until), SCREEN_MODES, until)?;
    let visible = match (answers.attributes, answers.modes.as_slice()) {
        (Some(_), [(1049, 2), (25, 1)]) => true,
        (Some(_), [(1049, 2), (25, 2)]) => false,
        _ => return Ok(()),
    };
    // Wake for signals held by Raw without consuming them. The guards
    // restore the screen and input mode before Raw unblocks the signals.
    let signals = SignalFd::new(&SigSet::thread_get_mask()?)?;
    *pending = if visible {
        b"\x1b[0m\x1b[?25h\x1b[?1049l"
    } else {
        b"\x1b[0m\x1b[?1049l"
    };
    let _screen = Screen { tty: &tty, pending };
    send(&tty, &signals, b"\x1b[?1049h")?;
    if visible {
        send(&tty, &signals, b"\x1b[?25l")?;
    }
    for tick in 0..FRAMES * PAGES {
        let start = Instant::now();
        if grid()? != Some(chosen) {
            break;
        }
        send(&tty, &signals, &chosen.frame(tick, false))?;
        let mut fds = [
            PollFd::new(&tty, PollFlags::IN),
            PollFd::new(&signals, PollFlags::IN),
        ];
        let left = Duration::from_millis(80).saturating_sub(start.elapsed());
        let timeout = Timespec::try_from(left).map_err(|_| io::ErrorKind::InvalidInput)?;
        if poll(&mut fds, Some(&timeout))? != 0 {
            break;
        }
    }
    Ok(())
}
