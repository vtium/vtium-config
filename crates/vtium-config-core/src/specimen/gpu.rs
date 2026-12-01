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
//! [`Adapter`] is vtium-render's `Gl` trait over vtium-platform's GL
//! context, which the console's binary also joins in its own `gpu` module.
//! It routes every call through a [`Ledger`], the checks vtium-render's
//! stand-in GL makes, before the call reaches the context.
//!
//! References:
//! - ADR-1304 D11, its note of 2026-11-30: the Effects tab previews a vtlook's spatial filters through the GPU pipeline, in vtium-config's own process, on a render node or on llvmpipe.
//! - ADR-1303 D7: vtium-render draws through the `Gl` trait, and vtium-platform holds every unsafe call to GL.
//! - ADR-1201 D3: the font helper draws the fonts, sandboxed, and the TUI's process parses none.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use vtium_platform::display::{DmaBuf, Rect as PlatformRect};
use vtium_platform::gpu as platform;
use vtium_render::Rect;
use vtium_render::filter::{Declaration, Fixed, Kind, Table};
use vtium_render::gpu::{
    Batch, Blend, Chain, Color, Config, Draw, DrawTarget, Error, ErrorKind, Fence, Filter, Format,
    Gl, Ledger, Limits, Param, Piece, Pipeline, Program, Resolved, Size, Source, Spatial, Texture,
    Work,
};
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
fn open(at: GlAt) -> Option<Adapter> {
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
        .map(Adapter::new)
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
    gl: &mut Adapter,
    picture: &mut Picture,
    look: &vtlook::Vtlook,
    table: Option<&Table>,
) -> Result<(), String> {
    let size = Size::new(picture.width, picture.height);
    let spatial = chain(look, size).map_err(|f| {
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
    gl: &mut Adapter,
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

/// The spatial filters of `look` as a chain of pieces for a frame of
/// `size`, as the console sets a display's pipeline up: each filter that
/// has a shader file, with its values, its reach worked out at that size
/// and its reads. A filter vtium declares with no shader file, such as
/// `crt`, has no piece, so the picture leaves it out as the console does.
///
/// References:
/// - ADR-1304 D3: the reach is worked out for each display, and the caps of 25 reads a pass and 256 pixels of reach.
/// - ADR-1304 D6: a chain past a cap is an error of the checking stage.
pub(super) fn chain(look: &vtlook::Vtlook, size: Size) -> Result<Spatial, vtlook::Failure> {
    let (width, height) = (size.width, size.height);
    let fails = |line: Option<usize>, message: String| vtlook::Failure {
        reports: vec![vtlook::Report {
            vtlook: look.name.clone(),
            file: look.file.clone(),
            line,
            part: None,
            stage: vtlook::Stage::Checking,
            message,
        }],
        more: 0,
    };
    let mut pieces = Vec::with_capacity(look.spatial.len());
    for filter in &look.spatial {
        let Some(shader) = &filter.shader else {
            continue;
        };
        let values: Vec<(&str, vtlook::Value)> = filter
            .values
            .iter()
            .map(|(name, value)| (*name, value.clone()))
            .collect();
        let Some(reach) = shader.reach.pixels(&values, width, height) else {
            return Err(fails(
                Some(filter.line),
                crate::words::reach_unknown(width, height),
            ));
        };
        let params = filter
            .values
            .iter()
            .filter_map(|(name, value)| {
                Some(((*name).to_owned(), param(filter.declaration, name, value)?))
            })
            .collect();
        let piece = Piece::new(
            filter.declaration.name,
            Arc::from(shader.source.as_str()),
            reach,
            shader.reads,
            params,
        )
        .map_err(|e| fails(Some(filter.line), e.to_string()))?;
        pieces.push(piece);
    }
    if pieces.is_empty() {
        return Ok(Spatial::None);
    }
    Chain::new(pieces).map(Spatial::Chain).map_err(|e| {
        fails(
            None,
            crate::words::chain_refused(width, height, &e.to_string()),
        )
    })
}

/// The value a shader's piece reads for parameter `name` of the filter
/// `declaration` declares, set to `value`: a number as a float, a choice
/// as its word's place in the declared list. `None` for a file, which no
/// spatial filter takes.
fn param(declaration: &Declaration, name: &str, value: &vtlook::Value) -> Option<Param> {
    Some(match value {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a vtlook's number holds at most 4 digits after the point"
        )]
        vtlook::Value::Number(n) => Param::Number(n.0 as f32 / Fixed::ONE as f32),
        vtlook::Value::Integer(n) => Param::Integer(i32::try_from(*n).ok()?),
        vtlook::Value::Color(c) => Param::Color(*c),
        vtlook::Value::Switch(b) => Param::Switch(*b),
        vtlook::Value::Choice(word) => {
            let Kind::Choice(words) = &declaration.param(name)?.kind else {
                return None;
            };
            Param::Choice(u32::try_from(words.iter().position(|w| w == word)?).ok()?)
        }
        vtlook::Value::File(_) => return None,
    })
}

/// vtium-render's `Gl` over a vtium-platform context.
#[derive(Debug)]
struct Adapter {
    gl: platform::Context,
    ledger: Ledger,
    /// Each program's inputs, by the program's GL name, with the place the
    /// driver gave each.
    uniforms: BTreeMap<u32, Vec<(String, Option<platform::Location>)>>,
}

/// The kind of a platform error, as vtium-render sorts it.
fn kind(k: platform::ErrorKind) -> ErrorKind {
    match k {
        platform::ErrorKind::OutOfMemory => ErrorKind::OutOfMemory,
        platform::ErrorKind::ContextLost => ErrorKind::ContextLost,
        platform::ErrorKind::Gl(_) => ErrorKind::Gl,
        platform::ErrorKind::Compile => ErrorKind::Compile,
        platform::ErrorKind::Import => ErrorKind::Import,
        platform::ErrorKind::Misuse => ErrorKind::Misuse,
    }
}

/// A platform error met inside one of the ledger's calls. The ledger is
/// borrowed while its closure runs, so the closure keeps the error here and
/// gives the ledger a copy, and the adapter settles the kept error once the
/// ledger's call has returned.
#[derive(Default)]
struct Met(Option<platform::Error>);

impl Met {
    fn keep(&mut self, e: platform::Error) -> Error {
        let copy = Error::new(kind(e.kind), e.detail.clone());
        self.0 = Some(e);
        copy
    }
}

fn rect(r: Rect) -> PlatformRect {
    PlatformRect {
        x: r.x,
        y: r.y,
        width: r.width,
        height: r.height,
    }
}

/// vtium-platform's 2D format of `f`; `None` for RGBA16F, which only a 3D
/// texture holds.
fn format(f: Format) -> Option<platform::TextureFormat> {
    match f {
        Format::R8 => Some(platform::TextureFormat::R8),
        Format::Rgba8 => Some(platform::TextureFormat::Rgba8),
        Format::Rgba16f => None,
    }
}

fn filter(f: Filter) -> platform::Filter {
    match f {
        Filter::Nearest => platform::Filter::Nearest,
        Filter::Linear => platform::Filter::Linear,
    }
}

impl Adapter {
    fn new(gl: platform::Context) -> Adapter {
        let l = gl.limits();
        let limits = Limits {
            texture: l.texture,
            renderbuffer: l.renderbuffer,
            viewport: Size::new(l.viewport.0, l.viewport.1),
            fragment_highp: l.fragment_highp,
        };
        Adapter {
            gl,
            ledger: Ledger::new(limits),
            uniforms: BTreeMap::new(),
        }
    }

    /// Every error the context reports passes here. A lost context and an
    /// out-of-memory error mark the ledger's context lost, so every later
    /// call fails before it reaches GL.
    fn fail(&mut self, e: platform::Error) -> Error {
        let error = Error::new(kind(e.kind), e.detail);
        if matches!(error.kind, ErrorKind::ContextLost | ErrorKind::OutOfMemory) {
            self.ledger.lose();
        }
        error
    }

    /// The result of one of the ledger's calls, whose closure kept in `met`
    /// any error the context reported.
    fn settle<T>(&mut self, result: Result<T, Error>, met: Met) -> Result<T, Error> {
        match met.0 {
            Some(e) => Err(self.fail(e)),
            None => result,
        }
    }
}

impl Gl for Adapter {
    type Buffer = DmaBuf;

    fn limits(&self) -> Limits {
        self.ledger.limits()
    }

    fn create_texture(&mut self, f: Format, size: Size) -> Result<Texture, Error> {
        let (gl, mut met) = (&mut self.gl, Met::default());
        let made = self.ledger.create_texture(f, size, || {
            let f = format(f)
                .ok_or_else(|| Error::new(ErrorKind::Misuse, crate::words::RGBA16F_IS_3D))?;
            gl.create_texture(f, size.width, size.height)
                .map_err(|e| met.keep(e))
        });
        self.settle(made, met)
    }

    fn create_volume(&mut self, side: u32, texels: &[u8]) -> Result<Texture, Error> {
        let (gl, mut met) = (&mut self.gl, Met::default());
        let made = self.ledger.create_volume(side, texels.len(), || {
            gl.create_volume(side, texels).map_err(|e| met.keep(e))
        });
        self.settle(made, met)
    }

    fn fill_texture(
        &mut self,
        texture: &Texture,
        r: Rect,
        pixels: &[u8],
        stride: usize,
    ) -> Result<(), Error> {
        let (gl, mut met) = (&mut self.gl, Met::default());
        let filled = self
            .ledger
            .fill_texture(texture, r, pixels.len(), stride, |info| {
                gl.fill_texture(info.name, rect(r), pixels, stride)
                    .map_err(|e| met.keep(e))
            });
        self.settle(filled, met)
    }

    fn free_texture(&mut self, texture: Texture) -> Result<(), Error> {
        let (gl, mut met) = (&mut self.gl, Met::default());
        let freed = self.ledger.free_texture(texture, |info| {
            gl.free_texture(info.name).map_err(|e| met.keep(e))
        });
        self.settle(freed, met)
    }

    fn create_frame(&mut self, size: Size) -> Result<DrawTarget, Error> {
        let (gl, mut met) = (&mut self.gl, Met::default());
        let made = self.ledger.create_frame(size, || {
            gl.create_frame(size.width, size.height)
                .map_err(|e| met.keep(e))
        });
        self.settle(made, met)
    }

    fn import_buffer(&mut self, buffer: &DmaBuf) -> Result<DrawTarget, Error> {
        let (width, height) = buffer.size();
        let (gl, mut met) = (&mut self.gl, Met::default());
        let made = self.ledger.buffer(Size::new(width, height), || {
            gl.import(buffer).map_err(|e| met.keep(e))
        });
        self.settle(made, met)
    }

    fn create_buffer(&mut self, size: Size) -> Result<DrawTarget, Error> {
        let (gl, mut met) = (&mut self.gl, Met::default());
        let made = self.ledger.buffer(size, || {
            gl.create_buffer(size.width, size.height)
                .map_err(|e| met.keep(e))
        });
        self.settle(made, met)
    }

    fn free_target(&mut self, target: DrawTarget) -> Result<(), Error> {
        let (gl, mut met) = (&mut self.gl, Met::default());
        let freed = self.ledger.free_target(target, |info, texture| {
            match texture {
                Some(t) => gl.free_frame(info.name, t.name),
                None => gl.free_buffer(info.name),
            }
            .map_err(|e| met.keep(e))
        });
        self.settle(freed, met)
    }

    fn compile(&mut self, source: &Source<'_>) -> Result<Program, Error> {
        let (gl, mut met) = (&mut self.gl, Met::default());
        let uniforms = &mut self.uniforms;
        let made = self.ledger.compile(source, || {
            let program = gl
                .compile(&source.vertex_text(), &source.fragment_text())
                .map_err(|e| met.keep(e))?;
            let mut places = Vec::with_capacity(source.inputs.len());
            for input in source.inputs {
                match gl.uniform_location(program, input.name) {
                    Ok(at) => places.push((input.name.to_owned(), at)),
                    Err(e) => {
                        let _ = gl.free_program(program);
                        return Err(met.keep(e));
                    }
                }
            }
            uniforms.insert(program, places);
            Ok(program)
        });
        self.settle(made, met)
    }

    fn free_program(&mut self, program: Program) -> Result<(), Error> {
        let (gl, mut met) = (&mut self.gl, Met::default());
        let uniforms = &mut self.uniforms;
        let freed = self.ledger.free_program(program, |name| {
            gl.free_program(name).map_err(|e| met.keep(e))?;
            uniforms.remove(&name);
            Ok(())
        });
        self.settle(freed, met)
    }

    fn clear(&mut self, target: &DrawTarget, r: Rect, color: u32) -> Result<(), Error> {
        let info = self.ledger.target(target)?;
        self.gl
            .clear(
                info.name,
                (info.size.width, info.size.height),
                rect(r),
                color,
            )
            .map_err(|e| self.fail(e))
    }

    fn draw(&mut self, draw: &Draw<'_>) -> Result<(), Error> {
        let checked = self.ledger.draw(draw)?;
        let places = self.uniforms.get(&checked.program);
        let place = |name: &str| {
            places
                .and_then(|p| p.iter().find(|(n, _)| *n == name))
                .and_then(|(_, at)| *at)
        };
        let uniforms: Vec<(Option<platform::Location>, platform::Uniform)> = checked
            .inputs
            .iter()
            .map(|&(name, value)| {
                let value = match value {
                    Resolved::Texture(t, f) => platform::Uniform::Texture(t, filter(f)),
                    Resolved::Volume(t, f) => platform::Uniform::Volume(t, filter(f)),
                    Resolved::Float(v) => platform::Uniform::Float(v),
                    Resolved::Vec2(v) => platform::Uniform::Vec2(v),
                    Resolved::Vec3(v) => platform::Uniform::Vec3(v),
                    Resolved::Vec4(v) => platform::Uniform::Vec4(v),
                    Resolved::Int(v) => platform::Uniform::Int(v),
                    Resolved::Bool(v) => platform::Uniform::Bool(v),
                    Resolved::IVec4(v) => platform::Uniform::IVec4(v),
                    Resolved::UVec4(v) => platform::Uniform::UVec4(v),
                };
                (place(name), value)
            })
            .collect();
        let instances: Vec<platform::Instance> = draw
            .quads
            .iter()
            .map(|q| platform::Instance {
                dst: q.dst,
                src: q.src,
                params: q.params,
            })
            .collect();
        let size = checked.target.size;
        self.gl
            .draw(&platform::DrawCall {
                framebuffer: checked.target.name,
                size: (size.width, size.height),
                program: checked.program,
                uniforms: &uniforms,
                instances: &instances,
                blend: match draw.blend {
                    Blend::Replace => platform::Blend::Replace,
                    Blend::Over => platform::Blend::Over,
                },
                scissor: draw.scissor.map(rect),
            })
            .map_err(|e| self.fail(e))
    }

    fn submit(&mut self, target: &DrawTarget) -> Result<Fence, Error> {
        let (gl, mut met) = (&mut self.gl, Met::default());
        let made = self
            .ledger
            .submit(target, |_| gl.submit().map_err(|e| met.keep(e)));
        self.settle(made, met)
    }

    fn wait(&mut self, fence: Fence) -> Result<(), Error> {
        let (gl, mut met) = (&mut self.gl, Met::default());
        let waited = self
            .ledger
            .wait(fence, |name| gl.wait(name).map_err(|e| met.keep(e)));
        self.settle(waited, met)
    }

    fn check(&mut self, batch: Batch) -> Result<(), Error> {
        self.ledger.alive()?;
        self.gl.check().map_err(|e| Error {
            batch: Some(batch),
            ..self.fail(e)
        })
    }

    fn read(&mut self, target: &DrawTarget, r: Rect, out: &mut [u8]) -> Result<(), Error> {
        let info = self.ledger.read(target, r, out.len())?;
        self.gl
            .read(info.name, rect(r), out)
            .map_err(|e| self.fail(e))
    }
}
