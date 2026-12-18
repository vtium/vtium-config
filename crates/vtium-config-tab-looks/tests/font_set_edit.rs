//! Edit, Copy and Rename on the Looks tab's font sets, and the font the
//! Fonts tab hands the tab: the form filled in with a set's roles and
//! written back as one change, a set that ships with vtium copied rather
//! than changed, a rename that the looks naming the set follow, every
//! catalog set read into the form and written again with each of its
//! sources, and a proportional face offered for the text font.
//!
//! References:
//! - ADR-1403 D11, its note of 2026-11-29: Edit, Copy and Rename on a font set, and the Fonts tab's Add to a font set.
//! - ADR-1205 D6, its note of 2026-11-29: a proportional face in the text role.

mod common;

use common::{act, apply, go_to, one_change, rows_of, screen, type_in};
use vtium_config_core::document::{Edit, FontSetEdit};
use vtium_config_core::fixture;
use vtium_config_core::fontset::{self, SetRole, ToFontSet};
use vtium_config_core::ui::{Action, Carries, Change as UiChange, Command, Request, Shared};
use vtium_config_tab_looks::Looks;
use vtium_config_tab_looks::forms::new_frit::{self, Field, Value};
use vtium_config_tab_looks::forms::{set_name, set_read, words};
use vtium_config_tab_looks::list::{self, Item};
use vtium_config_widgets::tab::Tab;

/// The message lines `commands` put on the message line.
fn said(commands: &[Command]) -> Vec<String> {
    commands
        .iter()
        .filter_map(|c| match c {
            Command::Change(UiChange::Say(m)) => Some(m.line.clone()),
            _ => None,
        })
        .collect()
}

/// The tab drawn at 100×30, with the font set `name` highlighted.
fn on_set(shared: &Shared, name: &str) -> Looks {
    let mut tab = Looks::new(true);
    screen(&tab, shared, 100, 30, true);
    go_to(&mut tab, shared, |i| *i == Item::FontSet(name.to_owned()));
    tab
}

/// Each `source=` and `layer=` line of `text`, in order.
fn sources(text: &str) -> Vec<String> {
    text.lines()
        .map(|l| l.split('#').next().unwrap_or_default().trim())
        .filter(|l| l.starts_with("source=") || l.starts_with("layer="))
        .map(str::to_owned)
        .collect()
}

/// The font set text the one change of `commands` keeps for `name`.
fn kept(commands: &[Command], name: &str) -> String {
    fn find(edit: &Edit, name: &str) -> Option<String> {
        match edit {
            Edit::FontSet {
                frit,
                edit: FontSetEdit::Keep(text),
            } if frit == name => Some(text.clone()),
            Edit::All(edits) => edits.iter().find_map(|e| find(e, name)),
            _ => None,
        }
    }
    find(&one_change(commands).edit, name).unwrap_or_else(|| panic!("no text kept for {name}"))
}

/// The form on a font set that Edit opens says which looks use the set,
/// under its title, so the reach of the edit shows before Enter keeps it,
/// at 100×30 and at 80×25.
#[test]
fn edit_s_form_says_which_looks_use_the_set() {
    let shared = fixture::padnoir::shared();
    let mut tab = on_set(&shared, "proof");
    act(&mut tab, &shared, set_name::EDIT);
    assert_eq!(tab.node(), "looks.new-frit");
    // on the screen map's machine, the look big uses proof
    let line = words::used_by_set(false, &["big".to_owned()]);
    assert_eq!(line, "Used by 1 look: big.");
    for (w, h) in [(100, 30), (80, 25)] {
        let rows = rows_of(&screen(&tab, &shared, w, h, true));
        assert!(
            rows.iter().any(|r| r.contains(&line)),
            "{w}×{h}:\n{}",
            rows.join("\n")
        );
    }
}

