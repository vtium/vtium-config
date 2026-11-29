//! Saving: the draft a user's save becomes, and `apply DIR`, the
//! privileged step that checks a draft and installs it.
//!
//! A draft is a directory the user owns, under `$XDG_STATE_HOME/vtium/drafts`.
//! It holds the whole edited `vtium.conf`, each frit to write under
//! `fonts/`, each color scheme to write under `palettes/`
//! ([`crate::schemes::install`]), and the whole edited `batch.conf`, the
//! list of the active resources ([`crate::batch`]). Each font of the
//! person's own that the draft installs as a system font is the file
//! `system-font/NAME`, beside the draft's other files or alone.
//! `MANIFEST` lists the files, one line a file, tab-separated: `write` or
//! `remove`, the file's name in the draft, and the SHA-256 of the installed
//! file it replaces as it was when the draft was made, or `new`. A last
//! line, `accept` and `no-complete-route`, records that the person
//! confirmed a vtium.conf that wires no complete route, or ran `install
//! --force`. A line `after` and `enable` or `restart` records the
//! person's answer to Save's question in the TUI: once every file is
//! written, `apply` enables vtium on each VT a head names, and after a yes
//! starts and restarts it there ([`crate::vts::after_apply`]).
//!
//! `apply` runs as root through `sudo vtium-config apply DIR`, and takes
//! no option that names a path or a program (`crate::cli::root_refusal`).
//! So it writes only these files: `/etc/vtium/vtium.conf`; the batch file
//! vtium reads; the frits, in the frits' directory that the installed
//! vtium.conf names in `font-frits`, else the one the build names, read as
//! the console reads it ([`crate::switch::frits_dir`]); the color schemes,
//! in the administrator's palette folder ([`crate::schemes::folder`]),
//! which it makes with mode 0755 when it is missing; and one font file
//! in `/usr/local/share/fonts`, a folder it creates with mode 0755 when it
//! is missing. It checks vtium.conf with the console the build names,
//! [`VTIUM`], and reads fonts only through the font helper, which runs as
//! `nobody` when `apply` runs as root. `apply`:
//!
//! 1. reads the draft without following a link, takes only regular files
//!    with names it knows, and bounds each file's size, since root is
//!    reading a directory the user owns;
//! 2. refuses the draft, writing nothing, when a file it replaces has
//!    changed since the draft was made, naming the file. When the draft
//!    writes or removes a frit, `apply` first checks the frits' directory
//!    with the walk the console reads a frit through, and holds it open
//!    (`FritsDir`). It then reads each installed frit through that
//!    descriptor, only as a regular file and never through a link;
//! 3. checks every file before it writes any: each frit with the helper's
//!    frit reader, strictly; each color scheme with vtium's own palette
//!    reader, strictly, and each scheme it removes against the vtium.conf
//!    it leaves; the batch file with vtium's own reader, every
//!    line that the installed batch file does not already hold, and each
//!    resource it activates against the trust rule, as the user `apply`
//!    runs as; the edited vtium.conf, both its parts in one run, with the
//!    console's own `vtium check-config`, or the installed vtium.conf when
//!    the draft changes font sets and holds no vtium.conf, so the verdict
//!    before writing is the verdict at the next start, with the frits the
//!    draft writes and removes counted as installed and removed, each frit
//!    read from a copy in a private folder under `/run`, or under the
//!    user's runtime folder when `apply` runs as a user (`frit_copies`);
//!    and a system font with the font helper, which must describe a copy
//!    root made of the font's bytes ([`SystemFont`]). A draft that holds
//!    only system fonts runs no `check-config`, and the batch file's check
//!    counts each system font the draft writes as there;
//! 4. writes the system fonts, then the color schemes, then the frits,
//!    then the batch file, then
//!    vtium.conf, so the batch file never activates a scheme and
//!    vtium.conf never names a frit or a resource that is not yet there,
//!    and removes frits and then schemes last. Each file goes in through
//!    [`vtium_settings::install_file`], in one rename, mode 0644, with the
//!    old one kept as `NAME.bak`. A frit goes in the same way, but through
//!    the descriptor step 2 holds on the frits' directory, and a color
//!    scheme through the one it holds on the palette folder, with
//!    [`vtium_settings::install_file_at`]. A system font is written the same way,
//!    but the file it replaces is not kept, because fontconfig would read
//!    the copy as one more font;
//! 5. prints one line a file, `wrote PATH`, `removed PATH`, `failed PATH`
//!    with the reason, or `not written PATH` after a failure, and exits 0
//!    when it wrote them all. After it writes a system font, it checks the
//!    font against the trust rule and prints `untrusted PATH` with the
//!    reason when it fails, writes none of the files after it, and exits
//!    1;
//! 6. for the system's directories, when the manifest records Save's
//!    answer and it wrote vtium.conf, a frit or a color scheme, takes the
//!    step on the VTs that answer chose, with the console the build names,
//!    and prints what became of it in lines `crate::vts` reads back.
//!
//! The draft stays after `apply`, so a user can run it again.
//!
//! References:
//! - ADR-1201 D5: the draft a save becomes, and `apply` as the privileged step.
//! - ADR-1205 D5: the system font's draft, its folder, and the trust check after the write.
//! - ADR-1205 D5, its note of 2026-11-28: a system font travels with the draft that activates it.
//! - ADR-1403 D3: the console's own check judges vtium.conf before `apply` writes it.
//! - ADR-1403 D8: the manifest line that accepts a vtium.conf with no complete route.
//! - ADR-1403 D8, its note of 2026-11-28 on Save's last screen: the manifest line that records whether to restart vtium, and the step `apply` takes on the VTs as root.

use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use rustix::fs::{FileType, Mode, OFlags};
use vtium_font::{Sha256, sha256_hex};

use crate::draft::{Accepts, After, Plan};
use crate::drafts::Verdict;
use crate::frit::{FRIT_BYTES_MAX, Frit, valid_name};
use crate::places::CONF_MAX;
use crate::schemes::install as schemes;
use crate::specimen::Helper;

/// What `apply` says of a file that changed after the draft was made.
/// `install` finds these words in `apply`'s output to choose its exit code.
pub const CHANGED: &str = "changed after the draft was made";

/// Runs an argv with the terminal given back for a password, and says
/// whether it succeeded, with what it printed.
pub type Runner<'a> = &'a mut dyn FnMut(&[OsString]) -> io::Result<(bool, String)>;

/// Asks the person a yes-or-no question: writes it to the writer it is
/// given, reads the answer, and says whether it is yes.
pub type Ask<'a> = &'a mut dyn FnMut(&mut dyn Write, &str) -> bool;

/// The draft's list of files.
pub const MANIFEST: &str = "MANIFEST";

/// Why a change that moves the frits' directory and also writes or
/// removes a frit is refused, by the TUI's save and by `apply`.
pub const FRITS_MOVE_FIRST: &str = "this install changes font-frits and also adds, replaces or removes font sets, which would go to the old directory. Install the font-frits change first, then change the font sets.";

/// The manifest line's words that accept a vtium.conf that wires no
/// complete route (ADR-1403 D8).
const ACCEPT_NO_ROUTE: &str = "accept\tno-complete-route";

/// The manifest line's words that accept every problem the check reports,
/// after Save anyway (ADR-1403 D8, its note of 2026-11-28).
const ACCEPT_PROBLEMS: &str = "accept\tproblems";

/// The manifest line's words for Save's no: enable vtium on the VTs the
/// heads name, and start and restart nothing.
const AFTER_ENABLE: &str = "after\tenable";

/// The manifest line's words for Save's yes: enable vtium on the VTs the
/// heads name, then start and restart it.
const AFTER_RESTART: &str = "after\trestart";

/// What `apply` prints when it installs a vtium.conf that wires no
/// complete route, because the person confirmed it.
pub const ACCEPTED_NO_ROUTE: &str =
    "The draft's vtium.conf has no complete path. It is installed because you confirmed it.";

/// What `apply` prints when it installs a configuration that `vtium
/// check-config` refuses, because the person chose Save anyway.
pub const ACCEPTED_PROBLEMS: &str = "vtium check-config refuses the draft's configuration. It is installed because you chose to save it anyway.";

/// The most bytes of the manifest.
const MANIFEST_MAX: u64 = 64 * 1024;

/// The console binary `apply` checks configuration files with, set at
/// build time with `VTIUM_PROGRAM`.
pub const VTIUM: &str = match option_env!("VTIUM_PROGRAM") {
    Some(p) => p,
    None => "/usr/bin/vtium",
};

/// Where a draft installs, and the console that checks it: the options
/// `--configdir`, `--frits` and `--vtium` name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Targets {
    pub configdir: PathBuf,
    /// The frits' directory, or why there is none, in which case a draft
    /// that writes or removes a frit is refused and any other installs.
    pub frits: crate::switch::Frits,
    pub vtium: OsString,
}

impl Targets {
    /// The options that name these targets, as `apply` takes them: with no
    /// frits' directory, no `--frits`, so `apply` finds the same reason.
    pub fn options(&self) -> Vec<OsString> {
        let mut options = vec!["--configdir".into(), self.configdir.clone().into()];
        if let Ok(frits) = &self.frits {
            options.extend(["--frits".into(), frits.clone().into()]);
        }
        options.extend(["--vtium".into(), self.vtium.clone()]);
        options
    }
}

/// One file of a draft.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Entry {
    /// A file to write: its name in the draft, and the hash of the
    /// installed file it replaces, `None` for a new file.
    Write { name: String, was: Option<String> },
    /// A frit or a color scheme to remove, by its name in the draft, and
    /// its hash.
    Remove { name: String, was: String },
    /// What the person accepts from the check: a vtium.conf that wires
    /// no complete route, or every problem.
    Accept(Accepts),
    /// What the person chose for the VTs once the files are written.
    After(After),
}

fn hash(bytes: &[u8]) -> String {
    sha256_hex(&Sha256::digest(bytes))
}

/// The draft's name for the batch file.
const BATCH: &str = "batch.conf";

/// The folder in a draft that holds a font to install as a system font.
const SYSTEM_FONT: &str = "system-font";

/// Whether `name` is a name a draft may hold: `vtium.conf`, `batch.conf`,
/// `fonts/NAME.vtfrit` for a frit's name, `palettes/NAME.palette` for a
/// color scheme's name, or `system-font/NAME` for a font file's name.
fn known(name: &str) -> bool {
    name == "vtium.conf"
        || name == BATCH
        || name
            .strip_prefix("fonts/")
            .and_then(|n| n.strip_suffix(".vtfrit"))
            .is_some_and(valid_name)
        || schemes::draft_name(name).is_some()
        || system_font_name(name).is_some()
}

/// Whether the draft's file `name` is a file the draft may remove: a frit
/// or a color scheme.
fn removable(name: &str) -> bool {
    name.starts_with("fonts/") || schemes::draft_name(name).is_some()
}

