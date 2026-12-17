//! The fixes table: for each kind of problem that the configuration's
//! check and the walk of the fonts in use report, the macro that resolves
//! it. `[f] Fix` plays a problem's macro in the open session, on the open
//! document, through the TUI's macro player.
//!
//! A fix is a macro in vtium-config-macro's format: keys, `Click`, `Type`
//! and `Expect At` steps that take the person to the place of the problem
//! and, where vtium-config can resolve the problem itself, make the
//! change, as one change that Undo takes back and Save makes real. A macro
//! never presses Save. A kind that vtium-config cannot resolve still has a
//! macro, which only goes to the place, and a line that says what to do
//! there. Each macro starts from a tab with nothing open over it, the
//! state the TUI is in once a fix closes what is open, and ends with an
//! `Expect At` at the screen it promises. A fix checks nothing else: its
//! test checks what it did.
//!
//! The macros are data, one `.vtmacro` file beside this module for each
//! kind. A macro that needs the problem's item, such as the look it names,
//! holds a placeholder in braces, `{look}`, `{font-set}` or `{key}`, inside
//! a quoted label or text. [`Fix::to_macro`] puts the item there. A fix of
//! one font goes to the Fonts tab, and where it names the font, the steps
//! of `highlight-font.vtmacro` follow, with the font in `{font}`, so the
//! font is highlighted there.
//!
//! [`Fix::of_finding`] sorts a line of `vtium check-config` into its
//! kind by the place the line names and its words, which come from
//! vtium-settings' messages. The fonts the walk judges have kinds of
//! their own.
//!
//! References:
//! - ADR-1403 D11, "Problems and their fixes": the table, `[f] Fix` on the Problems screen
//!   and where a problem shows, and a fix that only goes to the place.
//! - ADR-1208 D11: a fix plays as a macro in the open session, on the open
//!   document, and stops before Save.
//! - ADR-1205 D4, "Fonts a configuration uses but has not activated":
//!   Activate needed fonts, the automatic fix of fonts that are not active.
//! - ADR-1518 D1: a macro acts, and `Expect At` is its one check; a fix's
//!   test checks what the fix did.

use vtium_config_macro::{Macro, parse};

use crate::ui::shared::Finding;

pub mod command;
pub mod words;

/// Each kind of problem the Problems screen shows, and the screens that show
/// a problem in place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Fonts the configuration uses that are installed and trusted but not
    /// active, as the walk finds them or the check names one.
    FontsNotActive,
    /// A look's own fonts that are not active, as its card shows them.
    LookFontsNotActive,
    /// A font that fails the trust rule.
    FontFailsTrust,
    /// A font in the person's own fonts folder.
    FontOwnFolder,
    /// A font that a font set needs and that this machine lacks.
    FontMissing,
    /// A look that names a font set this machine lacks.
    LookFontSetMissing,
    /// A display group that names a look vtium.conf does not have.
    HeadLookMissing,
    /// A configuration that wires no complete route.
    NoRoute,
    /// A setting whose value vtium cannot take.
    BadSetting,
    /// Any other problem on a line of vtium.conf.
    ConfLine,
    /// A problem in a font set's own file.
    FontSetFile,
    /// A problem in a file that vtium-config does not edit.
    OtherFile,
}

/// The item a macro's placeholder stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Item {
    /// A look's name, `{look}`.
    Look,
    /// A font set's name, `{font-set}`.
    FontSet,
    /// A key of vtium.conf, `{key}`.
    Key,
    /// A font, by the name the Fonts tab lists it under, `{font}`, which
    /// a fix may leave out: the fix then goes to the Fonts tab alone.
    Font,
}

impl Item {
    /// The placeholder as a macro writes it.
    pub fn placeholder(self) -> &'static str {
        match self {
            Item::Look => "{look}",
            Item::FontSet => "{font-set}",
            Item::Key => "{key}",
            Item::Font => "{font}",
        }
    }
}

/// The steps that follow a fix's own where the fix names its font: they
/// highlight the font on the Fonts tab.
const HIGHLIGHT_FONT: &str = include_str!("highlight-font.vtmacro");

