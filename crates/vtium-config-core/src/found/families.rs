//! Where a font file sits in the Fonts tab's tree: whether it is drawn
//! with bitmaps or outlines, its class, its family and its style.
//!
//! Everything here is read from what the font helper said of the file:
//! its first face's family, style, outlines, spacing, scripts and groups,
//! and the file's format. The font helper reads no serif or sans serif
//! mark from a font, so the class of a proportional outline font comes
//! from its family's name, as fontconfig's own aliases do: a family that
//! names itself Serif, or a well-known serif family, is serif, and every
//! other proportional outline font is sans serif, the generic family
//! fontconfig falls back to. Bitmap fonts are nearly all monospaced, so
//! their class is the kind of file they come in, such as a console font.
//! A font with color glyphs, or one that covers no script in full, or
//! whose family names it a symbol font, is symbols and glyphs.
//!
//! Until the font helper answers, a file is placed by its name alone: its
//! extension says bitmap or outline, and its name before a style word,
//! such as `-Bold`, is its family. Such a file waits in the class Not
//! described yet, and moves to its own class once the answer comes.
//!
//! Each call reads only the file's marks, never the file itself, so the
//! tree is built from the fonts found without reading a folder.
//!
//! References:
//! - ADR-1205 D2: a family or a single style is activated, never a whole
//!   class, and how the Fonts tab shows it.
//! - ADR-1205 D3: the font helper is the one reader of a font's family,
//!   coverage and sizes.

use std::path::Path;

use crate::describe::{Format, Group};
use crate::discover::Described;

use super::fonts::FontFile;
use super::words;

/// How a font draws: from bitmaps at fixed sizes, or from outlines at any
/// size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Bitmap,
    Outline,
}

impl Kind {
    /// The kind's name, as the tree's first level shows it.
    pub const fn name(self) -> &'static str {
        match self {
            Kind::Bitmap => "Bitmap",
            Kind::Outline => "Outline",
        }
    }
}

/// The class of a font within its kind, in the order the tree lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Class {
    /// An outline font whose characters all advance by the same width.
    Monospace,
    /// A proportional outline font without serifs.
    SansSerif,
    /// A proportional outline font with serifs.
    Serif,
    /// A console font in kbd's PSF format.
    Console,
    /// An OpenType file that holds bitmap strikes only.
    OpenTypeBitmap,
    /// A BDF or PCF bitmap font.
    BdfPcf,
    /// A font in the `.hex` format of GNU Unifont's tools.
    Hex,
    /// A bitmap font whose characters advance by their own widths.
    Proportional,
    /// Emoji, icons and other symbols, rather than the letters of a
    /// script.
    Symbols,
    /// A font built into vtium, which has no file.
    BuiltIn,
    /// A file the font helper has not described yet.
    Waiting,
    /// A file the font helper cannot read as a font.
    Unreadable,
}

impl Class {
    /// The class's name, as the tree's second level shows it.
    pub const fn name(self) -> &'static str {
        match self {
            Class::Monospace => words::MONOSPACE,
            Class::SansSerif => words::SANS_SERIF,
            Class::Serif => words::SERIF,
            Class::Console => words::CONSOLE,
            Class::OpenTypeBitmap => words::OPENTYPE_BITMAP,
            Class::BdfPcf => words::BDF_PCF,
            Class::Hex => words::HEX,
            Class::Proportional => words::PROPORTIONAL,
            Class::Symbols => words::SYMBOLS,
            Class::BuiltIn => words::BUILT_IN,
            Class::Waiting => words::WAITING,
            Class::Unreadable => words::UNREADABLE,
        }
    }
}

/// Where one font file sits in the tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub kind: Kind,
    pub class: Class,
    /// Its family, such as `Noto Sans Mono`.
    pub family: String,
    /// Its style, such as `Bold Italic`; empty where neither the font nor
    /// its file's name states one.
    pub style: String,
}

/// Where `font` sits in the tree.
pub fn place(font: &FontFile) -> Placed {
    let name = font
        .path()
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let Some(Described::Font(d)) = &font.described else {
        let (family, style) = from_name(&name);
        let class = match font.described {
            None => Class::Waiting,
            Some(_) => Class::Unreadable,
        };
        return Placed {
            kind: kind_of_name(font.path()),
            class,
            family,
            style,
        };
    };
    let Some(face) = d.faces.first() else {
        let (family, style) = from_name(&name);
        return Placed {
            kind: kind_of_name(font.path()),
            class: Class::Unreadable,
            family,
            style,
        };
    };
    let family = if face.family.trim().is_empty() {
        from_name(&name).0
    } else {
        face.family.trim().to_owned()
    };
    let symbols = face.groups.contains(&Group::ColorEmoji)
        || face.scripts.is_empty()
        || words_of(&family).any(|w| SYMBOL_WORDS.contains(&w.as_str()));
    let (kind, class) = if face.outline {
        let class = if symbols {
            Class::Symbols
        } else if face.monospaced {
            Class::Monospace
        } else if serif(&family) {
            Class::Serif
        } else {
            Class::SansSerif
        };
        (Kind::Outline, class)
    } else {
        let class = if symbols {
            Class::Symbols
        } else if !face.monospaced {
            Class::Proportional
        } else {
            match d.format {
                Format::Psf => Class::Console,
                Format::Bdf => Class::BdfPcf,
                Format::Hex => Class::Hex,
                Format::OpenType => Class::OpenTypeBitmap,
            }
        };
        (Kind::Bitmap, class)
    };
    Placed {
        kind,
        class,
        family,
        style: face.style.trim().to_owned(),
    }
}

