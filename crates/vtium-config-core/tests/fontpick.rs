//! A look's font picked by its name, on a test machine's folders: the
//! state of a font in one word, the font set a pick reuses or makes, the
//! four faces it activates and nothing else, the old font's activations
//! leaving with it, and a built-in look copied on its first change.
//!
//! References:
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "What vtium-config does behind the task", and decisions 3, 4, 5 and 10.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use vtium_config_core::batch::{Change as Batch, Folders, Start, View};
use vtium_config_core::discover::{Described, Place};
use vtium_config_core::document::{
    Base, ConfEdit, Content, Document, Edit, FontSetEdit, Installed, Made,
};
use vtium_config_core::fontpick::{self, FontState, Picker, Resolved, own};
use vtium_config_core::fontuse::Machine;
use vtium_config_core::found::fonts::{FontFile, Fonts};
use vtium_config_core::found::{Kind, Origin, Resource};
use vtium_font_helper::describe::{Description, Face, Format};

/// A fresh, empty folder for one test's machine.
fn scratch(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("fontpick-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap_or_else(|e| panic!("{e}"));
    root.canonicalize().unwrap_or_else(|e| panic!("{e}"))
}

/// Writes `text` to `path`, making its folders.
fn put(path: &Path, text: &str) {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).unwrap_or_else(|e| panic!("{e}"));
    }
    std::fs::write(path, text).unwrap_or_else(|e| panic!("{e}"));
}

/// A face of `family` in `style`, as the font helper describes it.
fn face(family: &str, style: &str) -> Face {
    Face {
        family: family.to_owned(),
        style: style.to_owned(),
        version: None,
        outline: true,
        monospaced: true,
        scripts: vec!["Latin"],
        groups: Vec::new(),
        strikes: Vec::new(),
        codepoints: 95,
        coverage: vec![(0x20, 0x7e)],
        coverage_cut: false,
    }
}

/// The test machine under `root`:
///
/// - Cascadia Code NF in five styles, Regular, Bold, Italic, Bold Italic
///   and Light, installed and not active.
/// - Plain, installed and active, which batch.conf lists.
/// - Old, installed and not active, which the draft activates for the
///   look My-Look's font set old-set.
/// - Mine, in the person's home folder.
/// - The layers unifont, whose font is Plain, and nerd-symbols, whose font
///   is not installed.
struct Test {
    root: PathBuf,
    fonts: Fonts,
    view: View,
    kbd: Vec<PathBuf>,
}

impl Test {
    fn new(name: &str) -> Test {
        let root = scratch(name);
        let styles = [
            ("Regular", "CascadiaCodeNF-Regular.ttf"),
            ("Bold", "CascadiaCodeNF-Bold.ttf"),
            ("Italic", "CascadiaCodeNF-Italic.ttf"),
            ("Bold Italic", "CascadiaCodeNF-BoldItalic.ttf"),
            ("Light", "CascadiaCodeNF-Light.ttf"),
        ];
        for (_, file) in styles {
            put(&root.join("fonts").join(file), "a font\n");
        }
        for file in ["Plain.ttf", "Old.ttf"] {
            put(&root.join("fonts").join(file), "a font\n");
        }
        put(&root.join("home/Mine.ttf"), "a font\n");
        put(
            &root.join("frits/layers/unifont.vtlayer"),
            "role=fallback\nsource=font:Plain\n",
        );
        put(
            &root.join("frits/layers/nerd-symbols.vtlayer"),
            "role=symbols\nsource=font:Symbols Nerd Font Mono\n",
        );
        let r = root.display();
        let euid = rustix::process::geteuid().as_raw();
        let start = Start {
            fresh: vtium_settings::batch::Batch::default(),
            folders: Folders {
                package: root.join("package-lists"),
                admin: root.join("batch.d"),
            },
            trust: vtium_settings::Trust::running_as(euid),
        };
        put(&root.join("active-fonts/Mine.ttf"), "an older font\n");
        let conf = format!("{r}/fonts/Plain.ttf\n{r}/active-fonts/Mine.ttf\n");
        let view = View::new(Some(conf.as_bytes()), &start);
        let file = |path: PathBuf, own: bool, family: &str, style: &str| FontFile {
            resource: Resource {
                own,
                trust: if own {
                    Err(format!(
                        "{}: the file belongs to user 1000.",
                        path.display()
                    ))
                } else {
                    Ok(())
                },
                path,
                kind: Kind::Font,
                hidden: false,
                origin: Origin::Nothing,
            },
            place: if own { Place::User } else { Place::System },
            duplicate: None,
            described: Some(Described::Font(Description {
                format: Format::OpenType,
                faces: vec![face(family, style)],
            })),
            asked: true,
        };
        let f = |n: &str| root.join("fonts").join(n);
        let mut files: Vec<FontFile> = styles
            .iter()
            .map(|(style, n)| file(f(n), false, "Cascadia Code NF", style))
            .collect();
        files.push(file(f("Plain.ttf"), false, "Plain", "Regular"));
        files.push(file(f("Old.ttf"), false, "Old", "Regular"));
        files.push(file(
            root.join("active-fonts/Mine.ttf"),
            false,
            "Older",
            "Regular",
        ));
        files.push(file(root.join("home/Mine.ttf"), true, "Mine", "Regular"));
        Test {
            kbd: vec![root.join("kbd")],
            fonts: Fonts::new(files),
            view,
            root,
        }
    }

