//! One scan for the Fonts tab and the commands. Only the tab can take
//! back rows it has already shown. Commands collect one attempt before
//! they print anything or choose a face.
//!
//! References:
//! - ADR-1210 D5: every helper in a scan must give the same pair.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use vtium_font_helper::client::{self, Failure, Start};

use super::{DESCRIBED_PER_HELPER, Described, Helper};
use crate::found::cache::Cache;
use crate::specimen::PreviewError;
use crate::stamp::{self, Stamp};
use crate::words;

/// Which scan and which pass over its paths an answer belongs to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Attempt {
    scan: Stamp,
    restarted: bool,
}

/// One message from a scan. A reset withdraws every earlier row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Update {
    Reset(Attempt),
    Rows(Attempt, Vec<(PathBuf, Described)>),
}

impl Attempt {
    /// Only the first pass of this scan can be withdrawn.
    pub fn accepts_reset(self, next: Self) -> bool {
        self.scan == next.scan && !self.restarted && next.restarted
    }
}

/// All the paths to describe together, including any the cache might know.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scan {
    pub paths: Vec<PathBuf>,
    pub attempt: Attempt,
}

enum Stop {
    Changed,
    Failed(String),
}

impl Scan {
    pub fn new(paths: Vec<PathBuf>) -> Self {
        Self {
            paths,
            attempt: Attempt {
                scan: stamp::next(),
                restarted: false,
            },
        }
    }

    /// Show rows as they arrive, with one reset if the helper changes.
    pub fn show(self, helper: &Helper, file: Option<PathBuf>, mut send: impl FnMut(Update)) {
        let _ = self.run(helper, None, file, true, &mut send);
    }

    /// Keep the paths in order even when the cache answers some first.
    /// A command making a choice stops on a change or a failed start.
    pub(crate) fn collect(
        self,
        helper: &Helper,
        account: Option<(u32, u32)>,
        file: Option<PathBuf>,
        listing: bool,
    ) -> (Vec<Described>, Result<(), String>) {
        let mut rows = Vec::with_capacity(self.paths.len());
        let status = self.run(
            helper,
            account,
            file.clone(),
            listing,
            &mut |update| match update {
                Update::Reset(_) => rows.clear(),
                Update::Rows(_, batch) => rows.extend(batch),
            },
        );
        if file.is_some() {
            let order: std::collections::BTreeMap<_, _> = self
                .paths
                .iter()
                .enumerate()
                .map(|(i, path)| (path, i))
                .collect();
            rows.sort_by_key(|(path, _)| order.get(path).copied());
        }
        (rows.into_iter().map(|(_, d)| d).collect(), status)
    }

    fn run(
        &self,
        helper: &Helper,
        account: Option<(u32, u32)>,
        file: Option<PathBuf>,
        listing: bool,
        send: &mut dyn FnMut(Update),
    ) -> Result<(), String> {
        let mut attempt = self.attempt;
        loop {
            match self.pass(helper, account, file.clone(), attempt, send) {
                Ok(()) => return Ok(()),
                Err(Stop::Changed) if listing && !attempt.restarted => {
                    attempt.restarted = true;
                    send(Update::Reset(attempt));
                }
                Err(Stop::Changed) => return Err(words::HELPER_CHANGED.to_owned()),
                Err(Stop::Failed(why)) => return Err(why),
            }
        }
    }

    fn pass(
        &self,
        helper: &Helper,
        account: Option<(u32, u32)>,
        file: Option<PathBuf>,
        attempt: Attempt,
        send: &mut dyn FnMut(Update),
    ) -> Result<(), Stop> {
        let mut cache = file
            .filter(|_| !attempt.restarted)
            .map(Cache::open)
            .unwrap_or_default();
        let sorted = cache.sort(&self.paths);
        let mut rest = sorted.unknown.into_iter();
        let mut batch = sorted.known;
        if !batch.is_empty() && rest.len() > 0 {
            send(Update::Rows(attempt, std::mem::take(&mut batch)));
        }
        let mut sent = now();
        let mut unsaved = 0;
        let mut required = None;
        while rest.len() > 0 {
            let start = helper.descriptions(account, required);
            let changed = matches!(start, Ok(Start::Changed { .. }));
            let mut client = match start.and_then(|s| helper.started(s)) {
                Ok(client) => client,
                Err(error) => {
                    if changed && !attempt.restarted {
                        return Err(Stop::Changed);
                    }
                    let why = error.reason();
                    batch.extend(rest.map(|(path, _)| (path, Described::Unknown(why.clone()))));
                    send(Update::Rows(attempt, batch));
                    return Err(Stop::Failed(why));
                }
            };
            required = Some(client.pair());
            for _ in 0..DESCRIBED_PER_HELPER {
                let Some((path, stamp)) = rest.next() else {
                    break;
                };
                let answer = client.describe(&path);
                let finished = matches!(answer, Err(ref e) if !matches!(e,Failure::NotSent(_)));
                let described = match answer {
                    Ok(client::Described::Font(font)) => Described::Font(font),
                    Ok(client::Described::NotAFont(why)) => Described::NotAFont(why),
                    Err(Failure::NotSent(_)) => {
                        Described::Unknown(words::INVALID_REQUEST.to_owned())
                    }
                    Err(why) => Described::Unknown(PreviewError::from(why).reason()),
                };
                cache.put(&path, stamp, &described);
                batch.push((path, described));
                unsaved += 1;
                if rest.len() > 0 && unsaved == 512 {
                    let _ = cache.save();
                    unsaved = 0;
                }
                if rest.len() > 0
                    && (batch.len() >= 32
                        || now().duration_since(sent) >= Duration::from_millis(250))
                {
                    send(Update::Rows(attempt, std::mem::take(&mut batch)));
                    sent = now();
                }
                if finished {
                    break;
                }
            }
        }
        // A reader that has seen the last row may open the cache at once.
        let _ = cache.save();
        if !batch.is_empty() {
            send(Update::Rows(attempt, batch));
        }
        Ok(())
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "the scan sends pending descriptions every quarter second"
)]
fn now() -> Instant {
    Instant::now()
}
