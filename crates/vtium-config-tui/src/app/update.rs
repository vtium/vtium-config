//! The one update, [`App::event`]. A key goes to the navigation module,
//! which moves where its row says and answers with what follows: an action
//! for the open tab, or one for the shell's own handler. The open tab's
//! update returns commands; update applies their changes to the shared
//! state in one place, through the document's one change function, which
//! records each change as one step of the undo history; then it hands
//! their requests to the navigation module; then it returns their effects
//! to the loop.
//!
//! [`route`] says who acts on each row of the key table: the open tab, the
//! shell, or nobody yet. The shell's handlers of Show changes, Edit as
//! text, History and Revert to saved route to their modules,
//! [`crate::changes`], [`crate::editor`], [`crate::history`] and
//! [`crate::revert`]. A later card builds a row of the shell's by
//! giving it a [`Route`] here and its handler in `App::shell`; the File
//! menu's item for that row then stops being greyed out.
//!
//! A reply, the end of a wait and the first resize go to the live
//! console's module, [`crate::live`]. While vtium's banner asks whether to
//! keep a look that Use tries, vtium reads the keys itself: a key or a
//! click that still reaches vtium-config does nothing, apart from Ctrl-C.
//! `q` asks first while changes are not saved (`app/keep.rs`), and Ctrl-C
//! stops at once wherever the person is, a question included. Quitting
//! gives the console nothing back, and from then on only the replies due,
//! the end of the wait and a signal still count.
//!
//! References:
//! - ADR-1206 D2: update hands a key to the navigation module, routes the
//!   action, and applies changes, then requests, then returns effects.
//! - ADR-1206 D3: the undo history lives in the shared state, and every
//!   change passes the one place that records it.
//! - ADR-1403 D11, "Undo and redo": Ctrl+Z and Ctrl+Y act on the document
//!   and do nothing while a value is typed, in a menu or in Save's review.
//! - ADR-1403 D11, "Quitting, Ctrl-C and the signals", and its note of
//!   2026-11-29: `q` and File › Quit ask first while changes are not
//!   saved, and Ctrl-C and the signals quit without asking.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rules 7 and
//!   10: the question's Quit and discard drops every change not saved,
//!   and Ctrl+C stops at once at a question too, the draft keeping every
//!   change.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rules 4 and
//!   10: vtium's banner answers Use, and leaving gives the console
//!   nothing back.

use vtium_config_core::ui::{Action, Change, Command, Effect, Live, Op, Request};

use super::{App, Event, menu_lines, words};
use crate::live::{self, leave, using};
use crate::menus::{self, Line, Submenu, actions};
use crate::nav::menus::Which;
use crate::nav::{Here, Step, pressed};
use crate::save::{self, Press};
use crate::sheets::{self, Act, Sheet};
use crate::view;
use vtium_config_core::fixes::{Fix, Kind};
use vtium_config_widgets::frame::Mode;
use vtium_config_widgets::keys::{Code, Key};

/// The question before Use of a look whose font set lacks a font.
///
/// References:
/// - ADR-1403 D11, its note of 2026-12-03: `[u]` Use on such a look asks first: Use anyway, Go to the font set, or Cancel.
pub const LACKS_QUESTION: &str = "any.question.missing-font";

/// The Flow tab's node, which asks for a path's preview and hears how it
/// ended.
const FLOW: &str = "flow";

/// The row of the Flow tab's `p`, which carries how the preview ended
/// back to the tab.
const FLOW_PREVIEW: &str = "p.view.flow";

/// Who acts on a row of the key table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// The open tab's update.
    Tab,
    /// The shell undoes the last change to the document.
    Undo,
    /// The shell redoes the change the last undo took back.
    Redo,
    /// `q` or File › Quit: the shell quits, and asks first while changes
    /// are not saved.
    Quit,
    /// Ctrl-C, wherever the person is, a question included: the shell
    /// stops at once and asks nothing, as on SIGINT, and the draft keeps
    /// every change.
    Stop,
    /// `[q]` on the quit question, Quit and discard: the shell drops every
    /// change not saved, as Revert to saved does, and quits.
    Discard,
    /// `u` on the screen below the minimum size: the console gets back the
    /// font and size it had when vtium-config started or last saved.
    GiveBack,
    /// `[s]` on the quit question: Save's review, then the quit once the
    /// save went through.
    SaveThenQuit,
    /// Actions › Read devices again: the loop reads the devices and the
    /// resources again.
    Devices,
    /// Actions › Forget sudo authorization.
    ForgetSudo,
    /// `[F5]` on the Fonts tab: the shell reads the font folders again,
    /// and the font helper describes the new and changed font files.
    ReadFonts,
    /// Actions › Install as a system font…: the loop readies the font file
    /// the open tab highlights, and the shell asks before it installs it.
    SystemFont,
    /// The answer to the question before a system font is installed: the
    /// install becomes one change of the document, which activates the
    /// fonts too where it is `true`, the yes.
    InstallFont(bool),
    /// Enter on the question before Use of a look whose font set lacks a
    /// font: Use goes on.
    UseAnyway,
    /// `[f]` on that question: open the set on the missing role.
    GoToSet,
    /// F1: help for what is highlighted.
    About,
    /// Ctrl+F: Find, which closes a menu first.
    Find,
    /// Alt+P, or a click on the problems count: the Problems list.
    Problems,
    /// `[p]` on Save anyway's question: the Problems list under the
    /// question, which Esc there asks again.
    AnywayProblems,
    /// `[e]` on Save anyway's question: the loop runs the person's editor,
    /// and its return asks the question again or goes on with the save.
    AnywayEdit,
    /// `[f] Fix` on a screen that shows a problem: the fix the open tab
    /// answers for it plays.
    Fix,
    /// File › New….
    New,
    /// File › Open ›'s entry, or Manage configurations….
    Open,
    /// A yes to the Manage sheet's question: deletes the configuration it
    /// named.
    Delete,
    /// Save's keys: the review, the restart question and the last screen.
    Save(crate::save::Press),
    /// File › Show changes, or a click on the count not saved; carrying a
    /// line of vtium.conf, the whole file at it.
    Changes,
    /// File › Edit as text… or `e` in Show changes: the loop runs the
    /// person's editor.
    Edit,
    /// File › Revert to saved…: asks first.
    Revert,
    /// The yes to Revert's question.
    Reverted,
    /// An entry of File › History ›: the version's sheet.
    Version,
    /// View changes on the version's sheet.
    ViewVersion,
    /// Use this snapshot on the version's sheet.
    UseVersion,
    /// The row is the shell's, and does nothing where it acts, as Ctrl+Z
    /// while a value is typed.
    Nothing,
    /// The row is the shell's, and the card that builds it has not landed
    /// yet: the message line says so, naming what the row opens.
    Unbuilt(&'static str),
}

