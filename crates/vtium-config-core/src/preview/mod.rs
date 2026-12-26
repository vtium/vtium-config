//! The previews of the Fonts, Looks and Effects tabs (ADR-1201 D4): what a
//! tab previews and in which font ([`Source`], [`Preview`]), the picture
//! of the console that the font helper draws through [`crate::specimen`]
//! ([`picture`]), the lines a vtium console draws as the preview in its own
//! font ([`console`]), and where both go in the tab ([`place`]). A preview
//! never changes the live console or the document.
//!
//! A tab says what it previews with a [`Source`], which names the font by
//! itself, so no tab reads another tab's highlight. [`Preview`] reads the
//! source against the shared state and the [`Facts`] the shell knows about
//! the terminal and the machine, and gives what to ask the font helper for
//! ([`Preview::wanted`]) and the line beside the preview
//! ([`Preview::line`]). [`picture::Pictures`] keeps what was asked and
//! what came, and turns each answer of the font helper into the next step.
//! Where the picture goes is a `Rect` the tab gives, inside the viewer the
//! frame hands it, never a fixed row.
//!
//! In a vtium console that vtium-config can switch, the Fonts tab
//! previews as the console's own text, so a look used with `u` shows
//! there; the Effects tab, a font file and a pointer theme's card still
//! preview as pictures, since the console's text can show none of them
//! ([`pointers`] holds the card). The Looks tab previews a look as a
//! picture drawn with the look, its font set, size, colors and vtlook,
//! wherever this terminal shows pictures, and as the
//! console's own text in a vtium console that shows none. Where this
//! terminal shows no pictures, the preview is a line that describes the
//! font at its size.
//!
//! References:
//! - ADR-1201 D4: a picture of the console with the change applied, which leaves the live console alone, and the console's own text in a vtium console.
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet's note of 2026-12-02: the Looks tab's preview is a picture drawn with the look, in a vtium console too.
//! - ADR-1205 D8: the Effects tab previews an effect as a picture of the console with the effect applied.
//! - ADR-1206 D2: the pictures are part of the shared state, and the loop alone asks the font helper.
//! - ADR-1206 D4, "What the frame replaces in layout.rs": a picture is placed inside the viewer's Rect.

pub mod cards;
pub mod console;
pub mod kitty;
pub mod picture;
pub mod place;
pub mod pointers;
pub mod words;

use std::path::Path;

use crate::found::effects::Vtlook;
use crate::found::{Activation, Origin, Resource};
use crate::specimen::{Filter, Filtered, Outcome};
use crate::ui::{Console, Live, Message, Shared};

/// The colors a look's picture is drawn in, which the Looks tab hands its
/// preview.
pub use crate::specimen::SchemeColors;
pub use cards::{Article, Card};
pub use picture::{Answer, Asked, Caption, Pictures, Show, Unpictured};
pub use place::{Covered, Place};
pub use pointers::Pointers;
/// The character cell a font helper's answer names, which the shell's
/// events carry without a dependency on the font crate of their own.
pub use vtium_font::Cell;

/// The size in points a preview draws where the document sets none, or
/// sets it automatic: `vtium-config preview`'s default.
pub const POINTS: u32 = 12;

/// The display a picture shows where vtium-config finds none connected:
/// the VGA console's 640 by 480.
pub const ASSUMED_DISPLAY: (u32, u32) = (640, 480);

/// Looks and Effects lay out the sample at the console's cell size on
/// this nominal screen. The preview fits the occupied cells to the frame.
pub const PREVIEW_SCREEN: (u32, u32) = (1024, 768);

/// The most columns and rows a picture's screen is laid out at, whatever
/// the character cell. It bounds the work and memory of a picture, and
/// sits above what a full 8K display holds: about 1,100 columns at a
/// 7-pixel cell.
pub const GRID_MAX: (usize, usize) = (2048, 2048);

/// The character cell in pixels that vtium-config assumes where this
/// terminal reports no size in pixels.
pub const ASSUMED_CELL: (u32, u32) = (8, 16);

/// The smallest grid vtium-config runs in, columns by rows. Below it no
/// screen is drawn, so nothing is previewed.
///
/// References:
/// - ADR-1201 D3, "Where it runs": vtium-config needs a terminal of at least 80×25 cells.
pub const MIN_GRID: (usize, usize) = (80, 25);

/// A vtium console's text area in pixels, as XTWINOPS 14 reports it, and
/// the grid, columns by rows, that the console held when vtium-config
/// asked. vtium reports the text area as the grid times its font's cell,
/// so the text area is the displays' size cut down to whole cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextArea {
    pub pixels: (u32, u32),
    pub grid: (usize, usize),
}

