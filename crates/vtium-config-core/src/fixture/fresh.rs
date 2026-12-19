//! A fresh machine: vtium and vtium-fonts just installed, and nothing set
//! up yet. No vtium.conf is installed, so the open configuration is the
//! comment a draft made from nothing holds, and no batch.conf, so vtium
//! uses the list of a fresh install. The font sets are the catalog in the
//! tree, every set and layer of vtium and of vtium-fonts. The fonts are
//! what the two packages and vtium-fonts' dependencies install: vtium's
//! own in `/usr/share/vtium/fonts`, which the list of a fresh install
//! activates; the four that vtium-fonts carries in `/usr/share/fonts/vtium`;
//! and JetBrains Mono and Noto Color Emoji from Arch's packages, which
//! nothing activates. Symbols Nerd Font Mono, an optional dependency of
//! vtium-fonts, is not installed.
//!
//! The walk of the fonts in use reads the catalog's layers from the tree,
//! and no other file. [`checked`] is a stand-in for `vtium check-config`
//! that says of the fonts what the console's check says, judged against
//! the batch the system holds and not the document's own changes, as the
//! console's check judges.
//!
//! References:
//! - ADR-1205 D4: the list of a fresh install, which vtium uses while no batch.conf is installed.
//! - ADR-1204 D8 and D9: the fonts each package installs, and the catalog vtium-fonts installs beside the console's sets.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use vtium_settings::batch::{Batch, PACKAGE_FONTS, PACKAGE_POINTERS};

use crate::batch::{Folders, Start, View};
use crate::describe::{Description, Face, Format, Strike};
use crate::discover::{Described, Place};
use crate::document::{Base, Content, InMemory};
use crate::fontuse::State;
use crate::found::fonts::FontFile;
use crate::found::{Fonts, Found, Kind, Origin, Resource};
use crate::ui::Shared;
use crate::ui::shared::FontReads;

/// The open configuration's name, the machine's hostname, as vtium-config
/// names the draft it makes when there is none.
pub const NAME: &str = "fresh";

/// The font sets each console package installs, which a person on a
/// fresh machine picks first, which the tests of a fresh install walk.
#[cfg(any(test, feature = "test-hooks"))]
pub const CONSOLE_SETS: [&str; 5] = [
    "terminus",
    "cullet-mono",
    "jetbrains-mono",
    "unifont-icons",
    "unscii-icons",
];

/// The catalog's folder in the tree.
fn catalog() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../vtium-config/frits")
}

/// The layers' folder of the catalog, as `/etc/vtium/fonts/layers` holds
/// it on the machine.
pub fn layers() -> PathBuf {
    catalog().join(vtium_font::set::layer::DIR)
}

/// The installed font sets, by name, as their bytes: every set of the
/// catalog, as vtium and vtium-fonts install them together.
pub fn frits() -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let Ok(folders) = std::fs::read_dir(catalog()) else {
        return out;
    };
    for folder in folders.flatten() {
        let Ok(files) = std::fs::read_dir(folder.path()) else {
            continue;
        };
        for file in files.flatten() {
            let path = file.path();
            if path.extension().is_some_and(|e| e == "vtfrit")
                && let (Some(name), Ok(bytes)) = (
                    path.file_stem().and_then(|s| s.to_str()),
                    std::fs::read(&path),
                )
            {
                out.insert(name.to_owned(), bytes);
            }
        }
    }
    out
}

/// The fonts vtium-fonts carries, each with its family.
const CARRIED: [(&str, &str); 4] = [
    ("Px437_IBM_VGA_9x16.ttf", "Px437 IBM VGA 9x16"), // not on screen: the fixture's stand-in for a machine
    ("Glass_TTY_VT220.ttf", "Glass TTY VT220"), // not on screen: the fixture's stand-in for a machine
    ("Tiny5Mono.bdf", "Tiny5 Mono"),
    ("unscii-8.bdf", "Unscii"),
];

/// The fonts of vtium-fonts' dependencies that the console's sets name,
/// each with its family.
const DEPENDENCIES: [(&str, &str); 3] = [
    (
        "/usr/share/fonts/TTF/JetBrainsMono-Regular.ttf",
        "JetBrains Mono", // not on screen: the fixture's stand-in for a machine
    ),
    (
        "/usr/share/fonts/TTF/JetBrainsMono-Bold.ttf",
        "JetBrains Mono", // not on screen: the fixture's stand-in for a machine
    ),
    (
        "/usr/share/fonts/noto/NotoColorEmoji.ttf",
        "Noto Color Emoji", // not on screen: the fixture's stand-in for a machine
    ),
];

