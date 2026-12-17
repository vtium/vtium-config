//! The loop around the App, and the terminal it reads and writes.
//!
//! [`drive_with`] is the one loop: it takes what the [`Port`] gives, decodes
//! the bytes into keys, clicks and replies, hands each to [`App::event`],
//! carries out the effects that come back, and draws the screen after each
//! turn, through ratatui, which writes only the cells that changed. The
//! decoder asks the App before each input whether a reply is due, which
//! decides what an ESC that ends a read is. A test drives the same loop
//! through a port of its own.
//!
//! [`tty::Tty`] is the real port: the terminal in raw mode on the
//! alternate screen, with mouse reporting on for every screen while the
//! TUI runs. Mouse reporting goes off when the TUI leaves, and while it
//! steps aside for an editor or sudo ([`Port::step_aside`]).
//!
//! The loop reads the machine for the Actions menu's items through
//! [`crate::live::machine::Machine`], and hands the App what it found as a
//! message. It reads what the walk of the fonts in use needs at start and
//! on Read devices again. Where the App holds the resources on this machine
//! as still to be read, as the TUI starts, the loop draws the first screen
//! before it reads them and that walk, and hands the App both at once as
//! [`Event::FirstShown`], so the first screen shows without waiting for a
//! scan of the font folders. It runs `vtium check-config` on the open
//! document once the document changed and the person paused for
//! [`CHECK_QUIET`], so a run of keys runs no check. It runs the install of a system font while it steps aside, so
//! sudo can ask for the password on the terminal, and runs the person's
//! editor for Edit as text the same way. It runs Save's privileged step,
//! and the one that asks root to let the console try a font for Use,
//! with the TUI on screen, and steps aside only where sudo needs the
//! password. It hands the App what the previews
//! read of the machine at start, on Read devices again and after each
//! check.
//!
//! The loop asks the machine for the font helper's steps: a font's cell, a
//! picture, the detailed specimen, a summary, the sources each font set
//! lacks and the descriptions of font files. For a picture of the TUI's own
//! screen it first draws the screen at the picture's grid into the shot,
//! since update never draws. Each step answers through the loop's way
//! back, from a thread of its own where it takes long, and wakes the port;
//! the loop reads the answers after each turn and hands them to the App,
//! so keys go on being read while a picture is drawn. Once a picture is
//! deleted, the next frame is drawn whole, since the cells under it show
//! what the terminal kept there.
//!
//! [`drive_with`] runs the same loop with a second source of events beside
//! the terminal, a [`Source`], which is the macro player. The loop hands
//! the source the TUI whenever it rests, and takes from it the next key.
//! A key or a click from the terminal stops the source, and the TUI does
//! not act on it. Before a real command, the loop asks the source, which
//! logs a live run's command or refuses to run it: Use's switch of the
//! console, the install of a system font, and each command of Save's
//! privileged step. A switch the source refuses does not go, and the loop
//! tells the TUI, so Use ends and no reply is awaited for it.
//!
//! References:
//! - ADR-1206 D2: the loop turns every wake into a message, and performs
//!   the effects.
//! - ADR-1208 D3: the player waits until the TUI rests before each step.
//! - ADR-1208 D10: the update loop takes the player's steps as a second
//!   source of events, and a key from the terminal stops the player.
//! - ADR-1208 D5: a live run logs each real command before it runs.
//! - ADR-1206 D5: ratatui draws what changed, and the frame after a step
//!   aside is drawn whole.
//! - ADR-1403 D11, "The mouse": reporting on, modes 1000 and 1006, on
//!   every screen, off before the person's editor or sudo and on leaving.
//! - ADR-1201 D4: the picture of the console, drawn by the font helper
//!   while the TUI goes on reading keys.
//! - ADR-1206 D4, "Drawing takes the size as an argument": the loop draws
//!   the screen at the picture's size, and the model keeps its own.

pub mod signals;
pub mod tty;
pub mod wake;
pub mod words;

use std::io;
use std::time::Duration;