/// A set that only vtium.conf's top level names is in use too, and the
/// form says so, as the Rename pane names vtium.conf among what follows.
#[test]
fn edit_s_form_counts_the_top_level_font_name_as_a_use() {
    let mut shared = fixture::padnoir::shared();
    let done = shared.change(vtium_config_core::document::Change::new(
        "only the top level",
        Edit::Text("version = 1\nfont-name = proof\n".to_owned()),
    ));
    assert!(done.is_ok(), "{done:?}");
    let mut tab = on_set(&shared, "proof");
    // the set's detail beside the list says so too, on its line Used by
    let looks_words = vtium_config_tab_looks::words::looks;
    let detail = format!(
        "{:<10}{}",
        vtium_config_tab_looks::words::USED_BY,
        looks_words(&[vtium_config_tab_looks::words::user(None)])
    );
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true));
    assert!(
        rows.iter().any(|r| r.contains(&detail)),
        "{}",
        rows.join("\n")
    );
    act(&mut tab, &shared, set_name::EDIT);
    assert_eq!(tab.node(), "looks.new-frit");
    let line = words::used_by_set(true, &[]);
    let rows = rows_of(&screen(&tab, &shared, 100, 30, true));
    assert!(
        rows.iter().any(|r| r.contains(&line)),
        "{}",
        rows.join("\n")
    );
    assert!(
        !rows
            .iter()
            .any(|r| r.contains(&words::used_by_set(false, &[]))),
        "{}",
        rows.join("\n")
    );
}

#[test]
fn edit_opens_the_form_on_a_set_of_your_own_and_its_last_row_writes_it_back() {
    let mut shared = fixture::padnoir::shared();
    let mut tab = on_set(&shared, "proof");
    let made = act(&mut tab, &shared, set_name::EDIT);
    assert!(made.is_empty(), "{made:?}");
    screen(&tab, &shared, 100, 30, true);
    assert_eq!(tab.node(), "looks.new-frit");
    let form = tab.form().cloned().expect("the form");
    assert_eq!(form.editing.as_deref(), Some("proof"));
    assert!(form.frit.text.is_some(), "the text font is filled in");
    // the name stays: Enter on it says so, and opens no typing
    act(&mut tab, &shared, "end.layer.new-frit");
    act(&mut tab, &shared, "up.layer.new-frit");
    let made = act(&mut tab, &shared, "enter.layer.new-frit");
    assert_eq!(said(&made), [words::NAME_ON_EDIT]);
    assert_eq!(tab.node(), "looks.new-frit");
    // box drawing from the font, then the last row writes the set back
    act(&mut tab, &shared, "home.layer.new-frit");
    common::repeat(&mut tab, &shared, "down.layer.new-frit", Field::Box.row());
    act(&mut tab, &shared, "list.system-fonts");
    let frit = tab.form().map(|f| f.frit.clone()).unwrap_or_default();
    let c = new_frit::choices(&shared, Field::Box, &frit);
    let at = c
        .choices
        .iter()
        .position(|c| c.value == Value::Drawing(Some("font")))
        .expect("the font's own lines");
    act(&mut tab, &shared, "home.layer.list");
    for _ in 0..at {
        act(&mut tab, &shared, "down.layer.list");
    }
    act(&mut tab, &shared, "enter.layer.list");
    act(&mut tab, &shared, "end.layer.new-frit");
    let made = act(&mut tab, &shared, "enter.layer.new-frit");
    let change = one_change(&made).clone();
    assert_eq!(change.name, words::edited("proof"));
    let text = kept(&made, "proof");
    assert_eq!(sources(&text), ["source=font:JetBrains Mono"]);
    assert!(text.contains("glyph-source-box=font"), "{text}");
    assert!(text.contains("name=proof"), "{text}");
    assert!(tab.form().is_none());
    let before = shared.document().content().clone();
    apply(&mut shared, &made);
    assert_eq!(
        shared.document().content().font_sets.kept.get("proof"),
        Some(&text)
    );
    shared.undo();
    assert_eq!(shared.document().content(), &before, "Undo takes it back");
}