/// The words of a family's name that make it a symbol font.
const SYMBOL_WORDS: [&str; 9] = [
    "symbol", "symbols", "emoji", "icons", "icon", "dingbats", "math", "awesome", "glyphs",
];

/// The families known to be serif although their names do not say so.
const SERIF_FAMILIES: [&str; 14] = [
    "times",
    "georgia",
    "garamond",
    "baskerville",
    "bodoni",
    "caslon",
    "palatino",
    "cambria",
    "charter",
    "libertine",
    "libertinus",
    "gelasio",
    "merriweather",
    "roman",
];

/// The words of `name` in lower case, split at blanks, dashes and
/// underscores.
fn words_of(name: &str) -> impl Iterator<Item = String> + '_ {
    name.split([' ', '-', '_'])
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
}

/// Whether the proportional family `family` is a serif family: it names
/// itself Serif and not Sans, or it is a well-known serif family.
fn serif(family: &str) -> bool {
    let words: Vec<String> = words_of(family).collect();
    let says = |w: &str| words.iter().any(|x| x == w);
    if says("sans") {
        return false;
    }
    says("serif") || words.iter().any(|w| SERIF_FAMILIES.contains(&w.as_str()))
}

/// Bitmap or outline, by the file's extension alone: a PSF, BDF, PCF,
/// `.hex` or `.otb` file holds bitmaps, and any other font file outlines.
fn kind_of_name(path: &Path) -> Kind {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let name = name.strip_suffix(".gz").unwrap_or(&name);
    let bitmap = [".psf", ".psfu", ".bdf", ".pcf", ".hex", ".otb"]
        .iter()
        .any(|e| name.ends_with(e));
    if bitmap { Kind::Bitmap } else { Kind::Outline }
}

/// The style words a file's name may end in, after a dash, as
/// `DejaVuSansMono-Bold.ttf`.
const STYLE_WORDS: [&str; 18] = [
    "regular",
    "bold",
    "italic",
    "oblique",
    "bolditalic",
    "boldoblique",
    "light",
    "lightitalic",
    "medium",
    "mediumitalic",
    "semibold",
    "semibolditalic",
    "thin",
    "thinitalic",
    "black",
    "blackitalic",
    "extrabold",
    "extralight",
];

/// The family and style a file's name gives, before the font helper has
/// described it: the name without its extensions, cut before a last part
/// after a dash that is a style word.
fn from_name(name: &str) -> (String, String) {
    let stem = name.split('.').next().unwrap_or(name);
    if let Some((family, style)) = stem.rsplit_once('-')
        && !family.is_empty()
        && STYLE_WORDS.contains(&style.to_lowercase().as_str())
    {
        return (family.to_owned(), style.to_owned());
    }
    (stem.to_owned(), String::new())
}

