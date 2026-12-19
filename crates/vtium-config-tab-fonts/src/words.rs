//! What the Fonts tab says on screen: the filter line and its count, the
//! words of the tree's rows and of Active fonts, the labels of its facts
//! and detail, the messages of Space and the install of a font of your
//! own, and the question of Add to a font set.
//!
//! The marks a font carries, `● active` and the rest, are vtium-config-core's
//! ([`vtium_config_core::fontuse::State::mark`]), so every screen shows
//! them in the same words. This module adds only the built-in font's
//! mark and the short forms a narrow column takes.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated":
//!   the marks, their words and their roles, and the figure's cut of
//!   `not active · fails trust` to `not active · trust`.
//! - crates/AGENTS.md, "Strings on screen", rules 7 and 8: one line where
//!   a paragraph was, and every key in brackets.

use std::fmt::Display;

use crate::list::Organization;
use vtium_config_core::discover::Place;
use vtium_config_core::fontpick::FontState;
use vtium_config_core::fontuse::{State, User};
use vtium_config_core::found::fonts::Filter;
use vtium_config_widgets::roles::Role;
use vtium_font_helper::describe::{Format, Group as FontGroup};

use crate::active::Source;

/// The tab's name on the top row.
pub const FONTS: &str = "Fonts";

/// The built-in fonts' mark: they need no batch.
pub const ALWAYS: (&str, Role) = ("● always active", Role::Active);

/// The mark of an active font that the console draws now, on its row of
/// the list in place of its other mark.
pub const CONSOLE_DRAWS: (&str, Role) = ("● the console draws it", Role::Active);

/// Each section has one short name, shared with the facts pane.
pub fn filter_name(group: Filter) -> &'static str {
    match group {
        Filter::Text => "All families",
        Filter::All => "File types",
        Filter::Bitmap => "Bitmap",
        Filter::Outline => "Outline",
        Filter::Monospaced => "Monospaced",
        Filter::Proportional => "Proportional",
        Filter::Group(g) => match g {
            FontGroup::NerdFonts => "Nerd Fonts",
            FontGroup::Powerline => "Powerline",
            FontGroup::ColorEmoji => "Color emoji",
            FontGroup::BoxDrawing => "Box drawing",
        },
        Filter::Legacy => "Legacy computing",
        Filter::Cjk => "CJK",
        Filter::Other => "Other",
        Filter::Script(s) => s,
    }
}

