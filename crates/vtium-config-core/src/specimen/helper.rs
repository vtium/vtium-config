//! Start the font helper for previews and sources. Only file descriptions
//! still use the pipes below.
//!
//! References:
//! - ADR-1210 D2 to D4: agree on the protocol before asking for a preview.
//! - ADR-1201 D4: the glyph engine runs in the helper the console starts.
//! - ADR-1200 D15: the helper runs as `nobody` when its caller runs as root.
//! - ADR-1202 D14: the ask for superscripts and subscripts, and how each was made.

use std::ffi::OsString;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use crate::serve::FRAME_BYTES_MAX;
use crate::words;
use vtium_font::Cell;
use vtium_font_helper::client::{self, CellAnswer, Client, Failure, Start};

use super::HELPER_WAIT;

/// How to start the font helper the console starts, `vtium-font-helper`:
/// its program, and the options that name where it finds sources, as the
/// command line named them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Helper {
    pub program: PathBuf,
    pub options: Vec<OsString>,
}

impl Helper {
    /// The helper at `program`, finding sources where the build says.
    pub fn at(program: impl Into<PathBuf>) -> Helper {
        Helper {
            program: program.into(),
            options: Vec::new(),
        }
    }
}

/// One frame the helper sent.
type Frame = (u32, Vec<u8>);

/// One frame from the helper's output: its kind and its payload, at most
/// `FRAME_BYTES_MAX` bytes, or why the helper sent none.
pub(crate) fn frame(from: &mut dyn Read) -> Result<Frame, String> {
    let mut head = [0u8; 8];
    from.read_exact(&mut head)
        .map_err(|_| crate::words::HELPER_STOPPED.to_owned())?;
    let (kind, len) = head.split_at(4);
    let kind = u32::from_le_bytes(kind.try_into().unwrap_or_default());
    let len = u32::from_le_bytes(len.try_into().unwrap_or_default());
    if len > FRAME_BYTES_MAX {
        return Err(crate::words::HELPER_SENT_TOO_MUCH.to_owned());
    }
    let mut payload = vec![0u8; usize::try_from(len).unwrap_or(0)];
    from.read_exact(&mut payload)
        .map_err(|_| crate::words::HELPER_CUT_SHORT.to_owned())?;
    Ok((kind, payload))
}

/// Starts a font helper as `account`, when one is given, as the
/// console runs the helper as `nobody` when it runs as root. std drops the
/// supplementary groups before it sets the uid, but goes on when the
/// kernel refuses that, so the helper's ids are read back from its
/// `/proc/<pid>/status` once it runs, and a helper that holds any id
/// besides `account`'s is ended and refused.
pub(crate) fn start_as(
    helper: &Helper,
    account: Option<(u32, u32)>,
) -> Result<(Child, ChildStdin, ChildStdout), String> {
    use std::os::unix::process::CommandExt;
    let cannot = |e| crate::words::cannot_start_helper(helper.program.display(), e);
    let mut command =
        Command::new(crate::host::program(helper.program.as_os_str()).map_err(cannot)?);
    if let Some((uid, gid)) = account {
        command.uid(uid).gid(gid);
    }
    let mut child = command
        .args(&helper.options)
        .env_clear()
        .current_dir("/")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(cannot)?;
    if let Some(account) = account {
        let held = std::fs::read_to_string(format!("/proc/{}/status", child.id()))
            .map_err(crate::words::helper_ids_unreadable)
            .and_then(|status| holds_account(&status, account));
        if let Err(why) = held {
            let _ = child.kill();
            let _ = child.wait();
            return Err(why);
        }
    }
    match (child.stdin.take(), child.stdout.take()) {
        (Some(i), Some(o)) => Ok((child, i, o)),
        _ => {
            let _ = child.kill();
            let _ = child.wait();
            Err(crate::words::HELPER_UNREACHABLE.to_owned())
        }
    }
}

/// Whether `status`, a helper's `/proc/<pid>/status`, shows it holding
/// `(uid, gid)` alone: each of its four uids `uid`, each of its four gids
/// `gid`, and no supplementary group. Says why not.
pub(super) fn holds_account(status: &str, (uid, gid): (u32, u32)) -> Result<(), String> {
    let ids = |key: &str| -> Result<Vec<u32>, String> {
        let line = status
            .lines()
            .find_map(|l| l.strip_prefix(key))
            .ok_or_else(|| crate::words::helper_status_lacks(key))?;
        line.split_whitespace()
            .map(|id| {
                id.parse()
                    .map_err(|_| crate::words::helper_status_unreadable(key))
            })
            .collect()
    };
    let (uids, gids, groups) = (ids("Uid:")?, ids("Gid:")?, ids("Groups:")?);
    if uids.len() != 4 || uids.iter().any(|&u| u != uid) {
        return Err(crate::words::helper_uids(&uids, uid));
    }
    if gids.len() != 4 || gids.iter().any(|&g| g != gid) {
        return Err(crate::words::helper_gids(&gids, gid));
    }
    if !groups.is_empty() {
        return Err(crate::words::helper_groups(&groups, uid));
    }
    Ok(())
}

