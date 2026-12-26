//! What a tab's update returns: [`Command`]s of three kinds, which update
//! performs in one place once the tab's update returns. Effects go to the
//! loop, changes go to the shared state, and requests go to the navigation
//! module. So no tab changes the shared state, the navigation state or the
//! terminal itself.
//!
//! References:
//! - ADR-1206 D2: a tab's update returns effects, changes and requests, and update applies the changes, then the requests, then returns the effects.

use std::path::PathBuf;
use std::time::Duration;

use super::Action;
use crate::document;

/// One thing a tab's update asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// An effect for the loop to perform.
    Effect(Effect),
    /// A change to the shared state.
    Change(Change),
    /// A request to the navigation module.
    Request(Request),
}

/// One thing the loop does: the only place that writes to the terminal,
/// runs the privileged step, asks the font helper or reads the machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Bytes to write to the terminal.
    Write(Vec<u8>),
    /// Use's request for the trial of a look, in OSC 50's trial form:
    /// `bytes` to write to the terminal, as [`Effect::Write`] writes them.
    /// During a macro's live run, the loop logs `command`, the line that
    /// says what the request does, before the bytes go. Where the line
    /// cannot be logged, the bytes do not go, and the loop tells the TUI
    /// so.
    ///
    /// References:
    /// - ADR-1208 D5, "A live run says what it does": Use's request is one
    ///   of a live run's real commands, each logged before it runs.
    Trial { command: String, bytes: Vec<u8> },
    /// Starts a wait, which ends in a timeout unless another wait replaces
    /// it.
    Wait(Duration),
    /// Runs the privileged step that installs the plan: Save.
    Install(crate::draft::Plan),
    /// Runs the privileged step that asks a running vtium to preview
    /// `text`, the open document's vtium.conf with NEW PATH applied, for
    /// 10 s, and hands the Flow tab how the preview ended.
    ///
    /// References:
    /// - ADR-1403 D7, "A complete path can be previewed first": `p` hands vtium the draft with the path applied, as a trial.
    Preview { text: String },
    /// Draws the detailed specimen of the font set `font` at `height`
    /// pixels, at most `max` pixels, its summary counted on the display
    /// `display`, and the picture of each script card of `cards`.
    Specimen {
        font: String,
        height: u32,
        max: (u32, u32),
        display: (u32, u32),
        extra: String,
        cards: Vec<crate::specimen::CardAsk>,
    },
    /// Asks the font helper for the font set `font`'s character cell at
    /// `height` pixels.
    Cell {
        font: String,
        draft: Option<std::sync::Arc<str>>,
        height: u32,
    },
    /// Draws the picture of the console the shot names.
    Picture(crate::specimen::Shot),
    /// Draws the TUI's own screen at another size into the shot, then the
    /// picture of it. The loop draws the screen, because update never
    /// draws.
    ScreenPicture(crate::specimen::Shot),
    /// Summarizes the specimen of the font set `font` at `height` pixels,
    /// for a terminal that shows no pictures.
    Summary { font: String, height: u32 },
    /// Draws the card of the pointer theme at `theme`, an SVG pointer
    /// file or a cursor theme's folder. The console size and the space
    /// inside the frame determine how the five shapes wrap.
    Pointers {
        theme: PathBuf,
        size: u32,
        max: (u32, u32),
    },
    /// Asks the font helper which sources each of these font sets lacks.
    Sources(Vec<String>),
    /// Asks the font helper what each of these font files is.
    Describe(crate::discover::Scan),
    /// Hands the op to the desk.
    Desk(Op),
    /// Edit as text: runs the person's editor on a copy of `text`, the
    /// configuration `name`'s vtium.conf, while the TUI steps aside, then
    /// checks the copy with `vtium check-config`.
    Editor { name: String, text: String },
    /// Leaves, with this exit status.
    Exit(u8),
}

/// Something the desk does apart from writing the draft, which every
/// change does through the one change function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    /// Forget the current terminal's sudo authorization.
    ForgetSudo,
    /// Checks the open document with `vtium check-config` and lists what
    /// fails.
    Check,
    /// Reads the installed files again: for Save's review, which counts
    /// what saving changes against them, and for Quit and discard, which
    /// drops the changes against them.
    Prepare,
    /// Reads the devices present again, and the connected displays'
    /// densities.
    Devices,
    /// Reads the batch the system holds again, with what else the walk of
    /// the fonts in use reads, after a save that activated or deactivated
    /// a resource, so the fonts' marks and the problems follow the save.
    Fonts,
    /// Lists the versions installed before.
    Versions,
    /// Readies the install of the font files at `paths`, the person's own,
    /// as system fonts, which the question names `name`: a family's name,
    /// or a font's.
    SystemFont { name: String, paths: Vec<PathBuf> },
}

/// A change to the shared state, which update makes in one place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// A change to the open document, which the one change function makes,
    /// writes into the draft and records as one step of the undo history.
    Document(document::Change),
    /// Hides or shows a font family in this user's Fonts list.
    FontHidden { name: String, hidden: bool },
    /// Takes the last change to the document back.
    Undo,
    /// Makes again the change the last undo took back.
    Redo,
    /// Puts this message on the message line.
    Say(super::Message),
    /// Clears the message line.
    Quiet,
    /// Asks vtium, through the terminal, for the trial of the look of this
    /// name on the live console: vtium draws the whole look, shows its
    /// banner and counts down, and `k` in the banner keeps the look for
    /// the session. The console's display group gets the look as one
    /// change that is not saved, which goes back when vtium reports that
    /// the trial went back or timed out.
    ///
    /// References:
    /// - The UI spec's rules on every screen, rules 4 and 5 (docs/design-notes/vtium-config/ui-spec/every-screen.md): Use asks vtium for the trial, vtium's banner confirms it, and the change goes back when the trial does.
    Use(String),
}

/// A request to the navigation module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    /// Opens a level of the interface tree over the tab, by the node's id,
    /// as `looks.card`.
    Open(&'static str),
    /// Closes the level open at the top.
    Close,
    /// Asks this question, and on a yes hands the tab `then`.
    Ask { question: String, then: Action },
    /// Goes to the tab `tab`, by its node's id, and highlights its item
    /// named `name`, as a look's font set is shown in the Fonts tab.
    Show { tab: &'static str, name: String },
    /// Goes to the tab `tab`, by its node's id, and hands it `action`, as
    /// the Fonts tab's Add to a font set hands the Looks tab the font to
    /// put into a font set. The commands the tab returns are made as any
    /// tab's are.
    Hand { tab: &'static str, action: Action },
}
