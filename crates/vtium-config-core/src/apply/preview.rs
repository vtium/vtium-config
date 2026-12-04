//! The preview of a path from the Flow tab: the draft that asks root to
//! show the configuration with a path applied on a running vtium, and how
//! the preview ended, read back from what `apply` printed.
//!
//! The draft is the one a save writes ([`super::write_draft`]) for the
//! configuration with the path applied, with the manifest line `preview`
//! last. `apply` checks it as it checks any draft, stages its vtium.conf
//! and batch file as a trial's candidate, puts the files it adds in place,
//! and sends `preview` in place of `trial`. vtium applies the candidate,
//! counts down 10 s, and always goes back. `apply` writes nothing under
//! `/etc`, takes back the files it added, and prints `preview wait N`,
//! then one of `preview kept N`, `preview reverted N`, `preview closed N`,
//! `preview stopped N`, `preview older N`, `preview refused N ANSWER`, or
//! `preview none` where no vtium with a control socket runs.
//!
//! References:
//! - ADR-1401 D12, "A preview is a trial that always goes back": vtium-config stages the draft with the path applied, sends `preview`, and keeps the path only on `ok`.
//! - ADR-1403 D7, "A complete path can be previewed first": `k` on the console keeps the path, as `a` would add it.

use std::io::Write;
use std::path::PathBuf;

use vtium_settings::control::Answer;

use crate::drafts::{Over, Session};

use super::trial::PREVIEW_LINE;
use super::words;

/// How a preview ended, as `apply` printed it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Previewed {
    /// `k` was pressed on VT N during the preview: the path is kept.
    Kept(u16),
    /// Another key, or none, ended the preview on VT N.
    Reverted(u16),
    /// The connection to the vtium on VT N closed during the preview.
    Closed(u16),
    /// Ctrl-C, or a signal that ends `apply`, stopped the preview on VT N.
    Stopped(u16),
    /// The vtium on VT N does not know the preview.
    Older(u16),
    /// The vtium on VT N refused the preview with the answer.
    Refused(u16, Answer),
    /// No vtium with a control socket runs.
    Nothing,
}

impl Previewed {
    /// The end of a preview that one line of `apply`'s output names,
    /// `None` for a line that is no preview's end.
    fn parse(line: &str) -> Option<Previewed> {
        let mut words = line.trim_end().splitn(4, ' ');
        if words.next() != Some(PREVIEW_LINE) {
            return None;
        }
        let step = words.next()?;
        if step == "none" {
            return Some(Previewed::Nothing);
        }
        let vt = words.next()?.parse::<u16>().ok()?;
        Some(match (step, words.next()) {
            ("kept", None) => Previewed::Kept(vt),
            ("reverted", None) => Previewed::Reverted(vt),
            ("closed", None) => Previewed::Closed(vt),
            ("stopped", None) => Previewed::Stopped(vt),
            ("older", None) => Previewed::Older(vt),
            ("refused", Some(answer)) => Previewed::Refused(vt, Answer::parse(answer)),
            _ => return None,
        })
    }

    /// How the preview that `said`, everything `apply` printed, names
    /// ended: its last end. `None` where `said` names none, as when
    /// `apply` refused the draft before it asked a vtium.
    pub fn read(said: &str) -> Option<Previewed> {
        said.lines().rev().find_map(Previewed::parse)
    }

    /// Whether `k` kept the path.
    pub fn kept(&self) -> bool {
        matches!(self, Previewed::Kept(_))
    }

    /// The sentence `apply` printed for this end, so vtium-config says
    /// the same words.
    pub fn sentence(&self) -> String {
        match self {
            Previewed::Kept(vt) => words::preview_kept(*vt),
            Previewed::Reverted(vt) => words::preview_reverted(*vt),
            Previewed::Closed(vt) => words::preview_closed(*vt),
            Previewed::Stopped(vt) => words::preview_stopped(*vt),
            Previewed::Older(vt) => words::preview_older(*vt),
            Previewed::Refused(vt, answer) => crate::words::trial_said(*vt, answer),
            Previewed::Nothing => words::PREVIEW_NO_CONSOLE.to_owned(),
        }
    }
}

