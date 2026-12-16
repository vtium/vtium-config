//! Save: the one step that writes the configuration to
//! `/etc/vtium/vtium.conf`, or to the vtium.conf of the directory that
//! `--configdir` names. Its sheet's title and its done line name that
//! file, cut before the file name where the path is long. The first
//! Ctrl+S reads the installed file
//! again, through the loop, and opens one of three screens as a sheet
//! over the tab:
//!
//! - [`review`]: Save's review of what saving changes, with the problems
//!   the check reports. Ctrl+S again, or Enter, saves, and asks first
//!   whether to save anyway where the check refuses the file.
//! - [`changed`]: the installed file changed on disk while the person
//!   worked, so the review shows that change beside theirs, with Update,
//!   Overwrite and Revert.
//! - [`settle`]: Update found lines both sides changed, and lists them one
//!   at a time for `[m]` mine or `[i]` installed.
//!
//! Saving the system's file asks first, before sudo, whether to restart
//! vtium so that the new file applies now ([`restart`]), and the answer
//! goes into the install bundle. Where a vtium with a control socket
//! runs, `apply` tries the install there before it writes, and the screen
//! says meanwhile which VT to switch to and the seconds left to press `k`
//! there ([`trial`]). Every save ends on the screen that says what it did
//! ([`done`]), with `[o]` for everything it printed. After a trial that
//! went back, nothing is saved, and the document keeps its changes.
//!
//! [`privileged`] is the step that saves: the check, the install bundle
//! and `vtium-config apply` through sudo. The loop runs it with the TUI on
//! screen, and steps aside only where sudo needs the password, so sudo
//! asks for it on the terminal once. What the step prints comes back for
//! the last screen and never reaches the terminal.
//!
//! The functions behind these screens are vtium-config-core's: the
//! document's review, `versions` for the change on disk, and `drafts` for
//! the install. This module draws them and routes their keys. Every key
//! that changes the document makes one step of its undo history, through
//! the one change function, and Ctrl+Z and Ctrl+Y do nothing on these
//! screens.
//!
//! References:
//! - ADR-1403 D8, "Save: the review, then sudo once": the review, the
//!   second Ctrl+S, and the base after a save; its note of 2026-11-28:
//!   the question before Save saves a file the check refuses, a file with
//!   no complete route among them.
//! - ADR-1403 D8, "When the installed file changed on disk": what counts
//!   as a change on disk, Update, Overwrite, Revert, and settling lines
//!   both sides changed with `[m]` and `[i]`.
//! - ADR-1403 D3, "A valid configuration wires at least one complete
//!   route": what the check refuses a file with no complete route for.
//! - ADR-1403 D11, "One flow for every change": one Save makes the
//!   document real, and nothing reaches `/etc` another way.
//! - ADR-1403 D8, its note of 2026-11-28 on Save's last screen: the
//!   restart question before sudo, the answer in the bundle, the TUI
//!   stepping aside only for sudo's password, and the screen that says
//!   what the save did.
//! - ADR-1201 D5: the privileged step `vtium-config apply DIR`, and where
//!   vtium reads the file it writes.
//! - ADR-1201 D4, its note of 2026-11-28: after a save, leaving gives
//!   back only what a tryout changed since.
//! - ADR-1401 D12, its note of 2026-12-03: every install onto a running
//!   vtium runs the trial, and a trial that goes back installs nothing.

pub mod changed;
pub mod done;
pub mod privileged;
pub mod restart;
pub mod review;
pub mod settle;
pub mod trial;
pub mod words;

use std::cell::Cell;
use std::path::{Path, PathBuf};

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use vtium_config_core::batch::Change;
use vtium_config_core::document::{self, Installed};
use vtium_config_core::draft::After;
use vtium_config_core::draft::{Accepts, Plan};
use vtium_config_core::ui::{Action, Effect, Message, Op, Shared};
use vtium_config_core::versions::{self, base::Disk, merge::Side};
use vtium_config_core::vts::{Outcome, Question};
use vtium_config_widgets::canvas::{cells, fit};
use vtium_config_widgets::contract;
use vtium_config_widgets::frame::Bar;
use vtium_config_widgets::keys::{Code, Key};
use vtium_config_widgets::roles::Role;

use crate::nav::Nav;
use crate::sheets::{Act, Sheet};

