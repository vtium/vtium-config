//! A picture of the console with a change applied: what the shot holds,
//! the effect it is drawn through, and the size of its picture in whole
//! character cells.
//!
//! The font helper draws the picture without the effect. vtium-config's
//! own process then draws it through the effect: a vtlook's spatial
//! filters through the GPU pipeline where a GL context opens, and the CPU
//! path's filters where none does.
//!
//! References:
//! - ADR-1201 D4: the picture of the console with a change applied.
//! - ADR-1205 D8: the Effects tab previews an effect as a picture of the console with the effect applied.
//! - ADR-1304 D11, its note of 2026-11-30: the picture draws a vtlook's spatial filters in vtium-config's own process.

use std::path::PathBuf;

use vtium_font::Cell;

use super::Picture;
use super::draw::whole_cells;
use super::gpu::{self, GlAt, Gpu};

/// A picture of the console with a change applied (ADR-1201 D4): the TUI's
/// screen laid out at the grid the change gives on the display, drawn in
/// the change's font at its cell, one pixel of the console to one pixel of
/// the picture, as many whole character cells of its content as `max`
/// holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shot {
    /// The font, a frit's name or a built-in font's.
    pub font: String,
    /// The set's text before Save, where the document changes it.
    pub draft: Option<std::sync::Arc<str>>,
    /// The console settings that override this set's drawing choices.
    pub drawing: vtium_settings::glyph::Drawing,
    /// The pixel height the font is asked for.
    pub height: u32,
    /// The helper's native cell and the height its faces draw at.
    pub cell: Cell,
    pub face_height: u32,
    /// The display's size in pixels.
    pub display: (u32, u32),
    /// The columns and rows the scaled cell gives on `display`.
    pub grid: (usize, usize),
    /// The TUI's screen at `grid`.
    pub screen: Vec<vtium_config_widgets::canvas::Row>,
    /// The colors the screen is drawn in: the palette the draft's
    /// `palette` key names, or the color scheme of the look the Looks tab
    /// previews; and whether the TUI draws color at all.
    pub palette: SchemeColors,
    pub color: bool,
    /// The most pixels the picture takes, across and down: the preview
    /// area.
    pub max: (u32, u32),
    /// The effect the picture is drawn through, which the Effects tab
    /// previews, or none.
    pub filter: Option<Filtered>,
}

/// The colors a picture of the console is drawn in: a color scheme's
/// sixteen colors, its foreground and its background, over xterm's cube
/// and grey ramp. The Looks tab works a look's colors out from the scheme
/// the look names, so a scheme that only the document adds or changes
/// shows as the document holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SchemeColors {
    pub sixteen: [vtium_term::Rgb; 16],
    pub fg: vtium_term::Rgb,
    pub bg: vtium_term::Rgb,
}

impl SchemeColors {
    /// The colors of `palette` that a picture of the console draws.
    pub fn of(palette: &vtium_term::Palette) -> SchemeColors {
        SchemeColors {
            sixteen: std::array::from_fn(|i| palette.color(u8::try_from(i).unwrap_or(0))),
            fg: palette.fg(),
            bg: palette.bg(),
        }
    }

    /// Resolve a sample span to its final ink and paper, including reverse video.
    /// The scheme list and the rendered test card use the same colors.
    pub fn pair(
        &self,
        style: vtium_config_widgets::color::Style,
        color: bool,
    ) -> (vtium_term::Rgb, vtium_term::Rgb) {
        let pick = |c: vtium_config_widgets::color::Color| {
            self.sixteen.get(usize::from(c.index())).copied()
        };
        let (fg, bg) = if color {
            (
                style.fg.and_then(pick).unwrap_or(self.fg),
                style.bg.and_then(pick).unwrap_or(self.bg),
            )
        } else {
            (self.fg, self.bg)
        };
        if style.reverse { (bg, fg) } else { (fg, bg) }
    }
}

