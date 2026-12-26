//! What the Actions menu's items read and do on the machine, which only the
//! loop calls, since update never reads the machine: the devices connected
//! now, for Read devices again, and the copy of a font file of the
//! person's own into the system's fonts folder, for Install as a system
//! font…. The loop also reads what the walk of the fonts in use needs, and
//! runs `vtium check-config` on the open document once the person pauses.
//!
//! [`Machine`] is the seam. [`System`] is this machine: sysfs and udev's
//! database for the devices, and `vtium-config apply` through sudo for the
//! font and for Save ([`crate::save::privileged`]). It also runs the
//! person's editor for Edit as text ([`crate::editor`]). [`Nowhere`]
//! reads, installs and edits nothing, for a loop that has no machine
//! to act on.
//!
//! The font helper's steps are here too: a font's character cell, a
//! picture of the console, the detailed specimen, the summary for a
//! terminal that shows no pictures, a pointer theme's card of its
//! pointers, the sources each font set lacks, and
//! the descriptions of font files. Each step hands its answer back through
//! a [`Back`], from a thread of its own where it takes long, so the loop
//! goes on reading keys. A machine with no font helper, as [`Nowhere`] and
//! [`System`] are, answers that no picture comes, and the binary's machine
//! adds the font helper to [`System`].
//!
//! References:
//! - ADR-1206 D2: the loop is the only place that reads the machine or
//!   runs the privileged step, and update returns those as effects.
//! - ADR-1201 D4: the picture of the console, drawn by the font helper
//!   while the TUI goes on reading keys.
//! - ADR-1205 D5: the install copies one font file into
//!   `/usr/local/share/fonts` through the privileged step, on its own.
//! - ADR-1403 D7: Read devices again reads the connected displays and
//!   input devices again.
//! - ADR-1403 D11, "The frame": the Problems list lists each problem the
//!   check finds.
//! - ADR-1205 D4, "Fonts a configuration uses but has not activated": the
//!   walk reads the batch, the layers and kbd's folders, never on a key.

use std::path::{Path, PathBuf};

use vtium_config_core::apply::{Placement, SystemFont};
use vtium_config_core::document::{Document, Installed};
use vtium_config_core::draft::Plan;
use vtium_config_core::drafts::Checked;
use vtium_config_core::flowmodel::Present;
use vtium_config_core::places::Paths;
use vtium_config_core::specimen::Shot;
use vtium_config_core::ui::shared::FontReads;
use vtium_platform::listing::Roots;

pub use super::helper::{Back, Helped};

/// A font file readied for the install as a system font: where it comes
/// from, where it goes, and whether a file is there already, as the
/// question shows it before the install becomes a change of the document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ready {
    pub source: PathBuf,
    pub target: PathBuf,
    pub placement: Placement,
}

/// The fonts readied for one install as system fonts, which the question
/// names `name`: a family's name, or a font's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Readied {
    pub name: String,
    pub fonts: Vec<Ready>,
}

/// What the loop reads and does on the machine for the Actions menu and
/// for Save.
pub trait Machine {
    /// Report whether sudo validates this session without prompting.
    /// The loop can keep reading input until the reply arrives.
    fn check_sudo(&self, reply: Box<dyn FnOnce(bool) + Send>) {
        reply(false);
    }
    /// Invalidates this session's sudo timestamp.
    fn forget_sudo(&mut self) -> bool {
        false
    }

    /// The devices connected now, or `None` where this machine's devices
    /// cannot be read.
    fn devices(&mut self) -> Option<Present>;

    /// Readies the font file `source` for the install: reads it, and
    /// checks that it may become a system font. Save copies it later, with
    /// the rest of the configuration. `Err` says why it cannot.
    fn ready_font(&mut self, source: &Path) -> Result<Ready, String>;

    /// What is installed now, vtium.conf and the font sets, which Save's
    /// review reads again before it opens. `Err` says why it cannot.
    fn installed(&mut self) -> Result<Installed, String> {
        Err(crate::save::words::NO_MACHINE.to_owned())
    }

    /// Saves the configuration `name` through the privileged step, on the
    /// terminal the loop has handed back, so sudo can ask for the
    /// password. `plan.no_route` is the person's yes to saving a file
    /// with no complete route. `Err` says why nothing was saved.
    fn save(&mut self, _name: &str, _plan: &Plan) -> Result<crate::save::Saved, String> {
        Err(crate::save::words::NO_MACHINE.to_owned())
    }