/// The font file's name in the draft's name `system-font/NAME`, when NAME
/// is one a system font may have ([`font_name_refusal`]).
fn system_font_name(name: &str) -> Option<&str> {
    name.strip_prefix(SYSTEM_FONT)
        .and_then(|n| n.strip_prefix('/'))
        .filter(|n| valid_font_name(n))
}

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
        return Some("this is not the name of a file.");
    }
    if name.len() > 255 {
        return Some("this file's name is longer than 255 bytes, the most a file's name may hold.");
    }
    if name.starts_with('.') {
        return Some(
            "this file's name starts with a dot, which hides a file. Rename the file so that its name starts with another character.",
        );
    }
    if name.chars().any(char::is_control) {
        return Some("this file's name holds a control character. Rename the file without it.");
    }
    if !crate::discover::is_font_file(Path::new(name)) {
        return Some(
            "this file's name does not end like a font file's. vtium-config installs a file whose name ends in .ttf, .otf, .ttc, .otc, .otb or .hex. A PSF or BDF font's name ends in .psf, .psfu or .bdf, which may be followed by .gz, .bz2, .xz or .zst.",
        );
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

/// The folders whose fonts are system fonts already, which "install as a
/// system font" never takes a font from, each with the words that say who
/// installed a font there. These are the packages' fonts folder, vtium's
/// own fonts folder, and kbd's console-font folders, for the system's
/// directories. For any other they are `package-fonts`, `vtium-fonts` and
/// `console-fonts` in the configuration directory, such as a test's.
pub fn owned_font_folders(targets: &Targets) -> Vec<(PathBuf, &'static str)> {
    let mut folders = vec![(package_fonts(targets), "a package installed this font in ")];
    let vtium = "vtium installed this font in ";
    let kbd = "kbd installed this console font in ";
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

/// The installed path the draft's file `name` replaces, or why a frit
/// has none: there is no frits' directory.
fn target(targets: &Targets, name: &str) -> Result<PathBuf, String> {
    if name == BATCH {
        return Ok(crate::batch::batch_file(targets));
    }
    if let Some(font) = system_font_name(name) {
        return Ok(local_fonts(targets).join(font));
    }
    if let Some(scheme) = schemes::draft_name(name) {
        return Ok(crate::schemes::file(
            &crate::schemes::folder(targets),
            scheme,
        ));
    }
    match name.strip_prefix("fonts/") {
        Some(frit) => targets
            .frits
            .as_ref()
            .map(|dir| dir.join(frit))
            .map_err(Clone::clone),
        None => Ok(targets.configdir.join(name)),
    }
}

/// The draft's name for the installed file `path`, when it is one a draft
/// holds.
fn name_for(targets: &Targets, path: &Path) -> Option<String> {
    if path == crate::batch::batch_file(targets) {
        return Some(BATCH.to_owned());
    }
    if path.parent() == Some(crate::schemes::folder(targets).as_path()) {
        return schemes::name_for(path.file_name()?.to_str()?);
    }
    if path.parent() == Some(targets.configdir.as_path()) {
        let name = path.file_name()?.to_str()?;
        return (name == "vtium.conf").then(|| name.to_owned());
    }
    if targets
        .frits
        .as_ref()
        .is_ok_and(|dir| path.parent() == Some(dir.as_path()))
    {
        let name = format!("fonts/{}", path.file_name()?.to_str()?);
        return known(&name).then_some(name);
    }
    None
}

/// Writes `plan` as a new draft under `root`, and returns the draft's
/// directory.
pub fn write_draft(root: &Path, plan: &Plan, targets: &Targets) -> io::Result<PathBuf> {
    std::fs::create_dir_all(root)?;
    let dir = new_dir(root)?;
    std::fs::create_dir(dir.join("fonts"))?;
    std::fs::create_dir(dir.join(schemes::DRAFT_FOLDER))?;
    let mut manifest = String::new();
    if !plan.system_fonts.is_empty() {
        std::fs::create_dir(dir.join(SYSTEM_FONT))?;
    }
    for font in &plan.system_fonts {
        manifest.push_str(&font.write_into(&dir)?);
    }
    for file in &plan.files {
        let name = name_for(targets, &file.path).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{} is not a file a draft can contain", file.path.display()),
            )
        })?;
        std::fs::write(dir.join(&name), &file.new)?;
        let was = file
            .old
            .as_deref()
            .map_or_else(|| "new".to_owned(), |old| hash(old.as_bytes()));
        manifest.push_str(&format!("write\t{name}\t{was}\n"));
    }
    for removal in &plan.removals {
        let name = name_for(targets, &removal.path)
            .filter(|n| removable(n))
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!(
                        "{} is not a font set or a color scheme a draft can remove",
                        removal.path.display()
                    ),
                )
            })?;
        let was = hash(&removal.old);
        manifest.push_str(&format!("remove\t{name}\t{was}\n"));
    }
    match plan.accepts {
        Accepts::Nothing => {}
        Accepts::NoRoute => {
            manifest.push_str(ACCEPT_NO_ROUTE);
            manifest.push('\n');
        }
        Accepts::Problems => {
            manifest.push_str(ACCEPT_PROBLEMS);
            manifest.push('\n');
        }
    }
    match plan.after {
        After::Caller => {}
        After::Enable => {
            manifest.push_str(AFTER_ENABLE);
            manifest.push('\n');
        }
        After::Restart => {
            manifest.push_str(AFTER_RESTART);
            manifest.push('\n');
        }
    }
    std::fs::write(dir.join(MANIFEST), manifest)?;
    Ok(dir)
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
            .ok_or_else(|| format!("{}: this is not the name of a file.", source.display()))?
            .to_str()
            .ok_or_else(|| {
                format!(
                    "{}: this file's name is not UTF-8 text. Rename the file.",
                    source.display()
                )
            })?;
        if let Some(why) = font_name_refusal(name) {
            return Err(format!("{}: {why}", source.display()));
        }
        // a link to a package's font is the package's font too
        let real = std::fs::canonicalize(source).unwrap_or_else(|_| source.to_path_buf());
        for (folder, who) in owned_font_folders(targets) {
            let folder_real = std::fs::canonicalize(&folder).unwrap_or(folder.clone());
            if real.starts_with(&folder_real) || source.starts_with(&folder) {
                return Err(format!(
                    "{}: {who}{}, so it is a system font already. Installing it again would only make a duplicate.",
                    source.display(),
                    folder.display()
                ));
            }
        }
        let target = local_fonts(targets).join(name);
        let bytes = read_regular(source, limit)?
            .ok_or_else(|| format!("{}: there is no such file", source.display()))?;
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
    fn write_into(&self, dir: &Path) -> io::Result<String> {
        let name = self
            .target
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no font file name"))?;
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
            return Err(format!("{}: this is not a regular file", path.display()));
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
        return Err(format!(
            "{}: this file is larger than {limit} bytes, the most a font file may hold",
            path.display()
        ));
    }
    Ok(Some(bytes))
}

/// A new directory under `root`, named for the time it was made.
fn new_dir(root: &Path) -> io::Result<PathBuf> {
    #[expect(
        clippy::disallowed_methods,
        reason = "a draft's directory is named for the time it was made (ADR-1401 D12)"
    )]
    let now = std::time::SystemTime::now();
    let secs = now
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let pid = std::process::id();
    for n in 0..100u32 {
        let dir = root.join(format!("{secs}-{pid}-{n}"));
        match std::fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "no free draft directory",
    ))
}

/// How a save is installed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    /// The system's directories: `sudo vtium-config apply DIR`, through
    /// the program named.
    Sudo(OsString),
    /// Directories that are not the system's, as a test or a person
    /// trying the tool names them: `apply` run as the user, with the
    /// options that name them. No privilege is offered for them.
    User,
}

impl Targets {
    /// Whether these are the system's directories: the system's
    /// configuration directory and the frits' directory it names, both
    /// together. Only these install through sudo ([`route`]) and into the
    /// system's own folders: the batch file vtium reads and the system
    /// fonts folder. Any other targets, such as a test's or a trial that
    /// names its own frits' directory, install as the user, beside their
    /// own configuration directory, so an install the user runs never
    /// writes into a folder only root may write.
    pub fn is_system(&self) -> bool {
        // the system's frits' directory is read from its vtium.conf, so
        // targets elsewhere are told apart without reading it
        if self.configdir != crate::places::default_configdir() {
            return false;
        }
        let system = Targets::system();
        self.configdir == system.configdir && self.frits == system.frits
    }

    /// The system's directories and console: `/etc/vtium`, the frits'
    /// directory its configuration files name in `font-frits`, else the
    /// one the build names ([`crate::switch::frits_dir`]), and the console
    /// the build names.
    pub fn system() -> Targets {
        let configdir = crate::places::default_configdir();
        Targets {
            frits: crate::switch::frits_dir(&configdir),
            configdir,
            vtium: VTIUM.into(),
        }
    }
}

/// How a save to `targets` is installed, with `sudo` the program that runs
/// a privileged command. The TUI that saves runs as the user (ADR-1201
/// D5). The directories decide: the system's need root to write, and
/// sudo's `apply DIR` takes no option, so it checks with the console it
/// was built with whatever console the user's own check ran.
pub fn route(targets: &Targets, sudo: &OsString) -> Route {
    if targets.is_system() {
        Route::Sudo(sudo.clone())
    } else {
        Route::User
    }
}

/// The argv a save runs, `program` being this binary: `sudo
/// /usr/bin/vtium-config apply DIR` and nothing else for the system's
/// directories, so a sudo rule can name it whole; and the options and
/// `apply DIR` as the user for other directories.
pub fn save_argv(route: &Route, program: &Path, targets: &Targets, draft: &Path) -> Vec<OsString> {
    let mut argv: Vec<OsString> = Vec::new();
    match route {
        Route::Sudo(sudo) => {
            argv.push(sudo.clone());
            argv.push(program.into());
        }
        Route::User => {
            argv.push(program.into());
            argv.extend(targets.options());
        }
    }
    argv.push("apply".into());
    argv.push(draft.into());
    argv
}

/// The owners a draft and its files may have: root, and the user `sudo`
/// ran `apply` for, by `SUDO_UID`, when `apply` runs as root; root and the
/// user `apply` runs as otherwise.
pub fn trusted_owners(euid: u32, sudo_uid: Option<u32>) -> Vec<u32> {
    match (euid, sudo_uid) {
        (0, Some(uid)) if uid != 0 => vec![0, uid],
        (0, _) => vec![0],
        (uid, _) => vec![0, uid],
    }
}

/// The variables the privileged tools set for the user they ran a
/// command for: sudo's, pkexec's and doas's.
const INVOKING_VARS: [&str; 3] = ["SUDO_UID", "PKEXEC_UID", "DOAS_USER"];

/// The user a privileged tool ran `apply` for: `SUDO_UID`, which sudo
/// sets, `PKEXEC_UID`, which pkexec sets, or `DOAS_USER`, the name doas
/// sets, resolved to its uid by `uid_of`. `var` reads the environment.
/// Each is only as trustworthy as the tool that sets it. Each tool sets
/// its own variable alone, so when more than one is set, one was kept
/// from the user's environment or forged, as doas's `keepenv` keeps a
/// `SUDO_UID` the user set, and the reason is returned.
pub fn invoking_user(
    var: impl Fn(&str) -> Option<String>,
    uid_of: impl Fn(&str) -> Option<u32>,
) -> Result<Option<u32>, String> {
    let set: Vec<(&str, String)> = INVOKING_VARS
        .iter()
        .filter_map(|&name| var(name).map(|value| (name, value)))
        .collect();
    match set.as_slice() {
        [] => Ok(None),
        [("DOAS_USER", name)] => Ok(uid_of(name)),
        [(_, uid)] => Ok(uid.parse::<u32>().ok()),
        more => Err(format!(
            "apply refuses to run: {} are all set, but sudo, pkexec and doas each set only their own, so at least one came from your own environment. Run apply through one of them, with the environment it sets.",
            more.iter()
                .map(|(name, _)| *name)
                .collect::<Vec<_>>()
                .join(" and ")
        )),
    }
}

/// The uid of the user named `name`, as the system's user database gives
/// it.
fn uid_of(name: &str) -> Option<u32> {
    nix::unistd::User::from_name(name)
        .ok()
        .flatten()
        .map(|u| u.uid.as_raw())
}

/// The owners of this process's drafts, from its effective uid and, as
/// root, the user a privileged tool ran it for.
fn owners() -> Result<Vec<u32>, String> {
    let euid = rustix::process::geteuid().as_raw();
    let invoking = match euid {
        0 => invoking_user(|k| std::env::var(k).ok(), uid_of)?,
        _ => None,
    };
    Ok(trusted_owners(euid, invoking))
}

/// Whether a file owned by `uid` is one of `owners`'.
pub fn owner_trusted(uid: u32, owners: &[u32]) -> bool {
    owners.contains(&uid)
}

/// Refuses `fd`, named `name` in messages, when its owner is not one of
/// `owners`.
fn owned(fd: &OwnedFd, name: &str, owners: &[u32]) -> Result<rustix::fs::Stat, String> {
    let stat = rustix::fs::fstat(fd).map_err(|e| format!("{name}: {e}"))?;
    if !owner_trusted(stat.st_uid, owners) {
        return Err(format!(
            "{name} belongs to user {}, who is neither root nor the user who made the draft",
            stat.st_uid
        ));
    }
    Ok(stat)
}

/// A file of the draft read whole, at most `max` bytes, from the
/// directory `dir`: never through a symbolic link, only a regular file
/// with no second name, owned by one of `owners`, so that root reads no
/// file the user could not have written.
fn read_at(dir: &OwnedFd, name: &str, max: u64, owners: &[u32]) -> Result<Vec<u8>, String> {
    let fd = rustix::fs::openat(
        dir,
        name,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK,
        Mode::empty(),
    )
    .map_err(|e| format!("{name}: {e} (a draft cannot contain a link)"))?;
    let stat = owned(&fd, name, owners)?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
        return Err(format!("{name} is not a regular file"));
    }
    if stat.st_nlink != 1 {
        return Err(format!(
            "{name} has a hard link, and a draft cannot contain a link"
        ));
    }
    let mut bytes = Vec::new();
    File::from(fd)
        .take(max.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{name}: {e}"))?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > max {
        return Err(format!("{name} is larger than {max} bytes"));
    }
    Ok(bytes)
}

/// The manifest's entries, each line checked.
fn entries(text: &str) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let n = n.saturating_add(1);
        let fields: Vec<&str> = line.split('\t').collect();
        let entry = match fields.as_slice() {
            ["accept", "no-complete-route"] => Entry::Accept(Accepts::NoRoute),
            ["accept", "problems"] => Entry::Accept(Accepts::Problems),
            ["after", "enable"] => Entry::After(After::Enable),
            ["after", "restart"] => Entry::After(After::Restart),
            ["write", name, was] if known(name) => Entry::Write {
                name: (*name).to_owned(),
                was: (*was != "new").then(|| (*was).to_owned()),
            },
            ["remove", name, was] if known(name) && removable(name) => Entry::Remove {
                name: (*name).to_owned(),
                was: (*was).to_owned(),
            },
            _ => {
                return Err(format!("{MANIFEST} line {n} is not a valid draft line"));
            }
        };
        out.push(entry);
    }
    Ok(out)
}

