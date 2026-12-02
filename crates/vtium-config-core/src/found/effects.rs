//! The effects found: the vtlooks, the color maps and the shaders. A
//! vtlook is a file of frame filters, which change the colors or the look
//! of the picture before the display shows it. A color map is a `.cube`
//! table that a vtlook's `cube` filter reads, and a shader is a spatial
//! filter's file, whose header declares the filter's help, license and
//! parameters.
//!
//! Each vtlook lists its filters in the order of its sections, each with
//! its settings and whether vtium draws it, and on which paths. The color
//! filters are built into vtium, and both paths draw them. A spatial
//! filter is drawn where a shader file of its name is found: the GPU path
//! draws every one, and the CPU path draws the package's scanlines and
//! mask. A vtlook is read against the shader files found, as the console
//! reads it, so its values are checked against each shader's header. A
//! spatial filter that vtium declares with no shader file, `crt`, reads,
//! and vtium draws the vtlook without it. A vtlook that names a spatial
//! filter with neither does not read, and vtium draws the built-in vtlook
//! in its place, so its error stays beside the list.
//!
//! [`Effects::filters`] lists every filter vtium knows, for the Effects
//! tab's group of filters: the color filters, then the spatial filters,
//! each from its shader file's header where one is found, so a filter
//! shows there before any vtlook names it.
//!
//! A shader whose header declares that it reads the time or its previous
//! frame is animated, and so is each filter drawn from it and each vtlook
//! that reads with one: while the console shows such a vtlook, it redraws
//! the screen at each refresh. [`Motion`] carries the two header lines as
//! the shader reader gives them, `vtium_settings::vtlook::Shader::time`
//! and `feedback`, and the Effects tab marks what holds either.
//!
//! References:
//! - ADR-1205 D3: where the Effects tab finds color maps and shaders, and that one in the person's own folder is listed as not usable.
//! - ADR-1304 D4, its note of 2026-11-19: No filter first, then the presets, then the administrator's vtlooks, which win on a name.
//! - ADR-1304 D8: the first filters, color and spatial; `crt` has no shader file.
//! - ADR-1304 D3, the maintainer's decision of 2026-11-30: the CPU path draws the package's scanlines and mask.
//! - ADR-1304 D11, its note of 2026-11-30: a spatial filter shows as built once vtium draws it, and a shader's detail shows its header, parameters and license.
//! - ADR-1304 D15, its note of 2026-11-24: a shader is `NAME.vtshader`, or a Ghostty shader's `NAME.glsl`, in the package's or the administrator's shader folder, and the administrator's wins on a name.
//! - ADR-1305 D2: a shader declares in its header that it reads the time, `#pragma vtium time`, or its previous frame, `#pragma vtium feedback`.
//! - ADR-1305 D3: a display redraws at each refresh while the look in force holds a shader with either line.
//! - ADR-1305 D8, its note of 2026-12-01: the Effects tab marks such a look as animated and draws its picture at time 0.

use std::path::{Path, PathBuf};

use vtium_render::filter::{Declaration, Layer};
use vtium_settings::vtlook::{self, DEFAULT, SUFFIX};

use crate::batch::{Places as UsePlaces, Use};

use super::{Kind, Origin, Places, Resource, counted, files, stem};

/// Where a vtlook comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    /// The built-in vtlook, No filter, which has no file.
    BuiltIn,
    /// A preset the package ships.
    Preset,
    /// The administrator's folder.
    Administrator,
}

/// The paths that draw a filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paths {
    /// The CPU path, which draws a head with no GPU.
    pub cpu: bool,
    /// The GPU path.
    pub gpu: bool,
}

impl Paths {
    /// Both paths, which draw every color filter.
    pub const BOTH: Paths = Paths {
        cpu: true,
        gpu: true,
    };
}

/// Whether vtium draws a filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Built {
    /// vtium draws it, on these paths.
    Drawn(Paths),
    /// vtium declares it and finds no shader file for it, so a vtlook that
    /// names it reads, and vtium draws the vtlook without it.
    Declared,
    /// vtium neither draws nor declares a filter of this name, so the
    /// vtlook does not read.
    Unknown,
}

/// What a shader reads besides the picture: the time, its previous frame,
/// both or neither, as its header declares. A shader that reads either is
/// animated, and the console redraws the screen at each refresh while it
/// shows a vtlook that holds one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Motion {
    /// The header holds `#pragma vtium time`.
    pub time: bool,
    /// The header holds `#pragma vtium feedback`.
    pub feedback: bool,
}