    /// Saves the configuration `name` as [`Machine::save`] does, and hands
    /// `before` each real command the save runs, exactly as it runs it and
    /// before it runs it. `Err` from `before` stops the save there: that
    /// command does not run, and the save fails with the reason. A
    /// machine that cannot name its commands hands `before` one line that
    /// names the save and the file it writes, before it saves.
    ///
    /// References:
    /// - ADR-1208 D5, "A live run says what it does": each real command is
    ///   logged before it runs, and one that cannot be logged does not run.
    fn save_logged(
        &mut self,
        name: &str,
        plan: &Plan,
        before: crate::save::privileged::Before<'_>,
    ) -> Result<crate::save::Saved, String> {
        before(&crate::player::words::save_command(name))?;
        self.save(name, plan)
    }

    /// Saves as [`Machine::save_logged`] does, handing `watch` each line
    /// the privileged step prints as it comes, and `None` at each tick
    /// with none, so the loop goes on drawing while `apply` tries the
    /// install on a running vtium; [`crate::save::privileged::Go::Stop`]
    /// ends the step, and so the trial. A machine with no step that prints
    /// as it goes saves as [`Machine::save_logged`] does.
    ///
    /// References:
    /// - ADR-1401 D12, its note of 2026-12-03: `apply` waits until vtium
    ///   shows the trial, and Ctrl-C ends it.
    fn save_watched(
        &mut self,
        name: &str,
        plan: &Plan,
        before: crate::save::privileged::Before<'_>,
        _watch: crate::save::privileged::Watch<'_>,
    ) -> Result<crate::save::Saved, String> {
        self.save_logged(name, plan, before)
    }

    /// Asks root to preview `text`, the configuration `name`'s vtium.conf
    /// with NEW PATH applied, on a running vtium, through the step Save
    /// uses ([`super::preview`]), handing `before` each command exactly
    /// as it runs it, and `watch` each line it prints, as
    /// [`Machine::save_watched`] does, so the loop goes on drawing and
    /// Esc ends the preview. On the TUI's raw terminal sudo may not ask
    /// for the password, and the step hands back
    /// [`super::preview::Previewing::Password`]; on the terminal the loop
    /// handed back, sudo asks there. `Err` says why nothing was
    /// previewed. A machine with no root step says so.
    fn preview(
        &mut self,
        _name: &str,
        _text: &str,
        _before: crate::save::privileged::Before<'_>,
        _watch: crate::save::privileged::Watch<'_>,
    ) -> Result<super::preview::Previewing, String> {
        Err(super::words::NO_PREVIEW.to_owned())
    }

    /// Runs the person's editor on a copy of `text`, the configuration
    /// `name`'s vtium.conf, on the terminal the loop has handed back, then
    /// checks the copy. `Err` says why the editor did not run. A machine
    /// with no editor says so.
    fn edit(&mut self, _name: &str, _text: &str) -> Result<crate::editor::Edited, String> {
        Err(crate::editor::words::NO_EDITOR.to_owned())
    }

    /// Runs `vtium check-config` on `document` as it stands, with its font
    /// sets: what it found, and the path its lines name the draft by.
    /// `Err` says why the check could not run; a machine with no check
    /// says so.
    fn check(&mut self, _document: &Document) -> Result<(Checked, PathBuf), String> {
        Err(super::words::NO_CHECK.to_owned())
    }

    /// Runs `vtium check-config` on `document` as [`Machine::check`] does,
    /// with the font sets and color schemes of its draft in `store` in
    /// place of the person's own drafts: a macro's scratch copy checks its
    /// own drafts this way. A machine with no check says so.
    fn check_in(
        &mut self,
        _document: &Document,
        _store: &vtium_config_core::store::Store,
    ) -> Result<(Checked, PathBuf), String> {
        Err(super::words::NO_CHECK.to_owned())
    }

    /// What the walk of the fonts in use reads on this machine besides the
    /// document and the scan: the batch, the layers' folder, kbd's folders
    /// and the user vtium-config runs as. `None` where the machine has
    /// nothing to read, and the walk lists no font.
    fn font_reads(&mut self) -> Option<FontReads> {
        None
    }

    /// What the walk reads, as [`Machine::font_reads`] reads it, with the
    /// batch as an install of `saved`, changes to the active resources,
    /// would leave it: what a macro's scratch copy reads after its Save,
    /// which installs nothing. A machine that cannot work the batch out
    /// reads nothing once `saved` holds a change.
    fn font_reads_after(&mut self, saved: &vtium_config_core::batch::Changes) -> Option<FontReads> {
        if saved.is_empty() {
            self.font_reads()
        } else {
            None
        }
    }

