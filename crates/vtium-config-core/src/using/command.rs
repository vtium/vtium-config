//! `vtium-config look use NAME`: Use of a look from the command line, the
//! action that `u` runs in the TUI.
//!
//! The command opens the current draft as the TUI opens it, with the
//! fonts on the machine, what the walk of the fonts in use reads and what
//! `vtium check-config` finds, so [`super::ask`] judges the look as the
//! TUI judges it. It then asks the terminal it runs in, its controlling
//! terminal `/dev/tty`, whether it is a vtium console, with XTVERSION and
//! DA1, and sends nothing more to a terminal that does not name vtium.
//! To vtium it writes Use's request and the trial's query, and DA1 after
//! them, and asks again every [`super::POLL`] while vtium answers that
//! the trial runs. Each batch puts the terminal in raw mode only while it
//! reads the replies ([`Raw`]), so between them Ctrl+C stops the command
//! as at any shell, and the draft keeps the change, as rule 10 keeps it
//! for the TUI.
//!
//! Once vtium reports the outcome, [`super::end`] says it in the TUI's
//! words. A kept look prints the change and that it is not saved, and
//! exits 0. Every other outcome takes the change back, prints what vtium
//! reported, and exits 1.
//!
//! References:
//! - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): Use has a command, which runs the code the TUI's `u` runs and says the same words.
//! - The UI spec's rules on every screen, rules 4 and 5: Use asks through the terminal with no sudo, and vtium reports the trial's outcome only when asked.
//! - The UI spec, Looks, "How do I use a look from the command line?": what the command prints.
//! - ADR-1407 D5: every batch of queries ends with DA1, and the wait for its replies is one second.

use std::fs::OpenOptions;
use std::io::Write;
use std::os::fd::AsFd;

use vtium_config_terminal::query::XTVERSION;
use vtium_config_terminal::raw::{Raw, Timed, ask, deadline};
use vtium_config_terminal::reply::Reply;

use super::{Ended, Heard, QUERY, Trying, words};
use crate::document::{Documents, OnDisk};
use crate::drafts::Session;
use crate::flowcli::Devices;
use crate::found::{Found, Places};
use crate::outcome::Fail;
use crate::ui::shared::FontReads;
use crate::ui::{Live, Message, Shared};

/// Runs `look use LOOK` in `session`, with the devices read from
/// `devices`, writing what it says to `out`: Ok once the person kept the
/// look, else why not, which exits 1.
pub fn run(
    session: &Session<'_>,
    devices: &Devices,
    look: &str,
    out: &mut dyn Write,
) -> Result<(), Fail> {
    let mut shared = opened(session, devices)?;
    let text = shared.document().text();
    if crate::look::look(text, look).is_none() && crate::look::builtin(look).is_none() {
        return Err(Fail::Usage(crate::look::words::no_such_look(look)));
    }
    let tty = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/tty")
        .map_err(|e| Fail::Check(words::needs_console(e)))?;
    let vtium = batch(&tty, XTVERSION, |answers| {
        answers
            .version()
            .is_some_and(vtium_config_terminal::reply::is_vtium)
    })?;
    if !vtium {
        let off = words::off(Live::NotVtium)
            .map(|m| said(&m))
            .unwrap_or_default();
        return Err(Fail::Check(off));
    }
    let (mut trying, request) = super::ask(&mut shared, look).map_err(|m| Fail::Check(said(&m)))?;
    let mut bytes = [request.as_slice(), QUERY].concat();
    let ended = loop {
        let ran = batch(&tty, &bytes, |answers| {
            answers.replies.iter().find_map(|r| match r {
                Reply::Font(t) => t.strip_prefix("trial:").map(str::to_owned),
                _ => None,
            })
        })?;
        match trying.hear(ran.as_deref()) {
            Heard::Again => {
                pause();
                bytes = QUERY.to_vec();
            }
            Heard::Ended(ended) => break ended,
        }
    };
    finish(&mut shared, &trying, ended, out)
}

/// Ends Use as `ended` says, through [`super::end`], and writes what it
/// says to `out`: Ok where the person kept the look, else what vtium
/// reported as the failure.
fn finish(
    shared: &mut Shared,
    trying: &Trying,
    ended: Ended,
    out: &mut dyn Write,
) -> Result<(), Fail> {
    super::end(shared, trying, ended);
    let message = shared.message.take().map(|m| said(&m)).unwrap_or_default();
    if ended != Ended::Reported(vtium_term::TrialOutcome::Kept) {
        return Err(Fail::Check(message));
    }
    let _ = writeln!(out, "{message}");
    let _ = writeln!(out, "{}", words::KEPT_NOT_SAVED);
    Ok(())
}

/// A message as the command prints it: its line, then the rest that F1
/// shows in the TUI.
pub(crate) fn said(message: &Message) -> String {
    match &message.more {
        Some(more) => format!("{}\n{more}", message.line),
        None => message.line.clone(),
    }
}

/// The current draft of `session` opened as the TUI opens it, with what
/// the guard of Use reads: the fonts found on the machine, what the walk
/// of the fonts in use reads, what the check finds in the draft where it
/// runs, and the console's display group as `VTIUM_HEAD` names it.
/// `route use` opens the draft so too, for the guard of a route's live
/// trial ([`crate::route::guard`]).
pub(crate) fn opened(session: &Session<'_>, devices: &Devices) -> Result<Shared, Fail> {
    let paths = session.paths;
    let document = OnDisk::open(session)?;
    let conf = document.text().to_owned();
    let name = document.name().to_owned();
    let present = crate::flowmodel::present(&devices.roots, &devices.control);
    let desk = OnDisk::new(session.store.clone(), session.installed_path());
    let mut shared = Shared::new(Documents::new(document, Box::new(desk)), present);
    let targets = paths.targets();
    let euid = crate::batch::rule_user(&targets, &paths.sudo);
    shared.found = Found::find(Places::system(Some(&conf), euid, &targets));
    shared.read_fonts(FontReads::read(paths, rustix::process::geteuid().as_raw()));
    shared.machine.head = std::env::var("VTIUM_HEAD").ok().filter(|h| !h.is_empty());
    let shown = session.store.draft_path(&name)?;
    // a check that cannot run finds nothing, as in the TUI, and the guard
    // then judges by the fonts alone
    if let Ok(checked) = session.check(&name, &conf, &shown) {
        shared.checked(checked, shown);
    }
    Ok(shared)
}

/// Writes `queries` and DA1 to `tty` in raw mode, reads the replies until
/// DA1's or the wait's end, and gives what `read` makes of them.
fn batch<T>(
    tty: &std::fs::File,
    queries: &[u8],
    read: impl FnOnce(&vtium_config_terminal::raw::Answers) -> T,
) -> Result<T, Fail> {
    let fail = |e: std::io::Error| Fail::File(format!("/dev/tty: {e}")); // not on screen: a path and the error, which no words surround
    let _raw = Raw::new(tty).map_err(fail)?;
    let answers = ask(
        &mut Timed::new(tty.as_fd(), deadline()),
        queries,
        deadline(),
    )
    .map_err(fail)?;
    Ok(read(&answers))
}

/// The wait before the command asks vtium again how a trial that runs
/// goes.
#[expect(
    clippy::disallowed_methods,
    reason = "Use waits between its questions to vtium about a trial that a person answers in vtium's banner"
)]
fn pause() {
    std::thread::sleep(super::POLL);
}