/// The row of `[F5]` on the Fonts tab, which reads the font folders again.
pub const READ_FONTS: &str = "f5.view.fonts";

/// Who acts on the row `id`.
pub fn route(id: &str) -> Route {
    match id {
        "ctrl-z.view" | "ctrl-z.layer" => Route::Undo,
        "ctrl-y.view" | "ctrl-y.layer" => Route::Redo,
        "q.view" | "q.layer" | "q.too-small" => Route::Quit,
        "ctrl-c.any" | "ctrl-c.too-small" | "ctrl-c.question" => Route::Stop,
        super::keep::DISCARD => Route::Discard,
        "u.too-small" => Route::GiveBack,
        super::keep::SAVE_THEN_QUIT => Route::SaveThenQuit,
        actions::READ_DEVICES => Route::Devices,
        actions::FORGET_SUDO => Route::ForgetSudo,
        READ_FONTS => Route::ReadFonts,
        actions::SYSTEM_FONT => Route::SystemFont,
        live::USE_ANYWAY => Route::UseAnyway,
        live::GO_TO_SET => Route::GoToSet,
        live::INSTALL_FONT => Route::InstallFont(true),
        live::INSTALL_ONLY => Route::InstallFont(false),
        menus::file::NEW => Route::New,
        crate::revert::OPEN => Route::Revert,
        crate::revert::YES => Route::Reverted,
        // the count not saved opens Show changes too
        crate::changes::OPEN | "click-facts.view" => Route::Changes,
        crate::history::PICK => Route::Version,
        crate::history::VIEW => Route::ViewVersion,
        crate::history::USE => Route::UseVersion,
        "e.layer.changes" => Route::Edit,
        save::PROBLEMS => Route::AnywayProblems,
        save::EDIT => Route::AnywayEdit,
        "enter.layer.menu.open" => Route::Open,
        "alt-p.view" => Route::Problems,
        _ if vtium_config_widgets::tab::FIX_ROWS.contains(&id) => Route::Fix,
        crate::sheets::manage::DELETE => Route::Delete,
        "q.typing" => Route::Tab,
        "ctrl-s.layer.save" => Route::Save(Press::Save),
        save::ANYWAY => Route::Save(Press::Anyway),
        "y.layer.save-restart" => Route::Save(Press::Restart(true)),
        "n.layer.save-restart" => Route::Save(Press::Restart(false)),
        "enter.layer.save-done" => Route::Save(Press::Done),
        _ if id.starts_with("ctrl-s.") => Route::Save(Press::Open),
        // F1 does nothing while a value is typed, in a menu, over its own
        // help, and on the Help tab, whose topics are in view
        "f1.typing" | "f1.layer.menu" | "f1.layer.about" | "f1.view.help" => Route::Nothing,
        _ if id.starts_with("f1.") => Route::About,
        "ctrl-f.typing" => Route::Nothing,
        _ if id.starts_with("ctrl-f.") => Route::Find,
        _ if SHELL.iter().any(|p| id.starts_with(p)) || id.ends_with(".too-small") => {
            Route::Nothing
        }
        _ => Route::Tab,
    }
}

/// The exit status of a process that SIGINT stopped: 128 and the
/// signal's number, 2.
const SIGINT_STATUS: u8 = 130;

/// The rows that are the shell's, by the start of their ids: the keys
/// that are the same everywhere, and the top row's, the menus' and the
/// questions' keys and clicks.
const SHELL: &[&str] = &[
    "tab.",
    "shift-tab.",
    "ctrl-z.",
    "ctrl-y.",
    "ctrl-c.",
    "q.",
    "period.",
    "alt-",
    "f10.",
    "click-menu.",
    "click-tab.view",
    "click-button.",
    "click-item.",
    "click-outside.",
    "y.question",
    "n.question",
    "esc.question",
    "other.question",
    "question.",
];

/// Whether the shell acts on the row `id` today: the File menu greys out
/// an item whose row it does not.
pub fn handled(id: &str) -> bool {
    !matches!(route(id), Route::Unbuilt(_))
}

