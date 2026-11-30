//! A picture of the console with a change applied: what the shot holds,
//! the effect it is drawn through, and the size of its picture in whole
//! character cells.
//!
//! References:
//! - ADR-1201 D4: the picture of the console with a change applied.
//! - ADR-1205 D8: the Effects tab previews an effect as a picture of the console with the effect applied.

use std::path::PathBuf;

use vtium_font::Cell;

#[cfg(doc)]
use super::PICTURE_MAX;
use super::Picture;
use super::draw::whole_cells;

/// A picture of the console with a change applied (ADR-1201 D4): the TUI's
/// screen laid out at the grid the change gives on the display, drawn in
/// the change's font at its cell, one pixel of the console to one pixel of
/// the picture, as many whole character cells of its content as `max`
/// holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shot {
    /// The font, a frit's name or a built-in font's.
    pub font: String,
    /// The pixel height the font is asked for.
    pub height: u32,
    /// The font's cell at that height, and the height its faces draw at.
    pub cell: Cell,
    pub face_height: u32,
    /// The display's size in pixels.
    pub display: (u32, u32),
    /// The columns and rows `cell` gives on `display`.
    pub grid: (usize, usize),
    /// The TUI's screen at `grid`.
    pub screen: Vec<vtium_config_widgets::canvas::Row>,
    /// The palette the draft's `palette` key names, and whether the TUI
    /// draws color at all.
    pub palette: String,
    pub color: bool,
    /// The most pixels the picture takes, across and down: the preview
    /// area.
    pub max: (u32, u32),
    /// The effect the picture is drawn through, which the Effects tab
    /// previews, or none.
    pub filter: Option<Filtered>,
}

/// An effect that a picture of the console is drawn through.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Filter {
    /// The vtlook `name`, read from its file `file`.
    Vtlook { name: String, file: PathBuf },
    /// The color map in the `.cube` file at this path.
    Cube(PathBuf),
}

/// An effect with the color maps the draft holds active, which are the
/// only `.cube` files the picture may read, as the console reads only the
/// files its batch lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Filtered {
    pub filter: Filter,
    pub active: Vec<PathBuf>,
}

/// What became of the effect that a picture was drawn through.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The picture shows the effect.
    Applied,
    /// The picture shows the effect's color filters, and leaves out its
    /// spatial filters, which only the GPU path draws.
    ColorOnly,
    /// vtium cannot build the effect's color table, for this reason, so
    /// the picture shows the console without it.
    Failed(String),
}

/// Draws `picture` through `filtered`, as the console draws its screen
/// through a vtlook's color table on the CPU path. The vtlook is read
/// under `trust`. Its `.cube` files, and a color map's own file, are read
/// from `looks` through the gate every resource passes: the batch of the
/// draft's active color maps, and `rule`. When vtium cannot build the
/// table, the picture stays as it is and the outcome says why.
///
/// A color map alone is read as a vtlook of one `cube` filter, so both
/// kinds of effect take the console's own path from file to table.
///
/// References:
/// - ADR-1205 D8: the Effects tab previews an effect as a picture of the console with the effect applied, and leaves the live console alone.
/// - ADR-1205 D4: a `.cube` file that the batch does not list, or that fails the trust rule, counts as missing.
/// - ADR-1304 D2, D3: one color table for every color filter, and the CPU path draws the color layer and skips the spatial one.
pub fn through(
    picture: &mut Picture,
    filtered: &Filtered,
    looks: &std::path::Path,
    trust: &vtium_settings::Trust,
    rule: vtium_settings::cullet::Rule,
) -> Outcome {
    use vtium_settings::batch::{Batch, Entry};
    use vtium_settings::vtlook;
    let gate = vtium_settings::cullet::Gate::new(
        rule,
        None,
        Batch::new(
            filtered
                .active
                .iter()
                .map(|p| Entry::Path(p.clone()))
                .collect(),
        ),
    );
    // the first error with its file and line, as `vtium check-config`
    // prints it
    let first = |failure: vtlook::Failure| {
        Outcome::Failed(
            failure
                .reports
                .first()
                .map_or_else(String::new, |r| format!("{}: {r}", r.at())),
        )
    };
    let (look, dir) = match &filtered.filter {
        Filter::Vtlook { name, file } => {
            let read = file.parent().map(|dir| vtlook::read(name, dir, trust));
            match read {
                Some(Ok(look)) => (look, looks.to_path_buf()),
                Some(Err(failure)) => return first(failure),
                None => return Outcome::Failed(file.display().to_string()),
            }
        }
        Filter::Cube(path) => {
            let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
                return Outcome::Failed(path.display().to_string());
            };
            let text = format!(
                "version = 1\n[color cube]\nfile = {}\n", // not on screen: a vtlook file's text
                name.to_string_lossy()
            );
            match vtlook::read_text(crate::words::COLOR_MAP, path, text.as_bytes()) {
                Ok(look) => (look, dir.to_path_buf()),
                Err(failure) => return first(failure),
            }
        }
    };
    drawn_through(picture, &look, &dir, &gate)
}

