use super::*;

/// The kinds of value whose words [`answer`] offers, as the command
/// tree's arguments and options name them: the arms of `of_kind`.
const OFFERED: [&str; 13] = [
    "file",
    "dir",
    "key",
    "look",
    "display-group",
    "rule",
    "draft",
    "frit",
    "library-look",
    "library-display-group",
    "library-rule",
    "shell",
    "choice",
];

/// The kinds of value a person makes up, such as a new name, a number or
/// a rule's text, for which [`answer`] offers nothing.
const MADE_UP: [&str; 7] = [
    "text",
    "number",
    "new-name",
    "cell",
    "rule-text",
    "value",
    "history",
];

/// A store and an installed vtium.conf in a scratch directory of the
/// test's own: the draft `desk` is current and holds two looks, a head
/// and two rules, and the library holds a look of its own.
fn scratch(name: &str) -> (crate::scratch::Scratch, Sources) {
    let dir = crate::scratch::Scratch::new(name);
    let store = Store {
        config: dir.join("config"),
        state: dir.join("state"),
    };
    std::fs::create_dir_all(store.drafts_dir()).unwrap();
    std::fs::write(
        store.draft_path("desk").unwrap(),
        "version = 1\n[rules]\ndisplay * -> main\ninput * -> main\n\n[look alpha-look]\nfont-size = 11\n\n[look beta-look]\nfont-size = 14\n\n[display-group main]\nlook = alpha-look\n",
    )
    .unwrap();
    std::fs::write(store.draft_path("spare").unwrap(), "version = 1\n").unwrap();
    std::fs::write(store.config.join(crate::store::SETTINGS), "draft = desk\n").unwrap();
    std::fs::write(
        store.library_path(),
        "version = 1\n\n[look kept-look]\nfont-size = 20\n",
    )
    .unwrap();
    let frits = dir.join("fonts");
    std::fs::create_dir_all(frits.join("console")).unwrap();
    std::fs::write(frits.join("console/mono-set.vtfrit"), "").unwrap();
    let sources = Sources {
        store: Some(store),
        installed: dir.join("etc/vtium.conf"),
        frits: Some(frits),
    };
    (dir, sources)
}

/// The words `answer` offers for the typed words `line`, split at spaces,
/// with a trailing space giving an empty last word.
fn offered(line: &str, sources: &Sources) -> Vec<String> {
    let typed: Vec<String> = line.split(' ').map(str::to_owned).collect();
    match answer(&typed, sources) {
        Answer::Words(w) => w.into_iter().map(|c| c.word).collect(),
        other => vec![format!("{other:?}")],
    }
}

/// At the root, the top commands in the tree's order, `completion` among
/// them, and neither `complete` nor the other steps a person does not
/// type.
#[test]
fn the_root_offers_the_commands_a_person_types() {
    let (_dir, s) = scratch("complete-root");
    let words = offered("", &s);
    assert_eq!(words.first().map(String::as_str), Some("flow"));
    for w in ["library", "look", "tui", "completion"] {
        assert!(words.iter().any(|x| x == w), "{w} in {words:?}");
    }
    for w in ["complete", "apply", "activate-shipped"] {
        assert!(!words.iter().any(|x| x == w), "{w} in {words:?}");
    }
}

/// A path three words deep: `library take` offers the kinds, and
/// `library take look` the library's looks.
#[test]
fn a_three_level_path_reaches_its_leaf() {
    let (_dir, s) = scratch("complete-path");
    assert_eq!(
        offered("library take ", &s),
        ["look", "display-group", "rule"]
    );
    assert_eq!(offered("library take look ", &s), ["kept-look"]);
    assert_eq!(
        offered("help library take ", &s),
        ["look", "display-group", "rule"]
    );
}

/// A look's name comes from the current draft, after the command's words
/// and after an option whose value is a look.
#[test]
fn a_look_s_name_comes_from_the_current_draft() {
    let (_dir, s) = scratch("complete-look");
    assert_eq!(offered("look set ", &s), ["alpha-look", "beta-look"]);
    assert_eq!(
        offered("display-group set main --look ", &s),
        ["alpha-look", "beta-look"]
    );
    assert_eq!(offered("display-group rm ", &s), ["main"]);
    assert_eq!(offered("rule rm ", &s), ["1", "2"]);
    assert_eq!(offered("draft switch ", &s), ["desk", "spare"]);
    assert_eq!(
        offered("draft new --from ", &s),
        ["installed", "empty", "desk", "spare"]
    );
    assert_eq!(offered("look use ", &s), ["alpha-look", "beta-look"]);
    assert_eq!(offered("edit-frit ", &s), ["mono-set"]);
    assert_eq!(offered("completion ", &s), ["zsh", "bash", "fish"]);
    assert_eq!(
        offered("display-group set main --isolated ", &s),
        ["yes", "no"]
    );
}

