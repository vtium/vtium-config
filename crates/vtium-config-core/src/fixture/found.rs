//! The resources found on the fixtures' machines. [`padnoir`] holds the
//! screen map's, as the old TUI's fixture lists them: five font files,
//! five vtlooks, four color maps, five color scheme files and three
//! pointer themes, each with the marks a test needs to see. [`large`]
//! holds 3,000 font files and 200 vtlooks, besides color maps, shaders,
//! color schemes and pointer themes enough to scroll every list. Neither
//! reads a folder: every entry is made in memory, and every name and
//! number of the large set comes from its place in a loop, so both are
//! the same each time they are built.
//!
//! References:
//! - ADR-1206 D10, "Tests at both ends": each card that rebuilds a tab tests its screens with the screen map's fixture and with a large fixture of many displays, inputs and fonts.

use std::path::{Path, PathBuf};

use vtium_settings::batch::Folder as ListFolder;

use crate::describe::{Description, Face, Format, Group, SCRIPTS, Strike};
use crate::discover::{Described, Duplicate, Place};
use crate::found::effects::{
    Built, Dialect, Filter, From, Header, Motion, Paths, Shader, Vtlook, known,
};
use crate::found::fonts::FontFile;
use crate::found::palettes::Scheme;
use crate::found::{Effects, Fonts, Found, Kind, Origin, Palettes, Resource};
use vtium_settings::vtlook::Fault;

/// The font in the person's own folder that the screen map's machine
/// lists.
pub const OWN_FONT: &str = "/home/user/.local/share/fonts/Mine-Regular.ttf";

/// The package list that activates vtium's own fonts on both machines.
pub const PACKAGE_LIST: &str = "vtium-fonts";

/// The administrator's palette folder of the fixtures' color schemes,
/// whose files the fixtures count as the person's own installed schemes.
pub const ETC_PALETTES: &str = "/etc/vtium/palettes";

/// How many font files the large set holds.
pub const LARGE_FONTS: usize = 3_000;

/// How many vtlooks the large set holds besides No filter.
pub const LARGE_VTLOOKS: usize = 200;

/// The trust rule's refusal of a file that belongs to user 1000.
fn not_root(path: &str) -> Result<(), String> {
    Err(format!(
        "{path}: the file belongs to user 1000, and only root may own it." // not on screen: the fixture's stand-in for a machine
    ))
}

/// A resource at `path` of `kind`, trusted, from `origin`.
fn resource(path: &str, kind: Kind, origin: Origin) -> Resource {
    Resource {
        path: PathBuf::from(path),
        kind,
        trust: Ok(()),
        own: false,
        hidden: false,
        origin,
    }
}

/// The list of vtium-fonts, the package that activates vtium's own fonts.
fn package_list() -> Origin {
    Origin::List {
        name: PACKAGE_LIST.to_owned(),
        folder: ListFolder::Package,
    }
}

/// The screen map's machine's resources: the fonts of [`padnoir_fonts`],
/// each described as [`described`] says; the effects of
/// [`padnoir_effects`]; the color schemes of [`padnoir_palettes`]; and the
/// pointer themes of [`padnoir_pointers`].
pub fn padnoir() -> Found {
    let mut fonts = padnoir_fonts();
    let answers = fonts
        .files()
        .iter()
        .map(|f| (f.path().to_path_buf(), described(f.path())))
        .collect();
    fonts.describe(answers);
    Found {
        fonts,
        effects: padnoir_effects(),
        palettes: padnoir_palettes(),
        pointers: padnoir_pointers(),
        places: None,
        ..Found::default()
    }
}