#[test]
fn edit_on_a_set_that_ships_with_vtium_fills_the_form_in_under_a_copy_s_name() {
    let shared = fixture::fresh::shared();
    let name = "cascadia-code";
    assert!(fontset::ships(&shared, name), "{name} is a catalog set");
    let mut tab = on_set(&shared, name);
    let made = act(&mut tab, &shared, set_name::EDIT);
    assert_eq!(said(&made), [words::edit_copies_set(name)]);
    let form = tab.form().cloned().expect("the form");
    assert_eq!(form.editing, None, "a shipped set is never edited in place");
    assert_eq!(form.frit.name, "cascadia-code-copy");
    let text = form.frit.text();
    assert_eq!(
        sources(&text),
        [
            "source=font:Cascadia Code",
            "layer=nerd-symbols",
            "layer=noto-emoji",
            "layer=unifont"
        ]
    );
    assert!(
        text.contains("license="),
        "the set's own lines stay: {text}"
    );
    // the layers take the roles their role= lines name
    assert!(form.frit.symbols.is_some() && form.frit.emoji.is_some());
    assert!(form.frit.fallback.is_some());
    // Rename refuses it, with the reason
    let made = act(&mut tab, &shared, "esc.layer");
    assert!(made.is_empty(), "{made:?}");
    let made = act(&mut tab, &shared, set_name::RENAME);
    assert_eq!(said(&made), [words::cannot_rename_shipped_set(name)]);
    assert!(tab.naming().is_none());
}

// The first frames come before the loop first reads the machine, and a
// set that ships with vtium is still copied, not changed, and still
// cannot be renamed
#[test]
fn before_the_first_read_a_set_that_ships_with_vtium_is_still_copied_and_kept_from_rename() {
    let shared = fixture::fresh::before_reads();
    assert!(shared.fonts.reads().is_none(), "nothing read yet");
    let name = "cascadia-code";
    assert!(fontset::ships(&shared, name), "{name} is a catalog set");
    let mut tab = on_set(&shared, name);
    let made = act(&mut tab, &shared, set_name::EDIT);
    assert_eq!(said(&made), [words::edit_copies_set(name)]);
    let form = tab.form().cloned().expect("the form");
    assert_eq!(form.editing, None, "a shipped set is never edited in place");
    act(&mut tab, &shared, "esc.layer");
    let made = act(&mut tab, &shared, set_name::RENAME);
    assert_eq!(said(&made), [words::cannot_rename_shipped_set(name)]);
    assert!(tab.naming().is_none());
}

#[test]
fn every_catalog_set_reads_into_the_form_and_writes_back_every_source() {
    let shared = fixture::fresh::shared();
    let sets = &shared.document().installed().frits;
    assert!(sets.len() >= 39);
    for (name, bytes) in sets {
        let text = String::from_utf8_lossy(bytes);
        let frit = set_read::read(&shared, name).unwrap_or_else(|| panic!("{name} reads"));
        assert_eq!(sources(&frit.text()), sources(&text), "{name}");
        assert!(frit.text.is_some(), "{name}");
        assert_eq!(
            frit.bold.is_some(),
            matches!(name.as_str(), "cullet-mono" | "terminus"),
            "{name}"
        );
        assert!(
            frit.italic.is_none() && frit.bold_italic.is_none(),
            "{name}"
        );
        assert_eq!(
            frit.symbols.is_some(),
            text.contains("layer=nerd-symbols"),
            "{name}"
        );
        assert_eq!(frit.emoji.is_some(), name != "terminus", "{name}");
        assert_eq!(frit.fallback.is_some(), name != "unifont-icons", "{name}");
        assert_eq!(
            frit.scripts.len(),
            usize::from(name.starts_with("noto-") && name != "noto-vietnamese"),
            "{name}"
        );
        let file = std::path::Path::new(name).with_extension("vtfrit");
        let again = vtium_font_helper::frit::Frit::parse(frit.text().as_bytes(), &file, name);
        assert!(again.is_ok(), "{name}: {again:?}");
    }
}