/// The row a yes to Save anyway's question hands back: save the file the
/// check refuses.
pub const ANYWAY: &str = "y.question.save-anyway";

/// The row of `[f]` on the review, which goes to a font set that names a
/// font this machine lacks.
pub const GO_TO_SET: &str = "f.layer.save";

/// The row a yes to Revert's question hands back: start again from the
/// installed file.
pub const REVERTED: &str = "y.question.save-revert";

/// The key of Save's screens that the shell acts on, by its row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// Ctrl+S on a tab, File › Save… or the bar's Save: reads the
    /// installed file again, then opens the review.
    Open,
    /// Ctrl+S or Enter on the review: saves, or asks first whether to
    /// save anyway.
    Save,
    /// The yes to Save anyway's question.
    Anyway,
    /// `[u]` Update.
    Update,
    /// `[o]` Overwrite.
    Overwrite,
    /// `[r]` Revert, which asks first.
    Revert,
    /// The yes to Revert's question.
    Reverted,
    /// `[m]` or `[i]`, which settles the lines on screen.
    Settle(Side),
    /// `[y]` or `[n]` on the restart question: saves, and restarts vtium
    /// after a yes.
    Restart(bool),
    /// Enter or Esc on the last screen: back to the tab, with the done
    /// line on its message row.
    Done,
}

/// What the loop hands back for Save.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Came {
    /// What is installed now, read again for the review, or why it cannot
    /// be read.
    Read(Result<Installed, String>),
    /// The privileged step ended: what is installed after it, or why
    /// nothing was saved.
    Saved(Result<Saved, String>),
    /// While the privileged step runs, `apply` said the trial went on to
    /// this step.
    Trial(vtium_config_core::vts::Trial),
    /// While the trial's VT shows it, this many seconds are left to press
    /// `k` there.
    Left(u64),
}

/// The trial screen's node of the interface tree, whose keys the loop
/// reads while `apply` runs ([`trial::Watching`]).
pub(crate) const TRIAL_NODE: &str = "any.save.trial";

/// What the privileged step hands back when it does not fail: a save
/// that went through, or what it needs before it saves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    /// What is installed after the save, which the document now counts
    /// against; what is installed now where the step saved nothing yet.
    pub installed: Installed,
    /// Everything the step printed, which `[o]` shows on the last screen
    /// and F1 opens behind the done line.
    pub said: String,
    /// Where the step stands.
    pub step: Step,
}

impl Saved {
    /// A save that went through and took no step on the VTs, as a save to
    /// another folder or on a scratch copy.
    pub fn done(installed: Installed, said: String) -> Saved {
        Saved {
            installed,
            said,
            step: Step::Done(None),
        }
    }
}

/// Where the privileged step stands when it hands back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// The files are installed. What became of the step on the VTs, which
    /// `apply` took as the answer chose; `None` where it took none.
    Done(Option<Outcome>),
    /// The files are installed, as with [`Step::Done`], but the records
    /// after them could not be kept: `why` says which, such as the file
    /// the save replaced, which History then lacks.
    Unrecorded {
        outcome: Option<Outcome>,
        why: String,
    },
    /// Nothing is installed yet: Save asks this before sudo.
    Asks(Question),
    /// Nothing is installed yet: sudo needs the password, so the loop
    /// steps aside and runs the step again on the terminal it hands back.
    Password,
}

/// Save's sheet: the screen it shows, what is installed as Save read it,
/// which Update, Overwrite and Revert take, and the file it saves to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Save {
    screen: Screen,
    installed: Installed,
    target: PathBuf,
    /// What the person accepted from the check when they saved, which the
    /// restart question keeps for the save it starts.
    accepts: Accepts,
    /// The first line in view.
    top: usize,
    /// The rows the sheet drew its lines in last, 0 before it drew, so
    /// that Save anyway's question can scroll what the review says about
    /// the refused problems into view.
    rows: Cell<usize>,
}

/// The screen Save's sheet shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    Review(review::Review),
    Changed(changed::Changed),
    Settle(settle::Settle),
    Restart(restart::Restart),
    /// The trial, while `apply` runs it.
    Trial(trial::Trying),
    Done(done::Done),
}

