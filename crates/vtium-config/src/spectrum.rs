//! Play once on a confirmed vtium console. The CLI always prints the
//! static banner afterwards, even if the preview cannot start.
//!
//! References:
//! - ADR-1526 D6: the About preview and its static fallback.
//! - ADR-1407 D5: the terminal probe runs before the preview.

use nix::sys::signal::SigSet;
use nix::sys::signalfd::SignalFd;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::termios::{tcgetpgrp, tcgetwinsize};
use std::fs::File;
use std::io::{self, Write};
use std::os::fd::AsFd;
use std::time::{Duration, Instant};
use vtium_config_terminal::raw::Raw;
use vtium_spectrum::{FRAMES, Grid, PAGES};

pub(crate) fn preview(out: &mut dyn Write) {
    if std::env::var("TERM_PROGRAM").as_deref() == Ok("vtium")
        && std::env::var_os("NO_COLOR").is_none()
    {
        let _ = play(out);
    }
}

struct Screen<'a>(&'a mut dyn Write);

impl Drop for Screen<'_> {
    fn drop(&mut self) {
        let _ = self.0.write_all(b"\x1b[0m\x1b[?25r\x1b[?1049l");
        let _ = self.0.flush();
    }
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
fn play(out: &mut dyn Write) -> io::Result<()> {
    let Some(chosen) = grid()? else { return Ok(()) };
    // The probe already checked stdout. Only read keys on the same
    // foreground terminal, leaving any earlier input for the shell.
    let input = File::from(io::stdin().as_fd().try_clone_to_owned()?);
    if tcgetpgrp(&input)? != rustix::process::getpgrp() {
        return Ok(());
    }
    let mut raw = Raw::new(&input)?;
    if raw.typed_ahead() {
        return Ok(());
    }
    // Wake for signals held by Raw without consuming them. The guards
    // restore the screen and input mode before Raw unblocks the signals.
    let signals = SignalFd::new(&SigSet::thread_get_mask()?)?;
    let screen = Screen(out);
    screen.0.write_all(b"\x1b[?1049h\x1b[?25s\x1b[?25l")?;
    for tick in 0..FRAMES * PAGES {
        let start = Instant::now();
        if grid()? != Some(chosen) {
            break;
        }
        screen.0.write_all(&chosen.frame(tick, false))?;
        screen.0.flush()?;
        let mut fds = [
            PollFd::new(&input, PollFlags::IN),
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
