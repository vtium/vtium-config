//! What saving a document changes, in the person's words, as Save's
//! review lists it and the top row counts it: one sentence for each
//! change to vtium.conf, such as "The look big uses mono at 24 pt." and
//! "Display group console uses big.", then one line that counts the
//! activations, such as "4 font activations", and one that counts the
//! files Save installs, such as "1 font set".
//!
//! A look's font and size make one sentence, which names the font by the
//! family its font set draws the text in, as a `font:` source names it,
//! or else by the font set's own name. A display group's look makes one.
//! Each other key of a look or a display group, and each key at the top of
//! vtium.conf, makes one of its own, and a section of another kind, such
//! as `[rules]`, makes one that says the section changes. A section whose
//! lines change in a way no key's sentence names, as two `[rules]` lines
//! swapped, where the first rule that matches wins, or a key set twice
//! that loses a line, makes that sentence too. The lines of vtium.conf
//! themselves wait behind Save's Whole file.
//!
//! The files Save installs count on one line, and the font sets and color
//! schemes it removes on one of their own.
//!
//! References:
//! - The UI spec's rules on every screen, rule 20 (docs/design-notes/vtium-config/ui-spec/every-screen.md): a list shows what the person picks, and one line stands for the changes that follow from an action.
//! - The UI spec's Fonts and looks, "The screens" and decision 9 (docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md): Save's review in the person's words, and the top row's count of the changes the person made.

use super::Review;
use super::words;
use crate::batch::Change;
use crate::drafts::FritEdit;

/// What saving changes, in the person's words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Told {
    /// One sentence for each change to vtium.conf, in the file's order.
    pub changes: Vec<String>,
    /// The lines that count what follows from those changes: the
    /// activations and deactivations of each kind of resource, then the
    /// files Save installs. None where nothing follows.
    pub counts: Vec<String>,
}

impl Told {
    /// Every line: the changes, then the counts.
    pub fn lines(&self) -> Vec<String> {
        self.changes.iter().chain(&self.counts).cloned().collect()
    }
}

/// What saving changes from `installed`'s vtium.conf to `text`, with
/// `review`'s files and activations, in words. `font_of` names the font a
/// font set draws its text in, `None` where the set names no family.
pub fn told(
    installed: &str,
    text: &str,
    review: &Review,
    font_of: &dyn Fn(&str) -> Option<String>,
) -> Told {
    let before = sections(installed);
    let after = sections(text);
    let mut changes = Vec::new();
    for section in &after {
        let old = before.iter().find(|s| s.name == section.name);
        changes.extend(section_changes(old, Some(section), &after, font_of));
    }
    for section in &before {
        if !after.iter().any(|s| s.name == section.name) {
            changes.extend(section_changes(Some(section), None, &after, font_of));
        }
    }
    Told {
        changes,
        counts: counts(review),
    }
}

/// The most sentences a step's name holds ([`step_name`]): a change that
/// says more is named as it was made.
const STEP_SENTENCES: usize = 3;

