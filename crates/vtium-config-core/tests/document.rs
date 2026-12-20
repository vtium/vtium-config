//! The one open document: every change passes one function, which writes
//! the draft at once, and the count not saved counts the steps Ctrl+Z
//! would take back. Also the two fixtures the TUI's crates test their
//! screens on.

use std::collections::BTreeMap;
use std::path::PathBuf;

use vtium_config_core::batch;
use vtium_config_core::document::{
    Base, Change, ConfEdit, Content, Document, Documents, Done, Edit, FontSetEdit, InMemory,
    Installed,
};

/// The installed vtium.conf of the book's machine: the look My-Look at
/// 10 pt.
const INSTALLED: &str = "font-size=12\nversion = 1\n[look My-Look]\npalette = vga\nfont-size = 10\nfont-name = cullet-mono\n";

/// A document open on [`INSTALLED`], with no change, over a desk in
/// memory that holds its draft, and the installed font set `mono`.
fn open() -> Documents {
    let content = Content {
        text: INSTALLED.to_owned(),
        base: Base::of(Some(INSTALLED)),
        ..Content::default()
    };
    let desk = InMemory::new().with_draft("padnoir", content.clone());
    let installed = Installed {
        text: Some(INSTALLED.to_owned()),
        frits: BTreeMap::from([("mono".to_owned(), b"source=builtin:unifont\n".to_vec())]),
        schemes: Default::default(),
    };
    Documents::new(Document::new("padnoir", content, installed), Box::new(desk))
}

/// The change of the book's chapter 2: My-Look's size from 10 pt to 11.
fn eleven() -> Change {
    Change::new(
        "font-size = 11 in My-Look",
        Edit::Conf(vec![ConfEdit::LookKey {
            name: "My-Look".to_owned(),
            key: "font-size",
            value: Some("11".to_owned()),
        }]),
    )
}

/// What the stand-in desk holds as the draft.
fn drafted(docs: &Documents) -> Content {
    docs.desk()
        .read("padnoir")
        .expect("the stand-in desk reads")
        .expect("the draft is there")
}

#[test]
fn a_change_writes_the_draft_at_once() {
    let mut docs = open();
    assert_eq!(docs.change(eleven()), Ok(Done::Made));
    assert!(docs.document().text().contains("font-size = 11"));
    assert_eq!(
        &drafted(&docs),
        docs.document().content(),
        "the stand-in desk holds the change as soon as it is made"
    );
    assert_eq!(docs.history().made(), 1, "the change is one step");
}

#[test]
fn every_kind_of_change_reaches_the_draft() {
    let mut docs = open();
    let edits = [
        Edit::FontSet {
            frit: "mine".to_owned(),
            edit: FontSetEdit::Keep("source=builtin:unifont\n".to_owned()),
        },
        Edit::FontSet {
            frit: "mono".to_owned(),
            edit: FontSetEdit::Remove,
        },
        Edit::Active {
            path: PathBuf::from("/usr/share/fonts/Terminus.otb"),
            change: Some(batch::Change::Activate),
        },
        Edit::Text(format!("{INSTALLED}mouse\n")),
        Edit::Base(Base::of(None)),
    ];
    for (n, edit) in edits.into_iter().enumerate() {
        assert_eq!(
            docs.change(Change::new(format!("step {n}"), edit)),
            Ok(Done::Made)
        );
        assert_eq!(&drafted(&docs), docs.document().content(), "after step {n}");
    }
}

#[test]
fn a_change_that_changes_nothing_writes_nothing() {
    let mut docs = open();
    let same = Change::new(
        "font-size = 10 in My-Look",
        Edit::Text(INSTALLED.to_owned()),
    );
    assert_eq!(docs.change(same), Ok(Done::Same));
    assert_eq!(
        docs.history().made(),
        0,
        "no step for a change that changes nothing"
    );
    assert_eq!(docs.document().count(), 0);
}

