//! The model of the TUI: the navigation state, the tabs, the shared state
//! every tab reads, and the size of the screen. The loop turns everything
//! that wakes it into an [`Event`] and hands it to [`App::event`], the one
//! update in [`update`], and changes the model in no other way.
//!
//! References:
//! - ADR-1206 D2: the model's four parts, the message, and one update.
//! - ADR-1206 D9: the shell holds the tabs as trait objects.

mod answers;
pub mod fix;
mod install;
pub(crate) mod keep;
pub mod update;
pub mod words;

use vtium_config_core::ui::Shared;
use vtium_config_widgets::frame::Mode;
use vtium_config_widgets::keys::{Key, Mouse, Reply};

use crate::BoxTab;
use crate::menus::{self, Line};
use crate::nav::Nav;
use crate::nav::menus::Which;

/// The smallest screen the TUI draws on: 80 columns by 25 rows.
pub const MIN_SIZE: (u16, u16) = (80, 25);

/// The node of the tab the TUI opens on: Flow, the overview of the
/// displays, the keyboards and what each one shows.
pub const FIRST_NODE: &str = "flow";

/// The node of Use's wait: vtium's banner on the console asks whether to
/// keep a look, and vtium-config waits for the outcome.
pub const USING: &str = "any.use";

/// The screen's size: its grid, and its character cell in pixels where the
/// terminal reports one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub cols: u16,
    pub rows: u16,
    pub cell_px: Option<(u32, u32)>,
}

impl Size {
    /// A grid of `cols` by `rows` with no size in pixels.
    pub const fn grid(cols: u16, rows: u16) -> Size {
        Size {
            cols,
            rows,
            cell_px: None,
        }
    }

    /// Whether the grid is below the minimum the TUI draws on.
    pub fn too_small(&self) -> bool {
        self.cols < MIN_SIZE.0 || self.rows < MIN_SIZE.1
    }
}

/// One thing that woke the loop, as the model receives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// Whether sudo can validate the session without a password.
    Sudo(bool),
    /// A key.
    Key(Key),
    /// A mouse report: the TUI reads a press of the left button.
    Mouse(Mouse),
    /// A reply to one of the TUI's requests.
    Reply(Reply),
    /// The terminal changed its size.
    Resize(Size),
    /// One of the signals the loop holds, by its number.
    Signal(i32),
    /// A wait the update asked for ended.
    Timeout,
    /// The devices connected now, which the loop read for Read devices
    /// again, or `None` where it cannot read them.
    Devices(Option<vtium_config_core::flowmodel::Present>),
    /// The font files the loop readied as system fonts, or why one of
    /// them cannot be one.
    FontReady(Result<crate::live::machine::Readied, String>),
    /// How the preview of the Flow tab's NEW PATH ended, which root's step
    /// read back from `apply`, or why none ran.
    Previewed(Result<vtium_config_core::apply::preview::Previewed, String>),
    /// What the loop read or did for Save.
    Save(crate::save::Came),
    /// The person's editor exited: the copy's text and what the check
    /// found in it, or why the editor could not run.
    Edited(Result<crate::editor::Edited, String>),
    /// Use's request did not go to the console, because a macro's live
    /// run could not log it first: the reason. Use ends, and its change
    /// goes back.
    UseUnlogged(String),
    /// A line for the message row from the macro player: where a macro
    /// stopped, ended or failed, with the failure report behind F1.
    Said(vtium_config_core::ui::Message),
    /// What `vtium check-config` found in `document`, the open document as
    /// it stood when the loop checked it, with the path its lines name the
    /// draft by; or why the check could not run.
    Checked {
        document: vtium_config_core::document::Document,
        found: Result<(vtium_config_core::drafts::Checked, std::path::PathBuf), String>,
    },
    /// What the walk of the fonts in use reads on this machine, which the
    /// loop read at start and again on Read devices again.
    FontReads(vtium_config_core::ui::shared::FontReads),
    /// The first screen shows, and the loop now reads what that screen
    /// does not need: the resources found on this machine, which the
    /// shared state holds as still to be read, and what the walk of the
    /// fonts in use reads, `None` where the machine has nothing to read.
    FirstShown(Option<vtium_config_core::ui::shared::FontReads>),
    /// What the previews read of the machine for the open document, which
    /// the loop read at start, on Read devices again and after each check.
    Facts(vtium_config_core::preview::Machine),
    /// An answer of the font helper to one of its steps.
    Helped(crate::live::helper::Helped),
}