/// The plan of the configuration `name` with `text` as its vtium.conf, the
/// draft's text with the path applied: what a save of it would install.
/// The configuration's font sets, color schemes and batch file come from
/// the draft as it stands. A draft made before the installed file changed
/// is previewed all the same, since a preview writes nothing; one the
/// check refuses is not. `Err` says why there is nothing to preview.
fn plan(session: &Session<'_>, name: &str, text: &str) -> Result<crate::draft::Plan, String> {
    let mut sink = Vec::new();
    let ready = session
        .prepare_over(name, text, Over::Overwrite, false, &mut sink)
        .map_err(|f| f.text().to_owned())?;
    ready
        .map(|r| r.plan)
        .ok_or_else(|| words::PREVIEW_INSTALLED.to_owned())
}

/// Writes the draft that asks root to preview `text`, the configuration
/// `name` with a path applied, among `session`'s install bundles, and
/// returns its directory, which `sudo vtium-config apply DIR` takes.
pub fn write(session: &Session<'_>, name: &str, text: &str) -> Result<PathBuf, String> {
    let plan = plan(session, name, text)?;
    let bundles = session.store.bundles();
    super::manifest::write_preview_draft(&bundles, &plan, &session.paths.targets())
        .map_err(|e| format!("{}: {e}", bundles.display()))
}

/// Runs the preview of `text`, the configuration `name` with a path
/// applied, at once, as root: the draft written into a directory of
/// root's own under `/tmp`, then applied. What `apply` prints goes to
/// `out`, and [`Previewed::read`] reads it back.
pub fn now(session: &Session<'_>, name: &str, text: &str, out: &mut dyn Write) {
    let plan = match plan(session, name, text) {
        Ok(plan) => plan,
        Err(why) => {
            let _ = writeln!(out, "{why}");
            return;
        }
    };
    let targets = session.paths.targets();
    let ran = super::held::Scratch::system().and_then(|scratch| {
        let draft = super::manifest::write_preview_draft(&scratch.path, &plan, &targets)
            .map_err(|e| crate::words::draft_under(scratch.path.display(), e))?;
        super::install::apply(
            &draft,
            &targets,
            &session.paths.helper,
            &super::check::runtime_dir(),
            out,
        )
    });
    if let Err(why) = ran {
        let _ = writeln!(out, "{why}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // apply's last preview line says how the preview ended, and its
    // sentence is apply's own.
    #[test]
    fn apply_s_preview_lines_read_back_as_the_preview_s_end() {
        let said = "preview wait 3\npreview kept 3\n";
        assert_eq!(Previewed::read(said), Some(Previewed::Kept(3)));
        assert!(Previewed::Kept(3).kept());
        assert_eq!(
            Previewed::read("preview wait 4\npreview reverted 4\n"),
            Some(Previewed::Reverted(4))
        );
        assert_eq!(
            Previewed::read("preview refused 2 error no-candidate\n"),
            Some(Previewed::Refused(2, Answer::NoCandidate))
        );
        assert_eq!(Previewed::read("preview none\n"), Some(Previewed::Nothing));
        assert_eq!(Previewed::read("preview wait 3\n"), None);
        assert_eq!(Previewed::read("trial kept 3\n"), None);
        for end in [
            Previewed::Reverted(1),
            Previewed::Closed(1),
            Previewed::Stopped(1),
            Previewed::Older(1),
            Previewed::Nothing,
        ] {
            assert!(!end.kept(), "{end:?}");
        }
        assert_eq!(
            Previewed::Reverted(4).sentence(),
            words::preview_reverted(4)
        );
    }
}