/// The name of a step that changes vtium.conf from `before` to `after`,
/// in the words of Save's review: the sentences [`told`] gives the change,
/// one after another, such as "The look big uses mono at 24 pt.". Undo,
/// Redo, the File menu and the question before quitting then name the
/// change as the review does, with no key of vtium.conf. A new look's
/// name says first that it is new, "The look big is new.", in place of
/// the review's sentence of the font it takes from the top of vtium.conf.
/// `None` where the sentences would not name the step well, and the step
/// keeps the name it was made with: where the change touches a section
/// other than a look or a display group, or lines that no key's sentence
/// names, such as the rules; where it removes a section and adds one, as
/// a rename does; or where it says more than three sentences. `font_of`
/// names the font a font set draws its text in, as for [`told`].
///
/// References:
/// - The UI spec's rules on every screen, rule 20 (docs/design-notes/vtium-config/ui-spec/every-screen.md): a change is named in the person's words.
pub fn step_name(
    before: &str,
    after: &str,
    font_of: &dyn Fn(&str) -> Option<String>,
) -> Option<String> {
    let old = sections(before);
    let new = sections(after);
    let named = |s: &Section| s.name.clone();
    let added = new.iter().any(|s| !old.iter().any(|o| o.name == s.name));
    let removed = old.iter().any(|s| !new.iter().any(|n| n.name == s.name));
    if added && removed {
        return None;
    }
    let mut out = Vec::new();
    let changed = |name: &Option<String>| {
        let lines = |all: &[Section]| {
            all.iter()
                .find(|s| s.name == *name)
                .map(|s| s.lines.clone())
        };
        lines(&old) != lines(&new)
    };
    let mut names: Vec<Option<String>> = new.iter().map(named).collect();
    names.extend(
        old.iter()
            .map(named)
            .filter(|n| !new.iter().any(|s| s.name == *n)),
    );
    for name in names.iter().filter(|n| changed(n)) {
        let kind = name.as_deref().map(|n| n.split(' ').next().unwrap_or(n));
        if !matches!(kind, None | Some("look" | "display-group")) {
            return None;
        }
        let (was, now) = (
            old.iter().find(|s| s.name == *name),
            new.iter().find(|s| s.name == *name),
        );
        let mut sentences = section_changes(was, now, &new, font_of);
        // a new look is new before anything else: the review's sentence of
        // the font it takes from the top of vtium.conf would read as a
        // change of a look the person had
        if let (None, Some(look), Some("look")) = (was, now, kind) {
            let item = name
                .as_deref()
                .and_then(|n| n.split_once(' '))
                .map_or("", |(_, i)| i);
            if !look
                .lines
                .iter()
                .any(|(k, _)| FONT_KEYS.contains(&k.as_str()))
                && !sentences.is_empty()
            {
                sentences.remove(0);
            }
            sentences.insert(0, words::look_new(item));
        }
        let unnamed = |s: &String| match name {
            Some(n) => *s == words::section_changed(n),
            None => s == words::TOP_CHANGED,
        };
        if sentences.iter().any(unnamed) {
            return None;
        }
        out.extend(sentences);
    }
    (!out.is_empty() && out.len() <= STEP_SENTENCES).then(|| out.join(" "))
}

/// The lines that count what follows from the changes: for each kind of
/// resource, its activations and its deactivations, then one line for
/// the files Save installs.
fn counts(review: &Review) -> Vec<String> {
    let mut out = activations(review);
    out.extend(files(review));
    out
}

/// The lines that count the activations and deactivations of `review`,
/// one for each kind of resource and way, such as "4 font activations",
/// as Save's review and `vtium-config diff` give them.
pub fn activations(review: &Review) -> Vec<String> {
    let mut out = Vec::new();
    for group in review.activations() {
        let on = group
            .changes
            .iter()
            .filter(|(_, c)| *c == Change::Activate)
            .count();
        let off = group.changes.len() - on;
        if on > 0 {
            out.push(words::activations(on, group.kind.words()));
        }
        if off > 0 {
            out.push(words::deactivations(off, group.kind.words()));
        }
    }
    out
}

/// What follows from the changes, after the activations and
/// deactivations of [`activations`]: one line for the files Save installs,
/// and one for those it removes.
fn files(review: &Review) -> Vec<String> {
    let mut out = Vec::new();
    let removed = |files: &[(String, FritEdit)]| {
        files
            .iter()
            .filter(|(_, edit)| *edit == FritEdit::Remove)
            .count()
    };
    let (sets_gone, schemes_gone) = (removed(&review.font_sets), removed(&review.schemes));
    let installed = [
        count(review.font_sets.len() - sets_gone, words::font_sets),
        count(review.schemes.len() - schemes_gone, words::schemes),
        count(review.installs.len(), words::system_fonts),
    ];
    let gone = [
        count(sets_gone, words::font_sets),
        count(schemes_gone, words::schemes),
    ];
    if let Some(line) = one_line(&installed) {
        out.push(line);
    }
    if let Some(line) = one_line(&gone) {
        out.push(words::removes(&line));
    }
    out
}

/// `n` files in the words `say` gives them, `None` for none.
fn count(n: usize, say: fn(usize) -> String) -> Option<String> {
    (n > 0).then(|| say(n))
}

/// The counts of `parts` that are some, on one line; `None` where none
/// is.
fn one_line(parts: &[Option<String>]) -> Option<String> {
    let parts: Vec<&str> = parts.iter().flatten().map(String::as_str).collect();
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// One section of vtium.conf, `None` for the lines before the first: its
/// name as its header gives it, such as `look big`, and its lines, each a
/// key and its value, or a whole line that has no `=` with no value.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Section {
    name: Option<String>,
    lines: Vec<(String, Option<String>)>,
}