#[test]
fn a_change_the_desk_cannot_write_leaves_the_document_as_it_was() {
    let mut desk = InMemory::new();
    desk.refuse(Some("the disk is full".to_owned()));
    let content = Content {
        text: INSTALLED.to_owned(),
        ..Content::default()
    };
    let installed = Installed {
        text: Some(INSTALLED.to_owned()),
        ..Installed::default()
    };
    let mut docs = Documents::new(
        Document::new("padnoir", content.clone(), installed),
        Box::new(desk),
    );
    assert_eq!(docs.change(eleven()), Err("the disk is full".to_owned()));
    assert_eq!(docs.document().content(), &content);
    assert_eq!(docs.history().made(), 0);
}

#[test]
fn a_change_that_cannot_be_made_is_refused_with_its_reason() {
    let mut docs = open();
    let remove = |frit: &str| Change {
        name: format!("remove {frit}"),
        edit: Edit::FontSet {
            frit: frit.to_owned(),
            edit: FontSetEdit::Remove,
        },
    };
    let refused = docs
        .change(remove("nowhere"))
        .expect_err("no such font set");
    assert!(refused.contains("nothing to remove"), "{refused}");
    let refused = docs
        .change(remove("vtium-builtin"))
        .expect_err("a built-in font");
    assert!(refused.contains("built-in font"), "{refused}");
    let refused = docs.change(remove("a/b")).expect_err("a bad name");
    assert_eq!(refused, vtium_config_core::document::words::bad_name("a/b"));
    assert_eq!(docs.history().made(), 0);
}

#[test]
fn the_count_not_saved_is_the_count_saves_review_shows() {
    let mut docs = open();
    assert_eq!(docs.document().count(), 0);
    assert!(!docs.document().changed());
    // a line changed in place is one change, as the review's "1 change"
    docs.change(eleven()).expect("the size changes");
    let review = docs.document().review();
    assert_eq!(review.lines.len(), 1);
    assert_eq!(review.count(), 1);
    assert_eq!(docs.document().count(), review.count());
    assert!(docs.document().changed());
    // a font set and an active font each count once
    docs.change(Change::new(
        "add mine",
        Edit::FontSet {
            frit: "mine".to_owned(),
            edit: FontSetEdit::Keep("source=builtin:unifont\n# mine\n".to_owned()),
        },
    ))
    .expect("a font set is added");
    docs.change(Change::new(
        "activate Terminus",
        Edit::Active {
            path: PathBuf::from("/usr/share/fonts/Terminus.otb"),
            change: Some(batch::Change::Activate),
        },
    ))
    .expect("a font is activated");
    let review = docs.document().review();
    assert_eq!(
        (
            review.lines.len(),
            review.font_sets.len(),
            review.active.len()
        ),
        (1, 1, 1)
    );
    assert_eq!(docs.document().count(), 3);
    assert_eq!(docs.document().count(), review.count());
}

#[test]
fn removing_a_copied_scheme_leaves_only_the_next_change_to_save() {
    use vtium_config_core::schemes::change::Schemes;

    let mut docs = open();
    let palettes = Default::default();
    let copy = Schemes::new(docs.document(), &palettes)
        .copy("nord", "nord-dark")
        .expect("copy nord");
    docs.change(copy.change).expect("copied");
    let rename = Schemes::new(docs.document(), &palettes)
        .rename("nord-dark", "nord-night")
        .expect("rename the copy")
        .expect("the name changes");
    docs.change(rename.change).expect("renamed");
    let remove = Schemes::new(docs.document(), &palettes)
        .remove("nord-night")
        .expect("remove the copy");
    docs.change(remove.change).expect("removed");
    assert_eq!(docs.document().count(), 0);

    docs.change(Change::new(
        "remove mono",
        Edit::FontSet {
            frit: "mono".to_owned(),
            edit: FontSetEdit::Remove,
        },
    ))
    .expect("remove the installed font set");
    assert_eq!(docs.document().count(), 1);
    assert_eq!(docs.history().unsaved(), ["remove mono"]);
    assert_eq!(docs.document().review().count(), 1);

    docs.undo().expect("restore mono");
    assert_eq!(docs.document().count(), 0);
    docs.undo().expect("restore the copy");
    assert_eq!(docs.document().count(), 2, "copy and rename");
    assert!(
        docs.document()
            .content()
            .schemes
            .kept
            .contains_key("nord-night")
    );
    docs.undo().expect("undo the rename");
    docs.undo().expect("undo the copy");
    assert_eq!(docs.document().count(), 0);
    docs.redo().expect("copy again");
    assert_eq!(docs.document().count(), 1);
    docs.redo().expect("rename again");
    docs.redo().expect("remove the copy again");
    docs.redo().expect("remove mono again");
    assert_eq!(docs.document().count(), 1);
}