    /// What the previews read of this machine for `document`: the density
    /// and the mode the first display runs at under its `mode` lines, the
    /// locale and the console's terminal. `None` where the machine has
    /// nothing to read, and the shared state keeps what it holds.
    fn facts(&mut self, _document: &Document) -> Option<vtium_config_core::preview::Machine> {
        None
    }

    /// Asks the font helper for the character cell of the font set `font`
    /// at `height` pixels, which comes back through `back` as
    /// [`Helped::Celled`]. A machine with no font helper answers
    /// [`Helped::Nothing`].
    fn cell(
        &mut self,
        _font: String,
        _draft: Option<std::sync::Arc<str>>,
        _height: u32,
        back: &Back,
    ) {
        back.send(Helped::Nothing);
    }

    /// Asks the font helper for the picture of the console that `shot`
    /// names, which comes back as [`Helped::Pictured`], or as
    /// [`Helped::Filtered`] where the shot names an effect. A machine with
    /// no font helper answers [`Helped::Nothing`].
    fn picture(&mut self, _shot: Shot, back: &Back) {
        back.send(Helped::Nothing);
    }

    /// Asks the font helper for the detailed specimen of `font` at
    /// `height` pixels in at most `max` pixels, its summary counted on a
    /// display of `display` pixels, and for the picture of each script
    /// card of `cards`, which come back as [`Helped::Detailed`]. A machine
    /// with no font helper answers [`Helped::Nothing`].
    fn specimen(
        &mut self,
        _font: String,
        _height: u32,
        (_max, _display): ((u32, u32), (u32, u32)),
        (_extra, _cards): (String, Vec<vtium_config_core::specimen::CardAsk>),
        back: &Back,
    ) {
        back.send(Helped::Nothing);
    }

    /// Asks the font helper for the summary of `font` at `height` pixels,
    /// for a terminal that shows no pictures, which comes back as
    /// [`Helped::Summarized`]. A machine with no font helper answers
    /// [`Helped::Nothing`].
    fn summary(&mut self, _font: String, _height: u32, back: &Back) {
        back.send(Helped::Nothing);
    }

    /// Asks for a pointer card laid out for the console size and frame.
    /// It comes back as [`Helped::Pointers`]. A machine with no font helper answers
    /// [`Helped::Nothing`].
    fn pointers(&mut self, _theme: PathBuf, _size: u32, _max: (u32, u32), back: &Back) {
        back.send(Helped::Nothing);
    }

    /// Asks the font helper which sources each of the font sets `fonts`
    /// lacks, which comes back as [`Helped::Sourced`]. A machine with no
    /// font helper finds none, and nothing waits for the answer.
    fn sources(&mut self, _fonts: Vec<String>, _back: &Back) {}

    /// Asks the font helper what each of the font files `paths` is, which
    /// comes back a few at a time as [`Helped::Described`]. A machine with
    /// no font helper describes none, and the files stay undescribed.
    fn describe(&mut self, _paths: vtium_config_core::discover::Scan, _back: &Back) {}
}

/// A machine with nothing to read or install.
#[derive(Clone, Copy, Debug, Default)]
pub struct Nowhere;

impl Machine for Nowhere {
    fn devices(&mut self) -> Option<Present> {
        None
    }

    fn ready_font(&mut self, _source: &Path) -> Result<Ready, String> {
        Err(super::words::NO_INSTALL.to_owned())
    }
}

/// This machine.
#[derive(Debug)]
pub struct System {
    paths: Paths,
    roots: Roots,
    /// udev's control socket, which says whether its daemon runs.
    control: PathBuf,
}

impl System {
    /// This machine, with vtium-config's `paths`, its devices under
    /// `roots`, and udev's daemon found by its control socket `control`.
    pub fn new(paths: Paths, roots: Roots, control: PathBuf) -> System {
        System {
            paths,
            roots,
            control,
        }
    }

    /// Only sudo holds the credential. Its validation and reset commands
    /// use the terminal and policy of the privileged step.
    fn sudo(paths: &Paths, options: &[&str]) -> bool {
        use std::process::{Command, Stdio};
        if rustix::process::geteuid().is_root() || !paths.targets().is_system() {
            return false;
        }
        vtium_config_core::host::program(&paths.sudo)
            .and_then(|program| {
                Command::new(program)
                    .args(options)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
            })
            .is_ok_and(|status| status.success())
    }
}

