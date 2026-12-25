//! Where vtium-config reads and saves: the directories and programs the
//! command line names, the defaults of the directory of vtium.conf and the
//! drafts' directory, and the bounded read of a configuration file. The
//! commands and the TUI share them.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// This binary, by the path it was installed at: what sudo runs for
/// `apply`, what the TUI starts its programs through, and where the font
/// helper is found beside it ([`font_helper`]). `None` when the kernel
/// cannot say.
pub fn this_program() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .map(|exe| installed_at(exe, |p| p.is_file()))
}

/// The name of the font helper's program, which a package installs
/// beside vtium-config.
pub const FONT_HELPER: &str = "vtium-font-helper"; // not on screen: a file name

/// The font helper that vtium-config starts for its previews, its font
/// lists and the checks of `apply`: `vtium-font-helper` beside this
/// binary, where a package installs both and cargo builds both. Where the
/// kernel cannot say where this binary is, the program the console is
/// built to start ([`vtium_settings::keys::HELPER_PROGRAM`]). A test build
/// starts the one that `VTIUM_TEST_FONT_HELPER` names, where it is set.
pub fn font_helper() -> PathBuf {
    let helper = this_program()
        .and_then(|exe| exe.parent().map(|dir| dir.join(FONT_HELPER)))
        .unwrap_or_else(|| PathBuf::from(vtium_settings::keys::HELPER_PROGRAM));
    #[cfg(any(test, feature = "test-hooks"))]
    let helper = given(TEST_FONT_HELPER).unwrap_or(helper);
    helper
}

/// The variable that names the font helper a test build starts, by its
/// absolute path, so that vtium-config's tests run with a font helper
/// built elsewhere.
///
/// References:
/// - ADR-1515: code that only tests name stays out of the shipped build.
#[cfg(any(test, feature = "test-hooks"))]
pub const TEST_FONT_HELPER: &str = "VTIUM_TEST_FONT_HELPER"; // not on screen: a variable only test builds read

/// The program that a test run names in the variable `variable`, `None`
/// where it is not set or is empty.
#[cfg(any(test, feature = "test-hooks"))]
pub fn given(variable: &str) -> Option<PathBuf> {
    std::env::var_os(variable)
        .filter(|program| !program.is_empty())
        .map(PathBuf::from)
}

/// What the kernel names a running binary that was deleted, after its
/// path.
const DELETED: &str = " (deleted)";

/// The path of the binary the kernel names `exe`. Once a package upgrade
/// replaces the binary under a running process, the kernel names the
/// process's program `PATH (deleted)`, which no file has; the new binary
/// at `PATH` is then the one to run, where `is_file` says one is there.
/// Otherwise `exe` as it is.
pub fn installed_at(exe: PathBuf, is_file: impl Fn(&Path) -> bool) -> PathBuf {
    let Some(path) = exe.to_str().and_then(|e| e.strip_suffix(DELETED)) else {
        return exe;
    };
    let path = PathBuf::from(path);
    if is_file(&path) { path } else { exe }
}

/// The most bytes the TUI reads of vtium.conf.
pub const CONF_MAX: u64 = 1 << 20;

/// Where the TUI reads from and saves to, as the command line names them.
#[derive(Clone, Debug)]
pub struct Paths {
    /// The directory of vtium.conf.
    pub configdir: PathBuf,
    /// The frits' directory, or why there is none.
    pub frits: crate::switch::Frits,
    /// The directory drafts go under.
    pub drafts: PathBuf,
    /// The program that runs `apply` as root: `sudo`, or a test's stand-in.
    pub sudo: OsString,
    /// The console binary `apply` checks configuration files with.
    pub vtium: OsString,
    /// The glyph helper that draws specimens and finds a frit's sources.
    pub helper: crate::specimen::Helper,
    /// sysfs, where the displays' modes and EDIDs are read: `/sys`.
    pub sys: PathBuf,
}

impl Paths {
    /// Where a save installs, as `apply` takes it.
    pub fn targets(&self) -> crate::apply::Targets {
        crate::apply::Targets {
            configdir: self.configdir.clone(),
            frits: self.frits.clone(),
            vtium: self.vtium.clone(),
        }
    }
}

