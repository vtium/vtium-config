//! A font by the name a person types: the installed families, each with
//! every name its files carry, a Nerd Fonts family once with its variants
//! under it, and the family a typed name matches, or the families whose
//! names are closest to it.
//!
//! A name matches a family as the font helper's `names::matches` matches
//! one, with case, blanks, `-` and `_` ignored, over every family name a
//! file carries: the family the font helper described, and each family
//! its name table holds, typographic and legacy. So whatever vtium-config
//! resolves a name to, vtium draws.
//!
//! References:
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "Font names": every name a file carries, a console font by its kbd name, a Nerd Fonts family and its variants, two families of a similar name, a name that matches no family, and what the font set records.
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, decision 6: a Nerd Fonts family shows once, and a pick takes its Mono variant where it is installed.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::describe::Face;
use crate::discover::{Described, Place};
use crate::found::Fonts;
use crate::found::fonts::{FontFile, holds_text};
use crate::outline::family_key;
use crate::ui::Shared;

use super::{FontState, state_of};

/// One installed font file, with every family name it carries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NamedFile {
    pub path: PathBuf,
    /// Every family the file names, once each: the family the font helper
    /// described first, then each family its name table holds. Before the
    /// font helper describes a file, its file's name less its extension
    /// and a `-Regular` stands for its family.
    pub families: Vec<String>,
    /// Its style, such as `Bold Italic`, empty where the font states none
    /// or the font helper has not described it.
    pub style: String,
    /// Whether the font helper found Nerd Fonts' icons in it.
    pub nerd: bool,
}

/// An installed family as a person picks it: one line of the font
/// picker.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Family {
    /// The family's name as the picker shows it. A Nerd Fonts family shows
    /// once, by the name of its plain variant.
    pub name: String,
    /// The family's full name, as the font gives it, of the variant a pick
    /// takes. A new font set records this exact name.
    pub font: String,
    /// The files of that variant.
    pub files: Vec<PathBuf>,
    /// Every name of the family and of its variants, as names are
    /// compared, so a typed name finds the family by any of them.
    pub keys: Vec<String>,
    /// Whether the family is a Nerd Fonts build, which holds the icons
    /// itself.
    pub nerd: bool,
    /// Whether the family is a kbd console font, found by its name.
    pub kbd: bool,
    /// The family's other variants, each as a pick of it takes it: a Nerd
    /// Fonts family's plain and Propo variants where a pick takes Mono,
    /// which the picker keeps behind More. A variant's keys hold only the
    /// names its own files carry and the variants do not share, so a typed
    /// name picks a variant only when it is that variant's own.
    pub variants: Vec<Family>,
}

/// What a typed name resolves to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolved {
    /// The one family the name matches.
    One(Family),
    /// The families the name matches, more than one, so the person picks.
    Several(Vec<Family>),
    /// No family matches the name: the families whose names are closest,
    /// closest first, none where no name comes close.
    Closest(Vec<Family>),
}

/// The words that end a Nerd Fonts build's family name before its variant,
/// as in `CaskaydiaCove Nerd Font Mono`.
const NERD_FONT: &str = "Nerd Font"; // not on screen: Nerd Fonts' spelling of a family's name

/// The most families [`Resolved::Closest`] lists.
pub const CLOSEST_MAX: usize = 5;

/// The longest name, in characters, that the closeness of two names is
/// worked out over; a longer name is compared by its start.
const COMPARED_MAX: usize = 64;

/// The files among `fonts`, each with every family name it carries: the
/// family the font helper described, then each that `more` reads from the
/// file's name table. `more` gives nothing for a file it does not read.
pub fn named_files(fonts: &Fonts, more: &dyn Fn(&Path) -> Vec<String>) -> Vec<NamedFile> {
    fonts
        .files()
        .iter()
        .filter(|f| !matches!(f.described, Some(Described::Unknown(_))))
        .map(|f| {
            let face = f.faces().first();
            let mut families: Vec<String> = Vec::new();
            match face {
                Some(face) => families.push(face.family.clone()),
                None => families.extend(stem_family(f.path())),
            }
            for name in more(f.path()) {
                if !families.iter().any(|n| family_key(n) == family_key(&name)) {
                    families.push(name);
                }
            }
            NamedFile {
                path: f.path().to_path_buf(),
                families,
                style: face.map(|f| f.style.clone()).unwrap_or_default(),
                nerd: nerd_faces(f.faces()),
            }
        })
        .collect()
}