/// One row of the table: a kind of problem and its fix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub kind: Kind,
    /// The macro's file name beside this module, which names the fix in
    /// the player's messages.
    pub file: &'static str,
    /// The macro's text.
    pub text: &'static str,
    /// Whether the macro makes the change, rather than only going to the
    /// place.
    pub automatic: bool,
    /// The item the macro's placeholder needs, if any.
    pub item: Option<Item>,
    /// The line said once a macro that only goes to the place has played:
    /// what to do there. `None` for an automatic fix, whose action says
    /// what it did.
    pub then: Option<&'static str>,
}

impl Kind {
    /// Every kind, in the table's order.
    pub const ALL: [Kind; 12] = [
        Kind::FontsNotActive,
        Kind::LookFontsNotActive,
        Kind::FontFailsTrust,
        Kind::FontOwnFolder,
        Kind::FontMissing,
        Kind::LookFontSetMissing,
        Kind::HeadLookMissing,
        Kind::NoRoute,
        Kind::BadSetting,
        Kind::ConfLine,
        Kind::FontSetFile,
        Kind::OtherFile,
    ];

    /// The label of the key that plays the fix, as a problem's line shows
    /// it after `[f]`: what the fix does, in the person's words, so a fix
    /// that only goes to the problem's place says so.
    ///
    /// References:
    /// - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "The screens": a problem is one sentence and the key that fixes it.
    pub fn label(self) -> &'static str {
        match self {
            Kind::FontsNotActive | Kind::LookFontsNotActive => words::ACTIVATE_FONTS,
            Kind::FontFailsTrust | Kind::FontOwnFolder => words::GO_TO_FONT,
            Kind::FontMissing => words::EDIT_FONT_SET,
            Kind::LookFontSetMissing => words::GO_TO_LOOK,
            Kind::HeadLookMissing | Kind::NoRoute => words::GO_TO_FLOW,
            Kind::BadSetting => words::GO_TO_SETTING,
            Kind::ConfLine => words::SHOW_CONF,
            Kind::FontSetFile => words::GO_TO_FONT_SETS,
            Kind::OtherFile => words::SHOW_WHOLE,
        }
    }

    /// The label of `[f]` on the walk's line of `n` fonts the configuration
    /// uses that are not active, which names one font or several.
    pub fn activate_label(n: usize) -> &'static str {
        if n == 1 {
            words::ACTIVATE_FONT
        } else {
            words::ACTIVATE_FONTS
        }
    }

    /// The kind's row of the table.
    pub fn row(self) -> Row {
        let row = |file, text, automatic, item, then| Row {
            kind: self,
            file,
            text,
            automatic,
            item,
            then,
        };
        match self {
            Kind::FontsNotActive => row(
                "fonts-not-active.vtmacro",
                include_str!("fonts-not-active.vtmacro"),
                true,
                None,
                None,
            ),
            Kind::LookFontsNotActive => row(
                "look-fonts-not-active.vtmacro",
                include_str!("look-fonts-not-active.vtmacro"),
                true,
                Some(Item::Look),
                None,
            ),
            Kind::FontFailsTrust => row(
                "font-fails-trust.vtmacro",
                include_str!("font-fails-trust.vtmacro"),
                false,
                Some(Item::Font),
                Some(words::FAILS_TRUST),
            ),
            Kind::FontOwnFolder => row(
                "font-own-folder.vtmacro",
                include_str!("font-own-folder.vtmacro"),
                false,
                Some(Item::Font),
                Some(words::OWN_FOLDER),
            ),
            Kind::FontMissing => row(
                "font-missing.vtmacro",
                include_str!("font-missing.vtmacro"),
                false,
                Some(Item::FontSet),
                Some(words::FONT_MISSING),
            ),
            Kind::LookFontSetMissing => row(
                "look-font-set-missing.vtmacro",
                include_str!("look-font-set-missing.vtmacro"),
                false,
                Some(Item::Look),
                Some(words::FONT_SET_MISSING),
            ),
            Kind::HeadLookMissing => row(
                "head-look-missing.vtmacro",
                include_str!("head-look-missing.vtmacro"),
                false,
                None,
                Some(words::LOOK_MISSING),
            ),
            Kind::NoRoute => row(
                "no-route.vtmacro",
                include_str!("no-route.vtmacro"),
                false,
                None,
                Some(words::NO_ROUTE),
            ),
            Kind::BadSetting => row(
                "bad-setting.vtmacro",
                include_str!("bad-setting.vtmacro"),
                false,
                Some(Item::Key),
                Some(words::BAD_SETTING),
            ),
            Kind::ConfLine => row(
                "conf-line.vtmacro",
                include_str!("conf-line.vtmacro"),
                false,
                None,
                Some(words::CONF_LINE),
            ),
            Kind::FontSetFile => row(
                "font-set-file.vtmacro",
                include_str!("font-set-file.vtmacro"),
                false,
                None,
                Some(words::FONT_SET_FILE),
            ),
            Kind::OtherFile => row(
                "other-file.vtmacro",
                include_str!("other-file.vtmacro"),
                false,
                None,
                Some(words::OTHER_FILE),
            ),
        }
    }
}

