//! Add trusted system fonts to a machine and its batch file.

use std::path::{Path, PathBuf};

use vtium_config_core::batch::{Folders, Start, View};
use vtium_config_core::discover::{Described, Place};
use vtium_config_core::found::fonts::{FontFile, Fonts};
use vtium_config_core::found::{Kind, Origin, Resource};
use vtium_config_core::ui::Shared;
use vtium_config_core::ui::shared::FontReads;
use vtium_font_helper::describe::{Description, Face, Format};

/// A trusted font file the scan found at `path` in the system's folders.
pub fn file(path: &Path) -> FontFile {
    FontFile {
        resource: Resource {
            path: PathBuf::from(path),
            kind: Kind::Font,
            trust: Ok(()),
            own: false,
            hidden: false,
            origin: Origin::BatchFile,
        },
        place: Place::System,
        duplicate: None,
        described: None,
        asked: false,
    }
}

/// The font helper's description of a Latin outline font.
pub fn described(family: &str, style: &str, monospaced: bool) -> Described {
    Described::Font(Description {
        format: Format::OpenType,
        faces: vec![Face {
            family: family.to_owned(),
            style: style.to_owned(),
            version: Some("1.0".to_owned()),
            outline: true,
            monospaced,
            scripts: vec!["Latin"],
            groups: Vec::new(),
            strikes: Vec::new(),
            codepoints: 300,
            coverage: vec![(0x20, 0x7e)],
            coverage_cut: false,
        }],
    })
}

/// Keep the fixture's fonts and their descriptions alongside the new ones.
pub fn add(mut shared: Shared, root: &Path, extra: Vec<(PathBuf, Described)>) -> Shared {
    let mut files = shared.found.fonts.files().to_vec();
    let mut answers: Vec<_> = files
        .iter()
        .filter_map(|f| Some((f.path().to_owned(), f.described.clone()?)))
        .collect();
    let paths: Vec<_> = extra.iter().map(|(path, _)| path.clone()).collect();
    files.extend(paths.iter().map(|p| file(p)));
    answers.extend(extra);
    shared.found.fonts = Fonts::new(files);
    shared.found.fonts.describe(answers);
    activate(&mut shared, root, &paths);
    shared
}

/// Keep the fixture's active fonts in scan order and include `paths`.
pub fn activate(shared: &mut Shared, root: &Path, paths: &[PathBuf]) {
    let base = shared.fonts.reads().cloned().expect("the fixture's reads");
    let mut batch = String::new();
    for f in shared.found.fonts.files() {
        let path = f.path();
        if base.view.batch().holds(path) || paths.iter().any(|p| p == path) {
            batch.push_str(&format!("{}\n", path.display()));
        }
    }
    let start = Start {
        fresh: vtium_settings::batch::Batch::default(),
        folders: Folders {
            package: root.join("package-lists"),
            admin: root.join("batch.d"),
        },
        trust: vtium_settings::Trust::running_as(0),
    };
    shared.read_fonts(FontReads {
        view: View::new(Some(batch.as_bytes()), &start),
        ..base
    });
}
