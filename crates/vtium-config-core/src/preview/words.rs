//! The words of the previews: the line beside a picture, the line in place
//! of one, and the full text behind each line, which F1 opens, and the
//! words of the sample screen the console's picture shows. Each line is
//! one line on the screen, and what it leaves out goes behind it.
//!
//! References:
//! - crates/AGENTS.md, "Strings on screen", rules 7 and 8: one line where a paragraph was, and keys in brackets.
//! - ADR-1201 D4: the picture of the console and the line beside it.

use std::fmt::Display;

use vtium_font::Cell;

use crate::made::Made;
use crate::specimen::Summary;
use crate::ui::Message;

/// Keep the reason behind the short line when the message row changes.
pub fn unavailable(why: &str) -> Message {
    with_more("No preview.".to_owned(), why.to_owned())
}

/// A line with nothing behind it.
fn line(text: String) -> Message {
    Message {
        line: text,
        more: None,
    }
}

/// A line, and the full text behind it.
fn with_more(text: String, more: String) -> Message {
    Message {
        line: text,
        more: Some(more),
    }
}

/// The display a caption names: the one found, or the one assumed where
/// none is connected.
fn display_words((w, h): (u32, u32), assumed: bool) -> String {
    if assumed {
        format!("an assumed {w}×{h} display because none is connected")
    } else {
        format!("this {w}×{h} display")
    }
}

/// The line beside a picture of the console: the font, its size, the
/// character cell and the grid that cell gives on the display.
pub fn caption(
    font: &str,
    points: u32,
    display: (u32, u32),
    assumed: bool,
    cell: Cell,
    grid: (usize, usize),
) -> Message {
    let display = display_words(display, assumed);
    let (w, h) = (cell.width, cell.height);
    let (cols, rows) = grid;
    let size = if points == 0 {
        "automatic size".to_owned()
    } else {
        format!("{points} pt")
    };
    let full = format!(
        "{font} at {size} on {display}: {w}×{h} px character cells, {cols}×{rows} characters."
    );
    if super::is_file(font) {
        with_more(
            format!("Sample at {size} · {w}×{h} px cells · {cols}×{rows} characters on {display}"),
            full,
        )
    } else {
        line(full)
    }
}

/// The line of `font` at `points` where no picture goes with it, such as
/// under a look's open card in a terminal that shows no pictures: the cell
/// and the grid that the font helper's summary `s` gives.
pub fn size_summary(font: &str, points: u32, s: &Summary) -> Message {
    let (w, h) = (s.cell.width, s.cell.height);
    let grid = s
        .grid
        .map(|(cols, rows)| format!(", {cols}×{rows} characters"))
        .unwrap_or_default();
    line(format!(
        "{font} at {points} pt: {w}×{h} px character cells{grid}."
    ))
}

/// How to see the configured size beside the sample on the Fonts tab.
pub const DETAIL_MARKS: &str = "[p] shows the console at actual size.";

/// The line beside the detailed specimen of `font` at `points`, with what
/// the font helper's summary of it says once that has come.
pub fn detail_caption(
    font: &str,
    points: u32,
    summary: Option<&Summary>,
    display: (u32, u32),
    assumed: bool,
) -> Message {
    let Some(s) = summary else {
        return with_more(
            format!("Console at {points} pt."),
            format!("{font} at {points} pt. {DETAIL_MARKS}"),
        );
    };
    let grid = s
        .grid
        .map(|(c, r)| format!(", {c}×{r} characters"))
        .unwrap_or_default();
    let script = s.script.as_ref().map(script_after).unwrap_or_default();
    let display = display_words(display, assumed);
    let (w, h, covered, of) = (s.cell.width, s.cell.height, s.covered, s.of);
    with_more(
        format!(
            "Sample fitted · Console at {points} pt · {w}×{h} px{grid} · {covered}/{of} glyphs"
        ),
        format!(
            "The sample fits the frame. With {font} at {points} pt on {display}, each character cell is {w}×{h} pixels{grid}. The font can show {covered} of the {of} characters tested.{script} {DETAIL_MARKS}"
        ),
    )
}

/// [`script_caption`] after a space, as the full texts end with it.
fn script_after(made: &Made) -> String {
    let caption = script_caption(made);
    format!(" {caption}")
}