impl Section {
    /// The value of `key`, where the section sets it.
    fn get(&self, key: &str) -> Option<&str> {
        self.lines
            .iter()
            .find(|(k, _)| k == key)
            .and_then(|(_, v)| v.as_deref())
    }
}

/// `text`'s sections in order, with no blank line and no comment.
fn sections(text: &str) -> Vec<Section> {
    let mut out = vec![Section {
        name: None,
        lines: Vec::new(),
    }];
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            out.push(Section {
                name: Some(name.split_whitespace().collect::<Vec<_>>().join(" ")),
                lines: Vec::new(),
            });
            continue;
        }
        let entry = match line.split_once('=') {
            Some((k, v)) => (k.trim().to_owned(), Some(v.trim().to_owned())),
            None => (line.to_owned(), None),
        };
        if let Some(section) = out.last_mut() {
            section.lines.push(entry);
        }
    }
    out
}

/// The keys of a look that its sentence of font and size says.
const FONT_KEYS: [&str; 2] = ["font-name", "font-size"];

/// The sentences of one section that is `old` before and `new` after,
/// either absent where the section is new or removed. `all` is every
/// section after, whose top lines a look takes its font and size from
/// where it sets none.
fn section_changes(
    old: Option<&Section>,
    new: Option<&Section>,
    all: &[Section],
    font_of: &dyn Fn(&str) -> Option<String>,
) -> Vec<String> {
    let keys = changed_keys(old, new);
    // lines whose keys and values both sides hold, in another order or
    // with a key set twice: the first rule that matches wins, so the
    // order is a change, though no key's sentence names it
    if let (Some(old), Some(new), true) = (old, new, keys.is_empty()) {
        return match (&new.name, old.lines == new.lines) {
            (_, true) => Vec::new(),
            (Some(name), false) => vec![words::section_changed(name)],
            (None, false) => vec![words::TOP_CHANGED.to_owned()],
        };
    }
    let Some(name) = new.or(old).and_then(|s| s.name.clone()) else {
        return top_changes(keys);
    };
    let (kind, item) = name.split_once(' ').unwrap_or((name.as_str(), ""));
    match (kind, new) {
        ("look", None) => vec![words::look_removed(item)],
        ("display-group", None) => vec![words::group_removed(item)],
        ("look", Some(new)) => {
            let mut out = Vec::new();
            let font_changed = keys.iter().any(|(k, _)| FONT_KEYS.contains(&k.as_str()));
            if font_changed || (old.is_none() && keys.is_empty()) {
                out.push(look_font(item, new, all, font_of));
            }
            for (key, value) in keys
                .iter()
                .filter(|(k, _)| !FONT_KEYS.contains(&k.as_str()))
            {
                out.push(match (key.as_str(), value) {
                    ("palette", Some(v)) => words::look_scheme(item, v),
                    (key, Some(v)) if v.is_empty() => words::look_flag(item, key),
                    (key, Some(v)) => words::look_sets(item, key, v),
                    (key, None) => words::look_unsets(item, key),
                });
            }
            out
        }
        ("display-group", Some(_)) => {
            let mut out = Vec::new();
            if old.is_none() {
                out.push(words::group_new(item));
            }
            for (key, value) in &keys {
                // a new group's own lines, such as its VT, come with it
                if old.is_none() && key != "look" {
                    continue;
                }
                out.push(match (key.as_str(), value) {
                    ("look", Some(v)) => words::group_uses(item, v),
                    (key, Some(v)) if v.is_empty() => words::group_flag(item, key),
                    (key, Some(v)) => words::group_sets(item, key, v),
                    (key, None) => words::group_unsets(item, key),
                });
            }
            out
        }
        _ => vec![words::section_changed(&name)],
    }
}

/// The sentences of the lines before the first section: one for each key
/// of `keys`, those that change.
fn top_changes(keys: Vec<(String, Option<String>)>) -> Vec<String> {
    keys.into_iter()
        .map(|(key, value)| match value {
            Some(v) if v.is_empty() => words::setting_on(&key),
            Some(v) => words::setting_is(&key, &v),
            None => words::setting_removed(&key),
        })
        .collect()
}

