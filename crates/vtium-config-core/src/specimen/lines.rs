//! The specimen's text: the lines in every locale, the line in a
//! locale's own script or letters, the detailed specimen's lines of what a
//! font covers, and its line of superscripts and subscripts.
//!
//! References:
//! - ADR-1201 D4, D9: the specimen's lines and the detailed specimen's.
//! - ADR-1202 D14: the line of superscripts and subscripts.

use vtium_font::Script;

#[cfg(doc)]
use super::Summary;

/// The specimen's lines in every locale: Latin, digits and box drawing.
pub const LINES: [&str; 3] = [
    "The quick brown fox jumps", // not on screen: a specimen line, drawn for its characters
    "over the lazy dog 0123456789", // not on screen: a specimen line, drawn for its characters
    "┌──┬──┐ ├──┼──┤ └──┴──┘ ░▒▓█",
];

/// A line in the locale's script or letters, by the locale's language, as
/// `LANG` writes it before `_`, `.` or `@`. Each is a sentence that holds
/// the letters a reader of the language looks for. Only scripts whose
/// characters each take cells of their own are here: a script that joins
/// or stacks its letters, such as Arabic, Hebrew's points, Thai or
/// Devanagari, needs the specimen to shape clusters, which it does not
/// yet, so those locales get no line.
const LOCALE_LINES: [(&[&str], &str); 13] = [
    (
        &["ru", "uk", "be", "bg", "mk", "sr", "kk", "ky", "mn", "tg"],
        "Съешь же ещё этих мягких французских булок", // not on screen: a specimen line, drawn for its characters
    ),
    (&["el"], "Ξεσκεπάζω την ψυχοφθόρα βδελυγμία"), // not on screen: a specimen line, drawn for its characters
    (&["ja"], "いろはにほへと ちりぬるを 漢字"), // not on screen: a specimen line, drawn for its characters
    (&["zh"], "我能吞下玻璃而不伤身体"),
    (&["ko"], "다람쥐 헌 쳇바퀴에 타고파"), // not on screen: a specimen line, drawn for its characters
    (&["de"], "Zwölf Boxkämpfer jagen Viktor quer über den Deich"), // not on screen: a specimen line, drawn for its characters
    (
        &["fr"],
        "Voix ambiguë d'un cœur qui au zéphyr préfère les jattes", // not on screen: a specimen line, drawn for its characters
    ),
    (
        &["es"],
        "El pingüino Wenceslao hizo kilómetros bajo la lluvia", // not on screen: a specimen line, drawn for its characters
    ),
    (&["pt"], "Luís argüia à Júlia que brações, fé, chá, óxido"), // not on screen: a specimen line, drawn for its characters
    (&["pl"], "Pchnąć w tę łódź jeża lub ośm skrzyń fig"), // not on screen: a specimen line, drawn for its characters
    (&["cs", "sk"], "Příliš žluťoučký kůň úpěl ďábelské ódy"), // not on screen: a specimen line, drawn for its characters
    (&["tr"], "Pijamalı hasta yağız şoföre çabucak güvendi"), // not on screen: a specimen line, drawn for its characters
    (&["vi"], "Tiếng Việt có dấu: đ ơ ư ă â ê ô"), // not on screen: a specimen line, drawn for its characters
];

/// The specimen's lines for `locale`, as `LANG` or `LC_ALL` names it:
/// [`LINES`], then the locale's line where it has one.
pub fn lines(locale: &str) -> Vec<&'static str> {
    let language = locale.split(['_', '.', '@']).next().unwrap_or_default();
    let own = LOCALE_LINES
        .iter()
        .find(|(languages, _)| languages.contains(&language))
        .map(|(_, line)| *line);
    LINES.iter().copied().chain(own).collect()
}