impl TextArea {
    /// The displays' size in pixels that the console fills: `mode`, the
    /// size the displays share, where the text area is that size cut down
    /// to whole cells (at least the text area and less
    /// than one more cell on each side). Otherwise the displays are not
    /// that size, as when the console spans several displays, and the text
    /// area itself is the size.
    pub fn display(&self, mode: Option<(u32, u32)>) -> (u32, u32) {
        let cell = |px: u32, n: usize| u32::try_from(n).ok().and_then(|n| px.checked_div(n));
        let (Some(cw), Some(ch)) = (
            cell(self.pixels.0, self.grid.0),
            cell(self.pixels.1, self.grid.1),
        ) else {
            return self.pixels;
        };
        let within = |m: u32, px: u32, c: u32| m >= px && m < px.saturating_add(c.max(1));
        match mode {
            Some(m) if within(m.0, self.pixels.0, cw) && within(m.1, self.pixels.1, ch) => m,
            _ => self.pixels,
        }
    }
}

/// What a preview reads beside the shared state: what the shell knows of
/// this terminal and of the machine. The shell works these out as the
/// answers and the devices come, and hands them in with each call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    /// This terminal's grid, columns by rows.
    pub grid: (usize, usize),
    /// This terminal's character cell in pixels, where it reports its
    /// size in pixels.
    pub cell_px: Option<(u32, u32)>,
    /// The density a size in points is drawn at, in dots per inch.
    pub dpi: u32,
    /// The locale the detailed specimen's lines are chosen for.
    pub locale: String,
    /// Whether vtium-config draws color at all.
    pub color: bool,
    /// The size in pixels the displays share under the open document: the
    /// smallest width and the smallest height of the modes they run at.
    /// `None` where no display is connected.
    pub display: Option<(u32, u32)>,
    /// A vtium console's text area, where it reported one.
    pub text_area: Option<TextArea>,
    /// The console's terminal, as `VTIUM_HEAD` names it.
    pub head: Option<String>,
}

impl Facts {
    /// The facts of a terminal of `grid` cells, each `cell_px` pixels where
    /// it reports a size in pixels, drawn in color where `color` holds,
    /// with the text area a vtium console reported, on `machine`.
    pub fn of(
        machine: &Machine,
        grid: (usize, usize),
        cell_px: Option<(u32, u32)>,
        color: bool,
        text_area: Option<TextArea>,
    ) -> Facts {
        Facts {
            grid,
            cell_px,
            dpi: machine.dpi,
            locale: machine.locale.clone(),
            color,
            display: machine.display,
            text_area,
            head: machine.head.clone(),
        }
    }
}

/// A display's vertical density at its configured resolution. Two
/// graphics cards can have connectors with the same name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayDpi {
    pub connector: String,
    pub card: Option<String>,
    pub measured: Option<u32>,
}

/// The half of [`Facts`] that comes from the machine rather than the
/// terminal: the density, the locale, the size the displays share and the
/// console's terminal. The binary reads them at start, and the shared
/// state keeps them, so the shell builds the facts from them and the
/// terminal's size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Machine {
    pub densities: Vec<DisplayDpi>,
    /// The density a size in points is drawn at, in dots per inch.
    pub dpi: u32,
    /// The locale the detailed specimen's lines are chosen for.
    pub locale: String,
    /// The size in pixels the displays share, as [`Facts::display`] has
    /// it, `None` where no display is connected.
    pub display: Option<(u32, u32)>,
    /// The console's terminal, as `VTIUM_HEAD` names it.
    pub head: Option<String>,
}

impl Default for Machine {
    /// A machine with no display known, at the density a size in points
    /// is drawn at where the display says nothing, 96 dots per inch.
    fn default() -> Machine {
        Machine {
            densities: Vec::new(),
            dpi: DPI,
            locale: String::new(),
            display: None,
            head: None,
        }
    }
}

/// The density a size in points is drawn at where no display says what
/// its density is, in dots per inch.
pub const DPI: u32 = 96;

/// What a tab previews and where, which the tab's
/// `vtium_config_widgets::tab::Tab::preview` answers and the shell hands
/// the pictures: the font, how it shows, the font set it stands for, and
/// the place in the viewer. It borrows the effect it applies from the
/// shared state for `'a`.
#[derive(Clone, Debug)]
pub struct Previewed<'a> {
    /// The content to compare as the highlighted font or look changes.
    pub article: Article,
    /// The font, by a font set's or a built-in font's name or a font
    /// file's path; `None` for the font the console shows.
    pub font: Option<String>,
    /// How the font shows.
    pub shows: Shows<'a>,
    /// The font set the preview stands for, where only the document adds
    /// it, so the console cannot draw it before Save.
    pub in_document: Option<String>,
    /// Where the picture goes, `None` where the tab has no room for one.
    pub place: Option<Place>,
}