impl App {
    /// Acts on `event`, and returns what the loop is to do. The first
    /// resize, which the loop hands over before anything else, asks the
    /// terminal what it is. While the TUI leaves, only the replies due, the
    /// end of the wait and a signal still count. After each event the font
    /// states are worked out again where the event changed what they judge
    /// from, such as a change of the document, Undo, a Save's end, F5's
    /// read, the font helper's descriptions or another document opened, so
    /// every tab, sheet and question reads them as the event left them.
    /// Then the open tab gets the `?` search as it now stands, and its
    /// preview is asked for. All of it measures text by the console's
    /// `cluster-width` rule that the shared state read at start, so the
    /// rows a list counts are the rows the view draws.
    ///
    /// References:
    /// - ADR-1206 D2, its note of 2026-11-28: one step of update recomputes the font states, and nothing else does.
    pub fn event(&mut self, event: Event) -> Vec<Effect> {
        let _rule = self.shared.measure();
        let fonts = self.shared.found.fonts.stamp();
        let mut effects = self.handle(event);
        effects.extend(self.settle_save());
        self.shared.refresh_fonts();
        if self.leaving.is_none() {
            if fonts != self.shared.found.fonts.stamp() {
                self.nav.described(&self.tabs, &self.shared);
            }
            self.hand_search();
            effects.extend(self.preview());
        }
        effects
    }

    /// The loop has drawn a frame. A tab places its preview in the viewer
    /// it was last drawn in, so a tab that a key opened previews nowhere
    /// until this frame lays it out: its preview is asked for now, without
    /// waiting for another key. `None` where the preview and the line
    /// beside it stay as they were, so the frame on the screen is current;
    /// otherwise the effects, after which the loop draws again.
    pub fn drawn(&mut self) -> Option<Vec<Effect>> {
        let _rule = self.shared.measure();
        if self.leaving.is_some() {
            return None;
        }
        let line = self.shared.pictures.line.clone();
        let effects = self.preview();
        (!effects.is_empty() || self.shared.pictures.line != line).then_some(effects)
    }

    fn handle(&mut self, event: Event) -> Vec<Effect> {
        if let Some(status) = self.leaving {
            return match event {
                Event::Reply(reply) => live::reply(&mut self.shared, &mut self.live, reply),
                Event::Timeout => live::timeout(&mut self.shared, &mut self.live),
                Event::Signal(_) => vec![Effect::Exit(status)],
                _ => Vec::new(),
            };
        }
        match event {
            Event::Sudo(available) => {
                self.shared.sudo_available = available;
                Vec::new()
            }
            Event::Key(key) => {
                // the message says what the last key did, until the next,
                // and F1 opens the rest of a message that has more
                let more = self
                    .shared
                    .message
                    .as_ref()
                    .is_some_and(|m| m.more.is_some());
                if !(more && key == Key::plain(Code::F(1))) {
                    self.shared.message = None;
                }
                if self.live.trying.is_some() {
                    return self.use_key(&key);
                }
                if self.take_up_draft() {
                    return Vec::new();
                }
                let step = self.navigate(|nav, here, _| nav.key(&key, here));
                self.follow(step)
            }
            Event::Mouse(mouse) => {
                let Some(at) = pressed(&mouse) else {
                    return Vec::new();
                };
                self.shared.message = None;
                // a click while vtium's banner asks does nothing
                if self.live.trying.is_some() {
                    return Vec::new();
                }
                if self.take_up_draft() {
                    return Vec::new();
                }
                if self.nav.menu().is_none()
                    && let Some(area) = crate::view::sudo_badge(self)
                    && area.contains(at)
                {
                    return vec![Effect::Desk(Op::ForgetSudo)];
                }
                let step = self.navigate(|nav, here, shown| {
                    nav.click(
                        at,
                        shown.frame.places(),
                        &shown.bar,
                        shown.menu.as_ref().map(|m| m.layout.places()),
                        here,
                    )
                });
                self.follow(step)
            }
            Event::Resize(size) => {
                self.size = size;
                let grid = (usize::from(size.cols), usize::from(size.rows));
                live::resized(&mut self.shared, &mut self.live, grid)
            }
            Event::Signal(n) => self.quit(u8::try_from(n.saturating_add(128)).unwrap_or(1)),
            Event::Reply(reply) => {
                let asking = self.shared.console.live == Live::Asking;
                let stamp = self.shared.documents.stamp();
                let mut out = live::reply(&mut self.shared, &mut self.live, reply);
                // a trial that went back took Use's change back
                if self.shared.documents.stamp() != stamp {
                    self.refresh();
                }
                if asking && self.shared.console.live != Live::Asking {
                    out.extend(self.started());
                }
                out
            }
            Event::Timeout => {
                let asking = self.shared.console.live == Live::Asking;
                let mut out = live::timeout(&mut self.shared, &mut self.live);
                if asking {
                    out.extend(self.started());
                }
                out
            }
            Event::Devices(present) => {
                self.devices(present);
                self.describe_found()
            }
            Event::FontReady(ready) => {
                self.font_ready(ready);
                Vec::new()
            }
            // the Flow tab, which asked for the preview, adds the path
            // where k kept it
            Event::Previewed(done) => self.request(Request::Hand {
                tab: FLOW,
                action: Action {
                    row: FLOW_PREVIEW,
                    carries: vtium_config_core::ui::Carries::Previewed(done),
                },
            }),
            // the read of the installed files that Quit and discard asked
            // for
            Event::Save(crate::save::Came::Read(read)) if self.discarding => {
                self.discarding = false;
                self.discard_read(read)
            }
            Event::Save(came) => {
                self.save_came(&came);
                let scratch = self.macro_mode == Some(Mode::ScratchCopy);
                let mut out = save::came(came, &mut self.shared, &mut self.nav, scratch);
                // the fonts a save installed as system fonts are described
                out.extend(self.describe_found());
                out
            }
            Event::UseUnlogged(why) => {
                using::unlogged(&mut self.shared, &mut self.live, why);
                self.refresh();
                Vec::new()
            }
            Event::Said(said) => {
                self.shared.message = Some(said);
                Vec::new()
            }
            Event::Edited(done) => self.edited(done),
            Event::Checked { document, found } => {
                if let Ok((checked, shown)) = found
                    && &document == self.shared.document()
                {
                    self.shared.checked(checked, shown);
                    save::checked(&self.shared, &mut self.nav);
                    self.refresh_problems();
                }
                self.checked = Some(document);
                Vec::new()
            }
            Event::FontReads(reads) => {
                self.shared.read_fonts(reads);
                Vec::new()
            }
            Event::FirstShown(reads) => self.first_shown(reads),
            Event::Facts(machine) => {
                self.shared.machine = machine;
                Vec::new()
            }
            Event::Helped(answer) => self.helped(answer),
        }
    }