use ratatui_core::terminal::Terminal;
use vtium_config_core::ui::{Effect, Message, Op};
use vtium_config_widgets::backend::Vt;
use vtium_config_widgets::keys::{self, Decoder};

use vtium_config_core::preview::kitty;

use crate::app::{App, Event, Size};
use crate::live::helper::{Back, Waker};
use crate::live::machine::Machine;
use crate::player::Pace;
use crate::player::fix::Playing;
use crate::save::{Came, Step};
use crate::view;
pub use wake::Wake;

/// Mouse reporting on: button presses (mode 1000) in SGR's form (1006).
pub const MOUSE_ON: &[u8] = b"\x1b[?1000h\x1b[?1006h";
/// Mouse reporting off, which the tests find in what [`LEAVE`] writes.
#[cfg(any(test, feature = "test-hooks"))]
pub const MOUSE_OFF: &[u8] = b"\x1b[?1006l\x1b[?1000l";
/// The alternate screen, the cursor hidden, and mouse reporting on.
pub const ENTER: &[u8] = b"\x1b[?1049h\x1b[?25l\x1b[?1000h\x1b[?1006h";
/// Mouse reporting off, the cursor shown, and the normal screen back.
pub const LEAVE: &[u8] = b"\x1b[?1006l\x1b[?1000l\x1b[?25h\x1b[?1049l";

/// The terminal the loop runs against.
pub trait Port {
    /// The screen's size.
    fn size(&mut self) -> Size;
    /// Writes `bytes` whole.
    fn write(&mut self, bytes: &[u8]) -> io::Result<()>;
    /// Starts a wait of `after`, which ends in [`Wake::Timeout`].
    fn arm(&mut self, after: Duration);
    /// Waits for what comes next.
    fn wait(&mut self) -> io::Result<Vec<Wake>>;
    /// Whether anything comes within `within`, waiting no longer; what
    /// came, the next [`Port::wait`] hands over. The loop runs the check
    /// only once this says the person paused. A port that cannot tell
    /// answers `false`.
    fn pending(&mut self, _within: Duration) -> io::Result<bool> {
        Ok(false)
    }
    /// Gives the terminal back as it was before the TUI took it, with
    /// mouse reporting off and the normal screen shown, runs `aside`, such
    /// as the person's editor or sudo, then takes the terminal again. The
    /// next frame is drawn whole, since `aside` may have written anything.
    fn step_aside(&mut self, aside: &mut dyn FnMut() -> io::Result<()>) -> io::Result<()>;
    /// Starts the source's own wait of `after`, beside the update's, which
    /// ends in [`Wake::Step`]. Returns `false` for a port with no such
    /// wait, where the source plays its next step at once.
    fn arm_step(&mut self, after: Duration) -> bool {
        let _ = after;
        false
    }
    /// What wakes [`Port::wait`] with [`Wake::Helped`] from another
    /// thread, once an answer of the font helper waits in the loop's
    /// inbox. A port that cannot be woken gives `None`, and the loop reads
    /// the inbox after each turn and each wait.
    fn waker(&mut self) -> Option<Waker> {
        None
    }
}

/// A second source of events beside the terminal: the macro player.
pub trait Source {
    /// The TUI rests: every effect has its answer, every question put to
    /// the font helper included, and no reply is due.
    /// Returns what the source does next.
    fn rested(&mut self, app: &App) -> Next;
    /// A key or a click came from the terminal. Returns the line for the
    /// message row where the source was playing and stops now, and the
    /// TUI then does not act on the key.
    fn stop(&mut self) -> Option<Message>;
    /// The loop is about to run the real command `command`. `Err` says
    /// why it must not run, and the loop does not run it.
    fn before_real(&mut self, command: &str) -> Result<(), String>;
    /// The TUI leaves with `status`. Returns the status the run exits
    /// with.
    fn left(&mut self, app: &App, status: u8) -> u8;
}

