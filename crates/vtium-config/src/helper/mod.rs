//! The binary's machine for the TUI: this machine as
//! [`vtium_config_tui::live::machine::System`] reads and acts on it, with
//! the font helper's steps added. The font helper is this binary run as
//! `serve`, which [`crate::specimen::Helper`] starts. Each step runs on a
//! thread of its own and hands its answer back through the loop's way
//! back, so the TUI goes on reading keys while a picture is drawn
//! ([`steps`]).
//!
//! The machine reads the connected displays at start and again on Read
//! devices again, and gives the previews' facts for a document: the
//! density a size in points is drawn at and the size in pixels that the
//! displays share under the document's `mode` lines ([`facts`]).
//!
//! References:
//! - ADR-1206 D2: the loop alone reads the machine and asks the font helper.
//! - ADR-1206 D9: the binary builds the tabs and the machine, and hands them to the shell.
//! - ADR-1201 D4: the picture of the console with the change applied, drawn by the font helper.

pub mod facts;
pub mod steps;
mod words;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use vtium_config_core::document::{Document, Installed};
use vtium_config_core::draft::Plan;
use vtium_config_core::drafts::Checked;
use vtium_config_core::flowmodel::Present;
use vtium_config_core::places::Paths;
use vtium_config_core::preview::{self, ASSUMED_DISPLAY};
use vtium_config_core::specimen::Shot;
use vtium_config_core::ui::shared::FontReads;
use vtium_config_tui::live::machine::{Back, Machine, Ready, System};
use vtium_platform::listing::Roots;

pub use facts::{DpiFrom, density, frit_text, locale, mirrored};

use crate::display::Display;

/// This machine, with the font helper.
pub struct Helper {
    system: System,
    /// sysfs, where the displays are read.
    sys: PathBuf,
    /// The connected displays, read at start and on Read devices again.
    displays: Vec<Display>,
    /// The console's terminal, as `VTIUM_HEAD` names it.
    head: Option<String>,
    /// The display a summary's grid is counted on: the mode the first
    /// display runs at under the document last read, else 640×480.
    display: (u32, u32),
    tools: steps::Tools,
}

impl Helper {
    /// This machine, with vtium-config's `paths`, whose `helper` is the
    /// font helper, its devices under `roots`, udev's daemon found by its
    /// control socket `control`, and the open document's vtium.conf text
    /// `conf`, which sets the display's mode and the density.
    pub fn new(paths: Paths, roots: Roots, control: PathBuf, conf: Option<&str>) -> Helper {
        let displays = crate::display::displays(&paths.sys);
        let euid = crate::batch::rule_user(&paths.targets(), &paths.sudo);
        let tools = steps::Tools {
            frits: paths.frits.clone().unwrap_or_default(),
            helper: paths.helper.clone(),
            locale: locale(),
            looks: vtium_config_core::found::effects::Folders::system(None).looks,
            euid,
            fonts_cache: vtium_config_core::found::cache::system_file(),
            kept: Arc::default(),
        };
        let mut helper = Helper {
            sys: paths.sys.clone(),
            system: System::new(paths, roots, control),
            displays,
            head: std::env::var("VTIUM_HEAD").ok().filter(|h| !h.is_empty()),
            display: ASSUMED_DISPLAY,
            tools,
        };
        helper.machine_facts(conf.unwrap_or_default());
        helper
    }

    /// What the previews read of this machine for the vtium.conf `conf`,
    /// which the shared state starts with; the display a summary is
    /// counted on follows it.
    pub fn machine_facts(&mut self, conf: &str) -> preview::Machine {
        let machine = facts::machine(
            conf,
            &self.displays,
            &self.tools.locale,
            self.head.as_deref(),
        );
        self.display = machine.display.unwrap_or(ASSUMED_DISPLAY);
        machine
    }
}

impl Machine for Helper {
    fn check_sudo(&self, reply: Box<dyn FnOnce(bool) + Send>) {
        self.system.check_sudo(reply);
    }

    fn forget_sudo(&mut self) -> bool {
        self.system.forget_sudo()
    }