/// How the font makes the superscripts and subscripts of the detailed
/// specimen's last line (ADR-1202 D14): the way the font helper made them,
/// `made`, in the reader's words.
pub fn script_caption(made: &Made) -> String {
    match made {
        Made::Outline => "vtium draws superscripts and subscripts from this font's outlines, at two thirds of the font's size.".to_owned(),
        Made::Color => "Superscripts and subscripts in color are this font's color images, scaled smoothly to two thirds of their size.".to_owned(),
        Made::Multiple { normal, small: 1 } => format!(
            "Superscripts and subscripts come from this font at its own size. vtium draws the other characters at {normal} times that size."
        ),
        Made::Multiple { normal, small } => format!(
            "Superscripts and subscripts come from this font at {small} times its size. vtium draws the other characters at {normal} times the font's size."
        ),
        Made::Height { height, multiple: 1 } => format!(
            "Superscripts and subscripts come from this font's {height}-pixel size, a smaller size in the same font file."
        ),
        Made::Height { height, multiple } => format!(
            "Superscripts and subscripts come from this font's {height}-pixel size, a smaller size in the same font file. vtium draws them at {multiple} times that size."
        ),
        Made::Named { spelling, height, multiple: 1 } => {
            let font = font_name(spelling);
            format!(
                "Superscripts and subscripts come from {font} at {height} pixels, a smaller size of this font that the font set names."
            )
        }
        Made::Named { spelling, height, multiple } => {
            let font = font_name(spelling);
            format!(
                "Superscripts and subscripts come from {font} at {height} pixels, a smaller size of this font that the font set names. vtium draws them at {multiple} times that size."
            )
        }
        Made::Scaled => "Superscripts and subscripts are this font's own characters, scaled to two thirds of their size. The edges stay sharp, because each pixel stays fully on or fully off.".to_owned(),
    }
}

/// The name a person knows a font set's `script-source=` font by: a kbd
/// font's name, or the file name of a font named by its path.
fn font_name(spelling: &str) -> &str {
    let named = spelling.split_once(':').map_or(spelling, |(_, rest)| rest);
    named
        .rsplit('/')
        .next()
        .filter(|n| !n.is_empty())
        .unwrap_or(named)
}

/// The line in place of a picture of a look, where this terminal shows
/// none: the font helper's summary of the look's font at its size, once it
/// has come, with the character cell and the grid that size gives.
pub fn no_pictures(summary: Option<&Result<Summary, String>>) -> Message {
    let start = "This terminal shows no pictures";
    match summary {
        None => line(format!("{start}.")),
        Some(Err(why)) => line(format!("{start}. vtium cannot use this size: {why}")),
        Some(Ok(s)) => {
            let grid = grid(s);
            let (w, h, covered, of) = (s.cell.width, s.cell.height, s.covered, s.of);
            with_more(
                format!(
                    "{start}: {w}×{h} px character cells{grid}; the font can show {covered} of the {of} characters."
                ),
                described(s),
            )
        }
    }
}

/// The line in place of a picture of a font on the Fonts tab, where this
/// terminal shows none, once the font helper's summary has come: how many
/// of the sample characters the font can show, which a person picks a
/// font by. The character cell and the grid, which no look sets there,
/// wait behind F1 with the rest of the summary.
///
/// References:
/// - The UI spec's rules on every screen, rule 20 (docs/design-notes/vtium-config/ui-spec/every-screen.md): enough to decide, details on request.
pub fn font_no_pictures(summary: Option<&Result<Summary, String>>) -> Message {
    let start = "This terminal shows no pictures";
    match summary {
        Some(Ok(s)) => {
            let (covered, of) = (s.covered, s.of);
            with_more(
                format!("{start}. The font can show {covered} of the {of} sample characters."),
                described(s),
            )
        }
        other => no_pictures(other),
    }
}

/// `, C×R characters` for the grid of `s`, where it has one.
fn grid(s: &Summary) -> String {
    s.grid
        .map(|(c, r)| format!(", {c}×{r} characters"))
        .unwrap_or_default()
}

/// The full text behind a line in place of a picture: the font helper's
/// whole summary of the font at the size.
fn described(s: &Summary) -> String {
    let start = "This terminal shows no pictures";
    let grid = grid(s);
    let script = s.script.as_ref().map(script_after).unwrap_or_default();
    let (w, h, covered, of) = (s.cell.width, s.cell.height, s.covered, s.of);
    format!(
        "{start}. Here is a written description instead. With this font and size, each character cell is {w}×{h} pixels{grid}. The font can show {covered} of the {of} characters in the preview.{script}"
    )
}

/// The message where measuring a font or drawing its picture failed.
pub fn no_picture(why: impl Display) -> String {
    format!("No picture of the console: {why}")
}

