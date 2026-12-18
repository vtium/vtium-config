//! The color schemes of the person's own in the open document: each
//! change is one step that Undo takes back, the count not saved and Save's
//! review count each scheme the document adds, replaces or removes, the
//! draft on disk keeps them across a reopen, and the install's plan writes
//! and removes their files in the palette folder.
//!
//! References:
//! - ADR-1205 D10, "Where palette files live": the administrator's palette folder and the name rule.
//! - ADR-1403 D8, "A draft's font set changes": the folder beside the draft, which the scheme folder copies.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use vtium_config_core::document::{
    Base, Change, Content, Document, Documents, Done, Edit, InMemory, Installed, OnDisk, SchemeEdit,
};
use vtium_config_core::drafts::{FritEdit, Session};
use vtium_config_core::schemes;

const INSTALLED: &str = "version = 1\n[look My-Look]\nfont-size = 10\npalette = dusk\n";

/// The scheme `dusk` as the palette folder holds it.
const DUSK: &str = "background = #101010\nforeground = #e0e0e0\n";

/// A scheme of the person's own that vtium reads.
const MINE: &str = "palette = 0=#000000\npalette = 1=#aa0000\nbackground = #202020\n";

/// A document open on [`INSTALLED`], with no change, over a desk in
/// memory, and the installed scheme `dusk`.
fn open() -> Documents {
    let content = Content {
        text: INSTALLED.to_owned(),
        base: Base::of(Some(INSTALLED)),
        ..Content::default()
    };
    let desk = InMemory::new().with_draft("padnoir", content.clone());
    let installed = Installed {
        text: Some(INSTALLED.to_owned()),
        schemes: BTreeMap::from([("dusk".to_owned(), DUSK.as_bytes().to_vec())]),
        ..Installed::default()
    };
    Documents::new(Document::new("padnoir", content, installed), Box::new(desk))
}

fn scheme(name: &str, edit: SchemeEdit) -> Change {
    Change::new(
        format!("color scheme {name}"),
        Edit::Scheme {
            scheme: name.to_owned(),
            edit,
        },
    )
}

fn drafted(docs: &Documents) -> Content {
    docs.desk()
        .read("padnoir")
        .expect("the stand-in desk reads")
        .expect("the draft is there")
}

#[test]
fn a_new_scheme_is_one_change_that_undo_takes_back() {
    let mut docs = open();
    let made = docs.change(scheme("mine", SchemeEdit::Keep(MINE.to_owned())));
    assert_eq!(made, Ok(Done::Made));
    assert_eq!(docs.document().count(), 1, "the new scheme is one change");
    assert_eq!(
        docs.document().review().schemes,
        [("mine".to_owned(), FritEdit::Add)]
    );
    assert_eq!(&drafted(&docs), docs.document().content());
    assert_eq!(docs.undo(), Ok(Some("color scheme mine".to_owned())));
    assert_eq!(docs.document().count(), 0);
    assert!(docs.document().content().schemes.kept.is_empty());
    assert_eq!(&drafted(&docs), docs.document().content());
    assert_eq!(docs.redo(), Ok(Some("color scheme mine".to_owned())));
    assert_eq!(docs.document().count(), 1);
}

#[test]
fn a_new_scheme_and_its_activation_are_one_change() {
    let mut docs = open();
    let folder = Path::new("/etc/vtium/palettes");
    let made = docs.change(Change::new(
        "new color scheme mine",
        schemes::created("mine", MINE, folder),
    ));
    assert_eq!(made, Ok(Done::Made));
    assert_eq!(docs.history().made(), 1, "one step");
    let review = docs.document().review();
    assert_eq!(review.schemes, [("mine".to_owned(), FritEdit::Add)]);
    assert_eq!(
        review.active,
        [(
            PathBuf::from("/etc/vtium/palettes/mine.palette"),
            vtium_config_core::batch::Change::Activate
        )]
    );
    assert_eq!(docs.document().count(), 1, "one step");
    docs.undo().expect("undone");
    assert_eq!(docs.document().count(), 0, "undo takes both back");
}

