//! The folders `apply` holds open: the frits' directory, checked once and
//! then written through its descriptor, and the private folders for the
//! check's copies, which go when they are dropped.
//!
//! References:
//! - ADR-1401 D10: the ownership check that every installed frit and the folders above it pass.
//! - ADR-1403 D8, "What `install` does": apply checks the frits' directory with the console's own rule before it writes there.

use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};

use rustix::fs::{FileType, Mode, OFlags};

use crate::frit::FRIT_BYTES_MAX;

use super::check::walk_problem;
use super::words;
use super::{CONF_MODE, hash};

/// A copy of `bytes`, named `name`, in a directory of this process's own
/// under the system's temporary directory, as `check` hands a vtium.conf
/// to the console's check; the directory goes when the copy is dropped.
/// The copy has mode 0644, the mode Save installs vtium.conf with, since
/// the check judges from the copy's own mode whether vtium's drawing
/// process could read the file once it is installed.
pub struct Copy {
    scratch: Scratch,
    pub path: PathBuf,
}

impl Copy {
    pub fn new(name: &str, bytes: &[u8]) -> Result<Copy, String> {
        let scratch = Scratch::new(
            &std::env::temp_dir(),
            &mut scratch_name,
            rustix::process::geteuid().as_raw(),
        )?;
        let path = scratch
            .copy_with(name, bytes, CONF_MODE)
            .map_err(|e| format!("{name}: {e}"))?;
        Ok(Copy { scratch, path })
    }

    /// The directory that holds the copy.
    pub fn dir(&self) -> &Path {
        &self.scratch.path
    }
}

/// The frits' directory, checked and held open, so that step 4 writes and
/// removes each frit in the folder the check approved. A link on the path
/// that someone swaps after the check cannot lead those writes elsewhere,
/// because none of them goes by the path again.
pub(super) struct FritsDir {
    /// The configured path, as the install's lines name it.
    pub(super) path: PathBuf,
    /// The folder, opened for reading.
    pub(super) dir: OwnedFd,
}