/// Browse by the headings of the Unicode script charts. Latin stays
/// first. A new script without a region still appears under its own name.
///
/// References:
/// - ADR-1201 D4, browsing by region.
/// - <https://www.unicode.org/charts/> (Scripts and Notational Systems).
pub(super) fn region(group: Filter) -> Option<&'static str> {
    let script = match group {
        Filter::Script(name) => name,
        Filter::Cjk => "Han",
        _ => return None,
    };
    Some(match script {
        "Adlam"
        | "Bamum"
        | "Bassa_Vah"
        | "Beria_Erfe"
        | "Coptic"
        | "Egyptian_Hieroglyphs"
        | "Ethiopic"
        | "Garay"
        | "Medefaidrin"
        | "Mende_Kikakui"
        | "Meroitic_Cursive"
        | "Meroitic_Hieroglyphs"
        | "Nko"
        | "Osmanya"
        | "Tifinagh"
        | "Vai" => "Africa",
        "Canadian_Aboriginal" | "Cherokee" | "Deseret" | "Osage" => "Americas",
        "Manichaean" | "Marchen" | "Mongolian" | "Old_Sogdian" | "Old_Turkic" | "Old_Uyghur"
        | "Phags_Pa" | "Sogdian" | "Soyombo" | "Tibetan" | "Zanabazar_Square" => "Central Asia",
        "Bopomofo"
        | "Han"
        | "Hangul"
        | "Hiragana"
        | "Jurchen"
        | "Katakana"
        | "Khitan_Small_Script"
        | "Lisu"
        | "Miao"
        | "Nushu"
        | "Seal"
        | "Tangut"
        | "Yi" => "East Asia",
        "Armenian" | "Caucasian_Albanian" | "Cypriot" | "Cypro_Minoan" | "Cyrillic" | "Elbasan"
        | "Georgian" | "Glagolitic" | "Gothic" | "Greek" | "Linear_A" | "Linear_B" | "Ogham"
        | "Old_Hungarian" | "Old_Italic" | "Old_Permic" | "Runic" | "Shavian" | "Todhri"
        | "Vithkuqi" => "Europe",
        "Balinese" | "Batak" | "Buginese" | "Buhid" | "Hanunoo" | "Javanese" | "Kawi"
        | "Makasar" | "Rejang" | "Sundanese" | "Tagalog" | "Tagbanwa" => {
            "Indonesia and Philippines"
        }
        "Ahom" | "Bengali" | "Bhaiksuki" | "Brahmi" | "Chakma" | "Devanagari" | "Dives_Akuru"
        | "Dogra" | "Grantha" | "Gujarati" | "Gunjala_Gondi" | "Gurmukhi" | "Gurung_Khema"
        | "Kaithi" | "Kannada" | "Kharoshthi" | "Khojki" | "Khudawadi" | "Kirat_Rai" | "Lepcha"
        | "Limbu" | "Mahajani" | "Malayalam" | "Masaram_Gondi" | "Meetei_Mayek" | "Modi"
        | "Mro" | "Multani" | "Nag_Mundari" | "Nandinagari" | "Newa" | "Ol_Chiki" | "Ol_Onal"
        | "Oriya" | "Saurashtra" | "Sharada" | "Siddham" | "Sinhala" | "Sora_Sompeng"
        | "Sunuwar" | "Syloti_Nagri" | "Takri" | "Tamil" | "Telugu" | "Thaana" | "Tirhuta"
        | "Tolong_Siki" | "Toto" | "Tulu_Tigalari" | "Wancho" | "Warang_Citi" => "South Asia",
        "Cham"
        | "Hanifi_Rohingya"
        | "Kayah_Li"
        | "Khmer"
        | "Lao"
        | "Myanmar"
        | "New_Tai_Lue"
        | "Nyiakeng_Puachue_Hmong"
        | "Pahawh_Hmong"
        | "Pau_Cin_Hau"
        | "Tai_Le"
        | "Tai_Tham"
        | "Tai_Viet"
        | "Tai_Yo"
        | "Tangsa"
        | "Thai" => "Southeast Asia",
        "Braille" | "Duployan" | "Emoji" | "Mathematics" | "Music" | "SignWriting" => {
            "Symbols and notation"
        }
        "Anatolian_Hieroglyphs"
        | "Arabic"
        | "Avestan"
        | "Carian"
        | "Chorasmian"
        | "Cuneiform"
        | "Elymaic"
        | "Hatran"
        | "Hebrew"
        | "Imperial_Aramaic"
        | "Inscriptional_Pahlavi"
        | "Inscriptional_Parthian"
        | "Lycian"
        | "Lydian"
        | "Mandaic"
        | "Nabataean"
        | "Old_North_Arabian"
        | "Old_Persian"
        | "Old_South_Arabian"
        | "Palmyrene"
        | "Phoenician"
        | "Proto_Cuneiform"
        | "Psalter_Pahlavi"
        | "Samaritan"
        | "Sidetic"
        | "Syriac"
        | "Ugaritic"
        | "Yezidi" => "West Asia",
        _ => return None,
    })
}

/// Unicode script names join words with underscores.
pub fn group_name(group: Filter) -> String {
    filter_name(group).replace('_', " ")
}

/// The sample title also tells the person what s will show.
pub fn matched_title(writing: Option<Filter>, feature: Option<Filter>) -> String {
    let name = writing
        .into_iter()
        .chain(feature)
        .map(group_name)
        .collect::<Vec<_>>()
        .join(" · ");
    format!("{name}  [s] Terminal")
}

/// The header of the file tree or the default family list.
pub fn show(filter: Filter) -> &'static str {
    if filter == Filter::All {
        " ▾ File types"
    } else {
        heading(Organization::Family, false)
    }
}

/// The header names the outer group first. Keep both levels on narrow screens.
pub fn heading(mode: Organization, compact: bool) -> &'static str {
    use Organization::*;
    match (mode, compact) {
        (Family, false) => " Organize by: Family",
        (Script, false) => " Organize by: Writing system",
        (FamilyScript, false) => " Organize by: Family → Writing system",
        (ScriptFamily, false) => " Organize by: Writing system → Family",
        (Family, true) => " By family",
        (Script, true) => " By writing system",
        (FamilyScript, true) => " Family → Writing system",
        (ScriptFamily, true) => " Writing system → Family",
    }
}

/// The Enter action on an open group.
pub const COLLAPSE: &str = "Collapse";
/// Beside the entry for individual files.
pub const FILE_HINT: &str = "[Enter] Browse files and styles";
/// Beside each group of families.
pub const SECTION_HINT: &str = "[Enter] Expand or collapse this group";
/// Which scripts the CJK group includes.
pub const CJK_HINT: &str = "Chinese, Japanese, and Korean scripts";
/// On the card for a family that can fill a role other than Regular.
pub const ROLE_HINT: &str = "Use this family in a font set for the characters it covers.";
/// The Enter action shown on the header.
pub fn switch(filter: Filter, mode: Organization) -> &'static str {
    if filter == Filter::All {
        "Back to families"
    } else {
        heading(mode.next(), true).trim_start()
    }
}

/// A group heading and its count of visible families.
pub fn group_label(name: &str, count: usize) -> String {
    format!("{name} ({count})")
}

/// "1 font" or "N fonts".
fn fonts(n: usize) -> String {
    match n {
        1 => "1 font".to_owned(),
        n => format!("{n} fonts"),
    }
}