impl Motion {
    /// What the shader `shader` reads, as the shader reader gives it.
    pub fn of(shader: &vtlook::Shader) -> Motion {
        Motion {
            time: shader.time,
            feedback: shader.feedback,
        }
    }

    /// Whether it reads the time or its previous frame, so it moves.
    pub const fn animated(self) -> bool {
        self.time || self.feedback
    }

    /// What either of `self` and `other` reads.
    #[must_use]
    pub const fn with(self, other: Motion) -> Motion {
        Motion {
            time: self.time || other.time,
            feedback: self.feedback || other.feedback,
        }
    }
}

/// A filter vtium knows: its declaration, whether vtium draws it, and the
/// shader file it comes from, if any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    pub declaration: &'static Declaration,
    pub built: Built,
    /// The shader file vtium reads for a spatial filter; `None` for a
    /// color filter, and for a spatial filter vtium declares with no file.
    pub file: Option<PathBuf>,
    /// What that shader file reads besides the picture; nothing for a
    /// filter with no file.
    pub motion: Motion,
}

/// One filter of a vtlook.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Filter {
    pub layer: Layer,
    pub name: String,
    /// Each setting as a parameter's name and its value. For a vtlook that
    /// reads, every parameter, with the declared default where the file
    /// sets none; otherwise the lines the file holds.
    pub settings: Vec<(String, String)>,
    pub built: Built,
    /// What its shader reads besides the picture, as vtium reads the
    /// vtlook; nothing for a color filter, and for every filter of a
    /// vtlook that does not read, which vtium does not draw.
    pub motion: Motion,
}

/// A vtlook found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vtlook {
    pub name: String,
    /// The file, `None` for the built-in vtlook.
    pub file: Option<PathBuf>,
    pub from: From,
    /// A preset that an administrator's vtlook of the same name hides, so
    /// vtium reads the administrator's file in its place.
    pub hidden: bool,
    /// Its filters, in the order of its sections.
    pub filters: Vec<Filter>,
    /// Whether vtium reads it, or its first error, file and line first, as
    /// `vtium check-config` prints it.
    pub reads: Result<(), String>,
    /// The color maps it names.
    pub files: Vec<PathBuf>,
}

/// A shader's language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dialect {
    /// vtium's own format, a `.vtshader` file.
    Vtium,
    /// Ghostty's, a `.glsl` file, which vtium translates.
    Ghostty,
}

/// A shader found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shader {
    pub resource: Resource,
    pub dialect: Dialect,
    /// Its header as vtium reads it, or the first fault that keeps vtium
    /// from reading it; `None` for a shader in Ghostty's dialect, which
    /// has no header.
    pub header: Option<Result<Header, vtlook::Fault>>,
}

/// What a shader file's header declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    /// The filter the header declares: its name, its line of help and its
    /// parameters, which a vtlook's section is checked against.
    pub declaration: &'static Declaration,
    /// The SPDX identifier of its license, `None` where the header names
    /// none.
    pub license: Option<String>,
    /// How many pixels it reads for each pixel it writes.
    pub reads: u32,
    /// Whether it reads the time or its previous frame.
    pub motion: Motion,
}

impl Header {
    /// The header of `shader`, a shader file vtium reads.
    pub fn of(shader: vtlook::Shader) -> Header {
        Header {
            declaration: shader.declaration(),
            motion: Motion::of(&shader),
            license: shader.license,
            reads: shader.reads,
        }
    }
}

/// What the Effects tab lists from the machine: the vtlooks, No filter
/// first, then the presets, then the administrator's; the color maps; the
/// shaders; and the filters vtium knows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Effects {
    pub vtlooks: Vec<Vtlook>,
    pub maps: Vec<Resource>,
    pub shaders: Vec<Shader>,
    /// The color filters in the order of vtium's list, then the spatial
    /// filters: those vtium declares, in the order of its list, then the
    /// other shaders found, by name.
    pub filters: Vec<Known>,
}

impl Vtlook {
    /// What its filters read besides the picture: a vtlook that holds an
    /// animated filter is animated.
    pub fn motion(&self) -> Motion {
        self.filters
            .iter()
            .fold(Motion::default(), |m, f| m.with(f.motion))
    }
}

impl Effects {
    /// The vtlook vtium reads for `name`: the administrator's over a
    /// preset of the same name, and No filter for `default`.
    pub fn vtlook(&self, name: &str) -> Option<&Vtlook> {
        self.vtlooks.iter().find(|v| v.name == name && !v.hidden)
    }