/// Where a style sorts among its family's styles: upright before italic,
/// then from the lightest weight to the heaviest, so a family reads
/// `Regular Bold Italic Bold Italic`.
pub fn style_order(style: &str) -> (bool, u8) {
    let s = style.to_lowercase().replace([' ', '-', '_'], "");
    let italic = s.contains("italic") || s.contains("oblique");
    let weight = [
        ("thin", 1),
        ("hairline", 1),
        ("extralight", 2),
        ("ultralight", 2),
        ("semilight", 3),
        ("demilight", 3),
        ("light", 3),
        ("medium", 5),
        ("semibold", 6),
        ("demibold", 6),
        ("extrabold", 8),
        ("ultrabold", 8),
        ("bold", 7),
        ("black", 9),
        ("heavy", 9),
    ]
    .iter()
    .find(|(w, _)| s.contains(w))
    .map_or(4, |(_, n)| *n);
    (italic, weight)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::describe::{Description, Face};
    use crate::discover::Place;
    use crate::found::{Kind as ResourceKind, Origin, Resource};

    /// A font file at `path`, described as `faces` in `format`, or not
    /// described where `faces` is `None`.
    fn font(path: &str, format: Format, faces: Option<Vec<Face>>) -> FontFile {
        FontFile {
            resource: Resource {
                path: PathBuf::from(path),
                kind: ResourceKind::Font,
                trust: Ok(()),
                own: false,
                hidden: false,
                origin: Origin::Nothing,
            },
            place: Place::System,
            duplicate: None,
            described: faces.map(|faces| Described::Font(Description { format, faces })),
            asked: true,
        }
    }

    /// A face of `family` in `style`.
    fn face(family: &str, style: &str, outline: bool, monospaced: bool) -> Face {
        Face {
            family: family.to_owned(),
            style: style.to_owned(),
            version: None,
            outline,
            monospaced,
            scripts: vec!["Latin"],
            groups: Vec::new(),
            strikes: Vec::new(),
            codepoints: 200,
            coverage: vec![(0x20, 0x7e)],
            coverage_cut: false,
        }
    }

    #[test]
    fn a_font_is_placed_by_what_the_font_helper_said_of_it() {
        let placed = |f: &FontFile| {
            let p = place(f);
            (p.kind, p.class, p.family, p.style)
        };
        let mono = font(
            "/f/NotoSansMono-Bold.ttf",
            Format::OpenType,
            Some(vec![face("Noto Sans Mono", "Bold", true, true)]),
        );
        assert_eq!(
            placed(&mono),
            (
                Kind::Outline,
                Class::Monospace,
                "Noto Sans Mono".to_owned(),
                "Bold".to_owned()
            )
        );
        let serif = font(
            "/f/NotoSerif-Italic.ttf",
            Format::OpenType,
            Some(vec![face("Noto Serif", "Italic", true, false)]),
        );
        assert_eq!(placed(&serif).1, Class::Serif);
        let sans = font(
            "/f/Cantarell.otf",
            Format::OpenType,
            Some(vec![face("Cantarell", "Regular", true, false)]),
        );
        assert_eq!(placed(&sans).1, Class::SansSerif);
        // color glyphs, no script in full, or a symbol font's name each
        // make a font symbols and glyphs
        let mut color = face("Twemoji Mozilla", "Regular", true, false);
        color.groups = vec![Group::ColorEmoji];
        let color = font("/f/Twemoji.ttf", Format::OpenType, Some(vec![color]));
        assert_eq!(placed(&color).1, Class::Symbols);
        let mut no_script = face("Unicode Arrows", "Regular", true, true);
        no_script.scripts = Vec::new();
        let no_script = font("/f/Arrows.ttf", Format::OpenType, Some(vec![no_script]));
        assert_eq!(placed(&no_script).1, Class::Symbols);
        let named = font(
            "/f/SymbolsNerdFontMono-Regular.ttf",
            Format::OpenType,
            Some(vec![face("Symbols Nerd Font Mono", "Regular", true, true)]),
        );
        assert_eq!(placed(&named).1, Class::Symbols);
        let console = font(
            "/f/ter-v16n.psf.gz",
            Format::Psf,
            Some(vec![face("ter-v16n", "", false, true)]),
        );
        assert_eq!(
            placed(&console),
            (
                Kind::Bitmap,
                Class::Console,
                "ter-v16n".to_owned(),
                String::new()
            )
        );
        let otb = font(
            "/f/ter-u16b.otb",
            Format::OpenType,
            Some(vec![face("Terminus", "Bold", false, true)]),
        );
        assert_eq!(placed(&otb).1, Class::OpenTypeBitmap);
        // until the font helper answers, the file's name places it
        let waiting = font("/f/DejaVuSans-Bold.ttf", Format::OpenType, None);
        assert_eq!(
            placed(&waiting),
            (
                Kind::Outline,
                Class::Waiting,
                "DejaVuSans".to_owned(),
                "Bold".to_owned()
            )
        );
        let mut unreadable = font("/f/broken.bdf", Format::Bdf, None);
        unreadable.described = Some(Described::NotAFont("not a font".to_owned()));
        assert_eq!(
            (place(&unreadable).kind, place(&unreadable).class),
            (Kind::Bitmap, Class::Unreadable)
        );
    }

    #[test]
    fn a_style_s_order_puts_upright_first_then_lightest_first() {
        let mut styles = vec!["Bold Italic", "Italic", "Bold", "Regular", "Light", "Black"];
        styles.sort_by_key(|s| style_order(s));
        assert_eq!(
            styles,
            ["Light", "Regular", "Bold", "Black", "Italic", "Bold Italic"]
        );
        assert!(style_order("ExtraBold") > style_order("SemiBold"));
        assert!(style_order("SemiBold") > style_order("Medium"));
    }

    #[test]
    fn a_name_gives_its_family_and_a_style_word_after_a_dash() {
        assert_eq!(
            from_name("DejaVuSansMono-Bold.ttf"),
            ("DejaVuSansMono".to_owned(), "Bold".to_owned())
        );
        assert_eq!(
            from_name("ter-u16n.psf.gz"),
            ("ter-u16n".to_owned(), String::new())
        );
        assert_eq!(kind_of_name(Path::new("/f/ter-u16n.psf.gz")), Kind::Bitmap);
        assert_eq!(kind_of_name(Path::new("/f/ter-u16n.otb")), Kind::Bitmap);
        assert_eq!(kind_of_name(Path::new("/f/Mine.ttf")), Kind::Outline);
    }

    #[test]
    fn a_proportional_family_is_serif_only_where_its_name_says_so() {
        assert!(serif("Noto Serif"));
        assert!(serif("DejaVu Serif Condensed"));
        assert!(serif("Liberation Serif"));
        assert!(serif("Times New Roman"));
        assert!(!serif("Noto Sans"));
        assert!(!serif("PT Sans Serif"));
        assert!(!serif("Cantarell"));
    }
}
