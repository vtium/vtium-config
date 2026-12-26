//! What the font helper says of a frit's sources: the sources this
//! machine lacks or refuses, the fonts that differ from what their sources
//! need, and the warnings of the frit's text.
//!
//! References:
//! - ADR-1204 D7: what vtium-config reports of each font a set needs.
//! - ADR-1205 D4: vtium draws only from the active fonts, and the console names them to each font helper.

use std::io::Write;
use std::sync::mpsc;

use vtium_font::Cell;

use crate::needs::Differs;
use crate::serve::{
    DrawsNothing, FRAME_DRAWS_NOTHING, FRAME_FAILED, FRAME_SANDBOX, FRAME_SOURCES, FRAME_WARNING,
    FritText, LeftOut, SOURCES, ServeRequest,
};

use super::helper::{frame, send, send_or_failure, start, text, with_helper};
use super::{HELPER_WAIT, Helper};

pub(super) fn request(frit: &FritText) -> ServeRequest {
    ServeRequest {
        cluster_width: Default::default(),
        kind: SOURCES,
        frit: frit.clone(),
        cell: Cell {
            width: 0,
            height: 0,
        },
        band: vtium_font::spacing::Band::NONE,
        style: vtium_font::Style::default(),
        script: vtium_font::Script::Baseline,
        doubled: None,
        codepoints: Vec::new(),
        clusters: Vec::new(),
        held: Vec::new(),
        console: None,
    }
}

/// What the helper said of one frit's sources.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sources {
    /// The helper read the frit: the sources it left out, which this
    /// machine lacks or refuses, none when it has them all.
    LeftOut(Vec<LeftOut>),
    /// The helper read the frit and found no source of it it can draw from,
    /// or the frit cannot be read: why, and the sources it left out, which
    /// are none when the frit cannot be read.
    DrawsNothing(String, Vec<LeftOut>),
    /// No answer came for the frit: the helper did not start, failed, or
    /// stalled before it answered; why. Nothing is known of its sources.
    Unknown(String),
}

/// The sources each of `frits` lacks or refuses, as [`found_of`] asks
/// the helper at `helper` for them, with the helper reading the font files
/// through `active`, the active fonts that the console names to its own
/// helpers, where it is given. A font file that `active` does not list is
/// then left out as the console leaves it out: missing, with the path and
/// why.
///
/// References:
/// - ADR-1205 D4: vtium draws only from the active fonts, and the console
///   names them to each font helper.
pub fn sources_through(
    helper: &Helper,
    active: Option<&crate::serve::ActiveAsk>,
    frits: Vec<FritText>,
) -> Vec<Sources> {
    found_through(helper, active, frits)
        .into_iter()
        .map(|found| found.sources)
        .collect()
}

/// What the helper said of one frit's sources, with what it found of each
/// font the frit needs ([`found_of`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// Whether the frit draws, and from which sources.
    pub sources: Sources,
    /// Every source the helper left out, which this machine lacks or
    /// refuses, also when the frit has no source left and draws nothing.
    pub left_out: Vec<LeftOut>,
    /// The fonts that differ from what their sources need.
    pub differs: Vec<Differs>,
}

/// What the helper said of each of `frits`, as [`sources_through`] asks it, with
/// every source left out, also of a frit that draws nothing because no
/// source of it is on this machine, and the fonts that differ from what
/// their sources need: a font that lacks a character its `check=` names,
/// which is also among the sources left out, a font of a lower version than
/// its `version=`, and a file whose SHA-256 is not its `sha256=`.
///
/// Each frit is asked of a helper of its own, under a wait of its own. A
/// helper keeps the fonts of every frit it has read until it exits, under
/// its memory limit, so one helper that read the whole catalog ran out of
/// memory and aborted, and the frits after that point got no answer. Once
/// a helper gives no answer, the frits not yet asked are unknown for the
/// same reason, so a helper that never answers costs one wait, not one for
/// each frit.
///
/// References:
/// - ADR-1204 D7: what vtium-config reports of each font a set needs,
///   whether or not the set has a font left.
pub fn found_of(helper: &Helper, frits: Vec<FritText>) -> Vec<Found> {
    found_through(helper, None, frits)
}

/// [`found_of`], through the active fonts `active` where it is given, as
/// [`sources_through`] says.
fn found_through(
    helper: &Helper,
    active: Option<&crate::serve::ActiveAsk>,
    frits: Vec<FritText>,
) -> Vec<Found> {
    let mut answers: Vec<Found> = Vec::with_capacity(frits.len());
    for frit in frits {
        let unanswered = answers.last().and_then(|last| match &last.sources {
            Sources::Unknown(why) => Some(why.clone()),
            _ => None,
        });
        match unanswered {
            Some(why) => answers.push(Found {
                sources: Sources::Unknown(why),
                left_out: Vec::new(),
                differs: Vec::new(),
            }),
            None => answers.extend(found_in_one(helper, active, vec![frit])),
        }
    }
    answers
}