#[test]
fn a_font_set_with_the_installed_text_is_no_change() {
    let mut docs = open();
    docs.change(Change::new(
        "keep mono",
        Edit::FontSet {
            frit: "mono".to_owned(),
            edit: FontSetEdit::Keep("source=builtin:unifont\n".to_owned()),
        },
    ))
    .expect("the font set is kept");
    assert_eq!(docs.document().count(), 0, "the review lists no font set");
    docs.change(eleven()).expect("change the size");
    assert_eq!(docs.document().count(), 1);
    assert_eq!(docs.history().unsaved().len(), 1);
}

#[test]
fn undo_to_a_previous_copy_of_the_saved_text_then_edit() {
    let mut docs = open();
    for key in ["mouse", "debug", "mouse"] {
        docs.change(Change::new(key, Edit::Text(format!("{INSTALLED}{key}\n"))))
            .expect("change the setting");
    }
    docs.saved(Installed {
        text: Some(docs.document().text().to_owned()),
        ..docs.document().installed().clone()
    });
    docs.undo().expect("return to debug");
    docs.undo().expect("return to mouse");
    assert_eq!(docs.document().count(), 0);
    docs.change(eleven()).expect("change the size");
    assert_eq!(docs.document().count(), 1);
    assert_eq!(docs.history().unsaved().len(), 1);
}

#[test]
fn trimming_undo_keeps_the_count_on_both_sides_of_a_restore() {
    use vtium_config_core::document::{Desk, steps};

    let mut docs = open();
    // Five copies of the comment fit in the steps file. The sixth drops the first step.
    let big = " ".repeat(steps::STEPS_MAX / 6);
    let keys = ["mouse", "debug", "osd = full"];
    for key in keys {
        docs.change(Change::new(
            key,
            Edit::Text(format!("{INSTALLED}{key}\n#{big}\n")),
        ))
        .expect("change the setting");
    }
    docs.change(Change::new("restore", Edit::Text(INSTALLED.to_owned())))
        .expect("restore the installed text");
    docs.change(eleven()).expect("change the size");
    let history = docs.history();
    let kept = steps::parse(&steps::text(history, "padnoir")).expect("read the steps");
    assert_eq!(kept.steps().len(), 4);
    assert_eq!(history.away(), 1);
    assert_eq!(kept.unsaved(), history.unsaved());

    let mut desk = InMemory::new().with_draft("padnoir", drafted(&docs));
    desk.keep_steps("padnoir", Some(&kept))
        .expect("keep the steps");
    let mut reopened = Documents::new(docs.document().clone(), Box::new(desk));
    reopened.undo().expect("undo the size change");
    assert_eq!(reopened.document().count(), 0);
    reopened.undo().expect("undo the restore");
    assert_eq!(reopened.document().count(), 3);
    assert_eq!(reopened.history().unsaved(), keys);
}