impl Machine for System {
    fn check_sudo(&self, reply: Box<dyn FnOnce(bool) + Send>) {
        // -N leaves the timestamp alone and -n forbids a prompt. The
        // policy lookup itself can still take time.
        let paths = self.paths.clone();
        std::thread::spawn(move || reply(Self::sudo(&paths, &["-n", "-N", "-v"])));
    }

    fn forget_sudo(&mut self) -> bool {
        Self::sudo(&self.paths, &["-k"])
    }

    fn devices(&mut self) -> Option<Present> {
        Some(vtium_config_core::flowmodel::present(
            &self.roots,
            &self.control,
        ))
    }

    fn ready_font(&mut self, source: &Path) -> Result<Ready, String> {
        let font = SystemFont::read(source, &self.paths.targets())?;
        Ok(Ready {
            placement: font.placement(),
            source: font.source,
            target: font.target,
        })
    }

    fn installed(&mut self) -> Result<Installed, String> {
        crate::save::privileged::installed(&self.paths)
    }

    fn save(&mut self, name: &str, plan: &Plan) -> Result<crate::save::Saved, String> {
        self.save_logged(name, plan, &mut |_| Ok(()))
    }

    fn save_logged(
        &mut self,
        name: &str,
        plan: &Plan,
        before: crate::save::privileged::Before<'_>,
    ) -> Result<crate::save::Saved, String> {
        let mut on = |_: Option<&str>| crate::save::privileged::Go::On;
        crate::save::privileged::save(&self.paths, name, plan, before, &mut on)
    }

    fn save_watched(
        &mut self,
        name: &str,
        plan: &Plan,
        before: crate::save::privileged::Before<'_>,
        watch: crate::save::privileged::Watch<'_>,
    ) -> Result<crate::save::Saved, String> {
        crate::save::privileged::save(&self.paths, name, plan, before, watch)
    }

    fn preview(
        &mut self,
        name: &str,
        text: &str,
        before: crate::save::privileged::Before<'_>,
        watch: crate::save::privileged::Watch<'_>,
    ) -> Result<super::preview::Previewing, String> {
        let store = vtium_config_core::store::Store::system().map_err(|f| f.text().to_owned())?;
        let session = vtium_config_core::drafts::Session {
            store,
            paths: &self.paths,
        };
        let asks = crate::save::privileged::line_mode();
        let mut run = |argv: &[std::ffi::OsString]| {
            crate::save::privileged::run_watched(argv, asks, &mut *watch)
        };
        let sudo = if asks {
            crate::save::privileged::Sudo::Asks
        } else {
            crate::save::privileged::Sudo::Quiet
        };
        super::preview::ask_root(&session, name, text, sudo, &mut run, before)
    }

    fn edit(&mut self, name: &str, text: &str) -> Result<crate::editor::Edited, String> {
        let store = vtium_config_core::store::Store::system().map_err(|f| f.text().to_owned())?;
        let session = vtium_config_core::drafts::Session {
            store,
            paths: &self.paths,
        };
        crate::editor::run(&session, name, text, &|k| std::env::var(k).ok())
    }

    fn check(&mut self, document: &Document) -> Result<(Checked, PathBuf), String> {
        let store = vtium_config_core::store::Store::system().map_err(|f| f.text().to_owned())?;
        self.check_in(document, &store)
    }

    fn check_in(
        &mut self,
        document: &Document,
        store: &vtium_config_core::store::Store,
    ) -> Result<(Checked, PathBuf), String> {
        let name = document.name();
        let shown = store.draft_path(name).map_err(|f| f.text().to_owned())?;
        let session = vtium_config_core::drafts::Session {
            store: store.clone(),
            paths: &self.paths,
        };
        let checked = session
            .check(name, document.text(), &shown)
            .map_err(|f| f.text().to_owned())?;
        Ok((checked, shown))
    }

    fn font_reads(&mut self) -> Option<FontReads> {
        Some(FontReads::read(
            &self.paths,
            rustix::process::geteuid().as_raw(),
        ))
    }

    fn font_reads_after(&mut self, saved: &vtium_config_core::batch::Changes) -> Option<FontReads> {
        Some(FontReads::read_after(
            &self.paths,
            rustix::process::geteuid().as_raw(),
            saved,
        ))
    }
}
