//! Opens vtium-config's TUI in the caller's own terminal on the machines
//! its screen goldens draw, so the maintainer can move through the screens
//! the goldens show:
//!
//! ```text
//! tui-demo draft ROOT
//! tui-demo large ROOT
//! tui-demo book ROOT
//! ```
//!
//! The TUI runs in this process, as the binary runs it: the six tabs that
//! `vtium_config::start::tabs` builds, in vtium-config-tui's shell, on this
//! terminal. `draft` opens it on the screen map's machine from
//! vtium-config-core's fixtures, with the configuration workstation open
//! as a draft with one change not saved. `large` opens it on the large
//! machine, with forty displays, sixty inputs, twelve configurations and
//! thirty versions. `book` opens it on the laptop padnoir of the design
//! notes book at the start of its chapter 1, whose Save installs the
//! configuration in memory, puts the version it replaces in History and
//! checks the fonts again, as the book's screens show. Each machine's
//! drafts live on a desk kept in memory, so a change, a new configuration
//! or a rename lasts until the TUI leaves. The demo has no font helper, so
//! the previews show their written form. The install of a system font and
//! Edit as text say that the demo cannot run them, and so do Save and the
//! check on the goldens' two machines.
//!
//! Both refuse to start unless ROOT is a fresh, empty directory named by
//! its real path, neither the caller's home nor above it, and `HOME` and
//! every XDG directory lie under ROOT with no `..` in their paths, so
//! nothing the TUI writes reaches the caller's own files; and both refuse
//! to run as root. `make tui-demo` makes ROOT, sets the variables and
//! removes ROOT afterwards.

use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

use vtium_config_core::fixture;
use vtium_config_core::flowmodel::Present;
use vtium_config_core::ui::Shared;
use vtium_config_tui::live::machine::{Machine, Ready};
use vtium_tui_review::book::{self, Setup};

/// The variables that name where the TUI keeps and reads the user's files.
const HOMES: [&str; 5] = [
    "HOME",
    "XDG_CONFIG_HOME",
    "XDG_STATE_HOME",
    "XDG_DATA_HOME",
    "XDG_CACHE_HOME",
];

/// Whether `path` is absolute and climbs nowhere: no `.` or `..` in it.
fn plain(path: &Path) -> bool {
    path.is_absolute()
        && path
            .components()
            .all(|c| !matches!(c, Component::ParentDir | Component::CurDir))
}

/// Why the demo will not start with `root` as its throwaway directory, if
/// it will not: `var` reads the environment, `home` is the user's own home
/// from the password database, and `as_root` says whether the demo runs as
/// root. ROOT must be a fresh, empty directory, named by its real path and
/// neither the user's home nor a directory above it, and `HOME` and every
/// XDG directory must lie under it, named with no `..`.
fn refusal(
    root: &Path,
    var: &dyn Fn(&str) -> Option<OsString>,
    home: Option<&Path>,
    as_root: bool,
) -> Option<String> {
    if as_root {
        return Some("run the demo as yourself, never as root".into());
    }
    let shown = root.display();
    if !plain(root) {
        return Some(format!(
            "{shown}: ROOT must be an absolute path with no . or .. in it"
        ));
    }
    match std::fs::canonicalize(root) {
        Ok(real) if real == root => {}
        Ok(real) => {
            return Some(format!(
                "{shown}: ROOT must be named by its real path, {}",
                real.display()
            ));
        }
        Err(e) => return Some(format!("{shown}: {e}")),
    }
    if let Some(home) = home {
        let home = std::fs::canonicalize(home).unwrap_or_else(|_| home.to_owned());
        if home.starts_with(root) {
            return Some(format!(
                "{shown}: ROOT must not be your own home, {}, or a directory above it",
                home.display()
            ));
        }
    }
    match std::fs::read_dir(root).map(|mut entries| entries.next().is_none()) {
        Ok(true) => {}
        Ok(false) => return Some(format!("{shown}: ROOT must be a fresh, empty directory")),
        Err(e) => return Some(format!("{shown}: {e}")),
    }
    for name in HOMES {
        let under = var(name).is_some_and(|v| {
            let v = Path::new(&v);
            plain(v) && v.starts_with(root)
        });
        if !under {
            return Some(format!(
                "{name} must name a directory under {shown}, with no . or .. in it, so the demo never touches your own files"
            ));
        }
    }
    None
}