    /// The looks of vtium.conf's text `conf` that use the color map or
    /// shader at `path` through their vtlook, by the rule the command
    /// line's warning follows, with each vtlook as this list holds it.
    pub fn uses(&self, conf: &str, path: &Path) -> Vec<Use> {
        let vtlook = |name: &str| {
            self.vtlook(name)
                .map(|v| v.files.clone())
                .unwrap_or_default()
        };
        crate::batch::uses(
            path,
            conf,
            &UsePlaces {
                frits: None,
                palettes: &[],
                vtlook: &vtlook,
            },
        )
    }
}

/// The groups the Effects tab's filter line shows, in its order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Group {
    #[default]
    All,
    Vtlooks,
    ColorMaps,
    Shaders,
    /// The filters vtium knows, drawn and declared.
    Filters,
}

impl Group {
    /// Every group, in the order of the list of filters.
    pub const ALL: [Group; 5] = [
        Group::All,
        Group::Vtlooks,
        Group::ColorMaps,
        Group::Shaders,
        Group::Filters,
    ];
}

/// The folders the effects are found in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folders {
    /// The package's vtlooks, the presets.
    pub presets: PathBuf,
    /// The administrator's vtlooks, and the color maps beside them.
    pub looks: PathBuf,
    /// The shaders' folders, the package's and then the administrator's.
    pub shaders: Vec<PathBuf>,
    /// The person's own folders for color maps and shaders, whose files
    /// are listed as not usable.
    pub own_looks: Option<PathBuf>,
    pub own_shaders: Option<PathBuf>,
}

/// The package's shader folder.
pub const PACKAGE_SHADERS: &str = "/usr/share/vtium/shaders";

/// The administrator's shader folder.
pub const SHADERS: &str = "/etc/vtium/shaders";

/// The suffix of a shader's file name in vtium's own format.
pub const SHADER_SUFFIX: &str = ".vtshader";

/// The suffix of a shader's file name in Ghostty's dialect.
pub const GHOSTTY_SUFFIX: &str = ".glsl";

/// The suffix of a color map's file name.
pub const MAP_SUFFIX: &str = ".cube";

impl Folders {
    /// The folders vtium reads, and the person's own under `config`, the
    /// person's configuration folder, such as `~/.config`.
    ///
    /// A test build reads the folders vtium reads where the test lays the
    /// machine out (`places::test_machine_path`), so a test never finds
    /// this machine's vtlooks, color maps or shaders.
    pub fn system(config: Option<PathBuf>) -> Folders {
        let own = config.map(|c| c.join("vtium"));
        let folders = Folders {
            presets: PathBuf::from(vtlook::PACKAGE_LOOKS),
            looks: PathBuf::from(vtlook::LOOKS),
            shaders: vec![PathBuf::from(PACKAGE_SHADERS), PathBuf::from(SHADERS)],
            own_looks: own.as_ref().map(|o| o.join("looks")),
            own_shaders: own.map(|o| o.join("shaders")),
        };
        #[cfg(any(test, feature = "test-hooks"))]
        let folders = folders.read_at(&crate::places::test_machine_path);
        folders
    }

    /// These folders with each folder vtium reads read at `at` of it, as
    /// a test build reads them. The person's own folders stay as they
    /// are.
    #[cfg(any(test, feature = "test-hooks"))]
    pub(super) fn read_at(self, at: &dyn Fn(&Path) -> PathBuf) -> Folders {
        Folders {
            presets: at(&self.presets),
            looks: at(&self.looks),
            shaders: self.shaders.iter().map(|s| at(s)).collect(),
            ..self
        }
    }
}