#[test]
fn copy_types_a_free_name_and_enter_makes_the_copy_as_one_change() {
    let mut shared = fixture::padnoir::shared();
    let mut tab = on_set(&shared, "proof");
    let made = act(&mut tab, &shared, set_name::COPY);
    assert_eq!(said(&made), [words::type_copy("proof")]);
    screen(&tab, &shared, 100, 30, true);
    assert_eq!(tab.node(), set_name::NODE);
    assert_eq!(tab.naming().map(|n| n.text.text()), Some("proof-copy"));
    // a taken name is refused and stays typed
    for _ in 0.."proof-copy".len() {
        act(&mut tab, &shared, "backspace.typing");
    }
    type_in(&mut tab, &shared, "char.typing", "tiny5");
    let made = act(&mut tab, &shared, "enter.typing");
    assert_eq!(said(&made), [words::set_taken("tiny5")]);
    assert_eq!(tab.node(), set_name::NODE);
    for _ in 0.."tiny5".len() {
        act(&mut tab, &shared, "backspace.typing");
    }
    type_in(&mut tab, &shared, "char.typing", "mine");
    let made = act(&mut tab, &shared, "enter.typing");
    assert_eq!(one_change(&made).name, words::set_copied("proof", "mine"));
    let text = kept(&made, "mine");
    assert!(text.starts_with("name=mine\n"), "{text}");
    assert_eq!(sources(&text), ["source=font:JetBrains Mono"]);
    apply(&mut shared, &made);
    screen(&tab, &shared, 100, 30, true);
    assert_eq!(
        tab.highlighted(&shared),
        Some(Item::FontSet("mine".to_owned()))
    );
}

/// Copy and Rename refuse a name a font set cannot have and a name
/// another font set has, and offer the refused name again, so the next
/// character typed replaces it whole (every screen rule 8).
#[test]
fn a_refused_copy_or_rename_name_is_offered_again_for_the_next_character_to_replace() {
    let shared = fixture::padnoir::shared();
    for row in [set_name::COPY, set_name::RENAME] {
        for (name, why) in [
            ("tiny5", words::set_taken("tiny5")),
            ("my set", words::BAD_NAME.to_owned()),
        ] {
            let mut tab = on_set(&shared, "proof");
            act(&mut tab, &shared, row);
            type_in(&mut tab, &shared, "char.typing", name);
            let made = act(&mut tab, &shared, "enter.typing");
            assert_eq!(said(&made), [why], "{row} {name}");
            assert_eq!(tab.node(), set_name::NODE, "{row} {name}");
            type_in(&mut tab, &shared, "char.typing", "x");
            assert_eq!(
                tab.naming().map(|n| n.text.text()),
                Some("x"),
                "{row} {name}"
            );
        }
    }
}

#[test]
fn rename_moves_the_looks_that_name_the_set_in_one_change() {
    let mut shared = fixture::padnoir::shared();
    let mut tab = on_set(&shared, "proof");
    let made = act(&mut tab, &shared, set_name::RENAME);
    assert_eq!(said(&made), [words::type_rename("proof")]);
    // the name typed replaces the set's own name whole
    type_in(&mut tab, &shared, "char.typing", "proofed");
    let made = act(&mut tab, &shared, "enter.typing");
    assert_eq!(
        one_change(&made).name,
        words::set_renamed("proof", "proofed")
    );
    let before = shared.document().content().clone();
    apply(&mut shared, &made);
    let sets = &shared.document().content().font_sets;
    assert!(sets.kept.contains_key("proofed"));
    assert!(
        sets.removed.contains("proof"),
        "the installed set goes at Save"
    );
    let look = list::look(shared.document().text(), "big").expect("the look big");
    assert_eq!(look.font_set.as_deref(), Some("proofed"));
    shared.undo();
    assert_eq!(
        shared.document().content(),
        &before,
        "Undo takes it all back"
    );
}

#[test]
fn edit_on_a_look_says_that_it_acts_on_a_font_set() {
    let shared = fixture::padnoir::shared();
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    go_to(
        &mut tab,
        &shared,
        |i| matches!(i, Item::Look(n) if vtium_config_tab_looks::list::builtin(n).is_none()),
    );
    let made = act(&mut tab, &shared, set_name::EDIT);
    assert_eq!(said(&made), [words::EDIT_ON_LOOK]);
    assert_eq!(tab.node(), "looks");
    // the bar names Copy and Rename, which act on the look, and not Edit
    let bar: Vec<&str> = tab.bar(&shared).iter().map(|r| r.id).collect();
    assert!(bar.contains(&set_name::COPY), "{bar:?}");
    assert!(bar.contains(&set_name::RENAME), "{bar:?}");
    assert!(!bar.contains(&set_name::EDIT), "{bar:?}");
    let tab = on_set(&shared, "proof");
    screen(&tab, &shared, 100, 30, true);
    let bar: Vec<&str> = tab.bar(&shared).iter().map(|r| r.id).collect();
    assert!(set_name::ROWS.iter().all(|r| bar.contains(r)), "{bar:?}");
}