/// The screen map's font files, in the scan's order, none described yet:
/// DejaVu Sans Mono, which the batch file activates; a Terminus strike,
/// which nothing activates; Noto Color Emoji in the administrator's
/// folder, which fails the trust rule and repeats the package's file of
/// the same bytes; vtium's own Cullet Mono, which vtium-fonts's list
/// activates; and a font in the person's own folder, which vtium cannot
/// use.
pub fn padnoir_fonts() -> Fonts {
    let file = |path: &str, place, origin| FontFile {
        resource: Resource {
            own: place == Place::User,
            ..resource(path, Kind::Font, origin)
        },
        place,
        duplicate: None,
        described: None,
        asked: false,
    };
    let emoji_path = "/usr/local/share/fonts/NotoColorEmoji.ttf";
    let mut emoji = file(emoji_path, Place::System, Origin::Nothing);
    emoji.resource.trust = not_root(emoji_path);
    emoji.duplicate = Some(Duplicate {
        of: PathBuf::from("/usr/share/fonts/noto/NotoColorEmoji.ttf"),
        same_bytes: true,
    });
    Fonts::new(vec![
        file(
            "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
            Place::System,
            Origin::BatchFile,
        ),
        file(
            "/usr/share/fonts/misc/ter-u16n.otb",
            Place::System,
            Origin::Nothing,
        ),
        emoji,
        file(
            "/usr/share/vtium/fonts/cullet-mono.otf",
            Place::Vtium,
            package_list(),
        ),
        file(OWN_FONT, Place::User, Origin::Nothing),
    ])
}

