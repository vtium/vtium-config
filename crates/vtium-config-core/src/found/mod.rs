//! The resources found on the machine, as the shared state holds them for
//! the Fonts, Looks and Effects tabs: the font files and the built-in
//! fonts ([`fonts`]), what the font helper said of each font file in an
//! earlier run ([`cache`]), where each font sits in the Fonts tab's tree
//! ([`families`]), the vtlooks, color maps and shaders ([`effects`]),
//! the color schemes ([`palettes`]) and the pointer themes
//! ([`pointers`]). A resource is a file vtium draws from, and vtium uses
//! it only while the batch, the list of active resources, holds it.
//!
//! [`Found::find`] reads every folder once, when vtium-config starts, and
//! [`Found::again`] reads them again when the person asks to read the
//! devices again or installs a font as a system font. Nothing else reads a
//! folder: a tab filters and searches the lists held here, so a keypress
//! costs no scan, even on a small board with thousands of fonts.
//!
//! Every resource carries the same marks ([`Resource`]): whether it passes
//! the trust rule, whether it sits in the person's own folder, where vtium
//! cannot use it, whether a file of the same name in the administrator's
//! folder hides it, and where the installed batch's activation of it comes
//! from: the batch file, the list of a fresh install, or a list that a
//! package or root keeps in `batch.d`. [`Resource::activation`] adds the
//! open document's draft, which may activate or deactivate it. The state a
//! list shows for a resource, such as active or not active, is worked out
//! from these marks and the document by the code that shows it.
//!
//! References:
//! - ADR-1205 D3: the folders vtium-config finds the fonts and the effects in, and the font helper as the one reader of a font.
//! - ADR-1205 D4, as amended on 2026-11-27: the batch, the trust rule, the packages' lists and the `-` line of the batch file that turns a path off.
//! - ADR-1206 D2: what `shared` holds, which every tab reads.
//! - ADR-1206 D10, "Responsive on a small board": nothing scans the font folders on a keypress.

pub mod cache;
pub mod effects;
pub mod families;
pub mod fonts;
pub mod palettes;
pub mod pointers;
pub mod words;

use std::cell::Cell;
use std::path::{Path, PathBuf};

use vtium_settings::batch::{Batch, Folder as ListFolder, Origin as BatchOrigin};

use crate::batch::{Change, Changes};

pub use effects::Effects;
pub use fonts::Fonts;
pub use palettes::Palettes;

/// What kind of resource a file is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Font,
    ColorMap,
    Shader,
    ColorScheme,
    PointerTheme,
}

impl Kind {
    /// The kind in the words a person uses, as the batch's commands name
    /// it.
    pub const fn words(self) -> &'static str {
        match self {
            Kind::Font => words::FONT,
            Kind::ColorMap => words::COLOR_MAP,
            Kind::Shader => words::SHADER,
            Kind::ColorScheme => words::COLOR_SCHEME,
            Kind::PointerTheme => words::POINTER_THEME,
        }
    }

    /// The kind's plural in the words a person uses, as a heading over
    /// several of them names it.
    pub const fn plural(self) -> &'static str {
        match self {
            Kind::Font => words::FONTS,
            Kind::ColorMap => words::COLOR_MAPS,
            Kind::Shader => words::SHADERS,
            Kind::ColorScheme => words::COLOR_SCHEMES,
            Kind::PointerTheme => words::POINTER_THEMES,
        }
    }

    /// Every kind, in the order a list of changes to the active resources
    /// groups them: fonts, color schemes, pointer themes, color maps and
    /// shaders.
    pub const ALL: [Kind; 5] = [
        Kind::Font,
        Kind::ColorScheme,
        Kind::PointerTheme,
        Kind::ColorMap,
        Kind::Shader,
    ];
}

/// Where the installed batch's activation of a resource comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    /// No list activates it.
    Nothing,
    /// The batch file, `/etc/vtium/batch.conf`, lists it.
    BatchFile,
    /// The list of a fresh install lists it, which vtium uses while it
    /// reads no batch file.
    FreshInstall,
    /// A list in a `batch.d` folder names it: a package's list, such as
    /// vtium-fonts's, or one of root's own.
    List { name: String, folder: ListFolder },
    /// The batch file turns it off with a `-` line, so it is not active,
    /// although the list `list` names it, where one does.
    TurnedOff { list: Option<String> },
}