/// The words of vtium check-config's lines that tell its problems apart,
/// which vtium-config matches in the lines and never shows itself.
const NOT_ACTIVE: &str = " is not active"; // not on screen: the check's words, matched in its line
const FONT_SET: &str = "Font set "; // not on screen: the check's words, matched in its line
const NEEDS_FONT: &str = " needs the font "; // not on screen: the check's words, matched in its line
const USES_FONT_SET: &str = " uses the font set "; // not on screen: the check's words, matched in its line
const USES_DEFAULT_LOOK: &str = " uses the default look, because "; // not on screen: the check's words, matched in its line
const DISPLAY_GROUP: &str = "Display group "; // not on screen: the check's words, matched in its line
const CANNOT_BE: &str = "` cannot be "; // not on screen: the check's words, matched in its line

/// The text of `text` after `head` and before the first `tail`, where
/// `text` starts with `head` and what lies between is one word, without
/// the double quotes the check puts around a name it quotes.
fn between<'a>(text: &'a str, head: &str, tail: &str) -> Option<&'a str> {
    let rest = text.strip_prefix(head)?;
    let (item, _) = rest.split_once(tail)?;
    let item = item
        .strip_prefix('"')
        .and_then(|i| i.strip_suffix('"'))
        .unwrap_or(item);
    (!item.is_empty() && !item.contains(char::is_whitespace)).then_some(item)
}

/// The font that the check's line `text` says a font set needs and this
/// machine lacks, by its name or path as the line names it: `JetBrains
/// Mono` of "Font set jetbrains-mono needs the font JetBrains Mono, and no
/// font of that name is installed."; `None` for any other line.
pub fn missing_font(text: &str) -> Option<&str> {
    let (_, rest) = text.strip_prefix(FONT_SET)?.split_once(NEEDS_FONT)?;
    let font = rest.split_once(',').map_or(rest, |(font, _)| font);
    let font = font.strip_suffix('.').unwrap_or(font);
    (!font.is_empty()).then_some(font)
}

/// A problem's fix: its kind, and the item its macro needs.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Fix {
    pub kind: Kind,
    pub item: Option<String>,
}

impl Fix {
    /// The fix of `kind`, whose macro needs no item.
    pub fn new(kind: Kind) -> Fix {
        Fix { kind, item: None }
    }

    /// The fix of `kind` for the item `item`.
    pub fn with(kind: Kind, item: &str) -> Fix {
        Fix {
            kind,
            item: Some(item.to_owned()),
        }
    }

