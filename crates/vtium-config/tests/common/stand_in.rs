//! Answers shared by the screen tests and the scenario walk.

use std::path::PathBuf;

use vtium_config_core::apply::Placement;
use vtium_config_core::document::Installed;
use vtium_config_core::draft::After;
use vtium_config_core::vts::{Applied, Outcome, Question};
use vtium_config_tui::app::Event;
use vtium_config_tui::live::machine::{Readied, Ready};
use vtium_config_tui::save::{Came, Saved, Step};
use vtium_config_widgets::keys::Reply;

/// The most effects one key may cause before the test calls it a loop.
pub const CASCADE_MAX: usize = 256;

/// The font the stand-in console draws when the TUI starts.
pub const START_FONT: &str = "vtium-builtin";

/// The machine can install each requested file in the system fonts folder.
pub fn ready(name: String, paths: Vec<PathBuf>) -> Event {
    let fonts = paths
        .into_iter()
        .map(|source| {
            let file = source.file_name().unwrap_or_default();
            Ready {
                target: PathBuf::from("/usr/local/share/fonts").join(file),
                source,
                placement: Placement::New,
            }
        })
        .collect();
    Event::FontReady(Ok(Readied { name, fonts }))
}

/// The stand-in machine's answer to where vtium runs, before Save saves
/// the system's file: a vtium older than the reload runs on VTs 2 to 6,
/// and a head names VT 12, where a getty runs.
pub fn ask(installed: &Installed) -> Event {
    let question = Question {
        enable: vec![(12, vec!["side".to_owned()])],
        start: vec![12],
        restart: vec![2, 3, 4, 5, 6],
        ends: vec![(12, "getty@tty12".to_owned())],
        keys: Vec::new(),
        cannot_reload: vec![2, 3, 4, 5, 6],
        reload: Vec::new(),
    };
    Event::Save(Came::Saved(Ok(Saved {
        installed: installed.clone(),
        said: String::new(),
        step: Step::Asks(question),
    })))
}

/// What became of the VTs after the stand-in's save, as the answer
/// `after` chose: started and restarted after a yes, nothing after a no.
pub fn outcome(after: After) -> Option<Outcome> {
    let applied = match after {
        After::Caller => return None,
        After::Restart => Applied::Done(vec![2, 3, 4, 5, 6, 12]),
        After::Enable => Applied::Declined,
    };
    Some(Outcome {
        refused: Vec::new(),
        applied,
        unread: false,
        reloaded: Default::default(),
        trial: None,
    })
}

/// Reply in wire order. The two consoles differ in how they handle OSC 50,
/// including what they report before the first trial.
pub fn replies(
    mut rest: &str,
    vtium: bool,
    mut font: impl FnMut(&str) -> Option<String>,
) -> Vec<Reply> {
    let mut replies = Vec::new();

    while let Some(at) = rest.find('\x1b') {
        rest = &rest[at..];
        if let Some(after) = rest.strip_prefix("\x1b[>q") {
            if vtium {
                replies.push(Reply::Version("vtium(0.1.0)".into()));
            }
            rest = after;
        } else if let Some(after) = rest.strip_prefix("\x1b[c") {
            replies.push(Reply::Attributes);
            rest = after;
        } else if let Some(osc) = rest.strip_prefix("\x1b]50;") {
            let Some((name, after)) = osc.split_once("\x1b\\") else {
                break;
            };
            rest = after;
            if let Some(answer) = font(name) {
                replies.push(Reply::Font(answer));
            }
        } else if let Some(apc) = rest.strip_prefix("\x1b_") {
            // a kitty graphics query, which no stand-in answers
            rest = apc.split_once("\x1b\\").map_or("", |(_, after)| after);
        } else {
            rest = &rest[1..];
        }
    }
    replies
}

/// The bytes of the base64 `text` (RFC 4648, section 4), `None` where it
/// is not base64.
pub fn base64_decode(text: &str) -> Option<Vec<u8>> {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut bits = 0u32;
    let mut held = 0u32;
    let mut out = Vec::new();
    for b in text.trim_end_matches('=').bytes() {
        let v = ALPHABET.iter().position(|&a| a == b)?;
        bits = (bits << 6) | u32::try_from(v).ok()?;
        held += 6;
        if held >= 8 {
            held -= 8;
            out.push(u8::try_from((bits >> held) & 0xff).ok()?);
        }
    }
    Some(out)
}
