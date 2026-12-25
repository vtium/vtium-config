//! What the font helper says of a frit's sources: the sources this
//! machine lacks or refuses, the fonts that differ from what their sources
//! need, and the warnings of the frit's text.
//!
//! References:
//! - ADR-1210 D3 and D4: ask the client for sources and keep failed queries unknown.
//! - ADR-1204 D7: what vtium-config reports of each font a set needs.
//! - ADR-1205 D4: vtium draws only from the active fonts, and the console names them to each font helper.

use vtium_font_helper::client::{self, Failure, FritText};
use vtium_settings::batch::Batch;

use crate::needs::Differs;
use crate::serve::LeftOut;

use super::Helper;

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
    active: Option<&Batch>,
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
fn found_through(helper: &Helper, active: Option<&Batch>, frits: Vec<FritText>) -> Vec<Found> {
    let mut stopped: Option<String> = None;
    frits
        .into_iter()
        .map(|frit| {
            let answer = match &stopped {
                Some(why) => Err(why.clone()),
                None => match query(helper, active, &frit) {
                    Ok(answer) => Ok(answer),
                    Err(QueryError::Refused) => Err(crate::words::INVALID_REQUEST.to_owned()),
                    Err(QueryError::Stopped(why)) => {
                        stopped = Some(why.clone());
                        Err(why)
                    }
                },
            };
            match answer {
                Ok(answer) => {
                    let left_out = answer.left_out;
                    let sources = match answer.draws_nothing {
                        Some(why) => Sources::DrawsNothing(why, left_out.clone()),
                        None => Sources::LeftOut(left_out.clone()),
                    };
                    Found {
                        sources,
                        left_out,
                        differs: answer.differs,
                    }
                }
                Err(why) => Found {
                    sources: Sources::Unknown(why),
                    left_out: Vec::new(),
                    differs: Vec::new(),
                },
            }
        })
        .collect()
}

/// A request refused before sending it concerns only this font set.
enum QueryError {
    Refused,
    Stopped(String),
}

/// The installed batch belongs to root, as it does for the console.
fn query(
    helper: &Helper,
    active: Option<&Batch>,
    frit: &FritText,
) -> Result<client::Sources, QueryError> {
    let mut client = helper
        .client()
        .map_err(|why| QueryError::Stopped(why.reason()))?;
    client
        .sources(frit, active.map(|batch| (0, batch)))
        .map_err(|why| match why {
            Failure::NotSent(_) => QueryError::Refused,
            why => QueryError::Stopped(super::helper::failure(why)),
        })
}

/// The warnings the helper at `helper` sends as it answers a sources
/// query about `frit`: the warnings of its text and of its sources, and the
/// notes on its `script-source=` lines (ADR-1202 D12), each naming the
/// frit by its name and the line.
pub fn warnings_of(helper: &Helper, frit: &FritText) -> Result<Vec<String>, String> {
    query(helper, None, frit)
        .map(|answer| answer.warnings)
        .map_err(|e| match e {
            QueryError::Refused => crate::words::INVALID_REQUEST.to_owned(),
            QueryError::Stopped(why) => why,
        })
}