impl Save {
    /// The sheet on `screen`, with `installed` as Save read it, saving to
    /// `target`.
    pub fn new(screen: Screen, installed: Installed, target: PathBuf) -> Save {
        Save {
            screen,
            installed,
            target,
            accepts: Accepts::Nothing,
            top: 0,
            rows: Cell::new(0),
        }
    }

    /// The sheet's title, which names the file Save writes.
    pub fn title(&self) -> String {
        words::title(&self.target)
    }

    pub fn screen(&self) -> &Screen {
        &self.screen
    }

    /// The sheet's node of the interface tree.
    pub fn node(&self) -> &'static str {
        match self.screen {
            Screen::Review(_) => "any.save",
            Screen::Changed(_) => "any.save.changed",
            Screen::Settle(_) => "any.save.settle",
            Screen::Restart(_) => "any.save.restart",
            Screen::Trial(_) => TRIAL_NODE,
            Screen::Done(_) => "any.save.done",
        }
    }

    /// The action bar: the node's buttons, without Update while it cannot
    /// merge, and without Go to the font set where no font set lacks a
    /// font. Save stays on the review whatever the check reports, since
    /// it asks before it saves a file the check refuses. The trial
    /// screen's node gives none, since the loop reads only the keys that
    /// end the trial, which the screen names.
    pub fn bar(&self) -> Bar {
        let rows = contract::buttons(self.node());
        let gone = match &self.screen {
            Screen::Changed(c) if c.cannot_merge().is_some() => Some("u.layer.save-changed"),
            Screen::Review(r) if r.lacking().is_none() => Some(GO_TO_SET),
            _ => None,
        };
        Bar::from_rows(rows.into_iter().filter(|r| Some(r.id) != gone))
    }

    /// The screen's lines, each with its role.
    fn lines(&self) -> Vec<(String, Role)> {
        match &self.screen {
            Screen::Review(r) => r.lines(),
            Screen::Changed(c) => c.lines(),
            Screen::Settle(s) => s.lines(),
            Screen::Restart(r) => r.lines(),
            Screen::Trial(t) => t.lines(),
            Screen::Done(d) => d.lines(),
        }
    }

    /// Acts on `key`, which chose the row `id` of the sheet's node: the
    /// sheet scrolls, shows the whole file, or goes back itself, and
    /// leaves every other row to the shell.
    pub fn key(&mut self, key: &Key, id: &str) -> Act {
        match id {
            "scroll.layer.save" => {
                let last = self.lines().len().saturating_sub(1);
                self.top = match key.code {
                    Code::Up => self.top.saturating_sub(1),
                    Code::Down => self.top.saturating_add(1).min(last),
                    Code::PageUp => self.top.saturating_sub(PAGE),
                    Code::PageDown => self.top.saturating_add(PAGE).min(last),
                    Code::Home => 0,
                    _ => last,
                };
                Act::Stay
            }
            "w.layer.save" => {
                if let Screen::Review(r) = &mut self.screen {
                    r.toggle_whole();
                    self.top = 0;
                }
                Act::Stay
            }
            "esc.layer.save" => Act::Close,
            // the fix of a font set's missing font opens the set's form on
            // the role that names the font, and saves nothing
            GO_TO_SET => match &self.screen {
                Screen::Review(r) => r.lacking().cloned().map_or(Act::Stay, Act::Fix),
                _ => Act::Stay,
            },
            // Esc on the restart question goes back to the review, and
            // nothing is saved
            "esc.layer.save-restart" => {
                if let Screen::Restart(r) = &self.screen {
                    self.screen = Screen::Review(r.back());
                    self.top = 0;
                }
                Act::Stay
            }
            "o.layer.save-done" => {
                if let Screen::Done(d) = &mut self.screen {
                    d.toggle();
                    self.top = 0;
                }
                Act::Stay
            }
            // Esc while settling cancels the update: the document stays as
            // it was, and the screen for the file changed on disk is back
            "esc.layer.save-settle" => {
                if let Screen::Settle(s) = &self.screen {
                    self.screen = Screen::Changed(s.back());
                    self.top = 0;
                }
                Act::Stay
            }
            _ => Act::Pass,
        }
    }

    /// The sheet's box in `viewer`: the whole viewer.
    pub fn area(&self, viewer: Rect) -> Rect {
        viewer
    }

    /// Scrolls the review so that what it says about the problems the
    /// check refuses the file for shows, from its heading down to what
    /// saving anyway means, as far as the rows the sheet last drew in
    /// allow while the question takes the viewer's last row. Before the
    /// first draw it leaves the review as it is.
    fn show_refused(&mut self) {
        // the question shows on the message row, which takes the viewer's
        // last row from the sheet; where a message already showed, the
        // review scrolls one line further than it needs to
        let rows = self.rows.get().saturating_sub(1);
        let Screen::Review(r) = &self.screen else {
            return;
        };
        let Some((first, last)) = r.refused_lines() else {
            return;
        };
        if rows == 0 {
            return;
        }
        if last >= self.top.saturating_add(rows) {
            self.top = last.saturating_add(1).saturating_sub(rows);
        }
        self.top = self.top.min(first);
    }

    /// Draws the screen's lines into `area`, from the first in view.
    pub fn draw(&self, buf: &mut Buffer, area: Rect, color: bool) {
        self.rows.set(usize::from(area.height));
        let width = usize::from(area.width);
        let lines = self.lines();
        // the done screen's message lines run as long as the path they
        // name, so they wrap between words to show all of it; what the
        // save printed stays one line to a line; the trial's sentences
        // wrap as they do
        let lines = match self.screen {
            Screen::Done(_) => wrapped_above_output(lines, width),
            Screen::Trial(_) => wrapped(lines, width),
            _ => lines,
        };
        let top = self.top.min(lines.len().saturating_sub(1));
        for (y, (text, role)) in lines
            .iter()
            .skip(top)
            .take(usize::from(area.height))
            .enumerate()
        {
            let y = u16::try_from(y).unwrap_or(u16::MAX);
            crate::sheets::put(
                buf,
                area,
                0,
                y,
                &crate::sheets::cut(text, width),
                *role,
                color,
            );
        }
    }
}