/// How a [`Previewed`] font shows, as [`Source`] names it.
#[derive(Clone, Copy, Debug)]
pub enum Shows<'a> {
    /// At the document's size: the detailed specimen where `detail` is
    /// set, otherwise vtium-config's screen drawn in it.
    Font { detail: bool },
    /// At `points` on the sample screen, in `colors` and drawn through
    /// `effect`: a look as the Looks tab previews it.
    Size {
        points: u32,
        dpi: u32,
        colors: SchemeColors,
        effect: Applied<'a>,
    },
    /// At the document's size on the sample screen, drawn through the
    /// effect.
    Effect(Applied<'a>),
    /// The pointers of the pointer theme at `theme`, at the console's
    /// pointer size.
    Pointers { theme: &'a Path },
}

impl Previewed<'_> {
    /// The preview's source, for [`Preview::of`].
    pub fn source(&self) -> Source<'_> {
        let font = self.font.as_deref();
        match self.shows {
            Shows::Font { detail } => Source::Font { font, detail },
            Shows::Size {
                points,
                dpi,
                colors,
                effect,
            } => Source::Size {
                font,
                points,
                dpi,
                colors,
                effect,
            },
            Shows::Effect(effect) => Source::Effect { font, effect },
            Shows::Pointers { theme } => Source::Pointers { theme },
        }
    }

    /// The preview of this on `shared` and `facts`, standing for the font
    /// set only the document adds. A size whose place holds no cell shows
    /// its line alone.
    pub fn on<'s>(&'s self, shared: &'s Shared, facts: &'s Facts) -> Preview<'s> {
        let empty = self.place.is_some_and(|p| p.width == 0 || p.height == 0);
        Preview {
            article: self.article,
            line_only: empty && matches!(self.shows, Shows::Size { .. }),
            ..Preview::of(shared, facts, self.source()).in_document(self.in_document.as_deref())
        }
    }

    /// Whether this is the Looks tab's sample drawn as a picture with the
    /// look, in a vtium console too.
    pub fn pictured(&self, shared: &Shared) -> bool {
        match self.shows {
            Shows::Size { .. } => look_pictured(shared, self.font.as_deref()),
            Shows::Font { .. } | Shows::Effect(_) | Shows::Pointers { .. } => false,
        }
    }
}

/// Whether the Looks tab's sample of `font` shows as a
/// picture drawn with the look, in a vtium console too: where this
/// terminal shows pictures, for a font the font helper can draw. Otherwise a vtium console draws the sample
/// as its own text.
///
/// References:
/// - ADR-1403 D11, "The tabs' layouts", the Looks bullet's note of 2026-12-02: the Looks tab's preview is a picture drawn with the look.
fn look_pictured(shared: &Shared, font: Option<&str>) -> bool {
    shared.console.graphics
        && font.is_some_and(|f| {
            shared.document().content().font_sets.kept.contains_key(f) || readable(shared, f)
        })
}