/// A face of `family` as the font helper describes it, a bitmap strike
/// where `strike` gives one.
fn face(family: &str, style: &str, strike: Option<(u32, u32)>) -> Face {
    Face {
        family: family.to_owned(),
        style: style.to_owned(),
        version: None,
        outline: strike.is_none(),
        monospaced: true,
        scripts: vec!["Latin"],
        groups: Vec::new(),
        strikes: strike
            .map(|(width, height)| Strike { width, height })
            .into_iter()
            .collect(),
        codepoints: 500,
        coverage: vec![(0x20, 0x7e)],
        coverage_cut: false,
    }
}

/// A font file at `path` of `family`, trusted, found at `place`, whose
/// activation comes from `origin`, described as the font helper would.
fn font(path: &str, family: &str, place: Place, origin: Origin) -> (FontFile, Described) {
    let format = match Path::new(path).extension().and_then(|e| e.to_str()) {
        Some("hex") => Format::Hex,
        Some("bdf" | "gz") => Format::Bdf,
        _ => Format::OpenType,
    };
    let strike = matches!(format, Format::Bdf | Format::Hex).then_some((8, 16));
    let file = FontFile {
        resource: Resource {
            path: PathBuf::from(path),
            kind: Kind::Font,
            trust: Ok(()),
            own: false,
            hidden: false,
            origin,
        },
        place,
        duplicate: None,
        described: None,
        asked: false,
    };
    let style = if path.ends_with("-Bold.ttf") {
        "Bold"
    } else {
        "Regular"
    };
    let described = Described::Font(Description {
        format,
        faces: vec![face(family, style, strike)],
    });
    (file, described)
}

/// The fonts found on the fresh machine, each described.
pub fn found() -> Found {
    let mut files = Vec::new();
    for name in vtium_settings::batch::FRESH_FONTS {
        let family = match name {
            n if n.starts_with("ter-") => "Terminus",
            n if n.starts_with("unifont") => "Unifont",
            _ => "Cullet Mono", // not on screen: the fixture's stand-in for a machine
        };
        let path = format!("{PACKAGE_FONTS}/{name}");
        files.push(font(&path, family, Place::Vtium, Origin::FreshInstall));
    }
    for (name, family) in CARRIED {
        let path = format!("/usr/share/fonts/vtium/{name}");
        files.push(font(&path, family, Place::System, Origin::Nothing));
    }
    for (path, family) in DEPENDENCIES {
        files.push(font(path, family, Place::System, Origin::Nothing));
    }
    let answers = files
        .iter()
        .map(|(f, d)| (f.path().to_path_buf(), d.clone()))
        .collect();
    let mut fonts = Fonts::new(files.into_iter().map(|(f, _)| f).collect());
    fonts.describe(answers);
    Found {
        fonts,
        ..Found::default()
    }
}

/// What the batch starts from on the fresh machine: the list of a fresh
/// install, as vtium builds it from the package's folders, with no
/// console font named in vconsole.conf and no color scheme read from this
/// machine, and no list in either `batch.d` folder.
pub fn start() -> Start {
    let fresh = Batch::fresh_install(
        Path::new(PACKAGE_FONTS),
        Path::new("/nonexistent/vtium-fixture/palettes"),
        Path::new("/nonexistent/vtium-fixture/shaders"),
        None,
        &[],
        Path::new(PACKAGE_POINTERS),
    );
    Start {
        fresh,
        folders: Folders {
            package: PathBuf::from("/nonexistent/vtium-fixture/package-lists"),
            admin: PathBuf::from("/nonexistent/vtium-fixture/batch.d"),
        },
        trust: vtium_settings::Trust::running_as(0),
    }
}

/// What the walk of the fonts in use reads on the fresh machine: the
/// batch of a machine with no batch.conf, and the catalog's layers.
pub fn reads() -> FontReads {
    FontReads {
        view: View::new(None, &start()),
        layers: Some(layers()),
        frits: Some(catalog()),
        kbd_dirs: Vec::new(),
        system_fonts: None,
        euid: super::USER,
    }
}

/// The fresh machine, with the draft vtium-config makes there open.
pub fn shared() -> Shared {
    let content = Content {
        text: crate::drafts::HEADER.to_owned(),
        base: Base::of(None),
        ..Content::default()
    };
    let desk = InMemory::new();
    let mut shared = super::machine(
        NAME,
        content,
        None,
        frits(),
        desk,
        super::padnoir::present(),
    );
    shared.found = found();
    shared.read_fonts(reads());
    shared
}