    fn path(&self, p: &str) -> PathBuf {
        self.root.join(p)
    }

    /// The open configuration: the console's look My-Look draws old-set,
    /// a set a pick made in this draft, whose font the pick activated;
    /// the installed set mine-cascadia, of the person's own, draws
    /// Cascadia Code NF where `fitting` asks for one.
    fn document(&self, fitting: bool) -> Document {
        let sets: &[(&str, &str)] = if fitting {
            &[(
                "mine-cascadia",
                "name=mine-cascadia\nsource=font:Cascadia Code NF\nlayer=unifont\n",
            )]
        } else {
            &[]
        };
        self.document_with(sets)
    }

    /// The open configuration of [`Test::document`], with the installed
    /// font sets `sets`, each by its name and its text.
    fn document_with(&self, sets: &[(&str, &str)]) -> Document {
        let r = self.root.display();
        let text = "version = 1\nfont-name = vtium-builtin\n[look My-Look]\nfont-name = old-set\n[display-group console]\nlook = My-Look\n";
        let mut content = Content {
            text: text.to_owned(),
            base: Base::of(Some(text)),
            ..Content::default()
        };
        content.font_sets.kept.insert(
            "old-set".to_owned(),
            format!(
                "{}\nname=old-set\nsource=outline:{r}/fonts/Old.ttf\n",
                fontpick::words::made_for("old-set", "Old")
            ),
        );
        content
            .active
            .set(self.path("fonts/Old.ttf"), Some(Batch::Activate));
        content.picked.insert(self.path("fonts/Old.ttf"));
        let frits: BTreeMap<String, Vec<u8>> = sets
            .iter()
            .map(|(name, text)| ((*name).to_owned(), text.as_bytes().to_vec()))
            .collect();
        Document::new(
            "test",
            content,
            Installed {
                text: Some(text.to_owned()),
                frits,
                schemes: BTreeMap::new(),
            },
        )
    }