/// Only a mismatched greeting or the helper's own refusal rules out
/// the session. A timeout or a broken connection can clear on the next try.
#[derive(Debug)]
pub enum PreviewError {
    Unavailable(String),
    Other(String),
}

impl From<String> for PreviewError {
    fn from(why: String) -> Self {
        Self::Other(why)
    }
}

impl PreviewError {
    pub(crate) fn reason(self) -> String {
        match self {
            Self::Other(why) | Self::Unavailable(why) => why,
        }
    }
}

pub(super) fn failure(why: Failure) -> String {
    match why {
        Failure::Deadline => words::HELPER_TOO_SLOW.to_owned(),
        Failure::Ended | Failure::Finished => words::HELPER_STOPPED.to_owned(),
        Failure::Malformed => words::HELPER_UNEXPECTED.to_owned(),
        Failure::Limit => words::HELPER_SENT_TOO_MUCH.to_owned(),
        Failure::Helper(reason) => words::helper_failed(reason),
        Failure::NotSent(_) => words::INVALID_PREVIEW.to_owned(),
        Failure::Account | Failure::Io(_) | Failure::InvalidTimeout => {
            words::HELPER_UNREACHABLE.to_owned()
        }
    }
}

impl From<Failure> for PreviewError {
    fn from(why: Failure) -> Self {
        Self::Other(failure(why))
    }
}

impl Helper {
    /// One child and one time budget for a preview or a sources query.
    pub(super) fn client(&self) -> Result<Client, PreviewError> {
        let program = crate::host::program(self.program.as_os_str()).map_err(|e| {
            PreviewError::Other(words::cannot_start_helper(self.program.display(), e))
        })?;
        let mut helper = client::Helper::at(program);
        helper.options.clone_from(&self.options);
        helper.limits.total = Some(HELPER_WAIT);
        self.started(helper.start(None))
    }

    fn started(&self, start: Start) -> Result<Client, PreviewError> {
        let why = match start {
            Start::Ready(client) => return Ok(client),
            Start::AnotherProtocol {
                expected, actual, ..
            } => if actual > expected {
                words::NEWER_VTIUM
            } else {
                words::OLDER_VTIUM
            }
            .to_owned(),
            Start::OlderOrFailed { reason } => words::older_helper(&reason),
            Start::Unavailable(Failure::Io(kind)) => {
                return Err(PreviewError::Other(words::cannot_start_helper(
                    self.program.display(),
                    kind,
                )));
            }
            Start::Unavailable(why) => return Err(why.into()),
            // A preview asks for no particular description revision.
            Start::Changed { .. } => {
                return Err(PreviewError::Other(words::HELPER_UNEXPECTED.to_owned()));
            }
        };
        Err(PreviewError::Unavailable(why))
    }
}

/// The preview uses a half-width cell when the helper finds no text
/// font or no fixed strike. Only those two answers allow the fallback.
pub(super) fn ask_cell(
    client: &mut Client,
    frit: &client::FritText,
    height: u32,
) -> Result<(Cell, u32, bool), Failure> {
    Ok(match client.cell(frit, height)? {
        CellAnswer::Bitmap(cell) => (cell, height, true),
        CellAnswer::Outline(cell) => (cell, cell.height, false),
        CellAnswer::NoOwnCell(_) | CellAnswer::NoTextFont(_) => (
            Cell {
                width: (height / 2).max(1),
                height,
            },
            height,
            false,
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Protocol one has no earlier number. Exercise both directions
    // with valid greeting outcomes, without reserving zero for a test.
    #[test]
    fn the_package_with_the_smaller_number_needs_the_upgrade() {
        for (expected, actual, message) in [(2, 1, words::OLDER_VTIUM), (1, 2, words::NEWER_VTIUM)]
        {
            let start = Start::AnotherProtocol {
                expected,
                actual,
                version: "v".into(),
            };
            let result = Helper::at("unused").started(start);
            assert!(
                matches!(result, Err(PreviewError::Unavailable(ref why)) if why==message),
                "{result:?}"
            );
        }
    }

    #[test]
    fn a_failed_start_without_a_greeting_allows_another_try() {
        for why in [
            Failure::Deadline,
            Failure::Ended,
            Failure::Malformed,
            Failure::Io(std::io::ErrorKind::NotFound),
        ] {
            let result = Helper::at("unused").started(Start::Unavailable(why));
            assert!(matches!(result, Err(PreviewError::Other(_))), "{result:?}");
        }
    }

    /// A test never starts the host's vtium-config as the font helper:
    /// the test build refuses it before it starts.
    #[test]
    fn a_test_build_starts_no_host_helper() {
        let helper = Helper::at("/usr/bin/vtium-config");
        assert!(
            matches!(helper.client(), Err(PreviewError::Other(why)) if why.contains("never runs the host's"))
        );
        let started = start_as(&helper, None);
        let why = started.err().unwrap_or_default();
        assert!(why.contains("never runs the host's"), "{why}");
    }
}
