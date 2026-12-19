//! The book's machine: the laptop padnoir of the design notes book on
//! vtium-config (docs/design-notes/vtium-config/), built from
//! vtium-config-core's fixtures, with its drafts, its installed history
//! and its check kept in memory.
//!
//! padnoir has one built-in display, eDP-1, an HDMI port with nothing
//! connected, its keyboard, its touchpad, the ThinkPad buttons and a power
//! button. Its fonts, effects, color schemes and pointers are the ones the
//! screen map's machine finds (`fixture::found::padnoir`). The open
//! configuration holds the text the caller gives, made from the installed
//! text the caller gives. Save installs the draft in memory the way a
//! macro's scratch copy installs it, and puts the version it replaces at
//! the top of History. vtium runs on VT 1 with a control socket, so each
//! Save tries the new file there first, where k keeps it, then reloads it
//! there, and Save asks whether to restart vtium only where a changed key
//! waits for a restart. The check finds what `vtium check-config` finds in
//! the fonts on this machine, in the console's own sentences, and adds the
//! caller's extra problems.
//!
//! The same machine also stands in for the screen baselines' fixtures, so a
//! macro can play on any of them.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use vtium_config_core::batch::{Changes, Folders, Start, View};
use vtium_config_core::document::{Base, Content, Desk, Document, Documents, Installed, Version};
use vtium_config_core::draft::{After, Plan};
use vtium_config_core::drafts::{Checked, Verdict};
use vtium_config_core::fixture;
use vtium_config_core::flowmodel::Present;
use vtium_config_core::found::{Found, Origin};
use vtium_config_core::ui::Shared;
use vtium_config_core::ui::shared::FontReads;
use vtium_config_core::vts::{self, Applied, Outcome, Question, Reload, Trial};
use vtium_config_tui::live::machine::{Machine, Ready};
use vtium_config_tui::save::{Saved, Step};
use vtium_settings::control::{Answer, Wait};
use vtium_settings::keys::Reload as KeyClass;
use vtium_settings::{Class, Identity};

/// Chapter 1's configuration: the `/etc/vtium/vtium.conf` padnoir holds
/// when the book starts.
pub const PADNOIR_CONF: &str = include_str!("../book/padnoir.conf");

/// The font set cullet-mono that chapter 1's look draws.
pub const CULLET_MONO: &str = include_str!("../book/cullet-mono.vtfrit");

/// When the book machine's first Save happens: 2026-11-28 at 10:00 UTC.
/// Each later Save is ten minutes on.
pub const FIRST_SAVE: u64 = 1_795_860_000;

/// Chapter 3's configuration: chapter 1's with My-Look at 11 pt, the
/// change chapter 2 leaves not saved.
pub const SAVING_CONF: &str = include_str!("../book/03-saving.conf");

/// The installed file as root leaves it in chapter 4: chapter 3's save
/// with the line `osd = full` that root adds by hand.
pub const ON_DISK_CONF: &str = include_str!("../book/04-on-disk.conf");

/// The installed file from chapter 5 on: chapter 4's save, My-Look at
/// 12 pt beside root's `osd = full`.
pub const LOOKS_CONF: &str = include_str!("../book/05-looks.conf");

/// Chapter 5 added Evening. Chapter 6 assigns it to the new work group.
const EVENING_CONF: &str = include_str!("../book/06-flow.conf");
const WORK_CONF: &str = include_str!("../book/07-work.conf");
const DEJAVU: &str = include_str!("../book/dejavu-sans-mono.vtfrit");

/// 2026-11-28 at `hour`:`minute` UTC, in seconds since 1970, as the book
/// names the time of each save.
const fn at(hour: u64, minute: u64) -> u64 {
    FIRST_SAVE - 10 * 3600 + hour * 3600 + minute * 60
}

/// Where the person's drafts live, as the check names the file it read.
const DRAFTS: &str = "/home/user/.config/vtium/drafts";

/// The devices the book's machine has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Devices {
    /// The laptop padnoir.
    Laptop,
    /// The screen map's machine's devices.
    ScreenMap,
}