/// `lines` with those above the done screen's output heading wrapped as
/// `wrapped` does, and the heading and the lines after it as they were.
fn wrapped_above_output(mut lines: Vec<(String, Role)>, width: usize) -> Vec<(String, Role)> {
    let heading = format!(" {}", words::DONE_OUTPUT);
    let at = lines
        .iter()
        .position(|(t, _)| *t == heading)
        .unwrap_or(lines.len());
    let output = lines.split_off(at);
    let mut out = wrapped(lines, width);
    out.extend(output);
    out
}

/// `lines` with each one that is wider than `width` broken between its
/// words, the parts after the first indented as the line is.
fn wrapped(lines: Vec<(String, Role)>, width: usize) -> Vec<(String, Role)> {
    let mut out = Vec::with_capacity(lines.len());
    for (text, role) in lines {
        if vtium_config_widgets::canvas::cells(&text) <= width {
            out.push((text, role));
            continue;
        }
        let body = text.trim_start_matches(' ');
        let indent = text.len() - body.len();
        let room = width.saturating_sub(indent).max(1);
        for part in vtium_config_widgets::canvas::wrap(body, room, usize::MAX) {
            out.push((format!("{:indent$}{part}", ""), role));
        }
    }
    out
}

/// The step of PgUp and PgDn.
const PAGE: usize = 10;

/// What a key of Save's screens does, given the shared state and the
/// navigation state: the effects for the loop.
pub(crate) fn press(press: Press, shared: &mut Shared, nav: &mut Nav) -> Vec<Effect> {
    match press {
        Press::Open => open(shared),
        Press::Save => save(shared, nav),
        Press::Anyway => install(shared, nav, Accepts::Problems, After::Caller),
        Press::Done => {
            let line = match top(nav).map(|s| &s.screen) {
                Some(Screen::Done(d)) => d.message(),
                _ => return Vec::new(),
            };
            nav.close_sheet();
            shared.message = line;
            Vec::new()
        }
        Press::Restart(yes) => {
            let accepts = match top(nav).map(|s| &s.screen) {
                Some(Screen::Restart(r)) => r.accepts(),
                _ => return Vec::new(),
            };
            let after = if yes { After::Restart } else { After::Enable };
            install(shared, nav, accepts, after)
        }
        Press::Update => update(shared, nav),
        Press::Overwrite => {
            if let Some(s) = top(nav) {
                let installed = s.installed.text.clone();
                let change = versions::overwrite::overwrite(installed.as_deref());
                if shared.change(change).is_ok() {
                    s.screen = reviewed(shared, None);
                    s.top = 0;
                }
            }
            Vec::new()
        }
        Press::Revert => {
            nav.ask(words::revert_question(shared), Action::of(REVERTED));
            Vec::new()
        }
        Press::Reverted => {
            let installed = top(nav).map(|s| s.installed.text.clone());
            if let Some(installed) = installed {
                let change = versions::revert::revert(installed.as_deref());
                if shared.change(change).is_ok() {
                    nav.close_sheet();
                    shared.say(words::REVERTED.to_owned());
                }
            }
            Vec::new()
        }
        Press::Settle(side) => {
            let Some(s) = top(nav) else {
                return Vec::new();
            };
            let Screen::Settle(settle) = &mut s.screen else {
                return Vec::new();
            };
            settle.settle(side);
            // once the last lines are settled, the merge is one change and
            // the review shows the merged document
            if let Some(change) = settle.update() {
                if shared.change(change).is_ok() {
                    s.screen = reviewed(shared, None);
                }
                s.top = 0;
            }
            Vec::new()
        }
    }
}