/// The count of a filter that lists font files, such as File types, on
/// the filter line and beside each group: how many files it shows and how
/// many of them are active.
pub fn count(shown: usize, active: usize) -> String {
    let shown = files(shown);
    format!("{shown} · {active} active")
}

/// The filter line's count of the fonts for text while the search filters
/// the list.
pub fn count_of(shown: usize, of: usize) -> String {
    let of = families(of);
    format!("{shown} of {of}")
}

/// The filter line's count of a filter that lists font files while the
/// search filters the list.
pub fn files_of(shown: usize, of: usize) -> String {
    let of = files(of);
    format!("{shown} of {of}")
}

/// What the filter line adds while the search filters the list.
pub fn matching(entry: &str) -> String {
    format!(" · matching {entry}")
}

/// What a first-level node of fonts that were not found adds after its
/// name, dim: why its fonts are listed although the scan did not find
/// them.
pub const NAMES_IT: &str = "named by a font set";

/// "1 file" or "N files".
pub fn files(n: usize) -> String {
    match n {
        1 => "1 file".to_owned(),
        n => format!("{n} files"),
    }
}

/// What a family's row adds after its mark: its styles and how many
/// files it has, as ` · Regular Bold Italic Bold Italic · 4 files`.
pub fn family_aside(styles: &[String], n: usize) -> String {
    let files = files(n);
    if styles.is_empty() {
        format!(" · {files}")
    } else {
        let styles = styles.join(" ");
        format!(" · {styles} · {files}")
    }
}

/// The mark of a family whose fonts do not all share one: `○ not
/// active` where none is active, else how many are, as `○ 3 of 12
/// active`. A family that is wholly active shares the mark `● active`.
pub fn family_mark(active: usize, n: usize) -> Vec<(String, Role)> {
    if active == 0 {
        State::NotActive
            .mark()
            .into_iter()
            .map(|(w, role)| (w.to_owned(), role))
            .collect()
    } else {
        vec![(format!("○ {active} of {n} active"), Role::Inactive)]
    }
}

/// The mark of `state` cut for a column of `cells`: the whole mark where
/// it fits, else its short form, as the Fonts tab's figure cuts `○ not
/// active · fails trust` to `○ not active · trust`.
pub fn short_mark(state: &State, cells: usize) -> Vec<(&'static str, Role)> {
    let whole = state.mark();
    let width: usize = whole.iter().map(|(w, _)| w.chars().count()).sum();
    if width <= cells {
        return whole;
    }
    match state {
        State::TurnedOff(_) => vec![("○ turned off", Role::Inactive)],
        State::FailsTrust { own: false, .. } => vec![
            ("○ not active · ", Role::Inactive),
            ("trust", Role::Warning),
        ],
        _ => whole,
    }
}

/// Who uses a font, as `big`, `the top level`, or `big's nerd-symbols
/// layer`, joined, with the rest counted once more than `most` are named.
pub fn users(users: &[User], most: usize) -> String {
    let mut names: Vec<String> = Vec::new();
    for u in users {
        let who = match &u.look {
            Some(look) => look.clone(),
            None => "the top level".to_owned(),
        };
        let name = match &u.layer {
            Some(layer) => format!("{who}'s {layer} layer"),
            None => who,
        };
        if !names.contains(&name) {
            names.push(name);
        }
    }
    if names.is_empty() {
        return "no look".to_owned();
    }
    let more = names.len().saturating_sub(most);
    names.truncate(most.max(1));
    let mut out = names.join(", ");
    if more > 0 {
        out.push_str(&format!(" and {more} more"));
    }
    out
}

/// The name of the look first among `users`, as a font's row names it
/// beside a mark that is not active.
pub fn first_look(users: &[User]) -> Option<String> {
    users.first().map(|u| match &u.look {
        Some(look) => look.clone(),
        None => "top level".to_owned(),
    })
}

/// A face's name: its family, and its style where it states one.
pub fn face_name(family: &str, style: &str) -> String {
    if style.is_empty() {
        family.to_owned()
    } else {
        format!("{family} {style}")
    }
}

/// A font file's format, as its detail names it.
pub fn format(format: Format) -> &'static str {
    match format {
        Format::OpenType => "OpenType",
        Format::Psf => "PSF",
        Format::Bdf => "BDF",
        Format::Hex => "GNU Unifont .hex",
    }
}

/// A face's kind: drawn with outlines or bitmaps, and its spacing.
pub fn drawn(outline: bool, monospaced: bool) -> String {
    let drawn = if outline { "outline" } else { "bitmap" };
    let spacing = if monospaced {
        "monospaced"
    } else {
        "proportional"
    };
    format!("{drawn}, {spacing}")
}

