//! The Effects tab's picture of the console drawn through a vtlook's
//! spatial filters on the GPU, in vtium-config's own process: the picture
//! the font helper drew goes into vtium-render's pipeline, the one the
//! console's GPU path draws a frame through, and comes back through the
//! vtlook's spatial filters and its color table.
//!
//! The GL context opens on the machine's first render node that works,
//! and on Mesa's llvmpipe where none does. The font helper never draws
//! here: it runs sandboxed, with no access to a GPU, and draws only the
//! picture without the effect. Where no GL context opens, [`draw`] says
//! so, and the caller draws what the CPU path draws.
//!
//! The picture draws through vtium-gpu, as the console's GPU path does:
//! its adapter of vtium-render's `Gl` trait over vtium-platform's GL
//! context, and its chain of the vtlook's spatial filters, built at the
//! picture's size as the console builds it at a display's.
//!
//! References:
//! - ADR-1304 D11, its note of 2026-11-30: the Effects tab previews a vtlook's spatial filters through the GPU pipeline, in vtium-config's own process, on a render node or on llvmpipe.
//! - ADR-1303 D7: vtium-render draws through the `Gl` trait, and vtium-platform holds every unsafe call to GL.
//! - ADR-1201 D3: the font helper draws the fonts, sandboxed, and the TUI's process parses none.

use std::path::{Path, PathBuf};

use vtium_gpu::PlatformGl;
use vtium_platform::gpu as platform;
use vtium_render::filter::Table;
use vtium_render::gpu::{Color, Config, Error, ErrorKind, Gl, Pipeline, Size, Work};
use vtium_settings::vtlook;

use super::Picture;

/// Where the picture's GL context opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlAt {
    /// The machine's render nodes in `/dev/dri`, in the order of their
    /// names, and then Mesa's llvmpipe. A test build opens llvmpipe alone,
    /// so a test draws the same picture on every machine.
    Machine,
    /// Mesa's llvmpipe alone.
    Software,
    /// No GL context: a machine where none opens.
    Nowhere,
}

/// What became of the picture drawn through a vtlook's spatial filters.
#[derive(Debug, PartialEq, Eq)]
pub enum Gpu {
    /// The GPU drew it, through the spatial filters and the color table.
    Drawn,
    /// No GL context opened, so the picture is as it was.
    NoContext,
    /// The GPU path refused the vtlook's filters, for this reason, so the
    /// picture is as it was.
    Failed(String),
}

/// Draws `picture` through the spatial filters of `look`, which reads
/// cleanly, and then through `table`, its color table, if any, on a GL
/// context opened at `at`, as the console's GPU path draws a frame. The
/// picture keeps its alpha.
pub fn draw(at: GlAt, picture: &mut Picture, look: &vtlook::Vtlook, table: Option<&Table>) -> Gpu {
    let Some(mut gl) = open(at) else {
        return Gpu::NoContext;
    };
    match drawn(&mut gl, picture, look, table) {
        Ok(()) => Gpu::Drawn,
        Err(why) => Gpu::Failed(why),
    }
}

/// The adapter over the first GL context that opens at `at`.
fn open(at: GlAt) -> Option<PlatformGl> {
    let nodes = match at {
        GlAt::Nowhere => return None,
        GlAt::Software => Vec::new(),
        GlAt::Machine if cfg!(any(test, feature = "test-hooks")) => Vec::new(),
        GlAt::Machine => render_nodes(Path::new("/dev/dri")),
    };
    nodes
        .iter()
        .find_map(|n| platform::Context::on_render_node(n).ok())
        .or_else(|| platform::Context::software().ok())
        .map(PlatformGl::new)
}

/// The render nodes in `dir`, `renderD128` and on, in the order of their
/// names.
fn render_nodes(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|e| e.file_name().to_string_lossy().starts_with("renderD"))
                .map(|e| e.path())
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

/// [`draw`] on the context `gl`: the picture uploaded over a frame of its
/// size, the frame drawn through the pipeline, and its pixels read back.
fn drawn(
    gl: &mut PlatformGl,
    picture: &mut Picture,
    look: &vtlook::Vtlook,
    table: Option<&Table>,
) -> Result<(), String> {
    let size = Size::new(picture.width, picture.height);
    let spatial = vtium_gpu::chain(look, size.width, size.height).map_err(|f| {
        f.reports
            .first()
            .map_or_else(String::new, |r| format!("{}: {r}", r.at()))
    })?;
    let color = if table.is_some() {
        Color::Table
    } else {
        Color::None
    };
    let text = |e: Error| e.to_string();
    let mut pipeline = Pipeline::new(gl, size, Config { color, spatial }).map_err(text)?;
    let out = frame(gl, &mut pipeline, picture, table);
    let notes = pipeline.take_notes();
    let freed = pipeline.free(gl);
    let pixels = out.map_err(text)?;
    freed.map_err(text)?;
    if let Some(note) = notes.into_iter().next() {
        // the pipeline dropped the vtlook's filters, so the frame shows
        // none of them
        return Err(note);
    }
    for (to, from) in picture
        .rgba
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(pixels.as_chunks::<4>().0)
    {
        let [r, g, b, _] = *from;
        (to[0], to[1], to[2]) = (r, g, b);
    }
    Ok(())
}

/// One frame of `picture` through `pipeline`, with `table` in its color
/// slot, read back as RGBA rows from the top.
fn frame(
    gl: &mut PlatformGl,
    pipeline: &mut Pipeline,
    picture: &Picture,
    table: Option<&Table>,
) -> Result<Vec<u8>, Error> {
    let size = pipeline.size();
    if let Some(table) = table {
        pipeline.set_color_table(gl, Some((1, table)))?;
    }
    let pixels: Vec<u32> = picture
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .map(|[r, g, b, _]| u32::from(*r) << 16 | u32::from(*g) << 8 | u32::from(*b))
        .collect();
    let shown = vtium_render::Picture::from_pixels(size.width, size.height, pixels)
        .ok_or_else(|| Error::new(ErrorKind::Misuse, crate::words::PICTURE_NOT_ITS_AREA))?;
    let overlays = [vtium_render::Placed {
        x: 0,
        y: 0,
        picture: shown,
    }];
    let whole = [size.rect()];
    let mut work = Work::new(0, &[], &whole);
    work.overlays = &overlays;
    let target = gl.create_frame(size)?;
    let mut out = vec![
        0u8;
        usize::try_from(size.rect().area())
            .unwrap_or(0)
            .saturating_mul(4)
    ];
    let drawn = pipeline
        .frame(gl, &work, &target, 0)
        .and_then(|_| gl.read(&target, size.rect(), &mut out));
    let freed = gl.free_target(target);
    drawn.and(freed).map(|()| out)
}