/// What the book's machine starts with.
#[derive(Clone, Debug)]
pub struct Setup {
    /// The open configuration's name.
    pub name: String,
    /// The open configuration's text.
    pub conf: String,
    /// The installed text it was made from.
    pub installed: String,
    /// Font sets installed beside the screen map's, by name.
    pub frits: Vec<(String, String)>,
    /// Other configurations in the person's drafts, by name.
    pub drafts: Vec<(String, String)>,
    /// The installed history, newest first.
    pub versions: Vec<Version>,
    /// Lines the check reports beside what it finds in the fonts.
    pub problems: Vec<String>,
    /// The installed text Save's read finds instead, as when root edited
    /// the file by hand.
    pub on_disk: Option<String>,
    pub devices: Devices,
    /// When the first Save happens, in seconds since 1970.
    pub save_at: u64,
}

impl Setup {
    /// The book at its start: padnoir holding chapter 1's configuration,
    /// as installed, with the font set cullet-mono.
    pub fn chapter_one() -> Setup {
        Setup {
            name: "padnoir".to_owned(),
            conf: PADNOIR_CONF.to_owned(),
            installed: PADNOIR_CONF.to_owned(),
            frits: vec![("cullet-mono".to_owned(), CULLET_MONO.to_owned())],
            drafts: Vec::new(),
            versions: Vec::new(),
            problems: Vec::new(),
            on_disk: None,
            devices: Devices::Laptop,
            save_at: FIRST_SAVE,
        }
    }

    /// The book as chapter `n` starts, for each chapter whose screens a
    /// macro under `book/` draws: what padnoir holds, what is installed,
    /// what History lists and when the chapter's save happens. `None` for
    /// a chapter that no macro draws.
    pub fn chapter(n: u8) -> Option<Setup> {
        let installed = |text: &str, history: usize, save_at: u64| {
            let mut setup = Setup::chapter_one();
            setup.conf = text.to_owned();
            setup.installed = text.to_owned();
            setup.save_at = save_at;
            // Each save records the file it replaced. History opens at the newest.
            setup.versions = [
                (at(9, 40), PADNOIR_CONF),
                (at(10, 20), ON_DISK_CONF),
                (at(11, 0), LOOKS_CONF),
                (at(11, 30), EVENING_CONF),
            ]
            .into_iter()
            .take(history)
            .enumerate()
            .rev()
            .map(|(index, (when, text))| Version {
                draft: setup.name.clone(),
                number: index as u32 + 1,
                when,
                text: text.to_owned(),
            })
            .collect();
            setup
        };
        Some(match n {
            1 | 2 => Setup::chapter_one(),
            3 => Setup {
                conf: SAVING_CONF.to_owned(),
                save_at: at(9, 40),
                ..Setup::chapter_one()
            },
            4 => Setup {
                on_disk: Some(ON_DISK_CONF.to_owned()),
                ..installed(SAVING_CONF, 1, at(10, 20))
            },
            5 => installed(LOOKS_CONF, 2, at(11, 0)),
            6..=9 => {
                let mut setup = if n == 6 {
                    installed(EVENING_CONF, 3, at(11, 30))
                } else {
                    installed(WORK_CONF, 4, at(12, 0))
                };
                setup
                    .frits
                    .push(("dejavu-sans-mono".to_owned(), DEJAVU.to_owned()));
                setup
            }
            10 => installed(LOOKS_CONF, 0, at(12, 10)),
            11 => installed(LOOKS_CONF, 0, at(12, 21)),
            _ => return None,
        })
    }
}

/// The book machine's desk: the drafts and the installed history in
/// memory, shared with the machine, so Save installs the draft it names
/// and adds the version it replaces to History.
#[derive(Clone, Debug, Default)]
struct BookDesk(Rc<RefCell<Kept>>);

#[derive(Debug, Default)]
struct Kept {
    drafts: BTreeMap<String, Content>,
    versions: Vec<Version>,
}

impl Desk for BookDesk {
    fn write(&mut self, name: &str, content: &Content) -> Result<(), String> {
        self.0
            .borrow_mut()
            .drafts
            .insert(name.to_owned(), content.clone());
        Ok(())
    }

    fn read(&self, name: &str) -> Result<Option<Content>, String> {
        Ok(self.0.borrow().drafts.get(name).cloned())
    }

    fn configurations(&self) -> Result<Vec<String>, String> {
        Ok(self.0.borrow().drafts.keys().cloned().collect())
    }