/// The scripts a face covers, or that it covers none in full.
pub fn covers(scripts: &[&str]) -> String {
    if scripts.is_empty() {
        "no script in full".to_owned()
    } else {
        scripts
            .iter()
            .map(|s| s.replace('_', " "))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// The sizes a face supplies: any, for outlines, else its bitmap sizes.
pub fn sizes(outline: bool, strikes: &[String]) -> String {
    match (outline, strikes.is_empty()) {
        (true, true) => "any".to_owned(),
        (true, false) => {
            let strikes = strikes.join(", ");
            format!("any, and bitmaps for {strikes}")
        }
        (false, _) => strikes.join(", "),
    }
}

/// A bitmap size, as `8×16`.
pub fn strike(width: u32, height: u32) -> String {
    format!("{width}×{height}")
}

/// The width of the label column of the facts beside the list: its
/// longest labels, [`USED_BY`] and [`DUPLICATE`], and the two spaces that
/// part a label from its value.
pub const LABEL: usize = 9;

/// The width of the label column of a font's detail.
pub const DETAIL_LABEL: usize = 12;

/// The label of a font's file in its facts beside the list.
pub const FILE: &str = "file";

/// The label of a font's folder in its facts beside the list.
pub const FOLDER: &str = "folder";

/// The label of a face's kind in a font's facts beside the list.
pub const KIND: &str = "kind";

/// The label of the scripts a face covers in a font's facts beside the
/// list.
pub const COVERAGE: &str = "covers";

/// The label of the sizes a face supplies in a font's facts beside the
/// list.
pub const SIZES: &str = "sizes";

/// The label of a font's state in its facts beside the list.
pub const STATE: &str = "state";

/// The label of the trust rule's result in a font's facts beside the
/// list.
pub const TRUST: &str = "trust";

/// The label in a font's facts beside the list of where its activation
/// comes from.
pub const FROM: &str = "set by";

/// The label in a font's facts beside the list of the looks that use it.
pub const USED_BY: &str = "used by";

/// The label in the facts beside the list of the name a font set gives a
/// font that was not found.
pub const NAMED: &str = "named";

/// The label in a font's facts beside the list of the font it repeats.
pub const DUPLICATE: &str = "repeats";

/// The trust line of a font that passes the trust rule, in its facts and
/// its detail.
pub const TRUSTED: &str = "trusted";

/// The label of a font's file in its detail.
pub const D_FILE: &str = "File";

/// The label of a face's name in a font's detail, where the file holds
/// several faces.
pub const D_FACE: &str = "Face";

/// The label of a face's kind in a font's detail.
pub const D_KIND: &str = "Kind";

/// The label of the characters a face covers in a font's detail.
pub const D_COVERS: &str = "Covers";

/// The label of the sizes a face supplies in a font's detail.
pub const D_SIZES: &str = "Sizes";

/// The label of a font's state in its detail.
pub const D_STATE: &str = "State";

/// The label of the trust rule's result in a font's detail.
pub const D_TRUST: &str = "Trust";

/// The label in a font's detail of where its activation comes from.
pub const D_FROM: &str = "From";

/// The label in a font's detail of the font it repeats.
pub const D_DUPLICATE: &str = "Duplicate";

/// The label in a font's detail of the looks that use it.
pub const D_USED_BY: &str = "Used by";

/// The label in the detail of a font that was not found of the name a
/// font set gives it.
pub const D_NAMED: &str = "Named";

/// What a face's kind line adds in a font's detail where the face belongs
/// to groups of fonts, such as Nerd Fonts.
pub fn belongs_to(groups: &str) -> String {
    format!(" · belongs to {groups}")
}

/// What a face covers, in a font's detail: how many characters, and the
/// scripts it covers in full, or that it covers none in full.
pub fn detail_covers(n: u32, scripts: &[&str]) -> String {
    if scripts.is_empty() {
        format!("{n} characters, and no script in full")
    } else {
        let scripts = covers(scripts);
        format!("{n} characters: {scripts}")
    }
}

/// The sizes a face supplies, in a font's detail: any, for outlines, and
/// its bitmap sizes.
pub fn detail_sizes(outline: bool, strikes: &[String]) -> String {
    match (outline, strikes.is_empty()) {
        (true, true) => "any size because the font has outlines".to_owned(),
        (true, false) => {
            let strikes = strikes.join(", ");
            format!("any size, because the font has outlines, and bitmaps for {strikes}")
        }
        (false, _) => strikes.join(", "),
    }
}

/// Where the activation of a font that only the changes not saved
/// activate comes from, in its detail.
pub const FROM_NOT_SAVED: &str = "a change that Save has not installed yet";

/// What a font's detail adds to its title where the face states its
/// version.
pub fn version(v: &str) -> String {
    format!(", version {v}")
}

/// What a font's facts beside the list say, in place of where its
/// activation comes from, while only the changes not saved activate it.
pub const CHANGED_NOT_SAVED: &str = "changed, not saved";

/// The name in the tree of the node of fonts that a font set names and
/// that are not installed.
pub const NOT_INSTALLED: &str = "Not installed";

/// The name in the tree of the node of fonts found outside the font
/// folders.
pub const OUTSIDE_FOLDERS: &str = "Outside the font folders";

/// The trust line of a font that fails the rule.
pub fn fails(check: &str) -> String {
    format!("fails: {check}")
}

/// What the font helper still owes, in the facts and the detail.
pub const DESCRIBING: &str = "The font helper has not described this file yet.";

/// Why the font helper gives no description.
pub fn not_described(why: impl Display) -> String {
    format!("The font helper cannot describe this file: {why}")
}

/// The built-in font's kind.
pub const BUILT_IN_KIND: &str = "bitmap, monospaced, built into vtium";

/// The built-in font's state line in its facts.
pub const BUILT_IN_STATE: &str = "needs no file and no batch";

/// The fonts that fail the trust rule, the same words the facts' trust
/// line gives.
pub const TRUST_RULE: &str =
    "The trust rule: root owns the file and each folder above it, and nobody else can write them.";

/// The hint under the facts of a font that a look uses and that is not
/// active.
pub const ACTIVATE_HINT: &str = "[Space] or [A] Activate";

/// The hint under the facts of any other font that is not active.
pub const SPACE_HINT: &str = "[Space] Activate";

/// Activating a personal font queues the system copy for Save.
pub const INSTALL_HINT: &str = "[Space] Activate. Save copies the font for everyone.";

/// A family already active in the draft still needs its system copy.
pub const AFTER_ACTIVATION: &str = "Available in Looks. Save copies the font for everyone.";

/// Where to choose the text font that the person just activated.
pub const AVAILABLE: &str = "Available in Looks";

/// The hint under the facts of a font that is not installed: what is
/// missing, then what to do, with the package that installs the font
/// where vtium's catalog names it.
pub fn missing_hint(named: &str) -> String {
    let advice = vtium_config_core::packages::advice(named);
    format!("No font file is installed for {named}. {advice}")
}

/// Enter on Activate needed fonts makes the change.
pub const ACTIVATE: &str = "Activate";

/// The first item of the list: Activate needed fonts, with its count.
pub fn activate_row(n: usize) -> String {
    vtium_config_core::fontuse::activate::words::button(n)
}

/// The configuration's row where no font waits to be activated but some
/// cannot be: those that fail the trust rule, the fonts in the person's
/// home folder, each counted once however many files it has, and those
/// that are missing.
pub fn not_all_row(name: &str, fails_trust: usize, home: usize, missing: usize) -> String {
    let mut parts = Vec::new();
    if fails_trust > 0 {
        parts.push(match fails_trust {
            1 => "1 fails trust".to_owned(),
            n => format!("{n} fail trust"),
        });
    }
    if home > 0 {
        parts.push(format!("{home} in your home folder"));
    }
    if missing > 0 {
        parts.push(format!("{missing} missing"));
    }
    let parts = parts.join(", ");
    format!(" · {name}'s fonts: {parts}")
}

/// The label in a node's facts beside the list of the fonts it holds.
pub const FONTS_LABEL: &str = "fonts";

/// The label in a group's facts beside the list of the families it holds.
pub const FAMILIES: &str = "has";

/// The label in a family's facts beside the list of its styles.
pub const STYLES: &str = "styles";

/// The label in a family's facts beside the list of its files.
pub const FILES: &str = "files";

/// The label in a node's facts beside the list of the class its fonts are
/// in, bitmap or outline.
pub const CLASS: &str = "class";

/// The facts of a group: how many families it holds.
pub fn families(n: usize) -> String {
    match n {
        1 => "1 family".to_owned(),
        n => format!("{n} families"),
    }
}

/// The facts of a group: why Space does nothing on it, which the pane
/// wraps to its width.
pub const GROUP_SPACE: &str = "[Space] activates a family or one style, not a whole group, so that no font set takes in every font of a kind. [Enter] opens the group.";

/// The facts of a family: what Space does on it, to the family as one
/// font, whatever number of files it has.
pub fn family_hint(deactivate: bool) -> &'static str {
    if deactivate {
        "[Space] Deactivate this font"
    } else {
        "[Space] Activate this font"
    }
}

/// The facts of a family: how many of its fonts fail the trust rule.
pub fn fail_trust(n: usize) -> String {
    match n {
        1 => "1 fails the trust rule".to_owned(),
        n => format!("{n} fail the trust rule"),
    }
}

/// The heading in the first item's facts over the fonts Activate needed fonts
/// would activate.
pub const ACTIVATES: &str = "Activates:";

/// The heading in the first item's facts over the fonts that stay off on
/// purpose, which Activate needed fonts leaves as they are.
pub const STAYS_OFF: &str = "Stays off on purpose:";

/// The heading in the first item's facts over the fonts that Activate
/// needed fonts cannot activate.
pub const CANNOT: &str = "Cannot be activated:";

/// The heading in the first item's facts over the fonts in the person's
/// home folder, each named once.
pub const IN_HOME: &str = "In your home folder:";

/// The first item's facts under the fonts in the home folder: why vtium
/// does not draw them, and what Space does, once.
pub const HOME_LIST: &str = "vtium draws only fonts installed for everyone. [Space] on a font installs it for everyone when you save.";

/// The foot of the first item's facts: what A and Enter do there.
pub const ACTIVATE_FOOT: &str = "[A] or [Enter] Activate all as one change";

/// The facts beside the filter line: while vtium-config still reads
/// `waiting` fonts, that the list shows them once read; then what Enter
/// does there. The filter line counts the fonts, so the facts count
/// nothing again.
///
/// References:
/// - The UI spec's rules on every screen, rule 20 (docs/design-notes/vtium-config/ui-spec/every-screen.md): one count, in words a person reads.
pub fn filter_facts(waiting: usize, filter: Filter, mode: Organization) -> Vec<String> {
    let mut out = Vec::new();
    if waiting > 0 {
        let waiting = files(waiting);
        out.push(format!(
            "vtium-config is still reading {waiting}. The list shows each font once it is read."
        ));
        out.push(String::new());
    }
    let action = switch(filter, mode);
    out.push(format!("[Enter] {action}"));
    if filter != Filter::All {
        out.push("[Ctrl+F] Search all families".to_owned());
    }
    out
}

/// The list's line when the scan found no font.
pub const EMPTY: &str = "No font files found in the configured search folders.";

/// The list's line when no font passes the filter.
pub const NONE_PASS: &str = "No fonts match this filter.";

/// The list's line when the search matches no font, and how to go on.
pub fn none_match(entry: &str) -> String {
    format!("No font family or file name matches {entry}.")
}

/// How to go on after a search matched nothing.
pub const NONE_MATCH_HINT: &str = "[Backspace] edits the pattern. [Esc] clears it.";

/// The picture's title while it shows the picture of the console.
pub const PICTURE: &str = "picture of the console";

/// The picture's title while it shows the font's sample characters.
pub const SAMPLE: &str = "Terminal  [s] Specialty";

/// The last sample card's bottom border, where the font covers more
/// scripts than the cards beside the sample characters show: how many
/// more, `n`.
pub fn more_scripts(n: usize) -> String {
    if n == 1 {
        "1 more script".to_owned()
    } else {
        format!("{n} more scripts")
    }
}

/// `p` where this terminal shows no pictures.
pub const P_NO_IMAGES: &str =
    "[p] cannot show the picture of the console. This terminal does not show images.";

/// Space on the filter line.
pub const SPACE_ON_FILTER: &str = "[Space] activates a family or a style. Move down to one first.";

/// Space on bitmap or outline, a class, or a group of fonts that were not
/// found: why it activates nothing there.
pub const SPACE_ON_GROUP: &str =
    "[Space] activates a family or a style, not a whole group. Open the group first.";

/// What Space says on a font built into vtium, on the message row. The
/// facts already show `● always active`, so Space says what they do not:
/// that the font cannot be turned off.
pub const SPACE_BUILT_IN: &str = "The built-in font cannot be turned off.";

/// Space's label on the action bar on a font built into vtium, where
/// Space changes nothing and says why the font stays active. One short
/// word keeps Search on the bar at 80 columns.
pub const WHY: &str = "Why";

/// The hint under the facts of a font built into vtium under Active
/// fonts: why it is active.
pub const BUILT_IN_HINT: &str = "This font is always active. vtium has the font built in.";

/// The change Space makes on a family, as Undo names it.
pub fn activate_family_step(name: &str, n: usize) -> String {
    let fonts = fonts(n);
    format!("Activate {name} ({fonts})")
}

/// The change Space makes on a wholly active family, as Undo names it.
pub fn deactivate_family_step(name: &str, n: usize) -> String {
    let fonts = fonts(n);
    format!("Deactivate {name} ({fonts})")
}

/// What Space says of a family's fonts that fail the trust rule, which
/// it leaves as they are.
pub fn family_untrusted(n: usize, first: &str) -> String {
    match n {
        1 => format!("{first} stays off. The font fails the trust rule ([F1])."),
        n => format!("{n} of the family's fonts stay off. These fonts fail the trust rule ([F1])."),
    }
}

/// Space on the first item.
pub const SPACE_ON_ACTIVATE: &str = "[A] or [Enter] activates these fonts as one change.";

/// Space on a font that fails the trust rule.
pub fn space_untrusted(name: &str) -> String {
    format!("vtium cannot use {name}: the font fails the trust rule ([F1]).")
}

/// Space on a font that is not installed.
pub fn space_missing(name: &str) -> String {
    format!("vtium-config cannot activate {name}: the font is not installed.")
}

/// Space's button in the action bar while the list highlights an active
/// font, which Space deactivates.
pub const DEACTIVATE: &str = "Deactivate";

/// The change Space makes, as Undo names it.
pub fn activate_step(name: &str) -> String {
    format!("Activate {name}")
}

/// The change Space makes on an active font, as Undo names it.
pub fn deactivate_step(name: &str) -> String {
    format!("Deactivate {name}")
}

/// The question before a font a look uses is deactivated.
pub fn deactivate_question(name: &str, users: &str) -> String {
    format!(
        "Deactivate {name}? {users} uses the font and will draw without it. [y] Deactivate  [n] Keep"
    )
}

/// A font of your own, under its state line in the facts beside the list:
/// why vtium does not draw it, and what Space does, once.
pub const OWN_STATE: &str = vtium_config_core::fontuse::words::HOME_ONE;

/// A font of your own, under its state line in its detail, where Enter
/// asks to install it: why vtium does not draw it, and what Enter does.
pub const OWN_DETAIL: &str = "vtium draws only fonts installed for everyone. [Enter] installs this one for everyone when you save.";

/// Where a font's folder is, as its detail says after the path.
pub fn place_words(place: Place) -> &'static str {
    match place {
        Place::System => "system folder",
        Place::Vtium => "vtium's folder",
        Place::Console => "kbd's folder",
        Place::FontPaths => "a font-paths folder",
        Place::User => "your folder",
    }
}

