//! The line a live macro run writes before each real command: to the
//! system journal, through the journal's own socket, where the machine
//! has one, and to standard error where it has none.
//!
//! The journal takes one datagram for each entry on its native socket,
//! `/run/systemd/journal/socket`. The datagram holds one field a line,
//! `NAME=value`; a value that holds a newline is sent as the name, a
//! newline, its length as 8 bytes in little-endian order, the value and
//! a newline. The standard library's Unix datagram socket sends it, so
//! the writer needs no new dependency. When the socket is missing, or
//! the journal does not take the datagram, the line goes to standard
//! error. When standard error cannot take it either, the writer says so,
//! and the player then fails the step and does not run the command.
//!
//! References:
//! - ADR-1208 D5: one line for each real command, before it runs, to the
//!   system journal through the system's log socket, to standard error
//!   where there is no journal, and the step failing where the line can
//!   be written nowhere.
//! - ADR-1208 D10: a writer of vtium-config's own, with no new
//!   dependency.

use std::io::Write;
use std::os::unix::net::UnixDatagram;
use std::path::{Path, PathBuf};

use vtium_config_tui::player::Log;

use crate::words;

/// The journal's native socket on a machine that runs systemd's journal.
pub const SOCKET: &str = "/run/systemd/journal/socket";

/// The name the journal files the line under.
pub const IDENTIFIER: &str = "vtium-config";

/// The line's priority: notice, a normal event worth an administrator's
/// look.
const PRIORITY: &str = "5";

/// The writer of a live run's lines.
pub struct Journal {
    socket: PathBuf,
    err: Box<dyn Write>,
}

impl Journal {
    /// The machine's journal, with standard error where it has none. A
    /// test build sends to the socket where the test lays the machine out
    /// (`places::machine_file`), so a test's lines reach a sink the test
    /// owns, or its standard error, and never this machine's journal.
    pub fn system() -> Journal {
        let socket = vtium_config_core::places::machine_file(Path::new(SOCKET));
        Journal::new(&socket, Box::new(std::io::stderr()))
    }

    /// A writer to the journal socket at `socket`, with `err` where the
    /// socket is missing or does not take the line, as a test hands in a
    /// socket of its own and a buffer.
    pub fn new(socket: &Path, err: Box<dyn Write>) -> Journal {
        Journal {
            socket: socket.to_path_buf(),
            err,
        }
    }

    /// Sends `line` to the journal: `Err` when there is no socket or it
    /// does not take the datagram.
    fn journal(&self, line: &str) -> std::io::Result<()> {
        let sock = UnixDatagram::unbound()?;
        let datagram = entry(line);
        let sent = sock.send_to(&datagram, &self.socket)?;
        if sent == datagram.len() {
            Ok(())
        } else {
            Err(std::io::Error::other(words::JOURNAL_TOOK_PART))
        }
    }
}

impl Log for Journal {
    fn line(&mut self, line: &str) -> Result<(), String> {
        let journal = match self.journal(line) {
            Ok(()) => return Ok(()),
            Err(e) => e,
        };
        writeln!(self.err, "{}", words::says(line))
            .and_then(|()| self.err.flush())
            .map_err(|e| words::journal_and_stderr_refused(&self.socket, &journal, &e))
    }
}