    fn versions(&self) -> Result<Vec<Version>, String> {
        Ok(self.0.borrow().versions.clone())
    }

    fn rename(&mut self, from: &str, to: &str) -> Result<(), String> {
        let mut kept = self.0.borrow_mut();
        if kept.drafts.contains_key(to) {
            return Err(format!("{to} is taken"));
        }
        let content = kept
            .drafts
            .remove(from)
            .ok_or_else(|| format!("no {from}"))?;
        kept.drafts.insert(to.to_owned(), content);
        Ok(())
    }

    fn remove(&mut self, name: &str) -> Result<(), String> {
        self.0
            .borrow_mut()
            .drafts
            .remove(name)
            .map(|_| ())
            .ok_or_else(|| format!("no {name}"))
    }
}

fn display(connector: &str) -> Identity {
    let mut d = Identity::display();
    d.connector = Some(connector.to_owned());
    d.card = Some("pci-0000:00:02.0".to_owned());
    d
}

fn input(class: Class, name: &str, path: &str, id: (u16, u16)) -> Identity {
    let mut d = Identity::input().with_class(class);
    d.name = Some(name.to_owned());
    d.path = Some(path.to_owned());
    d.id = Some(id);
    d
}

/// The laptop padnoir's devices, as the Flow tab's padnoir examples hold
/// them.
pub fn laptop() -> Present {
    let mut extra = input(
        Class::Key,
        "ThinkPad Extra Buttons",
        "platform-thinkpad_acpi",
        (0x17aa, 0x5054),
    );
    extra.classes = extra.classes.with(Class::Keyboard);
    Present {
        devices: vec![
            display("eDP-1"),
            display("HDMI-A-1"),
            input(
                Class::Keyboard,
                "AT Translated Set 2 keyboard",
                "platform-i8042-serio-0",
                (0x0001, 0x0001),
            ),
            input(
                Class::Touchpad,
                "SynPS/2 Synaptics TouchPad",
                "platform-i8042-serio-1",
                (0x0002, 0x0007),
            ),
            extra,
            input(
                Class::Key,
                "Power Button",
                "LNXPWRBN/button/input0",
                (0x0000, 0x0001),
            ),
        ],
        udev: true,
    }
}

/// What vtium-config reads to tell which fonts are active: the batch file
/// listing each font of `found` that a list, the batch file or a fresh
/// install activates, and its lines that turn fonts off.
fn reads(found: &Found) -> FontReads {
    let mut batch = String::new();
    for f in found.fonts.files() {
        let path = f.path();
        match &f.resource.origin {
            Origin::BatchFile | Origin::FreshInstall | Origin::List { .. } => {
                batch.push_str(&format!("{}\n", path.display()));
            }
            Origin::TurnedOff { .. } => {
                if let Some(line) = vtium_settings::batch::off_line(path) {
                    batch.push_str(&line);
                    batch.push('\n');
                }
            }
            Origin::Nothing => {}
        }
    }
    let start = Start {
        fresh: vtium_settings::batch::Batch::default(),
        folders: Folders {
            package: PathBuf::from("/nonexistent/vtium-fixture/package-lists"),
            admin: PathBuf::from("/nonexistent/vtium-fixture/batch.d"),
        },
        trust: vtium_settings::Trust::running_as(0),
    };
    FontReads {
        view: View::new(Some(batch.as_bytes()), &start),
        layers: None,
        frits: None,
        kbd_dirs: Vec::new(),
        system_fonts: None,
        euid: 1000,
    }
}

/// Installs the color schemes of the administrator's folder that `shared`
/// finds, so the Looks tab lists them as installed.
fn install_schemes(shared: &mut Shared) {
    let admin = Path::new(fixture::found::ETC_PALETTES);
    let schemes = shared
        .found
        .palettes
        .files
        .iter()
        .filter(|f| f.resource.path.parent() == Some(admin))
        .map(|f| {
            let text = match &f.colors {
                Ok(p) => vtium_config_core::schemes::text(
                    &format!("{}: a scheme of the fixture", f.name),
                    p,
                ),
                Err(_) => "this line is not a setting\n".to_owned(),
            };
            (f.name.clone(), text.into_bytes())
        })
        .collect();
    let installed = Installed {
        schemes,
        ..shared.document().installed().clone()
    };
    shared.documents.refresh(installed);
}