#[test]
fn the_review_counts_each_scheme_added_replaced_or_removed() {
    let mut docs = open();
    for change in [
        scheme("mine", SchemeEdit::Keep(MINE.to_owned())),
        scheme(
            "dusk",
            SchemeEdit::Keep(format!("{DUSK}cursor-color = #ff8800\n")),
        ),
    ] {
        assert_eq!(docs.change(change), Ok(Done::Made));
    }
    let review = docs.document().review();
    assert_eq!(
        review.schemes,
        [
            ("dusk".to_owned(), FritEdit::Replace),
            ("mine".to_owned(), FritEdit::Add)
        ]
    );
    assert_eq!(review.count(), 2);
    // removing dusk takes the place of its replacement
    assert_eq!(
        docs.change(scheme("dusk", SchemeEdit::Remove)),
        Ok(Done::Made)
    );
    let review = docs.document().review();
    assert_eq!(
        review.schemes,
        [
            ("dusk".to_owned(), FritEdit::Remove),
            ("mine".to_owned(), FritEdit::Add)
        ]
    );
    // Forget takes the document's change to a scheme back
    assert_eq!(
        docs.change(scheme("dusk", SchemeEdit::Forget)),
        Ok(Done::Made)
    );
    assert_eq!(docs.document().review().count(), 1);
}

#[test]
fn a_scheme_with_the_installed_text_is_no_change() {
    let mut docs = open();
    assert_eq!(
        docs.change(scheme("dusk", SchemeEdit::Keep(DUSK.to_owned()))),
        Ok(Done::Made)
    );
    assert_eq!(docs.document().count(), 0);
    assert!(docs.document().review().schemes.is_empty());
}

#[test]
fn a_scheme_a_look_cannot_name_is_refused_with_its_reason() {
    let mut docs = open();
    let refused = |docs: &mut Documents, name: &str, edit: SchemeEdit| {
        docs.change(scheme(name, edit)).expect_err(name)
    };
    assert_eq!(
        refused(&mut docs, "nord", SchemeEdit::Keep(MINE.to_owned())),
        schemes::words::built_in("nord")
    );
    assert_eq!(
        refused(&mut docs, "custom", SchemeEdit::Keep(MINE.to_owned())),
        schemes::words::built_in("custom")
    );
    assert_eq!(
        refused(&mut docs, "../dusk", SchemeEdit::Keep(MINE.to_owned())),
        schemes::words::bad_name("../dusk")
    );
    assert_eq!(
        refused(&mut docs, "nowhere", SchemeEdit::Remove),
        schemes::words::nothing_to_remove("nowhere")
    );
    assert_eq!(docs.history().made(), 0, "a refused change is no step");
}

#[test]
fn revert_to_saved_drops_the_scheme_changes() {
    let mut docs = open();
    docs.change(scheme("mine", SchemeEdit::Keep(MINE.to_owned())))
        .expect("made");
    docs.change(scheme("dusk", SchemeEdit::Remove))
        .expect("made");
    let lost = vtium_config_core::versions::revert::lost(docs.document());
    assert_eq!(lost.schemes, 2);
    let said = vtium_config_core::versions::words::lost(&lost);
    assert!(said.contains(&schemes::words::count(2)), "{said}");
    assert_eq!(
        docs.change(vtium_config_core::versions::revert::revert(Some(INSTALLED))),
        Ok(Done::Made)
    );
    assert_eq!(docs.document().count(), 0);
    assert_eq!(drafted(&docs).schemes, schemes::SchemeChanges::default());
}

#[test]
fn a_save_counts_the_schemes_again_and_undo_past_it_is_a_change_not_saved() {
    let mut docs = open();
    docs.change(scheme("mine", SchemeEdit::Keep(MINE.to_owned())))
        .expect("made");
    docs.change(scheme("dusk", SchemeEdit::Remove))
        .expect("made");
    docs.saved(Installed {
        text: Some(INSTALLED.to_owned()),
        schemes: BTreeMap::from([("mine".to_owned(), MINE.as_bytes().to_vec())]),
        ..Installed::default()
    });
    assert_eq!(docs.document().count(), 0, "nothing is left to save");
    // undoing the removal past the save brings dusk back as a scheme to add
    docs.undo().expect("undone");
    assert_eq!(
        docs.document().review().schemes,
        [("dusk".to_owned(), FritEdit::Add)]
    );
    // and undoing the new scheme removes it again
    docs.undo().expect("undone");
    assert_eq!(
        docs.document().review().schemes,
        [
            ("dusk".to_owned(), FritEdit::Add),
            ("mine".to_owned(), FritEdit::Remove)
        ]
    );
}