/// The home the password database gives the user `uid`, read from
/// `/etc/passwd`; `None` when it names none there.
fn own_home(uid: u32) -> Option<PathBuf> {
    let text = std::fs::read_to_string("/etc/passwd").ok()?;
    text.lines().find_map(|line| {
        let fields: Vec<&str> = line.split(':').collect();
        let home = fields.get(5)?;
        (fields.get(2)?.parse::<u32>().ok()? == uid).then(|| PathBuf::from(home))
    })
}

/// The machine the demo opens the TUI on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fixture {
    /// The screen map's machine, with workstation open as a draft.
    Draft,
    /// The large machine.
    Large,
    /// The design notes book's laptop, padnoir, as its chapter 1 starts.
    Book,
}

impl Fixture {
    fn named(name: &str) -> Option<Fixture> {
        match name {
            "draft" => Some(Fixture::Draft),
            "large" => Some(Fixture::Large),
            "book" => Some(Fixture::Book),
            _ => None,
        }
    }

    /// The shared state the TUI opens with, the fixture's machine with
    /// what `vtium check-config` finds in its open configuration, and the
    /// machine the loop reads and acts on.
    fn open(self) -> (Shared, Box<dyn Machine>) {
        let shared = match self {
            Fixture::Draft => {
                let mut shared = fixture::padnoir::shared();
                fixture::padnoir::checked(&mut shared);
                shared
            }
            Fixture::Large => {
                let mut shared = fixture::large::shared();
                fixture::large::checked(&mut shared);
                shared
            }
            Fixture::Book => {
                let (shared, machine) = book::book(Setup::chapter_one());
                return (shared, Box::new(machine));
            }
        };
        let machine = Demo(shared.present.clone());
        (shared, Box::new(machine))
    }
}

/// The fixture's machine as the loop reads it: its devices, and no font
/// to install.
struct Demo(Present);

/// Why the demo installs no font.
const NO_FONT: &str = "The demo installs no font: it runs on a fixture's machine.";

impl Machine for Demo {
    fn devices(&mut self) -> Option<Present> {
        Some(self.0.clone())
    }

    fn ready_font(&mut self, _source: &Path) -> Result<Ready, String> {
        Err(NO_FONT.to_owned())
    }

    fn install_font(&mut self) -> Result<(), String> {
        Err(NO_FONT.to_owned())
    }
}