/// Each key that differs from `old` to `new`, in `new`'s order, with its
/// new value, then each key that `new` no longer sets, with `None`. A
/// line with no `=` counts as a key that it sets to nothing.
fn changed_keys(old: Option<&Section>, new: Option<&Section>) -> Vec<(String, Option<String>)> {
    let empty = Vec::new();
    let old_lines = old.map_or(&empty, |s| &s.lines);
    let new_lines = new.map_or(&empty, |s| &s.lines);
    let mut out: Vec<(String, Option<String>)> = Vec::new();
    for (key, value) in new_lines {
        if !old_lines.iter().any(|(k, v)| k == key && v == value) {
            out.push((key.clone(), Some(value.clone().unwrap_or_default())));
        }
    }
    for (key, _) in old_lines {
        if !new_lines.iter().any(|(k, _)| k == key) {
            out.push((key.clone(), None));
        }
    }
    out
}

/// The sentence of the look `look`'s font and size, as `section` sets
/// them, or the top of vtium.conf where the look sets none.
fn look_font(
    look: &str,
    section: &Section,
    all: &[Section],
    font_of: &dyn Fn(&str) -> Option<String>,
) -> String {
    let top = all.iter().find(|s| s.name.is_none());
    let value = |key: &str| {
        section
            .get(key)
            .or_else(|| top.and_then(|t| t.get(key)))
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
    };
    let font = value("font-name").map(|set| font_of(&set).unwrap_or(set));
    match (font, value("font-size")) {
        (Some(font), Some(size)) => words::look_uses_at(look, &font, &size),
        (Some(font), None) => words::look_uses(look, &font),
        (None, Some(size)) => words::look_at(look, &size),
        (None, None) => words::look_new(look),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn none(_: &str) -> Option<String> {
        None
    }

    const INSTALLED: &str = "version = 1\nfont-name = vtium-builtin\n[display-group console]\nvt = 5\n[rules]\ndisplay connector:x -> console\n";

    // a step is named in the review's words where they name it: a key of
    // a look or of a display group, or a setting at the top
    #[test]
    fn a_step_is_named_in_the_review_s_words() {
        let before = "version = 1\n[look big]\nfont-name = mono\n";
        let after = "version = 1\n[look big]\nfont-name = mono\nfont-size = 24\npalette = vga\n";
        assert_eq!(
            step_name(before, after, &none).as_deref(),
            Some("The look big uses mono at 24 pt. The look big uses the color scheme vga.")
        );
        let after = "version = 1\nmouse\n[look big]\nfont-name = mono\n";
        assert_eq!(
            step_name(before, after, &none).as_deref(),
            Some("The setting mouse is on.")
        );
        let after =
            "version = 1\n[look big]\nfont-name = mono\n[display-group console]\nlook = big\n";
        assert_eq!(
            step_name(before, after, &none).as_deref(),
            Some("Display group console is new. Display group console uses big.")
        );
    }

    // where the review's words would not name a step well, it keeps the
    // name it was made with
    #[test]
    fn a_rename_a_rule_and_a_long_change_keep_their_own_names() {
        let before = "version = 1\n[look big]\nfont-name = mono\n[rules]\ndisplay * -> a\n";
        let renamed = "version = 1\n[look large]\nfont-name = mono\n[rules]\ndisplay * -> a\n";
        assert_eq!(step_name(before, renamed, &none), None);
        let ruled = "version = 1\n[look big]\nfont-name = mono\n[rules]\ndisplay * -> b\n";
        assert_eq!(step_name(before, ruled, &none), None);
        let long = "version = 1\nmouse\nfont-size = 9\nblink\ndpi = 96\n[look big]\nfont-name = mono\n[rules]\ndisplay * -> a\n";
        assert_eq!(step_name(before, long, &none), None);
        assert_eq!(step_name(before, before, &none), None);
    }

    #[test]
    fn a_new_look_and_its_use_are_two_sentences() {
        let text = "version = 1\nfont-name = vtium-builtin\n[look big]\nfont-name = mono\nfont-size = 24\npalette = vga\n[display-group console]\nvt = 5\nlook = big\n[rules]\ndisplay connector:x -> console\n";
        let told = told(INSTALLED, text, &Review::default(), &none);
        assert_eq!(
            told.changes,
            [
                "The look big uses mono at 24 pt.",
                "The look big uses the color scheme vga.",
                "Display group console uses big.",
            ]
        );
        assert!(told.counts.is_empty());
    }

    #[test]
    fn a_look_s_font_is_named_by_the_family_its_set_draws() {
        let text = "version = 1\nfont-name = vtium-builtin\n[look My-Look]\nfont-name = cascadia-code-nf\nfont-size = 14\n";
        let font_of =
            |set: &str| (set == "cascadia-code-nf").then(|| "Cascadia Code NF".to_owned());
        let told = told(
            "version = 1\nfont-name = vtium-builtin\n",
            text,
            &Review::default(),
            &font_of,
        );
        assert_eq!(
            told.changes,
            ["The look My-Look uses Cascadia Code NF at 14 pt."]
        );
    }

    #[test]
    fn a_size_alone_names_the_font_the_look_already_has() {
        let installed = "font-name = mono\n[look big]\nfont-size = 12\n";
        let text = "font-name = mono\n[look big]\nfont-size = 24\n";
        let told = told(installed, text, &Review::default(), &none);
        assert_eq!(told.changes, ["The look big uses mono at 24 pt."]);
    }

    #[test]
    fn keys_at_the_top_removals_and_other_sections_each_say_so() {
        let installed = "font-size = 30\nmouse = on\n[look plain]\npalette = legacy\n[look old]\nfont-name = mono\n[rules]\na -> b\n";
        let text = "mouse = off\n[look plain]\n[rules]\na -> c\n";
        let told = told(installed, text, &Review::default(), &none);
        assert_eq!(
            told.changes,
            [
                "The setting mouse is off.",
                "The setting font-size goes back to its default.",
                "The look plain no longer sets palette.",
                "The section [rules] changes.",
                "The look old is removed.",
            ]
        );
    }

    /// A change that no sentence of a key names, such as two `[rules]`
    /// lines swapped, where the first rule that matches wins, or a key
    /// set twice that loses one of its lines, still says its section
    /// changes.
    #[test]
    fn an_order_or_a_line_no_key_names_says_its_section_changes() {
        let installed = "font-size = 12\nfont-size = 14\n[look big]\nfont-name = mono\nfont-name = vga\n[display-group console]\nvt = 5\n[rules]\ndisplay a -> console\ndisplay * -> off\n";
        let text = "font-size = 14\n[look big]\nfont-name = vga\n[display-group console]\nvt = 5\n[rules]\ndisplay * -> off\ndisplay a -> console\n";
        let told = told(installed, text, &Review::default(), &none);
        assert_eq!(
            told.changes,
            [
                words::TOP_CHANGED.to_owned(),
                words::section_changed("look big"),
                words::section_changed("rules"),
            ]
        );
    }

    /// The font sets and color schemes that Save removes count on a line
    /// of their own, after the files it installs.
    #[test]
    fn the_files_removed_count_on_a_line_of_their_own() {
        let review = Review {
            font_sets: vec![
                ("cascadia-code-nf".to_owned(), FritEdit::Add),
                ("old".to_owned(), FritEdit::Remove),
            ],
            schemes: vec![("dusk".to_owned(), FritEdit::Remove)],
            ..Review::default()
        };
        let told = told(INSTALLED, INSTALLED, &review, &none);
        assert_eq!(
            told.counts,
            ["1 font set", "Removes 1 font set, 1 color scheme"]
        );
    }

    #[test]
    fn the_activations_and_the_files_each_count_on_one_line() {
        let review = Review {
            font_sets: vec![("cascadia-code-nf".to_owned(), FritEdit::Add)],
            active: vec![
                (PathBuf::from("/usr/share/fonts/a.ttf"), Change::Activate),
                (PathBuf::from("/usr/share/fonts/b.ttf"), Change::Activate),
                (PathBuf::from("/usr/share/fonts/c.ttf"), Change::Activate),
                (PathBuf::from("/usr/share/fonts/d.ttf"), Change::Activate),
                (PathBuf::from("/usr/share/fonts/e.ttf"), Change::Deactivate),
            ],
            ..Review::default()
        };
        let told = told(INSTALLED, INSTALLED, &review, &none);
        assert!(told.changes.is_empty());
        assert_eq!(
            told.counts,
            ["4 font activations", "1 font deactivation", "1 font set"]
        );
    }
}
