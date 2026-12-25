//! Start the font helper through the client and turn failures into the
//! words a preview, a sources query or a scan shows.
//!
//! References:
//! - ADR-1210 D2 to D4: agree on the protocol before asking for a preview.
//! - ADR-1201 D4: the glyph engine runs in the helper the console starts.
//! - ADR-1200 D15: the helper runs as `nobody` when its caller runs as root.
//! - ADR-1202 D14: the ask for superscripts and subscripts, and how each was made.

use std::ffi::OsString;
use std::path::PathBuf;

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

/// Only a mismatched greeting or the helper's own refusal rules out
/// the session. A timeout or a broken connection can clear on the next try.
#[derive(Clone, Debug, PartialEq, Eq)]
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
        Failure::Account => words::HELPER_ACCOUNT.to_owned(),
        Failure::Io(std::io::ErrorKind::BrokenPipe) => words::HELPER_STOPPED.to_owned(),
        Failure::Io(_) | Failure::InvalidTimeout => words::HELPER_UNREACHABLE.to_owned(),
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
        self.started(self.open(None, Some(HELPER_WAIT), None)?)
    }

    /// A scan gives each description a wait of its own. A later helper
    /// must match the first one before it can see any paths.
    pub(crate) fn descriptions(
        &self,
        account: Option<(u32, u32)>,
        required: Option<client::Pair>,
    ) -> Result<Start, PreviewError> {
        self.open(account, None, required)
    }

    fn open(
        &self,
        account: Option<(u32, u32)>,
        total: Option<std::time::Duration>,
        required: Option<client::Pair>,
    ) -> Result<Start, PreviewError> {
        let program = crate::host::program(self.program.as_os_str()).map_err(|e| {
            PreviewError::Other(words::cannot_start_helper(self.program.display(), e))
        })?;
        let mut helper = client::Helper::at(program);
        helper.options.clone_from(&self.options);
        helper.account = account;
        helper.limits.start = HELPER_WAIT;
        helper.limits.answer = HELPER_WAIT;
        helper.limits.total = total;
        Ok(helper.start(required))
    }

    pub(crate) fn started(&self, start: Start) -> Result<Client, PreviewError> {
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
            Start::Changed { .. } => {
                return Err(PreviewError::Other(words::HELPER_CHANGED.to_owned()));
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
        let started = helper.descriptions(None, None);
        let why = started.err().map(PreviewError::reason).unwrap_or_default();
        assert!(why.contains("never runs the host's"), "{why}");
    }
}