/// Draws `picture` through the vtlook `look`, which reads cleanly, as the
/// CPU path draws a frame: its color filters merged into one color table,
/// each `.cube` file read from `dir` through `gate`. The CPU path draws no
/// spatial filter, so a vtlook that holds any is shown in its colors
/// alone, and the outcome says so.
pub(super) fn drawn_through(
    picture: &mut Picture,
    look: &vtium_settings::vtlook::Vtlook,
    dir: &std::path::Path,
    gate: &vtium_settings::cullet::Gate,
) -> Outcome {
    use vtium_settings::vtlook;
    if !look.color.is_empty() {
        let cubes = vtlook::Cubes { dir, gate };
        let table = match vtlook::table_with(look, &cubes) {
            Ok(table) => table,
            Err(failure) => {
                return Outcome::Failed(
                    failure
                        .reports
                        .first()
                        .map_or_else(String::new, |r| format!("{}: {r}", r.at())),
                );
            }
        };
        if let Err(e) = map_pixels(picture, &table) {
            return Outcome::Failed(e.to_string());
        }
    }
    if look.spatial.is_empty() {
        Outcome::Applied
    } else {
        Outcome::ColorOnly
    }
}

/// Maps each pixel of `picture` through `table`, keeping its alpha.
fn map_pixels(
    picture: &mut Picture,
    table: &vtium_render::filter::Table,
) -> Result<(), std::collections::TryReserveError> {
    let mut lookup = vtium_render::filter::Lookup::new(table)?;
    for [r, g, b, _] in picture.rgba.as_chunks_mut::<4>().0 {
        let from = u32::from(*r) << 16 | u32::from(*g) << 8 | u32::from(*b);
        let [_, nr, ng, nb] = lookup.map(from).to_be_bytes();
        (*r, *g, *b) = (nr, ng, nb);
    }
    Ok(())
}

/// The size of the picture of `shot`, as the detailed specimen is sized:
/// whole character cells of the screen's content, from its top left, as
/// many columns and rows as the shot's `max` holds and at most
/// [`PICTURE_MAX`] (see `whole_cells`). Each glyph keeps its own pixel
/// size, so a bigger cell gives a bigger picture.
pub fn shown(shot: &Shot) -> Result<(u32, u32), String> {
    let (cell, (dw, dh)) = (shot.cell, shot.display);
    if cell.width == 0 || cell.height == 0 || dw == 0 || dh == 0 {
        return Err(crate::words::TOO_LARGE_FOR_PREVIEW.to_owned());
    }
    whole_cells(cell, content(shot), shot.max)
}

/// The columns and rows of `shot`'s screen that hold something to see:
/// to the last character that is not a blank, or that has a background of
/// its own, on any row, and to the last row with one; at least one of
/// each, and at most the grid.
fn content(shot: &Shot) -> (u32, u32) {
    let (mut cols, mut rows) = (0usize, 0usize);
    for (row, line) in shot.screen.iter().take(shot.grid.1).enumerate() {
        let mut col = 0usize;
        for span in line {
            let filled = span.style.bg.is_some() || span.style.reverse;
            for c in shown_text(span).chars() {
                col = col.saturating_add(
                    vtium_config_widgets::canvas::width(&c.to_string()).clamp(1, 2),
                );
                if filled || (c != ' ' && !c.is_control()) {
                    cols = cols.max(col);
                    rows = row.saturating_add(1);
                }
            }
        }
    }
    let side = |n: usize, most: usize| u32::try_from(n.clamp(1, most.max(1))).unwrap_or(u32::MAX);
    (side(cols, shot.grid.0), side(rows, shot.grid.1))
}

/// A span's text as the screen shows it: a raw span without its escapes.
pub(super) fn shown_text(span: &vtium_config_widgets::canvas::Span) -> String {
    if !span.raw {
        return span.text.clone();
    }
    let mut out = String::new();
    let mut chars = span.text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            for c in chars.by_ref() {
                if ('@'..='~').contains(&c) {
                    break;
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}
