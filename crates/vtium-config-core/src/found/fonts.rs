//! The fonts found: each font file in the font folders, with the folder
//! it was found in, its marks and what the font helper said of it, and
//! the fonts built into vtium, which have no file.
//!
//! The scan finds the files as `vtium-config fonts --files` finds them
//! ([`crate::discover::scan`]): in the system's folders, vtium's own, kbd's
//! console-font folders, the folders that `font-paths` names, and the
//! person's own folders, opening no font. The font helper then describes
//! the files while the TUI goes on reading keys, and each answer joins the
//! list as it comes ([`Fonts::describe`]). A description gives a font its
//! family, its faces, the scripts and groups it covers and its sizes,
//! which the Fonts tab's filters test and its detail shows.
//!
//! References:
//! - ADR-1205 D3: the folders, a font in a user's folder listed as not usable, and the font helper as the one reader of a font's family, coverage and sizes.
//! - ADR-1205 D5: a font in the administrator's folder that a package also installed carries a duplicate mark.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use unicode_script::{Script, UnicodeScript};
use vtium_font_helper::outline::family_key;

use crate::describe::{Face, Group, SCRIPTS};
use crate::discover::{Described, Duplicate, Place};

use super::{Kind, Origin, Places, Resource, counted, words};

/// One font file found, with its marks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontFile {
    pub resource: Resource,
    /// The kind of folder it was found under.
    pub place: Place,
    /// The file a package installed that this font repeats.
    pub duplicate: Option<Duplicate>,
    /// What the font helper said of it, once it has answered.
    pub described: Option<Described>,
    /// The font helper has been asked to describe it, answered or not.
    pub asked: bool,
}

impl FontFile {
    /// The file's path.
    pub fn path(&self) -> &Path {
        &self.resource.path
    }

    /// The faces the font helper found in it: none until it answers, and
    /// none for a file it cannot read as a font.
    pub fn faces(&self) -> &[Face] {
        match &self.described {
            Some(Described::Font(d)) => &d.faces,
            _ => &[],
        }
    }

    /// Its family, as its first face names it, once the font helper has
    /// described it.
    pub fn family(&self) -> Option<&str> {
        self.faces().first().map(|f| f.family.as_str())
    }

    /// What the `?` search matches the font on: its family, where the font
    /// helper has named it, and its file's name.
    pub fn fields(&self) -> impl Iterator<Item = &str> {
        let name = self.path().file_name().and_then(|n| n.to_str());
        self.family().into_iter().chain(name)
    }
}

/// The fonts found.
#[derive(Clone, Debug, Default)]
pub struct Fonts {
    /// The font files, in the scan's order: by folder, then by path.
    files: Vec<FontFile>,
    /// The fonts built into vtium, by name, which are always active.
    pub built_in: Vec<&'static str>,
    /// Why the list is empty or its marks may be wrong, such as a mount
    /// table vtium-config cannot read, so it cannot judge the files.
    pub note: Option<String>,
    /// Where each file sits in `files`, so a description finds its file
    /// without a search of the list.
    at: BTreeMap<PathBuf, usize>,
    /// Family keys of the package files the helper has described.
    shipped: BTreeSet<String>,
    /// New each time the list or a description in it changes
    /// ([`crate::stamp`]).
    stamp: crate::stamp::Stamp,
}

/// Two lists are equal when they hold the same files with the same
/// descriptions, whatever their stamps.
impl PartialEq for Fonts {
    fn eq(&self, other: &Fonts) -> bool {
        self.files == other.files && self.built_in == other.built_in && self.note == other.note
    }
}

impl Eq for Fonts {}

impl Fonts {
    /// The list of `files`, with the built-in fonts and nothing described.
    pub fn new(files: Vec<FontFile>) -> Fonts {
        let at: BTreeMap<_, _> = files
            .iter()
            .enumerate()
            .map(|(i, f)| (f.path().to_path_buf(), i))
            .collect();
        let mut fonts = Fonts {
            shipped: BTreeSet::new(),
            files,
            built_in: built_in(),
            note: None,
            at,
            stamp: crate::stamp::next(),
        };
        fonts.update_shipped();
        fonts
    }

    /// Derive the reservations from the same files a fresh installation activates.
    fn update_shipped(&mut self) {
        use vtium_settings::batch::{FRESH_FONTS, PACKAGE_FONTS};
        self.shipped = FRESH_FONTS
            .iter()
            .filter_map(|file| {
                let font = self.file(&Path::new(PACKAGE_FONTS).join(file))?;
                crate::fontpick::names::listed_family(font.faces()).map(|name| family_key(&name))
            })
            .collect();
    }

    pub(crate) fn shipped_family(&self, key: &str) -> bool {
        self.shipped.contains(key)
    }