/// The family a file's name stands for before the font helper describes
/// it: its name less its extensions and a `-Regular`.
fn stem_family(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    let stem = name.split('.').next().unwrap_or(name);
    let stem = stem.strip_suffix("-Regular").unwrap_or(stem);
    (!stem.is_empty()).then(|| stem.to_owned())
}

/// Every family name a TrueType or OpenType file at `path` carries in its
/// name table, typographic and legacy, through the font helper's reader
/// of that table. Only the table directory and the `name` table are read,
/// each with a bound. A file of another kind, or one that does not read,
/// gives none.
pub fn name_table_families(path: &Path) -> Vec<String> {
    table_families(path, false)
}

fn table_families(path: &Path, require_single: bool) -> Vec<String> {
    let outline = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| ["ttf", "otf", "ttc", "otc"].contains(&e.to_ascii_lowercase().as_str()));
    if !outline {
        return Vec::new();
    }
    let Ok(file) = std::fs::File::open(path) else {
        return Vec::new();
    };
    if require_single {
        // The reader can skip a face of a collection. Its other names
        // cannot rule the whole file out of a choice.
        use std::os::unix::fs::FileExt;
        let mut tag = [0; 4];
        if file.read_exact_at(&mut tag, 0).is_err() || &tag == b"ttcf" {
            return Vec::new();
        }
    }
    vtium_font_helper::names::faces(&file)
        .unwrap_or_default()
        .into_iter()
        .flat_map(|f| f.families)
        .collect()
}

/// Files a live helper failed to describe. A name table can rule out
/// a competing face. It cannot supply a face or justify a pick.
pub(crate) struct Unanswered<'a> {
    files: Vec<(&'a Path, Vec<String>)>,
}

impl<'a> Unanswered<'a> {
    pub(crate) fn of(fonts: &'a Fonts) -> Self {
        let files = fonts
            .files()
            .iter()
            .filter(|f| matches!(f.described, Some(Described::Unknown(_))))
            .map(|f| (f.path(), table_families(f.path(), true)))
            .collect();
        Self { files }
    }

    fn reason(&self, wanted: &str) -> String {
        let paths = self
            .files
            .iter()
            .take(3)
            .map(|(path, _)| crate::onscreen::text(&path.to_string_lossy()))
            .collect::<Vec<_>>()
            .join(", ");
        crate::words::unanswered_fonts(&crate::onscreen::text(wanted), self.files.len(), &paths)
    }

    pub(crate) fn file(&self, path: &Path) -> Result<(), String> {
        if self.files.iter().any(|(file, _)| *file == path) {
            return Err(self.reason(&path.to_string_lossy()));
        }
        Ok(())
    }

    /// Require a described match and rule out every unanswered file,
    /// including aliases and variants the picker groups together.
    pub(crate) fn family(
        &self,
        wanted: &str,
        found: bool,
        aliases: &[String],
    ) -> Result<(), String> {
        if self.files.is_empty() {
            return Ok(());
        }
        let key = family_key(wanted);
        let overlaps = |name: &str| {
            let other = family_key(name);
            other == key
                || aliases.contains(&other)
                || crate::fontset::squashed(name) == crate::fontset::squashed(wanted)
        };
        if !found
            || self.files.iter().any(|(_, names)| {
                names.is_empty()
                    || names.iter().any(|name| {
                        overlaps(name) || nerd_base(name).is_some_and(|base| overlaps(&base))
                    })
            })
        {
            return Err(self.reason(wanted));
        }
        Ok(())
    }
}

/// The name a Nerd Fonts variant's family belongs under: the family less
/// ` Mono` or ` Propo` after `Nerd Font`, and a short name's `NFM` or
/// `NFP` as `NF`. `None` for a family that is no Nerd Fonts variant.
fn nerd_base(family: &str) -> Option<String> {
    for suffix in [" Mono", " Propo"] {
        if let Some(base) = family.strip_suffix(suffix)
            && base.ends_with(NERD_FONT)
        {
            return Some(base.to_owned());
        }
    }
    for suffix in [" NFM", " NFP"] {
        if let Some(base) = family.strip_suffix(suffix) {
            return Some(format!("{base} NF")); // not on screen: Nerd Fonts' short name of a family
        }
    }
    (family.ends_with(NERD_FONT) || family.ends_with(" NF")).then(|| family.to_owned())
}