/// What a [`Source`] does when the TUI rests.
#[expect(
    clippy::large_enum_variant,
    reason = "a source's answer moves once, into the App's event, and a box would allocate for each step"
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Next {
    /// Hands the TUI this event.
    Event(Event),
    /// Waits this long, then is asked again.
    Pause(Duration),
    /// Has nothing to do: the loop waits for the terminal.
    Idle,
    /// The run is over, and the TUI leaves with this status.
    Leave(u8),
}

/// How long the person pauses before the loop checks a document that
/// changed: long enough that held keys and a paste run no check, short
/// enough that the problems count follows each change.
pub const CHECK_QUIET: Duration = Duration::from_millis(250);

/// How the TUI left: its exit status, and the line it prints on the shell
/// once the terminal is back, where it has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Left {
    pub status: u8,
    pub line: Option<String>,
}

/// Draws the App's frames through ratatui into bytes for the terminal.
pub struct Painter {
    terminal: Terminal<Vt>,
}

impl Painter {
    pub fn new(color: bool) -> io::Result<Painter> {
        Ok(Painter {
            terminal: Terminal::new(Vt::new(0, 0, color))?,
        })
    }

    /// The bytes that bring the terminal from the last frame to `app`'s.
    pub fn frame(&mut self, app: &App) -> io::Result<Vec<u8>> {
        let size = app.size();
        let backend = self.terminal.backend_mut();
        backend.set_size(size.cols, size.rows);
        backend.set_color(app.color());
        // the Backend places its cursor by the console's rule as it writes
        // the frame, after the view has drawn it
        let _rule = app.shared().measure();
        self.terminal.draw(|frame| view::draw(app, frame))?;
        Ok(self.terminal.backend_mut().take())
    }

    /// Forgets what the terminal shows, so the next frame is drawn whole.
    pub fn forget(&mut self) -> io::Result<Vec<u8>> {
        self.terminal.clear()?;
        Ok(self.terminal.backend_mut().take())
    }
}

/// Runs `app` on `port` until it leaves, reading and acting on `machine`
/// for the Actions menu's items.
pub fn drive_on(port: &mut dyn Port, machine: &mut dyn Machine, app: App) -> io::Result<Left> {
    drive_with(port, machine, app, None)
}