    /// Hands the open tab the `?` search after a key or a click changed it,
    /// and `None` once it closes. The search filters the tab it opened
    /// over, so going to another tab closes it and clears that tab's
    /// filter.
    ///
    /// References:
    /// - ADR-1206 D3, "One search component": the navigation state holds
    ///   the search, and each tab keeps the indexes that match.
    fn hand_search(&mut self) {
        let tab = self.nav.tab();
        if let Some((left, _)) = self.handed.take_if(|(t, _)| *t != tab) {
            self.nav.close_search();
            if let Some(t) = self.tabs.get_mut(left) {
                t.filtered(&self.shared, None);
            }
        }
        let now = self.nav.search();
        if now == self.handed.as_ref().map(|(_, s)| s) {
            return;
        }
        if let Some(t) = self.tabs.get_mut(tab) {
            t.filtered(&self.shared, now);
        }
        self.handed = now.map(|s| (tab, s.clone()));
    }

    /// A key while vtium's banner asks whether to keep a look that Use
    /// tries. vtium reads the keys of the console itself, so a key that
    /// still reaches vtium-config does nothing, and the message row keeps
    /// saying where to answer. Ctrl+C stops vtium-config at once: the
    /// trial goes on in vtium's banner, and the draft keeps the change.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 10: Ctrl+C stops vtium-config at once, and a trial that runs goes on in vtium's banner.
    fn use_key(&mut self, key: &Key) -> Vec<Effect> {
        if *key == Key::ctrl('c') {
            return self.stop();
        }
        if let Some(t) = &self.live.trying {
            self.shared.message = Some(live::words::trying(&t.look));
        }
        Vec::new()
    }