/// What the loop handed back for Save, on a macro's scratch copy where
/// `scratch` holds. A save that activated or deactivated a resource asks
/// the loop to read the batch again, since the fonts' marks and the
/// problems are judged against it, and a save that installed system fonts
/// finds the fonts again. `live` is the live console's state, which a save
/// tells what leaving gives back.
pub(crate) fn came(
    came: Came,
    shared: &mut Shared,
    nav: &mut Nav,
    live: &mut crate::live::State,
    scratch: bool,
) -> Vec<Effect> {
    match came {
        Came::Read(Ok(installed)) => {
            read(installed, shared, nav);
        }
        Came::Read(Err(why)) => shared.say(why),
        Came::Saved(done) => {
            shared.installs.running = false;
            return saved(done, shared, nav, live, scratch);
        }
        Came::Trial(trial) => tried(trial, nav),
        Came::Left(left) => {
            if let Some(Save {
                screen: Screen::Trial(t),
                ..
            }) = top(nav)
            {
                t.count(left);
            }
        }
    }
    Vec::new()
}

/// `apply` said the trial went on to `trial`: Save's sheet shows where it
/// stands, in place of the review or the restart question it was saved
/// from.
fn tried(trial: vtium_config_core::vts::Trial, nav: &mut Nav) {
    let Some(s) = top(nav) else {
        return;
    };
    match &mut s.screen {
        Screen::Trial(t) => t.step(trial),
        screen => {
            *screen = Screen::Trial(trial::Trying::new(trial));
            s.top = 0;
        }
    }
}