/// One face of `family`, Regular, version 2.37, covering printable ASCII.
fn face(
    family: &str,
    outline: bool,
    monospaced: bool,
    scripts: &[&'static str],
    groups: &[Group],
) -> Face {
    Face {
        family: family.to_owned(),
        style: "Regular".to_owned(),
        version: Some("2.37".to_owned()),
        outline,
        monospaced,
        scripts: scripts.to_vec(),
        groups: groups.to_vec(),
        strikes: Vec::new(),
        codepoints: 3_000,
        coverage: vec![(0x20, 0x7e)],
        coverage_cut: false,
    }
}

/// What a stand-in font helper says of the screen map's font files: each
/// face as the real font helper would describe it, and that any other
/// path is no font.
pub fn described(path: &Path) -> Described {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let faces = match name {
        "DejaVuSansMono.ttf" => vec![face(
            "DejaVu Sans Mono", // not on screen: the fixture's stand-in for a machine
            true,
            true,
            &["Latin", "Greek", "Cyrillic"],
            &[Group::BoxDrawing, Group::Powerline],
        )],
        "ter-u16n.otb" => vec![Face {
            strikes: vec![Strike {
                width: 8,
                height: 16,
            }],
            ..face(
                "Terminus",
                false,
                true,
                &["Latin", "Cyrillic"],
                &[Group::BoxDrawing],
            )
        }],
        // an emoji font holds emoji alone, so it fills no look's text
        // role
        "NotoColorEmoji.ttf" => vec![Face {
            coverage: vec![(0x1f300, 0x1f64f), (0x1f680, 0x1f6ff), (0x1f900, 0x1f9ff)],
            ..face(
                "Noto Color Emoji", // not on screen: the fixture's stand-in for a machine
                true,
                false,
                &[],
                &[Group::ColorEmoji],
            )
        }],
        "cullet-mono.otf" => vec![face(
            "Cullet Mono", // not on screen: the fixture's stand-in for a machine
            true,
            true,
            &["Latin", "Greek", "Cyrillic"],
            &[Group::BoxDrawing, Group::NerdFonts],
        )],
        "Mine-Regular.ttf" => vec![face("Mine", true, false, &["Latin"], &[])],
        _ => return Described::NotAFont("there is no such file".to_owned()), // not on screen: the fixture's stand-in for a machine
    };
    Described::Font(Description {
        format: Format::OpenType,
        faces,
    })
}

/// A vtlook of the fixtures: `name` from `from`, with `filters`, as vtium
/// reads it or with its first error.
fn vtlook(
    name: &str,
    from: From,
    filters: Vec<Filter>,
    reads: Result<(), String>,
    maps: &[&str],
) -> Vtlook {
    let file = match from {
        From::BuiltIn => None,
        From::Preset => Some(format!("/usr/share/vtium/looks/{name}.vtlook")),
        From::Administrator => Some(format!("/etc/vtium/looks/{name}.vtlook")),
    };
    Vtlook {
        name: name.to_owned(),
        file: file.map(PathBuf::from),
        from,
        hidden: false,
        filters,
        reads,
        files: maps.iter().map(PathBuf::from).collect(),
    }
}

/// A filter named `name` with `settings`, a spatial filter where
/// `spatial` says so and a color filter otherwise.
fn filter(spatial: bool, name: &str, settings: &[(&str, &str)], built: Built) -> Filter {
    use vtium_render::filter::Layer;
    Filter {
        layer: if spatial {
            Layer::Spatial
        } else {
            Layer::Color
        },
        name: name.to_owned(),
        settings: settings
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect(),
        built,
        motion: Motion::default(),
    }
}

/// A tint of `color`, as vtium reads one with its defaults.
fn tint(color: &str) -> Filter {
    filter(
        false,
        "tint",
        &[("color", color), ("amount", "1"), ("floor", "0")],
        Built::Drawn(Paths::BOTH),
    )
}

/// The screen map's effects: No filter; the presets amber, crt and
/// green; the administrator's green, which does not read and hides the
/// preset, and sepia, which names the color map sepia.cube; the color maps
/// sepia.cube, which the batch file activates, warm.cube, which nothing
/// activates, loose.cube, which fails the trust rule, and mine.cube in the
/// person's own folder; and the package's five shaders, which the batch
/// file activates.
pub fn padnoir_effects() -> Effects {
    let mut green = vtlook("green", From::Preset, vec![tint("51,255,102")], Ok(()), &[]);
    green.hidden = true;
    let map =
        |name: &str, origin| resource(&format!("/etc/vtium/looks/{name}"), Kind::ColorMap, origin);
    let mut loose = map("loose.cube", Origin::Nothing);
    loose.trust = not_root("/etc/vtium/looks/loose.cube");
    let mine = Resource {
        own: true,
        ..resource(
            "/home/user/.config/vtium/looks/mine.cube",
            Kind::ColorMap,
            Origin::Nothing,
        )
    };
    let shaders = packaged_shaders(&Origin::BatchFile);
    Effects {
        vtlooks: vec![
            vtlook("default", From::BuiltIn, Vec::new(), Ok(()), &[]),
            vtlook("amber", From::Preset, vec![tint("255,176,0")], Ok(()), &[]),
            vtlook("crt", From::Preset, crt(), Ok(()), &[]),
            green,
            vtlook(
                "green",
                From::Administrator,
                vec![filter(false, "glow", &[], Built::Unknown)],
                Err("/etc/vtium/looks/green.vtlook:2: color filter 1 of 1, glow: checking: found glow, expected gamma, contrast, tint, color-blind, cube or levels".to_owned()), // not on screen: the fixture's stand-in for a machine
                &[],
            ),
            vtlook(
                "sepia",
                From::Administrator,
                vec![filter(false, "cube", &[("file", "sepia.cube")], Built::Drawn(Paths::BOTH))],
                Ok(()),
                &["/etc/vtium/looks/sepia.cube"],
            ),
        ],
        maps: vec![
            map("sepia.cube", Origin::BatchFile),
            map("warm.cube", Origin::Nothing),
            loose,
            mine,
        ],
        filters: known(&shaders, Some(Path::new(PACKAGE_SHADERS))),
        shaders,
    }
}

/// The package's shader folder on the fixtures' machines.
const PACKAGE_SHADERS: &str = "/usr/share/vtium/shaders";

/// A stand-in for the shader `roll`, a band of slightly brighter rows
/// rolling down the picture, which reads the time.
pub const ROLL: &str = "#pragma vtium shader 1\n#pragma vtium help \"A band of slightly brighter rows rolls down the picture.\"\n#pragma vtium license MIT\n#pragma vtium reach 0\n#pragma vtium reads 1\n#pragma vtium time\n#pragma vtium param speed number 0 1000 60 \"Rows the band moves each second.\"\n\nvec4 apply(vec2 at) {\n    vec4 c = SPATIAL_IN(at);\n    if (mod(at.y - vtTime * speed, 64.0) < 4.0) c.rgb = min(c.rgb * 1.2 + 0.05, 1.0);\n    return c;\n}\n"; // not on screen: the fixture's stand-in for a shader file

/// A stand-in for an afterglow, which reads its previous frame.
pub const TRAIL: &str = "#pragma vtium shader 1\n#pragma vtium help \"Lit pixels fade out slowly.\"\n#pragma vtium license MIT\n#pragma vtium reach 0\n#pragma vtium reads 1\n#pragma vtium feedback\n\nvec4 apply(vec2 at) {\n    vec4 c = SPATIAL_IN(at);\n    return vec4(max(c.rgb, SPATIAL_PREV().rgb * 0.6), c.a);\n}\n"; // not on screen: the fixture's stand-in for a shader file

/// Adds to `effects` two shaders of the administrator's that move, and a
/// vtlook of the administrator's for each: `roll`, which reads the time,
/// and the vtlook `rolling`, which holds it with a tint; and `trail`,
/// which reads its previous frame, and the vtlook `trails`, which holds
/// it. The batch file activates both shaders. The filters vtium knows are
/// listed again with the two.
pub fn animated(effects: &mut Effects) {
    for (name, text) in [("roll", ROLL), ("trail", TRAIL)] {
        let file = format!("/etc/vtium/shaders/{name}.vtshader");
        effects.shaders.push(Shader {
            resource: resource(&file, Kind::Shader, Origin::BatchFile),
            dialect: Dialect::Vtium,
            header: Some(read_header(name, &file, text)),
        });
    }
    effects.filters = known(&effects.shaders, Some(Path::new(PACKAGE_SHADERS)));
    let moving = |name: &str, settings: &[(&str, &str)], time| Filter {
        motion: Motion {
            time,
            feedback: !time,
        },
        ..filter(
            true,
            name,
            settings,
            Built::Drawn(Paths {
                cpu: false,
                gpu: true,
            }),
        )
    };
    effects.vtlooks.push(vtlook(
        "rolling",
        From::Administrator,
        vec![moving("roll", &[("speed", "60")], true), tint("255,176,0")],
        Ok(()),
        &[],
    ));
    effects.vtlooks.push(vtlook(
        "trails",
        From::Administrator,
        vec![moving("trail", &[], false)],
        Ok(()),
        &[],
    ));
}

/// The package's five shaders, each with the text vtium ships, read as
/// vtium reads its header, with the activation's origin `origin`.
fn packaged_shaders(origin: &Origin) -> Vec<Shader> {
    const TEXTS: [(&str, &str); 5] = [
        (
            "curvature",
            include_str!("../../../vtium/install/shaders/curvature.vtshader"),
        ),
        (
            "glow",
            include_str!("../../../vtium/install/shaders/glow.vtshader"),
        ),
        (
            "mask",
            include_str!("../../../vtium/install/shaders/mask.vtshader"),
        ),
        (
            "scanlines",
            include_str!("../../../vtium/install/shaders/scanlines.vtshader"),
        ),
        (
            "sharpen",
            include_str!("../../../vtium/install/shaders/sharpen.vtshader"),
        ),
    ];
    TEXTS
        .iter()
        .map(|(name, text)| {
            let file = format!("{PACKAGE_SHADERS}/{name}.vtshader");
            let header = read_header(name, &file, text);
            Shader {
                resource: resource(&file, Kind::Shader, origin.clone()),
                dialect: Dialect::Vtium,
                header: Some(header),
            }
        })
        .collect()
}

/// The crt preset's filters, each at its default, as vtium reads them.
fn crt() -> Vec<Filter> {
    let drawn = |cpu| Built::Drawn(Paths { cpu, gpu: true });
    vec![
        filter(
            true,
            "scanlines",
            &[("period", "3"), ("strength", "0.3")],
            drawn(true),
        ),
        filter(
            true,
            "curvature",
            &[
                ("horizontal", "0.031"),
                ("vertical", "0.042"),
                ("vignette", "0.25"),
            ],
            drawn(false),
        ),
        filter(
            true,
            "glow",
            &[("strength", "0.3"), ("radius", "4"), ("threshold", "0.5")],
            drawn(false),
        ),
        filter(
            true,
            "mask",
            &[("kind", "grille"), ("strength", "0.3"), ("size", "1")],
            drawn(true),
        ),
    ]
}

/// A color scheme of the fixtures: its 16 colors stepping from `dark` to
/// `light`, with `accent` as its red, and its foreground and background.
fn colors(dark: u8, light: u8, accent: [u8; 3]) -> vtium_term::Palette {
    use vtium_term::Rgb;
    let mut sixteen = [Rgb::default(); 16];
    for (i, c) in sixteen.iter_mut().enumerate() {
        let step = u8::try_from(i)
            .unwrap_or(0)
            .saturating_mul(light.saturating_sub(dark) / 16);
        let v = dark.saturating_add(step);
        *c = Rgb::new(v, v.saturating_add(8), v.saturating_add(16));
    }
    if let Some(red) = sixteen.get_mut(1) {
        *red = Rgb::new(accent[0], accent[1], accent[2]);
    }
    vtium_term::Palette::custom(
        sixteen,
        Rgb::new(light, light, light),
        Rgb::new(dark, dark, dark),
    )
}

/// A color scheme file `name` in `dir`, from `origin`, with `colors`.
fn scheme(
    dir: &str,
    name: &str,
    origin: Origin,
    colors: Result<vtium_term::Palette, String>,
) -> Scheme {
    Scheme {
        name: name.to_owned(),
        resource: resource(&format!("{dir}/{name}.palette"), Kind::ColorScheme, origin),
        colors,
    }
}

/// The screen map's color schemes: the built-in ones; the package's dusk,
/// which the administrator's dusk hides, and paper; the administrator's
/// dusk; loose, which fails the trust rule; and broken, which does not
/// read. The batch file activates both dusks and paper. No folder is
/// named, so no look of the fixture uses a scheme file: the rule that
/// names those looks reads the files on the disk, and a test that needs
/// one writes its own folder.
///
/// Every scheme here is made up for the tests, and none is a scheme vtium
/// ships. paper is a light scheme of the tests' own: vtium's e-ink scheme
/// is ink, in crates/vtium/install/palettes.
pub fn padnoir_palettes() -> Palettes {
    let (pkg, etc) = ("/usr/share/vtium/palettes", ETC_PALETTES);
    let mut dusk = scheme(
        pkg,
        "dusk",
        Origin::BatchFile,
        Ok(colors(20, 200, [200, 60, 60])),
    );
    dusk.resource.hidden = true;
    let mut loose = scheme(
        etc,
        "loose",
        Origin::Nothing,
        Ok(colors(0, 160, [255, 0, 0])),
    );
    loose.resource.trust = not_root("/etc/vtium/palettes/loose.palette");
    Palettes {
        built_in: vtium_term::PALETTE_NAMES.to_vec(),
        files: vec![
            dusk,
            scheme(pkg, "paper", Origin::BatchFile, Ok(colors(16, 240, [180, 40, 40]))),
            scheme(etc, "dusk", Origin::BatchFile, Ok(colors(24, 216, [220, 80, 40]))),
            loose,
            scheme(
                etc,
                "broken",
                Origin::Nothing,
                Err("/etc/vtium/palettes/broken.palette:3: This line is not a setting. Each line of a color scheme reads key = value, or is a comment that starts with #.".to_owned()), // not on screen: the fixture's stand-in for a machine
            ),
        ],
        folders: Vec::new(),
    }
}

/// The screen map's pointer themes: vtium's own pictures, which the batch
/// file activates; the cursor theme Adwaita, which nothing activates; and
/// stray, whose link leaves its folder, so it fails the trust rule.
pub fn padnoir_pointers() -> Vec<Resource> {
    let mut stray = resource(
        "/usr/share/icons/stray",
        Kind::PointerTheme,
        Origin::Nothing,
    );
    stray.trust = Err(
        "/usr/share/icons/stray/cursors/left_ptr: this symbolic link leaves the theme's folder." // not on screen: the fixture's stand-in for a machine
            .to_owned(),
    );
    vec![
        resource(
            "/usr/share/vtium/pointers.svg",
            Kind::PointerTheme,
            Origin::BatchFile,
        ),
        resource(
            "/usr/share/icons/Adwaita",
            Kind::PointerTheme,
            Origin::Nothing,
        ),
        stray,
    ]
}

/// The large machine's resources: [`LARGE_FONTS`] font files across every
/// kind of folder, each described, a few of them failing the trust rule;
/// [`LARGE_VTLOOKS`] vtlooks, half presets and half the administrator's,
/// some of which hide a preset and some of which name a planned spatial
/// filter; 40 color maps; 12 shaders; 60 color schemes; and 40 pointer
/// themes.
pub fn large() -> Found {
    let mut fonts = large_fonts();
    let answers = fonts
        .files()
        .iter()
        .enumerate()
        .map(|(i, f)| (f.path().to_path_buf(), large_description(i)))
        .collect();
    fonts.describe(answers);
    Found {
        fonts,
        effects: large_effects(),
        palettes: large_palettes(),
        pointers: (0..40)
            .map(|i| {
                resource(
                    &format!("/usr/share/icons/Theme-{i:02}"),
                    Kind::PointerTheme,
                    if i % 5 == 0 {
                        Origin::BatchFile
                    } else {
                        Origin::Nothing
                    },
                )
            })
            .collect(),
        places: None,
        ..Found::default()
    }
}

/// Where the large set's font `i` sits, and the kind of folder.
fn large_font_path(i: usize) -> (String, Place) {
    match i % 10 {
        0 => (
            format!("/usr/share/kbd/consolefonts/console-{i:04}.psf.gz"),
            Place::Console,
        ),
        1 => (
            format!("/usr/share/vtium/fonts/vtium-{i:04}.otf"),
            Place::Vtium,
        ),
        2 => (
            format!("/home/user/.local/share/fonts/Mine-{i:04}.ttf"),
            Place::User,
        ),
        3 => (
            format!("/usr/local/share/fonts/Local-{i:04}.ttf"),
            Place::System,
        ),
        _ => (
            format!(
                "/usr/share/fonts/family-{:03}/Family{i:04}-Regular.ttf",
                i / 10
            ),
            Place::System,
        ),
    }
}

/// The large set's font files, none described yet.
pub fn large_fonts() -> Fonts {
    Fonts::new(
        (0..LARGE_FONTS)
            .map(|i| {
                let (path, place) = large_font_path(i);
                let origin = match (place, i % 4) {
                    (Place::User, _) => Origin::Nothing,
                    (Place::Vtium, _) => package_list(),
                    (_, 0) => Origin::BatchFile,
                    _ => Origin::Nothing,
                };
                let mut file = FontFile {
                    resource: Resource {
                        own: place == Place::User,
                        ..resource(&path, Kind::Font, origin)
                    },
                    place,
                    duplicate: None,
                    described: None,
                    asked: false,
                };
                if i % 50 == 13 {
                    file.resource.trust = not_root(&path);
                }
                file
            })
            .collect(),
    )
}

/// What the stand-in font helper says of the large set's font `i`: a
/// family of its own, outline or bitmap, monospaced or proportional, with
/// scripts and groups that step through every filter.
fn large_description(i: usize) -> Described {
    let outline = !i.is_multiple_of(10) && !i.is_multiple_of(3);
    let scripts: Vec<&'static str> = SCRIPTS
        .iter()
        .skip(i % SCRIPTS.len())
        .take(1 + i % 3)
        .map(|s| s.name)
        .collect();
    let groups: Vec<Group> = Group::ALL
        .iter()
        .copied()
        .filter(|g| (*g as usize + i).is_multiple_of(4))
        .collect();
    let mut f = face(
        &format!("Family {i:04}"), // not on screen: the fixture's stand-in for a machine
        outline,
        i.is_multiple_of(2),
        &scripts,
        &groups,
    );
    if !outline {
        let height = u32::try_from(12 + 2 * (i % 8)).unwrap_or(16);
        f.strikes = vec![Strike {
            width: height / 2,
            height,
        }];
    }
    Described::Font(Description {
        format: if outline {
            Format::OpenType
        } else {
            Format::Psf
        },
        faces: vec![f],
    })
}

/// The large set's effects.
fn large_effects() -> Effects {
    let mut vtlooks = vec![vtlook("default", From::BuiltIn, Vec::new(), Ok(()), &[])];
    let half = LARGE_VTLOOKS / 2;
    for i in 0..LARGE_VTLOOKS {
        let (from, n) = if i < half {
            (From::Preset, i)
        } else {
            (From::Administrator, i - half)
        };
        // every tenth administrator's vtlook takes a preset's name
        let name = if from == From::Preset || n.is_multiple_of(10) {
            format!("look-{n:03}")
        } else {
            format!("admin-{n:03}")
        };
        let mut filters = vec![
            filter(
                false,
                "gamma",
                &[("gamma", "1.2")],
                Built::Drawn(Paths::BOTH),
            ),
            tint("255,176,0"),
        ];
        // every fifth names a spatial filter vtium declares and finds no
        // shader file for, which reads, and every twenty-fifth one vtium
        // does not know, which does not
        let mut bloom = false;
        if n % 5 == 4 {
            filters.push(filter(
                true,
                "scanlines",
                &[("period", "3"), ("strength", "0.3")],
                Built::Declared,
            ));
        }
        if n % 25 == 24 {
            filters.push(filter(true, "bloom", &[], Built::Unknown));
            bloom = true;
        }
        let mut look = vtlook(&name, from, filters, Ok(()), &[]);
        if bloom {
            let file = look.file.clone().unwrap_or_default();
            look.reads = Err(format!(
                "{}:9: spatial filter 2 of 2, bloom: checking: found bloom, expected scanlines, sharpen, mask, curvature, glow or crt", // not on screen: the fixture's stand-in for a machine
                file.display()
            ));
        }
        look.hidden = from == From::Preset && n % 10 == 0;
        vtlooks.push(look);
    }
    let maps: Vec<Resource> = (0..40)
        .map(|i| {
            resource(
                &format!("/etc/vtium/looks/map-{i:02}.cube"),
                Kind::ColorMap,
                if i % 3 == 0 {
                    Origin::BatchFile
                } else {
                    Origin::Nothing
                },
            )
        })
        .collect();
    let shaders: Vec<Shader> = (0..12)
        .map(|i| {
            let (dir, dialect, suffix) = if i % 4 == 3 {
                ("/etc/vtium/shaders", Dialect::Ghostty, "glsl")
            } else {
                ("/usr/share/vtium/shaders", Dialect::Vtium, "vtshader")
            };
            let name = format!("shader-{i:02}");
            Shader {
                resource: resource(
                    &format!("{dir}/{name}.{suffix}"),
                    Kind::Shader,
                    Origin::Nothing,
                ),
                dialect,
                header: (dialect == Dialect::Vtium).then(|| header(&name)).flatten(),
            }
        })
        .collect();
    Effects {
        filters: known(&shaders, Some(Path::new(PACKAGE_SHADERS))),
        vtlooks,
        maps,
        shaders,
    }
}

/// The header of a stand-in shader `name`, with a line of help, the MIT
/// license and no parameter, as vtium reads it.
fn header(name: &str) -> Option<Result<Header, Fault>> {
    let text = "#pragma vtium shader 1\n#pragma vtium help \"Passes the picture through.\"\n#pragma vtium license MIT\n#pragma vtium reach 0\n#pragma vtium reads 1\n\nvec4 apply(vec2 at) { return SPATIAL_IN(at); }\n"; // not on screen: the fixture's stand-in for a shader file
    Some(read_header(
        name,
        &format!("{PACKAGE_SHADERS}/{name}.vtshader"),
        text,
    ))
}

/// The header of the shader `name` whose file `file` holds `text`, as
/// vtium reads it, or its first fault.
fn read_header(name: &str, file: &str, text: &str) -> Result<Header, Fault> {
    vtium_settings::vtlook::read_shader(name, Path::new(file), text.as_bytes())
        .map(Header::of)
        .map_err(|f| {
            f.faults.into_iter().next().unwrap_or(Fault {
                line: None,
                message: String::new(),
            })
        })
}

/// The large set's color schemes: 30 of the package's and 30 of the
/// administrator's, every sixth of which hides the package's of its name.
fn large_palettes() -> Palettes {
    let (pkg, etc) = ("/usr/share/vtium/palettes", ETC_PALETTES);
    let mut files = Vec::new();
    for (dir, admin) in [(pkg, false), (etc, true)] {
        for i in 0..30u8 {
            let name = format!("scheme-{i:02}");
            let mut s = scheme(
                dir,
                &name,
                if i % 2 == 0 {
                    Origin::BatchFile
                } else {
                    Origin::Nothing
                },
                Ok(colors(i, 200u8.saturating_add(i), [200, 40, i])),
            );
            s.resource.hidden = !admin && i % 6 == 0;
            if admin && i % 6 != 0 {
                s.name = format!("own-{i:02}");
                s.resource.path = PathBuf::from(format!("{etc}/own-{i:02}.palette"));
            }
            files.push(s);
        }
    }
    Palettes {
        built_in: vtium_term::PALETTE_NAMES.to_vec(),
        files,
        folders: Vec::new(),
    }
}
