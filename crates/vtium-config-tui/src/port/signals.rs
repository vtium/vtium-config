//! The programs the TUI runs while it steps aside, such as sudo for Save
//! and the person's editor, start with no signal held.
//!
//! The loop holds the signals that end, stop or resize the TUI, and reads
//! them from a signalfd, so none of them can end the TUI while it holds
//! the terminal. A child inherits the signals its parent holds, and a
//! child that holds SIGINT ignores the Ctrl-C typed at sudo's password
//! prompt. So the binary names itself as the launcher ([`launch_through`]),
//! and each program the TUI runs starts as the binary with [`UNBLOCK_ARG`]
//! and its own words ([`released`]). That step, [`run_with_signals`],
//! releases the signals in the child alone and then replaces itself with
//! the program.
//!
//! References:
//! - ADR-1201 D7: the signals are held and read in the loop.
//! - ADR-1201 D5: sudo asks for the password on the terminal itself.

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::OnceLock;

use vtium_platform::calloop::signals::Signals;
use vtium_platform::event_loop::Signal;

/// The word that makes vtium-config release the signals it inherited held
/// and run the words after it in its place.
pub const UNBLOCK_ARG: &str = "--run-with-signals";

/// The signals the loop holds, which [`super::tty::Tty`] reads.
pub const HELD: [Signal; 6] = [
    Signal::SIGTERM,
    Signal::SIGINT,
    Signal::SIGQUIT,
    Signal::SIGHUP,
    Signal::SIGWINCH,
    Signal::SIGTTOU,
];

/// Holds the signals the loop reads, [`HELD`], in the calling thread, as
/// the loop holds them in its own, until the value returned is dropped.
///
/// The kernel hands a signal sent to the process to one of its threads
/// that does not hold it. A thread that started before the loop held its
/// signals, and still runs, takes them there instead of the loop's
/// signalfd: SIGWINCH, which does nothing by default, is lost, so the TUI
/// never learns the terminal's new size, and SIGTERM ends the process
/// with the terminal still raw. Such a thread calls this before anything
/// else and keeps the value while it runs. A thread started once the loop
/// holds the signals starts with them held, as its parent thread holds
/// them.
///
/// References:
/// - ADR-1201 D7: the signals are held and read in the loop.
pub fn hold() -> std::io::Result<Signals> {
    Signals::new(&HELD).map_err(|e| std::io::Error::other(e.to_string()))
}

/// The binary that releases the signals, once the binary names it.
static LAUNCHER: OnceLock<PathBuf> = OnceLock::new();

/// Names `binary` as the program that releases the signals: each program
/// the TUI runs while it steps aside starts through it. A process that
/// names none, such as a test, runs each program directly.
pub fn launch_through(binary: PathBuf) {
    let _ = LAUNCHER.set(binary);
}

/// The words that run `argv` with the signals released: the launcher,
/// [`UNBLOCK_ARG`] and `argv`, or `argv` itself where no launcher is named,
/// and as root, whose vtium-config refuses [`UNBLOCK_ARG`] and runs no
/// sudo: there `argv` runs with the signals held, as `apply`, the one
/// program root runs, reads them while its trial runs.
pub fn released(argv: &[OsString]) -> Vec<OsString> {
    let launcher = LAUNCHER
        .get()
        .filter(|_| !rustix::process::geteuid().is_root());
    match launcher {
        Some(binary) => std::iter::once(binary.clone().into_os_string())
            .chain(std::iter::once(OsString::from(UNBLOCK_ARG)))
            .chain(argv.iter().cloned())
            .collect(),
        None => argv.to_vec(),
    }
}

/// [`UNBLOCK_ARG`]'s side: releases the signals a process inherited held
/// from the TUI, then replaces itself with `argv`. Returns only when
/// `argv` could not run: 2 for no program, 127 for one that cannot run.
pub fn run_with_signals(argv: &[OsString]) -> u8 {
    use std::os::unix::process::CommandExt;
    // dropping a signal source releases the signals it holds
    drop(Signals::new(&HELD));
    let argv = match vtium_config_core::host::argv(argv) {
        Ok(argv) => argv,
        Err(why) => {
            let program = argv
                .first()
                .map(|p| p.to_string_lossy())
                .unwrap_or_default();
            eprintln!("{}", super::words::cannot_run(&program, &why));
            return 127;
        }
    };
    let Some((program, args)) = argv.split_first() else {
        return 2;
    };
    let why = std::process::Command::new(program).args(args).exec();
    eprintln!(
        "{}",
        super::words::cannot_run(&program.to_string_lossy(), &why)
    );
    127
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With no launcher named, a program runs as it is; the binary's
    /// launcher is tested where the binary runs, in vtium-config's pty
    /// tests, which read the signals sudo holds.
    #[test]
    fn with_no_launcher_the_words_are_the_program_s_own() {
        let argv = [OsString::from("sudo"), OsString::from("true")];
        assert_eq!(released(&argv), argv);
    }
}