/// The fresh machine as the TUI's first frames see it, before the loop
/// first reads the machine: the places known from the command line, with
/// the catalog as the font sets' directory, and nothing read through the
/// walk of the fonts in use yet.
#[cfg(any(test, feature = "test-hooks"))]
pub fn before_reads() -> Shared {
    let mut shared = shared();
    shared.fonts = crate::fontuse::FontStates::default();
    let targets = crate::apply::Targets {
        configdir: PathBuf::from("/nonexistent/vtium-fixture/etc"),
        frits: Ok(catalog()),
        vtium: "vtium".into(), // not on screen: the fixture's stand-in for a machine
    };
    shared.found.places = Some(crate::found::Places::system(None, super::USER, &targets));
    shared
}

/// Records on `shared` what [`check`] finds in the open document, as the
/// loop records what the check found.
pub fn checked(shared: &mut Shared) {
    let found = check(shared);
    shared.checked(found, super::shown(NAME));
}

/// What `vtium check-config` says of the fonts of the open document in
/// `shared`. The console's check judges the fonts against the batch the
/// system holds, so the document's own changes to the active resources
/// count for nothing until Save installs them. A font named by its path
/// that is not active is a line of its font set's file, and one named by
/// its family a line of its own; a family no file is installed for is a
/// warning that names its version and page and how to install it. Each
/// line is the console's own sentence, as `check/resources.rs` in the
/// vtium crate writes it.
pub fn check(shared: &Shared) -> crate::drafts::Checked {
    use vtium_settings::fonts_report::{self, Named};
    let mut document = shared.document().clone();
    let mut content = document.content().clone();
    content.active = crate::batch::Changes::default();
    document =
        crate::document::Document::new(document.name(), content, document.installed().clone());
    let used = reads().walk(&document, &shared.found.fonts);
    let batch = vtium_settings::batch::BATCH_FILE;
    let mut problems = Vec::new();
    for font in &used.fonts {
        let Some(user) = font.users.first() else {
            continue;
        };
        let set = &user.font_set;
        let family = font.named.strip_prefix("font:");
        match (&font.state, &font.path, family) {
            (State::NotActive, Some(path), Some(family)) => problems.push(format!(
                "Font set {set} needs the font {family}, and the font file {} is not active. vtium treats the font as missing and draws its characters from the next font in the font set. A font is active while {batch} lists the path of the font file. To activate the font, press [Space] on it in vtium-config's Fonts tab, or run vtium-config activate with the path of the file. Then install the change.", // not on screen: the fixture's stand-in for a machine
                path.display()
            )),
            (State::NotActive, Some(path), None) => problems.push(format!(
                "/etc/vtium/fonts/{set}.vtfrit:1: The font {} is not active. vtium treats the font as missing and draws its characters from the next font in the font set. A font is active while {batch} lists the path of the font file. To activate the font, press [Space] on it in vtium-config's Fonts tab, or run vtium-config activate with the path of the file. Then install the change.", // not on screen: the fixture's stand-in for a machine
                path.display()
            )),
            (State::Missing, None, Some(family)) => {
                let text = match &user.layer {
                    Some(layer) => std::fs::read_to_string(
                        layers().join(format!("{layer}{}", vtium_font::set::layer::SUFFIX)),
                    )
                    .unwrap_or_default(),
                    None => shared
                        .document()
                        .installed()
                        .frits
                        .get(set)
                        .map(|b| String::from_utf8_lossy(b).into_owned())
                        .unwrap_or_default(),
                };
                let (version, url) = needs(&text, &font.named);
                let mut line = match version {
                    Some(v) => fonts_report::missing_version(set, family, v, Named::ByName),
                    None => fonts_report::missing(set, family, Named::ByName),
                };
                for more in url
                    .map(fonts_report::page)
                    .into_iter()
                    .chain([fonts_report::how_to_install()])
                {
                    line.push(' ');
                    line.push_str(&more);
                }
                problems.push(line);
            }
            _ => {}
        }
    }
    let verdict = if problems.is_empty() {
        crate::drafts::Verdict::Passed
    } else {
        crate::drafts::Verdict::MissingFonts
    };
    crate::drafts::Checked {
        verdict,
        problems,
        notes: Vec::new(),
    }
}

/// The `version=` and `url=` that the source `spelling` gives in the font
/// set or layer `text`: the lines after its `source=` line, up to the
/// next source.
fn needs<'a>(text: &'a str, spelling: &str) -> (Option<&'a str>, Option<&'a str>) {
    let mut lines = text
        .lines()
        .map(|l| l.split('#').next().unwrap_or_default().trim())
        .skip_while(|l| l.strip_prefix("source=") != Some(spelling));
    let _ = lines.next();
    let (mut version, mut url) = (None, None);
    for line in lines.take_while(|l| !l.starts_with("source=")) {
        if let Some(v) = line.strip_prefix("version=") {
            version = Some(v);
        } else if let Some(u) = line.strip_prefix("url=") {
            url = Some(u);
        }
    }
    (version, url)
}