    /// Lays the screen out as the view draws it, then hands the navigation
    /// module its state and what it reads.
    pub(super) fn navigate(
        &mut self,
        act: impl FnOnce(&mut crate::nav::Nav, &Here<'_>, &view::Layout) -> Step,
    ) -> Step {
        let shown = view::layout(self);
        let App {
            nav,
            tabs,
            shared,
            size,
            ..
        } = self;
        let open = tabs.get(nav.tab());
        let menu = |which: Which| menu_lines(shared, open, which, &shown.more);
        let submenu =
            |which: Submenu| -> Vec<Line> { menus::submenu(which, &menus::Context { shared }) };
        let here = Here {
            tabs,
            menu: &menu,
            submenu: &submenu,
            too_small: size.too_small(),
        };
        act(nav, &here, &shown)
    }

    /// Carries out what the navigation module answered.
    pub(super) fn follow(&mut self, step: Step) -> Vec<Effect> {
        match step {
            Step::Nothing => Vec::new(),
            // the question before a system font is the shell's own
            Step::Tab(action) if matches!(route(action.row), Route::InstallFont(_)) => {
                self.shell(action)
            }
            Step::Tab(action) => self.tab_acts(action),
            Step::Shell(action) => self.shell(action),
            Step::Sheet(act) => self.sheet(act),
        }
    }

    /// Hands `action`, from a key, a click or a menu, to the open tab, and
    /// gives the effects of what it returns. Where the tab says that the
    /// action acted on the highlighted line of its list (`Tab::act`), a
    /// search's filter kept over the list closes, and the tab lists every
    /// item again with the highlight still on that line.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 12:
    ///   a search's filter closes once the person acts on a line it found.
    fn tab_acts(&mut self, action: Action) -> Vec<Effect> {
        let kept = self.nav.search().is_some_and(|s| !s.typing());
        let Some(tab) = self.tabs.get_mut(self.nav.tab()) else {
            return Vec::new();
        };
        let acted = tab.act(&self.shared, action);
        // a pick that shows another list, as another group in the
        // Effects tab, leaves the search nothing to filter, so it
        // closes, and the tab lists every item of the new list
        let list = tab.searchable().map(|l| l.count());
        if let (Some(search), Some(count)) = (self.nav.search(), list)
            && search.count() != count
        {
            self.nav.close_search();
        }
        let out = self.apply(acted.commands);
        if kept && acted.on_line && self.nav.search().is_some_and(|s| !s.typing()) {
            self.nav.close_search();
        }
        out
    }

    /// The shell's own handler of an action.
    fn shell(&mut self, action: Action) -> Vec<Effect> {
        match route(action.row) {
            Route::Undo => self.apply(vec![Command::Change(Change::Undo)]),
            Route::Redo => self.apply(vec![Command::Change(Change::Redo)]),
            Route::Quit => self.ask_quit(),
            Route::Stop => self.stop(),
            Route::Discard => self.discard(),
            Route::GiveBack => crate::live::leave::give_back(&mut self.shared),
            Route::SaveThenQuit => self.save_then_quit(),
            Route::Devices => vec![Effect::Desk(Op::Devices)],
            Route::ForgetSudo => vec![Effect::Desk(Op::ForgetSudo)],
            Route::ReadFonts => self.read_fonts(),
            Route::SystemFont => {
                let own = self
                    .tabs
                    .get(self.nav.tab())
                    .and_then(|t| t.own_font(&self.shared));
                match own {
                    Some(path) => vec![Effect::Desk(Op::SystemFont {
                        name: path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default(),
                        paths: vec![path],
                    })],
                    None => {
                        self.shared.say(words::install_acts(live::words::NOT_OWN));
                        Vec::new()
                    }
                }
            }
            Route::InstallFont(activate) => {
                self.install_fonts(activate);
                Vec::new()
            }
            Route::About => {
                self.about();
                Vec::new()
            }
            Route::Find => {
                self.find();
                Vec::new()
            }
            Route::Fix => self.fix_shown(),
            Route::UseAnyway => match self.live.lacking.take() {
                Some((look, _)) => {
                    let out = using::use_look(&mut self.shared, &mut self.live, &look);
                    self.refresh();
                    out
                }
                None => Vec::new(),
            },
            Route::GoToSet => match self.live.lacking.take() {
                Some((_, set)) => self.fix(Fix::with(Kind::FontMissing, &set)),
                None => Vec::new(),
            },
            Route::Problems => {
                self.nav
                    .open_sheet(Sheet::Problems(sheets::Problems::of(&self.shared)));
                Vec::new()
            }
            Route::New => {
                self.new_sheet();
                Vec::new()
            }
            Route::Open => {
                self.open(action);
                Vec::new()
            }
            Route::Delete => {
                self.delete();
                Vec::new()
            }
            Route::Save(press) => save::press(press, &mut self.shared, &mut self.nav),
            Route::Changes => {
                self.show_changes(&action);
                Vec::new()
            }
            Route::Edit => {
                self.anyway = None;
                self.editor()
            }
            Route::AnywayProblems => {
                let list = sheets::Problems::of(&self.shared);
                let list = match self.nav.take_parked() {
                    Some(question) => list.under(question),
                    None => list,
                };
                self.nav.open_sheet(Sheet::Problems(list));
                Vec::new()
            }
            Route::AnywayEdit => {
                self.anyway = self.nav.take_parked();
                self.editor()
            }
            Route::Revert => {
                match crate::revert::ask(self.shared.document()) {
                    crate::revert::Ask::Question(q) => {
                        self.nav.ask(q, Action::of(crate::revert::YES));
                    }
                    crate::revert::Ask::Nothing(said) => self.shared.say(said.to_owned()),
                }
                Vec::new()
            }
            Route::Reverted => {
                let (change, said) = crate::revert::revert(self.shared.document());
                self.document_change(change, said);
                Vec::new()
            }
            Route::Version => {
                self.version(&action);
                Vec::new()
            }
            Route::ViewVersion => {
                if let Some(view) = crate::history::view::of_top(self.nav.sheets(), &self.shared) {
                    self.nav.open_sheet(Sheet::Changes(view));
                }
                Vec::new()
            }
            Route::UseVersion => {
                if let Some(Sheet::Version(v)) = self.nav.sheets().last() {
                    let (change, said) = crate::history::use_version(v.version());
                    self.nav.close_sheet();
                    self.document_change(change, said);
                }
                Vec::new()
            }
            Route::Nothing => Vec::new(),
            Route::Unbuilt(what) => {
                self.shared.say(words::not_built(what));
                Vec::new()
            }
            Route::Tab => self.follow(Step::Tab(action)),
        }
    }

    /// Applies `commands`: every change to the shared state first, in the
    /// one place, then every request to the navigation module; and returns
    /// the effects for the loop.
    pub(super) fn apply(&mut self, commands: Vec<Command>) -> Vec<Effect> {
        let mut effects = Vec::new();
        let mut requests = Vec::new();
        for command in commands {
            match command {
                Command::Change(change) => effects.extend(self.change(change)),
                Command::Request(request) => requests.push(request),
                Command::Effect(effect) => effects.push(effect),
            }
        }
        for request in requests {
            effects.extend(self.request(request));
        }
        effects
    }

    /// The one place a change reaches the shared state. A change to the
    /// document goes through its one change function, which writes the
    /// draft and records one step of the undo history; a refusal goes on
    /// the message line. Use gives the look to the console's display group
    /// through the same function, and returns its request for the loop to
    /// write.
    fn change(&mut self, change: Change) -> Vec<Effect> {
        match change {
            Change::Document(change) => {
                let _ = self.shared.change(change);
                self.refresh();
            }
            Change::FontHidden { name, hidden } => {
                if let Err(why) = self.shared.documents.set_font_hidden(&name, hidden) {
                    self.shared.say(why);
                }
            }
            Change::Undo => {
                self.shared.undo();
                self.refresh();
            }
            Change::Redo => {
                self.shared.redo();
                self.refresh();
            }
            Change::Say(message) => self.shared.message = Some(message),
            Change::Quiet => self.shared.message = None,
            // a look whose font set lacks a font asks first, and goes on
            // only on Enter: the console would draw the set without it
            Change::Use(look) => {
                match vtium_config_core::fontuse::lacks::of_look(&self.shared, &look) {
                    Some((set, fonts)) => {
                        let question = live::words::use_lacks(&look, &set, &fonts);
                        self.live.lacking = Some((look, set));
                        self.nav.ask_with(
                            LACKS_QUESTION,
                            question,
                            Action::of(live::USE_ANYWAY),
                            Action::of(live::GO_TO_SET),
                        );
                    }
                    None => {
                        let out = using::use_look(&mut self.shared, &mut self.live, &look);
                        self.refresh();
                        return out;
                    }
                }
            }
        }
        Vec::new()
    }

    /// A tab's request to the navigation module, and the effects of what
    /// a tab handed an action returns.
    fn request(&mut self, request: Request) -> Vec<Effect> {
        match request {
            Request::Open(node) => self.nav.open_level(node),
            Request::Close => self.nav.close_level(),
            Request::Ask { question, then } => self.nav.ask(question, then),
            Request::Show { tab, name } => {
                if let Some(i) = self.tab_at(tab) {
                    self.nav.go_to(i, self.tabs.len());
                    if let Some(t) = self.tabs.get_mut(i) {
                        t.show(&self.shared, &name);
                    }
                }
            }
            Request::Hand { tab, action } => {
                let Some(i) = self.tab_at(tab) else {
                    return Vec::new();
                };
                self.nav.go_to(i, self.tabs.len());
                let commands = match self.tabs.get_mut(i) {
                    Some(t) => t.update(&self.shared, action),
                    None => Vec::new(),
                };
                return self.apply(commands);
            }
        }
        Vec::new()
    }

    /// The tab whose own node is `tab`, such as `looks`, whatever level is
    /// open in it or whichever node it is on now, such as
    /// `looks-resources`.
    pub(super) fn tab_at(&self, tab: &str) -> Option<usize> {
        self.tabs.iter().position(|t| tab_of(t.node()) == tab)
    }

    /// Leaves with `status`. The draft already holds every change. Where
    /// Use changed the console's font and no save made it the
    /// configuration's, the console gets its start font back first, and
    /// the TUI leaves once the console answers or the wait ends.
    /// Ctrl-C, the key: vtium-config stops as SIGINT stops it, with
    /// SIGINT's exit status, 130. A macro's run exits only 0, 1 or 2, so
    /// there the key exits 0, and the macro's outcome decides the status.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 10:
    ///   vtium-config treats the key Ctrl+C and the signal SIGINT alike.
    /// - ADR-1208 D4: a macro's run exits 0, 1 or 2.
    fn stop(&mut self) -> Vec<Effect> {
        if self.macro_mode.is_some() {
            self.quit(0)
        } else {
            self.quit(SIGINT_STATUS)
        }
    }

    pub(super) fn quit(&mut self, status: u8) -> Vec<Effect> {
        self.leaving = Some(status);
        leave::leave(&mut self.shared, &mut self.live, status)
    }

    /// What Read devices again found: the devices connected now, which
    /// replace those the Flow tab placed, and the resources read again.
    /// The message line names what came and what went.
    ///
    /// References:
    /// - ADR-1403 D7: Read devices again reads the connected displays and
    ///   input devices again.
    /// - ADR-1205 D3: the resources are read again on Read devices again,
    ///   and on no key.
    fn devices(&mut self, present: Option<vtium_config_core::flowmodel::Present>) {
        let Some(present) = present else {
            self.shared.message = Some(live::words::devices_unread());
            return;
        };
        let name = |d: &vtium_settings::Identity| {
            d.connector
                .clone()
                .or_else(|| d.name.clone())
                .unwrap_or_else(|| words::A_DEVICE.to_owned())
        };
        let old = &self.shared.present.devices;
        let came: Vec<String> = present
            .devices
            .iter()
            .filter(|d| !old.contains(d))
            .map(name)
            .collect();
        let went: Vec<String> = old
            .iter()
            .filter(|d| !present.devices.contains(d))
            .map(name)
            .collect();
        self.shared.present = present;
        self.shared.found.again();
        self.shared.message = Some(live::words::devices(&came, &went));
    }

    /// `[F5]` on the Fonts tab: reads every folder again, says how many
    /// font files came and went, and asks the font helper about every font
    /// file again, while each keeps its description on screen. The
    /// describing step's cache answers for the files that did not change,
    /// so only new and changed files cost the font helper's time. The
    /// batch is read again too, since a package that installs a font may
    /// also activate it.
    ///
    /// References:
    /// - ADR-1205 D3: the font helper describes the font files while the TUI goes on reading keys.
    /// - ADR-1206 D10, "Responsive on a small board": the folders are read on this key, never on a keypress that filters or moves.
    fn read_fonts(&mut self) -> Vec<Effect> {
        let paths = |fonts: &vtium_config_core::found::Fonts| -> std::collections::BTreeSet<std::path::PathBuf> {
            fonts.files().iter().map(|f| f.path().to_path_buf()).collect()
        };
        let before = paths(&self.shared.found.fonts);
        self.shared.found.again();
        self.shared.found.fonts.ask_again();
        let after = paths(&self.shared.found.fonts);
        let came = after.difference(&before).count();
        let went = before.difference(&after).count();
        self.shared.message = Some(live::words::fonts_read(came, went));
        let mut out = vec![Effect::Desk(Op::Fonts)];
        out.extend(self.describe_found());
        out
    }
}

/// The columns of the viewer that F1's sheet keeps for its box and its
/// borders around the lines of a Help topic.
const ABOUT_MARGIN: u16 = 6;

/// The shell's handlers of the sheets' rows and of what the sheets ask
/// for; the sheets themselves are in [`crate::sheets`].
impl App {
    /// F1: the rest of the message where it has more, else the full text
    /// behind the highlighted line of the sheet on top or of the open tab,
    /// else every key of the screen the person is on: the Help tab's topic
    /// for the screen where a tab gives one, else the node's keys.
    fn about(&mut self) {
        let under = self.nav.under_menu(&self.tabs, self.size.too_small());
        let top = self.nav.sheets().last();
        let tab = self.tabs.get(self.nav.tab());
        let more = self.shared.message.as_ref().and_then(|m| m.more.clone());
        // the sheet's lines fit inside its box in the viewer
        let width = view::layout(self)
            .frame
            .regions()
            .viewer
            .width
            .saturating_sub(ABOUT_MARGIN);
        let cols = usize::from(width);
        let about = if let Some(more) = more {
            sheets::About::text(sheets::words::MESSAGE, &more, cols)
        } else if let Some(sheet) = top {
            match sheet.full_text() {
                Some((title, text)) => sheets::About::text(title, &text, cols),
                None => sheets::About::keys(&sheet.title(), under, cols, &|row| sheet.means(row)),
            }
        } else {
            let name = tab.map_or("", |t| t.name());
            let topic = || self.tabs.iter().find_map(|t| t.keys_help(under, width));
            match tab.and_then(|t| t.full_text(&self.shared)) {
                Some(text) => sheets::About::text(name, &text, cols),
                None => match topic() {
                    Some(lines) => sheets::About::topic(name, lines),
                    None => sheets::About::keys(name, under, cols, &|_| None),
                },
            }
        };
        self.nav.open_sheet(Sheet::About(about));
    }

