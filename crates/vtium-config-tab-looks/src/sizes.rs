//! The sizes a look's fonts supply, which its card's Size line offers.
//!
//! A look's size is its text font's size in points. An outline font draws
//! at any size, so it offers vtium-config's usual sizes. A bitmap font
//! draws only at its strikes, the heights its file holds, so it offers the
//! point sizes that draw each strike at the displays' density, and no
//! other. The text font is the font set's first source of its own, found
//! among the font files that the font helper described when vtium-config
//! started, so working the sizes out reads no folder. A source that names
//! a family draws from one file of it, the one the font helper finds, so
//! only that file's strikes count.
//!
//! References:
//! - ADR-1205 D7: a look offers the sizes its fonts supply.
//! - ADR-1200 D17: a size in points is points × DPI ÷ 72 pixels, rounded to the nearest pixel.
//! - ADR-1204 D2: each cell draws the tallest strike that fits it.
//! - ADR-1200 D1: a `font:` source is a console font of that name, else an installed outline font of that family.

use std::path::Path;

use vtium_config_core::discover::Place;
use vtium_config_core::found::fonts::FontFile;
use vtium_config_core::ui::Shared;
use vtium_font_helper::describe::Face;
use vtium_font_helper::frit::{Frit, Origin};

/// vtium-config's usual sizes, in points, which a font that draws at any
/// size offers.
pub const USUAL: [u32; 15] = [6, 7, 8, 9, 10, 11, 12, 13, 14, 16, 18, 20, 24, 28, 32];

/// The density sizes are worked out at where vtium.conf sets none: the
/// console's own default.
pub const DPI: u32 = 96;

/// The sizes a text font supplies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Supplied {
    /// The font draws at any size, or vtium-config cannot tell which
    /// sizes it draws, so the usual sizes stand.
    Any,
    /// A bitmap font: the point size that draws each of its strikes,
    /// smallest first.
    Strikes(Vec<Strike>),
}

/// A point size that draws one of a bitmap font's strikes, and the
/// character cell that strike draws in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Strike {
    pub points: u32,
    /// The character cell in pixels, width by height.
    pub cell: (u32, u32),
}

impl Supplied {
    /// The point sizes offered, smallest first.
    pub fn points(&self) -> Vec<u32> {
        match self {
            Supplied::Any => USUAL.to_vec(),
            Supplied::Strikes(s) => s.iter().map(|s| s.points).collect(),
        }
    }

    /// The character cell that `points` draws in, where the font's file
    /// gives it: a strike of a bitmap font. An outline font's cell at a
    /// size is known only once the font helper measures it, so it has
    /// none here.
    pub fn cell(&self, points: u32) -> Option<(u32, u32)> {
        match self {
            Supplied::Any => None,
            Supplied::Strikes(s) => s.iter().find(|s| s.points == points).map(|s| s.cell),
        }
    }
}

/// The density the document gives sizes at: its `display-dpi`, else
/// [`DPI`].
pub fn dpi(shared: &Shared) -> u32 {
    vtium_settings::setting(shared.document().text(), "display-dpi")
        .and_then(|v| v.parse::<u32>().ok())
        .filter(|d| *d > 0)
        .unwrap_or(DPI)
}

/// The font set `name`'s text, as the document holds it: the document's
/// own where it adds or changes the set, else the installed set unless
/// the document removes it.
pub fn font_set_text<'a>(shared: &'a Shared, name: &str) -> Option<&'a [u8]> {
    vtium_config_core::fontset::change::Sets::of(shared).text(name)
}

/// The font set `name` read as the console reads it, without its layers;
/// `None` where it does not read or the document has none of that name.
pub fn font_set(shared: &Shared, name: &str) -> Option<Result<Frit, String>> {
    let text = font_set_text(shared, name)?;
    let file = Path::new(name).with_extension("vtfrit");
    Some(Frit::parse(text, &file, name).map_err(|e| e.to_string()))
}

/// The Regular face of the set's text font. A file source can name
/// the destination of a home font still waiting for Save.
fn text_file<'a>(shared: &'a Shared, name: &str) -> Option<(&'a FontFile, &'a [Face])> {
    let frit = font_set(shared, name)?.ok()?;
    let text = frit
        .sources
        .iter()
        .find(|s| s.layer.is_none() && !s.style.bold && !s.style.italic)?;
    let path = match &text.origin {
        Origin::Font(family) => {
            let (file, face) = family_face(shared, family)?;
            return Some((file, std::slice::from_ref(face)));
        }
        Origin::File(p) | Origin::Bdf(p) | Origin::Hex(p) | Origin::Outline(p) => shared
            .document()
            .content()
            .active
            .installs()
            .find_map(|(from, to)| (to == p).then_some(from))
            .unwrap_or(p),
        Origin::Kbd(_) => shared
            .fonts
            .used()
            .fonts
            .iter()
            .find(|f| f.named == text.spelling)?
            .path
            .as_deref()?,
        _ => return None,
    };
    let file = shared.found.fonts.file(path)?;
    Some((file, file.faces()))
}

