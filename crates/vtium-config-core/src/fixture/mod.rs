//! The machines that the TUI's crates test their screens on, each as a
//! [`crate::ui::Shared`] over a desk kept in memory, so a test opens a
//! screen with no file, no terminal and no clock. [`padnoir`] is the
//! screen map's machine: two displays, a keyboard and a power button, and
//! a configuration with one change not saved. [`large`] is a machine with
//! ten graphics cards' worth of displays and inputs, many configurations
//! and a long installed history, on which every list must scroll and stay
//! readable. [`fresh`] is a machine where vtium and vtium-fonts were just
//! installed, with no vtium.conf and no batch.conf, whose font sets and
//! layers are the catalog in the source tree, read from there. Building
//! any of them twice gives the same state.
//!
//! References:
//! - ADR-1206 D10, "Tests at both ends": each card that rebuilds a tab tests its screens with the screen map's fixture and with a large fixture of many displays, inputs and fonts.

pub mod found;
pub mod fresh;
pub mod large;
pub mod padnoir;

use std::path::PathBuf;

use crate::batch::{Folders, Start, View};
use crate::document::{Base, Content, Document, Documents, InMemory, Installed};
use crate::ui::Shared;
use crate::ui::shared::FontReads;

/// The folder of drafts that a fixture's check names each draft in.
pub const DRAFTS: &str = "/home/user/.config/vtium/drafts";

/// The user vtium-config runs as on every fixture's machine, a user
/// other than root, which Save's review and the walk's trust rule read.
pub const USER: u32 = 1000;

/// The hostname of every fixture's machine, which File › New… offers as
/// a new configuration's name.
pub const HOSTNAME: &str = "north"; // not on screen: the fixture's stand-in for a machine

/// The path a fixture's check names the draft `name` by.
pub fn shown(name: &str) -> PathBuf {
    PathBuf::from(format!("{DRAFTS}/{name}.conf"))
}

/// What the walk of the fonts in use reads on a fixture's machine, whose
/// scan is `found`: a batch file that activates each font the scan marks
/// as the batch file's, and no list of a package or of root's on disk, no
/// layers and no kbd folder, so the walk reads no file of the machine it
/// runs on. A font a package's list activates is not active in the walk.
fn reads(found: &crate::found::Found) -> FontReads {
    use crate::found::Origin;
    // the batch the fonts' origins record: each path the batch file, a
    // fresh install's list or a package's list activates, and a `-` line
    // for each the batch file turns off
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
        euid: USER,
    }
}

/// The shared state of a machine whose installed vtium.conf is
/// `installed`, `None` where none is installed, with the installed font
/// sets `frits`, where the configuration `name` is open and holds
/// `content`, on the desk `desk`, with the devices `present`.
fn machine(
    name: &str,
    content: Content,
    installed: Option<&str>,
    frits: std::collections::BTreeMap<String, Vec<u8>>,
    desk: InMemory,
    present: crate::flowmodel::Present,
) -> Shared {
    let desk = desk.with_draft(name, content.clone());
    let document = Document::new(
        name,
        content,
        Installed {
            text: installed.map(str::to_owned),
            frits,
            schemes: Default::default(),
        },
    );
    let mut shared = Shared::new(Documents::new(document, Box::new(desk)), present);
    shared.installs.euid = USER;
    shared.installs.away = false;
    HOSTNAME.clone_into(&mut shared.hostname);
    shared
}

/// Counts as installed each color scheme file that `shared`'s scan found
/// in the administrator's palette folder, as a real machine's installed
/// schemes are the files of that folder. Each one's text is written from
/// its colors, and a file that does not read keeps a line vtium cannot
/// read, so the document can remove, rename and copy what the Looks tab
/// lists as the person's own.
fn install_schemes(shared: &mut Shared) {
    let admin = std::path::Path::new(found::ETC_PALETTES);
    let schemes = shared
        .found
        .palettes
        .files
        .iter()
        .filter(|f| f.resource.path.parent() == Some(admin))
        .map(|f| {
            let text = match &f.colors {
                Ok(p) => crate::schemes::text(&format!("{}: a scheme of the fixture", f.name), p), // not on screen: the fixture's stand-in for a machine
                Err(_) => "this line is not a setting\n".to_owned(), // not on screen: the fixture's stand-in for a machine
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

/// The content of a draft that holds `text` and was made from the
/// installed vtium.conf `installed`.
fn made_from(text: &str, installed: &str) -> Content {
    Content {
        text: text.to_owned(),
        base: Base::of(Some(installed)),
        ..Content::default()
    }
}