/// What a tab previews, and in which font: a font set's or a built-in
/// font's name, or a font file's path.
#[derive(Clone, Copy, Debug)]
pub enum Source<'a> {
    /// The tab previews nothing.
    Nothing,
    /// `font` at the document's size: its detailed specimen where `detail`
    /// is set, and otherwise a picture of vtium-config's screen drawn in
    /// it.
    Font { font: Option<&'a str>, detail: bool },
    /// `font` at `points` on the sample screen of [`PREVIEW_SCREEN`]
    /// pixels, in `colors` and drawn through `effect`, as a look draws it.
    /// A size of 0 is automatic. Where this terminal
    /// shows pictures, the sample fits inside the preview's frame.
    Size {
        font: Option<&'a str>,
        points: u32,
        dpi: u32,
        colors: SchemeColors,
        effect: Applied<'a>,
    },
    /// `font` at the document's size on the sample screen, drawn through
    /// `effect`.
    Effect {
        font: Option<&'a str>,
        effect: Applied<'a>,
    },
    /// The pointers of the pointer theme at `theme`: an SVG pointer file,
    /// or a cursor theme's folder.
    Pointers { theme: &'a Path },
}

/// The item the Effects tab highlights, as its preview applies it.
#[derive(Clone, Copy, Debug)]
pub enum Applied<'a> {
    /// The filter line, which applies no effect.
    Nothing,
    Vtlook(&'a Vtlook),
    Map(&'a Resource),
    Shader(&'a Resource),
}

impl Applied<'_> {
    /// The effect the picture is drawn through, with the color maps
    /// active in the document; `Ok(None)` for one that changes no color;
    /// or why vtium cannot use it, so the picture shows the console
    /// without it. A color map that is not active or fails the trust rule
    /// counts as missing, and a vtlook that does not read, or names such a
    /// color map, gives way to the built-in vtlook.
    ///
    /// References:
    /// - ADR-1205 D4: a resource the batch does not list, or that fails the trust rule, counts as missing.
    /// - ADR-1304 D6: a vtlook that fails at any stage gives way to the built-in vtlook.
    pub fn filter(&self, shared: &Shared) -> Result<Option<Filtered>, Message> {
        let plain = |text: String| Message {
            line: text,
            more: None,
        };
        let effects = &shared.found.effects;
        let filtered = |filter| {
            Ok(Some(Filtered {
                filter,
                active: effects
                    .maps
                    .iter()
                    .chain(effects.shaders.iter().map(|s| &s.resource))
                    .filter(|r| active(shared, r) && !r.own)
                    .map(|r| r.path.clone())
                    .collect(),
                // the administrator's folder first, as vtium looks a
                // shader up
                shaders: shared
                    .found
                    .places
                    .as_ref()
                    .map(|p| p.effects.shaders.iter().rev().cloned().collect())
                    .unwrap_or_default(),
            }))
        };
        match *self {
            Applied::Nothing => Ok(None),
            Applied::Shader(_) => Err(plain(words::EFFECT_SHADER.to_owned())),
            Applied::Map(r) => match unusable(shared, r) {
                Some(why) => Err(plain(words::map_unusable(why))),
                None => filtered(Filter::Cube(r.path.clone())),
            },
            Applied::Vtlook(v) => {
                let Some(file) = &v.file else {
                    return Ok(None);
                };
                if let Err(error) = &v.reads {
                    return Err(words::effect_vtlook_broken(error));
                }
                for named in v
                    .files
                    .iter()
                    .filter(|f| f.extension().is_some_and(|e| e == "cube"))
                {
                    let why = match shared.found.resource(named) {
                        None => Some(words::MAP_MISSING),
                        Some(r) => unusable(shared, r),
                    };
                    if let Some(why) = why {
                        let name = named.file_name().map_or_else(
                            || named.display().to_string(),
                            |n| n.to_string_lossy().into_owned(),
                        );
                        return Err(plain(words::vtlook_map_unusable(&name, why)));
                    }
                }
                filtered(Filter::Vtlook {
                    name: v.name.clone(),
                    file: file.clone(),
                })
            }
        }
    }
}

/// Whether the resource `r` is active once the open document's draft is
/// counted: the draft's change where it makes one, else the installed
/// batch's list.
fn active(shared: &Shared, r: &Resource) -> bool {
    match r.activation(&shared.document().content().active) {
        Activation::BuiltIn => true,
        Activation::Draft(change) => change == crate::batch::Change::Activate,
        Activation::Installed(origin) => matches!(
            origin,
            Origin::BatchFile | Origin::FreshInstall | Origin::List { .. }
        ),
    }
}

/// Why vtium cannot use the color map `r`, in the words of its marks, or
/// `None` when it can. Failing the trust rule comes before not being
/// active, since a file that fails the rule cannot be activated.
fn unusable(shared: &Shared, r: &Resource) -> Option<&'static str> {
    if r.own {
        Some(words::MAP_OWN)
    } else if r.trust.is_err() {
        Some(words::MAP_UNTRUSTED)
    } else if !active(shared, r) {
        Some(words::MAP_INACTIVE)
    } else {
        None
    }
}

/// What a picture of the console shows: the font, its size in points,
/// whether it is the detailed specimen in place of the picture of the
/// console, the effect the picture is drawn through, and the colors of
/// the look it is drawn in, where it shows a look, which fill its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted {
    pub article: Article,
    /// The complete set to measure and draw before Save, including changes to its roles.
    pub draft: Option<std::sync::Arc<str>>,
    pub font: String,
    pub points: u32,
    pub dpi: u32,
    pub detail: bool,
    pub filter: Option<Filtered>,
    pub colors: Option<SchemeColors>,
}

/// Whether `name` is a font file's path rather than a font set's or a
/// built-in font's name, which never holds a `/`.
pub fn is_file(name: &str) -> bool {
    name.starts_with('/')
}

/// Whether the font helper can draw `name`: a built-in font, an installed
/// font set that reads, or a font file found on the machine. A font set
/// that does not read is refused, and its list marks it so.
pub fn readable(shared: &Shared, name: &str) -> bool {
    if is_file(name) {
        return shared.found.fonts.file(Path::new(name)).is_some();
    }
    if crate::frit::RESERVED.contains(&name) {
        return true;
    }
    shared
        .document()
        .installed()
        .frits
        .get(name)
        .is_some_and(|bytes| {
            crate::frit::Frit::parse(bytes, &Path::new(name).with_extension("frit"), name).is_ok()
        })
}