/// The TUI's model.
pub struct App {
    nav: Nav,
    tabs: Vec<BoxTab>,
    shared: Shared,
    size: Size,
    /// Whether the screen is drawn in color, which `NO_COLOR` turns off.
    color: bool,
    /// The exit status once the TUI is leaving.
    leaving: Option<u8>,
    /// The live console's state: the questions at start, the trial of a
    /// look Use asked for, and the font readied as a system font.
    live: crate::live::State,
    /// What a macro's run makes of the document, which the top row says:
    /// a scratch copy, or LIVE. `None` while no macro plays.
    macro_mode: Option<Mode>,
    /// The `?` search as the open tab was last handed it, and that tab.
    handed: Option<(usize, vtium_config_widgets::search::Search)>,
    /// The document as it stood when the loop last checked it, whether or
    /// not the check could run, so a document is checked once.
    checked: Option<vtium_config_core::document::Document>,
    /// The fix that `[f] Fix` asked for, which the loop plays next as a
    /// macro in this session.
    fix: Option<vtium_config_core::fixes::Fix>,
    /// The Save the shell opened for `[s]` on the quit question, until its
    /// screens close.
    after_save: Option<keep::AfterSave>,
    /// Whether Quit and discard waits for the loop's read of the installed
    /// files, which goes to it in place of Save.
    discarding: bool,
    /// Save anyway's question while `[e]` on it runs the person's editor,
    /// which the editor's return asks again or answers by saving.
    anyway: Option<crate::nav::Question>,
}

impl App {
    /// The TUI on `tabs`, in the top row's order, over `shared`, on a
    /// screen of `size`, with nothing open: on the Flow tab, the tab whose
    /// node is [`FIRST_NODE`], where `tabs` holds one, and on the first
    /// tab otherwise.
    ///
    /// Where `shared` holds the resources as still to be read, the first
    /// screen's message says they are being read, until
    /// [`Event::FirstShown`] reads them.
    pub fn new(tabs: Vec<BoxTab>, mut shared: Shared, size: Size, color: bool) -> App {
        let mut nav = Nav::new(tabs.len());
        if let Some(first) = tabs.iter().position(|t| t.node() == FIRST_NODE) {
            nav.go_to(first, tabs.len());
        }
        if shared.found.pending() {
            shared.message = Some(reading());
        }
        App {
            nav,
            tabs,
            shared,
            size,
            color,
            leaving: None,
            live: crate::live::State::default(),
            macro_mode: None,
            fix: None,
            handed: None,
            checked: None,
            after_save: None,
            discarding: false,
            anyway: None,
        }
    }

    /// Reads what the first screen did not wait for, now that it shows:
    /// the resources found on this machine, where they are still to be
    /// read, and `reads`, the walk of the fonts in use. The message that
    /// said they were being read goes, and the font helper is asked about
    /// the fonts found.
    fn first_shown(
        &mut self,
        reads: Option<vtium_config_core::ui::shared::FontReads>,
    ) -> Vec<vtium_config_core::ui::Effect> {
        if self.shared.found.pending() {
            self.shared.found.again();
        }
        if let Some(reads) = reads {
            self.shared.read_fonts(reads);
        }
        if self.shared.message.as_ref() == Some(&reading()) {
            self.shared.message = None;
        }
        self.describe_found()
    }

    /// Says on the top row that a macro plays on a scratch copy, or live,
    /// and tells the live console whether Use may act.
    ///
    /// References:
    /// - ADR-1208 D5: "scratch copy" or LIVE on the top row, and Use that
    ///   says what it would apply on a scratch copy.
    pub fn set_macro_mode(&mut self, mode: Option<Mode>) {
        self.macro_mode = mode;
        // on a scratch copy, Use says what it would apply and sends
        // nothing to the console
        self.live.scratch = mode == Some(Mode::ScratchCopy);
    }

    /// The fix `[f] Fix` asked for, which the loop then plays: taking it
    /// leaves none.
    pub fn take_fix(&mut self) -> Option<vtium_config_core::fixes::Fix> {
        self.fix.take()
    }

    /// What a macro's run makes of the document, `None` while no macro
    /// plays.
    pub fn macro_mode(&self) -> Option<Mode> {
        self.macro_mode
    }

    /// Where the person is.
    pub fn nav(&self) -> &Nav {
        &self.nav
    }