    /// Runs `f` with a picker over `document` on this machine.
    fn with<R>(&self, document: &Document, f: impl FnOnce(&Picker<'_>) -> R) -> R {
        self.with_names(document, &|_| Vec::new(), f)
    }

    /// [`Test::with`], where each file's name table holds the families
    /// `names` gives for its path.
    fn with_names<R>(
        &self,
        document: &Document,
        names: &dyn Fn(&Path) -> Vec<String>,
        f: impl FnOnce(&Picker<'_>) -> R,
    ) -> R {
        let judge = |_: &Path| Ok(());
        let layers = self.root.join("frits/layers");
        let machine = Machine {
            fonts: &self.fonts,
            view: &self.view,
            layers: Some(&layers),
            kbd_dirs: &self.kbd,
            judge: &judge,
            copy: &|_| None,
        };
        let files = fontpick::names::named_files(&self.fonts, names);
        let picker = Picker {
            document,
            frits: None,
            machine: &machine,
            files: &files,
            console: Some("console"),
        };
        f(&picker)
    }
}

/// The family that `typed` names, which must be one.
fn family(picker: &Picker<'_>, typed: &str) -> fontpick::Family {
    match picker.resolve(typed) {
        Resolved::One(f) => f,
        other => panic!("{typed}: {other:?}"),
    }
}

/// The edits of a pick's one change.
fn edits(made: &Made) -> &[Edit] {
    match &made.change.edit {
        Edit::All(edits) => edits,
        other => panic!("{other:?}"),
    }
}

/// The paths each edit of `edits` gives the activation `change`.
fn active(edits: &[Edit], change: Option<Batch>) -> Vec<PathBuf> {
    edits
        .iter()
        .filter_map(|e| match e {
            Edit::Active { path, change: c } if *c == change => Some(path.clone()),
            _ => None,
        })
        .collect()
}

fn state_of_pick(picker: &Picker<'_>, family: &fontpick::Family) -> FontState {
    let changes = &picker.document.content().active;
    let states: Vec<_> = picker
        .pick_files(family)
        .iter()
        .map(|path| vtium_config_core::fontuse::judge(path, changes, picker.machine))
        .collect();
    fontpick::state_of(&states)
}

// A family available to Looks reads active. The others say whether
// activation can use the system file or needs a copy of a user file.
#[test]
fn a_font_s_state_reads_in_one_word() {
    let t = Test::new("state");
    let document = t.document(false);
    t.with(&document, |p| {
        let state = |typed: &str| state_of_pick(p, &family(p, typed));
        assert_eq!(state("Plain"), FontState::Ready);
        assert_eq!(state("cascadia code nf"), FontState::NotActive);
        assert_eq!(state("Mine"), FontState::InHome);
        assert_eq!(state("Plain").word(), "active");
        assert_eq!(state("Mine").word(), "user");
        assert_eq!(state("cascadia code nf").word(), "system");
        let none = fontpick::Family::default();
        assert_eq!(state_of_pick(p, &none), FontState::NotInstalled);
    });
}

// With no set that holds the font, a pick makes one named for it, with
// the layers whose fonts are installed; it activates the four styles and
// not Light; it sets the look's font and size; and the activation the
// draft made for the old font leaves, with the set a pick made for it.
#[test]
fn a_pick_makes_a_set_activates_four_faces_and_drops_the_old_font() {
    let t = Test::new("make");
    let document = t.document(false);
    let made = t.with(&document, |p| {
        let cascadia = family(p, "Cascadia Code NF");
        p.pick("My-Look", &cascadia, Some("14"))
            .unwrap_or_else(|e| panic!("{e}"))
    });
    assert_eq!(
        made.said,
        fontpick::words::look_uses("My-Look", "Cascadia Code NF", Some("14"))
    );
    let edits = edits(&made);
    let kept = edits.iter().find_map(|e| match e {
        Edit::FontSet {
            frit,
            edit: FontSetEdit::Keep(text),
        } => Some((frit.clone(), text.clone())),
        _ => None,
    });
    let (name, text) = kept.unwrap_or_else(|| panic!("no set made: {edits:?}"));
    assert_eq!(name, "cascadia-code-nf");
    assert!(text.contains("source=font:Cascadia Code NF\n"), "{text}");
    assert!(text.contains("layer=unifont\n"), "{text}");
    assert!(!text.contains("nerd-symbols"), "{text}");
    let activated = active(edits, Some(Batch::Activate));
    let mut want: Vec<PathBuf> = [
        "CascadiaCodeNF-Regular.ttf",
        "CascadiaCodeNF-Bold.ttf",
        "CascadiaCodeNF-Italic.ttf",
        "CascadiaCodeNF-BoldItalic.ttf",
    ]
    .iter()
    .map(|n| t.path("fonts").join(n))
    .collect();
    let mut got = activated.clone();
    want.sort();
    got.sort();
    assert_eq!(got, want);
    assert_eq!(active(edits, None), [t.path("fonts/Old.ttf")]);
    assert!(
        edits.iter().any(
            |e| matches!(e, Edit::FontSet { frit, edit: FontSetEdit::Forget } if frit == "old-set")
        ),
        "{edits:?}"
    );
    let after = document
        .content()
        .edited(&made.change.edit, document.installed())
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        after.text.contains("font-name = cascadia-code-nf"),
        "{}",
        after.text
    );
    assert!(after.text.contains("font-size = 14"), "{}", after.text);
    assert!(!after.font_sets.kept.contains_key("old-set"));
}

// The installed layers can have different contents from the shipped
// suggestions. A font with icons skips the one that supplies symbols,
// even when its file name suggests a different role.
#[test]
fn a_pick_takes_the_default_layers_by_role() {
    let t = Test::new("layers");
    let document = t.document(false);
    put(
        &t.path("frits/layers/nerd-symbols.vtlayer"),
        "role=script\nsource=font:Plain\n",
    );
    put(
        &t.path("frits/layers/noto-emoji.vtlayer"),
        "role=symbols\nsource=font:Plain\n",
    );
    for nerd in [false, true] {
        let picked = t.with(&document, |p| {
            let mut f = family(p, "Cascadia Code NF");
            f.nerd = nerd;
            p.pick("My-Look", &f, None).unwrap()
        });
        let picked = after(&document, &picked);
        let name = "cascadia-code-nf";
        let text = &picked.content().font_sets.kept[name];
        assert!(fontpick::set::made_by_pick(name, text));
        assert_eq!(
            text.lines().find(|l| l.starts_with("check=")),
            nerd.then_some("check=U+E0B0"),
            "{text}"
        );
        let layers = text
            .lines()
            .filter_map(|l| l.strip_prefix("layer="))
            .collect::<Vec<_>>();
        if nerd {
            assert_eq!(layers, ["nerd-symbols", "unifont"]);
        } else {
            assert_eq!(layers, vtium_settings::looks::BuiltinLook::Default.layers());
        }
    }
}

// A set whose text font is the font, with its fonts installed, is reused,
// and its layer's files are drawn from as they are.
#[test]
fn a_pick_reuses_a_set_that_holds_the_font() {
    let t = Test::new("reuse");
    let document = t.document(true);
    let made = t.with(&document, |p| {
        let cascadia = family(p, "Cascadia Code NF");
        p.pick("My-Look", &cascadia, None)
            .unwrap_or_else(|e| panic!("{e}"))
    });
    let edits = edits(&made);
    assert!(
        !edits.iter().any(|e| matches!(
            e,
            Edit::FontSet {
                edit: FontSetEdit::Keep(_),
                ..
            }
        )),
        "{edits:?}"
    );
    let conf = edits.iter().find_map(|e| match e {
        Edit::Conf(c) => Some(c.clone()),
        _ => None,
    });
    assert!(
        conf.unwrap_or_default().contains(&ConfEdit::LookKey {
            name: "My-Look".to_owned(),
            key: "font-name",
            value: Some("mine-cascadia".to_owned()),
        }),
        "{edits:?}"
    );
}

// An activation of the old font that the person made with Space, not a
// pick, stays when the look's font changes; the set a pick made for the
// old font still leaves, and the new font's activations are recorded as
// the pick's.
#[test]
fn a_pick_leaves_the_person_s_own_activations_of_the_old_font() {
    let t = Test::new("space");
    let document = t.document(false);
    let mut content = document.content().clone();
    content.picked.clear();
    let document = Document::new("test", content, document.installed().clone());
    let made = t.with(&document, |p| {
        p.pick("My-Look", &family(p, "Cascadia Code NF"), None)
            .unwrap_or_else(|e| panic!("{e}"))
    });
    assert!(active(edits(&made), None).is_empty(), "{:?}", edits(&made));
    let after = document
        .content()
        .edited(&made.change.edit, document.installed())
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        after.active.get(&t.path("fonts/Old.ttf")),
        Some(Batch::Activate)
    );
    assert!(!after.font_sets.kept.contains_key("old-set"));
    assert!(
        after
            .picked
            .contains(&t.path("fonts/CascadiaCodeNF-Regular.ttf")),
        "{:?}",
        after.picked
    );
}