/// The line beside the console's own preview of the font set that the
/// console draws now, `font` where it said which.
pub fn console_font_caption(font: Option<&str>) -> Message {
    let font = match font {
        Some(f) => format!("{f}, its current font"),
        None => "its current font".to_owned(),
    };
    line(format!(
        "The console draws this sample in {font}. [u] on a look uses that look's font set."
    ))
}

/// The line beside the console's text when the helper cannot read the font.
pub const CONSOLE_SIZE_CAPTION: &str = "Save applies a size to the consoles at once.";

/// What F1 opens behind [`CONSOLE_SIZE_CAPTION`]: why the preview does
/// not show the size, and that a Save, which reloads the running
/// consoles, applies it.
pub const CONSOLE_SIZE_MORE: &str = "The console draws this preview in its current font and size. Save applies a new size to the consoles at once.";

/// The line beside the Looks tab's preview in a vtium console that shows
/// no pictures, where the console's own text stands in for the picture
/// of the look; short, so it fits the row at 80 columns.
pub const LOOK_NO_PICTURES: &str = "Pictures need a terminal with kitty graphics.";

/// What F1 opens behind [`LOOK_NO_PICTURES`]: what the preview shows in
/// place of the picture, what the picture needs, and that a Save, which
/// reloads the running consoles, applies a size.
pub const LOOK_NO_PICTURES_MORE: &str = "This console cannot display images, so the preview uses the current console font and size. To preview the look's font set, size, and color scheme, use a terminal that supports kitty graphics. Saving applies the new size to the consoles immediately.";

/// The line beside the console's own preview of the font set `name`,
/// which only the document adds. The console reads only installed font
/// sets, so Use can apply a look in it once the document is saved. Under a list of
/// sizes, `sized`, the full text also says when a size takes effect.
pub fn console_caption_in_document(name: &str, sized: bool) -> Message {
    let size = if sized {
        " Save applies a new size to the consoles at once."
    } else {
        ""
    };
    with_more(
        format!("Font set {name} is unsaved. Press [Ctrl+S] to save and install it."),
        format!(
            "The console draws this sample in its current font. The font set {name} is in the document and is not saved yet. After [Ctrl+S] Save installs the font set, [u] can use a look with that font set.{size}"
        ),
    )
}

/// The Effects tab's line where this terminal shows no pictures.
pub const EFFECT_NO_PICTURES: &str =
    "This terminal cannot display images, so effects cannot be previewed here.";

/// The Effects tab's line where no font can be read.
pub const EFFECT_NO_FONT: &str =
    "Cannot display the preview. vtium-config could not read any of the fonts.";

/// The Effects tab's line where the picture has no room.
pub const EFFECT_NO_ROOM: &str = "The terminal is too small to show the preview.";

/// The Effects tab's line where the picture failed; the message says why.
pub const EFFECT_NOT_DRAWN: &str = "vtium-config cannot draw the preview of this effect.";

/// The line beside the picture of the filter line or of No filter.
pub const EFFECT_PLAIN: &str = "Preview of the sample screen without filters.";

/// The line beside the picture through the vtlook `name`.
pub fn effect_vtlook(name: &str) -> String {
    format!("Preview of the sample screen with vtlook {name}.")
}

/// The line beside the picture through the color map `name`.
pub fn effect_map(name: &str) -> String {
    format!("Preview of the sample screen with color map {name}.")
}

/// The line beside the picture through the vtlook `name`, which leaves
/// out the spatial filters `left_out`. Where `no_gpu` is true, no GL
/// context opens here, so the picture shows what the console's CPU path
/// draws; otherwise the filters left out have no active shader file.
pub fn effect_left_out(name: &str, left_out: &[String], no_gpu: bool) -> Message {
    let filters = list(left_out);
    let gpu = !no_gpu;
    if gpu && left_out.len() == 1 {
        with_more(
            format!(
                "The preview of vtlook {name} omits {filters} because the filter has no active shader file."
            ),
            format!(
                "The sample screen uses vtlook {name}. Both the preview and the console omit {filters} because the filter has no active shader file."
            ),
        )
    } else if gpu {
        with_more(
            format!(
                "The preview of vtlook {name} omits {filters} because these filters have no active shader files."
            ),
            format!(
                "The sample screen uses vtlook {name}. Both the preview and the console omit {filters} because these filters have no active shader files."
            ),
        )
    } else {
        with_more(
            format!("No GPU here: the picture shows the vtlook {name} without {filters}."),
            format!(
                "No GPU is available. The preview uses the same CPU rendering as the console for vtlook {name}. The preview includes the color filters, scanlines, and mask but omits {filters}."
            ),
        )
    }
}