/// Find's place for a font: the tab, then the nodes it sits under.
pub fn find_place(nodes: &[&str]) -> String {
    let mut out = FONTS.to_owned();
    for n in nodes {
        out.push_str(" › ");
        out.push_str(n);
    }
    out
}

/// The name of the category at the tree's end, below a divider, that
/// lists every active font with where its activation comes from.
pub const ACTIVE_FONTS: &str = "Active fonts";

/// Where an active font's activation comes from, as its row under Active
/// fonts names it in place of the mark: `● batch.conf`, `●
/// vtium-fonts.conf`, or `● not saved` for a font that only the changes
/// not saved activate.
pub fn source_mark(source: &Source) -> (String, Role) {
    let words = match source {
        Source::BuiltIn => "● built into vtium".to_owned(),
        Source::BatchFile => "● batch.conf".to_owned(),
        Source::FreshInstall => "● fresh install".to_owned(),
        Source::Package(name) => format!("● {name}.conf"),
        Source::Root(name) => format!("● root's {name}.conf"),
        Source::NotSaved | Source::Installs => "● not saved".to_owned(),
        Source::Unknown => "● active".to_owned(),
    };
    let role = if source.not_saved() {
        Role::NotSaved
    } else {
        Role::Active
    };
    (words, role)
}