// A set that holds the font but draws it otherwise than a set made for
// it would is not reused: a key that changes the drawing, another
// source, or other layers. A set that differs only in keys that do not
// change the drawing, such as its license, is reused.
#[test]
fn a_pick_reuses_only_a_set_that_draws_what_a_made_set_draws() {
    let t = Test::new("fits");
    let set = |name: &str, more: &str| {
        format!("name={name}\nlicense=OFL-1.1\nsource=font:Cascadia Code NF\n{more}")
    };
    for (name, more) in [
        ("a-size", "layer=unifont\nsize=18\n"),
        ("b-spacing", "layer=unifont\nline-spacing=30\n"),
        ("c-cell", "cell=10x20\nlayer=unifont\n"),
        ("d-cover", "cover=U+0020-U+007E\nlayer=unifont\n"),
        ("e-layers", "layer=nerd-symbols\nlayer=unifont\n"),
        ("f-sources", "layer=unifont\nsource=font:Plain\n"),
        ("g-no-layer", ""),
    ] {
        let document = t.document_with(&[(name, &set(name, more))]);
        let made = t.with(&document, |p| {
            p.pick("My-Look", &family(p, "Cascadia Code NF"), None)
                .unwrap_or_else(|e| panic!("{e}"))
        });
        assert!(
            edits(&made).iter().any(|e| matches!(
                e,
                Edit::FontSet { frit, edit: FontSetEdit::Keep(_) } if frit == "cascadia-code-nf"
            )),
            "{name} was reused: {:?}",
            edits(&made)
        );
    }
    let bold = set("bold", "layer=unifont\n").replace(
        "font:Cascadia Code NF",
        &format!(
            "outline:{}",
            t.root.join("fonts/CascadiaCodeNF-Bold.ttf").display()
        ),
    );
    let fits = set("fits", "url=https://example.org/\nlayer=unifont\n");
    let document = t.document_with(&[("bold", &bold), ("fits", &fits)]);
    let made = t.with(&document, |p| {
        p.pick("My-Look", &family(p, "Cascadia Code NF"), None)
            .unwrap_or_else(|e| panic!("{e}"))
    });
    assert_eq!(
        made.change.name,
        fontpick::words::font_of_look("My-Look", "Cascadia Code NF")
    );
    assert!(
        after(&document, &made).text().contains("font-name = fits"),
        "{:?}",
        edits(&made)
    );
}