/// The privileged step handed back `done`: the restart question before
/// anything is saved, or the last screen, which says what the save did,
/// and leaves the done line on the tab's message row once it closes.
fn saved(
    done: Result<Saved, String>,
    shared: &mut Shared,
    nav: &mut Nav,
    live: &mut crate::live::State,
    scratch: bool,
) -> Vec<Effect> {
    let done = match done {
        Ok(Saved {
            step: Step::Asks(question),
            ..
        }) => {
            ask_restart(question, shared, nav);
            return Vec::new();
        }
        // the loop steps aside for the password, so a step that still
        // needs it had no terminal to ask on
        Ok(Saved {
            step: Step::Password,
            ..
        }) => Err(words::NO_PASSWORD_TERMINAL.to_owned()),
        done => done,
    };
    while matches!(nav.sheets().last(), Some(Sheet::Save(_))) {
        nav.close_sheet();
    }
    let target = shared.installs.target.clone();
    let mut effects = Vec::new();
    let (message, screen) = match done {
        Ok(saved) => {
            let n = shared.document().count();
            let active = &shared.document().content().active;
            if !active.is_empty() {
                effects.push(Effect::Desk(Op::Fonts));
            }
            // a save that installed system fonts changed the fonts found,
            // which the lists read again, and the last screen counts them
            // and the copies it activated
            let fonts = active.installs().count();
            let activated = active
                .installs()
                .filter(|(_, copy)| active.get(copy) == Some(Change::Activate))
                .count();
            let installed = fonts > 0;
            shared.documents.saved(saved.installed.clone());
            if installed {
                shared.found.again();
            }
            // the console now draws the saved configuration's font, so
            // leaving gives back only what a tryout changes after this
            crate::live::leave::saved(&mut shared.console, live);
            let (outcome, unrecorded) = match saved.step {
                Step::Done(outcome) => (outcome, None),
                Step::Unrecorded { outcome, why } => (outcome, Some(why)),
                Step::Asks(_) | Step::Password => (None, None),
            };
            let (line, first) = if scratch {
                (
                    words::saved_scratch(n, &target),
                    words::done_scratch(n, &target),
                )
            } else if unrecorded.is_some() {
                (
                    words::saved_unrecorded(n, &target),
                    words::done_saved(n, &target),
                )
            } else {
                (words::saved(n, &target), words::done_saved(n, &target))
            };
            let system = !scratch && review::system(shared);
            (
                Message {
                    line,
                    more: Some(saved.said.clone()),
                },
                done::Done::saved(first, outcome, system, saved.said)
                    .with_fonts(if scratch { 0 } else { fonts }, activated)
                    .unrecorded(unrecorded),
            )
        }
        // a trial that went back installed nothing, and says so in words,
        // and one that vtium refused says vtium's answer
        Err(why) => {
            use vtium_config_core::vts::Trial;
            let line = match Trial::read(&why) {
                Some(t) if t.went_back() => {
                    words::not_saved(&words::went_back(t.vt().unwrap_or_default()))
                }
                Some(t @ Trial::Refused(..)) => words::not_saved(&t.sentence().unwrap_or_default()),
                _ => words::not_saved(&why),
            };
            (
                Message {
                    line,
                    more: Some(why.clone()),
                },
                done::Done::failed(&why),
            )
        }
    };
    let installed = shared.document().installed().clone();
    nav.open_sheet(Sheet::Save(Box::new(Save::new(
        Screen::Done(screen.with_message(message)),
        installed,
        target,
    ))));
    effects
}

/// The restart question, on Save's sheet in place of the review it was
/// saved from: nothing is saved until the person answers.
fn ask_restart(question: Question, shared: &mut Shared, nav: &mut Nav) {
    let sudo = shared.installs.euid != 0;
    let review = match top(nav).map(|s| &s.screen) {
        Some(Screen::Review(r)) => r.clone(),
        _ => review::Review::of(shared, None),
    };
    let accepts = top(nav).map_or(Accepts::Nothing, |s| s.accepts);
    let screen = Screen::Restart(restart::Restart::new(question, accepts, sudo, review));
    match top(nav) {
        Some(s) => {
            s.screen = screen;
            s.top = 0;
        }
        None => {
            let target = shared.installs.target.clone();
            let installed = shared.document().installed().clone();
            nav.open_sheet(Sheet::Save(Box::new(Save::new(screen, installed, target))));
        }
    }
}

/// The check judged the open document: a review on screen lists the
/// problems it found in place of those of the document before the
/// change, such as the merge Update made, so the review, the top row and
/// whether Save is offered agree.
pub(crate) fn checked(shared: &Shared, nav: &mut Nav) {
    if let Some(Save {
        screen: Screen::Review(review),
        ..
    }) = top(nav)
    {
        *review = review
            .clone()
            .with_problems(crate::sheets::problems::gather(shared));
    }
}

/// Ctrl+S on a tab: "Nothing to save" with nothing changed, else the loop
/// reads the installed file again for the review.
fn open(shared: &mut Shared) -> Vec<Effect> {
    if shared.document().count() == 0 {
        shared.say(words::NOTHING.to_owned());
        return Vec::new();
    }
    vec![Effect::Desk(Op::Prepare)]
}

/// The installed file, read again: the document counts against it, and
/// Save opens the review, or the screen for a file changed on disk.
fn read(installed: Installed, shared: &mut Shared, nav: &mut Nav) {
    shared.documents.refresh(installed.clone());
    let disk = versions::base::disk(
        &shared.document().content().clone(),
        installed.text.as_deref(),
    );
    let mut note = None;
    let screen = match disk {
        Disk::Same | Disk::Missing => None,
        // no change of the person's meets the change on disk, so the
        // installed file comes in as the base without a choice
        Disk::Taken => {
            let text = installed.text.clone().unwrap_or_default();
            if shared.change(versions::base::take(&text)).is_ok() {
                note = Some(words::TAKEN.to_owned());
            }
            None
        }
        Disk::Changed(c) => {
            let versions = shared.documents.desk().versions().unwrap_or_default();
            let base = &shared.document().content().base;
            Some(Screen::Changed(changed::Changed::new(c, base, &versions)))
        }
    };
    let screen = match screen {
        Some(screen) => screen,
        None if shared.document().count() == 0 => {
            shared.say(note.map_or_else(
                || words::NOTHING.to_owned(),
                |n| format!("{n} {}", words::NOTHING),
            ));
            return;
        }
        None => reviewed(shared, note),
    };
    let target = shared.installs.target.clone();
    nav.open_sheet(Sheet::Save(Box::new(Save::new(screen, installed, target))));
}

