//! A font of the person's own installed as a system font: the names such
//! a font may have, the folders whose fonts are system fonts already, the
//! font read and written into a draft, and, in `apply`, the font helper's
//! check of the bytes and their write into the system fonts folder.
//!
//! References:
//! - ADR-1205 D5: the system font's draft, its folder, and the trust check after the write.

use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use rustix::fs::{Mode, OFlags};

use crate::specimen::Helper;

use super::held::Scratch;
use super::manifest::{MANIFEST, SYSTEM_FONT, new_dir};
use super::words;
use super::{Staged, Targets, hash};

/// Whether `name` may name a font file that "install as a system font"
/// writes, as [`font_name_refusal`] judges it.
pub fn valid_font_name(name: &str) -> bool {
    font_name_refusal(name).is_none()
}

/// Why `name` may not name a font file that "install as a system font"
/// writes, or `None` when it may: a file's name of at most 255 bytes,
/// with no control character, not hidden behind a leading `.`, and with
/// the extension of a font file vtium reads.
pub fn font_name_refusal(name: &str) -> Option<&'static str> {
    if name.is_empty() || name.contains('/') || name == "." || name == ".." {
        return Some(words::NOT_A_FILE_NAME);
    }
    if name.len() > 255 {
        return Some(words::NAME_TOO_LONG);
    }
    if name.starts_with('.') {
        return Some(words::NAME_HIDDEN);
    }
    if name.chars().any(char::is_control) {
        return Some(words::NAME_CONTROL);
    }
    if !crate::discover::is_font_file(Path::new(name)) {
        return Some(words::NAME_NOT_A_FONT);
    }
    None
}

/// The packages' fonts folder, which "install as a system font" never
/// takes a font from: `/usr/share/fonts` for the system's directories,
/// and `package-fonts` in the configuration directory for any other, such
/// as a test's.
pub fn package_fonts(targets: &Targets) -> PathBuf {
    if targets.is_system() {
        PathBuf::from(crate::discover::PACKAGE_FONTS)
    } else {
        targets.configdir.join("package-fonts")
    }
}

/// Who installed the fonts of a folder whose fonts are system fonts
/// already.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Installer {
    /// A package, in the packages' fonts folder.
    Package,
    /// vtium, in its own fonts folder.
    Vtium,
    /// kbd, in its console-font folders.
    Kbd,
}

/// The folders whose fonts are system fonts already, which "install as a
/// system font" never takes a font from, each with who installed a font
/// there. These are the packages' fonts folder, vtium's
/// own fonts folder, and kbd's console-font folders, for the system's
/// directories. For any other they are `package-fonts`, `vtium-fonts` and
/// `console-fonts` in the configuration directory, such as a test's.
pub fn owned_font_folders(targets: &Targets) -> Vec<(PathBuf, Installer)> {
    let mut folders = vec![(package_fonts(targets), Installer::Package)];
    let vtium = Installer::Vtium;
    let kbd = Installer::Kbd;
    if targets.is_system() {
        folders.push((PathBuf::from(vtium_settings::batch::PACKAGE_FONTS), vtium));
        folders.extend(
            vtium_settings::batch::CONSOLE_FONT_FOLDERS
                .iter()
                .map(|f| (PathBuf::from(f), kbd)),
        );
    } else {
        folders.push((targets.configdir.join("vtium-fonts"), vtium));
        folders.push((targets.configdir.join("console-fonts"), kbd));
    }
    folders
}

/// The folder "install as a system font" copies a font into: fontconfig's
/// folder for the administrator's fonts, `/usr/local/share/fonts`, for the
/// system's directories, and `local-fonts` in the configuration
/// directory for any other, such as a test's. It is never
/// `/usr/share/fonts`, which the packages own.
///
/// References:
/// - ADR-1205 D5: the install step copies into `/usr/local/share/fonts`
///   and never into `/usr/share/fonts`.
pub fn local_fonts(targets: &Targets) -> PathBuf {
    if targets.is_system() {
        PathBuf::from(crate::discover::LOCAL_FONTS)
    } else {
        targets.configdir.join("local-fonts")
    }
}