/// What one helper said of each of `frits`, every request written before
/// the answers are read, under one wait ([`found_of`]).
fn found_in_one(
    helper: &Helper,
    active: Option<&crate::serve::ActiveAsk>,
    frits: Vec<FritText>,
) -> Vec<Found> {
    let count = frits.len();
    let mut answers = Vec::with_capacity(count);
    let active = active.map(crate::serve::ActiveAsk::encode);
    let session = start(helper).map(|(child, mut stdin, mut stdout)| {
        let (arrived, answer) = mpsc::channel();
        std::thread::spawn(move || {
            // A helper that fails as it starts sends its failed frame and
            // may close its end before every request is written. The
            // answers it sent are still read, and its failed frame is the
            // reason; the write's own error is the reason only when the
            // helper sent none.
            let mut unsent = None;
            // the active fonts go first, as the console sends them first
            if let Some(bytes) = &active
                && let Err(e) = stdin.write_all(bytes).and_then(|()| stdin.flush())
            {
                unsent = Some(crate::words::helper_failed_to_write(e));
            }
            for frit in frits.iter().filter(|_| unsent.is_none()) {
                if let Err(why) = send(&mut stdin, &request(frit)) {
                    unsent = Some(why);
                    break;
                }
            }
            for _ in 0..frits.len() {
                let found = loop {
                    match frame(&mut stdout) {
                        Ok((FRAME_SOURCES, payload)) => {
                            let answer = text(&payload);
                            let left_out: Vec<LeftOut> =
                                answer.lines().filter_map(LeftOut::parse).collect();
                            // a frit with no source left says so in a line
                            // of its own, before the sources it lacks
                            let sources = match DrawsNothing::parse(&answer) {
                                Some(why) => Sources::DrawsNothing(why, left_out.clone()),
                                None => Sources::LeftOut(left_out.clone()),
                            };
                            break Ok(Found {
                                sources,
                                left_out,
                                differs: answer.lines().filter_map(Differs::parse).collect(),
                            });
                        }
                        Ok((FRAME_DRAWS_NOTHING, payload)) => {
                            break Ok(Found {
                                sources: Sources::DrawsNothing(text(&payload), Vec::new()),
                                left_out: Vec::new(),
                                differs: Vec::new(),
                            });
                        }
                        Ok((FRAME_FAILED, payload)) => {
                            break Err(crate::words::helper_failed(text(&payload)));
                        }
                        // a warning a frit's text gave comes before its
                        // answer, and the sandbox's report before the
                        // first; any other kind answers no sources query,
                        // and taking the next frame as this frit's answer
                        // would give each later frit the one before's
                        Ok((FRAME_WARNING | FRAME_SANDBOX, _)) => {}
                        Ok(_) => {
                            break Err(crate::words::HELPER_UNEXPECTED.to_owned());
                        }
                        Err(why) => break Err(unsent.clone().unwrap_or(why)),
                    }
                };
                let failed = found.is_err();
                if arrived.send(found).is_err() || failed {
                    return;
                }
            }
        });
        (child, answer)
    });
    let why = match session {
        Ok((mut child, answer)) => {
            let why = loop {
                if answers.len() >= count {
                    break String::new();
                }
                match answer.recv_timeout(HELPER_WAIT) {
                    Ok(Ok(found)) => answers.push(found),
                    Ok(Err(why)) => break why,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        break crate::words::HELPER_TOO_SLOW.to_owned();
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => {
                        break crate::words::HELPER_STOPPED.to_owned();
                    }
                }
            };
            let _ = child.kill();
            let _ = child.wait();
            why
        }
        Err(why) => why,
    };
    while answers.len() < count {
        answers.push(Found {
            sources: Sources::Unknown(why.clone()),
            left_out: Vec::new(),
            differs: Vec::new(),
        });
    }
    answers
}

/// The warnings the helper at `helper` sends as it answers a sources
/// query about `frit`: the warnings of its text and of its sources, and the
/// notes on its `script-source=` lines (ADR-1202 D12), each naming the
/// frit by its name and the line.
pub fn warnings_of(helper: &Helper, frit: &FritText) -> Result<Vec<String>, String> {
    let frit = frit.clone();

    with_helper(helper, move |stdin, stdout| {
        send_or_failure(stdin, stdout, &request(&frit))?;
        let mut warnings = Vec::new();
        loop {
            match frame(stdout)? {
                (FRAME_WARNING, payload) => warnings.push(text(&payload)),
                // the sandbox's report, before the helper's first answer
                (FRAME_SANDBOX, _) => {}
                (FRAME_SOURCES | FRAME_DRAWS_NOTHING, _) => return Ok(warnings),
                (FRAME_FAILED, payload) => {
                    return Err(crate::words::helper_failed(text(&payload)));
                }
                _ => return Err(crate::words::HELPER_UNEXPECTED.to_owned()),
            }
        }
    })
}