/// The mark of a family under Active fonts whose styles come from more
/// than one source.
pub fn sources(n: usize) -> String {
    format!("● {n} sources")
}

/// The facts of Active fonts itself: what it lists, and what Space does
/// there, which the pane wraps to its width.
pub const ACTIVE_FACTS: &str = "This list shows each active font and where its activation comes from. [Space] deactivates a family or a style. [Enter] opens a family.";

/// The facts' line of a font built into vtium, under Active fonts: what
/// makes it active.
pub const BUILT_IN_FROM: &str = "vtium itself";

/// The facts' line that says where an active font's activation comes
/// from, under Active fonts, in full.
pub fn source_from(source: &Source) -> Option<String> {
    Some(match source {
        Source::BuiltIn => BUILT_IN_FROM.to_owned(),
        Source::BatchFile => "batch.conf".to_owned(),
        Source::FreshInstall => "the list of a fresh install".to_owned(),
        Source::Package(name) => format!("{name}.conf, the {name} package's list"),
        Source::Root(name) => format!("{name}.conf, root's list in /etc/vtium/batch.d"),
        Source::NotSaved => "the changes not saved".to_owned(),
        Source::Installs => {
            "the changes not saved, which install the font as a system font".to_owned()
        }
        Source::Unknown => return None,
    })
}