/// Which variant of a Nerd Fonts family `family` is: 0 for Mono, which a
/// pick takes first, 1 for the plain variant, 2 for Propo.
fn variant_rank(family: &str) -> u8 {
    if family.ends_with(" Mono") || family.ends_with(" NFM") {
        0
    } else if family.ends_with(" Propo") || family.ends_with(" NFP") {
        2
    } else {
        1
    }
}

fn nerd_faces(faces: &[Face]) -> bool {
    faces
        .iter()
        .any(|face| face.groups.contains(&crate::describe::Group::NerdFonts))
}

/// The family under which Fonts lists the file, including its Nerd Font variants.
pub fn listed_family(faces: &[Face]) -> Option<String> {
    Some(group_name(&faces.first()?.family, nerd_faces(faces)))
}

fn group_name(first: &str, nerd: bool) -> String {
    match nerd_base(first) {
        Some(base) if nerd || first.contains(NERD_FONT) => base,
        _ => first.to_owned(),
    }
}

/// The installed families of `files`, by name: each family once, a Nerd
/// Fonts family once with the files of the variant a pick takes, and its
/// other variants under it. A file's first family places it.
pub fn families(files: &[NamedFile]) -> Vec<Family> {
    // each file under its group, the name a Nerd Fonts variant belongs
    // under or else its own first family
    let mut groups = BTreeMap::new();
    for file in files {
        let Some(first) = file.families.first() else {
            continue;
        };
        let group = group_name(first, file.nerd);
        let (_, members) = groups
            .entry(family_key(&group))
            .or_insert_with(|| (group, Vec::new()));
        members.push(file);
    }
    let mut out: Vec<Family> = groups
        .into_values()
        .map(|(name, members)| group_family(name, &members))
        .collect();
    out.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then(a.name.cmp(&b.name))
    });
    out
}

/// The text families of this scan's [`named_files`], with the state of
/// the styles each pick takes. Both tabs prefer a ready variant, in Mono, plain, Propo
/// order. Fonts can still offer activation when no variant is ready.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "The screens": the picker offers active text fonts, and Fonts manages the rest.
pub fn text_families<'a>(
    shared: &'a Shared,
    files: &'a [NamedFile],
) -> impl Iterator<Item = (Family, FontState)> + 'a {
    catalog(shared, files).filter_map(|(family, state, regular)| regular.then_some((family, state)))
}

/// Each described family, its state, and whether the chosen variant can
/// serve as Regular. Prefer a variant that can, so Fonts and Looks agree
/// even when only a different variant is active.
pub fn catalog<'a>(
    shared: &'a Shared,
    files: &'a [NamedFile],
) -> impl Iterator<Item = (Family, FontState, bool)> + 'a {
    let fonts = &shared.found.fonts;
    families(files).into_iter().filter_map(move |mut family| {
        let name = std::mem::take(&mut family.name);
        let keys = std::mem::take(&mut family.keys);
        let variants = std::mem::take(&mut family.variants);
        let (mut chosen, state, regular) = std::iter::once(family)
            .chain(variants)
            .filter_map(|variant| {
                // named_files keeps scan order. Use the scan's index instead
                // of searching every file for each style of every family.
                let picked = pick_styles(variant.files.iter().filter_map(|path| {
                    let file = files.get(fonts.position(path)?)?;
                    Some((path.as_path(), file.style.as_str()))
                }));
                let regular = fonts.file(picked.first()?)?.faces().first()?;
                let states = picked
                    .iter()
                    .map(|p| shared.font_state(p).cloned())
                    .collect::<Option<Vec<_>>>()?;
                Some((variant, state_of(&states), holds_text(regular)))
            })
            .min_by_key(|(_, state, regular)| (!regular, *state != FontState::Ready))?;
        chosen.name = name;
        chosen.keys = keys;
        Some((chosen, state, regular))
    })
}