/// The effects at `places`: each vtlook read under the trust rule of
/// `places.euid`, and each color map and shader with its trust mark and
/// its activation's origin from `origin`. A packaged shader that an
/// administrator's shader of the same name hides is marked so.
pub(super) fn scan(places: &Places, origin: &dyn Fn(&Path) -> Origin) -> Effects {
    counted(|s| &mut s.effects);
    let folders = &places.effects;
    let trust = vtium_settings::Trust::running_as(places.euid);
    let resource = |path: PathBuf, kind: Kind, own: bool| Resource {
        trust: if own {
            Ok(())
        } else {
            crate::batch::trusted(&path, places.euid)
        },
        origin: if own { Origin::Nothing } else { origin(&path) },
        path,
        kind,
        own,
        hidden: false,
    };
    let mut maps: Vec<Resource> = files(&folders.looks, MAP_SUFFIX)
        .into_iter()
        .map(|p| resource(p, Kind::ColorMap, false))
        .collect();
    if let Some(own) = &folders.own_looks {
        maps.extend(
            files(own, MAP_SUFFIX)
                .into_iter()
                .map(|p| resource(p, Kind::ColorMap, true)),
        );
    }
    let shader_files = |dir: &Path| {
        let mut out: Vec<(PathBuf, Dialect)> = files(dir, SHADER_SUFFIX)
            .into_iter()
            .map(|p| (p, Dialect::Vtium))
            .chain(
                files(dir, GHOSTTY_SUFFIX)
                    .into_iter()
                    .map(|p| (p, Dialect::Ghostty)),
            )
            .collect();
        out.sort();
        out
    };
    let shader = |path: PathBuf, dialect: Dialect, own: bool| Shader {
        header: (dialect == Dialect::Vtium).then(|| header(&path)),
        resource: resource(path, Kind::Shader, own),
        dialect,
    };
    let mut shaders: Vec<Shader> = folders
        .shaders
        .iter()
        .flat_map(|d| shader_files(d))
        .map(|(p, dialect)| shader(p, dialect, false))
        .collect();
    if let Some(own) = &folders.own_shaders {
        shaders.extend(
            shader_files(own)
                .into_iter()
                .map(|(p, dialect)| shader(p, dialect, true)),
        );
    }
    mark_hidden_shaders(&mut shaders, folders);
    let filters = known(&shaders, folders.shaders.first().map(PathBuf::as_path));
    let mut vtlooks = vec![Vtlook {
        name: DEFAULT.to_owned(),
        file: None,
        from: From::BuiltIn,
        hidden: false,
        filters: Vec::new(),
        reads: Ok(()),
        files: Vec::new(),
    }];
    let admin: Vec<String> = files(&folders.looks, SUFFIX)
        .iter()
        .map(|p| stem(p, SUFFIX))
        .collect();
    let read = Read {
        looks: &folders.looks,
        trust: &trust,
        shaders: &shaders,
        folders,
        filters: &filters,
        euid: places.euid,
    };
    for (dir, from) in [
        (&folders.presets, From::Preset),
        (&folders.looks, From::Administrator),
    ] {
        for file in files(dir, SUFFIX) {
            let name = stem(&file, SUFFIX);
            if name == DEFAULT {
                continue;
            }
            let mut found = read_vtlook(&name, dir, &read);
            found.hidden = from == From::Preset && admin.contains(&name);
            found.from = from;
            vtlooks.push(found);
        }
    }
    Effects {
        vtlooks,
        maps,
        shaders,
        filters,
    }
}

/// The header of the shader file `path`, read as vtium reads one, or the
/// first fault that keeps vtium from reading it. The file is read whatever
/// its owner, so the person sees the header of a file that fails the trust
/// rule too. It is opened without waiting, and read only when it is a
/// regular file, so a pipe that takes a shader's name cannot hold the scan.
fn header(path: &Path) -> Result<Header, vtlook::Fault> {
    use std::io::Read as _;
    use std::os::unix::fs::OpenOptionsExt as _;
    let fault = |message: String| vtlook::Fault {
        line: None,
        message,
    };
    let max = vtium_settings::vtlook::SHADER_FILE_MAX;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(rustix::fs::OFlags::NONBLOCK.bits().cast_signed())
        .open(path)
        .map_err(|e| fault(e.to_string()))?;
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return Err(fault(super::words::NOT_A_REGULAR_FILE.to_owned()));
    }
    let mut bytes = Vec::new();
    file.take(u64::try_from(max).unwrap_or(u64::MAX).saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| fault(e.to_string()))?;
    let name = stem(path, SHADER_SUFFIX);
    match vtlook::read_shader(&name, path, &bytes) {
        Ok(shader) => Ok(Header::of(shader)),
        Err(faults) => Err(faults.faults.into_iter().next().unwrap_or(vtlook::Fault {
            line: None,
            message: String::new(),
        })),
    }
}

/// The shader vtium reads for the spatial filter `name` among `shaders`:
/// the administrator's file over the package's, a `.vtshader` file whose
/// header reads, outside the person's own folder.
fn read_for<'a>(shaders: &'a [Shader], name: &str) -> Option<(&'a Shader, &'a Header)> {
    shaders
        .iter()
        .filter(|s| !s.resource.own && !s.resource.hidden && s.resource.trust.is_ok())
        .filter(|s| s.dialect == Dialect::Vtium)
        .filter(|s| shader_name(s) == name)
        .find_map(|s| match &s.header {
            Some(Ok(h)) => Some((s, h)),
            _ => None,
        })
}