/// Whether the Fonts and Looks tabs preview as text the console draws: in
/// a vtium console vtium-config can switch, so `u` shows a look on the
/// console itself.
pub fn text_preview(console: &Console) -> bool {
    console.live == Live::On
}

/// The connected displays that the draft routes to this group. Match
/// each connector on its own card so two GPUs can both have an HDMI-A-1.
pub fn group_displays<'a>(shared: &'a Shared, group: &str) -> Vec<&'a DisplayDpi> {
    let config =
        vtium_settings::sections(shared.document().text().as_bytes()).map(|r| r.parsed.config);
    routed(shared, config.as_ref(), group)
}

fn routed<'a>(
    shared: &'a Shared,
    config: Option<&vtium_settings::Config>,
    group: &str,
) -> Vec<&'a DisplayDpi> {
    let builtin;
    let config = match config {
        Some(c) if !c.uses_builtin() => c,
        _ => {
            builtin = vtium_settings::Config::builtin();
            &builtin
        }
    };
    let Some((index, head)) = config
        .heads
        .iter()
        .enumerate()
        .find(|(_, h)| h.name == group)
    else {
        return Vec::new();
    };
    let target = vtium_settings::Place::Head(index);
    let vts = &head.vts;
    shared
        .present
        .devices
        .iter()
        .filter_map(|id| {
            let connector = id.connector.as_deref()?;
            let here = if vts.is_empty() {
                config.walk(id).place == target
            } else {
                vts.iter().any(|&vt| config.walk_on(id, vt).place == target)
            };
            if !here {
                return None;
            }
            shared
                .machine
                .densities
                .iter()
                .find(|d| d.connector == connector && d.card == id.card)
        })
        .collect()
}

/// The density for a look on a display group, including a look the
/// person is still choosing. A group keeps its own density across looks.
///
/// References:
/// - ADR-1403 D5: a display group's settings override its look's.
/// - ADR-1200 D17: the configured density overrides the measured one.
pub fn dpi(shared: &Shared, head: Option<&str>, look: &str) -> u32 {
    resolve_dpi(shared, head, Some(look), shared.machine.dpi)
}

/// The density of the console's assigned look when the preview does not
/// name a different look. Use the measured density if no group applies.
pub fn console_dpi(shared: &Shared, measured: u32) -> u32 {
    let head = crate::using::console_head(shared);
    resolve_dpi(shared, head.as_deref(), None, measured)
}

fn resolve_dpi(shared: &Shared, head: Option<&str>, look: Option<&str>, measured: u32) -> u32 {
    let text = shared.document().text();
    let key = &vtium_settings::keys::DISPLAY_DPI;
    let config = vtium_settings::sections(text.as_bytes()).map(|r| r.parsed.config);
    let density = |settings: &[vtium_settings::Setting]| {
        settings
            .iter()
            .rev()
            .find(|s| s.key.name == key.name)?
            .value
            .parse()
            .ok()
    };
    if let Some(c) = &config {
        let group = head.and_then(|h| c.head(h));
        let selected = match look {
            Some(name) => c.looks.iter().find(|l| l.name == name),
            None => group.and_then(|h| c.look(h)),
        };
        if let Some(value) = group
            .and_then(|h| density(&h.settings))
            .or_else(|| selected.and_then(|l| density(&l.settings)))
        {
            return value;
        }
    }
    vtium_settings::setting(text, key.name)
        .filter(|v| vtium_settings::table_value(key, v).is_ok())
        .and_then(|v| v.parse().ok())
        .or_else(|| {
            routed(shared, config.as_ref(), head?)
                .iter()
                .map(|d| d.measured.unwrap_or(DPI))
                .min()
        })
        .unwrap_or(measured)
}

/// The open document's `font-size`, else [`POINTS`] for an automatic size
/// or none.
pub fn document_points(shared: &Shared) -> u32 {
    vtium_settings::setting(shared.document().text(), "font-size")
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|s| *s > 0)
        .unwrap_or(POINTS)
}

/// Automatic uses the display's pixel size directly. A round trip
/// through whole points can move a bitmap font to the next strike.
///
/// References:
/// - ADR-1200 D17: automatic size follows the display dimensions.
/// - ADR-1201 D4: the sample uses 12 points when the display is unknown.
pub fn height_of(facts: &Facts, wanted: &Wanted) -> u32 {
    if wanted.points != 0 {
        return crate::specimen::pixel_height(wanted.points, wanted.dpi);
    }
    match display(facts) {
        ((width, height), false) => vtium_font::auto_size(width, height, vtium_font::FALLBACK_SIZE),
        (_, true) => crate::specimen::pixel_height(POINTS, wanted.dpi),
    }
}