/// The family of the group `name`, whose files are `members`: the variant
/// a pick takes, Mono first, with every name of the group as its keys, and
/// each other variant under it with its own names.
fn group_family(name: String, members: &[&NamedFile]) -> Family {
    // each variant once, by its first file's spelling of its name
    let mut variants: Vec<&String> = Vec::new();
    for first in members.iter().filter_map(|f| f.families.first()) {
        if !variants.iter().any(|v| family_key(v) == family_key(first)) {
            variants.push(first);
        }
    }
    let of_variant = |f: &NamedFile, first: &String| {
        f.families
            .first()
            .is_some_and(|n| family_key(n) == family_key(first))
    };
    variants.sort_by_key(|f| (variant_rank(f), f.len()));
    // the names the variants share: the group's, and each variant's name
    // less its variant
    let mut shared: Vec<String> = vec![family_key(&name)];
    shared.extend(
        members
            .iter()
            .flat_map(|f| &f.families)
            .filter_map(|n| nerd_base(n))
            .map(|n| family_key(&n)),
    );
    let variant = |first: &String, keys: Vec<String>| {
        let of: Vec<&&NamedFile> = members.iter().filter(|f| of_variant(f, first)).collect();
        Family {
            name: first.clone(),
            font: first.clone(),
            files: of.iter().map(|f| f.path.clone()).collect(),
            keys,
            nerd: of.iter().any(|f| f.nerd),
            kbd: false,
            variants: Vec::new(),
        }
    };
    let own = |first: &String| {
        let mut keys: Vec<String> = members
            .iter()
            .filter(|f| of_variant(f, first))
            .flat_map(|f| &f.families)
            .map(|n| family_key(n))
            .filter(|k| !shared.contains(k))
            .collect();
        keys.sort();
        keys.dedup();
        keys
    };
    let mut keys: Vec<String> = std::iter::once(&name)
        .chain(members.iter().flat_map(|f| &f.families))
        .map(|n| family_key(n))
        .collect();
    keys.sort();
    keys.dedup();
    let picked = variants
        .first()
        .map_or_else(|| name.clone(), |f| (*f).clone());
    Family {
        nerd: members.iter().any(|f| f.nerd),
        variants: variants
            .iter()
            .skip(1)
            .map(|first| variant(first, own(first)))
            .collect(),
        name,
        keys,
        ..variant(&picked, Vec::new())
    }
}

/// The family the name `typed` names among `families`, as the font
/// picker and `look set --font` resolve it: a font file by its path, the
/// family or variant of that file; a kbd console font of that name, which
/// `kbd` finds, as a `font:` source finds one; else each family one of
/// whose names is `typed`, compared as the font helper compares them,
/// each as the variant whose own name it is, or as the variant a pick
/// takes for a name the variants share; else the families whose names
/// are closest to it.
pub fn resolve(
    typed: &str,
    families: &[Family],
    kbd: &dyn Fn(&str) -> Option<PathBuf>,
) -> Resolved {
    resolve_with(typed, families, kbd, closest)
}

/// A draft takes only exact matches. Only a person typing a name sees
/// suggestions, so the caller chooses what to list when the name is absent.
pub(super) fn resolve_with(
    typed: &str,
    families: &[Family],
    kbd: &dyn Fn(&str) -> Option<PathBuf>,
    suggestions: impl FnOnce(&str, &[Family]) -> Vec<Family>,
) -> Resolved {
    let path = Path::new(typed);
    for family in families {
        if family.files.iter().any(|p| p == path) {
            return Resolved::One(family.clone());
        }
        if let Some(v) = family
            .variants
            .iter()
            .find(|v| v.files.iter().any(|p| p == path))
        {
            return Resolved::One(v.clone());
        }
    }
    if let Some(path) = kbd(typed) {
        return Resolved::One(Family {
            name: typed.to_owned(),
            font: typed.to_owned(),
            files: vec![path],
            keys: vec![family_key(typed)],
            nerd: false,
            kbd: true,
            variants: Vec::new(),
        });
    }
    let key = family_key(typed);
    let mut exact: Vec<Family> = families
        .iter()
        .filter(|f| f.keys.contains(&key))
        .map(|f| {
            f.variants
                .iter()
                .find(|v| v.keys.contains(&key))
                .unwrap_or(f)
                .clone()
        })
        .collect();
    match exact.len() {
        1 => Resolved::One(exact.remove(0)),
        0 => Resolved::Closest(suggestions(&key, families)),
        _ => Resolved::Several(exact),
    }
}