/// Every filter vtium knows, as [`Effects::filters`] lists them, with
/// `shaders`, the shaders found, of which those in `package`, the
/// package's shader folder, are the ones the CPU path may draw.
pub fn known(shaders: &[Shader], package: Option<&Path>) -> Vec<Known> {
    let color = vtium_render::filter::COLOR.iter().map(|d| Known {
        declaration: d,
        built: Built::Drawn(Paths::BOTH),
        file: None,
        motion: Motion::default(),
    });
    let mut names: Vec<String> = vtium_render::filter::SPATIAL
        .iter()
        .map(|d| d.name.to_owned())
        .collect();
    let mut others: Vec<String> = shaders
        .iter()
        .filter(|s| read_for(shaders, &shader_name(s)).is_some())
        .map(shader_name)
        .filter(|n| !names.contains(n))
        .collect();
    others.sort();
    others.dedup();
    names.extend(others);
    let spatial = names.into_iter().filter_map(|name| {
        Some(match read_for(shaders, &name) {
            Some((s, h)) => Known {
                declaration: h.declaration,
                built: Built::Drawn(Paths {
                    cpu: s.resource.path.parent() == package
                        && vtium_render::filter::CpuSpatial::new(&name, &[]).is_some(),
                    gpu: true,
                }),
                file: Some(s.resource.path.clone()),
                motion: h.motion,
            },
            None => Known {
                declaration: vtium_render::filter::spatial(&name)?,
                built: Built::Declared,
                file: None,
                motion: Motion::default(),
            },
        })
    });
    color.chain(spatial).collect()
}

/// The name a shader file gives its filter: its file's name without the
/// suffix of its dialect.
fn shader_name(s: &Shader) -> String {
    stem(
        &s.resource.path,
        match s.dialect {
            Dialect::Vtium => SHADER_SUFFIX,
            Dialect::Ghostty => GHOSTTY_SUFFIX,
        },
    )
}

/// Marks each shader that vtium does not read because another file of its
/// name comes first: in each folder vtium looks for `NAME.vtshader` before
/// `NAME.glsl`, and the administrator's folder, the last of
/// `folders.shaders`, comes before the package's.
fn mark_hidden_shaders(shaders: &mut [Shader], folders: &Folders) {
    let last = folders.shaders.last().map(PathBuf::as_path);
    let rank = |s: &Shader| {
        let admin = s.resource.path.parent() == last;
        (!admin, s.dialect == Dialect::Ghostty)
    };
    let system: Vec<(String, (bool, bool))> = shaders
        .iter()
        .filter(|s| !s.resource.own)
        .map(|s| (shader_name(s), rank(s)))
        .collect();
    for s in shaders.iter_mut().filter(|s| !s.resource.own) {
        let (name, mine) = (shader_name(s), rank(s));
        s.resource.hidden = system.iter().any(|(n, r)| *n == name && *r < mine);
    }
}

/// What a vtlook is read with: the folder of the color maps, the trust
/// rule, the shaders found in `folders`, the filters vtium knows, and the
/// account the gate's rule is for.
struct Read<'a> {
    looks: &'a Path,
    trust: &'a vtium_settings::Trust,
    shaders: &'a [Shader],
    folders: &'a Folders,
    filters: &'a [Known],
    euid: u32,
}