    /// Goes to the tab at `index` in the top row's order, where the TUI
    /// opens on another tab than the first; an index past the last tab
    /// changes nothing.
    pub fn go_to_tab(&mut self, index: usize) {
        self.nav.go_to(index, self.tabs.len());
    }

    /// The tabs, in the top row's order.
    pub fn tabs(&self) -> &[BoxTab] {
        &self.tabs
    }

    /// The state every tab reads.
    pub fn shared(&self) -> &Shared {
        &self.shared
    }

    /// The screen's size.
    pub fn size(&self) -> Size {
        self.size
    }

    /// Whether the screen is drawn in color.
    pub fn color(&self) -> bool {
        self.color
    }

    /// The exit status, once the TUI is leaving.
    pub fn leaving(&self) -> Option<u8> {
        self.leaving
    }

    /// Whether a reply is still due, which decides whether a lone ESC at
    /// the end of a read is the Esc key or the start of a reply.
    pub fn awaiting(&self) -> bool {
        self.shared.askers.awaiting()
    }

    /// The live console's state.
    pub fn live(&self) -> &crate::live::State {
        &self.live
    }

    /// Whether a trial of a look that Use asked vtium for still runs: the
    /// step that pressed `u` ends once vtium reports how the trial went,
    /// so a macro plays its next step only then.
    pub fn trying(&self) -> bool {
        self.live.trying.is_some()
    }

    /// Whether the open document waits for `vtium check-config`: it
    /// changed since the loop last checked it. The loop checks it once the
    /// person pauses, never on each key.
    pub fn check_due(&self) -> bool {
        self.leaving.is_none() && self.checked.as_ref() != Some(self.shared.document())
    }

    /// The facts the previews read: this terminal's grid and cell, whether
    /// it draws color, a vtium console's text area, and what the shared
    /// state holds of the machine.
    pub fn facts(&self) -> vtium_config_core::preview::Facts {
        vtium_config_core::preview::Facts::of(
            &self.shared.machine,
            (usize::from(self.size.cols), usize::from(self.size.rows)),
            self.size.cell_px,
            self.color,
            self.live.text_area,
        )
    }

    /// The node of the interface tree the person is on: Use's wait while
    /// vtium's banner asks whether to keep a look, below the minimum size
    /// too.
    pub fn node(&self) -> &'static str {
        if self.live.trying.is_some() {
            return USING;
        }
        self.nav.node(&self.tabs, self.size.too_small())
    }

    /// The line the TUI prints on the shell after it leaves, while the
    /// document holds changes that are not saved: how many wait, and that
    /// vtium-config opens them again.
    ///
    /// References:
    /// - ADR-1403 D11, "Quitting, Ctrl-C and the signals": one line on
    ///   leaving says how many changes wait.
    /// - ADR-1208 D5: quitting a scratch copy throws it away without a
    ///   question, so no line follows.
    pub fn farewell(&self) -> Option<String> {
        // a scratch copy goes with the run, so nothing of the person's
        // waits
        if self.macro_mode == Some(Mode::ScratchCopy) {
            return None;
        }
        let document = self.shared.document();
        let n = document.count();
        (n > 0).then(|| words::farewell(document.name(), n))
    }
}

/// The message the first screen shows while the resources on this
/// machine are still to be read.
fn reading() -> vtium_config_core::ui::Message {
    vtium_config_core::ui::Message {
        line: words::READING.to_owned(),
        more: None,
    }
}

/// The lines of the menu `which` over the open tab: File's, Actions' with
/// the tab's own items after them, or `more`, the buttons the action bar
/// has no room for.
pub(crate) fn menu_lines(
    shared: &Shared,
    tab: Option<&BoxTab>,
    which: Which,
    more: &[Line],
) -> Vec<Line> {
    let cx = menus::Context { shared };
    match which {
        Which::File => menus::file::lines(&cx),
        Which::Actions => {
            let items = tab.map(|t| t.menu_items(shared)).unwrap_or_default();
            let own = tab.and_then(|t| t.own_font(shared));
            let mut lines = menus::actions::lines(items, tab.map(|t| t.node()), own.is_some());
            if shared.sudo_available {
                lines.push(Line::Choice(menus::Choice::acting(
                    vtium_config_widgets::menu::Item::new(menus::words::FORGET_SUDO).letter('f'),
                    menus::actions::FORGET_SUDO,
                )));
            }
            lines
        }
        Which::More => more.to_vec(),
    }
}
