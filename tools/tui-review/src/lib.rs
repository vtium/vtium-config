//! What the review tools of vtium-config's TUI share: the book's machine,
//! a terminal with no screen that answers as a vtium console, and the
//! play of a macro on either, which `tui-macro` runs and its test checks
//! against the design notes book.

pub mod book;
pub mod console;

use std::path::Path;

use vtium_config_core::ui::Shared;
use vtium_config_tui::app::{App, Size};
use vtium_config_tui::player::debug::Debug;
use vtium_config_tui::player::headless::{self, Headless, Played};
use vtium_config_tui::player::{Log, Options, Pace, Player};
use vtium_config_tui::port::Port;

use crate::book::Book;
use crate::console::VtiumConsole;

/// The font a vtium console shows at start, the book's look's font set.
pub const CONSOLE_FONT: &str = "cullet-mono";

/// The terminal a macro plays in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Console {
    /// A terminal that is not a vtium console, where Use says so.
    Other,
    /// A vtium console, to which Use applies a look.
    Vtium,
}

/// How a macro plays.
pub struct Play<'a> {
    /// The macro's text.
    pub text: &'a str,
    /// The macro's file name, which the player names in what it says.
    pub name: &'a str,
    pub size: Size,
    pub console: Console,
    /// The folder each `Screenshot NAME` step writes NAME.txt into, beside
    /// every step's screen as NNNN.txt.
    pub out: &'a Path,
    /// Where a rehearsal keeps its scratch copy.
    pub scratch: &'a Path,
}

/// Prints each line a live run logs.
struct Said;

impl Log for Said {
    fn line(&mut self, line: &str) -> Result<(), String> {
        println!("live log: {line}");
        Ok(())
    }
}

/// Plays `play`'s macro on `shared` and `book` through vtium-config's own
/// loop and the six tabs the binary builds, drawn without color.
///
/// A macro with a `Set Live` line plays live on the in-memory machine, so
/// Save installs the draft there. The live run leaves out
/// `Player::start`, which marks the top row LIVE, so each screen is the
/// one a person sees. The book can play from any chapter's state, changes
/// not saved included, because vtium-config opens a draft with the
/// changes it holds. Any other macro rehearses on a scratch copy, as
/// `vtium config tui --macro` rehearses it.
pub fn play(play: &Play, shared: Shared, book: &mut Book) -> Result<Played, String> {
    let parsed = vtium_config_macro::parse(play.text).map_err(|e| format!("{e}"))?;
    let live = play.text.lines().any(|l| l.trim() == "Set Live");
    let mut options = Options::new(play.name.to_owned(), Pace::Off);
    options.live = live;
    if live {
        options.log = Some(Box::new(Said));
    }
    options.debug = Some(Debug::create(play.out)?);
    options.out = Some(Box::new(std::io::stdout()));
    let mut player = Player::new(&parsed, options).map_err(|r| r.why)?;
    let tabs = vtium_config::start::tabs(false, vtium_config::start::Start::Tabs, &shared);
    let mut headless;
    let mut vtium;
    let port: &mut dyn Port = match play.console {
        Console::Other => {
            headless = Headless::at(play.size);
            &mut headless
        }
        Console::Vtium => {
            vtium = VtiumConsole::new(play.size, CONSOLE_FONT);
            &mut vtium
        }
    };
    if live {
        let mut app = App::new(tabs, shared, play.size, false);
        app.set_macro_mode(None);
        let left = vtium_config_tui::port::drive_with(port, book, app, Some(&mut player))
            .map_err(|e| format!("{e}"))?;
        return Ok(Played {
            status: left.status,
            line: left.line,
        });
    }
    headless::visible(port, tabs, shared, false, book, &mut player, play.scratch)
        .map_err(|e| format!("{e}"))
}