/// The vtlook `name` read from `dir` as `read` says: its filters, whether
/// vtium reads it, and the color maps it names in `read.looks`. The file
/// is read through the reader vtium uses, with each spatial section looked
/// up among the shader files found that pass the trust rule, the
/// administrator's folder first, and the filters come from its section
/// headings, so a vtlook that does not read still lists them.
fn read_vtlook(name: &str, dir: &Path, read: &Read) -> Vtlook {
    use vtium_settings::batch::{Batch, Entry};
    let file = dir.join(format!("{name}{SUFFIX}"));
    let mut out = Vtlook {
        name: name.to_owned(),
        file: Some(file.clone()),
        from: From::Administrator,
        hidden: false,
        filters: Vec::new(),
        reads: Ok(()),
        files: Vec::new(),
    };
    let first = |failure: vtlook::Failure| {
        failure
            .reports
            .first()
            .map_or_else(String::new, |r| format!("{}: {r}", r.at()))
    };
    let bytes =
        match vtium_settings::read_limited(&file, read.trust, vtium_settings::VTLOOK_FILE_MAX) {
            Ok(Some(bytes)) if vtlook::named(name) => bytes,
            _ => {
                // the reader's own words for a file it cannot open
                out.reads = vtlook::read(name, dir, read.trust)
                    .map(|_| ())
                    .map_err(first);
                return out;
            }
        };
    out.filters = sections(&bytes, read.filters);
    let usable: Vec<Entry> = read
        .shaders
        .iter()
        .filter(|s| !s.resource.own && s.resource.trust.is_ok())
        .map(|s| Entry::Path(s.resource.path.clone()))
        .collect();
    let gate = vtium_settings::cullet::Gate::new(
        vtium_settings::cullet::Rule::running_as(read.euid),
        None,
        Batch::new(usable),
    );
    let folders: Vec<&Path> = read
        .folders
        .shaders
        .iter()
        .rev()
        .map(PathBuf::as_path)
        .collect();
    let shaders = vtlook::Shaders {
        folders: &folders,
        gate: &gate,
    };
    match vtlook::find_with(name, &[dir], read.trust, &shaders) {
        Ok(look) => {
            out.files = crate::batch::named_files(&look, read.looks);
            // each section's filter as the reader read it, by its layer
            // and name, which a vtlook that reads names once
            let read: Vec<&vtlook::Filter> = look
                .color
                .iter()
                .chain(&look.spatial)
                .chain(&look.planned)
                .collect();
            for filter in &mut out.filters {
                let Some(read) = read.iter().find(|r| {
                    r.declaration.layer == filter.layer && r.declaration.name == filter.name
                }) else {
                    continue;
                };
                filter.settings = read
                    .values
                    .iter()
                    .map(|(n, v)| ((*n).to_owned(), value(v)))
                    .collect();
                // the flags of the shader file the reader took for it
                filter.motion = read
                    .shader
                    .as_deref()
                    .map_or_else(Motion::default, Motion::of);
            }
        }
        Err(failure) => out.reads = Err(first(failure)),
    }
    out
}

/// The filters a vtlook's text `bytes` names, from its section headings,
/// `[color NAME]` and `[spatial NAME]`, each with the `key = value` lines
/// below it, at most as many as a vtlook may hold, and each marked as
/// `filters`, the filters vtium knows, mark it.
fn sections(bytes: &[u8], filters: &[Known]) -> Vec<Filter> {
    let text = String::from_utf8_lossy(bytes);
    let mut out: Vec<Filter> = Vec::new();
    let mut open = false;
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(heading) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            let mut words = heading.split_whitespace();
            let layer = match words.next() {
                Some("color") => Some(Layer::Color),
                Some("spatial") => Some(Layer::Spatial),
                _ => None,
            };
            open = false;
            if let (Some(layer), Some(name)) = (layer, words.next())
                && out.len() < vtium_settings::VTLOOK_SECTIONS_MAX
            {
                out.push(Filter {
                    layer,
                    name: name.to_owned(),
                    settings: Vec::new(),
                    built: built(filters, layer, name),
                    motion: Motion::default(),
                });
                open = true;
            }
            continue;
        }
        if let (true, Some(filter), Some((key, value))) =
            (open, out.last_mut(), line.split_once('='))
            && filter.settings.len() < vtium_settings::VTLOOK_SECTIONS_MAX
        {
            filter
                .settings
                .push((key.trim().to_owned(), value.trim().to_owned()));
        }
    }
    out
}

/// Whether vtium draws the filter `name` of `layer`, as `filters`, the
/// filters vtium knows, mark it.
fn built(filters: &[Known], layer: Layer, name: &str) -> Built {
    filters
        .iter()
        .find(|k| k.declaration.layer == layer && k.declaration.name == name)
        .map_or(Built::Unknown, |k| k.built)
}

/// A filter's value as a vtlook writes it.
fn value(v: &vtlook::Value) -> String {
    use vtlook::Value;
    match v {
        Value::Number(n) => n.to_string(),
        Value::Integer(n) => n.to_string(),
        Value::Color([r, g, b]) => format!("{r},{g},{b}"),
        Value::Choice(c) => (*c).to_owned(),
        Value::Switch(on) => if *on { "on" } else { "off" }.to_owned(),
        Value::File(file) => file.clone(),
    }
}