/// The installed file at `path` as it is now: its hash, or `None` when
/// there is none.
fn installed(path: &Path) -> Result<Option<String>, String> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(hash(&bytes))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// A key's name in a message of the console's check, when it reads as
/// one: lowercase letters, digits and `-`, as vtium.conf's keys are.
fn key_in(message: &str) -> Option<&str> {
    let is_key = |k: &str| {
        (1..=64).contains(&k.len())
            && k.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    let before_eq = message
        .split('=')
        .next()
        .filter(|k| is_key(k) && message.contains('='));
    let quoted = message
        .strip_prefix("unknown key \"")
        .and_then(|r| r.split('"').next())
        .filter(|k| is_key(k));
    before_eq.or(quoted)
}

/// What the console's check said of the files `copies` (each the copy's
/// path and the name to give it), as root may say it: each refused line
/// by its file, its line and its key, and no text the file holds, since
/// root read the file for the user.
fn summarize(stderr: &str, copies: &[(PathBuf, &str)]) -> String {
    let mut out = Vec::new();
    for line in stderr.lines() {
        let Some((name, rest)) = copies
            .iter()
            .find_map(|(path, name)| line.strip_prefix(path.to_str()?).map(|rest| (*name, rest)))
        else {
            continue;
        };
        let said = match rest.strip_prefix(':').map(|r| r.split_once(':')) {
            Some(Some((n, message))) if n.bytes().all(|b| b.is_ascii_digit()) && !n.is_empty() => {
                match key_in(message.trim_start()) {
                    Some(key) => {
                        format!("{name} line {n}: vtium check-config refused the key {key}")
                    }
                    None => format!("{name} line {n}: vtium check-config refused this line"),
                }
            }
            _ => format!("{name}: vtium check-config refused the file"),
        };
        if !out.contains(&said) {
            out.push(said);
        }
    }
    if out.is_empty() {
        out.push("vtium check-config refused the draft".to_owned());
    }
    out.join("\n")
}

/// The font sets, or the color schemes, a bundle adds, replaces and
/// removes, as `apply` hands them to the console's check: each copy root
/// wrote of a file the bundle writes, and the name of each one the bundle
/// removes.
#[derive(Default)]
struct CheckFiles {
    with: Vec<PathBuf>,
    without: Vec<String>,
}

/// The color schemes a bundle writes and removes in the palette folder:
/// each scheme's file there with the bytes `apply` read and checked, and
/// each file it removes.
#[derive(Clone, Copy)]
struct BundleSchemes<'a> {
    writes: &'a [(PathBuf, Vec<u8>)],
    removals: &'a [PathBuf],
}

impl BundleSchemes<'_> {
    fn is_empty(&self) -> bool {
        self.writes.is_empty() && self.removals.is_empty()
    }
}

/// The name of the scheme whose file in the palette folder is `path`.
fn scheme_stem(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_owned()
}

