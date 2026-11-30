//! Whether a font of the person's own is installed already: the system
//! fonts folder that Install as a system font copies into holds a file of
//! the same name with the same bytes.
//!
//! An install that finds such a copy copies nothing, and only activates
//! the copy, so the document holds no install for the font. The font then
//! stands as its copy does, since that copy is the file vtium draws. The
//! answer is kept with the size, the times and the inode of both files,
//! so the bytes are compared once for each pair of files as they stand,
//! and each recompute of the font states only looks at the two files'
//! metadata, without reading them.
//!
//! References:
//! - ADR-1206 D2, its note of 2026-11-28: a font of the person's own counts as installed where its system copy already holds the same bytes.
//! - ADR-1205 D5: Install as a system font copies a font into the system fonts folder, and a file there with the same bytes needs no copy.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// What a file's metadata says of its content: its size, the times its
/// content and its inode last changed, and its inode. A file that a copy
/// replaces changes at least one of them.
type Seen = (u64, i64, i64, i64, i64, u64, u64);

/// The copies of the person's own fonts found so far, each kept with what
/// both files looked like when their bytes were compared.
#[derive(Debug, Default)]
pub struct Copies {
    seen: RefCell<BTreeMap<PathBuf, (Seen, Seen, bool)>>,
}

impl Copies {
    /// The file in the system fonts folder `folder` that holds the same
    /// bytes as the person's own font at `own`, under the same name, as
    /// Install as a system font would copy it; `None` where there is no
    /// such folder, no file of that name in it, or one with other bytes.
    pub fn of(&self, own: &Path, folder: Option<&Path>) -> Option<PathBuf> {
        let copy = folder?.join(own.file_name()?);
        if copy == own {
            return None;
        }
        let ours = seen(own)?;
        let theirs = seen(&copy)?;
        if let Ok(kept) = self.seen.try_borrow()
            && let Some((a, b, same)) = kept.get(own)
            && *a == ours
            && *b == theirs
        {
            return same.then_some(copy);
        }
        let same = ours.0 == theirs.0 && same_bytes(own, &copy);
        if let Ok(mut kept) = self.seen.try_borrow_mut() {
            kept.insert(own.to_path_buf(), (ours, theirs, same));
        }
        same.then_some(copy)
    }
}

/// What the metadata of the regular file at `path` says of its content,
/// following a link; `None` where there is no regular file.
fn seen(path: &Path) -> Option<Seen> {
    let m = std::fs::metadata(path).ok().filter(|m| m.is_file())?;
    Some((
        m.size(),
        m.mtime(),
        m.mtime_nsec(),
        m.ctime(),
        m.ctime_nsec(),
        m.ino(),
        m.dev(),
    ))
}

/// Whether the files at `a` and `b` hold the same bytes, read side by side
/// in pieces, so a large font is never held whole. A file that cannot be
/// read holds no copy.
fn same_bytes(a: &Path, b: &Path) -> bool {
    let (Ok(mut a), Ok(mut b)) = (std::fs::File::open(a), std::fs::File::open(b)) else {
        return false;
    };
    let mut x = vec![0u8; 1 << 16];
    let mut y = vec![0u8; 1 << 16];
    loop {
        let Ok(n) = fill(&mut a, &mut x) else {
            return false;
        };
        let Ok(m) = fill(&mut b, &mut y) else {
            return false;
        };
        if x.get(..n) != y.get(..m) {
            return false;
        }
        if n == 0 {
            return true;
        }
    }
}

/// Reads into `buf` until it is full or the file ends, and returns how
/// many bytes it read.
fn fill(file: &mut std::fs::File, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut at = 0;
    while let Some(rest) = buf.get_mut(at..).filter(|r| !r.is_empty()) {
        match file.read(rest)? {
            0 => break,
            n => at = at.saturating_add(n),
        }
    }
    Ok(at)
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    #[test]
    fn a_copy_counts_only_with_the_same_name_and_bytes() {
        let dir = std::env::temp_dir().join(format!("vtium-copies-{}", std::process::id()));
        let (own, system) = (dir.join("own"), dir.join("system"));
        std::fs::create_dir_all(&own).unwrap();
        std::fs::create_dir_all(&system).unwrap();
        std::fs::write(own.join("A.ttf"), b"same bytes").unwrap();
        std::fs::write(system.join("A.ttf"), b"same bytes").unwrap();
        std::fs::write(own.join("B.ttf"), b"one font").unwrap();
        std::fs::write(system.join("B.ttf"), b"two font").unwrap();
        std::fs::write(own.join("C.ttf"), b"alone").unwrap();
        let copies = Copies::default();
        let of = |name: &str| copies.of(&own.join(name), Some(&system));
        assert_eq!(of("A.ttf"), Some(system.join("A.ttf")));
        assert_eq!(of("A.ttf"), Some(system.join("A.ttf")), "kept");
        assert_eq!(of("B.ttf"), None, "the same size, other bytes");
        assert_eq!(of("C.ttf"), None, "no file of the name");
        assert_eq!(copies.of(&own.join("A.ttf"), None), None);
        std::fs::write(system.join("A.ttf"), b"other bytes!").unwrap();
        assert_eq!(of("A.ttf"), None, "the copy was replaced");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