// A change to a built-in look goes into a copy of the person's own, and
// the message names the copy.
#[test]
fn a_pick_for_a_built_in_look_copies_it_first() {
    let t = Test::new("builtin");
    let document = t.document(false);
    let made = t.with(&document, |p| {
        let cascadia = family(p, "Cascadia Code NF");
        p.pick("default", &cascadia, None)
            .unwrap_or_else(|e| panic!("{e}"))
    });
    assert!(
        made.said.contains(&fontpick::words::built_in_copied(
            "default",
            "default-2",
            None
        )),
        "{}",
        made.said
    );
    let after = document
        .content()
        .edited(&made.change.edit, document.installed())
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(after.text.contains("[look default-2]"), "{}", after.text);
    assert!(!after.text.contains("[look default]"), "{}", after.text);
    // the old font of My-Look is no business of a change to another look
    assert!(after.font_sets.kept.contains_key("old-set"));
    // a second pick for the built-in look in the same draft goes into the
    // same copy
    let second = Document::new("test", after, document.installed().clone());
    let made = t.with(&second, |p| {
        p.pick("default", &family(p, "Plain"), None)
            .unwrap_or_else(|e| panic!("{e}"))
    });
    let again = second
        .content()
        .edited(&made.change.edit, second.installed())
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(!again.text.contains("[look default-3]"), "{}", again.text);
    assert_eq!(again.active, document.content().active);
    assert!(!again.font_sets.kept.contains_key("cascadia-code-nf"));
    assert!(
        made.said.contains(&fontpick::words::built_in_copied(
            "default",
            "default-2",
            None
        )),
        "{}",
        made.said
    );
}

// A font in the person's home folder is not picked, and the refusal says
// why.
#[test]
fn a_font_in_the_home_folder_is_not_picked() {
    let t = Test::new("home");
    let document = t.document(false);
    let refused = t.with(&document, |p| p.pick("My-Look", &family(p, "Mine"), None));
    assert_eq!(refused.err(), Some(fontpick::words::in_home_folder("Mine")));
}