/// A document that opens with changes not saved, which a command or a
/// stopped run left in the draft, counts each line of Save's review in
/// words once, and the history names each, though no step of this run
/// made them: a look counts once, however many lines of vtium.conf it
/// writes.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 1:
///   vtium-config opens with the changes the draft holds, and the top row
///   counts them.
/// - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, decision
///   9: the top row counts the changes the person made, not the lines
///   that differ.
#[test]
fn a_document_that_opens_with_changes_counts_and_names_each() {
    let content = Content {
        text: "version = 1\nmouse\n[look big]\nfont-size = 24\n".to_owned(),
        ..Content::default()
    };
    let document = Document::new("padnoir", content, Installed::default());
    assert_eq!(document.review().count(), 4, "the review lists every line");
    assert_eq!(document.count(), 3, "each change in words counts once");
    let mut docs = Documents::new(document, Box::new(InMemory::new()));
    assert_eq!(
        docs.history().unsaved(),
        [
            "The setting version is 1.",
            "The setting mouse is on.",
            "The look big draws its font at 24 pt.",
        ]
    );
    docs.change(Change::new(
        "debug",
        Edit::Text("version = 1\nmouse\ndebug\n[look big]\nfont-size = 24\n".to_owned()),
    ))
    .expect("changed");
    assert_eq!(docs.document().count(), 4);
    assert_eq!(
        docs.history().unsaved().last().map(String::as_str),
        Some("debug")
    );
    docs.undo().expect("undone");
    assert_eq!(docs.document().count(), 3, "undo cannot take them back");
}

/// A fresh install's draft holds only the comment vtium-config starts a
/// vtium.conf with. The person wrote none of it, so it counts as no
/// change, while Save's review still lists its lines.
#[test]
fn a_fresh_installs_comment_counts_as_no_change() {
    let content = Content {
        text: vtium_config_core::drafts::HEADER.to_owned(),
        ..Content::default()
    };
    let document = Document::new("fresh", content, Installed::default());
    assert!(
        document.review().count() > 1,
        "the review lists the comment"
    );
    assert_eq!(document.count(), 0);
    assert!(!document.changed());
    let mut docs = Documents::new(document, Box::new(InMemory::new()));
    docs.change(Change::new(
        "mouse",
        Edit::Text(format!("{}mouse\n", vtium_config_core::drafts::HEADER)),
    ))
    .expect("changed");
    assert_eq!(docs.document().count(), 1, "one step");
    docs.undo().expect("undone");
    assert_eq!(docs.document().count(), 0);
}

/// The count not saved counts the steps Ctrl+Z would take back, so a
/// change that edits several lines counts once, and a change after an
/// undo past a save counts the steps back to the saved document too.
#[test]
fn the_count_not_saved_counts_undo_steps() {
    let mut docs = open();
    docs.change(Change::new(
        "two lines",
        Edit::Text(format!("{INSTALLED}mouse\nosd = full\n")),
    ))
    .expect("changed");
    assert_eq!(docs.document().review().count(), 2);
    assert_eq!(docs.document().count(), 1, "one step");
    docs.change(eleven()).expect("the size changes");
    assert_eq!(docs.document().count(), 2);
    let saved = Installed {
        text: Some(docs.document().text().to_owned()),
        ..docs.document().installed().clone()
    };
    docs.saved(saved);
    assert_eq!(docs.document().count(), 0, "nothing after a save");
    docs.undo().expect("undone");
    docs.undo().expect("undone");
    assert_eq!(docs.document().count(), 2, "two steps back past the save");
    docs.change(Change::new(
        "debug",
        Edit::Text(format!("{INSTALLED}debug\n")),
    ))
    .expect("changed");
    assert_eq!(docs.document().count(), 3, "and one new step");
    docs.undo().expect("undone");
    assert_eq!(docs.document().count(), 2);
}