/// Runs `app` on `port` until it leaves, as [`drive_on`] does, with
/// `source` as a second source of events beside the terminal.
pub fn drive_with(
    port: &mut dyn Port,
    machine: &mut dyn Machine,
    mut app: App,
    mut source: Option<&mut dyn Source>,
) -> io::Result<Left> {
    let mut painter = Painter::new(app.color())?;
    let mut decoder = Decoder::new();
    // the font helper's answers come back here, from any thread
    let back = Back::new(port.waker());
    // the fix [f] asked for, while it plays
    let mut fix: Option<Playing> = None;
    let mut queue = app.event(Event::Resize(port.size()));
    // the reads the first screen does not need wait until it shows
    let mut first_shown = app.shared().found.pending();
    if !first_shown && let Some(reads) = machine.font_reads() {
        queue.extend(app.event(Event::FontReads(reads)));
    }
    queue.extend(facts(machine, &mut app));
    loop {
        // an effect the loop performs, or an answer of the font helper,
        // can hand the App an event whose effects follow at once
        loop {
            for answer in back.take() {
                queue.extend(app.event(Event::Helped(answer)));
            }
            if queue.is_empty() {
                break;
            }
            for effect in std::mem::take(&mut queue) {
                match effect {
                    Effect::Write(bytes) => {
                        port.write(&bytes)?;
                        // the cells under a deleted picture show the text
                        // the terminal kept under it, so the next frame is
                        // drawn whole
                        if bytes == kitty::delete(kitty::IMAGE_ID) {
                            port.write(&painter.forget()?)?;
                        }
                    }
                    // a live run logs Use's switch before the bytes go,
                    // and a switch it cannot log does not go
                    Effect::Trial { command, bytes } => {
                        match source.as_deref_mut().map(|s| s.before_real(&command)) {
                            Some(Err(why)) => queue.extend(app.event(Event::UseUnlogged(why))),
                            _ => port.write(&bytes)?,
                        }
                    }
                    Effect::Wait(after) => port.arm(after),
                    Effect::Exit(status) => {
                        let status = match source.as_deref_mut() {
                            Some(s) => s.left(&app, status),
                            None => status,
                        };
                        return Ok(Left {
                            status,
                            line: app.farewell(),
                        });
                    }
                    Effect::Desk(Op::Devices) => {
                        let present = machine.devices();
                        queue.extend(app.event(Event::Devices(present)));
                        if let Some(reads) = machine.font_reads() {
                            queue.extend(app.event(Event::FontReads(reads)));
                        }
                        queue.extend(facts(machine, &mut app));
                    }
                    // a save that activated or deactivated a resource
                    // changed the batch, which the fonts' marks and the
                    // problems are judged against
                    Effect::Desk(Op::Fonts) => {
                        if let Some(reads) = machine.font_reads() {
                            queue.extend(app.event(Event::FontReads(reads)));
                        }
                    }
                    Effect::Desk(Op::SystemFont { name, paths }) => {
                        let ready = paths
                            .iter()
                            .map(|p| machine.ready_font(p))
                            .collect::<Result<Vec<_>, String>>()
                            .map(|fonts| crate::live::machine::Readied { name, fonts });
                        queue.extend(app.event(Event::FontReady(ready)));
                    }
                    // Save's review and Quit and discard read the installed
                    // files again
                    Effect::Desk(Op::Prepare) => {
                        let read = machine.installed();
                        queue.extend(app.event(Event::Save(Came::Read(read))));
                    }
                    // Save's privileged step runs with the TUI on screen,
                    // and what it prints comes back for Save's last screen.
                    // Where sudo needs the password, the step saves nothing
                    // and says so, and runs again while the TUI steps
                    // aside, so sudo asks on the terminal. A restart of
                    // vtium on this VT clears the screen and its modes, so
                    // the TUI takes the screen again and the next frame is
                    // drawn whole. The step hands each command to the
                    // source as it runs it, once the install bundle it
                    // names is built, and a command the source refuses
                    // does not run. While the step runs, the loop hands
                    // Save each line `apply` prints about the trial it
                    // runs and draws the screen, and Esc or Ctrl+C ends
                    // the trial; other keys are dropped, and the other
                    // wakes wait for the step's end.
                    Effect::Install(plan) => {
                        let name = app.shared().document().name().to_owned();
                        port.write(&painter.frame(&app)?)?;
                        let mut before = |command: &str| match source.as_deref_mut() {
                            Some(s) => s.before_real(command),
                            None => Ok(()),
                        };
                        let mut later = Vec::new();
                        let mut asked = Vec::new();
                        let mut watching = crate::save::trial::Watching::default();
                        let mut watch = |line: Option<&str>| {
                            watched(
                                line,
                                &mut watching,
                                &mut WatchedBy {
                                    app: &mut app,
                                    port: &mut *port,
                                    painter: &mut painter,
                                    decoder: &mut decoder,
                                    later: &mut later,
                                    asked: &mut asked,
                                },
                            )
                        };
                        let mut done = machine.save_watched(&name, &plan, &mut before, &mut watch);
                        queue.extend(asked);
                        for wake in later {
                            match wake {
                                Wake::Signal(n) => queue.extend(app.event(Event::Signal(n))),
                                Wake::Timeout => queue.extend(app.event(Event::Timeout)),
                                _ => {}
                            }
                        }
                        if matches!(&done, Ok(s) if s.step == Step::Password) {
                            port.step_aside(&mut || {
                                done = machine.save_logged(&name, &plan, &mut before);
                                Ok(())
                            })?;
                        } else if matches!(&done, Ok(s) if matches!(s.step, Step::Done(_))) {
                            port.write(ENTER)?;
                        }
                        port.write(&painter.forget()?)?;
                        queue.extend(app.event(Event::Save(Came::Saved(done))));
                    }
                    // Use's grant runs through the root step as Save's
                    // does: with the TUI on screen, and while the TUI
                    // steps aside where sudo needs the password. A command
                    // the source refuses does not run.
                    Effect::Grant { font, paths } => {
                        port.write(&painter.frame(&app)?)?;
                        let mut before = |command: &str| match source.as_deref_mut() {
                            Some(s) => s.before_real(command),
                            None => Ok(()),
                        };
                        let mut done = machine.grant(&font, &paths, &mut before);
                        if done == Ok(crate::live::grant::Granted::Password) {
                            port.step_aside(&mut || {
                                done = machine.grant(&font, &paths, &mut before);
                                Ok(())
                            })?;
                            port.write(&painter.forget()?)?;
                        }
                        let done = match done {
                            Ok(crate::live::grant::Granted::Done) => Ok(()),
                            Ok(crate::live::grant::Granted::Password) => {
                                Err(crate::live::words::NO_PASSWORD.to_owned())
                            }
                            Err(why) => Err(why),
                        };
                        queue.extend(app.event(Event::Granted { font, done }));
                    }
                    // the Flow tab's preview of a path runs through the
                    // root step as Save's does: with the TUI on screen,
                    // drawn while `apply` waits for vtium's answer, Esc or
                    // Ctrl+C ending it and other keys dropped, so no key
                    // meant for the console acts here; and while the TUI
                    // steps aside where sudo needs the password. A command
                    // the source refuses does not run.
                    Effect::Preview { text } => {
                        use crate::live::preview::Previewing;
                        let name = app.shared().document().name().to_owned();
                        port.write(&painter.frame(&app)?)?;
                        let mut before = |command: &str| match source.as_deref_mut() {
                            Some(s) => s.before_real(command),
                            None => Ok(()),
                        };
                        let mut later = Vec::new();
                        let mut asked = Vec::new();
                        let mut watching = crate::save::trial::Watching::default();
                        let mut watch = |line: Option<&str>| {
                            watched(
                                line,
                                &mut watching,
                                &mut WatchedBy {
                                    app: &mut app,
                                    port: &mut *port,
                                    painter: &mut painter,
                                    decoder: &mut decoder,
                                    later: &mut later,
                                    asked: &mut asked,
                                },
                            )
                        };
                        let mut done = machine.preview(&name, &text, &mut before, &mut watch);
                        queue.extend(asked);
                        for wake in later {
                            match wake {
                                Wake::Signal(n) => queue.extend(app.event(Event::Signal(n))),
                                Wake::Timeout => queue.extend(app.event(Event::Timeout)),
                                _ => {}
                            }
                        }
                        if done == Ok(Previewing::Password) {
                            port.step_aside(&mut || {
                                let mut on = |_: Option<&str>| crate::save::privileged::Go::On;
                                done = machine.preview(&name, &text, &mut before, &mut on);
                                Ok(())
                            })?;
                            port.write(&painter.forget()?)?;
                        }
                        let done = match done {
                            Ok(Previewing::Ended(end)) => Ok(end),
                            Ok(Previewing::Password) => {
                                Err(crate::live::words::PREVIEW_NO_PASSWORD.to_owned())
                            }
                            Err(why) => Err(why),
                        };
                        queue.extend(app.event(Event::Previewed(done)));
                    }
                    // the person's editor takes the terminal, so it runs
                    // while the TUI steps aside, as the install does
                    Effect::Editor { name, text } => {
                        let mut done = Err(crate::editor::words::NO_EDITOR.to_owned());
                        port.step_aside(&mut || {
                            done = machine.edit(&name, &text);
                            Ok(())
                        })?;
                        port.write(&painter.forget()?)?;
                        queue.extend(app.event(Event::Edited(done)));
                    }
                    // the font helper's steps answer through `back`, from
                    // a thread of their own where they take long, so the
                    // loop goes on reading keys; each step's question
                    // stays open until the step lets go of its way back
                    Effect::Cell { font, height } => machine.cell(font, height, &back.ask()),
                    Effect::Picture(shot) => machine.picture(shot, &back.ask()),
                    // update never draws, so the loop draws the TUI's own
                    // screen at the shot's grid into the shot
                    Effect::ScreenPicture(mut shot) => {
                        let clip = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
                        let size = Size {
                            cols: clip(shot.grid.0),
                            rows: clip(shot.grid.1),
                            cell_px: None,
                        };
                        shot.screen = view::screen_at(&app, size);
                        machine.picture(shot, &back.ask());
                    }
                    Effect::Specimen {
                        font,
                        height,
                        max,
                        display,
                        cards,
                    } => machine.specimen(font, height, (max, display), cards, &back.ask()),
                    Effect::Summary { font, height } => machine.summary(font, height, &back.ask()),
                    Effect::Pointers { theme, size, max } => {
                        machine.pointers(theme, size, max, &back.ask());
                    }
                    Effect::Sources(fonts) => machine.sources(fonts, &back.ask()),
                    Effect::Describe(paths) => machine.describe(paths, &back.ask()),
                    // History's versions are read by the card that builds
                    // them
                    Effect::Desk(Op::Versions) => {}
                    // a check asked for runs at once
                    Effect::Desk(Op::Check) => {
                        let document = app.shared().document().clone();
                        let found = machine.check(&document);
                        queue.extend(app.event(Event::Checked { document, found }));
                        queue.extend(facts(machine, &mut app));
                    }
                }
            }
        }
        port.write(&painter.frame(&app)?)?;
        if std::mem::take(&mut first_shown) {
            queue.extend(app.event(Event::FirstShown(machine.font_reads())));
            continue;
        }
        // a tab the last key opened is laid out by this frame, and only
        // now knows where its preview goes
        if let Some(effects) = app.drawn() {
            queue.extend(effects);
            continue;
        }
        // the check runs once the person pauses, and never on each key
        if app.check_due() && !port.pending(CHECK_QUIET)? {
            let document = app.shared().document().clone();
            let found = machine.check(&document);
            queue.extend(app.event(Event::Checked { document, found }));
            queue.extend(facts(machine, &mut app));
            continue;
        }
        // a fix that [f] asked for plays ahead of the source
        if fix.as_ref().is_none_or(Playing::over)
            && let Some(asked) = app.take_fix()
        {
            match Playing::new(asked, Pace::Visible) {
                Ok(playing) => fix = Some(playing),
                Err(line) => {
                    queue.extend(app.event(Event::Said(Message { line, more: None })));
                    continue;
                }
            }
        }
        let fixing = fix.as_ref().is_some_and(|f| !f.over());
        let playing: Option<&mut dyn Source> = match fix.as_mut() {
            Some(f) if !f.over() => Some(f),
            _ => source.as_deref_mut(),
        };
        // the source plays its next step once the TUI rests: no reply of
        // the terminal is due, and every question put to the font helper
        // has its answer, which a port that cannot be woken waits for here
        if let Some(s) = playing
            && !app.awaiting()
        {
            let settled = back.settled();
            // a fix the person asked for says on the message row that it
            // waits for the font helper, and the line goes once it starts;
            // the screen is drawn again before the wait
            if fixing && app.fix_waits(!settled) {
                continue;
            }
            if !settled {
                if !back.wakes() {
                    back.wait();
                    continue;
                }
            } else {
                match s.rested(&app) {
                    Next::Event(event) => {
                        queue.extend(app.event(event));
                        continue;
                    }
                    Next::Pause(after) => {
                        if !port.arm_step(after) {
                            continue;
                        }
                    }
                    // a fix that ended leaves the turn to the source
                    Next::Idle if fix.as_ref().is_some_and(Playing::over) => {
                        fix = None;
                        continue;
                    }
                    Next::Idle => {}
                    Next::Leave(status) => {
                        return Ok(Left {
                            status,
                            line: app.farewell(),
                        });
                    }
                }
            }
        }
        for wake in port.wait()? {
            match wake {
                Wake::Bytes(bytes) => decoder.push(&bytes),
                Wake::Resize => queue.extend(app.event(Event::Resize(port.size()))),
                Wake::Signal(n) => queue.extend(app.event(Event::Signal(n))),
                Wake::Timeout => queue.extend(app.event(Event::Timeout)),
                // the answer is in the inbox, which the next turn reads
                Wake::Step | Wake::Helped => {}
            }
            // each input is decoded while the App says whether a reply is
            // due, so a lone ESC after the last reply is the Esc key
            while let Some(input) = decoder.next(app.awaiting()) {
                let event = match input {
                    keys::Event::Key(key) => Event::Key(key),
                    keys::Event::Mouse(mouse) => Event::Mouse(mouse),
                    keys::Event::Reply(reply) => Event::Reply(reply),
                };
                // a key or a click from the terminal stops the source,
                // and the TUI does not act on it
                if matches!(event, Event::Key(_) | Event::Mouse(_))
                    && let Some(said) = match fix.as_mut() {
                        Some(f) if !f.over() => f.stop(),
                        _ => source.as_deref_mut().and_then(|s| s.stop()),
                    }
                {
                    queue.extend(app.event(Event::Said(said)));
                    continue;
                }
                queue.extend(app.event(event));
            }
        }
    }
}