/// The names `names` as a sentence lists them: "a", "a and b", "a, b and
/// c".
fn list(names: &[String]) -> String {
    match names.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => {
            let rest = rest.join(", ");
            format!("{rest} and {last}")
        }
    }
}

/// What the full text adds in a vtium console that draws its own vtlook
/// `name`, which the console applies to the picture as well.
pub fn effect_console_vtlook(name: &str) -> String {
    format!("This console draws the picture through its own vtlook {name} as well.")
}

/// Why the picture leaves out a shader.
pub const EFFECT_SHADER: &str =
    "The preview omits this shader. To see it, preview a vtlook that uses it.";

/// Why vtium cannot use a color map in the person's own folder, after
/// "a color map that" in the line beside the picture.
pub const MAP_OWN: &str = "is in your own folder";

/// Why vtium cannot use a color map that is not active, after "a color
/// map that" in the line beside the picture.
pub const MAP_INACTIVE: &str = "is not active";

/// Why vtium cannot use a color map that fails the trust rule, after "a
/// color map that" in the line beside the picture.
pub const MAP_UNTRUSTED: &str = "fails the trust rule";

/// Why vtium cannot use a color map a vtlook names and no file holds,
/// after the map's name in the line beside the picture.
pub const MAP_MISSING: &str = "is not installed";

/// Why the picture leaves out the highlighted color map, which `why`.
pub fn map_unusable(why: &str) -> String {
    if why == MAP_OWN {
        format!("The preview omits this color map. vtium cannot use a color map that {why}.")
    } else {
        format!("The preview omits this color map. vtium treats a color map that {why} as missing.")
    }
}

/// Why the picture leaves out a vtlook that does not read, with the
/// reader's first error.
pub fn effect_vtlook_broken(error: &str) -> Message {
    with_more(
        "The preview uses the built-in vtlook because this vtlook contains an error.".to_owned(),
        format!("This vtlook contains an error. vtium uses the built-in vtlook instead. {error}"),
    )
}

/// Why the picture leaves out a vtlook that names the color map `map`,
/// which `why`.
pub fn vtlook_map_unusable(map: &str, why: &str) -> String {
    format!("The preview uses the built-in vtlook because this vtlook's color map {map} {why}.")
}

/// The line beside a picture of an effect of kind `what` that vtium could
/// not read, with the reader's first error, its file and line first.
pub fn effect_failed(what: &str, error: &str) -> Message {
    let error = error.trim_end_matches('.');
    let instead = if what == "vtlook" {
        " vtium draws the built-in vtlook in place of this vtlook."
    } else {
        ""
    };
    with_more(
        format!("vtium cannot read this {what}. The preview omits the {what}."),
        format!(
            "vtium cannot read this {what}. The preview omits the {what} due to this error: {error}.{instead}"
        ),
    )
}

/// The line beside a pointer theme's box where this terminal shows no
/// pictures.
pub const POINTERS_IN_WORDS: &str =
    "This terminal cannot display images, so the box lists the theme's pointer names.";

/// The line beside a pointer theme's box where the picture has no room.
pub const POINTERS_NO_ROOM: &str = "The terminal is too small to show the pointers.";

/// The line beside a pointer theme's box where the picture failed; the
/// message says why.
pub const POINTERS_NOT_DRAWN: &str = "vtium-config cannot draw this theme's pointers.";

/// The message where the font helper drew no picture of the pointers.
pub fn no_pointer_picture(why: impl Display) -> String {
    format!("Cannot preview the pointers: {why}")
}

/// `words` as a list: "a", "a and b", "a, b and c".
fn listed(words: &[&str]) -> String {
    match words {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => {
            let rest = rest.join(", ");
            format!("{rest} and {last}")
        }
    }
}

