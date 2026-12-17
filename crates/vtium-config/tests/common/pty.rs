//! A terminal of the tests' own: [`run`] starts vtium-config's binary with
//! a pty's slave as its standard input and error output, and as its
//! standard output too unless the test sends that to a pipe, so a test can
//! play the questions a command asks only at a terminal.

// Two test crates, tests/apply.rs and tests/flow.rs, include this file,
// and each uses only part of it.
#![allow(dead_code)]

use std::process::{Command, Stdio};

/// Where the binary's standard output goes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Stdout {
    /// The pty, as when a person runs the command at a terminal.
    Terminal,
    /// A pipe, as when a person sends the output to a file.
    Pipe,
}

/// What a run on the pty left.
pub struct Ran {
    /// The exit status, or -1 where a signal ended the binary.
    pub status: i32,
    /// Every byte the binary wrote to the pty, the typed answers' echo
    /// among them, with each `\r\n` read as `\n`.
    pub terminal: String,
    /// What the binary wrote to its standard output where that is a pipe;
    /// empty where it is the pty.
    pub stdout: String,
}

/// Runs `c` on a pty, after typing `typed` on it, with its standard output
/// where `stdout` says, and gives what the run left.
pub fn run(mut c: Command, typed: &str, stdout: Stdout) -> Ran {
    use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
    use std::io::{Read, Write};
    use std::os::unix::fs::OpenOptionsExt;
    let master =
        openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC).expect("a pty");
    grantpt(&master).expect("grantpt");
    unlockpt(&master).expect("unlockpt");
    let name = ptsname(&master, Vec::new()).expect("ptsname");
    let slave = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(rustix::fs::OFlags::NOCTTY.bits() as i32)
        .open(name.to_str().expect("a path"))
        .expect("the slave");
    let mut master = std::fs::File::from(master);
    master.write_all(typed.as_bytes()).expect("the answers");
    c.stdin(slave.try_clone().expect("dup"));
    match stdout {
        Stdout::Terminal => c.stdout(slave.try_clone().expect("dup")),
        Stdout::Pipe => c.stdout(Stdio::piped()),
    };
    c.stderr(slave);
    let mut child = c.spawn().expect("the binary runs");
    drop(c);
    // the binary's output goes from a thread of its own, so a full pty
    // never stops it; the read ends once no slave is left open
    let reader = std::thread::spawn(move || {
        let mut out = Vec::new();
        let mut buf = [0u8; 4096];
        while let Ok(n) = master.read(&mut buf) {
            if n == 0 {
                break;
            }
            out.extend_from_slice(&buf[..n]);
        }
        out
    });
    let mut piped = String::new();
    if let Some(mut out) = child.stdout.take() {
        out.read_to_string(&mut piped).expect("its output");
    }
    let status = child.wait().expect("it ends");
    let terminal = reader.join().expect("the output");
    Ran {
        status: status.code().unwrap_or(-1),
        terminal: String::from_utf8_lossy(&terminal).replace("\r\n", "\n"),
        stdout: piped,
    }
}