    /// The kind of the check's `finding`, with the item its macro needs.
    /// The check's lines name their place: a font set's file, another
    /// file, a line of the draft, or no complete route. Within the draft,
    /// the words tell a font that is not active, a font a set needs, a look
    /// whose font set is missing, a display group whose look is missing,
    /// and a key with a value vtium cannot take from the rest. Any other
    /// line of the draft goes to its line.
    pub fn of_finding(finding: &Finding) -> Fix {
        let text = finding.text.as_str();
        if finding.route {
            return Fix::new(Kind::NoRoute);
        }
        if text.contains(NOT_ACTIVE) {
            return Fix::new(Kind::FontsNotActive);
        }
        if let Some(set) = between(text, FONT_SET, NEEDS_FONT) {
            return Fix::with(Kind::FontMissing, set);
        }
        if let Some(look) = between(text, "Look ", USES_FONT_SET) {
            return Fix::with(Kind::LookFontSetMissing, look);
        }
        if text.starts_with(DISPLAY_GROUP) && text.contains(USES_DEFAULT_LOOK) {
            return Fix::new(Kind::HeadLookMissing);
        }
        match &finding.file {
            Some(file) if file.ends_with(".vtfrit") => return Fix::new(Kind::FontSetFile),
            Some(_) => return Fix::new(Kind::OtherFile),
            None => {}
        }
        if let Some(key) = between(text, "`", CANNOT_BE) {
            return Fix::with(Kind::BadSetting, key);
        }
        Fix::new(Kind::ConfLine)
    }

    /// The fix's row of the table.
    pub fn row(&self) -> Row {
        self.kind.row()
    }

    /// The fix's macro, with its item in place: for a font, the fix's
    /// own steps and then those that highlight the font. `Err` says in one
    /// line why the fix cannot run: the macro needs an item the problem
    /// does not name, or the item holds what would end or break the
    /// macro's quoted text. A name of a look, a font set or a key holds no
    /// quote, space or control character, and a font's name no quote or
    /// control character.
    pub fn to_macro(&self) -> Result<Macro, String> {
        let row = self.row();
        let text = match (row.item, &self.item) {
            (None, _) | (Some(Item::Font), None) => row.text.to_owned(),
            (Some(item), Some(value)) => {
                if !fits(item, value) {
                    return Err(words::unquotable(value));
                }
                match item {
                    Item::Font => {
                        format!(
                            "{}{}",
                            row.text,
                            HIGHLIGHT_FONT.replace(item.placeholder(), value)
                        )
                    }
                    _ => row.text.replace(item.placeholder(), value),
                }
            }
            (Some(_), None) => return Err(words::NO_ITEM.to_owned()),
        };
        parse(&text).map_err(|e| words::unreadable(&e.in_file(row.file).to_string()))
    }
}