/// Runs the console's `vtium check-config` on the vtium.conf `file`, both
/// its parts in one run, against the installed configuration directory
/// `configdir`, or on the built-in configuration when there is no `file`:
/// what its exit status says of the draft, and what it wrote to standard
/// error. The check counts the bundle's font sets `frits` as installed or
/// removed, with one `--with-frit` or `--without-frit` each, and its color
/// schemes `schemes` the same way, with one `--with-palette` for each copy
/// root wrote of a scheme and one `--without-palette` for each removal. So
/// a look that names a font set or a scheme the bundle adds passes. When
/// the check fails, [`summarize`] says that as root may say it.
///
/// References:
/// - ADR-1403 D8, "What `install` does": the check of `apply DIR` passes `--with-frit` and `--without-frit` for the bundle's font sets, and `--with-palette` and `--without-palette` for its color schemes, so its verdict is the draft's.
fn check_config(
    vtium: &OsString,
    configdir: &Path,
    frits: &CheckFiles,
    schemes: &CheckFiles,
    file: Option<&Path>,
) -> Result<(Verdict, String), String> {
    let mut command = std::process::Command::new(vtium);
    command
        .arg("check-config")
        .arg("--configdir")
        .arg(configdir);
    for copy in &frits.with {
        command.arg("--with-frit").arg(copy);
    }
    for name in &frits.without {
        command.arg("--without-frit").arg(name);
    }
    for copy in &schemes.with {
        command.arg("--with-palette").arg(copy);
    }
    for name in &schemes.without {
        command.arg("--without-palette").arg(name);
    }
    if let Some(file) = file {
        command.arg(file);
    }
    let out = command
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("{}: {e}", vtium.to_string_lossy()))?;
    Ok((
        Verdict::of(out.status),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

/// `apply DIR` with its words, writing to `out` and `err`; returns the
/// exit status.
pub fn command(
    words: &[String],
    targets: &Targets,
    helper: &Helper,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let [dir] = words else {
        let _ = writeln!(
            err,
            "vtium-config: apply takes one draft directory\nTry vtium-config --help."
        );
        return 2;
    };
    match apply(Path::new(dir), targets, helper, &runtime_dir(), out) {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(why) => {
            let _ = writeln!(err, "vtium-config: {why}\nNothing was installed.");
            1
        }
    }
}

/// Installs `plan` at once, as root: the draft written into a directory of
/// root's own under `/tmp`, then applied, so every file goes through the
/// checks `apply` makes.
pub fn install_now(
    plan: &Plan,
    targets: &Targets,
    helper: &Helper,
    out: &mut dyn Write,
) -> Result<bool, String> {
    install_under(
        Scratch::system()?,
        plan,
        targets,
        helper,
        &runtime_dir(),
        out,
    )
}

/// [`install_now`] with its draft in `scratch`, which goes when it is
/// dropped, whatever the apply did, and the private folder for the
/// check's copies made under `runtime`.
fn install_under(
    scratch: Scratch,
    plan: &Plan,
    targets: &Targets,
    helper: &Helper,
    runtime: &Result<PathBuf, String>,
    out: &mut dyn Write,
) -> Result<bool, String> {
    let draft = write_draft(&scratch.path, plan, targets)
        .map_err(|e| format!("the draft under {}: {e}", scratch.path.display()))?;
    apply(&draft, targets, helper, runtime, out)
}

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

/// What names `name` with the key `key` and so keeps it from being
/// removed, in vtium.conf's text `conf`: the top level's `key`, or a
/// look's `key` in its `[look NAME]` section (ADR-1403 D5), named with its
/// line; `None` when nothing does. A frit is named by `font-name` and a
/// color scheme by `palette`. The sections are read as the console reads
/// them, what survives their errors included.
pub fn naming(key: &str, name: &str, conf: Option<&str>) -> Option<String> {
    let conf = conf?;
    if vtium_settings::setting(conf, key).as_deref() == Some(name) {
        return Some(format!("{key} in vtium.conf"));
    }
    let config = vtium_settings::sections(conf.as_bytes())?.parsed.config;
    config.looks.iter().find_map(|look| {
        look.settings
            .iter()
            .find(|s| s.key.name == key && s.value == name)
            .map(|s| {
                format!(
                    "`{key}` in `[look {}]`, vtium.conf line {},",
                    look.name, s.line
                )
            })
    })
}

/// A file read from the draft, checked, waiting to be written, or a frit
/// waiting to be removed when `bytes` is `None`. `frit` says that the file
/// goes into the frits' directory, through the descriptor apply holds on it.
struct Staged {
    target: PathBuf,
    bytes: Option<Vec<u8>>,
    frit: bool,
}

/// Checks the draft in `dir` and installs it: `Ok(true)` when every file
/// was written, `Ok(false)` when a write failed after the checks, and the
/// reason when the draft was refused before anything was written. The
/// private folder for the check's copies of the draft's frits goes under
/// `runtime` ([`runtime_dir`]).
fn apply(
    dir: &Path,
    targets: &Targets,
    helper: &Helper,
    runtime: &Result<PathBuf, String>,
    out: &mut dyn Write,
) -> Result<bool, String> {
    // a trailing slash makes the kernel follow a link whatever O_NOFOLLOW
    // says, so the draft's own name is opened, without one
    let named = dir.as_os_str().as_encoded_bytes();
    let end = named
        .iter()
        .rposition(|&b| b != b'/')
        .map_or(1.min(named.len()), |i| i.saturating_add(1));
    let dir = Path::new(std::ffi::OsStr::from_bytes(
        named.get(..end).unwrap_or(named),
    ));
    let draft = rustix::fs::open(
        dir,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(|e| format!("{}: {e}", dir.display()))?;
    let owners = owners()?;
    owned(&draft, &dir.display().to_string(), &owners)?;
    let manifest = read_at(&draft, MANIFEST, MANIFEST_MAX, &owners)?;
    let manifest = String::from_utf8(manifest).map_err(|_| format!("{MANIFEST}: not UTF-8"))?;
    let entries = entries(&manifest)?;
    let mut frits = Vec::new();
    let mut batch = None;
    let mut conf = None;
    let mut removals = Vec::new();
    let mut scheme_writes: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    let mut scheme_removals: Vec<PathBuf> = Vec::new();
    let mut system_fonts: Vec<Staged> = Vec::new();
    // the widest acceptance the manifest records: every problem covers a
    // missing route too
    let accepts = if entries.contains(&Entry::Accept(Accepts::Problems)) {
        Accepts::Problems
    } else if entries.contains(&Entry::Accept(Accepts::NoRoute)) {
        Accepts::NoRoute
    } else {
        Accepts::Nothing
    };
    // the system fonts the draft writes go in before the batch file, so
    // its check counts them as there, and their trust is checked once
    // each is written
    let is_system_font =
        |e: &Entry| matches!(e, Entry::Write { name, .. } if system_font_name(name).is_some());
    let fonts_only = entries
        .iter()
        .all(|e| is_system_font(e) || matches!(e, Entry::Accept(_)));
    let new_fonts: Vec<PathBuf> = entries
        .iter()
        .filter_map(|e| match e {
            Entry::Write { name, .. } if is_system_font(e) => target(targets, name).ok(),
            _ => None,
        })
        .collect();
    // the frits' directory passes the console's own walk before apply
    // reads anything in it, step 2's look at an installed frit included,
    // and whether or not the bundle holds vtium.conf
    let frits_dir = if entries.iter().any(|e| match e {
        Entry::Write { name, .. } | Entry::Remove { name, .. } => name.starts_with("fonts/"),
        Entry::Accept(_) | Entry::After(_) => false,
    }) {
        Some(FritsDir::open(
            targets.frits.as_ref().map_err(Clone::clone)?,
        )?)
    } else {
        None
    };
    // the palette folder passes the same walk, and the schemes the bundle
    // writes are known before the batch file that may activate them is
    // checked
    let is_scheme = |e: &Entry| match e {
        Entry::Write { name, .. } | Entry::Remove { name, .. } => {
            schemes::draft_name(name).is_some()
        }
        Entry::Accept(_) | Entry::After(_) => false,
    };
    let mut schemes_dir = if entries.iter().any(is_scheme) {
        Some(schemes::Folder::open(&crate::schemes::folder(targets))?)
    } else {
        None
    };
    let new_schemes: Vec<PathBuf> = entries
        .iter()
        .filter_map(|e| match e {
            Entry::Write { name, .. } if is_scheme(e) => target(targets, name).ok(),
            _ => None,
        })
        .collect();
    for entry in &entries {
        let (name, was) = match entry {
            Entry::Write { name, was } => (name, was.clone()),
            Entry::Remove { name, was } => (name, Some(was.clone())),
            Entry::Accept(_) | Entry::After(_) => continue,
        };
        let path = target(targets, name)?;
        // step 2: a file changed since the draft was made is never lost
        let scheme = schemes::draft_name(name).is_some();
        let now = match (&frits_dir, &schemes_dir) {
            (_, Some(held)) if scheme => held.installed(&path)?,
            (Some(held), _) if name.starts_with("fonts/") => held.installed(&path)?,
            _ => installed(&path)?,
        };
        if now != was {
            return Err(format!(
                "{} {CHANGED}, so installing the draft would undo that change. Make your change again in a new draft.",
                path.display()
            ));
        }
        let Entry::Write { .. } = entry else {
            if scheme {
                scheme_removals.push(path);
            } else {
                removals.push(path);
            }
            continue;
        };
        if scheme {
            let bytes = schemes::read(&draft, name, |folder, file, max| {
                owned(folder, schemes::DRAFT_FOLDER, &owners)?;
                read_at(folder, file, max, &owners)
            })?;
            scheme_writes.push((path, bytes));
            continue;
        }
        if let Some(font) = system_font_name(name) {
            let folder = rustix::fs::openat(
                &draft,
                SYSTEM_FONT,
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .map_err(|e| format!("{SYSTEM_FONT}: {e}"))?;
            owned(&folder, SYSTEM_FONT, &owners)?;
            let bytes = read_at(&folder, font, crate::outline::OUTLINE_BYTES_MAX, &owners)
                .map_err(|e| format!("{SYSTEM_FONT}/{e}"))?;
            described(helper, name, font, &bytes)?;
            system_fonts.push(Staged {
                target: path,
                bytes: Some(bytes),
                frit: false,
            });
            continue;
        }
        let bytes = match name.strip_prefix("fonts/") {
            Some(file) => {
                // a set of the catalog's name is never installed beside it,
                // and the name is looked up through the checked directory,
                // never by its path, which a link in a category folder
                // could lead elsewhere
                if let (Some(held), Some(stem)) = (&frits_dir, file.strip_suffix(".vtfrit")) {
                    crate::switch::unheld_at(&held.dir, &held.path, stem)?;
                }
                let fonts = rustix::fs::openat(
                    &draft,
                    "fonts",
                    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                    Mode::empty(),
                )
                .map_err(|e| format!("fonts: {e}"))?;
                owned(&fonts, "fonts", &owners)?;
                let bytes = read_at(
                    &fonts,
                    file,
                    u64::try_from(FRIT_BYTES_MAX).unwrap_or(0),
                    &owners,
                )
                .map_err(|e| format!("fonts/{e}"))?;
                let stem = file.strip_suffix(".vtfrit").unwrap_or(file);
                Frit::parse(&bytes, &path, stem).map_err(|e| match e.line {
                    0 => format!("{name}: not a valid font set"),
                    n => format!("{name} line {n}: not a valid font set line"),
                })?;
                bytes
            }
            None if name == BATCH => {
                let bytes = read_at(
                    &draft,
                    name,
                    u64::try_from(vtium_settings::batch::BATCH_MAX).unwrap_or(0),
                    &owners,
                )?;
                let new: Vec<PathBuf> = new_schemes.iter().chain(&new_fonts).cloned().collect();
                check_batch(&bytes, &path, &new)?;
                bytes
            }
            None => read_at(&draft, name, CONF_MAX, &owners)?,
        };
        let staged = Staged {
            target: path,
            bytes: Some(bytes),
            frit: name.starts_with("fonts/"),
        };
        match name.as_str() {
            "vtium.conf" => conf = Some(staged),
            BATCH => batch = Some(staged),
            _ => frits.push(staged),
        }
    }
    if fonts_only && !system_fonts.is_empty() {
        let mut failed = false;
        for font in &system_fonts {
            install_system_font(font, &mut failed, out);
        }
        return Ok(!failed);
    }
    // a draft that moves the frits' directory writes or removes no frit,
    // whose path was taken from the directory before the move
    if let Some(c) = &conf
        && !(frits.is_empty() && removals.is_empty())
    {
        let key = vtium_settings::keys::FONT_FRITS.name;
        let after = vtium_settings::setting(
            &String::from_utf8_lossy(c.bytes.as_deref().unwrap_or_default()),
            key,
        );
        let before = std::fs::read(targets.configdir.join("vtium.conf"))
            .ok()
            .and_then(|bytes| vtium_settings::setting(&String::from_utf8_lossy(&bytes), key));
        if after != before {
            return Err(FRITS_MOVE_FIRST.to_owned());
        }
    }
    // a frit vtium.conf names after the save is never removed. This
    // refusal comes before the console's check, which would refuse the
    // same removal as a font-name that names no font, in fewer words
    let conf_text = match &conf {
        Some(c) => String::from_utf8_lossy(c.bytes.as_deref().unwrap_or_default()).into_owned(),
        None => std::fs::read_to_string(targets.configdir.join("vtium.conf")).unwrap_or_default(),
    };
    for path in &removals {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        if let Some(by) = naming(vtium_settings::keys::FONT_NAME.name, stem, Some(&conf_text)) {
            return Err(format!("{} is not removed: {by} uses it", path.display()));
        }
    }
    for path in &scheme_removals {
        let stem = scheme_stem(path);
        if let Some(by) = crate::schemes::naming(&stem, &conf_text) {
            return Err(crate::schemes::words::named(&stem, &by));
        }
    }
    // step 3: the console's own check, on copies root made, so what is
    // checked is what is written. A bundle that changes font sets or color
    // schemes but holds no vtium.conf is checked too, with the installed
    // vtium.conf, since a font set or a scheme it adds, replaces or removes
    // can change the verdict
    let schemes = BundleSchemes {
        writes: &scheme_writes,
        removals: &scheme_removals,
    };
    if conf.is_some() || !(frits.is_empty() && removals.is_empty() && schemes.is_empty()) {
        console_check(
            dir,
            targets,
            runtime,
            (&frits, &removals),
            schemes,
            conf.as_ref(),
            accepts,
            out,
        )?;
    }
    // what the person chose for the VTs, and whether this install writes
    // anything vtium reads only when it starts: the batch file alone it
    // reads again at the next login
    let after = entries.iter().find_map(|e| match e {
        Entry::After(after) => Some(*after),
        _ => None,
    });
    let restarts = conf.is_some()
        || !frits.is_empty()
        || !removals.is_empty()
        || !scheme_writes.is_empty()
        || !scheme_removals.is_empty();
    // step 4: system fonts, color schemes, frits, the batch file,
    // vtium.conf, then the frits' removals and the schemes' removals
    let order: Vec<Staged> = frits
        .into_iter()
        .chain(batch)
        .chain(conf)
        .chain(removals.into_iter().map(|target| Staged {
            target,
            bytes: None,
            frit: true,
        }))
        .collect();
    let mut failed = false;
    for font in &system_fonts {
        install_system_font(font, &mut failed, out);
    }
    if let Some(held) = &mut schemes_dir {
        held.write_each(&scheme_writes, &mut failed, out);
    }
    for staged in order {
        let path = staged.target.display();
        if failed {
            let _ = writeln!(out, "not written\t{path}");
            continue;
        }
        let result = match (&staged.bytes, staged.frit.then_some(frits_dir.as_ref())) {
            (Some(bytes), None) => {
                vtium_settings::install_file(&staged.target, bytes, CONF_MODE).map(|()| "wrote")
            }
            (Some(bytes), Some(Some(held))) => {
                held.install(&staged.target, bytes).map(|()| "wrote")
            }
            (None, Some(Some(held))) => held.remove(&staged.target).map(|()| "removed"),
            // apply holds the frits' directory whenever it writes or
            // removes a frit, so neither of these happens
            (None, None) | (_, Some(None)) => {
                Err(io::Error::other("the frits' directory is not open"))
            }
        };
        match result {
            Ok(done) => {
                let _ = writeln!(out, "{done}\t{path}");
            }
            Err(e) => {
                let _ = writeln!(out, "failed\t{path}\t{e}");
                failed = true;
            }
        }
    }
    if let Some(held) = &schemes_dir {
        held.remove_each(&scheme_removals, &mut failed, out);
    }
    // step 6: only the system's vtium.conf is read by vtium on the VTs
    if let Some(after) = after
        && !failed
        && restarts
        && targets.is_system()
    {
        let conf =
            std::fs::read_to_string(targets.configdir.join("vtium.conf")).unwrap_or_default();
        crate::vts::after_apply(
            after,
            &conf,
            &targets.vtium,
            &mut crate::drafts::run_child,
            out,
        );
    }
    Ok(!failed)
}

/// Step 3's run of the console's own `vtium check-config`, as root.
/// The check reads the bundle's vtium.conf, `conf`, from a copy root
/// made. When the bundle holds none, because the draft's vtium.conf is the
/// installed one, the check reads a copy root makes of the installed
/// vtium.conf, as the check of the draft read a copy of that same text. So
/// the verdict is the draft's. It counts
/// the bundle's font sets `frits` as installed and `removals` as removed,
/// each frit read from a copy in a private folder ([`frit_copies`]), and
/// the bundle's color schemes `schemes` the same way, each scheme read from
/// a copy beside the copy of vtium.conf. So the verdict before writing is
/// the verdict at the next start. `Ok` lets
/// the install go on: the check passed, or found only missing fonts, whose
/// warnings go to `out`, or found only the missing complete route that the
/// person accepted, or found problems the person chose to save anyway
/// (`accepts`). `Err` is the refusal, which ends
/// with the command that gives the same verdict when the person runs it
/// on the bundle in `dir`.
///
/// References:
/// - ADR-1403 D3: the console's own check judges vtium.conf before `apply` writes it.
/// - ADR-1403 D8, "What `install` does": the check of `apply DIR` passes `--with-frit` and `--without-frit` for the bundle's font sets, and `--with-palette` and `--without-palette` for its color schemes, so its verdict is the draft's; the one problem the person may accept.
/// - ADR-1403 D8, its note of 2026-11-28: after Save anyway, every problem the check reports.
#[allow(clippy::too_many_arguments)]
fn console_check(
    dir: &Path,
    targets: &Targets,
    runtime: &Result<PathBuf, String>,
    (frits, removals): (&[Staged], &[PathBuf]),
    schemes: BundleSchemes<'_>,
    conf: Option<&Staged>,
    accepts: Accepts,
    out: &mut dyn Write,
) -> Result<(), String> {
    let installed = targets.configdir.join("vtium.conf");
    // the text the check reads as vtium.conf, the mode its copy carries,
    // and the file the person names to get the same verdict. The copy has
    // the mode the file has once the install is done: 0644 for the
    // bundle's vtium.conf, which the install writes with that mode, and the
    // installed file's own mode where the install leaves that file as it
    // is, so a vtium.conf installed by hand with mode 0600 is still warned
    // of. With no vtium.conf installed, the check reads the built-in
    // configuration, as the console does at its next start
    let (text, mode, theirs) = match conf {
        Some(c) => (
            Some(c.bytes.clone().unwrap_or_default()),
            CONF_MODE,
            Some(dir.join("vtium.conf")),
        ),
        None => match installed_conf(&installed)? {
            Some((text, mode)) => (Some(text), mode, Some(installed.clone())),
            None => (None, CONF_MODE, None),
        },
    };
    // the copies of vtium.conf and of the schemes the bundle writes, which
    // the check reads as the files the install writes
    let scratch = (text.is_some() || !schemes.writes.is_empty())
        .then(Scratch::system)
        .transpose()?;
    let file = match (&scratch, &text) {
        (Some(scratch), Some(text)) => Some(
            scratch
                .copy_with("vtium.conf", text, mode)
                .map_err(|e| format!("vtium.conf: {e}"))?,
        ),
        _ => None,
    };
    let mut check_schemes = CheckFiles {
        with: Vec::new(),
        without: schemes.removals.iter().map(|p| scheme_stem(p)).collect(),
    };
    if let Some(scratch) = &scratch {
        for (target, bytes) in schemes.writes {
            let name = target
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            check_schemes.with.push(scratch.write(name, bytes)?);
        }
    }
    let shown = if conf.is_some() {
        "vtium.conf"
    } else {
        "the installed vtium.conf"
    };
    let mut copies = vec![(installed.clone(), "the installed vtium.conf")];
    if let Some(copy) = &file {
        copies.insert(0, (copy.clone(), shown));
    }
    let (held, check_frits) = frit_copies(runtime, frits, removals)?;
    let checked = check_config(
        &targets.vtium,
        &targets.configdir,
        &check_frits,
        &check_schemes,
        file.as_deref(),
    );
    drop(held);
    drop(scratch);
    let checked_path = file.as_ref().unwrap_or(&installed);
    match checked {
        Ok((Verdict::Passed, _)) => Ok(()),
        // check-config's own status for a draft whose only problems are
        // missing fonts: the warnings are shown, and the draft installs
        Ok((Verdict::MissingFonts, said)) => {
            for line in said.lines() {
                let _ = writeln!(out, "{line}");
            }
            Ok(())
        }
        // Save anyway: the person saw the problems and chose to save, so
        // the file installs. Only the places of the problems are shown,
        // as for a refusal, since root read the files
        Ok((Verdict::Failed, said)) if accepts == Accepts::Problems => {
            let _ = writeln!(out, "{}", summarize(&said, &copies));
            let _ = writeln!(out, "{ACCEPTED_PROBLEMS}");
            Ok(())
        }
        // the one problem `vtium config install` lets the person accept,
        // and only that one
        Ok((Verdict::Failed, said))
            if accepts == Accepts::NoRoute
                && crate::drafts::only_no_route(
                    &said.lines().collect::<Vec<_>>(),
                    &checked_path.to_string_lossy(),
                ) =>
        {
            let _ = writeln!(out, "{ACCEPTED_NO_ROUTE}");
            Ok(())
        }
        Ok((Verdict::Failed, said)) | Err(said) => Err(format!(
            "vtium check-config refused the draft:\n{}\nTo see the full report, run {} as yourself.",
            summarize(&said, &copies),
            same_check(dir, targets, (frits, removals), schemes, theirs.as_deref())
        )),
    }
}

/// The installed vtium.conf at `path`, read for step 3's check of a bundle
/// that holds no vtium.conf of its own; `None` when there is none. A file
/// larger than vtium-config reads is refused, since no draft could have
/// been made from it.
fn installed_conf(path: &Path) -> Result<Option<(Vec<u8>, u32)>, String> {
    use std::os::unix::fs::PermissionsExt;
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mode = file
        .metadata()
        .map_err(|e| format!("{}: {e}", path.display()))?
        .permissions()
        .mode()
        & 0o777;
    let mut text = Vec::new();
    file.take(CONF_MAX.saturating_add(1))
        .read_to_end(&mut text)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if u64::try_from(text.len()).unwrap_or(u64::MAX) > CONF_MAX {
        return Err(format!(
            "{} is larger than {CONF_MAX} bytes, so the install cannot check it.",
            path.display()
        ));
    }
    Ok(Some((text, mode)))
}

/// The `vtium check-config` command that a person runs as themselves to
/// get the verdict of [`console_check`] on the bundle in `dir`. The command
/// passes the same options, with the bundle's own files in place of the
/// copies root made of them: `--with-frit DIR/fonts/NAME.vtfrit` for each
/// frit the bundle writes, `--without-frit NAME` for each frit it removes,
/// `--with-palette DIR/palettes/NAME.palette` for each color scheme it
/// writes, `--without-palette NAME` for each scheme it removes, and
/// `file`, the vtium.conf to check: `DIR/vtium.conf` when the bundle
/// holds one, else the installed one. Each word is quoted for a shell
/// where it needs it.
fn same_check(
    dir: &Path,
    targets: &Targets,
    (frits, removals): (&[Staged], &[PathBuf]),
    schemes: BundleSchemes<'_>,
    file: Option<&Path>,
) -> String {
    let path = |p: &Path| crate::shell::shell(&p.to_string_lossy());
    let name = |p: &Path, of: fn(&Path) -> Option<&std::ffi::OsStr>| {
        of(p)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let mut words = vec![
        "vtium".to_owned(),
        "check-config".to_owned(),
        "--configdir".to_owned(),
        path(&targets.configdir),
    ];
    for frit in frits {
        words.push("--with-frit".to_owned());
        words.push(path(
            &dir.join("fonts").join(name(&frit.target, Path::file_name)),
        ));
    }
    for removal in removals {
        words.push("--without-frit".to_owned());
        words.push(crate::shell::shell(&name(removal, Path::file_stem)));
    }
    for (target, _) in schemes.writes {
        words.push("--with-palette".to_owned());
        words.push(path(
            &dir.join(schemes::DRAFT_FOLDER)
                .join(name(target, Path::file_name)),
        ));
    }
    for removal in schemes.removals {
        words.push("--without-palette".to_owned());
        words.push(crate::shell::shell(&scheme_stem(removal)));
    }
    if let Some(file) = file {
        words.push(path(file));
    }
    words.join(" ")
}

/// Where apply makes the private folder for the check's copies of the
/// draft's frits: `/run` when apply runs as root, and the user's own
/// runtime folder, `$XDG_RUNTIME_DIR`, when apply runs as an ordinary
/// user. Root owns `/run` and nobody else can write it, so root's copies
/// there pass the ownership check that the console makes of every font
/// set, and the system empties `/run` at boot. Root never takes the folder
/// from the environment, which the user who ran sudo may have chosen.
/// `Err` says why apply has no such folder, for the install to refuse with
/// when the draft holds a frit.
fn runtime_dir() -> Result<PathBuf, String> {
    if rustix::process::geteuid().is_root() {
        return Ok(PathBuf::from("/run"));
    }
    match std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from) {
        Some(dir) if dir.is_absolute() => Ok(dir),
        _ => Err(format!(
            "{NO_PRIVATE_FOLDER} XDG_RUNTIME_DIR is not set to an absolute path."
        )),
    }
}

/// The start of each refusal when apply has no private folder for the
/// check's copies of the draft's frits.
const NO_PRIVATE_FOLDER: &str = "The install has no private folder for its check of the draft's font sets. As root it makes one under /run, and as a user under XDG_RUNTIME_DIR.";

/// The copies of the bundle's frits `frits` that the console's check reads,
/// and the names of the frits `removals` removes. Apply writes each copy
/// from the bytes it already read and checked, the bytes step 4 writes,
/// into a new private folder under `runtime` ([`runtime_dir`]): mode 0700,
/// made in one step under a random name that nobody holds yet, held open,
/// each copy made with O_CREAT, O_EXCL and O_NOFOLLOW, mode 0600. So the
/// check judges the file the install writes, and the user who made the
/// draft cannot change the copy after the check reads it. A copy under
/// `/tmp` would fail the console's ownership check, because others can
/// write `/tmp`.
///
/// The console looks a frit up only by its name, in the frits' directory
/// and its category folders, so it never reads a copy except through
/// `--with-frit`. The folder goes when the returned [`Scratch`] is
/// dropped, whatever the check said; `None` when the bundle writes no
/// frit.
///
/// References:
/// - ADR-1403 D8, "What `install` does": the check of `apply DIR` passes `--with-frit` and `--without-frit` for the bundle's font sets, and reads root's copies from a private folder under /run.
/// - ADR-1401 D10: the ownership check that every installed frit passes.
fn frit_copies(
    runtime: &Result<PathBuf, String>,
    frits: &[Staged],
    removals: &[PathBuf],
) -> Result<(Option<Scratch>, CheckFiles), String> {
    let stem = |path: &Path| {
        path.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_owned()
    };
    let mut check = CheckFiles {
        with: Vec::new(),
        without: removals.iter().map(|p| stem(p)).collect(),
    };
    if frits.is_empty() {
        return Ok((None, check));
    }
    let base = runtime.as_ref().map_err(Clone::clone)?;
    let euid = rustix::process::geteuid().as_raw();
    // the console refuses a copy in a folder that it would refuse a font
    // set in, so apply checks the folder the same way first, and says so
    // in its own words instead of leaving the console to refuse the line
    // of vtium.conf that names the set
    match vtium_settings::folder(base, &vtium_settings::Trust::running_as(euid)) {
        Ok(Some(walked)) => walked.trusted.map_err(|why| {
            format!(
                "{NO_PRIVATE_FOLDER} vtium reads no font set in {}, so the install makes no copies there: {}",
                base.display(),
                why.reason()
            )
        })?,
        Ok(None) => {
            return Err(format!(
                "{NO_PRIVATE_FOLDER} The folder {} does not exist.",
                base.display()
            ));
        }
        Err(rejected) => {
            return Err(format!(
                "{NO_PRIVATE_FOLDER} The install cannot use {}: {}",
                base.display(),
                walk_problem(&rejected)
            ));
        }
    }
    let scratch = Scratch::new(base, &mut scratch_name, euid)
        .map_err(|why| format!("{NO_PRIVATE_FOLDER} {why}"))?;
    for frit in frits {
        let name = frit
            .target
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        let copy = scratch
            .copy(name, frit.bytes.as_deref().unwrap_or_default())
            .map_err(|e| {
                format!(
                    "The install could not write its copy of {name} for the check into {}: {e}",
                    scratch.path.display()
                )
            })?;
        check.with.push(copy);
    }
    Ok((Some(scratch), check))
}

/// Why [`vtium_settings::folder`] could not walk to a folder, as the end
/// of a refusal: the folder is not a folder, or reading it failed.
pub(crate) fn walk_problem(rejected: &vtium_settings::Rejected) -> String {
    match rejected.errors.first().map(|e| &e.problem) {
        Some(vtium_settings::Problem::NotAFile) => "it is not a folder.".to_owned(),
        Some(vtium_settings::Problem::Unreadable(kind)) => {
            format!("reading it failed ({}).", io::Error::from(*kind))
        }
        _ => "it cannot be read.".to_owned(),
    }
}

/// The frits' directory, checked and held open, so that step 4 writes and
/// removes each frit in the folder the check approved. A link on the path
/// that someone swaps after the check cannot lead those writes elsewhere,
/// because none of them goes by the path again.
struct FritsDir {
    /// The configured path, as the install's lines name it.
    path: PathBuf,
    /// The folder, opened for reading.
    dir: OwnedFd,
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
    fn open(path: &Path) -> Result<FritsDir, String> {
        let trust = vtium_settings::Trust::running_as(rustix::process::geteuid().as_raw());
        let refused = |why: &dyn std::fmt::Display| {
            format!(
                "vtium reads no font set in {}, so the install writes none there: {why}",
                path.display()
            )
        };
        let walked = match vtium_settings::folder(path, &trust) {
            Ok(Some(walked)) => walked,
            Ok(None) => {
                return Err(format!(
                    "The folder for font sets, {}, does not exist, so the install cannot write or remove font sets there.",
                    path.display()
                ));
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
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no file name"))
    }

    /// The hash of the frit at `target` as it is now, read through the
    /// held folder, or `None` when there is none. apply reads it only as a
    /// regular file of at most [`FRIT_BYTES_MAX`] bytes, never through a
    /// symbolic link and without waiting on a FIFO, so a frit that someone
    /// replaced with a link to another file tells nothing about that file,
    /// and a FIFO or a device in its place cannot stall or fill the
    /// install.
    fn installed(&self, target: &Path) -> Result<Option<String>, String> {
        self.installed_after(target, || {})
    }

    /// [`FritsDir::installed`], with `between` run after the look at the
    /// name and before its open, where a test changes what is there.
    fn installed_after(
        &self,
        target: &Path,
        between: impl FnOnce(),
    ) -> Result<Option<String>, String> {
        let name = Self::name(target).map_err(|e| format!("{}: {e}", target.display()))?;
        let shown = self.path.join(name);
        let not_regular = || {
            format!(
                "{} is not a regular file, so the install does not read or replace it",
                shown.display()
            )
        };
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
            return Err(format!(
                "{} is larger than a font set may be, {max} bytes, so the install does not replace it",
                shown.display()
            ));
        }
        Ok(Some(hash(&bytes)))
    }

    /// Replaces the frit at `target` with `bytes`, mode 0644, in one
    /// rename relative to the held folder, and keeps the frit it replaces
    /// as `NAME.bak`. [`vtium_settings::install_file_at`] takes the steps:
    /// anything at `NAME` but a regular file is refused and left, and a
    /// failure before the rename leaves the old frit as it was. A refusal
    /// names the frit's full path in the frits' directory.
    fn install(&self, target: &Path, bytes: &[u8]) -> io::Result<()> {
        let name = Self::name(target)?;
        vtium_settings::install_file_at(&self.dir, name, &self.path.join(name), bytes, 0o644)
    }

    /// Removes the frit at `target` by renaming it to `NAME.bak` in the
    /// held folder, as apply keeps every file it replaces.
    fn remove(&self, target: &Path) -> io::Result<()> {
        let name = Self::name(target)?;
        let mut bak = name.to_owned();
        bak.push(".bak");
        rustix::fs::renameat(&self.dir, name, &self.dir, &bak).map_err(io::Error::from)
    }
}

/// Writes a font that a draft installs as a system font: the system fonts
/// folder made when it is missing, with each folder made given mode 0755
/// whatever the umask says, then the font in one rename,
/// mode 0644, owned by the user `apply` runs as, root through sudo. A
/// file the font replaces is not kept beside it, because fontconfig would
/// read a kept copy as one more font. The font is then checked against
/// the trust rule, so the person learns at once whether vtium can
/// activate it. Prints `wrote PATH`, or `failed PATH` with the reason,
/// and `untrusted PATH` with the reason when the font fails the rule; both
/// set `failed`, so no file after it is written. With `failed` set already,
/// it writes nothing and prints `not written PATH`.
///
/// References:
/// - ADR-1205 D5: the copy is root's with mode 0644, and vtium-config
///   checks it against D4's rule afterwards.
fn install_system_font(font: &Staged, failed: &mut bool, out: &mut dyn Write) {
    let path = &font.target;
    if *failed {
        let _ = writeln!(out, "not written\t{}", path.display());
        return;
    }
    let written = (|| {
        if let Some(folder) = path.parent() {
            make_readable_folders(folder)?;
        }
        let replaces = path.exists();
        vtium_settings::install_file(path, font.bytes.as_deref().unwrap_or_default(), 0o644)?;
        if replaces {
            let mut bak = path.clone().into_os_string();
            bak.push(".bak");
            std::fs::remove_file(bak)?;
        }
        Ok::<(), io::Error>(())
    })();
    if let Err(e) = written {
        let _ = writeln!(out, "failed\t{}\t{e}", path.display());
        *failed = true;
        return;
    }
    let _ = writeln!(out, "wrote\t{}", path.display());
    if let Err(why) = crate::batch::trusted(path, rustix::process::geteuid().as_raw()) {
        let _ = writeln!(out, "untrusted\t{}\t{why}", path.display());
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
fn described(helper: &Helper, name: &str, font: &str, bytes: &[u8]) -> Result<(), String> {
    use crate::discover::Described;
    let account = if rustix::process::geteuid().is_root() {
        let passwd = std::fs::read_to_string("/etc/passwd")
            .map_err(|e| format!("{name}: vtium-config cannot read /etc/passwd to find the account the font helper runs as: {e}"))?;
        Some(nobody(&passwd).ok_or_else(|| {
            format!("{name}: /etc/passwd has no user nobody for the font helper to run as, and the font helper never runs as root")
        })?)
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
    let empty = "the file maps no character to a glyph, so vtium could draw nothing from it";
    match said.first() {
        Some(Described::Font(d)) if d.faces.iter().any(|f| f.codepoints > 0) => Ok(()),
        Some(Described::Font(_)) => Err(format!(
            "{name}: vtium-config does not install this file as a system font, because the font helper cannot read it as a font: {empty}"
        )),
        Some(Described::NotAFont(why)) => Err(format!(
            "{name}: vtium-config does not install this file as a system font, because the font helper cannot read it as a font: {why}"
        )),
        Some(Described::Unknown(why)) => Err(format!(
            "{name}: vtium-config does not install this file as a system font, because the font helper gave no description of it: {why}"
        )),
        None => Err(format!(
            "{name}: vtium-config does not install this file as a system font, because the font helper gave no description of it"
        )),
    }
}

/// The uid and gid of the user `nobody` in `passwd`, the text of
/// `/etc/passwd`, which the font helper runs as when `apply` runs as root.
/// A `nobody` with uid or gid 0 is no account to drop to, so it counts as
/// missing.
fn nobody(passwd: &str) -> Option<(u32, u32)> {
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

/// Checks the batch file `bytes` that a draft installs at `path` before
/// it is written: vtium's reader takes every line that the installed
/// file does not already hold, and each resource the new file lists that
/// the system does not hold now passes the trust rule as the user `apply`
/// runs as, root through sudo. The system holds what the installed batch
/// file lists, as vtium reads it, or the list of a fresh install when
/// vtium reads no batch file. A line that vtium ignores and that root
/// already wrote in the installed file stays, since vtium-config only
/// keeps it. A resource that stays active is not judged again here, since
/// vtium judges every file when it opens it. A color scheme of
/// `new_schemes`, which the same install writes before the batch file,
/// does not exist yet, and the install writes it under the same rule into
/// a folder the console's walk approved, so it is not judged here either.
///
/// References:
/// - ADR-1205 D4: the trust rule, and vtium-config writing the batch file through its install.
fn check_batch(bytes: &[u8], path: &Path, new_schemes: &[PathBuf]) -> Result<(), String> {
    use crate::batch::Installed;
    use vtium_settings::batch::Finding;
    let euid = rustix::process::geteuid().as_raw();
    let installed = Installed::read(path, euid);
    let held: Vec<&[u8]> = match &installed {
        Installed::Read(old) => old.split(|&b| b == b'\n').collect(),
        Installed::Missing | Installed::Refused(_) => Vec::new(),
    };
    let read = vtium_settings::batch::Batch::parse(bytes, path);
    for finding in &read.findings {
        let kept = match finding {
            Finding::Line { line, .. } => bytes
                .split(|&b| b == b'\n')
                .nth(line.saturating_sub(1))
                .is_some_and(|raw| held.contains(&raw)),
            Finding::Missing { .. } | Finding::Refused { .. } => false,
        };
        if !kept {
            return Err(finding.to_string());
        }
    }
    // The reader names only the first lines it ignores and counts the
    // rest, so when it counted more, each line the installed file does
    // not hold is read on its own to find a new line vtium would ignore.
    if read.more > 0 {
        for (at, raw) in bytes.split(|&b| b == b'\n').enumerate() {
            if held.contains(&raw) {
                continue;
            }
            let alone = vtium_settings::batch::Batch::parse(raw, path);
            if let Some(Finding::Line { fault, .. }) = alone.findings.into_iter().next() {
                let line = at.saturating_add(1);
                return Err(Finding::Line {
                    path: path.to_path_buf(),
                    line,
                    fault,
                }
                .to_string());
            }
        }
    }
    let base = installed.base(&crate::batch::fresh());
    for vtium_settings::batch::Entry::Path(resource) in read.batch.entries() {
        if !base.holds(resource) && !new_schemes.iter().any(|s| s == resource) {
            crate::batch::trusted(resource, euid)?;
        }
    }
    Ok(())
}

/// A directory of this process's own for the check's copies: under
/// `/tmp`, whatever `TMPDIR` says, since a kept environment can point
/// `TMPDIR` at a directory the user controls; created new with mode 0700
/// and held open, each copy written through it with O_CREAT, O_EXCL and
/// O_NOFOLLOW.
struct Scratch {
    path: PathBuf,
    dir: OwnedFd,
}

impl Scratch {
    /// The check's directory under `/tmp`, named by [`scratch_name`], so a
    /// local user who makes names under `/tmp` first cannot make every
    /// name apply tries taken.
    fn system() -> Result<Scratch, String> {
        Scratch::new(
            Path::new("/tmp"),
            &mut scratch_name,
            rustix::process::geteuid().as_raw(),
        )
    }

    /// A new directory `vtium-config-apply-NAME` under `base`, each NAME
    /// taken from `names`, held only when it belongs to the uid `owner`; a
    /// name already taken, by anyone, is never reused, and the next name is
    /// tried.
    fn new(base: &Path, names: &mut dyn FnMut() -> String, owner: u32) -> Result<Scratch, String> {
        use std::os::unix::fs::DirBuilderExt;
        for _ in 0..100u32 {
            let path = base.join(format!("{SCRATCH_PREFIX}{}", names()));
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
        Err(format!(
            "no free directory for the check in {}",
            base.display()
        ))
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
            return Err(format!(
                "{} is not a directory this process made",
                path.display()
            ));
        }
        Ok(dir)
    }

    /// Lets the font helper, which runs as `nobody` when this process is
    /// root, read the copy `name`: the copy becomes mode 0644, and the
    /// directory 0711, so other users can pass through it to a name they
    /// know but cannot list it. No one but this process can write either.
    fn share(&self, name: &str) -> Result<(), String> {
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
    fn copy(&self, name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
        self.copy_with(name, bytes, 0o600)
    }

    /// [`Scratch::copy`] with the permission bits `mode`. A copy of
    /// vtium.conf has the mode the file has once the install is done,
    /// because the console's check judges from the copy's own mode whether
    /// vtium's drawing process, which runs as an account of its own, could
    /// read the file; a copy of mode 0600 was a false error on every
    /// draft. The directory is mode 0700, so no other account can enter it
    /// and a copy's mode lets no one else read it.
    fn copy_with(&self, name: &str, bytes: &[u8], mode: u32) -> io::Result<PathBuf> {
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
    fn write(&self, name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
        self.copy(name, bytes).map_err(|e| format!("{name}: {e}"))
    }
}

/// The start of the name of each directory for the check's copies.
const SCRATCH_PREFIX: &str = "vtium-config-apply-";

/// The mode the install writes vtium.conf with, which the check's copy of a
/// vtium.conf the install writes carries.
const CONF_MODE: u32 = 0o644;

/// A name for the check's directory that no other user can tell in
/// advance: 16 hex digits of a hash keyed by a fresh `RandomState`, whose
/// keys come from the operating system's random source.
fn scratch_name() -> String {
    use std::hash::BuildHasher;
    format!(
        "{:016x}",
        std::hash::RandomState::new().hash_one(std::process::id())
    )
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::*;
    use std::os::unix::fs::DirBuilderExt;

    /// A fresh directory of a test's own under the system's temporary
    /// directory, standing in for `/tmp`. The test removes it when it drops
    /// the guard, whether the test passes or fails.
    struct Base(PathBuf);

    impl std::ops::Deref for Base {
        type Target = Path;
        fn deref(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Base {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn base(test: &str) -> Base {
        let base = std::env::temp_dir().join(format!(
            "vtium-config-scratch-{test}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir(&base).unwrap();
        Base(base)
    }

    /// [`base`] for a test whose frits' directory must pass the ownership
    /// check that apply makes of it before it writes the check's copies
    /// there: beside the test's own binary, in the build's target
    /// directory, since others can write the system's temporary directory.
    fn trusted_base(test: &str) -> Base {
        let exe = std::env::current_exe().unwrap();
        let base = exe.parent().unwrap().join(format!(
            "vtium-config-scratch-{test}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir(&base).unwrap();
        Base(base)
    }

    /// A line that vtium ignores and that the installed batch file does
    /// not hold is refused: vtium-config never writes one itself, so it
    /// came from somewhere else.
    #[test]
    fn a_new_line_that_vtium_ignores_is_refused() {
        let base = base("check-batch");
        let path = base.join("batch.conf");
        let refused = check_batch(b"# a comment\nfonts/x.ttf\n", &path, &[]).unwrap_err();
        assert!(
            refused.ends_with(
                "batch.conf:2: This line does not hold an absolute path, one that starts with /. Because of this, vtium ignores the line."
            ),
            "{refused}"
        );
    }

    /// A new line that vtium ignores is refused even past the first 64
    /// lines that vtium names, which the installed file already holds.
    #[test]
    fn a_new_line_past_the_named_ones_is_refused() {
        // the installed file must pass the trust rule, which a file
        // under the world-writable temporary folder does not
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .join(format!(
                "vtium-config-check-batch-more-{}",
                std::process::id()
            ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let path = root.canonicalize().unwrap().join("batch.conf");
        let held: String = (0..70).map(|n| format!("held/{n}.ttf\n")).collect();
        std::fs::write(&path, &held).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        let new = format!("{held}new/x.ttf\n");
        let refused = check_batch(new.as_bytes(), &path, &[]).unwrap_err();
        let line = 71;
        assert!(
            refused.contains(&format!(
                "batch.conf:{line}: This line does not hold an absolute path"
            )),
            "{refused}"
        );
    }

    /// The targets of a test whose configuration directory is `dir`.
    fn targets_in(dir: &Path) -> Targets {
        Targets {
            configdir: dir.to_path_buf(),
            frits: Err("no frits".to_owned()),
            vtium: "/bin/false".into(),
        }
    }

    /// "Install as a system font" writes into `/usr/local/share/fonts` for
    /// the system's directories, and never under `/usr/share/fonts`, which
    /// the packages own.
    #[test]
    fn a_system_font_goes_to_the_administrators_folder_alone() {
        let system = local_fonts(&Targets::system());
        assert_eq!(system, Path::new("/usr/local/share/fonts"));
        assert!(!system.starts_with("/usr/share/fonts"));
        let base = base("local-fonts");
        assert_eq!(local_fonts(&targets_in(&base)), base.join("local-fonts"));
        assert_eq!(
            target(&targets_in(&base), "system-font/A.ttf").unwrap(),
            base.join("local-fonts/A.ttf")
        );
    }

    /// Fonts that vtium itself or kbd installed are system fonts already,
    /// as a package's are, so none is copied into the system fonts folder
    /// as a duplicate.
    #[test]
    fn vtium_s_own_fonts_and_kbd_s_console_fonts_are_not_installed_again() {
        let base = base("system-font-owned");
        for (folder, said) in [
            ("vtium-fonts", "vtium installed this font in "),
            ("console-fonts", "kbd installed this console font in "),
        ] {
            let font = base.join(folder).join("A.psf");
            std::fs::create_dir_all(font.parent().unwrap()).unwrap();
            std::fs::write(&font, b"\x36\x04").unwrap();
            let why = SystemFont::read(&font, &targets_in(&base)).unwrap_err();
            assert!(why.contains(said), "{why}");
            assert!(why.contains("so it is a system font already"), "{why}");
        }
        let system: Vec<PathBuf> = owned_font_folders(&Targets::system())
            .into_iter()
            .map(|(p, _)| p)
            .collect();
        for folder in [
            "/usr/share/fonts",
            "/usr/share/vtium/fonts",
            "/usr/share/kbd/consolefonts",
            "/usr/lib/kbd/consolefonts",
            "/lib/kbd/consolefonts",
            "/usr/share/consolefonts",
        ] {
            assert!(
                system.contains(&PathBuf::from(folder)),
                "{folder}: {system:?}"
            );
        }
    }

    /// The system's directories are decided in one place: only the
    /// system's configuration directory and frits' directory together
    /// install through sudo into the system's folders. A trial that names
    /// its own frits' directory beside `/etc/vtium` installs as the user,
    /// and so writes its fonts and its batch file beside its own files,
    /// never into `/usr/local/share/fonts`.
    #[test]
    fn the_system_s_directories_are_the_system_s_configdir_and_frits_together() {
        let trial = Targets {
            configdir: crate::places::default_configdir(),
            frits: Ok(PathBuf::from("/tmp/my-frits")),
            vtium: VTIUM.into(),
        };
        assert_eq!(route(&trial, &"sudo".into()), Route::User);
        assert!(!trial.is_system());
        assert_eq!(local_fonts(&trial), trial.configdir.join("local-fonts"));
        assert_eq!(package_fonts(&trial), trial.configdir.join("package-fonts"));
        assert_eq!(
            crate::batch::batch_file(&trial),
            trial.configdir.join("batch.conf")
        );
        let system = Targets::system();
        assert!(system.is_system());
        assert_eq!(route(&system, &"sudo".into()), Route::Sudo("sudo".into()));
        assert_eq!(local_fonts(&system), Path::new("/usr/local/share/fonts"));
    }

    #[test]
    fn a_system_font_has_the_name_of_a_font_file() {
        for yes in ["A.ttf", "ter-v16n.psf.gz", "My Font.otf"] {
            assert!(valid_font_name(yes), "{yes}");
            assert!(known(&format!("system-font/{yes}")), "{yes}");
        }
        for no in [
            "",
            ".hidden.ttf",
            "a/b.ttf",
            "notes.txt",
            "a\u{1b}.ttf",
            "fonts.dir",
        ] {
            assert!(!valid_font_name(no), "{no:?}");
        }
        assert!(!known("system-font/../vtium.conf"));
    }

    /// Each name a system font may not have is refused with its own
    /// reason.
    #[test]
    fn a_name_a_system_font_may_not_have_says_why() {
        for (name, why) in [
            (".hidden.ttf", "starts with a dot"),
            ("a\u{1b}[31m.ttf", "holds a control character"),
            ("notes.txt", "does not end like a font file's"),
            ("Font.ttf.gz", "does not end like a font file's"),
            ("a/b.ttf", "not the name of a file"),
        ] {
            let said = font_name_refusal(name).unwrap_or_default();
            assert!(said.contains(why), "{name:?}: {said}");
        }
        let long = format!("{}.ttf", "a".repeat(252));
        assert!(font_name_refusal(&long).unwrap().contains("255 bytes"));
        assert_eq!(font_name_refusal("ter-v16n.psf.gz"), None);
    }

    /// A FIFO named like a font is refused at once: vtium-config never
    /// waits for a writer that may never come.
    #[test]
    fn a_fifo_named_like_a_font_is_refused_at_once() {
        let base = base("system-font-fifo");
        let fifo = base.join("Pipe.ttf");
        rustix::fs::mknodat(
            rustix::fs::CWD,
            &fifo,
            rustix::fs::FileType::Fifo,
            Mode::from_raw_mode(0o600),
            0,
        )
        .unwrap();
        let targets = targets_in(&base);
        let (done, read) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = done.send(SystemFont::read(&fifo, &targets).map(|_| ()));
        });
        let got = read
            .recv_timeout(std::time::Duration::from_secs(10))
            .expect("reading a FIFO waited on a writer");
        assert!(got.unwrap_err().contains("not a regular file"));
    }

    /// A font that a package installed is a system font already, also
    /// through a link to it, so it is never installed a second time.
    #[test]
    fn a_packages_own_font_is_not_installed_again() {
        let base = base("system-font-packaged");
        let packaged = base.join("package-fonts/TTF/Theirs.ttf");
        std::fs::create_dir_all(packaged.parent().unwrap()).unwrap();
        std::fs::write(&packaged, b"OTTO").unwrap();
        let link = base.join("Linked.ttf");
        std::os::unix::fs::symlink(&packaged, &link).unwrap();
        for source in [&packaged, &link] {
            let why = SystemFont::read(source, &targets_in(&base)).unwrap_err();
            assert!(why.contains("a system font already"), "{why}");
        }
        assert_eq!(
            package_fonts(&Targets::system()),
            Path::new("/usr/share/fonts")
        );
    }

    /// `apply` never follows a link inside the draft: neither a
    /// `system-font` folder that is a link, nor a font in it that is one.
    #[test]
    fn a_system_font_that_is_a_link_is_refused() {
        let base = base("system-font-link");
        let elsewhere = base.join("elsewhere");
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::fs::write(elsewhere.join("A.ttf"), b"OTTO").unwrap();
        // the folder is a link
        let dir = base.join("draft-folder");
        std::fs::create_dir_all(&dir).unwrap();
        std::os::unix::fs::symlink(&elsewhere, dir.join("system-font")).unwrap();
        std::fs::write(dir.join(MANIFEST), "write\tsystem-font/A.ttf\tnew\n").unwrap();
        let why = apply(
            &dir,
            &targets_in(&base),
            &no_helper(),
            &runtime_dir(),
            &mut Vec::new(),
        )
        .unwrap_err();
        assert!(why.starts_with("system-font: "), "{why}");
        // the font is a link
        let dir = base.join("draft-file");
        std::fs::create_dir_all(dir.join("system-font")).unwrap();
        std::os::unix::fs::symlink(elsewhere.join("A.ttf"), dir.join("system-font/A.ttf")).unwrap();
        std::fs::write(dir.join(MANIFEST), "write\tsystem-font/A.ttf\tnew\n").unwrap();
        let why = apply(
            &dir,
            &targets_in(&base),
            &no_helper(),
            &runtime_dir(),
            &mut Vec::new(),
        )
        .unwrap_err();
        assert!(why.starts_with("system-font/A.ttf"), "{why}");
        assert!(!base.join("local-fonts").exists());
    }

    /// A draft may install a system font beside its other files: `apply`
    /// reads the font and asks the font helper about it, where it once
    /// refused such a draft for its shape, and writes nothing when the
    /// helper refuses the font.
    #[test]
    fn a_system_font_travels_beside_the_draft_s_other_files() {
        let base = base("system-font-beside");
        let dir = base.join("draft");
        std::fs::create_dir_all(dir.join("system-font")).unwrap();
        std::fs::write(dir.join("system-font/A.ttf"), b"OTTO").unwrap();
        std::fs::write(dir.join("vtium.conf"), "font-size = 12\n").unwrap();
        std::fs::write(
            dir.join(MANIFEST),
            "write\tsystem-font/A.ttf\tnew\nwrite\tvtium.conf\tnew\n",
        )
        .unwrap();
        let why = apply(
            &dir,
            &targets_in(&base),
            &no_helper(),
            &runtime_dir(),
            &mut Vec::new(),
        )
        .unwrap_err();
        assert!(why.starts_with("system-font/A.ttf"), "{why}");
        assert!(!base.join("local-fonts").exists());
        assert!(!base.join("vtium.conf").exists());
    }

    /// A font helper that cannot start, for the checks that refuse a draft
    /// before any font is read.
    fn no_helper() -> Helper {
        Helper::at("/nonexistent/vtium-config")
    }

    /// `apply` installs only a font the font helper describes, so a font
    /// whose helper cannot start is refused, and nothing is written. The
    /// integration tests drive the real helper.
    #[test]
    fn a_system_font_the_font_helper_cannot_describe_is_refused() {
        let base = base("system-font-text");
        let dir = base.join("draft");
        std::fs::create_dir_all(dir.join("system-font")).unwrap();
        std::fs::write(dir.join("system-font/A.ttf"), b"OTTO").unwrap();
        std::fs::write(dir.join(MANIFEST), "write\tsystem-font/A.ttf\tnew\n").unwrap();
        let why = apply(
            &dir,
            &targets_in(&base),
            &no_helper(),
            &runtime_dir(),
            &mut Vec::new(),
        )
        .unwrap_err();
        assert!(
            why.starts_with("system-font/A.ttf: vtium-config does not install this file as a system font, because the font helper gave no description of it: cannot start the font helper /nonexistent/vtium-config: "),
            "{why}"
        );
        assert!(!base.join("local-fonts").exists());
    }

    /// The font helper runs as `nobody` when `apply` runs as root, as
    /// `/etc/passwd` names it, and never as an account with uid or gid 0.
    #[test]
    fn the_font_helper_runs_as_nobody_from_passwd() {
        let passwd =
            "root:x:0:0::/root:/bin/bash\nnobody:x:65534:65534:Nobody:/:/usr/bin/nologin\n";
        assert_eq!(nobody(passwd), Some((65534, 65534)));
        assert_eq!(nobody("root:x:0:0::/root:/bin/bash\n"), None);
        assert_eq!(nobody("nobody:x:0:65534::/:/bin/false\n"), None);
        assert_eq!(nobody("nobody:x:65534:0::/:/bin/false\n"), None);
        assert_eq!(nobody("nobody:x:many:65534::/:/bin/false\n"), None);
    }

    /// The names a test's name source gives, in turn, and then `last`.
    fn names(list: &'static [&'static str]) -> impl FnMut() -> String {
        let mut it = list.iter();
        move || (*it.next().unwrap_or(&"last")).to_owned()
    }

    fn euid() -> u32 {
        rustix::process::geteuid().as_raw()
    }

    /// The entries of `dir`, sorted.
    fn entries_of(dir: &Path) -> Vec<String> {
        let mut out: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        out.sort();
        out
    }

    /// A name a local user made first, as this same user and with the
    /// check's own mode, is never taken as the check's directory: its
    /// files are not the check's, and the next name is tried.
    #[test]
    fn a_name_already_taken_is_never_reused() {
        let base = base("taken");
        let taken = base.join("vtium-config-apply-taken");
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&taken)
            .unwrap();
        std::fs::write(taken.join("vtium.conf"), "planted\n").unwrap();
        let scratch = Scratch::new(&base, &mut names(&["taken", "free"]), euid()).unwrap();
        assert_eq!(scratch.path, base.join("vtium-config-apply-free"));
        scratch.write("vtium.conf", b"checked\n").unwrap();
        assert_eq!(
            std::fs::read_to_string(taken.join("vtium.conf")).unwrap(),
            "planted\n"
        );
        drop(scratch);
        assert_eq!(entries_of(&base), ["vtium-config-apply-taken"]);
        // every name taken: the check refuses, and leaves what it found
        let why = Scratch::new(&base, &mut || "taken".to_owned(), euid())
            .err()
            .expect("no free name");
        assert!(why.contains("no free directory"), "{why}");
        assert_eq!(entries_of(&base), ["vtium-config-apply-taken"]);
    }

    /// A directory made but not held, here one whose owner is not the uid
    /// asked for, is removed, so a failed check leaves nothing under
    /// `/tmp`.
    #[test]
    fn a_directory_made_but_not_held_is_removed() {
        let base = base("not-held");
        let why = Scratch::new(&base, &mut names(&["made"]), euid().wrapping_add(1))
            .err()
            .expect("another owner's directory is not held");
        assert!(
            why.contains("is not a directory this process made"),
            "{why}"
        );
        assert!(entries_of(&base).is_empty(), "{:?}", entries_of(&base));
    }

    /// Root's change, installed at once: the draft goes into a directory of
    /// its own and through apply's steps, its files land in the targets,
    /// the directory is gone afterwards, and a failing check writes
    /// nothing. Run as the user, apply takes the user's own draft.
    #[test]
    fn root_s_change_installs_through_a_draft_of_its_own_and_leaves_nothing_behind() {
        use crate::draft::FileEdit;
        let base = trusted_base("install-now");
        let etc = base.join("etc");
        let fonts = etc.join("fonts");
        std::fs::create_dir_all(&fonts).unwrap();
        std::fs::write(etc.join("vtium.conf"), "font-size=12\n").unwrap();
        let drafts = base.join("drafts");
        std::fs::create_dir(&drafts).unwrap();
        let run = base.join("run");
        std::fs::DirBuilder::new().mode(0o700).create(&run).unwrap();
        let runtime = Ok(run.clone());
        let targets = |vtium: &str| Targets {
            configdir: etc.clone(),
            frits: Ok(fonts.clone()),
            vtium: vtium.into(),
        };
        let scratch = || Scratch::new(&drafts, &mut scratch_name, euid()).unwrap();
        let plan = |frit: &str, conf: &str| Plan {
            after: Default::default(),
            files: vec![
                FileEdit {
                    path: fonts.join("mine.vtfrit"),
                    old: None,
                    new: frit.to_owned(),
                },
                FileEdit {
                    path: etc.join("vtium.conf"),
                    old: Some("font-size=12\n".to_owned()),
                    new: conf.to_owned(),
                },
            ],
            removals: Vec::new(),
            system_fonts: Vec::new(),
            accepts: Accepts::Nothing,
        };
        // a check that fails, the console's or the frit reader's, writes
        // nothing
        let mut out = Vec::new();
        let refused = install_under(
            scratch(),
            &plan("source=builtin:unifont\n", "font-size=13\n"),
            &targets("/bin/false"),
            &no_helper(),
            &runtime,
            &mut out,
        );
        assert!(refused.is_err(), "{refused:?}");
        let refused = install_under(
            scratch(),
            &plan("colour=red\n", "font-size=13\n"),
            &targets("/bin/true"),
            &no_helper(),
            &runtime,
            &mut out,
        );
        assert!(refused.is_err(), "{refused:?}");
        assert!(!fonts.join("mine.vtfrit").exists());
        assert_eq!(
            std::fs::read_to_string(etc.join("vtium.conf")).unwrap(),
            "font-size=12\n"
        );
        assert!(entries_of(&drafts).is_empty(), "{:?}", entries_of(&drafts));
        // a set named as a set of the catalog's category folders is not
        // installed, because a name stays unique across every folder
        // (ADR-1204 D9)
        let console = fonts.join("console");
        std::fs::create_dir(&console).unwrap();
        std::fs::write(console.join("mine.vtfrit"), "source=builtin:unifont\n").unwrap();
        let refused = install_under(
            scratch(),
            &plan("source=builtin:unifont\n", "font-size=13\n"),
            &targets("/bin/true"),
            &no_helper(),
            &runtime,
            &mut out,
        );
        let why = refused.unwrap_err();
        assert!(why.contains("already installed as"), "{why}");
        assert!(!fonts.join("mine.vtfrit").exists());
        std::fs::remove_dir_all(&console).unwrap();
        // a change every check takes lands in the targets
        let written = install_under(
            scratch(),
            &plan("source=builtin:unifont\n", "font-size=13\n"),
            &targets("/bin/true"),
            &no_helper(),
            &runtime,
            &mut out,
        );
        assert_eq!(written, Ok(true), "{}", String::from_utf8_lossy(&out));
        assert_eq!(
            std::fs::read_to_string(fonts.join("mine.vtfrit")).unwrap(),
            "source=builtin:unifont\n"
        );
        assert_eq!(
            std::fs::read_to_string(etc.join("vtium.conf")).unwrap(),
            "font-size=13\n"
        );
        assert!(entries_of(&drafts).is_empty(), "{:?}", entries_of(&drafts));
        assert!(entries_of(&run).is_empty(), "{:?}", entries_of(&run));
    }

    /// The review's case: the frits' directory `open/l/fonts` is reached
    /// through a link `l` in a folder `open` that others can write, so
    /// whoever can write `open` can point `l` elsewhere. The console refuses
    /// every font set there, and apply refuses the directory the same way,
    /// naming `open`. Once `open` is closed to others, apply holds the
    /// directory, and a frit it installs and one it removes after `l` moves
    /// still act in the folder it checked.
    #[test]
    fn a_frits_directory_reached_through_a_link_in_an_open_folder_is_refused() {
        use std::os::unix::fs::PermissionsExt;
        let trust = vtium_settings::Trust::running_as(euid());
        let base = trusted_base("link-in-open");
        let open = base.join("open");
        std::fs::create_dir(&open).unwrap();
        std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o777)).unwrap();
        for d in ["real/fonts", "evil/fonts"] {
            std::fs::create_dir_all(base.join(d)).unwrap();
        }
        std::os::unix::fs::symlink(base.join("real"), open.join("l")).unwrap();
        let path = open.join("l/fonts");
        std::fs::write(
            base.join("real/fonts/old.vtfrit"),
            "source=builtin:unifont\n",
        )
        .unwrap();
        std::fs::write(
            base.join("evil/fonts/old.vtfrit"),
            "source=builtin:unifont\n",
        )
        .unwrap();
        let console = vtium_settings::inspect(&path.join("old.vtfrit"), &trust)
            .unwrap()
            .unwrap();
        assert!(console.trusted.is_err(), "the console refuses the frit");
        let why = FritsDir::open(&path)
            .err()
            .expect("apply refuses the directory");
        assert!(
            why.contains("so the install writes none there: other users can change")
                && why.contains(&format!("{:?}", open.display().to_string())),
            "{why}"
        );
        std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o755)).unwrap();
        let held = FritsDir::open(&path).unwrap();
        // the link moves after the check
        std::fs::remove_file(open.join("l")).unwrap();
        std::os::unix::fs::symlink(base.join("evil"), open.join("l")).unwrap();
        held.install(&path.join("new.vtfrit"), b"source=builtin:unscii-8\n")
            .unwrap();
        held.remove(&path.join("old.vtfrit")).unwrap();
        assert_eq!(
            entries_of(&base.join("real/fonts")),
            ["new.vtfrit", "old.vtfrit.bak"]
        );
        assert_eq!(entries_of(&base.join("evil/fonts")), ["old.vtfrit"]);
        // a frit replaced keeps the one it replaces as NAME.bak
        held.install(&path.join("new.vtfrit"), b"source=builtin:unifont\n")
            .unwrap();
        assert_eq!(
            std::fs::read_to_string(base.join("real/fonts/new.vtfrit.bak")).unwrap(),
            "source=builtin:unscii-8\n"
        );
        let mode = std::fs::metadata(base.join("real/fonts/new.vtfrit"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o7777, 0o644);
        // anything at the name but a regular file is refused and left
        std::os::unix::fs::symlink(
            base.join("evil/fonts/old.vtfrit"),
            base.join("real/fonts/link.vtfrit"),
        )
        .unwrap();
        let why = held
            .install(&path.join("link.vtfrit"), b"x\n")
            .unwrap_err()
            .to_string();
        assert_eq!(
            why,
            format!(
                "{} is not a regular file, so it cannot be replaced",
                path.join("link.vtfrit").display()
            )
        );
        assert!(base.join("real/fonts/link.vtfrit").is_symlink());
        assert_eq!(
            std::fs::read_to_string(base.join("evil/fonts/old.vtfrit")).unwrap(),
            "source=builtin:unifont\n"
        );
    }

    /// The security review's probe of step 2: apply checks the frits'
    /// directory before it reads an installed frit there. With the
    /// directory open to others, a link at `old.vtfrit` to a file outside
    /// is refused in the walk's words whether the manifest's hash of that
    /// file is right or wrong, so the refusal tells nothing about the
    /// file, and a FIFO at the name is refused at once. In a directory the
    /// walk approves, a link, a FIFO and a file larger than a font set may
    /// be are each refused as they are found, the same way for a right
    /// and a wrong hash, and apply never waits on the FIFO.
    #[test]
    fn step_two_reads_an_installed_frit_only_through_the_checked_directory() {
        use std::os::unix::fs::PermissionsExt;
        let base = trusted_base("step-two");
        let fonts = base.join("fonts");
        std::fs::create_dir(&fonts).unwrap();
        std::fs::create_dir(base.join("etc")).unwrap();
        let secret = base.join("secret");
        std::fs::write(&secret, "the secret\n").unwrap();
        std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o600)).unwrap();
        let targets = Targets {
            configdir: base.join("etc"),
            frits: Ok(fonts.clone()),
            vtium: "/bin/true".into(),
        };
        let draft = base.join("draft");
        std::fs::create_dir(&draft).unwrap();
        let runtime = Ok(base.to_path_buf());
        // apply in a thread of its own, so a read that blocks fails the
        // test instead of hanging it
        let run = |was: &str| {
            std::fs::write(
                draft.join(MANIFEST),
                format!("remove\tfonts/old.vtfrit\t{was}\n"),
            )
            .unwrap();
            let (tx, rx) = std::sync::mpsc::channel();
            let (d, t, r) = (draft.clone(), targets.clone(), runtime.clone());
            std::thread::spawn(move || {
                let _ = tx.send(apply(&d, &t, &no_helper(), &r, &mut Vec::new()));
            });
            rx.recv_timeout(std::time::Duration::from_secs(10))
                .expect("apply returns without waiting on the frit")
        };
        let right = hash(b"the secret\n");
        let wrong = hash(b"a guess\n");
        let open_to_others = format!(
            "vtium reads no font set in {}, so the install writes none there: other users can change",
            fonts.display()
        );
        let not_regular = format!(
            "{} is not a regular file, so the install does not read or replace it",
            fonts.join("old.vtfrit").display()
        );
        let release = |fifo: &Path| {
            // a reader stuck on the FIFO returns once a writer opens it
            drop(rustix::fs::open(
                fifo,
                OFlags::WRONLY | OFlags::NONBLOCK,
                Mode::empty(),
            ));
        };
        for mode in [0o777, 0o755] {
            std::fs::set_permissions(&fonts, std::fs::Permissions::from_mode(mode)).unwrap();
            let expected = if mode == 0o777 {
                &open_to_others
            } else {
                &not_regular
            };
            std::os::unix::fs::symlink(&secret, fonts.join("old.vtfrit")).unwrap();
            let (a, b) = (run(&right), run(&wrong));
            assert_eq!(a, b, "a right and a wrong hash read alike");
            let why = a.unwrap_err();
            assert!(why.starts_with(expected.as_str()), "{why}");
            std::fs::remove_file(fonts.join("old.vtfrit")).unwrap();
            let fifo = fonts.join("old.vtfrit");
            rustix::fs::mknodat(
                rustix::fs::CWD,
                &fifo,
                FileType::Fifo,
                Mode::from_raw_mode(0o644),
                0,
            )
            .unwrap();
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&right)));
            release(&fifo);
            let why = got.unwrap().unwrap_err();
            assert!(why.starts_with(expected.as_str()), "{why}");
            std::fs::remove_file(&fifo).unwrap();
        }
        // a file larger than a font set may be is not read whole
        let big = vec![b'#'; FRIT_BYTES_MAX + 1];
        std::fs::write(fonts.join("old.vtfrit"), &big).unwrap();
        let why = run(&hash(&big)).unwrap_err();
        assert!(why.contains("is larger than a font set may be"), "{why}");
        assert_eq!(entries_of(&fonts), ["old.vtfrit"]);
    }

    /// A frit that becomes a FIFO between apply's look at the name and its
    /// open is refused once it is open, so apply never hashes what the
    /// FIFO gives as if it were the frit.
    #[test]
    fn a_frit_replaced_between_the_look_and_the_open_is_refused() {
        let base = trusted_base("look-then-open");
        let fonts = base.join("fonts");
        std::fs::create_dir(&fonts).unwrap();
        let old = fonts.join("old.vtfrit");
        std::fs::write(&old, "source=builtin:unifont\n").unwrap();
        let held = FritsDir::open(&fonts).unwrap();
        let swapped = held.installed_after(&old, || {
            std::fs::remove_file(&old).unwrap();
            rustix::fs::mknodat(
                rustix::fs::CWD,
                &old,
                FileType::Fifo,
                Mode::from_raw_mode(0o644),
                0,
            )
            .unwrap();
        });
        assert_eq!(
            swapped,
            Err(format!(
                "{} is not a regular file, so the install does not read or replace it",
                old.display()
            ))
        );
    }

    /// The re-review's probe of a new frit's name: apply looks the name up
    /// in the catalog's folders through the frits' directory it holds
    /// open, without following a link. A link at `console/probe.vtfrit`
    /// gives the same refusal whether the file it points to exists or not,
    /// and so does a category folder that is itself a link, whether or not
    /// the folder behind it holds the name. Nothing is installed.
    #[test]
    fn a_new_frit_s_name_is_looked_up_in_the_catalog_without_following_a_link() {
        use std::os::unix::fs::symlink;
        let base = trusted_base("unheld");
        let fonts = base.join("fonts");
        std::fs::create_dir_all(fonts.join("console")).unwrap();
        std::fs::create_dir(base.join("etc")).unwrap();
        let secret = base.join("secret");
        std::fs::write(&secret, "the secret\n").unwrap();
        let elsewhere = base.join("elsewhere");
        std::fs::create_dir(&elsewhere).unwrap();
        let targets = Targets {
            configdir: base.join("etc"),
            frits: Ok(fonts.clone()),
            vtium: "/bin/true".into(),
        };
        let draft = base.join("draft");
        std::fs::create_dir_all(draft.join("fonts")).unwrap();
        std::fs::write(
            draft.join("fonts/probe.vtfrit"),
            "source=builtin:unscii-8\n",
        )
        .unwrap();
        std::fs::write(draft.join(MANIFEST), "write\tfonts/probe.vtfrit\tnew\n").unwrap();
        let run = || {
            let got = apply(
                &draft,
                &targets,
                &no_helper(),
                &Ok(base.to_path_buf()),
                &mut Vec::new(),
            );
            let installed = fonts.join("probe.vtfrit").exists();
            let _ = std::fs::remove_file(fonts.join("probe.vtfrit"));
            (got, installed)
        };
        let link = fonts.join("console/probe.vtfrit");
        symlink(&secret, &link).unwrap();
        let to_a_file = run();
        std::fs::remove_file(&link).unwrap();
        symlink(base.join("missing"), &link).unwrap();
        let to_nothing = run();
        assert_eq!(to_a_file, to_nothing, "a link's target changes nothing");
        let why = to_a_file.0.unwrap_err();
        assert_eq!(
            why,
            format!(
                "The font set probe is already installed as {}, a set of vtium's catalog. Give your font set another name.",
                link.display()
            )
        );
        assert!(!to_a_file.1);
        std::fs::remove_file(&link).unwrap();
        // a category folder that is a link, to a folder that holds the
        // name and to one that does not
        let code = fonts.join("code");
        symlink(&elsewhere, &code).unwrap();
        std::fs::write(elsewhere.join("probe.vtfrit"), "source=builtin:unifont\n").unwrap();
        let holding = run();
        std::fs::remove_file(elsewhere.join("probe.vtfrit")).unwrap();
        let empty = run();
        assert_eq!(
            holding, empty,
            "what the linked folder holds changes nothing"
        );
        let why = holding.0.unwrap_err();
        assert!(
            why.starts_with(&format!(
                "The catalog folder {} is a symbolic link.",
                code.display()
            )),
            "{why}"
        );
        assert!(!holding.1);
    }

    /// The system's names cannot be told in advance from the process's id
    /// or a count, so a local user cannot make them all first.
    #[test]
    fn the_system_s_names_are_not_predictable() {
        let pid = std::process::id().to_string();
        let drawn: Vec<String> = (0..8).map(|_| scratch_name()).collect();
        for name in &drawn {
            assert_eq!(name.len(), 16, "{name}");
            assert!(name.bytes().all(|b| b.is_ascii_hexdigit()), "{name}");
            assert!(!name.contains(&pid), "{name}");
        }
        let mut unique = drawn.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), drawn.len(), "{drawn:?}");
    }
}