/// The helper reads a draft's text file before it can read the set by name.
pub(crate) fn draft_file(shared: &Shared, name: &str) -> Option<String> {
    let (file, _) = text_file(shared, name)?;
    Some(file.path().to_string_lossy().into_owned())
}

/// The sizes the text font of the font set `name` supplies at `dpi`.
pub fn supplied(shared: &Shared, name: Option<&str>, dpi: u32) -> Supplied {
    let Some((_, faces)) = name.and_then(|n| text_file(shared, n)) else {
        return Supplied::Any;
    };
    if faces.is_empty() || faces.iter().any(|f| f.outline) {
        return Supplied::Any;
    }
    // each height once, with the width of the first face that draws it
    let mut cells: Vec<(u32, u32)> = Vec::new();
    for s in faces.iter().flat_map(|f| f.strikes.iter()) {
        if !cells.iter().any(|(_, h)| *h == s.height) {
            cells.push((s.width, s.height));
        }
    }
    cells.sort_unstable_by_key(|(_, h)| *h);
    if cells.is_empty() {
        return Supplied::Any;
    }
    Supplied::Strikes(strike_points(&cells, dpi))
}

/// The face a `font:` source of `family` draws from, among the font files
/// the scan found. The font helper draws a family from one file: a
/// console font named for it, else a file named for the family, or for
/// the family and `Regular`, else the first file that holds a Regular
/// face of the family, else the first that holds any face of it. In that
/// file it draws the Regular face of the family, else its first face of
/// it. The strikes of every other file of the family never draw, so a
/// height two files share takes the width of this face's strike. The
/// order is the font helper's `sources::find_outline_family` and
/// `names::choose`, over every file the scan described; the font helper
/// itself searches only `.ttf`, `.otf`, `.ttc` and `.otc` files.
///
/// References:
/// - ADR-1200 D1: a `font:` source is a console font of that name, else an installed outline font of that family.
fn family_face<'a>(shared: &'a Shared, family: &str) -> Option<(&'a FontFile, &'a Face)> {
    let key = squashed(family);
    let of_family = |face: &&Face| squashed(&face.family) == key;
    let regular = |face: &&Face| face.style.trim().eq_ignore_ascii_case("regular");
    let files: Vec<&FontFile> = shared
        .found
        .fonts
        .files()
        .iter()
        .filter(|f| f.faces().iter().any(|face| of_family(&face)))
        .collect();
    let stem = |f: &FontFile| {
        let name = f.path().file_name()?.to_str()?;
        Some(squashed(name.split('.').next().unwrap_or(name)))
    };
    let named = |rank: &str| {
        files
            .iter()
            .find(|f| stem(f).as_deref() == Some(rank))
            .copied()
    };
    let file = files
        .iter()
        .find(|f| f.place == Place::Console)
        .copied()
        .or_else(|| named(&key))
        .or_else(|| named(&format!("{key}regular")))
        .or_else(|| {
            files
                .iter()
                .find(|f| {
                    f.faces()
                        .iter()
                        .any(|face| of_family(&face) && regular(&face))
                })
                .copied()
        })
        .or_else(|| files.first().copied())?;
    let faces = file.faces();
    faces
        .iter()
        .find(|face| of_family(face) && regular(face))
        .or_else(|| faces.iter().find(of_family))
        .map(|face| (file, face))
}

/// A family with case, blanks, `-` and `_` ignored, as the font helper
/// compares one.
fn squashed(family: &str) -> String {
    family
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '_')
        .flat_map(char::to_lowercase)
        .collect()
}

/// The point size that draws each strike of `cells`, each a cell's width
/// and height in pixels, shortest first, at `dpi`: the smallest whole size
/// whose height in pixels reaches the strike's and stays below the next
/// strike's. A strike that no whole size reaches before the next one is
/// left out.
pub fn strike_points(cells: &[(u32, u32)], dpi: u32) -> Vec<Strike> {
    let dpi = u64::from(dpi.max(1));
    let pixels = |points: u32| (u64::from(points) * dpi * 2 + 72) / 144;
    let most = USUAL.iter().copied().max().unwrap_or(32).saturating_mul(4);
    let mut out: Vec<Strike> = Vec::new();
    for (i, &(width, height)) in cells.iter().enumerate() {
        let next = cells
            .get(i.saturating_add(1))
            .map_or(u64::MAX, |(_, h)| u64::from(*h));
        let points = (1..=most).find(|p| pixels(*p) >= u64::from(height));
        if let Some(points) = points
            && pixels(points) < next
            && !out.iter().any(|s| s.points == points)
        {
            out.push(Strike {
                points,
                cell: (width, height),
            });
        }
    }
    out
}