/// The datagram of one journal entry that says `line`.
pub fn entry(line: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, value) in [
        ("MESSAGE", line),
        ("SYSLOG_IDENTIFIER", IDENTIFIER),
        ("PRIORITY", PRIORITY),
    ] {
        out.extend_from_slice(name.as_bytes());
        if value.contains('\n') {
            out.push(b'\n');
            let len = u64::try_from(value.len()).unwrap_or(u64::MAX);
            out.extend_from_slice(&len.to_le_bytes());
        } else {
            out.push(b'=');
        }
        out.extend_from_slice(value.as_bytes());
        out.push(b'\n');
    }
    out
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// A buffer that a test reads after the writer took it.
    #[derive(Clone, Default)]
    struct Shared(Arc<Mutex<Vec<u8>>>);

    impl Write for Shared {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl Shared {
        fn text(&self) -> String {
            String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
        }
    }

    /// Standard error that takes nothing.
    struct Closed;

    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "vtium-config-journal-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    const LINE: &str = "live macro cullet-11.vtmacro line 19 runs: sudo vtium-config apply /tmp/x";

    /// A stand-in journal socket gets one entry with the line, the name
    /// and the priority, and standard error gets nothing.
    #[test]
    fn the_line_goes_to_the_journal_socket_as_one_entry() {
        let d = dir("socket");
        let path = d.join("socket");
        let journal = UnixDatagram::bind(&path).unwrap();
        // a writer that sends nothing fails the test rather than hang it
        journal
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let err = Shared::default();
        let mut w = Journal::new(&path, Box::new(err.clone()));
        w.line(LINE).unwrap();
        let mut buf = vec![0; 4096];
        let n = journal.recv(&mut buf).unwrap();
        let got = String::from_utf8(buf.get(..n).unwrap().to_vec()).unwrap();
        assert_eq!(
            got,
            format!("MESSAGE={LINE}\nSYSLOG_IDENTIFIER=vtium-config\nPRIORITY=5\n")
        );
        assert_eq!(err.text(), "");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// With no journal socket, the line goes to standard error.
    #[test]
    fn with_no_journal_the_line_goes_to_standard_error() {
        let d = dir("none");
        let err = Shared::default();
        let mut w = Journal::new(&d.join("socket"), Box::new(err.clone()));
        w.line(LINE).unwrap();
        assert_eq!(err.text(), format!("{}\n", words::says(LINE)));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// With neither, the writer says why, so the command does not run.
    #[test]
    fn with_neither_the_line_is_refused() {
        let d = dir("neither");
        let mut w = Journal::new(&d.join("socket"), Box::new(Closed));
        let why = w.line(LINE).unwrap_err();
        let closed = std::io::Error::from(std::io::ErrorKind::BrokenPipe);
        assert!(
            why.ends_with(&format!(", and standard error cannot either ({closed})")),
            "{why}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A test build's journal is the socket where the test lays the
    /// machine out, never this machine's: the line reaches a socket the
    /// test owns. A test build takes the machine's root from the
    /// environment, so the test runs itself again in a child that has it
    /// set. The child checks where the writer sends before it sends, so a
    /// writer aimed at this machine's journal fails the test without
    /// writing to it.
    #[test]
    fn a_test_build_s_journal_is_the_test_s_own_socket() {
        use vtium_config_core::places::SYSTEM_ROOT;
        let Some(root) = std::env::var_os(SYSTEM_ROOT).map(PathBuf::from) else {
            let root = dir("machine");
            let exe = std::env::current_exe().unwrap();
            let test = concat!(
                module_path!(),
                "::a_test_build_s_journal_is_the_test_s_own_socket"
            );
            let test = test.split_once("::").map_or(test, |(_, t)| t);
            let out = std::process::Command::new(&exe)
                .args([test, "--exact"])
                .env(SYSTEM_ROOT, &root)
                .output()
                .unwrap();
            let said = String::from_utf8_lossy(&out.stdout);
            assert!(
                out.status.success() && said.contains("1 passed"),
                "{said}{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let _ = std::fs::remove_dir_all(&root);
            return;
        };
        let path = root.join(SOCKET.trim_start_matches('/'));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let journal = UnixDatagram::bind(&path).unwrap();
        // a writer that sends nothing fails the test rather than hang it
        journal
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let mut w = Journal::system();
        assert_eq!(w.socket, path);
        w.line(LINE).unwrap();
        let mut buf = vec![0; 4096];
        let n = journal.recv(&mut buf).unwrap();
        assert_eq!(buf.get(..n).unwrap(), entry(LINE));
    }

    /// A value with a newline goes in the protocol's form with a length,
    /// so it cannot start a field of its own.
    #[test]
    fn a_newline_in_the_line_cannot_start_a_field() {
        let e = entry("a\nPRIORITY=0");
        let mut want = b"MESSAGE\n".to_vec();
        want.extend_from_slice(&12u64.to_le_bytes());
        want.extend_from_slice(b"a\nPRIORITY=0\n");
        assert!(e.starts_with(&want), "{e:?}");
    }
}