/// The hint under the facts of an active font under Active fonts: what
/// changes its activation, and where, which the pane wraps to its width.
pub fn source_hint(source: &Source) -> String {
    match source {
        Source::BuiltIn => BUILT_IN_HINT.to_owned(),
        Source::BatchFile => {
            "[Space] deactivates the font. Save then takes the font's line out of batch.conf.".to_owned()
        }
        Source::FreshInstall => {
            "[Space] deactivates the font. Save then writes batch.conf without the font.".to_owned()
        }
        Source::Package(name) => format!(
            "The {name} package's list activates this font. [Space] turns the font off with a line in batch.conf. To turn the whole list off, root puts an empty {name}.conf in /etc/vtium/batch.d."
        ),
        Source::Root(name) => format!(
            "Root's list {name}.conf in /etc/vtium/batch.d activates this font. [Space] turns the font off with a line in batch.conf. Root can edit {name}.conf to change the list."
        ),
        Source::NotSaved | Source::Installs => {
            "Only the changes not saved activate this font. [Space] or [Ctrl+Z] takes the activation back."
                .to_owned()
        }
        Source::Unknown => "[Space] deactivates the font".to_owned(),
    }
}

/// The first choice of Add to a font set's list of font sets, and the
/// font set the roles' question names while it is chosen.
pub const NEW_FONT_SET: &str = "New font set";