// After the yes to the one question, a pick of a font in the person's
// home folder installs its file for everyone, activates the installed
// copy in its place, and gives the look the font, as one change; the
// font then reads ready.
#[test]
fn a_font_in_the_home_folder_is_installed_for_everyone_with_its_pick() {
    let t = Test::new("for-everyone");
    let document = t.document(false);
    let folder = t.path("local-fonts");
    let mine = t.path("home/Mine.ttf");
    let copy = folder.join("Mine.ttf");
    let made = t.with(&document, |p| {
        let mine = family(p, "Mine");
        assert_eq!(own::in_home(p, &mine), [t.path("home/Mine.ttf")]);
        own::pick_for_everyone(p, "My-Look", &mine, None, &folder).unwrap()
    });
    let edits = edits(&made);
    assert_eq!(
        edits.first(),
        Some(&Edit::Install {
            source: mine.clone(),
            target: Some(copy.clone()),
        })
    );
    assert_eq!(active(edits, Some(Batch::Activate)), [copy]);
    assert_eq!(
        made.said,
        fontpick::words::look_uses("My-Look", "Mine", None)
    );
    let content = document
        .content()
        .edited(&made.change.edit, document.installed())
        .unwrap();
    let after = Document::new(document.name(), content, document.installed().clone());
    let state = t.with(&after, |p| state_of_pick(p, &family(p, "Mine")));
    assert_eq!(state, FontState::Ready);
    assert!(t.with(&after, |p| own::in_home(p, &family(p, "Mine")).is_empty()));
}

// The one question of a font in the home folder names the file it
// replaces, where the system fonts folder holds another file of its name,
// since Save then overwrites that file.
#[test]
fn the_question_of_a_font_in_the_home_folder_says_what_it_replaces() {
    let t = Test::new("question");
    let document = t.document(false);
    let folder = t.path("local-fonts");
    let ask = || t.with(&document, |p| own::question(p, &family(p, "Mine"), &folder));
    assert_eq!(ask(), "Install Mine for everyone when you save?");
    put(&folder.join("Mine.ttf"), "another font\n");
    assert_eq!(
        ask(),
        "Install Mine for everyone when you save? Save replaces the Mine.ttf already installed."
    );
}

/// The document `document` with the one change of `made`.
fn after(document: &Document, made: &Made) -> Document {
    let content = document
        .content()
        .edited(&made.change.edit, document.installed())
        .unwrap_or_else(|e| panic!("{e}"));
    Document::new(document.name(), content, document.installed().clone())
}

// A pick that installed a font of the home folder for everyone takes the
// install back, with the copy's activation, when the look's font changes
// again: Save then copies nothing.
#[test]
fn a_pick_s_install_leaves_when_the_look_s_font_changes_again() {
    let t = Test::new("install-leaves");
    for (dir, next) in [
        ("local-fonts", "Cascadia Code NF"),
        ("active-fonts", "Cascadia Code NF"),
        ("active-fonts", "Older"),
    ] {
        let document = t.document(false);
        let folder = t.path(dir);
        let picked = t.with(&document, |p| {
            own::pick_for_everyone(p, "My-Look", &family(p, "Mine"), None, &folder).unwrap()
        });
        let mine_picked = after(&document, &picked);
        assert_eq!(mine_picked.content().active.installs().count(), 1);
        let made = t.with(&mine_picked, |p| {
            p.pick("My-Look", &family(p, next), None).unwrap()
        });
        let changed = after(&mine_picked, &made);
        let path = folder.join("Mine.ttf");
        let active = &changed.content().active;
        assert_eq!(active.installs().count(), 0, "{dir} {next}");
        assert_eq!(active.get(&path), None);
        assert_eq!(t.view.batch().holds(&path), dir == "active-fonts");
    }
}

#[test]
fn a_pick_keeps_an_install_the_person_requested_separately() {
    let t = Test::new("manual-install");
    let mut document = t.document(false);
    let mut content = document.content().clone();
    let source = t.path("home/Mine.ttf");
    let target = t.path("local-fonts/Mine.ttf");
    content
        .active
        .set_install(source.clone(), Some(target.clone()));
    document = Document::new(document.name(), content, document.installed().clone());
    for name in ["Mine", "Plain"] {
        let made = t.with(&document, |p| {
            p.pick("My-Look", &family(p, name), None).unwrap()
        });
        document = after(&document, &made);
    }
    let active = &document.content().active;
    assert_eq!(active.install_of(&source), Some(target.as_path()));
    assert_eq!(active.get(&target), None);
}

