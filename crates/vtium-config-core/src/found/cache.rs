//! What the font helper said of each font file, kept in a file under the
//! user's cache folder between runs, so that vtium-config asks the font
//! helper only about the files that are new or changed since the last run.
//!
//! The font helper takes about a millisecond for each file on a fast
//! machine and tens of times longer on a small board, and a machine with
//! every Noto font has thousands of files. Each start of vtium-config asks
//! about every file it finds, so without the cache the Fonts tab fills in
//! over seconds on each start, and over a minute on an armv7 board.
//!
//! An entry is keyed by the file's path, its size, the time its content
//! last changed and the time its inode last changed, so a font that a
//! package upgrade or a copy replaces is described again, even where the
//! copy keeps the old file's size and modification time. The file holds
//! the descriptions as the font helper sends them, and vtium-config reads
//! them back through the same checks as the font helper's answers. A
//! cache that is damaged, that another user owns or that names a different
//! protocol or description revision is ignored. A valid greeting is
//! required even when every file is unchanged. An answer that did not
//! come because the helper failed or timed out is never kept.
//!
//! The file is `vtium-config/fonts` under `XDG_CACHE_HOME`, else under
//! `~/.cache`. Root's is under root's own home, whatever `HOME` says, so
//! `sudo vtium-config` never writes into the user's home. A debug build
//! run under cargo, as every test is, keeps no cache in the real user's
//! home, so a test never reads or changes it.
//!
//! References:
//! - ADR-1210 D5: one protocol and description revision for the whole file.
//! - ADR-1205 D3: the font helper as the one reader of a font's family, coverage and sizes, while the TUI goes on reading keys.
//! - ADR-1206 D10, "Responsive on a small board": vtium-config stays quick on a board with thousands of fonts.

use std::collections::BTreeMap;
use std::io::Write;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use crate::stamp;

use crate::describe::Description;
use crate::discover::{Described, FILES_MAX};
use vtium_font_helper::client::Pair;

/// The first bytes of the cache file.
const MAGIC: &[u8; 8] = b"vtfonts\n";

/// The layout of the cache file. A file of another layout is ignored.
const LAYOUT: u32 = 2;

/// The largest cache file read. Every Noto font described takes a few
/// megabytes.
pub const FILE_BYTES_MAX: u64 = 64 << 20;

/// The longest path an entry holds, as Linux's `PATH_MAX`.
const PATH_BYTES_MAX: usize = 4096;

/// What the font helper said of one file, tagged in the file.
const FONT: u8 = 1;
const NOT_A_FONT: u8 = 2;

/// What tells one version of a file from another: its size, the time its
/// content last changed and the time its inode last changed, each to the
/// nanosecond.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    size: u64,
    modified: (i64, i64),
    changed: (i64, i64),
}

impl Stamp {
    /// The stamp of the file at `path`, following a symbolic link, or
    /// `None` where the file cannot be read.
    pub fn of(path: &Path) -> Option<Stamp> {
        std::fs::metadata(path)
            .ok()
            .map(|m| Stamp::from_metadata(&m))
    }

    fn from_metadata(m: &std::fs::Metadata) -> Stamp {
        Stamp {
            size: m.size(),
            modified: (m.mtime(), m.mtime_nsec()),
            changed: (m.ctime(), m.ctime_nsec()),
        }
    }
}

/// One file's entry: its stamp when it was described, and what the font
/// helper said of it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    stamp: Stamp,
    said: Said,
}

/// What the font helper said of a file, kept as the cache file holds it: a
/// tag, [`FONT`] or [`NOT_A_FONT`], and where its bytes, the description
/// or the reason, sit. An entry read from the file points into the file's
/// bytes, and an answer this run adds sits in one buffer of its own, so a
/// cache of thousands of fonts is two blocks of memory, which are given
/// back whole once the describing step ends, and only the descriptions of
/// the files asked for are decoded. An answer that did not come has no
/// place here.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Said {
    tag: u8,
    at: std::ops::Range<usize>,
    /// The bytes sit in the buffer of this run's answers, not in the file's
    /// bytes.
    new: bool,
}

/// The tag and the bytes of the answer in `described`, where one came.
fn said(described: &Described) -> Option<(u8, Vec<u8>)> {
    match described {
        Described::Font(d) => Some((FONT, d.encode())),
        Described::NotAFont(why) => Some((NOT_A_FONT, why.as_bytes().to_vec())),
        Described::Unknown(_) => None,
    }
}