    /// Ctrl+F where nothing in front offers the search, or in a search
    /// row: opens Find over what is open, with every tab's items read
    /// once, and with what the search row held typed into Find's entry.
    /// Opening a sheet closes a menu first.
    ///
    /// References:
    /// - ADR-1403 D11, its note of 2026-12-02: Ctrl+F in the search row opens Find with what was typed.
    fn find(&mut self) {
        let typed = view::search_shown(self)
            .filter(|s| s.typing())
            .map(|s| s.entry().to_owned())
            .unwrap_or_default();
        let found = self
            .tabs
            .iter()
            .enumerate()
            .map(|(i, t)| (i, t.name(), t.find_items(&self.shared)))
            .collect();
        let mut find = sheets::Find::new(found);
        find.type_in(&typed);
        self.nav.open_sheet(Sheet::Find(find));
    }

    /// File › New…, offering the machine's hostname as the name.
    fn new_sheet(&mut self) {
        let doc = self.shared.document();
        let taken = self
            .shared
            .documents
            .desk()
            .configurations()
            .unwrap_or_default();
        let new = sheets::New::open(
            &self.shared.hostname,
            doc.name(),
            doc.count(),
            taken,
            doc.installed().text.is_some(),
        );
        self.nav.open_sheet(Sheet::New(new));
    }