impl Origin {
    /// Where `batch`, the installed batch, activates `path` from.
    pub fn of(batch: &Batch, path: &Path) -> Origin {
        if batch.turns_off(path) {
            return Origin::TurnedOff {
                list: batch.listed_by(path).map(|l| l.name.clone()),
            };
        }
        match batch.origin(path) {
            None => Origin::Nothing,
            Some(BatchOrigin::BatchFile) => Origin::BatchFile,
            Some(BatchOrigin::FreshInstall) => Origin::FreshInstall,
            Some(BatchOrigin::List(list)) => Origin::List {
                name: list.name.clone(),
                folder: list.folder,
            },
        }
    }
}

/// Where a resource's activation comes from, once the open document's
/// draft is counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activation<'a> {
    /// The built-in font, which is always active and has no file.
    BuiltIn,
    /// The installed batch, as the draft leaves it.
    Installed(&'a Origin),
    /// The draft makes this change to it, which Save makes real.
    Draft(Change),
}

/// One resource found, with the marks every resource carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resource {
    /// The file, or a pointer theme's folder, by the path it was found at.
    pub path: PathBuf,
    pub kind: Kind,
    /// Whether it passes the trust rule, or the check it fails, file
    /// first, in the words of `vtium check-config`.
    pub trust: Result<(), String>,
    /// It is in the person's own folder, so vtium cannot use it until it
    /// is installed for the system.
    pub own: bool,
    /// A packaged file that the administrator's file of the same name
    /// hides, so vtium reads the administrator's file in its place.
    pub hidden: bool,
    /// Where the installed batch's activation of it comes from.
    pub origin: Origin,
}

impl Resource {
    /// The file's name, as a list shows it.
    pub fn name(&self) -> String {
        self.path.file_name().map_or_else(
            || self.path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        )
    }

    /// Where its activation comes from with the open document's draft
    /// changes `changes`: the draft's change where it makes one, else the
    /// installed batch. The lookup costs no scan of the changes.
    pub fn activation<'a>(&'a self, changes: &Changes) -> Activation<'a> {
        match changes.get(&self.path) {
            Some(change) => Activation::Draft(change),
            None => Activation::Installed(&self.origin),
        }
    }
}

/// Where the resources are found, and whose files the trust rule accepts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Places {
    /// The font folders, in the order the scan reads them.
    pub fonts: crate::discover::Folders,
    /// The vtlooks', color maps' and shaders' folders.
    pub effects: effects::Folders,
    /// The color schemes' folders, in the order vtium looks a name up in,
    /// the administrator's first.
    pub palettes: Vec<PathBuf>,
    /// vtium's own pointer pictures, and the icon folders the desktop's
    /// cursor themes are installed in.
    pub pointers: pointers::Folders,
    /// Where vtium reads the batch from: the batch file, the list
    /// folders, and what builds the list of a fresh install.
    pub batch: vtium_settings::batch::Places,
    /// The user whose files the trust rule accepts besides root's: root
    /// for an install to the system's folders.
    pub euid: u32,
}