/// The answer that `tag` and `bytes` hold, read through the checks the font
/// helper's own answers pass, or `None` where they do not pass.
fn answer(tag: u8, bytes: &[u8]) -> Option<Described> {
    match tag {
        FONT => Description::decode(bytes).ok().map(Described::Font),
        NOT_A_FONT => Some(Described::NotAFont(crate::onscreen::bytes(bytes))),
        _ => None,
    }
}

/// One session's cache file. F5 can start a new worker before the
/// previous worker has finished writing its temporary file.
#[derive(Clone, Debug)]
pub struct CacheFile {
    path: PathBuf,
    latest: Arc<Mutex<stamp::Stamp>>,
}

impl CacheFile {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            latest: Arc::default(),
        }
    }

    /// Claim the file before spawning the worker. Scheduling the older
    /// worker last must not give it the newer worker's turn to save.
    pub fn writer(&self) -> Writer {
        let id = stamp::next();
        *self.latest.lock().unwrap_or_else(PoisonError::into_inner) = id;
        Writer {
            file: self.clone(),
            id,
        }
    }
}

/// One scan keeps its turn across all its saves and its one restart.
#[derive(Clone, Debug)]
pub struct Writer {
    file: CacheFile,
    id: stamp::Stamp,
}

impl Writer {
    fn current(&self) -> bool {
        *self
            .file
            .latest
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            == self.id
    }

    /// Check again after the write and sync. Only the rename needs to
    /// exclude a new claim.
    fn publish(&self, draft: &Path) -> std::io::Result<()> {
        let latest = self
            .file
            .latest
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if *latest == self.id {
            std::fs::rename(draft, &self.file.path)
        } else {
            drop(latest);
            std::fs::remove_file(draft)
        }
    }
}

/// The descriptions kept between runs, as read from the cache file, with
/// the answers this run adds.
#[derive(Debug)]
pub struct Cache {
    pair: Pair,
    /// The cache file, or `None` where there is no cache.
    file: Option<Writer>,
    /// The cache file's bytes, as read, which the entries read from it
    /// point into.
    bytes: Vec<u8>,
    /// The bytes of the answers this run adds.
    fresh: Vec<u8>,
    entries: BTreeMap<PathBuf, Entry>,
    /// Something changed since the file was read, so a save writes it.
    changed: bool,
}

/// The files asked for, sorted into those the cache knows and those the
/// font helper is to describe.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Sorted {
    /// Each file the cache knows, with what the font helper said of it.
    pub known: Vec<(PathBuf, Described)>,
    /// Each file the font helper is to describe, in the order asked, with
    /// its stamp, or `None` where it cannot be read, which is never kept.
    pub unknown: Vec<(PathBuf, Option<Stamp>)>,
}

impl Cache {
    /// The cache in `file`, as read now. A file that is missing, damaged,
    /// too large, of another layout or pair, or owned by another user
    /// gives an empty cache, which the next save writes again.
    /// A restarted scan skips the file and asks about every path again.
    pub(crate) fn open(file: Option<Writer>, pair: Pair, use_saved: bool) -> Cache {
        let bytes = file
            .as_ref()
            .filter(|_| use_saved)
            .and_then(|writer| read_file(&writer.file.path))
            .unwrap_or_default();
        let read = entries(&bytes, pair);
        let changed = read.is_none();
        Cache {
            pair,
            entries: read.unwrap_or_default(),
            bytes: if changed { Vec::new() } else { bytes },
            fresh: Vec::new(),
            file,
            changed,
        }
    }

    /// The tag and the bytes of `said`.
    fn parts(&self, said: &Said) -> (u8, &[u8]) {
        let from = if said.new { &self.fresh } else { &self.bytes };
        (said.tag, from.get(said.at.clone()).unwrap_or_default())
    }

    /// Sorts `paths` into those the cache holds, with a stamp that matches
    /// the file now, and those the font helper is to describe. An entry
    /// whose description is damaged sends its file to the font helper.
    pub fn sort(&mut self, paths: &[PathBuf]) -> Sorted {
        let mut out = Sorted::default();
        for path in paths {
            let stamp = self.file.as_ref().and_then(|_| Stamp::of(path));
            let known = self
                .entries
                .get(path)
                .filter(|e| Some(e.stamp) == stamp)
                .and_then(|e| {
                    let (tag, bytes) = self.parts(&e.said);
                    answer(tag, bytes)
                });
            match known {
                Some(d) => out.known.push((path.clone(), d)),
                None => out.unknown.push((path.clone(), stamp)),
            }
        }
        out
    }