    /// A number that is new each time the list changes or the font helper
    /// describes a file in it, so a reader that keeps what it worked out
    /// from the fonts knows when to work it out again.
    pub fn stamp(&self) -> crate::stamp::Stamp {
        self.stamp
    }

    /// The font files, in the scan's order: by folder, then by path.
    pub fn files(&self) -> &[FontFile] {
        &self.files
    }

    /// The file at `path`, where the scan found it.
    pub fn file(&self, path: &Path) -> Option<&FontFile> {
        self.files.get(self.position(path)?)
    }

    /// Where the file at `path` sits among the files, where the scan
    /// found it.
    pub fn position(&self, path: &Path) -> Option<usize> {
        self.at.get(path).copied()
    }

    /// Records what the font helper said of each file in `answers`. An
    /// answer for a file the list does not hold is dropped.
    pub fn describe(&mut self, answers: Vec<(PathBuf, Described)>) {
        self.stamp = crate::stamp::next();
        for (path, described) in answers {
            if let Some(f) = self.at.get(&path).and_then(|i| self.files.get_mut(*i)) {
                f.described = Some(described);
                f.asked = true;
            }
        }
        self.update_shipped();
    }

    /// Withdraw a scan's answers while the same paths are described again.
    pub fn withdraw(&mut self) {
        self.stamp = crate::stamp::next();
        for file in &mut self.files {
            file.described = None;
        }
        self.update_shipped();
    }

    /// The files the font helper has not been asked to describe yet, in
    /// the list's order, which are marked as asked, so a file is never
    /// asked for twice.
    pub fn ask(&mut self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for f in self.files.iter_mut().filter(|f| !f.asked) {
            f.asked = true;
            out.push(f.path().to_path_buf());
        }
        out
    }

    /// Marks every file as not asked yet, keeping what the font helper said
    /// of it, so the next [`Fonts::ask`] asks for every file again while
    /// the list goes on showing each one as it was. A file that a package
    /// upgrade replaced keeps its path, so reading the fonts again asks
    /// about every file, and the describing step's cache answers for those
    /// that did not change.
    pub fn ask_again(&mut self) {
        for f in &mut self.files {
            f.asked = false;
        }
    }

    /// The files the font helper has not answered for yet, in the list's
    /// order.
    pub fn waiting(&self) -> impl Iterator<Item = &FontFile> {
        self.files.iter().filter(|f| f.described.is_none())
    }

    /// Forgets what the font helper said of the file at `path`, and that it
    /// was asked, so the next [`Fonts::ask`] asks for it again. An install
    /// that replaces a file keeps the file's path, so the list would
    /// otherwise show the replaced file's description.
    pub fn forget(&mut self, path: &Path) {
        self.stamp = crate::stamp::next();
        if let Some(f) = self.at.get(path).and_then(|i| self.files.get_mut(*i)) {
            f.described = None;
            f.asked = false;
        }
        self.update_shipped();
    }

    /// Takes over from `old`, the list before a new scan, what the font
    /// helper said of each file that is still here.
    pub(super) fn keep_descriptions(&mut self, old: &mut Fonts) {
        self.stamp = crate::stamp::next();
        for f in &mut self.files {
            if let Some(was) = old.at.get(f.path()).and_then(|i| old.files.get_mut(*i)) {
                f.described = was.described.take();
                f.asked = was.asked;
            }
        }
        self.update_shipped();
    }

    /// The files that `filter` keeps, in the list's order.
    #[cfg(feature = "test-hooks")]
    pub fn kept(&self, filter: Filter) -> impl Iterator<Item = &FontFile> {
        self.files.iter().filter(move |f| filter.keeps(f))
    }
}

/// The font built into vtium, by the name `font-name` gives it.
fn built_in() -> Vec<&'static str> {
    crate::frit::RESERVED.to_vec()
}

/// The font files at `places`, each with its trust mark under the rule of
/// `places.euid`, its duplicate mark, and its activation's origin from
/// `origin`. When vtium-config cannot read the mount table, which the
/// trust rule needs, the list holds no file and its note says why.
pub(super) fn scan(places: &Places, origin: &dyn Fn(&Path) -> Origin) -> Fonts {
    counted(|s| &mut s.fonts);
    let mounts = match vtium_settings::mounts::Mounts::system() {
        Ok(m) => m,
        Err(e) => {
            let mut out = Fonts::new(Vec::new());
            out.note = Some(words::no_mount_table(&e));
            return out;
        }
    };
    let rule = vtium_settings::cullet::Rule::running_as(places.euid);
    let found = crate::discover::scan(&places.fonts, &rule, &mounts, &|_| {
        crate::batch::State::Inactive
    });
    Fonts::new(
        found
            .into_iter()
            .map(|f| FontFile {
                resource: Resource {
                    own: !f.usable(),
                    origin: origin(&f.path),
                    path: f.path,
                    kind: Kind::Font,
                    trust: f.trust,
                    hidden: false,
                },
                place: f.folder.place,
                duplicate: f.duplicate,
                described: None,
                asked: false,
            })
            .collect(),
    )
}

