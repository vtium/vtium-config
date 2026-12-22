//! Read the first frame from a private terminal without waiting a whole cycle.

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::{Mode, OFlags, open};
use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{Winsize, tcsetwinsize};
use std::process::{Command, Stdio};
use vtium_spectrum::Grid;

#[test]
fn play_starts_at_the_first_frame_of_the_first_page() {
    let master = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC).unwrap();
    grantpt(&master).unwrap();
    unlockpt(&master).unwrap();
    let name = ptsname(&master, Vec::new()).unwrap();
    let slave = open(
        name.as_c_str(),
        OFlags::RDWR | OFlags::NOCTTY | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .unwrap();
    tcsetwinsize(
        &slave,
        Winsize {
            ws_col: 80,
            ws_row: 25,
            ws_xpixel: 0,
            ws_ypixel: 0,
        },
    )
    .unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_vtium-spectrum"))
        .args(["play", "80"])
        .env("TERM_PROGRAM", "vtium")
        .env_remove("NO_COLOR")
        .stdout(Stdio::from(slave))
        .spawn()
        .unwrap();
    let first = Grid::Compact.frame(0, false);
    let mut bytes = vec![0; first.len()];
    let mut left = bytes.as_mut_slice();
    while !left.is_empty() {
        let mut fds = [PollFd::new(&master, PollFlags::IN)];
        let timeout = Timespec {
            tv_sec: 5,
            tv_nsec: 0,
        };
        if poll(&mut fds, Some(&timeout)).unwrap() == 0 {
            break;
        }
        match rustix::io::read(&master, &mut *left) {
            Ok(0) | Err(_) => break,
            Ok(n) => left = &mut left[n..],
        }
    }
    let _ = child.kill();
    child.wait().unwrap();
    assert!(bytes == first, "play skips the opening frame");
}