/// The families among `families` whose names are closest to the compared
/// name `key`, closest first, at most [`CLOSEST_MAX`]: a family one of
/// whose names holds `key` comes first, then each by the fewest letters
/// that differ, up to a third of the name, between `key` and a name, or
/// the start of a name as long as `key`.
fn closest(key: &str, families: &[Family]) -> Vec<Family> {
    let most = key.chars().count().div_ceil(3).max(2);
    let mut scored: Vec<(usize, &Family)> = families
        .iter()
        .filter_map(|f| {
            let score = f
                .keys
                .iter()
                .map(|k| {
                    if !key.is_empty() && k.contains(key) {
                        0
                    } else {
                        let start: String = k.chars().take(key.chars().count()).collect();
                        distance(key, k)
                            .min(distance(key, &start))
                            .saturating_add(1)
                    }
                })
                .min()?;
            (score <= most.saturating_add(1)).then_some((score, f))
        })
        .collect();
    scored.sort_by(|(a, f), (b, g)| a.cmp(b).then(f.name.cmp(&g.name)));
    scored
        .into_iter()
        .take(CLOSEST_MAX)
        .map(|(_, f)| f.clone())
        .collect()
}

/// How many letters to add, take away or change to turn `a` into `b`,
/// over the first [`COMPARED_MAX`] characters of each.
fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().take(COMPARED_MAX).collect();
    let b: Vec<char> = b.chars().take(COMPARED_MAX).collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut diagonal = row.first().copied().unwrap_or_default();
        if let Some(first) = row.first_mut() {
            *first = i.saturating_add(1);
        }
        for (j, cb) in b.iter().enumerate() {
            let above = row.get(j.saturating_add(1)).copied().unwrap_or_default();
            let left = row.get(j).copied().unwrap_or_default();
            let changed = diagonal.saturating_add(usize::from(ca != cb));
            let next = changed
                .min(above.saturating_add(1))
                .min(left.saturating_add(1));
            diagonal = above;
            if let Some(cell) = row.get_mut(j.saturating_add(1)) {
                *cell = next;
            }
        }
    }
    row.last().copied().unwrap_or_default()
}

/// The slot of a face's style among the four a pick activates: 0 for
/// Regular, 1 Bold, 2 Italic and 3 Bold Italic; `None` for any other
/// style, such as Light or SemiBold.
pub(crate) fn slot(style: &str) -> Option<usize> {
    match style.to_ascii_lowercase().trim() {
        "" | "regular" | "normal" | "roman" => Some(0),
        "bold" => Some(1),
        "italic" | "oblique" => Some(2),
        "bold italic" | "bold oblique" => Some(3), // not on screen: the styles a font states
        _ => None,
    }
}

/// The files of the family `family` that a pick activates, among the
/// files `files` describes: its Regular, Bold, Italic and Bold Italic, as
/// the family has them, each once. Where the family has no Regular face
/// that the font helper has named, its first file stands for it, as the
/// font helper's search takes a family's first file.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, decision 4: a pick activates Regular, Bold, Italic and Bold Italic, as the family has them.
pub fn pick_files(family: &Family, files: &[NamedFile]) -> Vec<PathBuf> {
    pick_styles(family.files.iter().filter_map(|path| {
        let file = files.iter().find(|file| &file.path == path)?;
        Some((path.as_path(), file.style.as_str()))
    }))
}