/// Save's review of the open document in `shared`, with `note` under its
/// title. Each old spelling of vtium.conf's words in the document is
/// written as the new one first, as one change, such as `[head NAME]` as
/// `[display-group NAME]`. So the review shows the file that Save writes,
/// and the draft holds it before the privileged step reads the draft. A
/// document with no old spelling stays as it is.
///
/// References:
/// - ADR-1520 D8, "The migration": vtium-config's Save writes the new
///   spelling over the old one.
fn reviewed(shared: &mut Shared, note: Option<String>) -> Screen {
    let text = shared.document().text();
    let respelled = vtium_settings::respell(text);
    if respelled != text {
        let _ = shared.change(document::Change::new(
            words::RESPELLED,
            document::Edit::Text(respelled),
        ));
    }
    Screen::Review(review::Review::of(shared, note))
}

/// Ctrl+S on the review: saves, or, where the check refuses the file,
/// shows what the review says about the problems and asks whether to save
/// anyway.
///
/// References:
/// - ADR-1403 D8, its note of 2026-11-28: Save is never simply refused;
///   it asks once, and a yes saves the file as it is.
fn save(shared: &mut Shared, nav: &mut Nav) -> Vec<Effect> {
    let Some(s) = top(nav) else {
        return Vec::new();
    };
    let Screen::Review(r) = &s.screen else {
        return Vec::new();
    };
    if !r.refused() {
        return install(shared, nav, Accepts::Nothing, After::Caller);
    }
    let question = words::anyway_question(r);
    s.show_refused();
    nav.ask(question, Action::of(ANYWAY));
    Vec::new()
}

/// The privileged step, with `accepts` what the person said yes to and
/// `after` their answer to the restart question, which the install bundle
/// records. [`After::Caller`] has the step ask the question first, where
/// it has one, and save nothing yet.
fn install(shared: &mut Shared, nav: &mut Nav, accepts: Accepts, after: After) -> Vec<Effect> {
    if let Some(s) = top(nav) {
        s.accepts = accepts;
    }
    shared.installs.running = true;
    vec![Effect::Install(Plan {
        accepts,
        after,
        ..Plan::default()
    })]
}

/// Update on the screen for a file changed on disk: the merge as one
/// change and the review, or the lines both sides changed to settle.
fn update(shared: &mut Shared, nav: &mut Nav) -> Vec<Effect> {
    let Some(s) = top(nav) else {
        return Vec::new();
    };
    let Screen::Changed(c) = &s.screen else {
        return Vec::new();
    };
    match c.merge() {
        Err(why) => shared.say(why.to_owned()),
        Ok(merge) if merge.touches() => {
            s.screen = Screen::Settle(settle::Settle::new(merge, c.clone()));
            s.top = 0;
        }
        Ok(merge) => {
            let installed = c.installed().to_owned();
            if let Some(change) = versions::merge::update(&merge, &installed)
                && shared.change(change).is_ok()
            {
                s.screen = reviewed(shared, None);
                s.top = 0;
            }
        }
    }
    Vec::new()
}

/// Save's sheet, while it is the sheet on top.
fn top(nav: &mut Nav) -> Option<&mut Save> {
    match nav.sheet_mut() {
        Some(Sheet::Save(s)) => Some(s),
        _ => None,
    }
}

/// The lines of `diff`, as the review and the screen for a file changed
/// on disk show them: each hunk's place, then its lines with their numbers
/// and `-` or `+`, so the mark survives without color.
pub(crate) fn hunks(diff: &versions::diff::Diff, out: &mut Vec<(String, Role)>) {
    for hunk in &diff.hunks {
        out.push((format!(" @@ {}", hunk.section), Role::Dim));
        for line in &hunk.lines {
            out.push(diff_line(line));
        }
    }
}