/// What `vtium check-config` says of the fonts of `document` on the book
/// machine, in the console's own sentences as the fresh fixture's check
/// writes them. It judges the fonts against the batch the system holds,
/// `installed_batch`, so the document's own changes to the active fonts
/// count once Save installs them. The lines of `extra` follow.
fn check(
    document: &Document,
    installed_batch: &Changes,
    found: &Found,
    reads: &FontReads,
    extra: &[String],
) -> Checked {
    use vtium_config_core::fontuse::State;
    use vtium_settings::fonts_report::{self, Named};
    let mut content = document.content().clone();
    content.active = installed_batch.clone();
    let document = Document::new(document.name(), content, document.installed().clone());
    let used = reads.walk(&document, &found.fonts);
    let batch = vtium_settings::batch::BATCH_FILE;
    let activate = format!(
        "A font is active while {batch} lists the path of the font file. To activate the font, press [Space] on it in vtium-config's Fonts tab, or run vtium-config activate with the path of the file. Then install the change."
    );
    let mut problems = Vec::new();
    for font in &used.fonts {
        let Some(user) = font.users.first() else {
            continue;
        };
        let set = &user.font_set;
        let family = font.named.strip_prefix("font:");
        match (&font.state, &font.path, family) {
            (State::NotActive, Some(path), Some(family)) => problems.push(format!(
                "Font set {set} needs the font {family}, and the font file {} is not active. vtium treats the font as missing and draws its characters from the next font in the font set. {activate}",
                path.display()
            )),
            (State::NotActive, Some(path), None) => problems.push(format!(
                "/etc/vtium/fonts/{set}.vtfrit:1: The font {} is not active. vtium treats the font as missing and draws its characters from the next font in the font set. {activate}",
                path.display()
            )),
            (State::Missing, None, Some(family)) => {
                let mut line = fonts_report::missing(set, family, Named::ByName);
                line.push(' ');
                line.push_str(&fonts_report::how_to_install());
                problems.push(line);
            }
            _ => {}
        }
    }
    problems.extend(extra.iter().cloned());
    let verdict = if problems.is_empty() {
        Verdict::Passed
    } else {
        Verdict::MissingFonts
    };
    Checked {
        verdict,
        problems,
        notes: Vec::new(),
    }
}

/// How the book's machine checks a configuration.
enum Checks {
    /// It checks the fonts on its own scan, as the book's machine does.
    Fonts {
        found: Box<Found>,
        extra: Vec<String>,
    },
    /// It gives the check its fixture holds, as a baselines' fixture does.
    Fixed(Option<(Checked, PathBuf)>),
}

/// The machine a macro or the demo plays on, as the loop reads it.
pub struct Book {
    desk: Option<BookDesk>,
    saves: u64,
    save_at: u64,
    /// The active fonts that Saves installed so far.
    saved_batch: Changes,
    present: Present,
    installed: Installed,
    on_disk: Option<String>,
    reads: FontReads,
    checks: Checks,
}

/// The shared state and the machine of the book, from `setup`.
pub fn book(setup: Setup) -> (Shared, Book) {
    let Setup {
        name,
        conf,
        installed,
        frits: extra_frits,
        drafts,
        versions,
        problems,
        on_disk,
        devices,
        save_at,
    } = setup;
    let mut frits = fixture::padnoir::frits();
    for (n, text) in extra_frits {
        frits.insert(n, text.into_bytes());
    }
    let desk = BookDesk::default();
    let content = |text: String| Content {
        text,
        base: Base::of(Some(&installed)),
        ..Content::default()
    };
    {
        let mut kept = desk.0.borrow_mut();
        for (n, text) in drafts {
            kept.drafts.insert(n, content(text));
        }
        kept.versions = versions;
        kept.drafts.insert(name.clone(), content(conf.clone()));
    }
    let present = match devices {
        Devices::Laptop => laptop(),
        Devices::ScreenMap => fixture::padnoir::present(),
    };
    let document = Document::new(
        &name,
        content(conf),
        Installed {
            text: Some(installed.clone()),
            frits,
            schemes: Default::default(),
        },
    );
    let mut shared = Shared::new(
        Documents::new(document, Box::new(desk.clone())),
        present.clone(),
    );
    // the book's person works at padnoir's console, so Save tries the
    // configuration there, wherever the book's test runs
    shared.installs.away = false;
    shared.installs.euid = fixture::USER;
    fixture::HOSTNAME.clone_into(&mut shared.hostname);
    shared.found = fixture::found::padnoir();
    install_schemes(&mut shared);
    let reads = reads(&shared.found);
    shared.read_fonts(reads.clone());
    let checked = check(
        shared.document(),
        &Changes::default(),
        &shared.found,
        &reads,
        &problems,
    );
    shared.checked(checked, PathBuf::from(format!("{DRAFTS}/{name}.conf")));
    let book = Book {
        desk: Some(desk),
        saves: 0,
        save_at,
        saved_batch: Changes::default(),
        present,
        installed: shared.document().installed().clone(),
        on_disk,
        reads,
        checks: Checks::Fonts {
            found: Box::new(shared.found.clone()),
            extra: problems,
        },
    };
    (shared, book)
}