/// The display a picture's grid is counted on, and whether it is assumed.
/// In a vtium console that reported its text area, the grid comes from
/// that text area, so it is the grid that fills the console at the mode it
/// runs at. Elsewhere it comes from the size the displays share, else the
/// assumed 640×480.
pub fn display(facts: &Facts) -> ((u32, u32), bool) {
    if let Some(area) = &facts.text_area {
        return (area.display(facts.display), false);
    }
    match facts.display {
        Some(d) => (d, false),
        None => (ASSUMED_DISPLAY, true),
    }
}

/// The vtlook this vtium console draws with, where it is not the built-in
/// one: the installed vtium.conf's vtlook for the console's terminal, from
/// that terminal's look, else the top level. The console draws its whole
/// frame through that vtlook, so a picture shown in it is filtered a
/// second time. `None` outside a vtium console.
///
/// References:
/// - ADR-1304 D5: a head's vtlook comes from its look, else the top level, else the built-in one.
pub fn console_vtlook(shared: &Shared, facts: &Facts) -> Option<String> {
    if !matches!(shared.console.live, Live::On | Live::OpsOff) {
        return None;
    }
    let conf = shared.document().installed().text.as_deref()?;
    let top = vtium_settings::setting(conf, "vtlook");
    let own = facts.head.as_deref().and_then(|head| {
        let config = vtium_settings::sections(conf.as_bytes())?.parsed.config;
        let look = config.heads.iter().find(|h| h.name == head)?.look.clone();
        config
            .looks
            .into_iter()
            .find(|l| l.name == look)
            .and_then(|l| l.vtlook)
    });
    own.or(top)
        .filter(|v| v != vtium_settings::vtlook::DEFAULT && !v.is_empty())
}

/// What the open tab's preview reads: the shared state, the facts, and
/// what the tab previews. Update and the tab's view both read the preview
/// through this, and neither changes it.
#[derive(Clone, Copy, Debug)]
pub struct Preview<'a> {
    /// The display group's density for this sample, in dots per inch.
    pub dpi: u32,
    pub article: Article,
    pub shared: &'a Shared,
    pub facts: &'a Facts,
    pub source: Source<'a>,
    /// The font set the preview stands for, where only the document adds
    /// it. The console reads only installed font sets, so the line beside
    /// the console's own preview says that Use can apply it after Save.
    pub in_document: Option<&'a str>,
    /// The script cards that follow the detailed specimen, each with its
    /// place, which the tab's `Tab::cards` gives.
    pub cards: &'a [Card],
    /// A size whose place holds no picture and no text, such as a look's
    /// open card: only the line beside it shows, which names the cell and
    /// the grid the size gives, in a vtium console too.
    pub line_only: bool,
}