/// The detailed specimen's lines (ADR-1201 D4, D9): what a font covers,
/// line by line: printable ASCII; Latin letters with accents, and
/// punctuation; box drawing and block elements; common symbols and
/// arrows; Powerline's symbols; then Greek, Cyrillic, CJK and emoji. Each
/// line fits in 40 cells.
pub const DETAIL: [&str; 13] = [
    " !\"#$%&'()*+,-./0123456789:;<=>?",
    "@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_",
    "`abcdefghijklmnopqrstuvwxyz{|}~",
    "ÀÁÂÄÅÆÇÈÉÊËÍÎÏÑÓÔÖØÚÜÝß àáâäåæçèéêëíîïñ", // not on screen: a specimen line, drawn for its characters
    "óôöøúüýÿ ŁłŒœŠšŽžĞğİıŞş ¡¿«»“”‘’„–—…•", // not on screen: a specimen line, drawn for its characters
    "┌─┬─┐ ╔═╦═╗ ╭─╮ ┏━┳━┓ ░▒▓█ ▀▄▌▐ ▖▗▘▝",
    "├─┼─┤ ╠═╬═╣ ╰─╯ ┗━┻━┛ ■□▪▫ ▲▼◆◇○●",
    "€£¥¢§¶©®™°±×÷µ ←↑→↓↔↕⇐⇒ ✓✗★☆♠♣♥♦",
    "\u{e0a0} \u{e0a1} \u{e0a2} \u{e0b0} \u{e0b1} \u{e0b2} \u{e0b3} \u{e0b4} \u{e0b6}",
    "Αα Ββ Γγ Δδ Λλ Ξξ Ππ Σσ Φφ Ψψ Ωω", // not on screen: a specimen line, drawn for its characters
    "Аа Бб Вв Гг Дд Жж Ии Лл Фф Щщ Ыы Яя", // not on screen: a specimen line, drawn for its characters
    "日本語 中文 한국어 ひらがな カタカナ", // not on screen: a specimen line, drawn for its characters
    "😀 😂 👍 🎉 🚀 🌍 🔥 ✨ ❤",
];

/// The detailed specimen's line of superscripts and subscripts, drawn
/// after its other lines (ADR-1202 D14): each run of its text and the
/// script the run is drawn in, so the digits of x2 + y2 = z2 are
/// superscripts and the digits of H2O and CO2 are subscripts. Every
/// character of it is in printable ASCII, which [`DETAIL`] already holds,
/// so the line adds no character to the ones the preview counts. Its
/// superscripts and subscripts are all the digit 2, which one source
/// draws and makes small in one way, so the caption names one way
/// ([`Summary::script`]).
pub const SCRIPT_LINE: [(&str, Script); 10] = [
    ("x", Script::Baseline),
    ("2", Script::Super),
    (" + y", Script::Baseline),
    ("2", Script::Super),
    (" = z", Script::Baseline),
    ("2", Script::Super),
    ("   H", Script::Baseline),
    ("2", Script::Sub),
    ("O   CO", Script::Baseline), // not on screen: a specimen line, drawn for its characters
    ("2", Script::Sub),
];

/// [`SCRIPT_LINE`]'s characters, each with its script.
pub(super) fn script_line() -> Vec<(char, Script)> {
    SCRIPT_LINE
        .iter()
        .flat_map(|&(run, script)| run.chars().map(move |c| (c, script)))
        .collect()
}

/// The characters [`SCRIPT_LINE`] draws in `script`, each once, in order.
pub(super) fn script_characters(script: Script) -> Vec<char> {
    let mut seen = Vec::new();
    for (c, s) in script_line() {
        if s == script && !seen.contains(&c) {
            seen.push(c);
        }
    }
    seen
}

/// The characters of `lines`, each once, in order.
pub(super) fn characters(lines: &[&str]) -> Vec<char> {
    let mut seen = Vec::new();
    for c in lines.iter().flat_map(|l| l.chars()) {
        if c != ' ' && !seen.contains(&c) {
            seen.push(c);
        }
    }
    seen
}

/// The detailed specimen's lines of text for `locale`: [`DETAIL`], then
/// the locale's line where it has one. [`SCRIPT_LINE`] follows them in
/// the specimen. The picture of the detailed specimen and the Fonts
/// view's preview in a vtium console both take their lines from here
/// (ADR-1201 D4).
pub fn detail_lines(locale: &str) -> Vec<&'static str> {
    let own = lines(locale).into_iter().skip(LINES.len());
    DETAIL.into_iter().chain(own).collect()
}

/// `lines` as cells of a character and its script: none of them a
/// superscript or subscript.
pub(super) fn plain(lines: &[&str]) -> Vec<Vec<(char, Script)>> {
    lines
        .iter()
        .map(|l| l.chars().map(|c| (c, Script::Baseline)).collect())
        .collect()
}