impl FritsDir {
    /// Checks the frits' directory at `path` with the walk the console
    /// reads a frit through ([`vtium_settings::folder`]), under the trust
    /// of the user apply runs as, root's own when it runs as root. The walk
    /// checks every folder it crosses, the directory itself and each folder
    /// that holds a symbolic link on the way included, so apply approves
    /// exactly the folders the console reads font sets from. The install
    /// is refused when one fails, since the console would refuse every
    /// font set there, and when the directory does not exist.
    ///
    /// References:
    /// - ADR-1401 D10: the ownership check that every installed frit and the folders above it pass.
    /// - ADR-1403 D8, "What `install` does": apply checks the frits' directory with the console's own rule before it writes there.
    pub(super) fn open(path: &Path) -> Result<FritsDir, String> {
        let trust = vtium_settings::Trust::running_as(rustix::process::geteuid().as_raw());
        let refused = |why: &dyn std::fmt::Display| words::writes_none_there(path.display(), why);
        let walked = match vtium_settings::folder(path, &trust) {
            Ok(Some(walked)) => walked,
            Ok(None) => {
                return Err(words::no_font_set_folder(path.display()));
            }
            Err(rejected) => return Err(refused(&walk_problem(&rejected))),
        };
        walked.trusted.map_err(|why| refused(&why.reason()))?;
        let dir = rustix::fs::openat(
            &walked.fd,
            ".",
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(FritsDir {
            path: path.to_owned(),
            dir,
        })
    }

    /// The name of `target`, a path in the frits' directory, in that
    /// directory.
    fn name(target: &Path) -> io::Result<&std::ffi::OsStr> {
        target
            .file_name()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, words::NO_FILE_NAME))
    }

    /// The hash of the frit at `target` as it is now, read through the
    /// held folder, or `None` when there is none. apply reads it only as a
    /// regular file of at most [`FRIT_BYTES_MAX`] bytes, never through a
    /// symbolic link and without waiting on a FIFO, so a frit that someone
    /// replaced with a link to another file tells nothing about that file,
    /// and a FIFO or a device in its place cannot stall or fill the
    /// install.
    pub(super) fn installed(&self, target: &Path) -> Result<Option<String>, String> {
        self.installed_after(target, || {})
    }

    /// [`FritsDir::installed`], with `between` run after the look at the
    /// name and before its open, where a test changes what is there.
    pub(super) fn installed_after(
        &self,
        target: &Path,
        between: impl FnOnce(),
    ) -> Result<Option<String>, String> {
        let name = Self::name(target).map_err(|e| format!("{}: {e}", target.display()))?;
        let shown = self.path.join(name);
        let not_regular = || words::not_regular_not_replaced(shown.display());
        match rustix::fs::statat(&self.dir, name, rustix::fs::AtFlags::SYMLINK_NOFOLLOW) {
            Ok(st) if FileType::from_raw_mode(st.st_mode) == FileType::RegularFile => {}
            Ok(_) => return Err(not_regular()),
            Err(rustix::io::Errno::NOENT) => return Ok(None),
            Err(e) => return Err(format!("{}: {e}", shown.display())),
        }
        between();
        let fd = rustix::fs::openat(
            &self.dir,
            name,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(|e| match e {
            rustix::io::Errno::LOOP => not_regular(),
            e => format!("{}: {e}", shown.display()),
        })?;
        // the name may have changed between the look and the open
        let st = rustix::fs::fstat(&fd).map_err(|e| format!("{}: {e}", shown.display()))?;
        if FileType::from_raw_mode(st.st_mode) != FileType::RegularFile {
            return Err(not_regular());
        }
        let max = u64::try_from(FRIT_BYTES_MAX).unwrap_or(0);
        let mut bytes = Vec::new();
        File::from(fd)
            .take(max.saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(|e| format!("{}: {e}", shown.display()))?;
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > max {
            return Err(words::font_set_too_large_not_replaced(shown.display(), max));
        }
        Ok(Some(hash(&bytes)))
    }

    /// Replaces the frit at `target` with `bytes`, mode 0644, in one
    /// rename relative to the held folder, and keeps the frit it replaces
    /// as `NAME.bak`. [`vtium_settings::install_file_at`] takes the steps:
    /// anything at `NAME` but a regular file is refused and left, and a
    /// failure before the rename leaves the old frit as it was. A refusal
    /// names the frit's full path in the frits' directory.
    pub(super) fn install(&self, target: &Path, bytes: &[u8]) -> io::Result<()> {
        let name = Self::name(target)?;
        vtium_settings::install_file_at(&self.dir, name, &self.path.join(name), bytes, 0o644)
    }

    /// Removes the frit at `target` by renaming it to `NAME.bak` in the
    /// held folder, as apply keeps every file it replaces.
    pub(super) fn remove(&self, target: &Path) -> io::Result<()> {
        let name = Self::name(target)?;
        let mut bak = name.to_owned();
        bak.push(".bak");
        rustix::fs::renameat(&self.dir, name, &self.dir, &bak).map_err(io::Error::from)
    }

    /// Unlinks the frit at `target` in the held folder, keeping nothing:
    /// a frit the draft added, taken back after a trial that ended
    /// without `k`.
    pub(super) fn unlink(&self, target: &Path) -> io::Result<()> {
        let name = Self::name(target)?;
        rustix::fs::unlinkat(&self.dir, name, rustix::fs::AtFlags::empty()).map_err(io::Error::from)
    }
}

/// A directory of this process's own for the check's copies: under
/// `/tmp`, whatever `TMPDIR` says, since a kept environment can point
/// `TMPDIR` at a directory the user controls; created new with mode 0700
/// and held open, each copy written through it with O_CREAT, O_EXCL and
/// O_NOFOLLOW.
pub(super) struct Scratch {
    pub(super) path: PathBuf,
    dir: OwnedFd,
}

impl Scratch {
    /// The check's directory under `/tmp`, named by [`scratch_name`], so a
    /// local user who makes names under `/tmp` first cannot make every
    /// name apply tries taken.
    pub(super) fn system() -> Result<Scratch, String> {
        Scratch::new(
            Path::new("/tmp"),
            &mut scratch_name,
            rustix::process::geteuid().as_raw(),
        )
    }

    /// A new directory `vtium-config-apply-NAME` under `base`, each NAME
    /// taken from `names`, held only when it belongs to the uid `owner`; a
    /// name already taken, by anyone, is never reused, and the next name is
    /// tried. When `names` cannot give a name, nothing is made.
    pub(super) fn new(
        base: &Path,
        names: &mut dyn FnMut() -> io::Result<String>,
        owner: u32,
    ) -> Result<Scratch, String> {
        use std::os::unix::fs::DirBuilderExt;
        for _ in 0..100u32 {
            let name = names().map_err(|e| format!("{}: {e}", base.display()))?;
            let path = base.join(format!("{SCRATCH_PREFIX}{name}"));
            match std::fs::DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(format!("{}: {e}", path.display())),
            }
            // From here the directory is this process's, and `Drop` removes
            // it. One this process makes but cannot hold is removed here;
            // remove_dir takes only an empty directory and follows no link.
            // A panic, which aborts a release build, a Ctrl-C or a kill
            // leaves it behind, empty or holding the copies, at mode 0700,
            // where no other user can read it, and the system empties
            // `/tmp` and `/run` at boot, and the user's runtime folder when
            // the user's last session ends.
            return match Scratch::hold(&path, owner) {
                Ok(dir) => Ok(Scratch { path, dir }),
                Err(why) => {
                    let _ = std::fs::remove_dir(&path);
                    Err(why)
                }
            };
        }
        Err(words::no_free_check_directory(base.display()))
    }

    /// The directory at `path` opened, when it is a directory that belongs
    /// to `owner` and no one else can read or write.
    fn hold(path: &Path, owner: u32) -> Result<OwnedFd, String> {
        let dir = rustix::fs::open(
            path,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(|e| format!("{}: {e}", path.display()))?;
        let stat = rustix::fs::fstat(&dir).map_err(|e| format!("{}: {e}", path.display()))?;
        if stat.st_uid != owner || stat.st_mode & 0o077 != 0 {
            return Err(words::not_made_here(path.display()));
        }
        Ok(dir)
    }

    /// Lets the font helper, which runs as `nobody` when this process is
    /// root, read the copy `name`: the copy becomes mode 0644, and the
    /// directory 0711, so other users can pass through it to a name they
    /// know but cannot list it. No one but this process can write either.
    pub(super) fn share(&self, name: &str) -> Result<(), String> {
        rustix::fs::chmodat(
            &self.dir,
            name,
            Mode::from_raw_mode(0o644),
            rustix::fs::AtFlags::empty(),
        )
        .map_err(|e| format!("{name}: {e}"))?;
        rustix::fs::fchmod(&self.dir, Mode::from_raw_mode(0o711))
            .map_err(|e| format!("{}: {e}", self.path.display()))
    }

    /// Writes `bytes` as the new file `name` in the directory, mode 0600.
    pub(super) fn copy(&self, name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
        self.copy_with(name, bytes, 0o600)
    }

    /// [`Scratch::copy`] with the permission bits `mode`. A copy of
    /// vtium.conf has the mode the file has once the install is done,
    /// because the console's check judges from the copy's own mode whether
    /// vtium's drawing process, which runs as an account of its own, could
    /// read the file; a copy of mode 0600 was a false error on every
    /// draft. The directory is mode 0700, so no other account can enter it
    /// and a copy's mode lets no one else read it.
    pub(super) fn copy_with(&self, name: &str, bytes: &[u8], mode: u32) -> io::Result<PathBuf> {
        // the umask may clear bits of the mode asked for, so the copy's
        // mode is set again through the descriptor
        let mode = Mode::from_raw_mode(mode & 0o777);
        let fd = rustix::fs::openat(
            &self.dir,
            name,
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            mode,
        )?;
        rustix::fs::fchmod(&fd, mode)?;
        File::from(fd).write_all(bytes)?;
        Ok(self.path.join(name))
    }

    /// [`Scratch::copy`], with a failure named by the file `name`.
    pub(super) fn write(&self, name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
        self.copy(name, bytes).map_err(|e| format!("{name}: {e}"))
    }
}

/// The start of the name of each directory for the check's copies.
const SCRATCH_PREFIX: &str = "vtium-config-apply-";

/// A name for the check's directory that no other user can tell in
/// advance: 16 hex digits of 8 bytes that getrandom(2) reads from the
/// kernel's random source, so each name is drawn on its own, and names
/// drawn in one thread, or in several at once, share nothing but chance.
///
/// The name does not come from std's `RandomState`. std reads its keys
/// from the kernel once for each thread, and each later `RandomState` on
/// that thread adds one to the first key, so the names one thread hashed
/// were one hash of one input under keys a count apart. std promises
/// neither that hash nor those keys, so nothing it promises kept such
/// names apart.
pub(super) fn scratch_name() -> io::Result<String> {
    let mut bytes = [0u8; 8];
    let mut filled = 0;
    // getrandom(2) gives fewer bytes than asked, or EINTR, only when a
    // signal comes while it waits for the kernel's random source to be
    // ready, early in boot; the rest is then read again.
    while let Some(rest) = bytes.get_mut(filled..).filter(|rest| !rest.is_empty()) {
        match rustix::rand::getrandom(rest, rustix::rand::GetRandomFlags::empty()) {
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(n) => filled += n,
            Err(rustix::io::Errno::INTR) => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(format!("{:016x}", u64::from_ne_bytes(bytes)))
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}