impl Places {
    /// This machine's places, with the font folders that `font-paths`
    /// names in vtium.conf's text `conf`, the person's own folders from
    /// the environment, the color schemes' folders of an install to
    /// `targets` ([`crate::schemes::folders`]), and the trust rule of the
    /// user `euid`. So under `--configdir`, the schemes found are those the
    /// install writes and the document counts as installed.
    ///
    /// A test build reads the machine's folders where the test lays them
    /// out ([`crate::places::test_machine_path`]), so a test that runs
    /// the binary never finds this machine's fonts, effects, pointers or
    /// batch.
    pub fn system(conf: Option<&str>, euid: u32, targets: &crate::apply::Targets) -> Places {
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .filter(|c| !c.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .filter(|c| c.is_absolute());
        let places = Places {
            fonts: crate::discover::Folders::of_user(conf),
            effects: effects::Folders::system(config),
            palettes: crate::schemes::folders(targets),
            pointers: pointers::Folders::system(),
            batch: vtium_settings::batch::Places::system(),
            euid,
        };
        #[cfg(any(test, feature = "test-hooks"))]
        let places = places.read_at(targets, &crate::places::test_machine_path);
        places
    }

    /// These places with each of the machine's folders read at `at` of
    /// it, as a test build reads them
    /// ([`crate::places::test_machine_path`]). The folders that
    /// `font-paths` names, the person's own folders and the color schemes'
    /// folder an install to `targets` writes stay as they are.
    #[cfg(any(test, feature = "test-hooks"))]
    fn read_at(self, targets: &crate::apply::Targets, at: &dyn Fn(&Path) -> PathBuf) -> Places {
        use crate::discover::Place;
        let fonts = crate::discover::Folders {
            folders: self
                .fonts
                .folders
                .into_iter()
                .map(|f| match f.place {
                    Place::System | Place::Vtium | Place::Console => crate::discover::Folder {
                        path: at(&f.path),
                        place: f.place,
                    },
                    Place::FontPaths | Place::User => f,
                })
                .collect(),
            packages: at(&self.fonts.packages),
            local: at(&self.fonts.local),
        };
        let effects = effects::Folders {
            presets: at(&self.effects.presets),
            looks: at(&self.effects.looks),
            shaders: self.effects.shaders.iter().map(|s| at(s)).collect(),
            ..self.effects
        };
        let install = crate::schemes::folder(targets);
        let palettes = self
            .palettes
            .into_iter()
            .map(|p| if p == install { p } else { at(&p) })
            .collect();
        let pointers = pointers::Folders {
            svg: at(&self.pointers.svg),
            icons: self.pointers.icons.iter().map(|i| at(i)).collect(),
        };
        let b = &self.batch;
        let batch = vtium_settings::batch::Places {
            file: at(&b.file),
            vconsole_conf: at(&b.vconsole_conf),
            cmdline: at(&b.cmdline),
            fonts: at(&b.fonts),
            palettes: at(&b.palettes),
            pointers: at(&b.pointers),
            console_font_folders: b.console_font_folders.iter().map(|f| at(f)).collect(),
        };
        Places {
            fonts,
            effects,
            palettes,
            pointers,
            batch,
            euid: self.euid,
        }
    }
}

/// How many times this thread has read each kind of resource's folders,
/// which the tests check stays at one while the person types.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scans {
    pub fonts: usize,
    pub effects: usize,
    pub palettes: usize,
    pub pointers: usize,
}

thread_local! {
    static SCANS: Cell<Scans> = const {
        Cell::new(Scans { fonts: 0, effects: 0, palettes: 0, pointers: 0 })
    };
}

/// How many times this thread has read each kind's folders so far.
#[cfg(any(test, feature = "test-hooks"))]
pub fn scans() -> Scans {
    SCANS.with(Cell::get)
}

/// Counts one read of the folders that `kind` picks from [`Scans`].
fn counted(kind: fn(&mut Scans) -> &mut usize) {
    SCANS.with(|s| {
        let mut now = s.get();
        let n = kind(&mut now);
        *n = n.saturating_add(1);
        s.set(now);
    });
}

/// The installed batch at `places`, as vtium reads it: the batch file, or
/// the list of a fresh install, with the lists of the two list folders.
fn installed_batch(places: &Places) -> Batch {
    let trust = vtium_settings::Trust::running_as(places.euid);
    Batch::system(&places.batch, &trust).batch
}

/// Every resource found on the machine.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub fonts: Fonts,
    pub effects: Effects,
    pub palettes: Palettes,
    pub pointers: Vec<Resource>,
    /// Where the resources were found, which [`Found::again`] reads again.
    pub places: Option<Places>,
}

impl Found {
    /// Reads every resource at `places`, once, with its marks. The font
    /// helper describes the fonts later, as its answers come
    /// ([`Fonts::describe`]).
    pub fn find(places: Places) -> Found {
        let batch = installed_batch(&places);
        let origin = |path: &Path| Origin::of(&batch, path);
        Found {
            fonts: fonts::scan(&places, &origin),
            effects: effects::scan(&places, &origin),
            palettes: palettes::scan(&places, &origin),
            pointers: pointers::scan(&places, &origin),
            places: Some(places),
        }
    }

    /// Reads every resource again at the same places, as Read devices
    /// again and Install as a system font do, keeping what the font helper
    /// said of each font file that is still there. A list found from a
    /// fixture, with no places, stays as it is.
    pub fn again(&mut self) {
        let Some(places) = self.places.take() else {
            return;
        };
        let mut next = Found::find(places);
        next.fonts.keep_descriptions(&mut self.fonts);
        *self = next;
    }

