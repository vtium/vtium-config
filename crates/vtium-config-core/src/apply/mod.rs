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
//! confirmed a vtium.conf that wires no complete route in Save's review,
//! and `accept` and `problems` records the person's yes to the one
//! question, or an install with `--force`. A line `after` and `enable` or `restart` records the
//! person's answer to Save's question in the TUI: once every file is
//! written, `apply` enables vtium on each VT a head names, and after a yes
//! starts and restarts it there ([`crate::vts::after_apply`]). A line
//! `trial` and a VT, as `tty3`, names the VT of the console the draft was
//! saved from, where the trial of the install runs first. A line `away`
//! records that the person saved away from the console, as over
//! ssh ([`at_console`]): `apply` then runs no trial and asks no
//! running vtium to reload, so the next login on a VT takes the change.
//!
//! `apply` runs as root through `sudo vtium-config apply DIR`, or, where
//! vtium-config already runs as root, as a child of its own on a draft in
//! a folder of root's own ([`RootDraft`]), and takes no option that names
//! a path or a program (`crate::cli::root_refusal`).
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
//! 2. refuses the draft, writing nothing, when another `apply` runs, which
//!    holds the configuration directory with an exclusive lock from this
//!    step to its end; and when a file it replaces has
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
//! 4. when the draft writes vtium.conf or the batch file and a vtium with a
//!    control socket runs, first tries the candidate there (`trial`): it
//!    stages vtium.conf and the batch file under the VT's run directory,
//!    writes the files the draft adds, and writes the rest only once a
//!    person presses `k` at the machine; without `k` it writes nothing
//!    more, takes back the files it added, and fails with why. It
//!    writes the system fonts, then the color schemes, then the frits,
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
//!    and prints what became of it in lines `crate::vts` reads back. The
//!    vtium that ran a kept trial reloads them as the trial ends, whether
//!    it kept the candidate or went back before `installed` came, and each
//!    other running vtium reloads them.
//!
//! The draft stays after `apply`, so a user can run it again.
//!
//! A draft whose manifest ends with the line `preview` asks for a preview
//! of a path ([`preview`]): `apply` checks it as in steps 1 to 3, tries it
//! as in step 4 with `preview` in place of `trial`, then takes back the
//! files it added and writes nothing under `/etc`, whatever key was
//! pressed. It exits 0 where `k` was pressed, and 1 otherwise.
//!
//! References:
//! - ADR-1201 D5: the draft a save becomes, and `apply` as the privileged step.
//! - ADR-1205 D5: the system font's draft, its folder, and the trust check after the write.
//! - ADR-1205 D5, its note of 2026-11-28: a system font travels with the draft that activates it.
//! - ADR-1401 D12, its note of 2026-12-03: the trial of an install onto a running vtium.
//! - ADR-1401 D12, "A preview is a trial that always goes back": the draft of a path's preview.
//! - ADR-1403 D3: the console's own check judges vtium.conf before `apply` writes it.
//! - ADR-1403 D8: the manifest line that accepts a vtium.conf with no complete route.
//! - ADR-1403 D8, its note of 2026-11-28 on Save's last screen: the manifest line that records whether to restart vtium, and the step `apply` takes on the VTs as root.
//! - The UI spec's Fonts and looks, decision 2 (docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md): a Save away from the console installs with no trial and leaves the running sessions.

pub mod words;

mod check;
mod held;
mod install;
mod manifest;
mod owners;
pub mod preview;
mod system_font;
mod trial;

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use vtium_font::{Sha256, sha256_hex};

use crate::draft::Plan;
use crate::specimen::Helper;

pub(crate) use check::walk_problem;
pub use held::Copy;
pub use install::naming;
pub use manifest::{MANIFEST, at_console, runs_at_console, write_draft, write_preview_draft};
pub use owners::{invoking_tool, invoking_user, owner_trusted, trusted_owners};
pub use system_font::{
    Installer, Placement, SystemFont, font_name_refusal, local_fonts, owned_font_folders,
    package_fonts, valid_font_name,
};

use check::runtime_dir;
use held::Scratch;
use install::apply;

/// Runs an argv with the terminal given back for a password, and says
/// whether it succeeded, with what it printed.
pub type Runner<'a> = &'a mut dyn FnMut(&[OsString]) -> io::Result<(bool, String)>;

/// Asks the person a yes-or-no question: writes it to the writer it is
/// given, reads the answer, and says whether it is yes.
pub type Ask<'a> = &'a mut dyn FnMut(&mut dyn Write, &str) -> bool;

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

fn hash(bytes: &[u8]) -> String {
    sha256_hex(&Sha256::digest(bytes))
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
            "{}\n{}",
            crate::words::program_error(words::APPLY_TAKES),
            crate::words::TRY_HELP
        );
        return 2;
    };
    match apply(Path::new(dir), targets, helper, &runtime_dir(), out) {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(why) => {
            let _ = writeln!(
                err,
                "{}\n{}",
                crate::words::program_error(&why),
                words::NOTHING_INSTALLED
            );
            1
        }
    }
}

/// A draft for `apply` that root runs as a child of its own: written into
/// a directory of root's own under `/tmp`, which goes when this is
/// dropped, whatever the apply did. Root runs `apply` as a child, as a
/// user runs it through sudo, so the trial's wait and the signals it holds
/// never reach the process that saves.
pub struct RootDraft {
    /// The folder of root's own that holds the draft, removed when it is
    /// dropped.
    _folder: Scratch,
    draft: PathBuf,
}

impl RootDraft {
    /// The draft that installs `plan` into `targets`.
    pub fn install(plan: &Plan, targets: &Targets) -> Result<RootDraft, String> {
        RootDraft::write(|dir| write_draft(dir, plan, targets))
    }

    /// The draft that previews `plan`, a path applied to the configuration
    /// in `targets` ([`preview`]).
    pub fn preview(plan: &Plan, targets: &Targets) -> Result<RootDraft, String> {
        RootDraft::write(|dir| write_preview_draft(dir, plan, targets))
    }

    fn write(draft: impl FnOnce(&Path) -> io::Result<PathBuf>) -> Result<RootDraft, String> {
        let scratch = Scratch::system()?;
        let draft = draft(&scratch.path)
            .map_err(|e| crate::words::draft_under(scratch.path.display(), e))?;
        Ok(RootDraft {
            _folder: scratch,
            draft,
        })
    }

    /// The draft's directory, which `apply` takes.
    pub fn path(&self) -> &Path {
        &self.draft
    }

    /// The argv root runs `apply` of this draft with, `program` being
    /// this binary: `apply DIR` and no option, as sudo runs it, since
    /// `apply` as root takes no option that names a path or a program.
    pub fn argv(&self, program: &Path) -> Vec<OsString> {
        vec![program.into(), "apply".into(), self.draft.clone().into()]
    }
}

/// A file read from the draft, checked, waiting to be written, or a frit
/// waiting to be removed when `bytes` is `None`. `frit` says that the file
/// goes into the frits' directory, through the descriptor apply holds on it.
struct Staged {
    target: PathBuf,
    bytes: Option<Vec<u8>>,
    frit: bool,
}

/// The mode the install writes vtium.conf with, which the check's copy of a
/// vtium.conf the install writes carries.
const CONF_MODE: u32 = 0o644;

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test fails by panicking"
)]
mod tests;