/// The directory drafts go under: `$XDG_STATE_HOME/vtium/drafts`, else
/// `~/.local/state/vtium/drafts`.
pub fn default_drafts() -> PathBuf {
    let state = std::env::var_os("XDG_STATE_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".local/state")))
        .unwrap_or_else(|| PathBuf::from(".local/state"));
    state.join("vtium/drafts")
}

/// The variable that names the directory a test build takes as the
/// system's configuration directory in place of `/etc/vtium`, so a test
/// of what vtium-config does with the system's files reads and writes a
/// fixture of its own, never this machine's `/etc/vtium`.
///
/// References:
/// - ADR-1515: code that only tests name stays out of the shipped build.
#[cfg(any(test, feature = "test-hooks"))]
pub const SYSTEM_CONFIGDIR: &str = "VTIUM_CONFIG_SYSTEM_CONFIGDIR"; // not on screen: a variable only test builds read

/// The directory a test build takes as the system's configuration
/// directory: the one `VTIUM_CONFIG_SYSTEM_CONFIGDIR` names, `None` where it is unset
/// or empty.
#[cfg(any(test, feature = "test-hooks"))]
fn test_system() -> Option<PathBuf> {
    std::env::var_os(SYSTEM_CONFIGDIR)
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
}

/// The directory of vtium.conf, as the console's: `/etc/vtium`. A test
/// build takes the directory `VTIUM_CONFIG_SYSTEM_CONFIGDIR` names instead, where
/// the variable is set.
pub fn default_configdir() -> PathBuf {
    #[cfg(any(test, feature = "test-hooks"))]
    if let Some(dir) = test_system() {
        return dir;
    }
    PathBuf::from("/etc/vtium")
}

/// The folder of the VTs' run directories, where each running vtium has
/// its control socket: [`vtium_settings::run::RUN_DIR`]. A test build
/// never reads the host's: it takes the folder that `with_run_dir` names
/// on this thread, and with none it has no run directory, so no vtium
/// there can reload, as on a machine whose vtium is older than the
/// reload.
pub fn run_dir() -> Option<PathBuf> {
    #[cfg(any(test, feature = "test-hooks"))]
    {
        TEST_RUN_DIR.with(|dir| dir.borrow().clone())
    }
    #[cfg(not(any(test, feature = "test-hooks")))]
    {
        Some(PathBuf::from(vtium_settings::run::RUN_DIR))
    }
}

#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    static TEST_RUN_DIR: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// Runs `f` with `dir` as [`run_dir`] on this thread, in a test build, and
/// puts back the run directory that was there before.
///
/// References:
/// - ADR-1515: code that only tests name stays out of the shipped build.
#[cfg(any(test, feature = "test-hooks"))]
pub fn with_run_dir<T>(dir: &Path, f: impl FnOnce() -> T) -> T {
    let was = TEST_RUN_DIR.with(|d| d.replace(Some(dir.to_path_buf())));
    let out = f();
    TEST_RUN_DIR.with(|d| *d.borrow_mut() = was);
    out
}

/// The font sets' directory the build names, which the console reads
/// where its vtium.conf names none: [`vtium_settings::keys::FRITS`]. A
/// test build that names a system configuration directory of its own
/// (`VTIUM_CONFIG_SYSTEM_CONFIGDIR`) takes `fonts` in that directory instead.
pub fn system_frits() -> PathBuf {
    #[cfg(any(test, feature = "test-hooks"))]
    if let Some(dir) = test_system() {
        return dir.join("fonts");
    }
    PathBuf::from(vtium_settings::keys::FRITS)
}

/// The batch file the console reads, the system's:
/// [`vtium_settings::batch::BATCH_FILE`], where [`system_batch_places`]
/// reads it. So a test build that names a system configuration directory
/// of its own (`VTIUM_CONFIG_SYSTEM_CONFIGDIR`) takes `batch.conf` in that
/// directory instead.
pub fn system_batch_file() -> PathBuf {
    system_batch_places().file
}

/// Where the console reads what builds the batch on this machine:
/// [`vtium_settings::batch::Places::system`], the batch file, the files
/// that name the console font, kbd's folders and the package's fonts,
/// palettes, shaders, pointers and lists. A test build reads each of them where
/// the test lays the machine out (`test_machine_path`), so a test never
/// reads this machine's batch or builds a fresh install from this
/// machine's package.
pub fn system_batch_places() -> vtium_settings::batch::Places {
    let places = vtium_settings::batch::Places::system();
    #[cfg(any(test, feature = "test-hooks"))]
    let places = batch_read_at(places, &test_machine_path);
    places
}

/// The record of the files the package shipped, which `activate-shipped`
/// keeps: [`vtium_settings::batch::RECORD`], or in a test build the path a
/// test lays the machine out at, as [`system_batch_places`] reads.
///
/// References:
/// - ADR-1205 D4, "An upgrade activates what the package newly ships": the record of known files.
pub fn system_shipped_record() -> PathBuf {
    let record = PathBuf::from(vtium_settings::batch::RECORD);
    #[cfg(any(test, feature = "test-hooks"))]
    let record = test_machine_path(&record);
    record
}

/// One of this machine's files that vtium-config reads or writes outside
/// the folders the command line names, such as the journal's socket:
/// `path` itself, or in a test build the path a test lays the machine
/// out at (`test_machine_path`), so a test never reaches this machine's
/// file.
///
/// References:
/// - ADR-1515: code that only tests name stays out of the shipped build.
pub fn machine_file(path: &Path) -> PathBuf {
    #[cfg(any(test, feature = "test-hooks"))]
    let path = &test_machine_path(path);
    path.to_path_buf()
}

/// The vtium.conf whose switch lets a macro play live, and the trust it
/// is read under: the installed [`vtium_settings::CONF_FILE`], under
/// root's check, whatever `--configdir` names, so a folder of the
/// person's choice cannot lift the lock. A test build reads the
/// vtium.conf where the test lays the machine out (`test_machine_path`),
/// which the test's own user owns, so a test's result never depends on
/// this machine's vtium.conf.
///
/// References:
/// - ADR-1208 D5: the lock is read from the installed vtium.conf.
/// - ADR-1515: code that only tests name stays out of the shipped build.
pub fn live_lock() -> (PathBuf, vtium_settings::Trust) {
    let conf = PathBuf::from(vtium_settings::CONF_FILE);
    #[cfg(any(test, feature = "test-hooks"))]
    {
        let at = test_machine_path(&conf);
        if at != conf
            && let Some(dir) = at.parent()
        {
            let me = rustix::process::geteuid().as_raw();
            let trust = vtium_settings::Trust::running_as(me).below(dir);
            return (at, trust);
        }
    }
    (conf, vtium_settings::Trust::ROOT)
}

/// The places of the batch `places`, each read at `at` of it, as a test
/// build reads them.
#[cfg(any(test, feature = "test-hooks"))]
fn batch_read_at(
    places: vtium_settings::batch::Places,
    at: &dyn Fn(&Path) -> PathBuf,
) -> vtium_settings::batch::Places {
    vtium_settings::batch::Places {
        file: at(&places.file),
        vconsole_conf: at(&places.vconsole_conf),
        cmdline: at(&places.cmdline),
        fonts: at(&places.fonts),
        palettes: at(&places.palettes),
        shaders: at(&places.shaders),
        pointers: at(&places.pointers),
        console_font_folders: places.console_font_folders.iter().map(|f| at(f)).collect(),
    }
}

/// The variable that names the folder a test build takes as the root of
/// this machine's folders, the ones vtium-config finds resources in, such
/// as `/usr/share/fonts`, kbd's console-font folders and
/// `/usr/share/icons`. A test that runs the binary lays out the fonts and
/// files it expects under that folder, so the screen it checks is the
/// same on every machine that runs it.
///
/// References:
/// - ADR-1515: code that only tests name stays out of the shipped build.
#[cfg(any(test, feature = "test-hooks"))]
pub const SYSTEM_ROOT: &str = "VTIUM_CONFIG_SYSTEM_ROOT"; // not on screen: a variable only test builds read

/// The path a test build reads for `path`, an absolute path of this
/// machine's folders, with the directory `VTIUM_CONFIG_SYSTEM_CONFIGDIR`
/// names and the folder `VTIUM_CONFIG_SYSTEM_ROOT` names
/// (`machine_path`).
#[cfg(any(test, feature = "test-hooks"))]
pub fn test_machine_path(path: &Path) -> PathBuf {
    let root = std::env::var_os(SYSTEM_ROOT)
        .filter(|d| !d.is_empty())
        .map(PathBuf::from);
    machine_path(path, test_system().as_deref(), root.as_deref())
}

/// The path a test build reads for `path`, an absolute path of this
/// machine's folders: under `/etc/vtium`, the same path in `configdir`,
/// where the test names a system configuration directory; else the same
/// path under `root`, where the test names a root; else `path` itself.
#[cfg(any(test, feature = "test-hooks"))]
fn machine_path(path: &Path, configdir: Option<&Path>, root: Option<&Path>) -> PathBuf {
    if let Some(dir) = configdir
        && let Ok(rest) = path.strip_prefix("/etc/vtium")
    {
        return dir.join(rest);
    }
    match (root, path.strip_prefix("/")) {
        (Some(root), Ok(rest)) => root.join(rest),
        _ => path.to_path_buf(),
    }
}

/// A configuration file's text, `None` when it does not exist.
pub fn read_conf(path: &Path) -> Result<Option<String>, String> {
    use std::io::Read;
    let file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut bytes = Vec::new();
    file.take(CONF_MAX.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > CONF_MAX {
        return Err(crate::words::too_large(
            &path.display().to_string(),
            CONF_MAX,
        ));
    }
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| crate::words::not_utf8(&path.display().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A binary an upgrade replaced runs from its path when a new binary
    /// is there; with none there, and for a binary still in place, the
    /// kernel's name stays as it is.
    #[test]
    fn a_replaced_binary_runs_from_the_path_it_was_installed_at() {
        let there = |p: &Path| p == Path::new("/usr/bin/vtium-config");
        let deleted = PathBuf::from("/usr/bin/vtium-config (deleted)");
        assert_eq!(
            installed_at(deleted.clone(), there),
            PathBuf::from("/usr/bin/vtium-config")
        );
        assert_eq!(installed_at(deleted.clone(), |_| false), deleted);
        let running = PathBuf::from("/usr/bin/vtium-config");
        assert_eq!(installed_at(running.clone(), there), running);
    }

    /// A test build reads each place of the batch where the test lays
    /// the machine out, so the folders of lists beside the batch file and
    /// beside the package's fonts are the test's too.
    #[test]
    fn a_test_build_reads_the_batch_where_the_test_lays_the_machine_out() {
        let system = vtium_settings::batch::Places::system();
        let etc = Path::new("/t/etc");
        let root = Path::new("/t/machine");
        let read = batch_read_at(system.clone(), &|p| machine_path(p, Some(etc), Some(root)));
        assert_eq!(read.file, etc.join("batch.conf"));
        assert_eq!(read.admin_lists(), etc.join("batch.d"));
        assert_eq!(read.vconsole_conf, root.join("etc/vconsole.conf"));
        assert_eq!(read.cmdline, root.join("proc/cmdline"));
        for (was, now) in [
            (&system.fonts, &read.fonts),
            (&system.palettes, &read.palettes),
            (&system.pointers, &read.pointers),
        ]
        .into_iter()
        .chain(
            system
                .console_font_folders
                .iter()
                .zip(&read.console_font_folders),
        ) {
            assert_eq!(*now, root.join(was.strip_prefix("/").unwrap_or(was)));
        }
        assert_eq!(
            read.console_font_folders.len(),
            system.console_font_folders.len()
        );
        assert!(read.package_lists().starts_with(root));
    }

    /// A test build reads a machine's path in the test's system
    /// configuration directory where the path is under `/etc/vtium`, under
    /// the test's root otherwise, and as it is where the test names
    /// neither.
    #[test]
    fn a_test_build_reads_the_machine_where_the_test_lays_it_out() {
        let etc = Path::new("/t/etc");
        let root = Path::new("/t/machine");
        let at = |p: &str, c, r| machine_path(Path::new(p), c, r);
        assert_eq!(
            at("/usr/share/fonts", None, Some(root)),
            Path::new("/t/machine/usr/share/fonts")
        );
        assert_eq!(
            at("/etc/vtium/batch.conf", Some(etc), Some(root)),
            Path::new("/t/etc/batch.conf")
        );
        assert_eq!(
            at("/etc/vtium/batch.conf", None, Some(root)),
            Path::new("/t/machine/etc/vtium/batch.conf")
        );
        assert_eq!(
            at("/etc/vconsole.conf", Some(etc), Some(root)),
            Path::new("/t/machine/etc/vconsole.conf")
        );
        assert_eq!(
            at("/usr/share/fonts", Some(etc), None),
            Path::new("/usr/share/fonts")
        );
        assert_eq!(
            at("/usr/share/fonts", None, None),
            Path::new("/usr/share/fonts")
        );
    }
}