    /// File › Open ›'s entry `action` carries, by its place among the
    /// configurations, or Manage configurations…, which carries none.
    fn open(&mut self, action: Action) {
        match action.carries {
            vtium_config_core::ui::Carries::Item(i) => {
                let names = self.shared.documents.desk().configurations();
                match names.map(|n| n.get(i).cloned()) {
                    Ok(Some(name)) => {
                        self.sheet(Act::Open(name));
                    }
                    Ok(None) => {}
                    Err(why) => self.shared.say(why),
                }
            }
            _ => {
                let states = sheets::open::states(&self.shared);
                let manage = sheets::Manage::new(states, self.shared.document().name());
                self.nav.open_sheet(Sheet::Manage(manage));
            }
        }
    }

    /// A yes to the Manage sheet's question: deletes the configuration it
    /// named, never the open one.
    fn delete(&mut self) {
        if let Some(Sheet::Manage(m)) = self.nav.sheet_mut() {
            m.delete(&mut self.shared);
        }
    }

    /// Carries out what a sheet asked for.
    fn sheet(&mut self, act: Act) -> Vec<Effect> {
        match act {
            Act::Pass | Act::Stay => Vec::new(),
            Act::Close => {
                self.nav.close_sheet();
                Vec::new()
            }
            Act::Go { tab, action } => {
                self.nav.go_clear(tab, self.tabs.len());
                match action {
                    Some(action) => self.follow(Step::Tab(action)),
                    None => Vec::new(),
                }
            }
            Act::GoNode { tab, action } => match self.tab_at(tab) {
                Some(tab) => self.sheet(Act::Go { tab, action }),
                None => Vec::new(),
            },
            Act::Ask { question, then } => {
                self.nav.ask(question, then);
                Vec::new()
            }
            Act::Again(question) => {
                self.nav.close_sheet();
                self.nav.ask_again(question);
                Vec::new()
            }
            Act::Shell(action) => self.shell(action),
            Act::Fix(fix) => self.fix(fix),
            Act::Open(name) => {
                match sheets::open::open(&mut self.shared, &name) {
                    Ok(said) => {
                        let len = self.tabs.len();
                        let tab = self.nav.tab();
                        self.nav.go_clear(tab, len);
                        if let Some(said) = said {
                            self.shared.say(said);
                        }
                    }
                    Err(why) => self.shared.say(why),
                }
                Vec::new()
            }
            Act::Rename { from, to } => {
                if let Some(Sheet::Manage(m)) = self.nav.sheet_mut() {
                    m.rename(&mut self.shared, &from, &to);
                }
                Vec::new()
            }
            Act::New { name, start } => {
                match sheets::open::make(&mut self.shared, &name, start) {
                    Ok(said) => {
                        let (tab, len) = (self.nav.tab(), self.tabs.len());
                        self.nav.go_clear(tab, len);
                        self.shared.say(said);
                    }
                    Err(why) => self.shared.say(why),
                }
                Vec::new()
            }
        }
    }
}

/// The shell's handlers of Show changes, Edit as text, History and Revert
/// to saved; the screens and their words are in [`crate::changes`],
/// [`crate::editor`], [`crate::history`] and [`crate::revert`].
impl App {
    /// Reads every open Show changes again after a change to the document,
    /// so its diff follows each change, undo and redo.
    /// Takes in what a command did to the open document's draft since
    /// vtium-config last read or wrote it, before a key or a click acts
    /// ([`vtium_config_core::document::Documents::read_again`]):
    /// the draft comes into the document, as the command's own undo step
    /// where it kept one, or else as one change that Ctrl+Z takes back.
    /// The screen then shows the draft as the command left it, and the
    /// message line names the change. Returns whether the draft came in,
    /// in which case the key or the click does nothing else, since the
    /// person pressed it at a screen that no longer held. A quit question
    /// that is open asks again and names the changes as they are now, and
    /// closes where none is left.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 9: the TUI and the commands change the same draft, and each sees what the other did.
    fn take_up_draft(&mut self) -> bool {
        let before = self.shared.documents.stamp();
        if let Some(draft) = self.shared.documents.read_again() {
            let change = vtium_config_core::document::Change::new(
                save::words::DRAFT_READ,
                vtium_config_core::document::Edit::Draft(Box::new(draft)),
            );
            if self.shared.change(change).is_err() {
                return false;
            }
        }
        if self.shared.documents.stamp() == before {
            return false;
        }
        self.shared.refresh_fonts();
        self.refresh();
        self.refresh_problems();
        let step = self
            .shared
            .documents
            .history()
            .to_undo()
            .map(|s| s.name.clone())
            .unwrap_or_default();
        if self.nav.question().map(|q| q.node) == Some(super::keep::QUIT_QUESTION) {
            self.nav.drop_question();
            if self.shared.document().count() > 0 {
                let _ = self.ask_quit();
            }
        }
        let said = if step == save::words::DRAFT_READ {
            words::DRAFT_TAKEN.to_owned()
        } else {
            words::draft_taken(&step)
        };
        self.shared.say(said);
        true
    }