/// Whether `value` can stand inside a macro's quoted label or text as
/// `item`: it is not empty, and holds no quote of any kind and no control
/// character, and no space unless it is a font's name, which a `Type`
/// step types whole.
fn fits(item: Item, value: &str) -> bool {
    !value.is_empty()
        && !value.chars().any(|c| {
            matches!(c, '"' | '\'' | '`')
                || c.is_control()
                || (c.is_whitespace() && item != Item::Font)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a fix that only goes to its place says there shows whole on
    /// the message line at the 80×25 minimum, which keeps 79 columns for
    /// it, so no advice is cut.
    #[test]
    fn each_fix_s_advice_fits_the_message_line_at_80_columns() {
        for kind in Kind::ALL {
            if let Some(then) = kind.row().then {
                assert!(
                    then.chars().count() <= 79,
                    "{kind:?}: {} columns: {then}",
                    then.chars().count()
                );
            }
        }
    }

    #[test]
    fn the_check_s_line_on_a_missing_font_names_the_font() {
        use vtium_settings::fonts_report::{Named, missing, missing_version};
        assert_eq!(
            missing_font(&missing("jetbrains-mono", "JetBrains Mono", Named::ByName)),
            Some("JetBrains Mono")
        );
        assert_eq!(
            missing_font(&missing_version(
                "tiny5",
                "/usr/share/fonts/vtium/Tiny5Mono.bdf",
                "2",
                Named::ByPath
            )),
            Some("/usr/share/fonts/vtium/Tiny5Mono.bdf")
        );
        assert_eq!(missing_font("Look big uses the font set proof."), None);
    }

    /// The item each placeholder stands for in the tests.
    fn item(item: Item) -> &'static str {
        match item {
            Item::Look => "My-Look",
            Item::FontSet => "tiny5",
            Item::Key => "font-size",
            Item::Font => "Noto Color Emoji.ttf",
        }
    }

    /// The kind's place in [`Kind::ALL`], by a match the compiler checks
    /// covers every kind, so a kind added without its place fails to
    /// build, as one without its row does in [`Kind::row`].
    fn place(kind: Kind) -> usize {
        match kind {
            Kind::FontsNotActive => 0,
            Kind::LookFontsNotActive => 1,
            Kind::FontFailsTrust => 2,
            Kind::FontOwnFolder => 3,
            Kind::FontMissing => 4,
            Kind::LookFontSetMissing => 5,
            Kind::HeadLookMissing => 6,
            Kind::NoRoute => 7,
            Kind::BadSetting => 8,
            Kind::ConfLine => 9,
            Kind::FontSetFile => 10,
            Kind::OtherFile => 11,
        }
    }

    #[test]
    fn every_kind_has_a_row_whose_macro_parses_and_ends_with_an_expect_at() {
        for (i, kind) in Kind::ALL.into_iter().enumerate() {
            assert_eq!(
                place(kind),
                i,
                "{kind:?} is in Kind::ALL once, in its place"
            );
            let row = kind.row();
            assert_eq!(row.kind, kind, "{kind:?}'s row is its own");
            assert!(
                row.text.lines().all(|l| l.trim() != "Ctrl+S"),
                "{}: a fix never presses Save",
                row.file
            );
            assert_eq!(row.automatic, row.then.is_none(), "{}", row.file);
            let fix = Fix {
                kind,
                item: row.item.map(|i| item(i).to_owned()),
            };
            let m = fix.to_macro();
            assert!(m.is_ok(), "{}: {m:?}", row.file);
            let Ok(m) = m else { continue };
            let last = m.steps().iter().rev().find(|s| s.acts());
            assert!(
                matches!(
                    last,
                    Some(vtium_config_macro::Step::Expect(
                        vtium_config_macro::Expectation::At(_)
                    ))
                ),
                "{} ends with an Expect At",
                row.file
            );
            for i in [Item::Look, Item::FontSet, Item::Key] {
                assert_eq!(
                    row.text.contains(i.placeholder()),
                    row.item == Some(i),
                    "{} holds the placeholder of its item alone",
                    row.file
                );
            }
        }
    }

    /// A fix of a font that names the font ends with the steps that
    /// highlight it, the font's name typed whole, spaces and all; one that
    /// names no font, as a look's card plays it, goes to the Fonts tab
    /// alone.
    #[test]
    fn a_fix_of_a_named_font_highlights_it_and_one_of_no_font_goes_to_the_tab() {
        for kind in [Kind::FontFailsTrust, Kind::FontOwnFolder] {
            let named = Fix::with(kind, "Noto Color Emoji.ttf").to_macro();
            let alone = Fix::new(kind).to_macro();
            assert!(
                named.is_ok() && alone.is_ok(),
                "{kind:?}: {named:?} {alone:?}"
            );
            let (Ok(named), Ok(alone)) = (named, alone) else {
                continue;
            };
            let typed: Vec<&str> = named
                .steps()
                .iter()
                .filter_map(|s| match s {
                    vtium_config_macro::Step::Type(t) => Some(t.as_str()),
                    _ => None,
                })
                .collect();
            assert_eq!(typed, ["Noto Color Emoji.ttf"], "{kind:?}");
            assert!(named.steps().starts_with(alone.steps()), "{kind:?}");
            assert!(
                alone
                    .steps()
                    .iter()
                    .all(|s| !matches!(s, vtium_config_macro::Step::Type(_)))
            );
        }
        assert_eq!(
            Fix::with(Kind::FontFailsTrust, "a\"b").to_macro().err(),
            Some(words::unquotable("a\"b"))
        );
    }

    #[test]
    fn every_macro_file_beside_the_table_is_a_row() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/fixes");
        let mut files: Vec<String> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".vtmacro"))
            .collect();
        files.sort();
        let mut rows: Vec<String> = Kind::ALL.iter().map(|k| k.row().file.to_owned()).collect();
        // the steps a fix of a named font ends with
        rows.push("highlight-font.vtmacro".to_owned());
        rows.sort();
        assert_eq!(files, rows);
    }

    fn finding(file: Option<&str>, route: bool, text: &str) -> Finding {
        Finding {
            stops: false,
            file: file.map(str::to_owned),
            line: Some(3),
            text: text.to_owned(),
            more: None,
            route,
        }
    }

    /// What vtium-settings says of the first error in the vtium.conf
    /// `text`, as check-config prints it after the line's place.
    fn first_error(text: &str) -> String {
        let read = vtium_settings::reading(text.as_bytes());
        read.errors
            .errors
            .first()
            .map(|e| e.problem.to_string())
            .unwrap_or_default()
    }

    /// What vtium-settings warns of first in the vtium.conf `text`, with
    /// no font set installed, as check-config prints it.
    fn first_warning(text: &str) -> String {
        let read = vtium_settings::reading(text.as_bytes());
        let against = vtium_settings::Against {
            head_cap: 4,
            total: 64,
            frits: std::path::Path::new("/etc/vtium/frits"),
            has_frit: &|_| false,
        };
        vtium_settings::warnings(&read.parsed, &against)
            .first()
            .map(ToString::to_string)
            .unwrap_or_default()
    }

    /// Each line comes from the words that print it, so a rewording that
    /// the sorting no longer recognises fails here. The line on a font
    /// that is not active is vtium's own, which this crate cannot reach.
    #[test]
    fn each_line_of_the_check_sorts_into_its_kind_with_its_item() {
        let cases = [
            (
                finding(
                    None,
                    false,
                    "Font set cullet-mono needs the font Noto Color Emoji, and the font file /usr/share/fonts/noto/NotoColorEmoji.ttf is not active. vtium treats the font as missing and draws its characters from the next font in the font set.",
                ),
                Fix::new(Kind::FontsNotActive),
            ),
            (
                finding(
                    None,
                    false,
                    &vtium_settings::fonts_report::missing(
                        "cullet-mono",
                        "Terminus",
                        vtium_settings::fonts_report::Named::ByName,
                    ),
                ),
                Fix::with(Kind::FontMissing, "cullet-mono"),
            ),
            (
                finding(
                    None,
                    false,
                    &first_warning("version = 1\n[look big]\nfont-name = monoid\n"),
                ),
                Fix::with(Kind::LookFontSetMissing, "big"),
            ),
            (
                finding(
                    None,
                    false,
                    &first_warning("version = 1\n[display-group left]\nlook = wide\n"),
                ),
                Fix::new(Kind::HeadLookMissing),
            ),
            (
                finding(None, true, "no complete route"),
                Fix::new(Kind::NoRoute),
            ),
            (
                finding(
                    None,
                    false,
                    &first_error("version = 1\n[look a]\nfont-size = huge\n"),
                ),
                Fix::with(Kind::BadSetting, "font-size"),
            ),
            (
                finding(
                    None,
                    false,
                    &first_error("version = 1\n[look a]\ncolour = red\n"),
                ),
                Fix::new(Kind::ConfLine),
            ),
            (
                finding(
                    Some("/etc/vtium/frits/tiny5.vtfrit"),
                    false,
                    "a source names no font",
                ),
                Fix::new(Kind::FontSetFile),
            ),
            (
                finding(
                    Some("/etc/vtium/heads.conf"),
                    false,
                    "`look` cannot be \"x y\".",
                ),
                Fix::new(Kind::OtherFile),
            ),
        ];
        for (finding, want) in cases {
            assert!(!finding.text.is_empty(), "{want:?} has a line");
            assert_eq!(Fix::of_finding(&finding), want, "{}", finding.text);
        }
    }

    #[test]
    fn an_item_goes_into_its_placeholder_and_one_that_would_break_the_macro_is_refused() {
        let fix = Fix::with(Kind::LookFontSetMissing, "My-Look");
        let text = fix.to_macro().map(|m| m.to_string()).unwrap_or_default();
        assert!(text.contains("Type \"^My-Look $My-Look\""), "{text}");
        for bad in ["it\"s", "it's", "a`b", "two words", "a\u{1b}[2J", ""] {
            assert_eq!(
                Fix::with(Kind::LookFontSetMissing, bad).to_macro().err(),
                Some(words::unquotable(bad)),
                "{bad:?}"
            );
        }
        assert_eq!(
            Fix::new(Kind::LookFontSetMissing).to_macro().err(),
            Some(words::NO_ITEM.to_owned())
        );
    }
}