    /// Keeps what the font helper said of the file at `path`, whose stamp
    /// was `stamp` before it was asked. An answer that did not come is not
    /// kept, and nor is a file that could not be read, so both are asked
    /// for again next time; an entry kept from before for the file has the
    /// old stamp, so it no longer matches.
    pub fn put(&mut self, path: &Path, stamp: Option<Stamp>, described: &Described) {
        let Some(stamp) = stamp else {
            return;
        };
        let Some((tag, bytes)) = said(described) else {
            return;
        };
        if self.entries.len() >= FILES_MAX && !self.entries.contains_key(path) {
            return;
        }
        let same = self
            .entries
            .get(path)
            .is_some_and(|e| e.stamp == stamp && self.parts(&e.said) == (tag, bytes.as_slice()));
        if !same {
            let start = self.fresh.len();
            self.fresh.extend_from_slice(&bytes);
            let at = start..self.fresh.len();
            let said = Said { tag, at, new: true };
            self.entries
                .insert(path.to_path_buf(), Entry { stamp, said });
            self.changed = true;
        }
    }

    /// Writes the cache file's bytes to `out`, entry by entry, so a save
    /// holds no second copy of the cache in memory.
    fn write_to(&self, out: &mut impl Write) -> std::io::Result<()> {
        out.write_all(MAGIC)?;
        out.write_all(&LAYOUT.to_le_bytes())?;
        out.write_all(&self.pair.protocol.to_le_bytes())?;
        out.write_all(&self.pair.revision.to_le_bytes())?;
        put_u32(out, self.entries.len())?;
        for (path, e) in &self.entries {
            put_bytes(out, path.as_os_str().as_bytes())?;
            out.write_all(&e.stamp.size.to_le_bytes())?;
            for t in [e.stamp.modified, e.stamp.changed] {
                out.write_all(&t.0.to_le_bytes())?;
                out.write_all(&t.1.to_le_bytes())?;
            }
            let (tag, bytes) = self.parts(&e.said);
            out.write_all(&[tag])?;
            put_bytes(out, bytes)?;
        }
        Ok(())
    }

    /// Writes the cache back to its file, where it changed, dropping each
    /// entry whose file is gone. The file is written beside its place and
    /// renamed over it, so a cache that another run of vtium-config reads
    /// is always whole.
    pub fn save(&mut self) -> std::io::Result<()> {
        let Some(writer) = self.file.as_ref().filter(|w| w.current()) else {
            return Ok(());
        };
        let file = &writer.file.path;
        let before = self.entries.len();
        self.entries
            .retain(|path, _| std::fs::metadata(path).is_ok());
        if !self.changed && self.entries.len() == before {
            return Ok(());
        }
        if let Some(folder) = file.parent() {
            std::fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(folder)?;
        }
        let mut name = file.clone().into_os_string();
        // Two scans of this process can finish together after F5.
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        name.push(format!(".{}.{id}", std::process::id()));
        let draft = PathBuf::from(name);
        let f = std::fs::File::create_new(&draft)?;
        let written = (|| {
            let mut out = std::io::BufWriter::new(f);
            self.write_to(&mut out)?;
            out.into_inner().map_err(|e| e.into_error())?.sync_all()
        })()
        .and_then(|()| writer.publish(&draft));
        if written.is_err() {
            let _ = std::fs::remove_file(&draft);
        }
        written?;
        self.changed = false;
        Ok(())
    }
}

/// The cache file of the user this process runs as: `vtium-config/fonts`
/// under `XDG_CACHE_HOME` where it names an absolute folder, else under
/// `~/.cache`. Root's is under the home the password database gives root.
/// A debug build run under cargo keeps none in the real user's home.
pub fn system_file() -> Option<CacheFile> {
    let euid = rustix::process::geteuid().as_raw();
    let home = crate::store::home_of(euid);
    let file = file_for(euid, home.as_deref(), &|name| std::env::var_os(name))?;
    let under_cargo =
        crate::store::armed(cfg!(debug_assertions), |name: &str| std::env::var_os(name));
    let real = home.map(|h| h.join(".cache/vtium-config/fonts"));
    if under_cargo && real.as_ref() == Some(&file) {
        return None;
    }
    Some(CacheFile::new(file))
}