/// A machine under the test's own folder: vtium.conf and the scheme dusk
/// installed, an empty store, and the configuration directory standing in
/// for `/etc/vtium`, so schemes go in its `palettes` folder.
fn machine(test: &str) -> (PathBuf, vtium_config_core::places::Paths) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("schemes")
        .join(test);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("a fresh folder");
    }
    std::fs::create_dir_all(dir.join("etc/palettes")).expect("the folders");
    std::fs::create_dir_all(dir.join("fonts")).expect("the folders");
    std::fs::write(dir.join("etc/vtium.conf"), INSTALLED).expect("vtium.conf");
    std::fs::write(dir.join("etc/palettes/dusk.palette"), DUSK).expect("a scheme");
    let paths = vtium_config_core::places::Paths {
        configdir: dir.join("etc"),
        frits: Ok(dir.join("fonts")),
        drafts: dir.join("bundles"),
        sudo: "sudo".into(),
        vtium: "vtium".into(),
        helper: vtium_config_core::specimen::Helper::at(dir.join("no-helper")),
        sys: dir.join("sys"),
    };
    (dir, paths)
}

fn store(dir: &Path) -> vtium_config_core::store::Store {
    vtium_config_core::store::Store {
        config: dir.join("config"),
        state: dir.join("state"),
    }
}

#[test]
fn the_draft_keeps_the_scheme_changes_across_a_reopen() {
    let (dir, paths) = machine("reopen");
    let session = Session {
        store: store(&dir),
        paths: &paths,
    };
    let document = OnDisk::open(&session).expect("the draft opens");
    let name = document.name().to_owned();
    assert_eq!(
        document.installed().schemes.get("dusk").map(Vec::as_slice),
        Some(DUSK.as_bytes()),
        "the document counts against the installed schemes"
    );
    let mut docs = Documents::new(
        document,
        Box::new(OnDisk::new(store(&dir), session.installed_path())),
    );
    docs.change(scheme("mine", SchemeEdit::Keep(MINE.to_owned())))
        .expect("made");
    docs.change(scheme("dusk", SchemeEdit::Remove))
        .expect("made");
    let folder = dir.join(format!("config/drafts/{name}.palettes"));
    let mut held: Vec<String> = std::fs::read_dir(&folder)
        .expect("the draft's scheme folder")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    held.sort();
    assert_eq!(held, ["dusk.removed", "mine.palette"]);
    drop(docs);
    // vtium-config runs again: the reopened document holds the same changes
    let again = OnDisk::open(&session).expect("the draft opens again");
    assert_eq!(again.name(), name);
    assert_eq!(
        again.content().schemes.kept.get("mine").map(String::as_str),
        Some(MINE)
    );
    assert!(again.content().schemes.removed.contains("dusk"));
    assert_eq!(again.review().count(), 2);
    // the document alone, without the steps kept beside the draft, counts
    // each line of Save's review once: one line counts the scheme Save
    // installs, and one the scheme it removes
    assert_eq!(again.count(), 2, "the files Save installs and removes");
}

#[test]
fn the_plan_writes_and_removes_the_scheme_files_in_the_palette_folder() {
    let (dir, paths) = machine("plan");
    let session = Session {
        store: store(&dir),
        paths: &paths,
    };
    let name = session.current().expect("a current draft").0;
    let store = store(&dir);
    store.keep_scheme(&name, "mine", MINE).expect("kept");
    store.keep_scheme_removal(&name, "dusk").expect("kept");
    // a scheme with the installed text is no change
    std::fs::write(dir.join("etc/palettes/same.palette"), MINE).expect("a scheme");
    store.keep_scheme(&name, "same", MINE).expect("kept");
    let changes = session.scheme_changes(&name).expect("the changes");
    let palettes = dir.join("etc/palettes");
    assert_eq!(
        changes
            .iter()
            .map(|c| (c.name.as_str(), c.edit(), c.path.clone()))
            .collect::<Vec<_>>(),
        [
            ("dusk", FritEdit::Remove, palettes.join("dusk.palette")),
            ("mine", FritEdit::Add, palettes.join("mine.palette")),
        ]
    );
    // the draft still names dusk in My-Look, so its removal is refused
    let text = std::fs::read_to_string(dir.join("etc/vtium.conf")).expect("vtium.conf");
    let problems = session.scheme_problems(&name, &text).expect("the problems");
    assert_eq!(
        problems,
        [schemes::words::named(
            "dusk",
            "`palette` in `[look My-Look]`, vtium.conf line 4,"
        )]
    );
    let free = text.replace("palette = dusk\n", "");
    assert_eq!(session.scheme_problems(&name, &free), Ok(Vec::new()));
}

#[test]
fn a_scheme_the_strict_reader_refuses_names_the_scheme_and_the_line() {
    assert_eq!(schemes::refusal("mine", MINE.as_bytes()), None);
    let broken = "background = #202020\npalette = 300=#ffffff\n";
    let refused = schemes::refusal("mine", broken.as_bytes()).expect("refused");
    assert!(
        refused.starts_with(&schemes::words::unreadable_line("mine", 2, "")),
        "{refused}"
    );
}