/// What the loop lends the watch on Save's privileged step.
struct WatchedBy<'a> {
    app: &'a mut App,
    port: &'a mut dyn Port,
    painter: &'a mut Painter,
    decoder: &'a mut Decoder,
    /// The wakes that wait for the step's end.
    later: &'a mut Vec<Wake>,
    /// What a resize asks of the terminal, which goes once the step ends.
    asked: &'a mut Vec<Effect>,
}

/// The loop's watch on Save's privileged step: hands Save what `line`,
/// the next line the step printed, or a tick with none, says of the trial
/// `apply` runs, reads the terminal without waiting, and draws the screen.
/// Esc or Ctrl+C, or a signal that ends the TUI, ends the trial while it
/// runs, and once `k` kept it waits for `apply` to end; a resize
/// redraws at the new size, and what it asks of the terminal waits in
/// `asked`, since the watch reads no reply; other keys are dropped, since
/// a key meant for the trial's VT is no answer to the TUI; and the other
/// wakes wait in `later`.
///
/// References:
/// - ADR-1401 D12, its note of 2026-12-03: `apply` waits until vtium shows
///   the trial, and Ctrl-C ends it.
fn watched(
    line: Option<&str>,
    watching: &mut crate::save::trial::Watching,
    by: &mut WatchedBy<'_>,
) -> crate::save::privileged::Go {
    use crate::save::privileged::Go;
    for came in watching.heard(line, wake::now()) {
        let _ = by.app.event(Event::Save(came));
    }
    let mut go = Go::On;
    if by.port.pending(Duration::ZERO).unwrap_or(false) {
        for wake in by.port.wait().unwrap_or_default() {
            match wake {
                Wake::Bytes(bytes) => by.decoder.push(&bytes),
                Wake::Resize => {
                    let size = by.port.size();
                    by.asked.extend(by.app.event(Event::Resize(size)));
                }
                Wake::Signal(n) => {
                    if watching.ends_on(n) {
                        go = Go::Stop;
                    }
                    by.later.push(Wake::Signal(n));
                }
                other => by.later.push(other),
            }
        }
        while let Some(input) = by.decoder.next(by.app.awaiting()) {
            if let keys::Event::Key(key) = input
                && watching.stops(&key)
            {
                go = Go::Stop;
            }
        }
    }
    if let Ok(frame) = by.painter.frame(by.app) {
        let _ = by.port.write(&frame);
    }
    go
}

/// What the previews read of the machine for the open document, handed to
/// `app` where the machine reads it: at start, on Read devices again, and
/// once each change to the document is checked, so a `mode` line or a
/// `display-dpi` that the person changes reaches the previews.
fn facts(machine: &mut dyn Machine, app: &mut App) -> Vec<Effect> {
    match machine.facts(app.shared().document()) {
        Some(facts) => app.event(Event::Facts(facts)),
        None => Vec::new(),
    }
}