/// The groups a family can belong to in Fonts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Filter {
    /// Every family the font helper has described.
    #[default]
    Text,
    /// Every font, described or not, as a tree by file type.
    All,
    Bitmap,
    Outline,
    Monospaced,
    Proportional,
    Group(Group),
    /// Symbols for Legacy Computing and its supplement.
    Legacy,
    /// Chinese, Japanese, and Korean scripts.
    Cjk,
    /// Faces with no identified script or group of symbols.
    Other,
    /// A Unicode script name or a group of symbols, such as music.
    Script(&'static str),
}

/// The first and last printable ASCII characters, which a look's text
/// font must hold.
const PRINTABLE_ASCII: (u32, u32) = (0x20, 0x7e);

/// Whether the face `face` can fill a look's text role: its coverage holds
/// every printable ASCII character.
pub fn holds_text(face: &Face) -> bool {
    let (first, last) = PRINTABLE_ASCII;
    let mut next = first;
    for &(from, to) in &face.coverage {
        if from > next {
            break;
        }
        next = next.max(to.saturating_add(1));
        if next > last {
            return true;
        }
    }
    false
}

impl Filter {
    /// The groups of every face, from the description alone. The family
    /// list collects them once when the description changes.
    pub fn groups(font: &FontFile) -> Vec<Filter> {
        let mut groups = Vec::new();
        for face in font.faces() {
            groups.push(if face.outline {
                Self::Outline
            } else {
                Self::Bitmap
            });
            groups.push(if face.monospaced {
                Self::Monospaced
            } else {
                Self::Proportional
            });
            groups.extend(face.groups.iter().copied().map(Self::Group));
            // Symbols for Legacy Computing and its supplement.
            if face.coverage.iter().any(|&(lo, hi)| {
                (lo <= 0x1fbff && hi >= 0x1fb00) || (lo <= 0x1cebf && hi >= 0x1cc00)
            }) {
                groups.push(Self::Legacy);
            }
            if face.scripts.iter().any(|name| cjk(name)) {
                groups.push(Self::Cjk);
            }
            if face.scripts.is_empty() {
                from_coverage(face, &mut groups);
            } else {
                groups.extend(face.scripts.iter().copied().map(Self::Script));
            }
        }
        if font.faces().len() > 1 {
            groups.sort_unstable();
            groups.dedup();
        }
        groups
    }

    /// Whether the file belongs to this group. All also lists files the
    /// font helper could not describe.
    pub fn keeps(self, font: &FontFile) -> bool {
        match self {
            Self::All => true,
            Self::Text => !font.faces().is_empty(),
            _ => Self::groups(font).contains(&self),
        }
    }

    /// Whether a character belongs in a sample for this writing system.
    /// Other has no single script, so the sample can use any mapped glyph.
    pub fn matches_char(self, c: char) -> bool {
        match self {
            Self::Script(name) => system(c) == Some(name),
            Self::Cjk => cjk(c.script().full_name()),
            Self::Other => true,
            _ => false,
        }
    }
}

fn cjk(name: &str) -> bool {
    matches!(name, "Han" | "Hangul" | "Hiragana" | "Katakana")
}

/// Unicode assigns most punctuation, mathematical symbols and musical
/// notation to Common. Only the named symbol ranges make groups of their
/// own. Private characters and shared accents do not imply a script.
fn system(c: char) -> Option<&'static str> {
    match c.script() {
        Script::Common => match u32::from(c) {
            0x2200..=0x22ff | 0x2a00..=0x2aff | 0x1d400..=0x1d7ff => Some("Mathematics"),
            0x1d000..=0x1d24f => Some("Music"),
            0x1f300..=0x1f6ff | 0x1f900..=0x1f9ff | 0x1fa70..=0x1faff => Some("Emoji"),
            _ => None,
        },
        Script::Inherited | Script::Unknown => None,
        script => Some(script.full_name()),
    }
}

/// A face the helper could not place needs a second look. Count its
/// mapped characters once, excluding the scripts the helper already
/// tested so a few Greek symbols still do not put a font under Greek.
fn from_coverage(face: &Face, groups: &mut Vec<Filter>) {
    let mut counts = BTreeMap::new();
    for &(lo, hi) in &face.coverage {
        for name in (lo..=hi).filter_map(char::from_u32).filter_map(system) {
            *counts.entry(name).or_insert(0u32) += 1;
        }
    }
    let before = groups.len();
    for (name, count) in counts {
        if count >= 8 && !SCRIPTS.iter().any(|s| s.name == name) {
            groups.push(Filter::Script(name));
        }
    }
    if before == groups.len() {
        groups.push(Filter::Other);
    }
}