/// A font to install as a system font: the file the person chose, its
/// bytes as vtium-config read them, and the file of the same name in the
/// folder it goes to, when there is one.
///
/// References:
/// - ADR-1205 D5: the install step copies one font file into
///   `/usr/local/share/fonts` through the privileged step, on its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemFont {
    /// The font file the person chose.
    pub source: PathBuf,
    /// Where the install writes it: [`local_fonts`] and the file's name.
    pub target: PathBuf,
    pub bytes: Vec<u8>,
    /// The bytes of the file already at `target`, when there is one.
    pub installed: Option<Vec<u8>>,
}

/// What installing a [`SystemFont`] does to the folder it goes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// No file of its name is there, so the install adds it.
    New,
    /// A file of its name holds the same bytes, so the font is already
    /// installed and nothing needs doing.
    Identical,
    /// A file of its name holds other bytes, which the install replaces
    /// only when the person says so.
    Replaces,
}

impl SystemFont {
    /// The font file at `source` as a font for `targets`' system fonts
    /// folder. `Err` says why it cannot be: the file cannot be read, is
    /// not a regular file, is larger than an outline font may be, has a
    /// name a system font may not have, or is a font that a package, vtium
    /// or kbd installed, which is a system font already
    /// ([`owned_font_folders`]). The file at the target is read
    /// too, so [`SystemFont::placement`] can compare the two.
    pub fn read(source: &Path, targets: &Targets) -> Result<SystemFont, String> {
        let limit = crate::outline::OUTLINE_BYTES_MAX;
        let name = source
            .file_name()
            .ok_or_else(|| format!("{}: {}", source.display(), words::NOT_A_FILE_NAME))?
            .to_str()
            .ok_or_else(|| words::name_not_utf8(source.display()))?;
        if let Some(why) = font_name_refusal(name) {
            return Err(format!("{}: {why}", source.display()));
        }
        // a link to a package's font is the package's font too
        let real = std::fs::canonicalize(source).unwrap_or_else(|_| source.to_path_buf());
        for (folder, who) in owned_font_folders(targets) {
            let folder_real = std::fs::canonicalize(&folder).unwrap_or(folder.clone());
            if real.starts_with(&folder_real) || source.starts_with(&folder) {
                return Err(words::system_font_already(
                    source.display(),
                    who,
                    folder.display(),
                ));
            }
        }
        let target = local_fonts(targets).join(name);
        let bytes =
            read_regular(source, limit)?.ok_or_else(|| words::no_such_file(source.display()))?;
        let installed = read_regular(&target, limit)?;
        Ok(SystemFont {
            source: source.to_path_buf(),
            target,
            bytes,
            installed,
        })
    }

    /// What the install does: adds the font, finds it already installed,
    /// or replaces another file of its name.
    pub fn placement(&self) -> Placement {
        match &self.installed {
            None => Placement::New,
            Some(old) if *old == self.bytes => Placement::Identical,
            Some(_) => Placement::Replaces,
        }
    }

    /// Where the draft `draft`, written by [`SystemFont::write_draft`],
    /// holds its copy of the font.
    pub fn draft_copy(&self, draft: &Path) -> PathBuf {
        let name = self.target.file_name().unwrap_or_default();
        draft.join(SYSTEM_FONT).join(name)
    }

    /// Writes the font as a new draft under `root`, a draft that holds this
    /// font and nothing else, and returns the draft's directory. The draft
    /// names the installed file it replaces by its hash, so `apply` refuses
    /// it if that file changes before the install.
    pub fn write_draft(&self, root: &Path) -> io::Result<PathBuf> {
        std::fs::create_dir_all(root)?;
        let dir = new_dir(root)?;
        std::fs::create_dir(dir.join(SYSTEM_FONT))?;
        let line = self.write_into(&dir)?;
        std::fs::write(dir.join(MANIFEST), line)?;
        Ok(dir)
    }