/// Extra characters come from a face's character map when it covers a
/// script outside the sample collection, or only symbols.
fn mapped(face: &crate::describe::Face, writing: Option<Filter>) -> String {
    face.coverage
        .iter()
        .flat_map(|&(lo, hi)| lo..=hi)
        .filter_map(char::from_u32)
        .filter(|&c| !c.is_control() && !c.is_whitespace() && vtium_term::cluster_width(&[c]) > 0)
        .filter(|&c| writing.is_none_or(|w| w.matches_char(c)))
        .filter(|&c| writing.is_some() || !DETAIL.iter().any(|line| line.contains(c)))
        .take(32)
        .collect()
}

use crate::found::fonts::Filter;
use crate::preview::Article;
use vtium_script_samples::{Attribute, alphabet, attribute, terminal};

fn feature_lines(group: Filter) -> &'static [&'static str] {
    use crate::describe::Group;
    attribute(match group {
        Filter::Bitmap => Attribute::Bitmap,
        Filter::Outline => Attribute::Outline,
        Filter::Monospaced => Attribute::Monospaced,
        Filter::Proportional => Attribute::Proportional,
        Filter::Group(Group::NerdFonts) => Attribute::NerdFonts,
        Filter::Group(Group::Powerline) => Attribute::Powerline,
        Filter::Group(Group::ColorEmoji) => Attribute::ColorEmoji,
        Filter::Group(Group::BoxDrawing) => Attribute::BoxDrawing,
        Filter::Legacy => Attribute::Legacy,
        _ => return &[],
    })
}

/// Give each group three rows in a six-row pane. Keep the chosen
/// script first and the box drawing rows together. The order of the groups in
/// the list does not affect the sample.
pub(crate) fn sample_text(article: Article, face: Option<&crate::describe::Face>) -> String {
    let Article::Matched { writing, feature } = article else {
        return face
            .filter(|f| !f.scripts.contains(&"Latin"))
            .map(|f| mapped(f, None))
            .unwrap_or_default();
    };
    let script = match writing {
        Some(Filter::Script(name)) => alphabet(name),
        Some(Filter::Cjk) => alphabet("CJK"),
        _ => &[],
    };
    let mut lines = Vec::new();
    let fallback = face
        .filter(|f| script.is_empty() && (writing.is_some() || !f.scripts.contains(&"Latin")))
        .map(|f| mapped(f, writing));
    if writing.is_some() {
        lines.extend(fallback.as_deref());
    }
    let property = feature.map_or(&[][..], feature_lines);
    lines.extend(script.iter().copied().take(3));
    lines.extend(property.iter().copied().take(3));
    lines.extend(script.iter().copied().skip(3));
    lines.extend(property.iter().copied().skip(3));
    if writing.is_none() {
        lines.extend(fallback.as_deref());
    }
    lines.join("\n")
}

/// Pack the selected sample into the available columns. Keep spaces in
/// aligned rows and skip glyphs that the face cannot draw.
pub(super) fn for_fonts(
    faces: &[vtium_font::set::SetFace],
    lines: &[&str],
    extra: &str,
    width: u32,
) -> Vec<Vec<(char, Script)>> {
    use vtium_font::Face;
    let Some(face) = faces.first() else {
        return Vec::new();
    };
    let cols = usize::try_from(width.checked_div(face.cell().width).unwrap_or(0)).unwrap_or(0);
    let has = |c| faces.iter().any(|f| f.has_glyph(c));
    let mut rows = Vec::new();
    let mut add = |line: &str| {
        let kept: String = line.chars().filter(|&c| c == ' ' || has(c)).collect();
        let text = kept.trim_end();
        if text.is_empty() {
            return;
        }
        if vtium_config_widgets::canvas::cells(text) <= cols {
            rows.push(text.to_owned());
        } else {
            rows.extend(super::card::wrap(
                text,
                cols,
                usize::MAX,
                vtium_term::ClusterWidth::Double,
            ));
        }
    };
    for line in extra.lines() {
        add(line);
    }
    for line in terminal() {
        add(line);
    }
    for line in lines.iter().skip(DETAIL.len()) {
        add(line);
    }
    for line in DETAIL.iter().skip(3) {
        add(line);
    }
    let mut lines = plain(&rows.iter().map(String::as_str).collect::<Vec<_>>());
    if script_line().iter().all(|&(c, _)| c == ' ' || has(c)) {
        lines.push(script_line());
    }
    lines
}