/// An effect that a picture of the console is drawn through.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Filter {
    /// The vtlook `name`, read from its file `file`.
    Vtlook { name: String, file: PathBuf },
    /// The color map in the `.cube` file at this path.
    Cube(PathBuf),
}

/// An effect with the color maps and shaders the draft holds active, which
/// are the only `.cube` and shader files the picture may read, as the
/// console reads only the files its batch lists, and the shader folders,
/// in the order vtium looks a shader up in: the administrator's first,
/// the package's last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Filtered {
    pub filter: Filter,
    pub active: Vec<PathBuf>,
    pub shaders: Vec<PathBuf>,
}

/// What became of the effect that a picture was drawn through.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The picture shows the effect.
    Applied,
    /// The picture shows the effect without the spatial filters
    /// `left_out`. Where `no_gpu` is true, no GL context opened, so the
    /// picture shows what the CPU path draws: the color filters, and
    /// scanlines and the mask from the package; `left_out` names the
    /// other spatial filters. Otherwise `left_out` names the filters that
    /// have no active shader file, which vtium draws on no path.
    LeftOut { left_out: Vec<String>, no_gpu: bool },
    /// vtium cannot build the effect's color table, or the GPU path
    /// refused its spatial filters, for this reason, so the picture shows
    /// the console without it.
    Failed(String),
}

/// Draws `picture` through `filtered`, as the console draws its screen
/// through a vtlook: [`through_at`] on the machine's GPU.
pub fn through(
    picture: &mut Picture,
    filtered: &Filtered,
    looks: &std::path::Path,
    trust: &vtium_settings::Trust,
    rule: vtium_settings::cullet::Rule,
) -> Outcome {
    through_at(picture, filtered, looks, trust, rule, GlAt::Machine)
}

