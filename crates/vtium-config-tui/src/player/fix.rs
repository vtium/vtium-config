//! A fix played in the open session: the macro of a problem's row of the
//! fixes table, which `[f] Fix` asks for.
//!
//! The loop plays a fix as a second source of events, ahead of any macro
//! the command line plays, through the same player. The fix plays on the
//! open document: the run is not live, it makes no scratch copy, and the
//! top row says nothing of a macro. The table's macros never press Save,
//! so the change a fix makes waits for Save as any other does, and Undo
//! takes it back. Once the macro ends, a fix that only goes to the place
//! says what to do there, and an automatic one leaves the line its action
//! said. A step that fails ends the fix with one line saying why, and F1
//! opens the player's report. A key from the terminal stops the fix, as
//! it stops any macro.
//!
//! References:
//! - ADR-1208 D11: a fix plays as a macro in the open session, on the open
//!   document, and stops before Save.
//! - ADR-1403 D11, "Problems and their fixes": what a fix says once it played.

use vtium_config_core::fixes::{Fix, words};
use vtium_config_core::ui::Message;

use super::{Options, Outcome, Pace, Player};
use crate::app::{App, Event};
use crate::port::{Next, Source};

/// One fix under way.
pub struct Playing {
    fix: Fix,
    player: Player,
    /// Whether the end of the run has been said.
    said: bool,
}

impl Playing {
    /// The fix `fix`, played at `pace`. `Err` is the line that says why
    /// the fix cannot run.
    pub fn new(fix: Fix, pace: Pace) -> Result<Playing, String> {
        let m = fix.to_macro()?;
        let player = Player::new(&m, Options::new(fix.row().file, pace))
            .map_err(|r| words::failed(&r.why))?;
        Ok(Playing {
            fix,
            player,
            said: false,
        })
    }

    /// The fix's row.
    pub fn fix(&self) -> &Fix {
        &self.fix
    }

    /// How the run went so far.
    pub fn outcome(&self) -> &Outcome {
        self.player.outcome()
    }

    /// Whether the fix is over, its end said.
    pub fn over(&self) -> bool {
        self.said
    }

    /// What the message row says once the run is over, in place of the
    /// player's own line: the row's line for what to do at the place, or
    /// nothing after an automatic fix, whose action said what it did; or
    /// why the fix cannot run.
    fn end(&self) -> Option<Message> {
        match self.player.outcome() {
            Outcome::Playing | Outcome::Stopped { .. } => None,
            Outcome::Passed => self.fix.row().then.map(|line| Message {
                line: line.to_owned(),
                more: None,
            }),
            Outcome::Failed { report, .. } => Some(Message {
                line: words::failed(&reason(report)),
                more: Some(report.clone()),
            }),
            Outcome::Refused { why, .. } => Some(Message {
                line: words::failed(why),
                more: None,
            }),
        }
    }
}

/// The reason in the first line of a failure's report, which names the
/// macro, its line and the step before it.
fn reason(report: &str) -> String {
    let first = report.lines().next().unwrap_or_default();
    // the report's first line reads `FILE:LINE: STEP: REASON`
    first
        .splitn(3, ": ")
        .nth(2)
        .map_or_else(|| first.to_owned(), str::to_owned)
}

impl Source for Playing {
    fn rested(&mut self, app: &App) -> Next {
        if self.said {
            return Next::Idle;
        }
        let next = self.player.rested(app);
        if *self.player.outcome() == Outcome::Playing {
            return next;
        }
        self.said = true;
        match self.end() {
            Some(said) => Next::Event(Event::Said(said)),
            None => Next::Idle,
        }
    }

    fn stop(&mut self) -> Option<Message> {
        if self.said {
            return None;
        }
        self.said = true;
        self.player.stop()
    }

    fn before_real(&mut self, command: &str) -> Result<(), String> {
        self.player.before_real(command)
    }

    fn left(&mut self, _app: &App, status: u8) -> u8 {
        status
    }
}