#[test]
fn a_home_bitmap_font_set_names_the_installed_copy() {
    let mut t = Test::new("home-bitmap");
    let mut files = t.fonts.files().to_vec();
    let mine = files.iter_mut().find(|f| f.resource.own).unwrap();
    mine.resource.path = t.path("home/Mine.bdf");
    put(&mine.resource.path, "a bitmap font\n");
    mine.described = Some(Described::Font(Description {
        format: Format::Bdf,
        faces: vec![Face {
            outline: false,
            ..face("Mine", "Regular")
        }],
    }));
    t.fonts = Fonts::new(files);
    let document = t.document(false);
    let folder = t.path("local-fonts");
    let picked = t.with(&document, |p| {
        own::pick_for_everyone(p, "My-Look", &family(p, "Mine"), None, &folder).unwrap()
    });
    let picked = after(&document, &picked);
    let set = &picked.content().font_sets.kept["mine"];
    assert!(
        set.contains(&format!("source=bdf:{}/Mine.bdf\n", folder.display())),
        "{set}"
    );
}

// The install stays while its copy's activation stays: here another look
// draws the same font set, so neither leaves with My-Look's font.
#[test]
fn a_pick_s_install_stays_while_another_look_draws_the_font() {
    let t = Test::new("install-stays");
    let document = t.document(false);
    let folder = t.path("local-fonts");
    let picked = t.with(&document, |p| {
        own::pick_for_everyone(p, "My-Look", &family(p, "Mine"), None, &folder).unwrap()
    });
    let mine_picked = after(&document, &picked);
    let set = vtium_config_core::look::look(mine_picked.text(), "My-Look")
        .and_then(|l| l.font_set)
        .unwrap_or_else(|| panic!("{}", mine_picked.text()));
    for other in [set, "by-file".to_owned()] {
        let mut content = mine_picked.content().clone();
        content.font_sets.kept.insert(
            "by-file".to_owned(),
            format!(
                "name=by-file\nsource=outline:{}/Mine.ttf\n",
                folder.display()
            ),
        );
        content
            .text
            .push_str(&format!("[look Other]\nfont-name = {other}\n"));
        let shared = Document::new(document.name(), content, document.installed().clone());
        let made = t.with(&shared, |p| {
            p.pick("My-Look", &family(p, "Cascadia Code NF"), None)
                .unwrap()
        });
        let changed = after(&shared, &made);
        let active = &changed.content().active;
        assert_eq!(active.installs().count(), 1, "{other}");
        assert_eq!(active.get(&folder.join("Mine.ttf")), Some(Batch::Activate));
    }
}

/// The document of [`Test::document`] with its text changed: `from` in
/// place of `to`.
fn retexted(document: &Document, from: &str, to: &str) -> Document {
    let mut content = document.content().clone();
    assert!(content.text.contains(from), "{}", content.text);
    content.text = content.text.replace(from, to);
    Document::new(document.name(), content, document.installed().clone())
}

// A pick for the top level of vtium.conf sets its own font-name and size,
// which every look that names no font of its own draws; and the old font
// that the top level and those looks drew leaves with its activation and
// the set a pick made for it.
#[test]
fn a_pick_for_the_top_level_gives_vtium_conf_the_font() {
    let t = Test::new("top");
    let document = retexted(
        &t.document(false),
        "font-name = vtium-builtin\n[look My-Look]\nfont-name = old-set\n",
        "font-name = old-set\n[look My-Look]\n",
    );
    let made = t.with(&document, |p| {
        p.pick_top(&family(p, "Cascadia Code NF"), Some("14"))
            .unwrap_or_else(|e| panic!("{e}"))
    });
    assert_eq!(
        made.said,
        fontpick::words::looks_use("Cascadia Code NF", Some("14"))
    );
    let edits = edits(&made);
    assert_eq!(active(edits, None), [t.path("fonts/Old.ttf")]);
    let after = after(&document, &made);
    let text = after.text();
    assert!(
        text.starts_with("version = 1\nfont-name = cascadia-code-nf\n"),
        "{text}"
    );
    assert_eq!(
        vtium_settings::setting(text, "font-size").as_deref(),
        Some("14"),
        "{text}"
    );
    let my_look = vtium_config_core::look::look(text, "My-Look");
    assert_eq!(my_look.and_then(|l| l.font_set), None, "{text}");
    assert!(!after.content().font_sets.kept.contains_key("old-set"));
}