    /// Writes the font into the folder `system-font/` of the draft `dir`,
    /// which exists, and returns the draft's manifest line for it. The line
    /// names the installed file it replaces by its hash, so `apply`
    /// refuses the draft if that file changes before the install.
    pub(super) fn write_into(&self, dir: &Path) -> io::Result<String> {
        let name = self
            .target
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, words::NO_FONT_FILE_NAME))?;
        std::fs::write(dir.join(SYSTEM_FONT).join(name), &self.bytes)?;
        let was = self
            .installed
            .as_deref()
            .map_or_else(|| "new".to_owned(), hash);
        Ok(format!("write\t{SYSTEM_FONT}/{name}\t{was}\n"))
    }
}

/// The regular file at `path`, at most `limit` bytes, or `None` when
/// nothing is there. A link is followed, since the person reads their own
/// files; anything but a regular file is refused. The file is opened
/// without blocking, so a FIFO named like a font is refused at once
/// rather than waited on.
fn read_regular(path: &Path, limit: u64) -> Result<Option<Vec<u8>>, String> {
    match std::fs::metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
        Ok(meta) if !meta.is_file() => {
            return Err(words::not_regular(path.display()));
        }
        Ok(_) => {}
    }
    let file =
        crate::sources::open_regular(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut bytes = Vec::new();
    file.take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > limit {
        return Err(words::font_too_large(path.display(), limit));
    }
    Ok(Some(bytes))
}

/// Writes a font that a draft installs as a system font: the system fonts
/// folder made when it is missing, with each folder made given mode 0755
/// whatever the umask says, then the font in one rename,
/// mode 0644, owned by the user `apply` runs as, root through sudo. The
/// font is then checked against the trust rule, so the person learns at
/// once whether vtium can activate it. A file the font replaces waits
/// beside it as `NAME.bak` until the check: once the font passes, the
/// copy goes, because fontconfig would read a kept copy as one more font,
/// and when the font fails, the copy goes back in its place, so a failed
/// check costs no font that was installed. A new font that fails the
/// check stays installed, since no font was there to put back. Prints `wrote PATH`, or `failed PATH`
/// with the reason, and `untrusted PATH` with the reason when the font
/// fails the rule; both set `failed`, so no file after it is written.
/// With `failed` set already, it writes nothing and prints `not written
/// PATH`.
///
/// References:
/// - ADR-1205 D5: the copy is root's with mode 0644, and vtium-config
///   checks it against D4's rule afterwards.
pub(super) fn install_system_font(font: &Staged, failed: &mut bool, out: &mut dyn Write) {
    let path = &font.target;
    if *failed {
        let _ = writeln!(out, "{}", words::not_written(path.display()));
        return;
    }
    let mut bak = path.clone().into_os_string();
    bak.push(".bak");
    let bak = PathBuf::from(bak);
    let written = (|| {
        if let Some(folder) = path.parent() {
            make_readable_folders(folder)?;
        }
        let replaces = path.exists();
        vtium_settings::install_file(path, font.bytes.as_deref().unwrap_or_default(), 0o644)?;
        Ok::<bool, io::Error>(replaces)
    })();
    let replaces = match written {
        Ok(replaces) => replaces,
        Err(e) => {
            let _ = writeln!(out, "failed\t{}\t{e}", path.display());
            *failed = true;
            return;
        }
    };
    let _ = writeln!(out, "wrote\t{}", path.display());
    let trusted = crate::batch::trusted(path, rustix::process::geteuid().as_raw());
    let settled = match (&trusted, replaces) {
        (_, false) => Ok(()),
        (Ok(()), true) => std::fs::remove_file(&bak),
        (Err(_), true) => std::fs::rename(&bak, path),
    };
    if let Err(why) = trusted {
        let _ = writeln!(out, "untrusted\t{}\t{why}", path.display());
        *failed = true;
    }
    if let Err(e) = settled {
        let _ = writeln!(out, "failed\t{}\t{e}", bak.display());
        *failed = true;
    }
}