/// A font set that ships with vtium in Add to a font set's list, which
/// the Looks tab copies before it adds the font.
pub fn set_copied_first(name: &str) -> String {
    format!("{name} (ships with vtium, copied first)")
}

pub use vtium_config_core::fontset::words::role_name;

/// What `[a]` says on the filter line, bitmap or outline, a class or
/// Active fonts itself, which are too wide for one role.
pub const ADD_ON_GROUP: &str =
    "[a] adds a family or a style to a font set, not a group. Open the group first.";

/// What `[a]` says on a font that is not active.
pub fn add_not_active(name: &str) -> String {
    format!("A font set cannot use {name} until the font is active. Press [Space] first.")
}

/// What `[a]` says on a font built into vtium.
pub const ADD_BUILT_IN: &str =
    "Every font set lists the fonts built into vtium as text fonts already.";

/// The heading of Add to a font set's facts.
pub fn add_title(name: &str) -> String {
    format!("Add {name} to a font set")
}

/// What Add to a font set asks first.
pub const ASK_SET: &str = "Which font set? [Enter] picks the font set.";

/// What Add to a font set asks once the font set is chosen.
pub fn ask_role(set: &str) -> String {
    format!("Which role in {set}? [Enter] opens the font set's form.")
}

/// Add to a font set's note on a font set that ships with vtium.
pub const SHIPS_COPIED: &str =
    "This font set ships with vtium. The form makes your own copy of the font set.";

/// The filter line's count among the fonts for text: how many families
/// the list shows and how many of them are active.
pub fn text_count(shown: usize, active: usize) -> String {
    let shown = families(shown);
    format!("{shown} · {active} active")
}

/// The heading of the group below the visible text families.
pub const HIDDEN: &str = "Hidden fonts";

/// The heading and count at the bottom of the family list.
pub fn hidden_fonts(count: usize) -> String {
    format!("{HIDDEN} ({count})")
}

/// The hint on the group at the end of the list.
pub const HIDDEN_GROUP: &str = "[Enter] Open or close hidden fonts";

/// The only action on a hidden family.
pub const SHOW_FONT: &str = "Show";

/// The hint on a hidden family.
pub const SHOW_HINT: &str = "[h] Show in the list";

/// Why this family has no Hide action.
pub const RESERVED_FONT: &str = "Reserved font. Edit always-show-font in vtium-config.conf.";

/// How to move the highlighted family out of the list.
pub const HIDE_HINT: &str = "[h] Hide from list";

/// A family that a look can use once Save has copied the files.
pub const ACTIVE_ON_SAVE: &str = "active on save";

/// A user font queued for installation alone.
pub const COPY_ON_SAVE: &str = "copy on save";

/// The copy will still need activation before a look can use it.
pub const AFTER_INSTALL: &str =
    "Save copies the font for everyone. Activate it to use it in Looks.";

/// The width of the label column of a font's card.
pub const CARD_LABEL: usize = 9;

/// The label of a font's card before the styles the family has.
pub const CARD_STYLES: &str = "Styles";

/// The label of a font's card before its state.
pub const CARD_STATE: &str = "State";

/// The label of a font's card before the looks that use the font.
pub const CARD_USED_BY: &str = "Used by";

/// A font's card, where no look uses the font.
pub const NO_LOOK_USES: &str = "No look uses it.";

/// A font's state in one sentence, as its card says it: the state's word
/// first, then what it means and what a pick of the font does.
pub fn state_sentence(state: FontState) -> &'static str {
    match state {
        FontState::Ready => "Active in vtium. Available in Looks.",
        FontState::NotActive => "System font. Use in a look activates it.",
        FontState::InHome => {
            "User font. Save copies the font for everyone if you use it in a look."
        }
        FontState::TurnedOff => {
            "Turned off: root or this draft turned it off on purpose, and a pick leaves it off."
        }
        FontState::NotTrusted => {
            "Not trusted: a file of it fails the trust rule, so vtium does not draw it."
        }
        FontState::NotInstalled => "Not installed: no file of it is on this machine.",
    }
}

/// A look in the list under a font's card that the console draws.
pub fn this_console(look: &str) -> String {
    format!("{look}  this console")
}

/// `u` on a font's card when the configuration has no look to give the
/// font.
pub const NO_LOOK_TO_USE: &str = "This configuration has no look to use the font in.";

/// `u` on a font's card before vtium-config has read the active fonts.
pub const FONTS_NOT_READ: &str =
    "vtium-config is still reading the active fonts. Try again in a moment.";

/// The last line of a family's facts among the fonts for text: Enter
/// opens the font's card.
pub const CARD_HINT: &str = "[Enter] Open font card";