// A font-name names a font only where it names no font set: a reserved
// name, a set the draft keeps and a kbd console font each name a set, and
// a font's name names the font, whose pick a value written by hand gets.
#[test]
fn a_font_name_names_a_font_only_where_it_names_no_font_set() {
    let t = Test::new("named");
    put(&t.path("kbd/consolefonts/ter-v16n.psf"), "a console font\n");
    let document = retexted(
        &t.document(false),
        "[look My-Look]\nfont-name = old-set\n",
        "[look My-Look]\nfont-name = Cascadia Code NF\n",
    );
    t.with(&document, |p| {
        for set in ["vtium-builtin", "old-set", "ter-v16n"] {
            assert_eq!(p.named(set), None, "{set}");
        }
        assert!(matches!(
            p.named("Cascadia Code NF"),
            Some(Resolved::One(f)) if f.name == "Cascadia Code NF"
        ));
        assert_eq!(
            p.unpicked(),
            [(Some("My-Look".to_owned()), "Cascadia Code NF".to_owned())]
        );
        let made = p
            .pick_named(Some("My-Look"), "Cascadia Code NF")
            .unwrap_or_else(|| panic!("no pick"))
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            made.said,
            fontpick::words::look_uses("My-Look", "Cascadia Code NF", None)
        );
        assert_eq!(p.pick_named(None, "No Such Font"), None);
    });
}

// A family written into a built-in look's section belongs to that
// section. Opening the draft must leave a later choice in its copy alone.
#[test]
fn a_hand_written_font_name_resolves_in_its_own_section() {
    let t = Test::new("named-builtin");
    let document = retexted(
        &t.document(false),
        "[look My-Look]",
        "[look default]\nfont-name = Cascadia Code NF\n[look default-2]",
    );
    let made = t.with(&document, |p| {
        p.pick_named(Some("default"), "Cascadia Code NF")
            .unwrap()
            .unwrap()
    });
    let resolved = after(&document, &made);
    let copy = vtium_config_core::look::look(resolved.text(), "default-2").unwrap();
    assert_eq!(copy.font_set.as_deref(), Some("old-set"));
    t.with(&resolved, |p| assert!(p.unpicked().is_empty()));
}

// A name that more than one installed font carries gets no pick, and the
// refusal names each of them.
#[test]
fn a_font_name_that_more_than_one_font_carries_gets_no_pick() {
    let t = Test::new("several");
    let document = t.document(false);
    let twin = |path: &Path| {
        let name = path.file_name().and_then(|n| n.to_str());
        if matches!(name, Some("Plain.ttf" | "Old.ttf")) {
            vec!["Twin".to_owned()]
        } else {
            Vec::new()
        }
    };
    let refused = t.with_names(&document, &twin, |p| p.pick_named(None, "twin"));
    let Some(Err(why)) = refused else {
        panic!("{refused:?}");
    };
    assert!(
        why.starts_with("More than one installed font is named twin: "),
        "{why}"
    );
    assert!(why.contains("Plain") && why.contains("Old"), "{why}");
}

#[test]
fn a_manual_edit_keeps_the_generated_set_when_the_look_changes_font() {
    use vtium_config_core::fontset::change::Sets;
    let t = Test::new("keep-edited");
    let doc = t.document(false);
    let old = &doc.content().font_sets.kept["old-set"];
    let text = format!("{old}glyph-source-box=sprites\n");
    let edit = Sets::new(&doc, None).edit("old-set", &text).expect("edit");
    let doc = after(&doc, &edit);
    let next = t.with(&doc, |p| {
        p.pick("My-Look", &family(p, "Plain"), None).expect("pick")
    });
    let doc = after(&doc, &next);
    assert!(active(edits(&next), None).is_empty());
    assert!(
        doc.content()
            .font_sets
            .kept
            .get("old-set")
            .is_some_and(|s| s.contains("glyph-source-box=sprites"))
    );
}