impl<'a> Preview<'a> {
    /// The preview of `source`, on the shared state and the facts.
    pub fn of(shared: &'a Shared, facts: &'a Facts, source: Source<'a>) -> Preview<'a> {
        let dpi = match source {
            Source::Size { dpi, .. } => dpi,
            Source::Nothing => facts.dpi,
            _ => console_dpi(shared, facts.dpi),
        };
        Preview {
            dpi,
            shared,
            facts,
            source,
            in_document: None,
            cards: &[],
            article: Article::default(),
            line_only: false,
        }
    }

    /// This preview with the script cards `cards` after its detailed
    /// specimen.
    pub fn with_cards(self, cards: &'a [Card]) -> Preview<'a> {
        Preview { cards, ..self }
    }

    /// This preview, standing for `name`, a font set only the document
    /// adds, where `name` is given.
    pub fn in_document(self, name: Option<&'a str>) -> Preview<'a> {
        Preview {
            in_document: name,
            ..self
        }
    }

    /// The font the preview shows.
    pub fn font(&self) -> Option<&'a str> {
        match self.source {
            Source::Font { font, .. } | Source::Size { font, .. } | Source::Effect { font, .. } => {
                font
            }
            Source::Nothing | Source::Pointers { .. } => None,
        }
    }

    /// Whether the grid is below the smallest vtium-config runs in.
    pub(super) fn too_small(&self) -> bool {
        self.facts.grid.0 < MIN_GRID.0 || self.facts.grid.1 < MIN_GRID.1
    }

    /// Whether the tab previews as a picture in a vtium console as well,
    /// where the other tabs preview as the console's own text: the
    /// Effects tab does, since the console's text cannot show an effect,
    /// as do a font file, the built-in face where graphics are available,
    /// and a pointer theme's card. So does the Looks tab's picture of
    /// a look, drawn in the look's font set, size and colors, where this
    /// terminal shows pictures. Where it shows none,
    /// the console's own text stands in.
    pub fn pictured_in_console(&self) -> bool {
        matches!(self.source, Source::Effect { .. } | Source::Pointers { .. })
            || self.font().is_some_and(is_file)
            || matches!(self.source, Source::Font { font: Some(name), .. }
                if self.shared.console.graphics && crate::frit::RESERVED.contains(&name))
            || matches!(self.source, Source::Size { font, .. }
                if look_pictured(self.shared, font))
    }

    /// Whether the preview is the console's own text: in a vtium console
    /// vtium-config can switch, for a preview the console can draw.
    pub fn in_console(&self) -> bool {
        text_preview(&self.shared.console) && !self.pictured_in_console() && !self.line_only
    }

    /// A pointer card in words needs no picture from the font helper.
    fn needs_helper(&self) -> bool {
        match self.source {
            Source::Pointers { .. } => self.shared.console.graphics && !self.too_small(),
            _ => !self.in_console() && self.wanted().is_some(),
        }
    }

    /// Whether the picture shows the sample screen, which the Looks and
    /// Effects tabs draw, in place of vtium-config's own screen.
    pub fn sample(&self) -> bool {
        matches!(self.source, Source::Size { .. } | Source::Effect { .. })
    }

    /// The change the tab previews now, if any: a font the font helper
    /// can draw, at the document's size or the size of the look.
    pub fn wanted(&self) -> Option<Wanted> {
        if self.too_small() {
            return None;
        }
        let font = self.font()?;
        let content = self.shared.document().content();
        let draft = content.font_sets.kept.get(font);
        if draft.is_some() {
            if !self.shared.console.graphics
                || matches!(self.source, Source::Font { detail: true, .. })
            {
                return None;
            }
        } else if !readable(self.shared, font) {
            return None;
        }
        let draft = draft.map(|text| crate::fontset::preview_text(text, &content.active));
        let font = font.to_owned();
        match self.source {
            Source::Font { detail, .. } => Some(Wanted {
                article: self.article,
                draft,
                font,
                points: document_points(self.shared),
                dpi: self.dpi,
                detail,
                filter: None,
                colors: None,
            }),
            Source::Size {
                points,
                dpi,
                colors,
                effect,
                ..
            } => (points > 0 || self.shared.console.graphics && !self.line_only).then(|| Wanted {
                article: self.article,
                draft,
                font,
                points,
                dpi,
                detail: false,
                // a vtlook vtium cannot use leaves the picture plain, as
                // the console draws the look without it
                filter: effect.filter(self.shared).ok().flatten(),
                colors: Some(colors),
            }),
            Source::Effect { effect, .. } => Some(Wanted {
                article: self.article,
                draft,
                font,
                points: document_points(self.shared),
                dpi: self.dpi,
                detail: false,
                // an effect vtium cannot use leaves the picture plain
                filter: effect.filter(self.shared).ok().flatten(),
                colors: None,
            }),
            Source::Nothing | Source::Pointers { .. } => None,
        }
    }

    /// The line beside the preview, with the full text behind it: beside
    /// a picture, what the picture shows; beside the console's own text,
    /// what the console draws it in; where this terminal shows no
    /// pictures, the font helper's description of the font at its size.
    /// `pictures` holds what was asked and what came.
    pub fn line(&self, pictures: &Pictures) -> Option<Message> {
        if let Some(why) = &pictures.unavailable
            && self.needs_helper()
        {
            return Some(words::unavailable(why));
        }
        match self.source {
            Source::Effect { effect, .. } => return self.effect_line(effect, pictures),
            Source::Pointers { .. } => return self.pointers_line(pictures),
            Source::Nothing | Source::Font { .. } | Source::Size { .. } => {}
        }
        if self.line_only {
            return self.size_line(pictures);
        }
        if self.in_console() && !self.too_small() {
            return match (self.source, self.in_document) {
                (Source::Font { .. }, Some(name)) => {
                    Some(words::console_caption_in_document(name, false))
                }
                (Source::Size { .. }, Some(name)) => {
                    Some(words::console_caption_in_document(name, true))
                }
                (Source::Font { .. }, None) => Some(words::console_font_caption(
                    self.shared.console.shown_font.as_deref(),
                )),
                // The helper cannot read the font for this look.
                (Source::Size { .. }, None) if self.shared.console.graphics => Some(Message {
                    line: words::CONSOLE_SIZE_CAPTION.to_owned(),
                    more: Some(words::CONSOLE_SIZE_MORE.to_owned()),
                }),
                // the look's picture needs a terminal that shows pictures
                (Source::Size { .. }, None) => Some(Message {
                    line: words::LOOK_NO_PICTURES.to_owned(),
                    more: Some(words::LOOK_NO_PICTURES_MORE.to_owned()),
                }),
                (Source::Effect { .. } | Source::Pointers { .. } | Source::Nothing, _) => None,
            };
        }
        let wanted = self.wanted()?;
        let height = height_of(self.facts, &wanted);
        if self.shared.console.graphics && wanted.detail {
            let (display, assumed) = display(self.facts);
            let summary = pictures
                .specimen
                .as_ref()
                .filter(|(f, h, _)| *f == wanted.font && *h == height)
                .map(|(_, _, s)| s);
            return Some(words::detail_caption(
                &wanted.font,
                wanted.points,
                summary,
                display,
                assumed,
            ));
        }
        if self.shared.console.graphics {
            return pictures.caption.as_ref().map(Caption::words);
        }
        let summary = pictures
            .summary
            .as_ref()
            .filter(|(f, h, _)| *f == wanted.font && *h == height)
            .map(|(_, _, s)| s);
        Some(match self.source {
            Source::Font { .. } => words::font_no_pictures(summary),
            _ => words::no_pictures(summary),
        })
    }

    /// The line of a size whose place holds nothing else: the cell and the
    /// grid the size gives, once the font helper has measured the font at
    /// that size, and `None` until then or at an automatic size.
    fn size_line(&self, pictures: &Pictures) -> Option<Message> {
        let wanted = self.wanted()?;
        if self.shared.console.graphics {
            return pictures
                .caption
                .as_ref()
                .filter(|c| c.font == wanted.font && c.points == wanted.points)
                .map(Caption::words);
        }
        let height = height_of(self.facts, &wanted);
        match pictures.summary.as_ref() {
            Some((font, h, Ok(s))) if *font == wanted.font && *h == height => {
                Some(words::size_summary(&wanted.font, wanted.points, s))
            }
            Some((font, h, Err(why))) if *font == wanted.font && *h == height => {
                Some(words::no_pictures(Some(&Err(why.clone()))))
            }
            _ => None,
        }
    }

    /// The line beside the Effects tab's picture: what it shows, and why
    /// it shows the console without the effect, where it does. The line
    /// speaks of the picture only while one is on the screen or on its
    /// way, and gives the outcome of the effect only for the preview that
    /// outcome answers. In a vtium console that draws a vtlook of its own,
    /// the full text adds that the console draws the picture through that
    /// vtlook too.
    fn effect_line(&self, effect: Applied<'_>, pictures: &Pictures) -> Option<Message> {
        let plain = |text: &str| Message {
            line: text.to_owned(),
            more: None,
        };
        if self.too_small() {
            return None;
        }
        if !self.shared.console.graphics {
            return Some(plain(words::EFFECT_NO_PICTURES));
        }
        let Some(wanted) = self.wanted() else {
            return Some(plain(words::EFFECT_NO_FONT));
        };
        if pictures.asked.as_ref().is_some_and(|a| a.wanted == wanted) {
            match pictures.unpictured {
                Some(Unpictured::NoRoom) => return Some(plain(words::EFFECT_NO_ROOM)),
                Some(Unpictured::Failed) => return Some(plain(words::EFFECT_NOT_DRAWN)),
                None => {}
            }
        }
        let outcome = pictures
            .caption
            .as_ref()
            .and_then(|c| c.outcome.as_ref())
            .filter(|(answers, _)| *answers == wanted)
            .map(|(_, outcome)| outcome);
        let mut said = match effect.filter(self.shared) {
            Err(why) => why,
            Ok(None) => plain(words::EFFECT_PLAIN),
            Ok(Some(_)) => {
                let (name, what) = match effect {
                    Applied::Vtlook(v) => (v.name.clone(), "vtlook"),
                    Applied::Map(r) => (r.name(), crate::found::Kind::ColorMap.words()),
                    Applied::Nothing | Applied::Shader(_) => (String::new(), "effect"),
                };
                let shown = match effect {
                    Applied::Vtlook(_) => words::effect_vtlook(&name),
                    Applied::Map(_) => words::effect_map(&name),
                    Applied::Nothing | Applied::Shader(_) => words::EFFECT_PLAIN.to_owned(),
                };
                match outcome {
                    Some(Outcome::Failed(why)) => words::effect_failed(what, why),
                    Some(Outcome::LeftOut { left_out, no_gpu }) => {
                        words::effect_left_out(&name, left_out, *no_gpu)
                    }
                    Some(Outcome::Applied) | None => plain(&shown),
                }
            }
        };
        if let Some(own) = console_vtlook(self.shared, self.facts) {
            let base = said.more.take().unwrap_or_else(|| said.line.clone());
            said.more = Some(format!("{base} {}", words::effect_console_vtlook(&own)));
        }
        Some(said)
    }
}
