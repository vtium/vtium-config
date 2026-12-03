//! The privileged step's part for color schemes: `apply DIR` installs the
//! schemes a draft adds or replaces in the palette folder and removes the
//! ones it removes, under the rules it keeps for font sets.
//!
//! A draft carries each scheme it writes as `palettes/NAME.palette`, and
//! its manifest names each scheme it removes the same way. `apply` reads
//! each one as it reads a frit: never through a link, only a regular file
//! owned by root or the user who made the draft, at most the largest
//! palette file vtium reads. Then it reads the scheme with vtium's own
//! strict reader, [`vtium_settings::palette::parse`], and refuses the
//! draft, writing nothing, when the reader finds an error, naming the
//! scheme and the line. So the install never writes a scheme that vtium
//! would count as missing.
//!
//! The palette folder passes the console's own walk before `apply` reads
//! or writes anything in it, and `apply` holds it open, so every write and
//! removal happens in the folder the walk approved ([`Folder`]). When the
//! folder does not exist yet, the walk checks the folder that is to hold
//! it, and `apply` makes it there with mode 0755, owned by the user it
//! runs as, root through sudo. Each scheme goes in with mode 0644, in one
//! rename, and the file it replaces or removes is kept as `NAME.bak`, as
//! every installed file is. vtium reads only files whose names end in
//! `.palette`, so it never reads a kept copy.
//!
//! References:
//! - ADR-1205 D10, "Where palette files live": the administrator's folder and the file's name.
//! - ADR-1205 D10, "The file format": the errors that make vtium count a scheme as missing.
//! - ADR-1205 D4, "The rule": a root-owned file in a root-owned folder that nobody else can write.
//! - ADR-1201 D5: the draft a save becomes, and `apply` as the privileged step.

use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};

use rustix::fs::{FileType, Mode, OFlags};
use vtium_settings::palette::SUFFIX;

use super::words;

/// The folder in a draft that holds the schemes it writes.
pub const DRAFT_FOLDER: &str = "palettes";

/// The scheme's name in the draft's name `palettes/NAME.palette`, when
/// NAME can name a scheme of the person's own.
pub fn draft_name(name: &str) -> Option<&str> {
    name.strip_prefix(DRAFT_FOLDER)
        .and_then(|n| n.strip_prefix('/'))
        .and_then(|n| n.strip_suffix(SUFFIX))
        .filter(|n| super::valid_name(n))
}

/// The draft's name for the scheme `file`, a file's name in the palette
/// folder, when it names a scheme of the person's own.
pub fn name_for(file: &str) -> Option<String> {
    let name = format!("{DRAFT_FOLDER}/{file}");
    draft_name(&name).is_some().then_some(name)
}