    fn refresh_problems(&mut self) {
        for sheet in self.nav.sheets_mut() {
            if let Sheet::Problems(list) = sheet {
                list.refresh(&self.shared);
            }
        }
    }

    pub(super) fn refresh(&mut self) {
        crate::changes::refresh(self.nav.sheets_mut(), &self.shared);
    }

    /// Makes `change` on the document, as one step, and says `said` once
    /// it is made; a refusal says why instead.
    fn document_change(&mut self, change: vtium_config_core::document::Change, said: String) {
        if self.shared.change(change).is_ok() {
            self.shared.say(said);
        }
        self.refresh();
    }

    /// Opens Show changes over what is open, or, for `action` carrying a
    /// line of vtium.conf, its whole file at that line.
    pub(super) fn show_changes(&mut self, action: &Action) {
        let changes = crate::changes::Changes::of_document(&self.shared);
        let changes = match action.carries {
            vtium_config_core::ui::Carries::Item(line) => changes.at_line(line),
            _ => changes,
        };
        self.nav.open_sheet(Sheet::Changes(changes));
    }

    /// The effect that runs the person's editor on the open document.
    fn editor(&self) -> Vec<Effect> {
        let document = self.shared.document();
        vec![Effect::Editor {
            name: document.name().to_owned(),
            text: document.text().to_owned(),
        }]
    }

    /// The editor exited: the text goes into the document as one change,
    /// and where the check found problems, Save anyway's question asks
    /// with their count. Where `[e]` on that question ran the editor, the
    /// save goes on once no problem is left, and the question asks again
    /// where the editor changed nothing.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 19:
    ///   the check on the editor's exit asks again with the new count, or
    ///   goes on when no problem is left.
    fn edited(&mut self, done: Result<crate::editor::Edited, String>) -> Vec<Effect> {
        let asked = self.anyway.take();
        match crate::editor::back(self.shared.document(), done) {
            crate::editor::Back::Say(said) => {
                self.shared.say(said);
                if let Some(question) = asked {
                    self.nav.ask_again(question);
                }
                Vec::new()
            }
            crate::editor::Back::Change {
                change,
                said,
                problems,
            } => {
                self.document_change(change, said);
                if problems > 0 {
                    save::ask_anyway(&mut self.nav, problems);
                    Vec::new()
                } else if asked.is_some() {
                    save::go_on(&mut self.shared, &mut self.nav)
                } else {
                    Vec::new()
                }
            }
        }
    }

    /// File › History ›'s entry that `action` carries, by its place among
    /// the versions: the version's sheet.
    fn version(&mut self, action: &Action) {
        let vtium_config_core::ui::Carries::Item(item) = action.carries else {
            return;
        };
        match crate::history::pick(&self.shared, item) {
            Ok(Some(version)) => self
                .nav
                .open_sheet(Sheet::Version(crate::history::Sheet::new(version))),
            Ok(None) => {}
            Err(why) => self.shared.say(why),
        }
    }
}

/// The tab's own node that `node` belongs to: `node` itself where it is a
/// tab's, else the first of its parents in the interface tree that is.
pub(super) fn tab_of(node: &'static str) -> &'static str {
    let mut at = node;
    // the tree is a few levels deep, and the bound keeps a cycle finite
    for _ in 0..TREE_DEPTH {
        match vtium_config_widgets::contract::node(at) {
            Some(n) if !matches!(n.parent, "tui" | "-" | "") => at = n.parent,
            _ => break,
        }
    }
    at
}

/// More levels than the interface tree has under a tab.
pub(super) const TREE_DEPTH: usize = 8;