/// The line beside a pointer theme's picture names the shapes and,
/// once the picture has come, what came of
/// each. A shape the theme has no picture of is the one the console draws
/// its own picture for, and the full text says why the font helper
/// refused any.
pub fn pointers_caption(
    shapes: Option<&[(vtium_term::PointerShape, crate::specimen::pointers::Got)]>,
) -> Message {
    use crate::specimen::pointers::{Got, SHAPES};
    let got = |shape| shapes.and_then(|s| s.iter().find(|(at, _)| *at == shape).map(|(_, g)| g));
    let (drawn, own): (Vec<_>, Vec<_>) = SHAPES
        .iter()
        .partition(|(shape, _)| got(*shape).is_none_or(|g| *g == Got::Drawn));
    let words = |list: Vec<&(vtium_term::PointerShape, &'static str)>| {
        listed(&list.iter().map(|(_, w)| *w).collect::<Vec<_>>())
    };
    let refused: Vec<String> = SHAPES
        .iter()
        .filter_map(|(shape, word)| match got(*shape) {
            Some(Got::Refused(why)) => Some(format!(
                "vtium-config cannot draw the theme's {word}: {why}."
            )),
            _ => None,
        })
        .collect();
    let mut text = if drawn.is_empty() {
        "The theme has none of the five pointers".to_owned()
    } else {
        let drawn = words(drawn);
        format!("Sample: {drawn}")
    };
    if !own.is_empty() {
        let own = words(own);
        text.push_str(&format!(". vtium draws its own {own}"));
    }
    text.push('.');
    if refused.is_empty() {
        line(text)
    } else {
        let refused = refused.join(" ");
        let more = format!("{text} {refused}");
        with_more(text, more)
    }
}

/// The bold words of the sample screen's line of styles.
pub const SAMPLE_BOLD: &str = "Bold text";

/// The italic words of the sample screen's line of styles, after " and ".
pub const SAMPLE_ITALIC: &str = "italic text";

/// The end of the sample screen's line of styles, after the italic words,
/// its first blank included.
pub const SAMPLE_PLAIN: &str = " beside plain text.";

/// The sample screen's line of accented letters.
pub const SAMPLE_ACCENTS: &str = "Accents: café, naïve, Ångström, Straße, žluťoučký";

/// A small file transfer in a text interface. The first two lines stand
/// alone in a short scheme preview. Keep each line within 40 cells.
pub fn interface_rows() -> Vec<vtium_config_widgets::canvas::Row> {
    use vtium_config_widgets::canvas::span;
    use vtium_config_widgets::color::{Color::*, Style};
    let plain = Style::PLAIN;
    let c = Style::text;
    let link = Style {
        underline: true,
        ..c(BrightCyan)
    };
    let strong = Style {
        bold: true,
        ..plain
    };
    let hint = Style {
        italic: true,
        ..c(Yellow)
    };
    let mut rows = vec![
        vec![
            span(" ~/notes ", c(BrightGreen)),
            span(" todo.txt ", plain.reversed()),
            span("  ", plain),
            span("Open folder", link),
        ],
        vec![
            span(" Copying   ", strong),
            span("████████████", c(Green)),
            span("░░░░", c(Grey)),
            span("  75% ", c(BrightWhite)),
        ],
        vec![
            span("  ✓ ", c(BrightGreen)),
            span("plan.txt       ", plain),
            span("complete", c(Green)),
        ],
        vec![
            span("  ! ", c(BrightYellow)),
            span("draft.md       ", plain),
            span("newer copy", hint),
        ],
        vec![
            span("  × ", c(BrightRed)),
            span("budget.csv     ", plain),
            span("access denied", c(Red)),
        ],
        vec![
            span("    ", plain),
            span("Retry", link),
            span("   ", plain),
            span("Skip", link),
            span("   ", plain),
            span(" View log ", c(Magenta).reversed()),
        ],
        vec![span("────────────────────────────────────", c(Grey))],
        vec![
            span(" ~/notes $ ", c(Cyan)),
            span("ls -l ", strong),
            span("drafts/ ", c(BrightMagenta)),
            span("build.sh", c(BrightGreen)),
        ],
    ];
    // A scheme with a light background needs one continuous panel.
    for row in &mut rows {
        let used: usize = row
            .iter()
            .map(|s| vtium_config_widgets::canvas::cells(&s.text))
            .sum();
        row.push(span(" ".repeat(36usize.saturating_sub(used)), plain));
    }
    rows
}