/// One line of a diff, with its number and its mark.
pub(crate) fn diff_line(line: &versions::diff::Line) -> (String, Role) {
    use versions::diff::Mark;
    let (sign, role) = match line.mark {
        Mark::Same => (' ', Role::DiffContext),
        Mark::Removed => ('-', Role::DiffRemoved),
        Mark::Added => ('+', Role::DiffAdded),
    };
    (format!(" {:>5} {sign}{}", line.at, line.text), role)
}

/// The most cells the file Save writes takes in its title and its done
/// line: the title then fits the sheet's frame at 80 columns, the
/// minimum, and the done line names the file within them.
pub const PATH_CELLS: usize = 64;

/// `target` as Save names it: whole where it takes at most
/// [`PATH_CELLS`] cells, else the folders nearest the file name after
/// `…/`, so the file name always shows.
pub fn shown(target: &Path) -> String {
    let whole = target.display().to_string();
    if cells(&whole) <= PATH_CELLS {
        return whole;
    }
    let mut parts = whole.rsplit('/');
    let name = parts.next().unwrap_or_default();
    let mut kept = name.to_owned();
    if cells(&kept).saturating_add(2) > PATH_CELLS {
        return format!("…/{}", fit(name, PATH_CELLS.saturating_sub(2)));
    }
    for part in parts {
        let longer = format!("{part}/{kept}");
        if cells(&longer).saturating_add(2) > PATH_CELLS {
            break;
        }
        kept = longer;
    }
    format!("…/{kept}")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{PATH_CELLS, shown};
    use vtium_config_widgets::canvas::cells;

    #[test]
    fn a_path_shows_whole_until_it_is_too_long_then_keeps_its_file_name() {
        assert_eq!(
            shown(Path::new("/etc/vtium/vtium.conf")),
            "/etc/vtium/vtium.conf"
        );
        let deep = format!("/srv/{}vtium.conf", "tries/".repeat(20));
        let cut = shown(Path::new(&deep));
        assert!(cut.starts_with("…/tries/"), "{cut}");
        assert!(cut.ends_with("/tries/vtium.conf"), "{cut}");
        assert!(cells(&cut) <= PATH_CELLS, "{cut}");
        // a file name too long on its own is cut at its end
        let name = format!("/srv/{}.conf", "n".repeat(100));
        let cut = shown(Path::new(&name));
        assert!(cut.starts_with("…/nnn"), "{cut}");
        assert_eq!(cells(&cut), PATH_CELLS);
    }

    #[test]
    fn a_line_wider_than_the_screen_wraps_and_keeps_its_indent() {
        let long = format!(" /{} is installed, but it was not recorded", "d".repeat(30));
        let out = super::wrapped(
            vec![(long, vtium_config_widgets::roles::Role::Problems)],
            40,
        );
        assert!(out.len() > 1, "{out:?}");
        let all: String = out.iter().map(|(t, _)| t.trim().to_owned() + " ").collect();
        assert!(all.contains(&"d".repeat(30)), "{all}");
        assert!(all.contains("not recorded"), "{all}");
        assert!(out.iter().all(|(t, _)| t.starts_with(' ')), "{out:?}");
    }

    #[test]
    fn the_output_section_keeps_its_lines_as_they_were() {
        let long = "x".repeat(80);
        let lines = vec![
            (
                format!(" /{} is installed, but it was not recorded", "d".repeat(60)),
                vtium_config_widgets::roles::Role::Problems,
            ),
            (String::new(), vtium_config_widgets::roles::Role::Row),
            (
                format!(" {}", super::words::DONE_OUTPUT),
                vtium_config_widgets::roles::Role::Dim,
            ),
            (
                format!("   {long} and more words after it"),
                vtium_config_widgets::roles::Role::Row,
            ),
        ];
        let out = super::wrapped_above_output(lines.clone(), 40);
        let tail: Vec<_> = out.iter().rev().take(3).rev().cloned().collect();
        let kept: Vec<_> = lines.iter().skip(1).cloned().collect();
        assert_eq!(tail, kept, "{out:?}");
        assert!(out.len() > lines.len(), "{out:?}");
    }
}