/// Runs the TUI on `fixture` in this terminal until the person quits, and
/// returns its exit status.
fn run(fixture: Fixture) -> Result<u8, String> {
    let (shared, mut machine) = fixture.open();
    let color = vtium_config_widgets::color::enabled(&|name| std::env::var(name).ok());
    let start = vtium_config::start::Start::Tabs;
    vtium_config_tui::run_on(
        vtium_config::start::tabs(color, start),
        vtium_config::start::first_tab(start),
        shared,
        color,
        machine.as_mut(),
    )
    .map_err(|e| format!("the terminal: {e}"))
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let usage = || {
        eprintln!("usage: tui-demo draft|large|book ROOT");
        ExitCode::from(2)
    };
    let [mode, root] = args.as_slice() else {
        return usage();
    };
    let Some(fixture) = mode.to_str().and_then(Fixture::named) else {
        return usage();
    };
    let root = PathBuf::from(root);
    let as_root = rustix::process::geteuid().is_root();
    let home = own_home(rustix::process::getuid().as_raw());
    if let Some(why) = refusal(&root, &|n| std::env::var_os(n), home.as_deref(), as_root) {
        eprintln!("tui-demo: {why}");
        return ExitCode::FAILURE;
    }
    if let Some(home) = std::env::var_os("HOME")
        && let Err(e) = std::fs::create_dir_all(&home)
    {
        eprintln!("tui-demo: {}: {e}", Path::new(&home).display());
        return ExitCode::FAILURE;
    }
    match run(fixture) {
        Ok(status) => ExitCode::from(status),
        Err(why) => {
            eprintln!("tui-demo: {why}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
#[expect(clippy::expect_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    /// A fresh, empty directory of this test's own, which the test
    /// removes when it drops the guard, as it ends, whether it passes or
    /// fails.
    struct Fresh(PathBuf);

    impl std::ops::Deref for Fresh {
        type Target = Path;

        fn deref(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Fresh {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn fresh(name: &str) -> Fresh {
        let dir =
            std::env::temp_dir().join(format!("vtium-tui-demo-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the directory");
        Fresh(dir)
    }

    /// The variables the demo sets, each under `root`, with `name` set to
    /// `value` instead when it is given.
    fn vars(root: &Path, name: &str, value: Option<&str>) -> impl Fn(&str) -> Option<OsString> {
        let root = root.to_owned();
        let (name, value) = (name.to_owned(), value.map(str::to_owned));
        move |n: &str| {
            if n == name {
                return value.clone().map(OsString::from);
            }
            Some(root.join("home").join(n).into_os_string())
        }
    }

    fn refused(root: &Path, var: &dyn Fn(&str) -> Option<OsString>, home: &Path) -> bool {
        refusal(root, var, Some(home), false).is_some()
    }

    /// `draft` opens the screen map's machine on its configuration
    /// workstation, `large` the large machine on lab, and `book` the
    /// book's laptop on padnoir; no other name opens a demo.
    #[test]
    fn each_fixture_opens_its_machine() {
        let open =
            |name: &str| Fixture::named(name).map(|f| f.open().0.document().name().to_owned());
        assert_eq!(open("draft").as_deref(), Some(fixture::padnoir::NAME));
        assert_eq!(open("large").as_deref(), Some(fixture::large::NAME));
        assert_eq!(open("book").as_deref(), Some("padnoir"));
        assert_eq!(open("figure"), None);
    }

    #[test]
    fn a_fresh_empty_root_with_every_home_under_it_starts() {
        let root = fresh("ok");
        let home = Path::new("/home/someone");
        assert_eq!(
            refusal(&root, &vars(&root, "", None), Some(home), false),
            None
        );
    }

    #[test]
    fn the_demo_never_runs_as_root() {
        let root = fresh("root");
        assert!(refusal(&root, &vars(&root, "", None), None, true).is_some());
    }

    #[test]
    fn a_home_that_climbs_out_of_root_or_lies_elsewhere_is_refused() {
        let root = fresh("escape");
        let home = Path::new("/home/someone");
        let out = format!("{}/../escape", root.display());
        for name in HOMES {
            assert!(
                refused(&root, &vars(&root, name, Some(&out)), home),
                "{name} with .."
            );
            assert!(
                refused(&root, &vars(&root, name, Some("/tmp/elsewhere")), home),
                "{name}"
            );
            assert!(
                refused(&root, &vars(&root, name, None), home),
                "{name} unset"
            );
            assert!(
                refused(&root, &vars(&root, name, Some("home")), home),
                "{name} relative"
            );
        }
    }

    #[test]
    fn root_must_be_a_fresh_empty_directory() {
        let home = Path::new("/home/someone");
        let full = fresh("full");
        std::fs::write(full.join("kept"), b"x").expect("a file");
        assert!(refused(&full, &vars(&full, "", None), home), "not empty");
        let gone_parent = fresh("gone");
        let gone = gone_parent.join("missing");
        assert!(refused(&gone, &vars(&gone, "", None), home), "missing");
        let up = fresh("up");
        let dotted = up.join("x").join("..");
        std::fs::create_dir_all(up.join("x")).expect("x");
        assert!(refused(&dotted, &vars(&dotted, "", None), home), "with ..");
        let relative = Path::new("relative");
        assert!(
            refused(relative, &vars(relative, "", None), home),
            "relative"
        );
        let target = fresh("target");
        let link_parent = fresh("link-parent");
        let link = link_parent.join("link");
        symlink(&*target, &link).expect("a link");
        assert!(refused(&link, &vars(&link, "", None), home), "a link");
    }

    #[test]
    fn root_at_or_above_the_users_own_home_is_refused() {
        let base = fresh("homes");
        let home = base.join("someone");
        std::fs::create_dir_all(&home).expect("the home");
        let empty_home = fresh("empty-home");
        assert!(
            refused(&empty_home, &vars(&empty_home, "", None), &empty_home),
            "the home"
        );
        let above = fresh("above");
        let below = above.join("someone");
        assert!(
            refused(&above, &vars(&above, "", None), &below),
            "above the home"
        );
        let _ = home;
    }
}