/// One of the screen baselines' fixtures, which a macro can play on too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fixture {
    /// The screen map's machine.
    ScreenMap,
    /// The large machine.
    Large,
    /// A fresh install.
    Fresh,
}

/// The shared state of a baselines' fixture, with what `vtium check-config`
/// finds in its open configuration, and a machine that saves nothing.
pub fn on_fixture(which: Fixture, on_disk: Option<String>) -> (Shared, Book) {
    let mut shared = match which {
        Fixture::ScreenMap => fixture::padnoir::shared(),
        Fixture::Large => fixture::large::shared(),
        Fixture::Fresh => fixture::fresh::shared(),
    };
    match which {
        Fixture::ScreenMap => fixture::padnoir::checked(&mut shared),
        Fixture::Large => fixture::large::checked(&mut shared),
        Fixture::Fresh => fixture::fresh::checked(&mut shared),
    }
    let reads = match which {
        Fixture::Fresh => fixture::fresh::reads(),
        _ => reads(&shared.found),
    };
    let shown = fixture::shown(shared.document().name());
    let fixed = shared.check.as_ref().map(|c| (c.checked().clone(), shown));
    let book = Book {
        desk: None,
        saves: 0,
        save_at: FIRST_SAVE,
        saved_batch: Changes::default(),
        present: shared.present.clone(),
        installed: shared.document().installed().clone(),
        on_disk,
        reads,
        checks: Checks::Fixed(fixed),
    };
    (shared, book)
}

/// What the vtium on the book's laptop answers a reload of the vtium.conf
/// `conf` over `installed` with: each changed key that waits, for the
/// next session or for a restart, by the class the key table gives it, as
/// vtium answers. A key whose head is started again in place waits for a
/// restart, as it does until a reload can start a head again.
///
/// References:
/// - ADR-1406 D3: each key's class.
/// - ADR-1406 D7: the answer, `ok` and an item for each changed key that waits.
fn waits(installed: &str, conf: &str) -> Vec<Wait> {
    let mut out: Vec<Wait> = Vec::new();
    for change in vtium_settings::keys::reload::changes(installed.as_bytes(), conf.as_bytes()) {
        let key = change.key.name.to_owned();
        let wait = match change.key.reload {
            KeyClass::NextSession => Wait::NextSession(key),
            KeyClass::HeadRebuilt | KeyClass::Restart => Wait::Restart(key),
            KeyClass::InPlace | KeyClass::RaisedInPlace => continue,
        };
        if !out.contains(&wait) {
            out.push(wait);
        }
    }
    out
}

/// Why the book's machine installs no system font.
const NO_FONT: &str = "The book's machine installs no system font.";

impl Machine for Book {
    fn devices(&mut self) -> Option<Present> {
        Some(self.present.clone())
    }

    fn ready_font(&mut self, _source: &Path) -> Result<Ready, String> {
        Err(NO_FONT.to_owned())
    }

    fn installed(&mut self) -> Result<Installed, String> {
        if let Some(text) = self.on_disk.take() {
            self.installed.text = Some(text);
        }
        Ok(self.installed.clone())
    }