#[test]
fn a_proportional_face_is_offered_for_the_text_font_and_says_so() {
    let shared = fixture::large::shared();
    let c = new_frit::choices(&shared, Field::Text, &new_frit::NewFrit::default());
    let proportional: Vec<_> = c
        .choices
        .iter()
        .filter(|c| matches!(&c.value, Value::Pick(p) if p.proportional))
        .collect();
    assert!(
        !proportional.is_empty(),
        "no proportional text font offered"
    );
    assert!(
        proportional
            .iter()
            .all(|c| c.note.ends_with("proportional")),
        "{proportional:?}"
    );
}

#[test]
fn a_font_handed_over_opens_the_form_at_its_role_with_the_font_chosen() {
    let shared = fixture::padnoir::shared();
    let path = shared
        .found
        .fonts
        .files()
        .iter()
        .find(|f| f.path().ends_with("DejaVuSansMono.ttf"))
        .map(|f| f.path().to_path_buf())
        .expect("DejaVu Sans Mono");
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    let hand = |set: Option<&str>, role| Action {
        row: "a.view.fonts",
        carries: Carries::FontSet(Box::new(ToFontSet {
            set: set.map(str::to_owned),
            role,
            path: path.clone(),
        })),
    };
    let made = tab.update(&shared, hand(None, SetRole::Text));
    assert!(made.is_empty(), "{made:?}");
    let form = tab.form().cloned().expect("the form");
    assert_eq!(form.editing, None);
    assert_eq!(form.field(), Some(Field::Text));
    let text = form.frit.text.expect("the text font chosen");
    assert!(text.shown.contains("DejaVu Sans Mono"), "{text:?}");
    assert!(
        text.lines.first().is_some_and(|l| l.starts_with("source=")),
        "{text:?}"
    );
    // into an existing set of your own, at the fallback, once Esc and the
    // yes to its question have closed the form that holds the first font
    throw_away(&mut tab, &shared);
    let made = tab.update(&shared, hand(Some("tiny5"), SetRole::Fallback));
    assert!(made.is_empty(), "{made:?}");
    let form = tab.form().cloned().expect("the form");
    assert_eq!(form.editing.as_deref(), Some("tiny5"));
    assert_eq!(form.field(), Some(Field::Fallback));
    assert!(form.frit.fallback.is_some());
    assert!(
        sources(&form.frit.text()).len() == 2,
        "{}",
        form.frit.text()
    );
}

/// Esc on the form that holds changes, and the yes to the question it
/// asks before it throws them away.
fn throw_away(tab: &mut Looks, shared: &Shared) {
    let made = act(tab, shared, "esc.layer");
    let [Command::Request(Request::Ask { then, .. })] = made.as_slice() else {
        panic!("Esc asks nothing: {made:?}");
    };
    let yes = tab.update(shared, then.clone());
    assert!(yes.is_empty(), "{yes:?}");
}

/// The DejaVu Sans Mono file of the screen map's machine.
fn dejavu(shared: &Shared) -> std::path::PathBuf {
    shared
        .found
        .fonts
        .files()
        .iter()
        .find(|f| f.path().ends_with("DejaVuSansMono.ttf"))
        .map(|f| f.path().to_path_buf())
        .expect("DejaVu Sans Mono")
}