/// Draws `picture` through `filtered`, as the console draws its screen
/// through a vtlook. The vtlook is read under `trust`, and each spatial
/// section is looked up as a shader file in `filtered`'s shader folders.
/// Its `.cube` files, and a color map's own file, are read from `looks`;
/// they and the shader files pass the gate every resource passes: the
/// batch of the draft's active color maps and shaders, and `rule`. A
/// vtlook with a spatial filter that has a shader file is drawn on a GL
/// context opened `at`, and on the CPU path where none opens. When vtium
/// cannot build the table, the picture stays as it is and the outcome
/// says why.
///
/// A color map alone is read as a vtlook of one `cube` filter, so both
/// kinds of effect take the console's own path from file to table.
///
/// This runs in vtium-config's own process, on the picture the font
/// helper drew; the font helper never draws an effect.
///
/// References:
/// - ADR-1205 D8: the Effects tab previews an effect as a picture of the console with the effect applied, and leaves the live console alone.
/// - ADR-1205 D4: a `.cube` file or a shader that the batch does not list, or that fails the trust rule, counts as missing.
/// - ADR-1304 D11, its note of 2026-11-30: the picture draws a vtlook's spatial filters through the GPU pipeline in vtium-config's own process, and where no GL context opens draws the color layer, scanlines and mask, and says it leaves the other filters out.
pub fn through_at(
    picture: &mut Picture,
    filtered: &Filtered,
    looks: &std::path::Path,
    trust: &vtium_settings::Trust,
    rule: vtium_settings::cullet::Rule,
    at: GlAt,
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
    let first = |failure: vtlook::Failure| Outcome::Failed(first_error(&failure));
    let (look, dir) = match &filtered.filter {
        Filter::Vtlook { name, file } => {
            let Some(dir) = file.parent() else {
                return Outcome::Failed(file.display().to_string());
            };
            let folders: Vec<&std::path::Path> =
                filtered.shaders.iter().map(PathBuf::as_path).collect();
            let shaders = vtlook::Shaders {
                folders: &folders,
                gate: &gate,
            };
            match vtlook::find_with(name, &[dir], trust, &shaders) {
                Ok(look) => (look, looks.to_path_buf()),
                Err(failure) => return first(failure),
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
    let package = filtered.shaders.last().map(PathBuf::as_path);
    drawn_through(picture, &look, &dir, &gate, package, at)
}

/// The first error of `failure`, with its file and line, as `vtium
/// check-config` prints it.
fn first_error(failure: &vtium_settings::vtlook::Failure) -> String {
    failure
        .reports
        .first()
        .map_or_else(String::new, |r| format!("{}: {r}", r.at()))
}

/// Draws `picture` through the vtlook `look`, which reads cleanly: its
/// color filters merged into one color table, each `.cube` file read from
/// `dir` through `gate`. A vtlook with a spatial filter that has a shader
/// file draws on a GL context opened `at`, through the pipeline the
/// console's GPU path draws a frame through. Where no context opens, and
/// for a vtlook with no such filter, the picture is drawn as the CPU path
/// draws a frame: scanlines and the mask, when their shader file is in
/// `package`, the package's shader folder, and then the color table.
pub(super) fn drawn_through(
    picture: &mut Picture,
    look: &vtium_settings::vtlook::Vtlook,
    dir: &std::path::Path,
    gate: &vtium_settings::cullet::Gate,
    package: Option<&std::path::Path>,
    at: GlAt,
) -> Outcome {
    use vtium_settings::vtlook;
    let table = if look.color.is_empty() {
        None
    } else {
        let cubes = vtlook::Cubes { dir, gate };
        match vtlook::table_with(look, &cubes) {
            Ok(table) => Some(table),
            Err(failure) => return Outcome::Failed(first_error(&failure)),
        }
    };
    // the filters vtium declares with no shader file, which no path draws
    let declared: Vec<String> = look
        .planned
        .iter()
        .map(|f| f.declaration.name.to_owned())
        .collect();
    let left_out = |left_out: Vec<String>, no_gpu| {
        if left_out.is_empty() {
            Outcome::Applied
        } else {
            Outcome::LeftOut { left_out, no_gpu }
        }
    };
    if !look.spatial.is_empty() {
        match gpu::draw(at, picture, look, table.as_ref()) {
            Gpu::Drawn => return left_out(declared, false),
            Gpu::Failed(why) => return Outcome::Failed(why),
            Gpu::NoContext => {}
        }
    }
    let on_cpu = cpu_spatial(look, package);
    if let Err(e) = map_pixels(picture, &on_cpu, table.as_ref()) {
        return Outcome::Failed(e.to_string());
    }
    let undrawn: Vec<String> = look
        .spatial
        .iter()
        .filter(|f| !on_cpu.iter().any(|(drawn, _)| std::ptr::eq(*drawn, *f)))
        .map(|f| f.declaration.name.to_owned())
        .collect();
    let no_gpu = !undrawn.is_empty();
    left_out(undrawn.into_iter().chain(declared).collect(), no_gpu)
}

/// The spatial filters of `look` that the CPU path draws, in its order,
/// each with its CPU version: scanlines and the mask, whose shader file
/// is in `package`, the package's shader folder. A shader of either name
/// in the administrator's folder may hold other code, so the CPU path
/// does not draw it, as on the console.
///
/// References:
/// - ADR-1304 D3, the maintainer's decision of 2026-11-30: scanlines and the mask run on the CPU path, the package's shaders of those names alone, in the vtlook's order and before the color table's lookup.
fn cpu_spatial<'a>(
    look: &'a vtium_settings::vtlook::Vtlook,
    package: Option<&std::path::Path>,
) -> Vec<(
    &'a vtium_settings::vtlook::Filter,
    vtium_render::filter::CpuSpatial,
)> {
    use vtium_render::filter::{CpuSpatial, Given};
    use vtium_settings::vtlook::Value;
    look.spatial
        .iter()
        .filter(|f| {
            f.shader
                .as_ref()
                .is_some_and(|s| package.is_some() && s.file.parent() == package)
        })
        .filter_map(|f| {
            let values: Vec<(&str, Given)> = f
                .values
                .iter()
                .filter_map(|(name, value)| {
                    let given = match value {
                        Value::Number(n) => Given::Number(*n),
                        Value::Integer(n) => Given::Integer(*n),
                        Value::Color(c) => Given::Color(*c),
                        Value::Choice(w) => Given::Choice(w),
                        Value::Switch(b) => Given::Switch(*b),
                        Value::File(_) => return None,
                    };
                    Some((*name, given))
                })
                .collect();
            Some((f, CpuSpatial::new(f.declaration.name, &values)?))
        })
        .collect()
}

/// Maps each pixel of `picture` through the CPU path's spatial filters
/// `spatial`, at its place, and then through `table`, keeping its alpha.
/// A channel is worked out with the arithmetic OpenGL uses, as the
/// console's CPU path works it out, so the picture is the GPU path's to
/// the byte: the byte becomes a 32-bit float from 0 to 1 as the GPU reads
/// an 8-bit texel, through [`ONE_LEVEL`], and [`level`] writes it back.
///
/// References:
/// - ADR-1304 D3, the maintainer's decision of 2026-12-02: the CPU path uses GL's arithmetic, so its scanlines and mask draw the GPU path's bytes.
fn map_pixels(
    picture: &mut Picture,
    spatial: &[(
        &vtium_settings::vtlook::Filter,
        vtium_render::filter::CpuSpatial,
    )],
    table: Option<&vtium_render::filter::Table>,
) -> Result<(), std::collections::TryReserveError> {
    if spatial.is_empty() && table.is_none() {
        return Ok(());
    }
    let mut lookup = table.map(vtium_render::filter::Lookup::new).transpose()?;
    let width = picture.width.max(1);
    for (i, [r, g, b, _]) in picture.rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let i = u32::try_from(i).unwrap_or(u32::MAX);
        let at = (i % width, i / width);
        let mut c = [*r, *g, *b].map(|v| f32::from(v) * ONE_LEVEL);
        for (_, f) in spatial {
            c = f.apply(c, at, at);
        }
        let [nr, ng, nb] = c.map(level);
        (*r, *g, *b) = (nr, ng, nb);
        if let Some(lookup) = &mut lookup {
            let from = u32::from(*r) << 16 | u32::from(*g) << 8 | u32::from(*b);
            let [_, nr, ng, nb] = lookup.map(from).to_be_bytes();
            (*r, *g, *b) = (nr, ng, nb);
        }
    }
    Ok(())
}

/// One 8-bit level as a 32-bit float, the float nearest 1/255. A channel's
/// byte times it is the channel from 0 to 1 as the GPU reads an 8-bit
/// texel, which differs in the last place from the byte divided by 255 for
/// about half the bytes.
const ONE_LEVEL: f32 = 1.0 / 255.0;

/// The 8-bit level of `x`, from 0 to 1, as the GPU writes an 8-bit frame:
/// rounded to the nearest, and a half to the even level. At a scanline
/// strength of 0.3, 255 × 0.7 is 178.5 in 32-bit floats, which is 178.
fn level(x: f32) -> u8 {
    let v = (x * 255.0).round_ties_even().clamp(0.0, 255.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "v is a whole number from 0 to 255 once clamped"
    )]
    let v = v as u8;
    v
}

/// The size of the picture of `shot`, as the detailed specimen is sized:
/// whole character cells of the screen's content, from its top left, as
/// many columns and rows as the shot's `max` holds and at most
/// [`super::PICTURE_MAX`]. The preview fits the content to the frame.
pub fn shown(shot: &Shot) -> Result<(u32, u32), String> {
    let (cell, (dw, dh)) = (super::drawn_cell(shot.cell, shot.face_height), shot.display);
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
            let filled = span.style.bg.is_some() || span.style.reverse || span.style.underline;
            for c in shown_text(span).chars() {
                col = col.saturating_add(usize::from(super::columns(c)));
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