/// Under `--configdir`, the color schemes the scan finds are read from the
/// configuration directory's own `palettes` folder, the one the document
/// counts as installed and an install writes: so the scheme the document
/// counts as the person's own is the file the Looks tab lists, and a new
/// scheme's activation names the file Save writes.
#[test]
fn under_a_configdir_the_schemes_found_are_the_installed_ones() {
    use vtium_config_core::found::{Found, Places};
    let (dir, paths) = machine("configdir");
    let session = Session {
        store: store(&dir),
        paths: &paths,
    };
    let document = OnDisk::open(&session).expect("the draft opens");
    assert!(document.installed().schemes.contains_key("dusk"));
    let mut places = Places::system(None, 0, &paths.targets());
    assert_eq!(places.palettes.first(), session.schemes_dir().ok().as_ref());
    // the scan reads only the folders this test makes
    places.fonts.folders.clear();
    let found = Found::find(places);
    let dusk = found.palettes.file_named("dusk").expect("dusk is found");
    assert_eq!(dusk.resource.path, dir.join("etc/palettes/dusk.palette"));
    assert_eq!(found.palettes.own_folder(), dir.join("etc/palettes"));
}

/// A scheme's text keeps each color vtium reads from it: colors 16 to 255
/// that differ from xterm's cube and gray ramp are written, and those that
/// do not are left out, so the text reads back as the same colors.
#[test]
fn a_scheme_s_text_keeps_the_colors_past_the_sixteen_that_it_changes() {
    let mut palette = vtium_term::Palette::named("legacy").expect("legacy is built in");
    palette.set_color(17, vtium_term::Rgb::new(1, 2, 3));
    let text = schemes::text("test", &palette);
    assert!(text.contains("palette = 17=#010203\n"), "{text}");
    assert!(!text.contains("palette = 16="), "{text}");
    assert!(!text.contains("palette = 255="), "{text}");
    let read = vtium_settings::palette::parse(text.as_bytes()).map(|(p, ..)| p);
    assert_eq!(read, Ok(palette));
}

/// The editor's text of a scheme keeps the comment lines at the head of the
/// old text, as a copied file's license, and writes every color after them;
/// with no comment at the head, the first line is the comment given.
#[test]
fn an_edited_scheme_keeps_the_comments_at_its_head() {
    let old = "# Dusk, by someone\n# License: MIT\npalette = 1=#aa0000\n# later\n";
    let mut palette = vtium_term::Palette::named("legacy").expect("legacy is built in");
    palette.set_color(1, vtium_term::Rgb::new(0x12, 0x34, 0x56));
    let text = schemes::edited(Some(old), "edited", &palette);
    assert!(
        text.starts_with("# Dusk, by someone\n# License: MIT\npalette = 0="),
        "{text}"
    );
    assert!(text.contains("palette = 1=#123456\n"), "{text}");
    assert!(!text.contains("# later"), "{text}");
    assert!(!text.contains("# edited"), "{text}");
    let bare = schemes::edited(Some(MINE), "edited", &palette);
    assert!(bare.starts_with("# edited\npalette = 0="), "{bare}");
    assert_eq!(
        schemes::edited(None, "edited", &palette),
        schemes::text("edited", &palette)
    );
}

/// New, Copy and Rename of a color scheme, which the TUI's Looks tab runs,
/// refuse a configuration directory that does not exist and whose path
/// holds `..`, with the reason the scheme commands give: the activation
/// line they would write names a folder through `..`, which a batch line
/// may not, and the folder the kernel reaches by it is not known.
#[test]
fn a_new_scheme_under_a_dotted_configdir_that_does_not_exist_is_refused() {
    use vtium_config_core::found::{Found, Places};
    let (dir, _) = machine("dotted-configdir");
    let configdir = dir.join("gone/../etc-gone");
    let targets = vtium_config_core::apply::Targets {
        configdir: configdir.clone(),
        frits: Ok(dir.join("fonts")),
        vtium: "vtium".into(),
    };
    let mut places = Places::system(None, 0, &targets);
    // the scan reads only the folders this test makes
    places.fonts.folders.clear();
    let found = Found::find(places);
    let docs = open();
    let schemes = schemes::change::Schemes::new(docs.document(), &found.palettes);
    let refused = Err(schemes::words::dotted_configdir(&configdir.display()));
    assert_eq!(schemes.add("mine").map(|m| m.change), refused);
    assert_eq!(schemes.copy("legacy", "mine").map(|m| m.change), refused);
    assert_eq!(
        schemes.rename("dusk", "mine").map(|m| m.map(|m| m.change)),
        refused.map(Some)
    );
}