/// The rows of the test card in Looks. Labels line up at column 13.
pub const REGULAR: &str = "Regular     ";
/// The bold row on the test card.
pub const BOLD: &str = "Bold        ";
/// The italic row on the test card.
pub const ITALIC: &str = "Italic      ";
/// The bold italic row on the test card.
pub const BOLD_ITALIC: &str = "Bold italic ";
/// The letters to compare in each style.
pub const TEST_TEXT: &str = "Aa Gg 0O 1Il  café  Σσς  Жж";
/// The shell command on the test card.
pub const TERMINAL: &str = "Terminal    ";
/// The icons from Nerd Fonts.
pub const ICONS: &str = "Icons       ";
/// The separators in a shell prompt.
pub const SEPARATORS: &str = "Powerline   ";
/// The emoji sample on the test card.
pub const EMOJI: &str = "Emoji       ";
/// The block characters for legacy computing.
pub const LEGACY: &str = "Legacy      ";
/// The sample alphabets on the test card in Looks.
pub const TEST_SCRIPTS: [&str; 9] = [
    "Latin", "Greek", "Cyrillic", "CJK", "Braille", "Armenian", "Georgian", "Arabic", "Hebrew",
];

#[cfg(test)]
mod tests {
    use super::*;

    // ADR-1202 D14: the caption under the line of superscripts and
    // subscripts says how the font makes them, each way in words of its
    // own, and names the font a script-source= line gives
    // covers: sgr.script
    #[test]
    fn the_script_caption_names_each_way() {
        let cases = [
            (
                Made::Outline,
                "vtium draws superscripts and subscripts from this font's outlines, at two thirds of the font's size.",
            ),
            (
                Made::Color,
                "Superscripts and subscripts in color are this font's color images, scaled smoothly to two thirds of their size.",
            ),
            (
                Made::Multiple {
                    normal: 2,
                    small: 1,
                },
                "Superscripts and subscripts come from this font at its own size. vtium draws the other characters at 2 times that size.",
            ),
            (
                Made::Multiple {
                    normal: 4,
                    small: 3,
                },
                "Superscripts and subscripts come from this font at 3 times its size. vtium draws the other characters at 4 times the font's size.",
            ),
            (
                Made::Height {
                    height: 8,
                    multiple: 1,
                },
                "Superscripts and subscripts come from this font's 8-pixel size, a smaller size in the same font file.",
            ),
            (
                Made::Height {
                    height: 8,
                    multiple: 2,
                },
                "Superscripts and subscripts come from this font's 8-pixel size, a smaller size in the same font file. vtium draws them at 2 times that size.",
            ),
            (
                Made::Named {
                    spelling: "kbd:ter-112n".to_owned(),
                    height: 12,
                    multiple: 1,
                },
                "Superscripts and subscripts come from ter-112n at 12 pixels, a smaller size of this font that the font set names.",
            ),
            (
                Made::Named {
                    spelling: "file:/usr/share/fonts/small/ter-u12n.psf.gz".to_owned(),
                    height: 12,
                    multiple: 2,
                },
                "Superscripts and subscripts come from ter-u12n.psf.gz at 12 pixels, a smaller size of this font that the font set names. vtium draws them at 2 times that size.",
            ),
            (
                Made::Scaled,
                "Superscripts and subscripts are this font's own characters, scaled to two thirds of their size. The edges stay sharp, because each pixel stays fully on or fully off.",
            ),
        ];
        for (made, want) in cases {
            assert_eq!(script_caption(&made), want, "{made:?}");
        }
    }

    // ADR-1202 D14: the line beside the detailed specimen, and the line in
    // place of a picture where the terminal shows none, say how the font
    // makes its superscripts and subscripts after what it covers; with no
    // superscript the font draws, they say nothing of them
    // covers: sgr.script
    #[test]
    fn the_font_captions_say_how_the_font_makes_superscripts() {
        let mut summary = Summary {
            cell: Cell {
                width: 8,
                height: 16,
            },
            grid: None,
            covered: 40,
            of: 51,
            script: Some(Made::Height {
                height: 8,
                multiple: 1,
            }),
        };
        let says = script_caption(&Made::Height {
            height: 8,
            multiple: 1,
        });
        let says = says.as_str();
        let detail = detail_caption("ega", 12, Some(&summary), (1920, 1080), false);
        let text = no_pictures(Some(&Ok(summary.clone())));
        for m in [&detail, &text] {
            let more = m.more.as_deref().unwrap_or_default();
            assert!(more.contains(says), "{more}");
            let covers = more.find("40 of the 51").unwrap_or(usize::MAX);
            assert!(covers < more.find(says).unwrap_or(0), "{more}");
        }
        summary.script = None;
        let detail = detail_caption("ega", 12, Some(&summary), (1920, 1080), false);
        let text = no_pictures(Some(&Ok(summary)));
        for m in [&detail, &text] {
            assert!(!m.line.contains("Superscripts"), "{}", m.line);
            let more = m.more.as_deref().unwrap_or_default();
            assert!(!more.contains("Superscripts"), "{more}");
        }
    }
}