    fn devices(&mut self) -> Option<Present> {
        self.displays = crate::display::displays(&self.sys);
        self.system.devices()
    }

    fn ready_font(&mut self, source: &Path) -> Result<Ready, String> {
        self.system.ready_font(source)
    }

    fn installed(&mut self) -> Result<Installed, String> {
        self.system.installed()
    }

    fn save(&mut self, name: &str, plan: &Plan) -> Result<vtium_config_tui::save::Saved, String> {
        // a save can write font sets and system fonts, so a kept cell or
        // picture of a font set by its name may no longer be what it draws
        self.tools.forget();
        self.system.save(name, plan)
    }

    /// Saves as [`Machine::save`] does, handing `before` each command the
    /// privileged step runs, with the install bundle's real folder, so a
    /// live run logs the command exactly as it runs (ADR-1208 D5).
    fn save_logged(
        &mut self,
        name: &str,
        plan: &Plan,
        before: vtium_config_tui::save::privileged::Before<'_>,
    ) -> Result<vtium_config_tui::save::Saved, String> {
        self.tools.forget();
        self.system.save_logged(name, plan, before)
    }

    /// Saves as [`Machine::save_logged`] does, handing `watch` each line
    /// the privileged step prints as it comes, so Save's screen shows the
    /// trial `apply` runs (ADR-1401 D12).
    fn save_watched(
        &mut self,
        name: &str,
        plan: &Plan,
        before: vtium_config_tui::save::privileged::Before<'_>,
        watch: vtium_config_tui::save::privileged::Watch<'_>,
    ) -> Result<vtium_config_tui::save::Saved, String> {
        self.tools.forget();
        self.system.save_watched(name, plan, before, watch)
    }

    fn preview(
        &mut self,
        name: &str,
        text: &str,
        before: vtium_config_tui::save::privileged::Before<'_>,
        watch: vtium_config_tui::save::privileged::Watch<'_>,
    ) -> Result<vtium_config_tui::live::preview::Previewing, String> {
        self.system.preview(name, text, before, watch)
    }

    fn edit(&mut self, name: &str, text: &str) -> Result<vtium_config_tui::editor::Edited, String> {
        self.system.edit(name, text)
    }

    fn check(&mut self, document: &Document) -> Result<(Checked, PathBuf), String> {
        self.system.check(document)
    }

    fn check_in(
        &mut self,
        document: &Document,
        store: &vtium_config_core::store::Store,
    ) -> Result<(Checked, PathBuf), String> {
        self.system.check_in(document, store)
    }

    fn font_reads(&mut self) -> Option<FontReads> {
        self.system.font_reads()
    }

    fn font_reads_after(&mut self, saved: &vtium_config_core::batch::Changes) -> Option<FontReads> {
        self.system.font_reads_after(saved)
    }

    fn facts(&mut self, document: &Document) -> Option<preview::Machine> {
        Some(self.machine_facts(document.text()))
    }

    fn cell(&mut self, font: String, draft: Option<std::sync::Arc<str>>, height: u32, back: &Back) {
        self.tools.cell(font, draft, height, back);
    }

    fn picture(&mut self, shot: Shot, back: &Back) {
        self.tools.picture(shot, back);
    }

    fn specimen(
        &mut self,
        font: String,
        height: u32,
        (max, display): ((u32, u32), (u32, u32)),
        text: (String, Vec<crate::specimen::CardAsk>),
        back: &Back,
    ) {
        self.tools
            .specimen(font, height, (max, display), text, back);
    }

    fn summary(&mut self, font: String, height: u32, back: &Back) {
        self.tools.summary(font, height, self.display, back);
    }

    fn pointers(&mut self, theme: PathBuf, size: u32, max: (u32, u32), back: &Back) {
        self.tools.pointers(theme, size, max, back);
    }

    fn sources(&mut self, fonts: Vec<String>, back: &Back) {
        self.tools.sources(fonts, back);
    }

    fn describe(&mut self, paths: crate::discover::Scan, back: &Back) {
        self.tools.describe(paths, back);
    }
}