/// The options read before the command take their value, so the command
/// after them still completes, and a value that names a path is the
/// shell's to complete.
#[test]
fn options_take_their_values_and_paths_go_to_the_shell() {
    let (_dir, s) = scratch("complete-options");
    let typed = |line: &str| -> Vec<String> { line.split(' ').map(str::to_owned).collect() };
    assert_eq!(answer(&typed("--configdir "), &s), Answer::Folder);
    assert_eq!(answer(&typed("check "), &s), Answer::File);
    assert_eq!(
        offered("report --save ", &s).first().map(String::as_str),
        Some("--save")
    );
    assert_eq!(
        offered("--configdir /x look set ", &s),
        ["alpha-look", "beta-look"]
    );
    let root = offered("--", &s);
    assert!(root.iter().any(|w| w == "--configdir"), "{root:?}");
    assert!(root.iter().any(|w| w == "--version"), "{root:?}");
    assert_eq!(offered("flow ", &s), ["--json", "--help"]);
    assert_eq!(offered("look set -- ", &s), ["alpha-look", "beta-look"]);
}

/// A setting's key comes from vtium-settings' key table, with the keys
/// `get` refuses left out.
#[test]
fn a_setting_s_key_comes_from_the_key_table() {
    let (_dir, s) = scratch("complete-key");
    let keys = offered("get ", &s);
    assert!(keys.iter().any(|k| k == "font-size"), "{keys:?}");
    assert!(keys.iter().any(|k| k == "policy"), "{keys:?}");
    for k in &keys {
        assert!(k == "policy" || crate::commands::conf_key(k).is_ok(), "{k}");
    }
}

/// With no draft in the store, the installed vtium.conf stands for it, and
/// nothing is written.
#[test]
fn the_installed_file_stands_for_a_draft_not_made_yet() {
    let (dir, mut s) = scratch("complete-installed");
    std::fs::remove_file(
        s.store
            .as_ref()
            .unwrap()
            .config
            .join(crate::store::SETTINGS),
    )
    .unwrap();
    std::fs::create_dir_all(dir.join("etc")).unwrap();
    std::fs::write(
        &s.installed,
        "version = 1\n[look shipped-look]\nfont-size = 9\n",
    )
    .unwrap();
    assert_eq!(offered("look rm ", &s), ["shipped-look"]);
    let drafts = s.store.as_ref().unwrap().drafts().unwrap();
    assert_eq!(drafts, ["desk", "spare"]);
    s.store = None;
    assert_eq!(offered("look rm ", &s), Vec::<String>::new());
}

/// A file that does not read gives no words: the settings, a draft, the
/// library or the drafts' folder each as a folder where a file belongs.
#[test]
fn a_file_that_does_not_read_gives_no_words() {
    let (_dir, s) = scratch("complete-unreadable");
    let store = s.store.clone().unwrap();
    let settings = store.config.join(crate::store::SETTINGS);
    std::fs::remove_file(&settings).unwrap();
    std::fs::create_dir(&settings).unwrap();
    assert_eq!(offered("look set ", &s), Vec::<String>::new());
    std::fs::remove_dir(&settings).unwrap();
    std::fs::write(&settings, "draft = desk\n").unwrap();
    let draft = store.draft_path("desk").unwrap();
    std::fs::remove_file(&draft).unwrap();
    std::fs::create_dir(&draft).unwrap();
    assert_eq!(offered("look set ", &s), Vec::<String>::new());
    std::fs::remove_file(store.library_path()).unwrap();
    std::fs::create_dir(store.library_path()).unwrap();
    assert_eq!(offered("library take look ", &s), Vec::<String>::new());
}

/// Every kind of value the command tree names is one `answer` offers
/// words for, or one a person makes up, so a new kind cannot go
/// unanswered without this test failing.
#[test]
fn every_kind_the_tree_names_is_known() {
    for n in contract::commands() {
        let kinds = n
            .args
            .iter()
            .map(|a| a.kind)
            .chain(n.options.iter().map(|o| o.kind).filter(|k| *k != "-"));
        for k in kinds {
            assert!(
                OFFERED.contains(&k) || MADE_UP.contains(&k),
                "{} names the kind {k}",
                n.id
            );
        }
    }
}

/// `answer`'s lines: a word with what it means after a tab, a word alone,
/// and a word that holds a tab left out.
#[test]
fn the_answer_is_one_word_a_line() {
    let a = Answer::Words(vec![
        Candidate::new("flow", "show the flow"),
        Candidate::new("1", ""),
        Candidate::new("a\tb", "split"),
    ]);
    let mut out = Vec::new();
    a.write(&mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "flow\tshow the flow\n1\n");
    let mut out = Vec::new();
    Answer::Folder.write(&mut out).unwrap();
    assert_eq!(out, b":dir\n");
}

/// Each script names both names and the hidden command, and keeps none
/// of the template's placeholders; fish's registers each name on a line of its own.
#[test]
fn each_script_names_both_names() {
    for shell in Shell::ALL {
        let script = shell.script();
        for placeholder in ["@NAMES@", "@NAME@", "@COMPLETE@"] {
            assert!(!script.contains(placeholder), "{shell:?}");
        }
        assert!(script.contains(" complete -- "), "{shell:?}");
        for name in NAMES {
            assert!(script.contains(name), "{shell:?} lacks {name}");
        }
    }
    assert!(Shell::Fish.script().contains("complete -c vtcfg -f"));
    assert!(
        Shell::Zsh
            .script()
            .starts_with("#compdef vtium-config vtcfg\n")
    );
    assert_eq!(Shell::from_words(&["fish".to_owned()]), Ok(Shell::Fish));
    assert!(Shell::from_words(&["tcsh".to_owned()]).is_err());
    assert!(Shell::from_words(&[]).is_err());
}