    /// The resource at `path`, of any kind.
    pub fn resource(&self, path: &Path) -> Option<&Resource> {
        self.fonts
            .files()
            .iter()
            .map(|f| &f.resource)
            .chain(&self.effects.maps)
            .chain(self.effects.shaders.iter().map(|s| &s.resource))
            .chain(self.palettes.files.iter().map(|f| &f.resource))
            .chain(&self.pointers)
            .find(|r| r.path == path)
    }
}

/// The font files at `places`, as [`Found::find`] finds them, each with its
/// trust mark and its activation's origin, for a command that needs no
/// other kind of resource.
pub fn font_files(places: &Places) -> Fonts {
    let batch = installed_batch(places);
    fonts::scan(places, &|path: &Path| Origin::of(&batch, path))
}

/// The files in `dir` whose names end in `suffix`, sorted by path. A
/// folder is not listed, whatever its name.
fn files(dir: &Path, suffix: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| !t.is_dir()))
        .map(|e| e.path())
        .filter(|p| p.to_string_lossy().ends_with(suffix))
        .collect();
    out.sort();
    out
}

/// The file's name without `suffix`, as vtium joins a name and the suffix
/// to find the file.
fn stem(path: &Path, suffix: &str) -> String {
    path.file_name()
        .map(|n| {
            let n = n.to_string_lossy();
            n.strip_suffix(suffix).unwrap_or(&n).to_owned()
        })
        .unwrap_or_default()
}

#[cfg(test)]
#[expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::*;
    use crate::discover::Place;

    /// A test build reads every one of the machine's folders where the
    /// test lays the machine out, and leaves the folders that are the
    /// test's already as they are: those `font-paths` names, the person's
    /// own, and the folder an install of the test's writes schemes into.
    #[test]
    fn a_test_build_reads_each_machine_folder_where_the_test_lays_it_out() {
        let targets = crate::apply::Targets {
            configdir: PathBuf::from("/t/conf"),
            frits: Ok(PathBuf::from("/t/conf/fonts")),
            vtium: "vtium".into(),
        };
        let system = Places {
            fonts: crate::discover::Folders::system(
                Some("font-paths=/t/paths\n"),
                Some(Path::new("/t/home")),
                None,
            ),
            effects: effects::Folders::system(Some(PathBuf::from("/t/home/.config"))),
            palettes: crate::schemes::folders(&targets),
            pointers: pointers::Folders::system(),
            batch: vtium_settings::batch::Places::system(),
            euid: 1000,
        };
        let root = Path::new("/m");
        let read = system.clone().read_at(&targets, &|p| {
            root.join(p.strip_prefix("/").expect("absolute"))
        });
        let mut kept = Vec::new();
        for (was, now) in system.fonts.folders.iter().zip(&read.fonts.folders) {
            assert_eq!(was.place, now.place);
            match was.place {
                Place::System | Place::Vtium | Place::Console => {
                    assert!(now.path.starts_with(root), "{}", now.path.display());
                }
                Place::FontPaths | Place::User => kept.push(now.path.clone()),
            }
        }
        assert_eq!(
            kept,
            [
                PathBuf::from("/t/paths"),
                PathBuf::from("/t/home/.local/share/fonts"),
                PathBuf::from("/t/home/.fonts"),
            ]
        );
        assert_eq!(read.fonts.packages, Path::new("/m/usr/share/fonts"));
        assert_eq!(read.fonts.local, Path::new("/m/usr/local/share/fonts"));
        let e = &read.effects;
        for path in [&e.presets, &e.looks].into_iter().chain(&e.shaders) {
            assert!(path.starts_with(root), "{}", path.display());
        }
        assert_eq!(e.own_looks, system.effects.own_looks);
        assert_eq!(e.own_shaders, system.effects.own_shaders);
        assert_eq!(read.palettes[0], Path::new("/t/conf/palettes"));
        assert!(read.palettes[1].starts_with(root));
        let p = &read.pointers;
        for path in std::iter::once(&p.svg).chain(&p.icons) {
            assert!(path.starts_with(root), "{}", path.display());
        }
        let b = &read.batch;
        for path in [&b.file, &b.vconsole_conf, &b.cmdline, &b.fonts, &b.palettes]
            .into_iter()
            .chain([&b.pointers])
            .chain(&b.console_font_folders)
        {
            assert!(path.starts_with(root), "{}", path.display());
        }
        assert_eq!(read.euid, 1000);
    }
}