/// A font handed over while the form holds changes never drops them: a
/// font for the set the form edits in place goes into the form beside
/// them, and a font for another set leaves the form as it is, and the
/// message line says why. Once Esc has dropped the changes, the font goes
/// over.
#[test]
fn a_font_handed_over_never_drops_the_changes_the_open_form_holds() {
    let shared = fixture::padnoir::shared();
    let path = dejavu(&shared);
    let mut tab = Looks::new(true);
    screen(&tab, &shared, 100, 30, true);
    let hand = |set: Option<&str>, role| Action {
        row: "a.view.fonts",
        carries: Carries::FontSet(Box::new(ToFontSet {
            set: set.map(str::to_owned),
            role,
            path: path.clone(),
        })),
    };
    // a new font set's form, its text font chosen
    assert!(tab.update(&shared, hand(None, SetRole::Text)).is_empty());
    // a font for another new set leaves the form as it is
    let made = tab.update(&shared, hand(None, SetRole::Fallback));
    assert_eq!(said(&made), [words::FORM_HOLDS_CHANGES]);
    let form = tab.form().cloned().expect("the form");
    assert!(form.frit.text.is_some(), "the text font is dropped");
    assert!(form.frit.fallback.is_none(), "the font went into the form");
    // so does a font for a set of your own
    let made = tab.update(&shared, hand(Some("tiny5"), SetRole::Fallback));
    assert_eq!(said(&made), [words::FORM_HOLDS_CHANGES]);
    assert_eq!(tab.form().map(|f| f.editing.clone()), Some(None));
    // Esc and the yes to its question drop the changes, and the font
    // then goes over
    throw_away(&mut tab, &shared);
    assert!(tab.form().is_none());
    assert!(
        tab.update(&shared, hand(Some("tiny5"), SetRole::Fallback))
            .is_empty()
    );
    let form = tab.form().cloned().expect("the form");
    assert_eq!(form.editing.as_deref(), Some("tiny5"));
    assert!(form.frit.fallback.is_some());
    // a font for the set the form edits goes in beside its changes
    let made = tab.update(&shared, hand(Some("tiny5"), SetRole::Text));
    assert!(made.is_empty(), "{made:?}");
    let form = tab.form().cloned().expect("the form");
    assert_eq!(form.editing.as_deref(), Some("tiny5"));
    assert_eq!(form.field(), Some(Field::Text));
    assert!(form.frit.fallback.is_some(), "the fallback is dropped");
    let text = form.frit.text.expect("the text font chosen");
    assert!(text.shown.contains("DejaVu Sans Mono"), "{text:?}");
}

/// Enter on the last row of the form on a set of your own, with nothing
/// changed, closes the form and writes nothing, so the set keeps its
/// comments and the order of its sources.
#[test]
fn keeping_an_unchanged_set_writes_nothing() {
    let shared = fixture::padnoir::shared();
    let mut tab = on_set(&shared, "tiny5");
    act(&mut tab, &shared, set_name::EDIT);
    assert_eq!(tab.form().and_then(|f| f.editing.as_deref()), Some("tiny5"));
    act(&mut tab, &shared, "end.layer.new-frit");
    let made = act(&mut tab, &shared, "enter.layer.new-frit");
    assert_eq!(
        said(&made),
        [fontset::words::unchanged("tiny5")],
        "{made:?}"
    );
    assert!(
        !made
            .iter()
            .any(|c| matches!(c, Command::Change(UiChange::Document(_)))),
        "{made:?}"
    );
    assert!(tab.form().is_none(), "the form stays open");
}

#[test]
fn a_shipped_family_offers_only_its_active_styles_for_the_copy() {
    use vtium_config_core::batch::Change as Batch;
    use vtium_config_core::document::Change;

    let mut shared = fixture::fresh::shared();
    let name = "jetbrains-mono";
    let mut tab = on_set(&shared, name);
    act(&mut tab, &shared, set_name::EDIT);
    assert!(tab.form().unwrap().frit.bold.is_none());
    act(&mut tab, &shared, "esc.layer");
    for style in ["Regular", "Bold"] {
        shared
            .change(Change::new(
                "activate",
                Edit::Active {
                    path: format!("/usr/share/fonts/TTF/JetBrainsMono-{style}.ttf").into(),
                    change: Some(Batch::Activate),
                },
            ))
            .unwrap();
    }
    act(&mut tab, &shared, set_name::EDIT);
    let set = &tab.form().unwrap().frit;
    assert_eq!(set.bold.as_ref().unwrap().shown, "JetBrains Mono Bold");
    assert!(
        set.text()
            .contains("source=outline:/usr/share/fonts/TTF/JetBrainsMono-Bold.ttf\nstyle=bold\n")
    );
    assert!(set.italic.is_none() && set.bold_italic.is_none());
    assert!(set_read::read(&shared, name).unwrap().bold.is_none());
}