/// Checks the font a draft installs as a system font, the draft's file
/// `name` holding `bytes`, with the font helper, which reads fonts in its
/// sandbox, as the console reads them. The helper reads a copy root made
/// of the bytes `apply` read, named `font` as in the draft, so the file
/// the helper judges is the file that is installed. As root, `apply` runs
/// the helper as `nobody`, as the console does. `Err` says why the font is
/// refused: the helper has no description of the file, gave none, or
/// found no character the file maps to a glyph.
///
/// The user's own check before the draft was made proves nothing here.
/// The user owns the draft and can change its copy after that check, and
/// a sudo rule may let a user run `apply` alone. Root then writes the
/// file into a folder that every user's fontconfig reads, as a font that
/// passes vtium's trust rule, so `apply` judges the bytes it writes.
///
/// References:
/// - ADR-1200 D15: the font helper never runs as root, and the console runs it as `nobody`.
/// - ADR-1205 D5: the install step copies one font file into `/usr/local/share/fonts`.
pub(super) fn described(
    helper: &Helper,
    name: &str,
    font: &str,
    bytes: &[u8],
) -> Result<(), String> {
    use crate::discover::Described;
    let account = if rustix::process::geteuid().is_root() {
        let passwd = std::fs::read_to_string("/etc/passwd")
            .map_err(|e| words::passwd_unreadable(name, e))?;
        Some(nobody(&passwd).ok_or_else(|| words::no_nobody(name))?)
    } else {
        None
    };
    let scratch = Scratch::system()?;
    let copy = scratch.write(font, bytes)?;
    scratch.share(font)?;
    let said = crate::discover::describe_as(helper, account, &[copy]);
    drop(scratch);
    // a file that starts like an OpenType font, and holds nothing else of
    // one, reads as a face that maps no character
    match said.first() {
        Some(Described::Font(d)) if d.faces.iter().any(|f| f.codepoints > 0) => Ok(()),
        Some(Described::Font(_)) => Err(words::not_a_font(name, words::MAPS_NOTHING)),
        Some(Described::NotAFont(why)) => Err(words::not_a_font(name, why)),
        Some(Described::Unknown(why)) => Err(words::not_described_why(name, why)),
        None => Err(words::not_described(name)),
    }
}

/// The uid and gid of the user `nobody` in `passwd`, the text of
/// `/etc/passwd`, which the font helper runs as when `apply` runs as root.
/// A `nobody` with uid or gid 0 is no account to drop to, so it counts as
/// missing.
pub(super) fn nobody(passwd: &str) -> Option<(u32, u32)> {
    passwd.lines().find_map(|line| {
        let mut fields = line.split(':');
        (fields.next() == Some("nobody")).then_some(())?;
        let _password = fields.next()?;
        let uid = fields.next()?.parse().ok()?;
        let gid = fields.next()?.parse().ok()?;
        (uid != 0 && gid != 0).then_some((uid, gid))
    })
}

/// Makes `folder` and each missing folder above it, each with mode 0755.
/// `sudo` keeps the person's umask, and a umask of 077 would leave a new
/// folder readable by root alone, so neither the font helper, which
/// never runs as root, nor another user's fontconfig could read the font.
/// Each folder is opened without following a link and its mode set on
/// that descriptor, so the mode lands on the folder just made.
fn make_readable_folders(folder: &Path) -> io::Result<()> {
    let mut missing = Vec::new();
    let mut at = folder;
    while !at.is_dir() {
        missing.push(at);
        match at.parent() {
            Some(up) => at = up,
            None => break,
        }
    }
    for dir in missing.into_iter().rev() {
        match std::fs::create_dir(dir) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
        let fd = rustix::fs::open(
            dir,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )?;
        rustix::fs::fchmod(&fd, Mode::from_raw_mode(0o755))?;
    }
    Ok(())
}