/// The picker and the check of a look both take the first file for each
/// style, in scan order. Without Regular the first file stands for it.
pub(crate) fn pick_styles<'a>(files: impl Iterator<Item = (&'a Path, &'a str)>) -> Vec<PathBuf> {
    let mut first = None;
    let mut chosen = [None; 4];
    for (path, style) in files {
        first.get_or_insert(path);
        if let Some(place) = slot(style).and_then(|i| chosen.get_mut(i)) {
            place.get_or_insert(path);
        }
    }
    if let Some(first) = first
        && !chosen.contains(&Some(first))
    {
        chosen[0].get_or_insert(first);
    }
    chosen
        .into_iter()
        .flatten()
        .map(Path::to_path_buf)
        .collect()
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
pub fn family_face<'a>(fonts: &'a Fonts, family: &str) -> Option<(&'a FontFile, &'a Face)> {
    let key = family_key(family);
    let of_family = |face: &&Face| family_key(&face.family) == key;
    let regular = |face: &&Face| face.style.trim().eq_ignore_ascii_case("regular");
    let files: Vec<&FontFile> = fonts
        .files()
        .iter()
        .filter(|f| f.faces().iter().any(|face| of_family(&face)))
        .collect();
    let stem = |f: &FontFile| {
        let name = f.path().file_name()?.to_str()?;
        Some(family_key(name.split('.').next().unwrap_or(name)))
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

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::*;

    fn file(path: &str, families: &[&str], style: &str, nerd: bool) -> NamedFile {
        NamedFile {
            path: PathBuf::from(path),
            families: families.iter().map(|f| (*f).to_owned()).collect(),
            style: style.to_owned(),
            nerd,
        }
    }

    /// A machine with Microsoft's Cascadia Code NF, Nerd Fonts'
    /// CaskaydiaCove in its three variants, and a plain mono font.
    fn machine() -> Vec<NamedFile> {
        vec![
            file(
                "/f/CascadiaCodeNF.ttf",
                &["Cascadia Code NF"],
                "Regular",
                true,
            ),
            file(
                "/f/CascadiaCodeNF-Bold.ttf",
                &["Cascadia Code NF"],
                "Bold",
                true,
            ),
            file(
                "/f/CaskaydiaCoveNerdFont-Regular.ttf",
                &["CaskaydiaCove Nerd Font", "CaskaydiaCove NF"],
                "Regular",
                true,
            ),
            file(
                "/f/CaskaydiaCoveNerdFontMono-Regular.ttf",
                &["CaskaydiaCove Nerd Font Mono", "CaskaydiaCove NFM"],
                "Regular",
                true,
            ),
            file(
                "/f/CaskaydiaCoveNerdFontMono-Bold.ttf",
                &["CaskaydiaCove Nerd Font Mono", "CaskaydiaCove NFM"],
                "Bold",
                true,
            ),
            file(
                "/f/CaskaydiaCoveNerdFontMono-Light.ttf",
                &["CaskaydiaCove Nerd Font Mono", "CaskaydiaCove NFM"],
                "Light",
                true,
            ),
            file(
                "/f/CaskaydiaCoveNerdFontPropo-Regular.ttf",
                &["CaskaydiaCove Nerd Font Propo", "CaskaydiaCove NFP"],
                "Regular",
                true,
            ),
            file("/f/mono.bdf", &["mono"], "", false),
        ]
    }

    fn no_kbd(_: &str) -> Option<PathBuf> {
        None
    }

    fn one(r: Resolved) -> Family {
        match r {
            Resolved::One(f) => f,
            other => panic!("{other:?}"),
        }
    }

    // A Nerd Fonts family shows once, by its plain variant's name, and a
    // pick takes its Mono variant's files.
    #[test]
    fn a_nerd_fonts_family_shows_once_and_picks_its_mono_variant() {
        let families = families(&machine());
        let names: Vec<&str> = families.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(
            names,
            ["Cascadia Code NF", "CaskaydiaCove Nerd Font", "mono"]
        );
        let cove = families.get(1).unwrap();
        assert_eq!(cove.font, "CaskaydiaCove Nerd Font Mono");
        assert_eq!(cove.files.len(), 3);
        assert!(cove.nerd);
    }

    // A name matches by every name a file carries, with case, blanks, -
    // and _ ignored: the typographic name and the short legacy one. A name
    // the variants share picks Mono; Mono's own name picks Mono too.
    #[test]
    fn a_name_matches_by_every_name_a_file_carries() {
        let families = families(&machine());
        for typed in [
            "caskaydiacove nf",
            "CaskaydiaCove Nerd Font",
            "caskaydia_cove-nerd font mono",
            "CaskaydiaCove NFM",
        ] {
            let found = one(resolve(typed, &families, &no_kbd));
            assert_eq!(found.name, "CaskaydiaCove Nerd Font", "{typed}");
            assert_eq!(found.font, "CaskaydiaCove Nerd Font Mono", "{typed}");
        }
        assert_eq!(
            one(resolve("cascadia code nf", &families, &no_kbd)).name,
            "Cascadia Code NF"
        );
    }

    // A name that only one variant's files carry draws that variant, not
    // Mono: the person typed the variant they want.
    #[test]
    fn a_variant_s_own_name_picks_that_variant() {
        let families = families(&machine());
        for typed in ["CaskaydiaCove Nerd Font Propo", "caskaydiacove nfp"] {
            let found = one(resolve(typed, &families, &no_kbd));
            assert_eq!(found.font, "CaskaydiaCove Nerd Font Propo", "{typed}");
            assert_eq!(
                found.files,
                [PathBuf::from("/f/CaskaydiaCoveNerdFontPropo-Regular.ttf")],
                "{typed}"
            );
            assert!(found.nerd, "{typed}");
        }
        // the variants a pick does not take wait behind the family, each
        // with its own files
        let cove = families.get(1).unwrap();
        let fonts: Vec<&str> = cove.variants.iter().map(|v| v.font.as_str()).collect();
        assert_eq!(
            fonts,
            ["CaskaydiaCove Nerd Font", "CaskaydiaCove Nerd Font Propo"]
        );
    }

    // A name that matches no family lists the closest, by spelling, and
    // a name nothing comes close to lists none.
    #[test]
    fn a_name_that_matches_no_family_lists_the_closest() {
        let families = families(&machine());
        let Resolved::Closest(near) = resolve("Cascadia Cove NF", &families, &no_kbd) else {
            panic!("an exact match");
        };
        let names: Vec<&str> = near.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["Cascadia Code NF", "CaskaydiaCove Nerd Font"]);
        // a family whose name starts close to the typed name is listed
        // too: "cascadia" lists both Cascadia families
        let Resolved::Closest(near) = resolve("cascadia", &families, &no_kbd) else {
            panic!("an exact match");
        };
        let names: Vec<&str> = near.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["Cascadia Code NF", "CaskaydiaCove Nerd Font"]);
        assert_eq!(
            resolve("Fira Sans", &families, &no_kbd),
            Resolved::Closest(Vec::new())
        );
    }

    // A console font is found by its kbd name before any family.
    #[test]
    fn a_console_font_is_found_by_its_kbd_name_first() {
        let families = families(&machine());
        let kbd = |name: &str| (name == "mono").then(|| PathBuf::from("/kbd/mono.psfu.gz"));
        let found = one(resolve("mono", &families, &kbd));
        assert!(found.kbd);
        assert_eq!(found.files, [PathBuf::from("/kbd/mono.psfu.gz")]);
    }

    // Two families that share a name are both offered, and none is
    // picked; the path of a file of one names that one.
    #[test]
    fn two_families_of_one_name_are_both_offered_and_one_is_named_by_its_file() {
        let mut files = machine();
        files.push(file(
            "/g/Mono.ttf",
            &["Mono Sans", "mono"],
            "Regular",
            false,
        ));
        let families = families(&files);
        let Resolved::Several(both) = resolve("mono", &families, &no_kbd) else {
            panic!("one family");
        };
        assert_eq!(both.len(), 2);
        for (path, name) in [("/g/Mono.ttf", "Mono Sans"), ("/f/mono.bdf", "mono")] {
            assert_eq!(one(resolve(path, &families, &no_kbd)).name, name, "{path}");
        }
        // a variant's file names the variant
        assert_eq!(
            one(resolve(
                "/f/CaskaydiaCoveNerdFontPropo-Regular.ttf",
                &families,
                &no_kbd
            ))
            .font,
            "CaskaydiaCove Nerd Font Propo"
        );
    }

    // A pick takes Regular, Bold, Italic and Bold Italic only, and the
    // first file where the family names no Regular.
    #[test]
    fn a_pick_takes_the_four_styles_only() {
        let files = machine();
        let families = families(&files);
        let cove = families.get(1).unwrap();
        assert_eq!(
            pick_files(cove, &files),
            [
                PathBuf::from("/f/CaskaydiaCoveNerdFontMono-Regular.ttf"),
                PathBuf::from("/f/CaskaydiaCoveNerdFontMono-Bold.ttf"),
            ]
        );
        let light = Family {
            files: vec![PathBuf::from("/x/Light.ttf")],
            ..Family::default()
        };
        let lights = [file("/x/Light.ttf", &["X"], "Light", false)];
        assert_eq!(pick_files(&light, &lights), [PathBuf::from("/x/Light.ttf")]);
    }

    #[test]
    fn distance_counts_the_letters_that_differ() {
        assert_eq!(distance("kitten", "sitting"), 3);
        assert_eq!(distance("", "abc"), 3);
        assert_eq!(distance("same", "same"), 0);
    }

    #[test]
    fn a_file_not_yet_described_stands_for_its_family_by_its_name() {
        assert_eq!(
            stem_family(Path::new("/f/Foo-Regular.ttf")).as_deref(),
            Some("Foo")
        );
        assert_eq!(
            stem_family(Path::new("/f/ter-v16n.psf.gz")).as_deref(),
            Some("ter-v16n")
        );
    }
}