/// Reads the scheme `name`, a draft's name `palettes/NAME.palette`, from
/// the draft held at `draft`, through `read`, which reads one file of a
/// folder of the draft at most a given size, as `apply` reads every file
/// of a draft. Then checks it with vtium's strict reader: the scheme's
/// bytes, or why the draft is refused, naming the scheme and the line.
pub fn read(
    draft: &OwnedFd,
    name: &str,
    read: impl Fn(&OwnedFd, &str, u64) -> Result<Vec<u8>, String>,
) -> Result<Vec<u8>, String> {
    let scheme = draft_name(name).ok_or_else(|| words::not_a_scheme(name))?;
    let folder = rustix::fs::openat(
        draft,
        DRAFT_FOLDER,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(|e| format!("{DRAFT_FOLDER}: {e}"))?;
    let file = format!("{scheme}{SUFFIX}");
    let max = u64::try_from(vtium_settings::PALETTE_FILE_MAX).unwrap_or(0);
    let bytes = read(&folder, &file, max).map_err(|e| format!("{DRAFT_FOLDER}/{e}"))?;
    match super::refusal(scheme, &bytes) {
        Some(why) => Err(why),
        None => Ok(bytes),
    }
}

/// The palette folder, checked and held open, or, while it does not exist,
/// the checked folder that is to hold it.
pub struct Folder {
    /// The folder's path, as the install's lines name it.
    path: PathBuf,
    held: Held,
}

enum Held {
    /// The folder, opened for reading.
    Open(OwnedFd),
    /// The folder above, where the install makes the folder before its
    /// first write.
    Missing(OwnedFd),
}

impl Folder {
    /// Checks the palette folder at `path` with the walk the console reads
    /// a file through ([`vtium_settings::folder`]), under the trust of the
    /// user `apply` runs as, root's own when it runs as root. When the
    /// folder does not exist, the walk checks the folder above it instead,
    /// which must exist. The install is refused when a folder fails the
    /// walk, since vtium would refuse every scheme there.
    pub fn open(path: &Path) -> Result<Folder, String> {
        let trust = vtium_settings::Trust::running_as(rustix::process::geteuid().as_raw());
        let refused = |at: &Path, why: &dyn std::fmt::Display| {
            words::folder_refused(&path.display(), &at.display(), why)
        };
        let walk = |at: &Path| -> Result<Option<OwnedFd>, String> {
            match vtium_settings::folder(at, &trust) {
                Ok(Some(walked)) => {
                    walked.trusted.map_err(|why| refused(at, &why.reason()))?;
                    rustix::fs::openat(
                        &walked.fd,
                        ".",
                        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
                        Mode::empty(),
                    )
                    .map(Some)
                    .map_err(|e| format!("{}: {e}", at.display()))
                }
                Ok(None) => Ok(None),
                Err(rejected) => Err(refused(at, &crate::apply::walk_problem(&rejected))),
            }
        };
        if let Some(dir) = walk(path)? {
            return Ok(Folder {
                path: path.to_owned(),
                held: Held::Open(dir),
            });
        }
        let above = path.parent().unwrap_or(Path::new("/"));
        match walk(above)? {
            Some(dir) => Ok(Folder {
                path: path.to_owned(),
                held: Held::Missing(dir),
            }),
            None => Err(words::no_folder_above(&above.display(), &path.display())),
        }
    }

    /// The name of `target`, a path in the palette folder, in that folder.
    fn name(target: &Path) -> io::Result<&std::ffi::OsStr> {
        target
            .file_name()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, words::NO_FILE_NAME))
    }

    /// The hash of the scheme at `target` as it is now, read through the
    /// held folder only as a regular file and never through a link, or
    /// `None` when there is none.
    pub fn installed(&self, target: &Path) -> Result<Option<String>, String> {
        let Held::Open(dir) = &self.held else {
            return Ok(None);
        };
        let name = Self::name(target).map_err(|e| format!("{}: {e}", target.display()))?;
        let shown = self.path.join(name);
        let not_regular = || words::not_regular(&shown.display());
        let fd = match rustix::fs::openat(
            dir,
            name,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        ) {
            Ok(fd) => fd,
            Err(rustix::io::Errno::NOENT) => return Ok(None),
            Err(rustix::io::Errno::LOOP) => return Err(not_regular()),
            Err(e) => return Err(format!("{}: {e}", shown.display())),
        };
        let st = rustix::fs::fstat(&fd).map_err(|e| format!("{}: {e}", shown.display()))?;
        if FileType::from_raw_mode(st.st_mode) != FileType::RegularFile {
            return Err(not_regular());
        }
        let max = u64::try_from(vtium_settings::PALETTE_FILE_MAX).unwrap_or(0);
        let mut bytes = Vec::new();
        File::from(fd)
            .take(max.saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(|e| format!("{}: {e}", shown.display()))?;
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > max {
            return Err(words::too_large(&shown.display(), max));
        }
        Ok(Some(crate::store::hash(&bytes)))
    }

    /// The held folder, made first when it does not exist yet: mode 0755
    /// whatever the umask says, set on a descriptor opened without
    /// following a link, so the mode lands on the folder just made.
    fn made(&mut self) -> io::Result<&OwnedFd> {
        if let Held::Missing(above) = &self.held {
            let name = Self::name(&self.path)?;
            match rustix::fs::mkdirat(above, name, Mode::from_raw_mode(0o755)) {
                Ok(()) | Err(rustix::io::Errno::EXIST) => {}
                Err(e) => return Err(e.into()),
            }
            let dir = rustix::fs::openat(
                above,
                name,
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::empty(),
            )?;
            let st = rustix::fs::fstat(&dir)?;
            if st.st_uid != rustix::process::geteuid().as_raw() {
                return Err(io::Error::other(words::belongs_to(
                    &self.path.display(),
                    st.st_uid,
                )));
            }
            rustix::fs::fchmod(&dir, Mode::from_raw_mode(0o755))?;
            self.held = Held::Open(dir);
        }
        match &self.held {
            Held::Open(dir) => Ok(dir),
            Held::Missing(_) => Err(io::Error::other(words::FOLDER_NOT_OPEN)),
        }
    }

    /// Writes each scheme of `files`, its path in the palette folder and
    /// its bytes, mode 0644, in one rename relative to the held folder,
    /// keeping the scheme it replaces as `NAME.bak`. Prints `wrote PATH`
    /// for each, `failed PATH` with the reason, and `not written PATH`
    /// for each after a failure or once `failed` is set.
    pub fn write_each(
        &mut self,
        files: &[(PathBuf, Vec<u8>)],
        failed: &mut bool,
        out: &mut dyn Write,
    ) {
        for (target, bytes) in files {
            let path = target.display();
            if *failed {
                let _ = writeln!(out, "{}\t{path}", words::NOT_WRITTEN);
                continue;
            }
            let shown = self.path.clone();
            let written = self.made().and_then(|dir| {
                let name = Self::name(target)?;
                vtium_settings::install_file_at(dir, name, &shown.join(name), bytes, 0o644)
            });
            match written {
                Ok(()) => {
                    let _ = writeln!(out, "wrote\t{path}");
                }
                Err(e) => {
                    let _ = writeln!(out, "failed\t{path}\t{e}");
                    *failed = true;
                }
            }
        }
    }

    /// Unlinks the scheme at `target` in the held folder, keeping nothing:
    /// a scheme an install added, taken back after a trial that ended
    /// without `k`.
    pub fn unlink(&self, target: &Path) -> io::Result<()> {
        match &self.held {
            Held::Open(dir) => {
                let name = Self::name(target)?;
                rustix::fs::unlinkat(dir, name, rustix::fs::AtFlags::empty())
                    .map_err(io::Error::from)
            }
            Held::Missing(_) => Err(io::Error::from(io::ErrorKind::NotFound)),
        }
    }

    /// Removes each scheme of `targets` by renaming it to `NAME.bak` in the
    /// held folder, as the install keeps every file it replaces. Prints
    /// `removed PATH` for each, `failed PATH` with the reason, and `not
    /// written PATH` for each after a failure or once `failed` is set.
    pub fn remove_each(&self, targets: &[PathBuf], failed: &mut bool, out: &mut dyn Write) {
        for target in targets {
            let path = target.display();
            if *failed {
                let _ = writeln!(out, "{}\t{path}", words::NOT_WRITTEN);
                continue;
            }
            let removed = match &self.held {
                Held::Open(dir) => Self::name(target).and_then(|name| {
                    let mut bak = name.to_owned();
                    bak.push(".bak");
                    rustix::fs::renameat(dir, name, dir, &bak).map_err(io::Error::from)
                }),
                Held::Missing(_) => Err(io::Error::from(io::ErrorKind::NotFound)),
            };
            match removed {
                Ok(()) => {
                    let _ = writeln!(out, "removed\t{path}");
                }
                Err(e) => {
                    let _ = writeln!(out, "failed\t{path}\t{e}");
                    *failed = true;
                }
            }
        }
    }
}