#[test]
fn switching_documents_keeps_each_ones_history() {
    let mut docs = open();
    docs.change(eleven()).expect("the size changes");
    let other = Document::new(
        "spare",
        Content {
            text: INSTALLED.to_owned(),
            ..Content::default()
        },
        Installed::default(),
    );
    let padnoir = docs.document().clone();
    docs.switch(other).expect("spare opens");
    assert_eq!(docs.document().name(), "spare");
    assert_eq!(docs.history().made(), 0, "spare's history starts empty");
    docs.switch(padnoir).expect("padnoir opens again");
    assert_eq!(docs.history().made(), 1, "padnoir's history comes back");
}

#[test]
fn refresh_counts_the_document_against_the_installed_file_read_again() {
    let mut docs = open();
    docs.change(eleven()).expect("the size changes");
    // someone changes the installed file on disk: the top-level size and
    // the font set mono
    let on_disk = INSTALLED.replace("font-size=12\n", "font-size=14\n");
    let installed = Installed {
        text: Some(on_disk.clone()),
        frits: BTreeMap::from([("mono".to_owned(), b"source=builtin:spleen\n".to_vec())]),
        schemes: Default::default(),
    };
    // Update brings the change in, so the draft differs from the file read
    // again by the look's size alone
    let merged = docs
        .document()
        .text()
        .replace("font-size=12\n", "font-size=14\n");
    docs.change(Change::new(
        "Update",
        Edit::All(vec![
            Edit::Text(merged),
            Edit::Base(Base::of(Some(&on_disk))),
        ]),
    ))
    .expect("updated");
    assert_eq!(
        docs.document().review().count(),
        2,
        "counted against the old file"
    );
    let made = docs.history().made();
    let draft = drafted(&docs);
    docs.refresh(installed.clone());
    assert_eq!(docs.document().installed(), &installed);
    assert_eq!(docs.document().review().count(), 1);
    assert_eq!(docs.history().made(), made, "a refresh is no step");
    assert_eq!(drafted(&docs), draft, "a refresh writes nothing");
    // the font sets are counted against the ones read again too
    docs.change(Change::new(
        "keep mono",
        Edit::FontSet {
            frit: "mono".to_owned(),
            edit: FontSetEdit::Keep("source=builtin:unifont\n".to_owned()),
        },
    ))
    .expect("mono is kept");
    assert_eq!(
        docs.document().review().count(),
        2,
        "mono differs from the one on disk"
    );
}

#[cfg(feature = "fixture")]
mod fixtures {
    use vtium_config_core::fixture::{large, padnoir};
    use vtium_settings::Kind;

    #[test]
    fn the_screen_maps_machine_holds_one_change_not_saved() {
        let shared = padnoir::shared();
        let document = shared.document();
        assert_eq!(document.name(), padnoir::NAME);
        assert_eq!(document.count(), 1);
        let desk = shared.documents.desk();
        assert_eq!(
            desk.configurations().expect("listed"),
            ["spare", "workstation"]
        );
        assert_eq!(desk.versions().expect("listed").len(), 1);
        assert_eq!(shared.present.devices.len(), 4);
    }

    #[test]
    fn the_large_machine_has_dozens_of_everything() {
        let shared = large::shared();
        let devices = &shared.present.devices;
        let displays = devices.iter().filter(|d| d.kind == Kind::Display).count();
        assert_eq!(displays, 40);
        assert_eq!(devices.len().saturating_sub(displays), 60);
        let desk = shared.documents.desk();
        assert_eq!(desk.configurations().expect("listed").len(), 12);
        let versions = desk.versions().expect("listed");
        assert_eq!(versions.len(), 30);
        assert!(
            versions.windows(2).all(|w| w[0].when > w[1].when),
            "the versions are newest first"
        );
        assert_eq!(shared.document().count(), 1);
    }

    #[test]
    fn each_fixture_is_the_same_each_time_it_is_built() {
        for build in [padnoir::shared, large::shared] {
            let once = format!("{:#?}", build());
            let twice = format!("{:#?}", build());
            assert_eq!(once, twice);
        }
    }
}