/// The cache file of the user `euid`, whose home the password database
/// gives as `home`, with the environment `var`.
fn file_for(
    euid: u32,
    home: Option<&Path>,
    var: &dyn Fn(&str) -> Option<std::ffi::OsString>,
) -> Option<PathBuf> {
    let folder = if euid == 0 {
        home?.join(".cache")
    } else {
        let absolute = |name: &str| var(name).map(PathBuf::from).filter(|p| p.is_absolute());
        absolute("XDG_CACHE_HOME").or_else(|| absolute("HOME").map(|h| h.join(".cache")))?
    };
    Some(folder.join("vtium-config/fonts"))
}

/// The bytes of the cache file `file`, or `None` where it cannot be read
/// or belongs to another user.
fn read_file(file: &Path) -> Option<Vec<u8>> {
    use std::io::Read;
    let f = std::fs::File::open(file).ok()?;
    let meta = f.metadata().ok()?;
    if meta.uid() != rustix::process::geteuid().as_raw() || meta.len() > FILE_BYTES_MAX {
        return None;
    }
    let mut bytes = Vec::new();
    f.take(FILE_BYTES_MAX).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

/// The entries in the cache file's `bytes`, each pointing into them, or
/// `None` where the file is damaged, of another layout or another
/// pair. A description is decoded only when its file is asked for.
fn entries(bytes: &[u8], pair: Pair) -> Option<BTreeMap<PathBuf, Entry>> {
    let mut r = Reader(bytes);
    if r.take(MAGIC.len())? != MAGIC
        || r.u32()? != LAYOUT
        || r.u32()? != pair.protocol
        || r.u32()? != pair.revision
    {
        return None;
    }
    let count = usize::try_from(r.u32()?).ok()?;
    if count > FILES_MAX {
        return None;
    }
    let mut out = BTreeMap::new();
    for _ in 0..count {
        let path = r.bytes()?;
        if path.len() > PATH_BYTES_MAX || !path.starts_with(b"/") {
            return None;
        }
        let path = PathBuf::from(std::ffi::OsString::from_vec(path.to_vec()));
        let size = r.u64()?;
        let modified = (r.i64()?, r.i64()?);
        let changed = (r.i64()?, r.i64()?);
        let tag = *r.take(1)?.first()?;
        if tag != FONT && tag != NOT_A_FONT {
            return None;
        }
        let said = r.bytes()?;
        let end = bytes.len().checked_sub(r.0.len())?;
        let at = end.checked_sub(said.len())?..end;
        let stamp = Stamp {
            size,
            modified,
            changed,
        };
        let said = Said {
            tag,
            at,
            new: false,
        };
        out.insert(path, Entry { stamp, said });
    }
    r.0.is_empty().then_some(out)
}

fn put_u32(out: &mut impl Write, n: usize) -> std::io::Result<()> {
    out.write_all(&u32::try_from(n).unwrap_or(u32::MAX).to_le_bytes())
}

fn put_bytes(out: &mut impl Write, bytes: &[u8]) -> std::io::Result<()> {
    put_u32(out, bytes.len())?;
    out.write_all(bytes)
}

/// Reads the cache file's fields in order, each read failing past the end.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(head)
    }

    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.take(N)?.try_into().ok()
    }

    fn u32(&mut self) -> Option<u32> {
        self.array().map(u32::from_le_bytes)
    }

    fn u64(&mut self) -> Option<u64> {
        self.array().map(u64::from_le_bytes)
    }

    fn i64(&mut self) -> Option<i64> {
        self.array().map(i64::from_le_bytes)
    }

    fn bytes(&mut self) -> Option<&'a [u8]> {
        let n = usize::try_from(self.u32()?).ok()?;
        self.take(n)
    }
}