    fn save(&mut self, name: &str, plan: &Plan) -> Result<Saved, String> {
        let desk = self
            .desk
            .clone()
            .ok_or_else(|| "This machine saves nothing.".to_owned())?;
        let content = desk
            .0
            .borrow()
            .drafts
            .get(name)
            .cloned()
            .ok_or_else(|| format!("no draft {name}"))?;
        // the laptop runs a vtium on VT 1 that reloads, so the question
        // comes, before sudo and with nothing saved yet, only where a
        // changed key waits for a restart, as the real step decides
        let installed_text = self.installed.text.clone().unwrap_or_default();
        let keys = vts::restart_keys(&installed_text, &content.text);
        if !keys.is_empty() && plan.after == After::Caller {
            return Ok(Saved {
                installed: self.installed.clone(),
                said: String::new(),
                step: Step::Asks(Question {
                    restart: vec![1],
                    keys,
                    reload: vec![1],
                    ..Question::default()
                }),
            });
        }
        let after = vtium_config_tui::player::scratch::would_install(&self.installed, &content);
        if let Some(old) = &self.installed.text {
            let mut kept = desk.0.borrow_mut();
            let before = kept.versions.iter().filter(|v| v.draft == name).count();
            kept.versions.insert(
                0,
                Version {
                    draft: name.to_owned(),
                    number: u32::try_from(before).unwrap_or(u32::MAX).saturating_add(1),
                    when: self.save_at.saturating_add(self.saves.saturating_mul(600)),
                    text: old.clone(),
                },
            );
        }
        self.saves = self.saves.saturating_add(1);
        self.saved_batch = content.active.clone();
        self.installed = after.clone();
        // `apply` tries the new file on the vtium on VT 1 first, where the
        // person presses k; root then asks that vtium to reload once the
        // files are written, whatever the answer to the question, and it
        // answers with the changed keys that wait
        let answer = Answer::Ok(waits(&installed_text, &content.text));
        let tried = [
            "trial wait 1".to_owned(), // not on screen: a line of apply's output that the TUI reads back
            "trial shown 1".to_owned(), // not on screen: a line of apply's output that the TUI reads back
            vtium_config_core::apply::words::trial_shown(1),
            "trial kept 1".to_owned(), // not on screen: a line of apply's output that the TUI reads back
            vtium_config_core::words::trial_said(1, &Answer::Kept),
        ]
        .join("\n");
        let outcome = Some(Outcome {
            refused: Vec::new(),
            applied: match plan.after {
                After::Restart => Applied::Done(vec![1]),
                After::Enable if !keys.is_empty() => Applied::Declined,
                After::Enable | After::Caller => Applied::Nothing,
            },
            unread: false,
            reloaded: [(1, Reload::Answered(answer))].into_iter().collect(),
            trial: Some(Trial::Kept(1)),
        });
        Ok(Saved {
            installed: after,
            said: format!(
                "vtium-config is saving {name} to /etc/vtium/vtium.conf. It runs:\n  sudo -n /usr/bin/vtium-config apply /home/user/.local/state/vtium/drafts/{name}\n{tried}\nwrote\t/etc/vtium/vtium.conf\n"
            ),
            step: Step::Done(outcome),
        })
    }

    /// Saves as [`Book::save`] does, and hands `watch` the lines of the
    /// trial on VT 1 that the save printed.
    fn save_watched(
        &mut self,
        name: &str,
        plan: &Plan,
        before: vtium_config_tui::save::privileged::Before<'_>,
        watch: vtium_config_tui::save::privileged::Watch<'_>,
    ) -> Result<Saved, String> {
        let saved = self.save_logged(name, plan, before)?;
        for line in saved.said.lines().filter(|l| Trial::parse(l).is_some()) {
            watch(Some(line));
        }
        Ok(saved)
    }

    fn check(&mut self, document: &Document) -> Result<(Checked, PathBuf), String> {
        match &self.checks {
            Checks::Fonts { found, extra } => {
                let shown = PathBuf::from(format!("{DRAFTS}/{}.conf", document.name()));
                Ok((
                    check(document, &self.saved_batch, found, &self.reads, extra),
                    shown,
                ))
            }
            Checks::Fixed(fixed) => fixed
                .clone()
                .ok_or_else(|| "This machine has no check.".to_owned()),
        }
    }

    fn font_reads(&mut self) -> Option<FontReads> {
        Some(self.reads.clone())
    }
}