#[cfg(test)]
#[expect(clippy::expect_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;
    use crate::describe::{Face, Format, Group};
    use crate::scratch::Scratch;

    const PAIR: Pair = Pair {
        protocol: 1,
        revision: 7,
    };

    fn description(family: &str) -> Described {
        Described::Font(Description {
            format: Format::OpenType,
            faces: vec![Face {
                family: family.to_owned(),
                style: "Regular".to_owned(),
                version: Some("1.0".to_owned()),
                outline: true,
                monospaced: true,
                scripts: vec!["Latin", "Greek"],
                groups: vec![Group::BoxDrawing],
                strikes: Vec::new(),
                codepoints: 300,
                coverage: vec![(0x20, 0x7e), (0x391, 0x3c9)],
                coverage_cut: false,
            }],
        })
    }

    /// A font file of its own under `dir`, holding `bytes`.
    fn font(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, bytes).expect("the font file is written");
        path
    }

    /// Describes each file `sort` leaves unknown as `answer` does, keeps
    /// the answers and saves, as the describing step does.
    fn run(file: &Path, paths: &[PathBuf], answer: &dyn Fn(&Path) -> Described) -> Sorted {
        let mut cache = Cache::open(
            Some(CacheFile::new(file.to_path_buf()).writer()),
            PAIR,
            true,
        );
        let sorted = cache.sort(paths);
        for (path, stamp) in &sorted.unknown {
            cache.put(path, *stamp, &answer(path));
        }
        cache.save().expect("the cache is saved");
        sorted
    }

    /// An older worker can already have written its draft when the new
    /// scan takes over. Its earlier check no longer suffices.
    #[test]
    fn an_old_draft_cannot_replace_a_newer_cache() {
        let dir = Scratch::new("cache-overlap");
        let path = dir.join("fonts");
        let file = CacheFile::new(path.clone());
        let old = file.writer();
        assert!(old.current());
        let draft = font(&dir, "old", b"old");
        let new = file.writer();
        new.publish(&font(&dir, "new", b"new"))
            .expect("the new cache");
        old.publish(&draft).expect("discard the old draft");
        assert_eq!(std::fs::read(path).expect("the cache"), b"new");
        assert!(!draft.exists());
    }

    /// The second run finds every description the first run kept, with
    /// the family, spacing and scripts the Fonts tree places a font by, so
    /// the font helper is asked about nothing.
    #[test]
    fn a_second_run_asks_the_font_helper_about_nothing() {
        let s = Scratch::new("cache-again");
        let a = font(&s, "a.ttf", b"one");
        let b = font(&s, "b.bdf", b"two");
        let file = s.join("cache/vtium-config/fonts");
        let paths = vec![a.clone(), b.clone()];
        let answer = |p: &Path| {
            if p == b {
                Described::NotAFont("this file is not a font that vtium reads".to_owned())
            } else {
                description("Mono")
            }
        };
        let first = run(&file, &paths, &answer);
        assert_eq!(first.known, []);
        assert_eq!(first.unknown.len(), 2);
        let second = run(&file, &paths, &|_| {
            Described::Unknown("the font helper is not asked".to_owned())
        });
        assert_eq!(second.unknown, []);
        assert_eq!(
            second.known,
            [(a, description("Mono")), (b.clone(), answer(&b))]
        );
    }

    /// A file that changed since it was described, in its size or, with
    /// the same size, in its modification time, is asked about again, and
    /// so is a new file, while the rest come from the cache.
    #[test]
    fn a_changed_or_new_file_is_described_again() {
        let s = Scratch::new("cache-changed");
        let a = font(&s, "a.ttf", b"one");
        let b = font(&s, "b.ttf", b"two");
        let c = font(&s, "c.ttf", b"six");
        let file = s.join("fonts");
        run(&file, &[a.clone(), b.clone(), c.clone()], &|_| {
            description("Old")
        });
        font(&s, "a.ttf", b"longer");
        std::fs::File::options()
            .write(true)
            .open(&b)
            .and_then(|f| f.set_modified(std::time::UNIX_EPOCH))
            .expect("the time is set");
        let d = font(&s, "d.ttf", b"new");
        let paths = [a.clone(), b.clone(), c.clone(), d.clone()];
        let sorted =
            Cache::open(Some(CacheFile::new(file.clone()).writer()), PAIR, true).sort(&paths);
        let asked: Vec<&PathBuf> = sorted.unknown.iter().map(|(p, _)| p).collect();
        assert_eq!(asked, [&a, &b, &d]);
        assert_eq!(sorted.known, [(c, description("Old"))]);
    }

    /// A damaged cache, one with another pair or layout, and one cut
    /// short are each ignored, and the next save writes a cache that
    /// reads.
    #[test]
    fn a_damaged_or_old_cache_is_ignored_and_written_again() {
        let s = Scratch::new("cache-damaged");
        let a = font(&s, "a.ttf", b"one");
        let file = s.join("fonts");
        run(&file, std::slice::from_ref(&a), &|_| description("Mono"));
        let good = std::fs::read(&file).expect("the cache is written");
        let different = |offset, value| {
            let mut bytes = good.clone();
            *bytes.get_mut(MAGIC.len() + offset).expect("the header") = value;
            bytes
        };
        let other_layout = different(0, 1);
        let other_protocol = different(4, 2);
        let other_revision = different(8, 8);
        let cut = good.get(..good.len() - 3).unwrap_or_default().to_vec();
        let mut longer = good.clone();
        longer.push(0);
        for bad in [
            b"garbage".to_vec(),
            other_protocol,
            other_revision,
            other_layout,
            cut,
            longer,
        ] {
            std::fs::write(&file, &bad).expect("the damaged cache is written");
            let sorted = run(&file, std::slice::from_ref(&a), &|_| description("Mono"));
            assert_eq!(sorted.known, [], "a damaged cache is ignored");
            assert_eq!(
                std::fs::read(&file).expect("the cache is written again"),
                good
            );
        }
    }

    /// A description damaged inside a cache that otherwise reads sends
    /// only its own file to the font helper, and the next save mends it.
    #[test]
    fn a_damaged_description_sends_only_its_file_to_the_font_helper() {
        let s = Scratch::new("cache-one-damaged");
        let a = font(&s, "a.ttf", b"one");
        let b = font(&s, "b.ttf", b"two");
        let file = s.join("fonts");
        let paths = [a.clone(), b.clone()];
        run(&file, &paths, &|_| description("Mono"));
        let good = std::fs::read(&file).expect("the cache is written");
        let mut bad = good.clone();
        // the format of b's description, the last field but its faces
        let at = good.len() - description_len() + 2;
        if let Some(byte) = bad.get_mut(at) {
            *byte = 0xee;
        }
        std::fs::write(&file, &bad).expect("the damaged cache is written");
        let sorted = run(&file, &paths, &|_| description("Mono"));
        assert_eq!(sorted.known, [(a, description("Mono"))]);
        assert_eq!(sorted.unknown, [(b.clone(), Stamp::of(&b))]);
        assert_eq!(std::fs::read(&file).expect("the cache is mended"), good);
    }

    /// The length of [`description`]'s bytes in the cache file.
    fn description_len() -> usize {
        match description("Mono") {
            Described::Font(d) => d.encode().len(),
            _ => 0,
        }
    }

    /// An answer that did not come is never kept, so the file is asked
    /// about next time.
    #[test]
    fn an_answer_that_did_not_come_is_not_kept() {
        let s = Scratch::new("cache-unknown");
        let a = font(&s, "a.ttf", b"one");
        let file = s.join("fonts");
        run(&file, std::slice::from_ref(&a), &|_| {
            Described::Unknown(crate::words::HELPER_TOO_SLOW.to_owned())
        });
        let again = run(&file, std::slice::from_ref(&a), &|_| description("Mono"));
        assert_eq!(again.known, []);
        assert_eq!(again.unknown, [(a.clone(), Stamp::of(&a))]);
    }

    /// A file that is gone drops out of the cache on the next save, even
    /// where that run asks only about other files.
    #[test]
    fn a_file_that_is_gone_drops_out() {
        let s = Scratch::new("cache-gone");
        let a = font(&s, "a.ttf", b"one");
        let b = font(&s, "b.ttf", b"two");
        let file = s.join("fonts");
        run(&file, &[a.clone(), b.clone()], &|_| description("Mono"));
        std::fs::remove_file(&b).expect("the font is removed");
        // a run that asks only about a new file still drops b
        let c = font(&s, "c.ttf", b"new");
        run(&file, std::slice::from_ref(&c), &|_| description("New"));
        let read = entries(&std::fs::read(&file).expect("the cache reads"), PAIR)
            .expect("the cache reads");
        assert_eq!(read.keys().collect::<Vec<_>>(), [&a, &c]);
    }

    /// The cache file sits under XDG_CACHE_HOME, else under HOME's
    /// `.cache`, each only where it is absolute; root's sits under root's
    /// own home.
    #[test]
    fn the_cache_file_follows_the_users_cache_folder() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |name: &str| {
                pairs
                    .iter()
                    .find(|(k, _)| *k == name)
                    .map(|(_, v)| std::ffi::OsString::from(v))
            }
        };
        let home = Some(Path::new("/root"));
        let both = env(&[("XDG_CACHE_HOME", "/c"), ("HOME", "/home/bo")]);
        assert_eq!(
            file_for(1000, None, &both),
            Some(PathBuf::from("/c/vtium-config/fonts"))
        );
        let relative = env(&[("XDG_CACHE_HOME", "c"), ("HOME", "/home/bo")]);
        assert_eq!(
            file_for(1000, None, &relative),
            Some(PathBuf::from("/home/bo/.cache/vtium-config/fonts"))
        );
        assert_eq!(file_for(1000, None, &env(&[])), None);
        assert_eq!(
            file_for(0, home, &both),
            Some(PathBuf::from("/root/.cache/vtium-config/fonts"))
        );
    }
}
