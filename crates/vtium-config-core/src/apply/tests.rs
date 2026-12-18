use rustix::fs::{FileType, Mode, OFlags};

use crate::draft::Accepts;
use crate::frit::FRIT_BYTES_MAX;

use super::check::*;
use super::held::*;
use super::install::fonts_only;
use super::manifest::*;
use super::system_font::*;
use super::*;
use std::collections::BTreeMap;
use std::os::fd::OwnedFd;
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

/// A run directory of a test's own with a short path, `/tmp` and a name
/// from the process and a count, removed when the test ends: a control
/// socket's path in it stays within a Unix socket's 108 bytes wherever the
/// checkout and the build's target directory sit. A test hands it to
/// `apply` through `places::with_run_dir`.
fn short_run() -> Base {
    use std::os::unix::fs::DirBuilderExt;
    static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = PathBuf::from(format!("/tmp/vtium-run-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::DirBuilder::new().mode(0o755).create(&dir).unwrap();
    Base(dir)
}

/// `apply` of `plan` into `targets`, its draft written into `scratch`,
/// which goes when it is dropped, whatever the apply did, and the private
/// folder for the check's copies made under `runtime`.
fn install_under(
    scratch: Scratch,
    plan: &Plan,
    targets: &Targets,
    helper: &Helper,
    runtime: &Result<PathBuf, String>,
    out: &mut dyn std::io::Write,
) -> Result<bool, String> {
    let draft = write_draft(&scratch.path, plan, targets)
        .map_err(|e| crate::words::draft_under(scratch.path.display(), e))?;
    apply(&draft, targets, helper, runtime, out)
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
        refused.ends_with(&format!(
            "batch.conf:2: vtium ignores this line. {}.",
            vtium_settings::batch::words::LINE_NOT_ABSOLUTE
        )),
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
            "batch.conf:{line}: vtium ignores this line. {}",
            vtium_settings::batch::words::LINE_NOT_ABSOLUTE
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
        ("vtium-fonts", "vtium installed the font in "),
        ("console-fonts", "kbd installed the font in "),
    ] {
        let font = base.join(folder).join("A.psf");
        std::fs::create_dir_all(font.parent().unwrap()).unwrap();
        std::fs::write(&font, b"\x36\x04").unwrap();
        let why = SystemFont::read(&font, &targets_in(&base)).unwrap_err();
        assert!(why.contains(said), "{why}");
        assert!(why.contains("is a system font already"), "{why}");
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
        (".hidden.ttf", words::NAME_HIDDEN),
        ("a\u{1b}[31m.ttf", words::NAME_CONTROL),
        ("notes.txt", words::NAME_NOT_A_FONT),
        ("Font.ttf.gz", words::NAME_NOT_A_FONT),
        ("a/b.ttf", words::NOT_A_FILE_NAME),
    ] {
        assert_eq!(font_name_refusal(name), Some(why), "{name:?}");
    }
    let long = format!("{}.ttf", "a".repeat(252));
    assert_eq!(font_name_refusal(&long), Some(words::NAME_TOO_LONG));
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
    assert!(
        got.unwrap_err()
            .contains(vtium_font_helper::words::REGULAR_FILE)
    );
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
        why.starts_with(&words::not_described_why(
            "system-font/A.ttf",
            "cannot start the font helper /nonexistent/vtium-config: "
        )),
        "{why}"
    );
    assert!(!base.join("local-fonts").exists());
}

/// A system font that fails the trust check after it is written gives
/// back the font it replaced, and one that passes keeps no copy of it
/// beside it.
#[test]
fn a_system_font_that_fails_the_trust_check_puts_back_the_one_it_replaced() {
    use std::os::unix::fs::PermissionsExt;
    let font = |target: PathBuf| Staged {
        target,
        bytes: Some(b"new".to_vec()),
        frit: false,
    };
    // a folder any user can write fails the rule
    let open = base("system-font-untrusted");
    let fonts = open.join("fonts");
    std::fs::create_dir(&fonts).unwrap();
    std::fs::set_permissions(&fonts, std::fs::Permissions::from_mode(0o777)).unwrap();
    let path = fonts.join("A.ttf");
    std::fs::write(&path, b"old").unwrap();
    let (mut failed, mut out) = (false, Vec::new());
    install_system_font(&font(path.clone()), &mut failed, &mut out);
    let said = String::from_utf8(out).unwrap();
    assert!(failed, "{said}");
    assert!(
        said.contains(&format!("\nuntrusted\t{}\t", path.display())),
        "{said}"
    );
    assert_eq!(std::fs::read(&path).unwrap(), b"old", "{said}");
    assert!(!fonts.join("A.ttf.bak").exists());
    // a folder only its owner writes passes, and the old font goes
    let own = trusted_base("system-font-trusted");
    let path = own.join("A.ttf");
    std::fs::write(&path, b"old").unwrap();
    let (mut failed, mut out) = (false, Vec::new());
    install_system_font(&font(path.clone()), &mut failed, &mut out);
    let said = String::from_utf8(out).unwrap();
    assert!(!failed, "{said}");
    assert_eq!(std::fs::read(&path).unwrap(), b"new");
    assert!(!own.join("A.ttf.bak").exists());
}

/// The font helper runs as `nobody` when `apply` runs as root, as
/// `/etc/passwd` names it, and never as an account with uid or gid 0.
#[test]
fn the_font_helper_runs_as_nobody_from_passwd() {
    let passwd = "root:x:0:0::/root:/bin/bash\nnobody:x:65534:65534:Nobody:/:/usr/bin/nologin\n";
    assert_eq!(nobody(passwd), Some((65534, 65534)));
    assert_eq!(nobody("root:x:0:0::/root:/bin/bash\n"), None);
    assert_eq!(nobody("nobody:x:0:65534::/:/bin/false\n"), None);
    assert_eq!(nobody("nobody:x:65534:0::/:/bin/false\n"), None);
    assert_eq!(nobody("nobody:x:many:65534::/:/bin/false\n"), None);
}

/// The names a test's name source gives, in turn, and then `last`.
fn names(list: &'static [&'static str]) -> impl FnMut() -> std::io::Result<String> {
    let mut it = list.iter();
    move || Ok((*it.next().unwrap_or(&"last")).to_owned())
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
    let why = Scratch::new(&base, &mut || Ok("taken".to_owned()), euid())
        .err()
        .expect("no free name");
    assert!(why.contains("no free folder name"), "{why}");
    assert_eq!(entries_of(&base), ["vtium-config-apply-taken"]);
}

/// A name source that cannot give a name, as getrandom(2) on a kernel
/// without it, makes the check fail, naming the folder it would have used,
/// and nothing is made there.
#[test]
fn a_name_that_cannot_be_drawn_makes_nothing() {
    let base = base("no-name");
    let why = Scratch::new(
        &base,
        &mut || Err(std::io::Error::from_raw_os_error(38)),
        euid(),
    )
    .err()
    .expect("no name, no directory");
    assert!(why.starts_with(&format!("{}: ", base.display())), "{why}");
    assert!(entries_of(&base).is_empty(), "{:?}", entries_of(&base));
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
        why.contains("is not a folder that this process made"),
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
        reviewed: None,
        away: false,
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
    assert_eq!(
        why,
        crate::words::in_catalog("mine", console.join("mine.vtfrit").display())
    );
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
        why.contains("because vtium reads no font set there: other users can change")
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
        vtium_settings::words::not_replaceable(path.join("link.vtfrit").display())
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
    let open_to_others = words::writes_none_there(fonts.display(), "other users can change");
    let not_regular = words::not_regular_not_replaced(fonts.join("old.vtfrit").display());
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
    assert!(why.contains("bytes that a font set may hold"), "{why}");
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
    assert_eq!(swapped, Err(words::not_regular_not_replaced(old.display())));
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
    assert_eq!(why, crate::words::in_catalog("probe", link.display()));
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
    assert_eq!(why, crate::words::catalog_linked(code.display(), "probe"));
    assert!(!holding.1);
}

/// The system's names cannot be told in advance from the process's id,
/// a count or a seed that threads share, so a local user cannot make them
/// all first: names drawn in one process, four in each of four threads
/// at once, all differ, and no two share either half, as names made of
/// the id and a count, or of one seed and a count in each thread, would.
/// Random names fail this about once in 18 million runs. The test does
/// not look for the id's digits in them: a random name holds a short id's
/// digits now and then, as it held 355's once the machine's process ids
/// had wrapped round.
#[test]
fn the_system_s_names_are_not_predictable() {
    let start = std::sync::Arc::new(std::sync::Barrier::new(4));
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let start = std::sync::Arc::clone(&start);
            std::thread::spawn(move || {
                start.wait();
                (0..4)
                    .map(|_| scratch_name().unwrap())
                    .collect::<Vec<String>>()
            })
        })
        .collect();
    let drawn: Vec<String> = threads
        .into_iter()
        .flat_map(|thread| thread.join().unwrap())
        .collect();
    assert_eq!(drawn.len(), 16);
    for name in &drawn {
        assert_eq!(name.len(), 16, "{name}");
        assert!(name.bytes().all(|b| b.is_ascii_hexdigit()), "{name}");
    }
    for (n, one) in drawn.iter().enumerate() {
        for other in drawn.iter().skip(n + 1) {
            assert_ne!(one.get(..8), other.get(..8), "{drawn:?}");
            assert_ne!(one.get(8..), other.get(8..), "{drawn:?}");
        }
    }
}

/// What a fake console does once it has taken `trial` and answered its
/// first `ok`, where no `k` keeps the trial ([`keeping_console`] keeps it).
#[derive(Clone, Copy)]
enum Console {
    /// Another key: it answers `error reverted`.
    Revert,
    /// Its countdown ends with no key: it answers `error timed-out`.
    TimedOut,
    /// It runs every change of the candidate already: it answers `runs`
    /// in place of `ok`, and tries nothing.
    Runs,
    /// It closes the connection, as a vtium that stopped.
    Close,
    /// It does not know the trial, as a vtium older than it: it answers
    /// `error unknown-request` in place of `ok`.
    Older,
    /// A preview with `k` pressed: it answers `ok`, its only answer.
    PreviewKeep,
    /// A preview that another key ended: it answers `error reverted`.
    PreviewRevert,
}

/// What a fake console saw of a trial.
#[derive(Debug, Default)]
struct Seen {
    /// Each request, in order.
    heard: Vec<String>,
    /// The vtium.conf staged in `trial/` when `trial` came.
    staged: Option<String>,
    /// Whether the frit the draft adds was in place when `trial` came.
    added_in_place: bool,
}

/// A fake console on VT `vt` under the run directory `run`: a thread that
/// serves the control socket's trial as `console` says, and then answers
/// what it saw. It looks at `added` when `trial` comes.
fn fake_console(
    run: &Path,
    vt: u16,
    added: PathBuf,
    console: Console,
) -> std::thread::JoinHandle<Seen> {
    use rustix::net::{SendFlags, send, sockopt};
    let dir = run.join(format!("tty{vt}"));
    let socket = console_socket(run, vt);
    let wait = Some(std::time::Duration::from_secs(30));
    sockopt::set_socket_timeout(&socket, sockopt::Timeout::Recv, wait).unwrap();
    std::thread::spawn(move || {
        let mut seen = Seen::default();
        let conn = connection(&socket);
        let say = |line: &str| send(&conn, line.as_bytes(), SendFlags::NOSIGNAL).unwrap();
        seen.heard.extend(request(&conn));
        seen.staged = std::fs::read_to_string(dir.join("trial").join("vtium.conf")).ok();
        seen.added_in_place = added.exists();
        match console {
            Console::Older => {
                say("error unknown-request");
                return seen;
            }
            Console::PreviewKeep => {
                say("ok");
                return seen;
            }
            Console::PreviewRevert => {
                say("error reverted");
                return seen;
            }
            Console::Runs => {
                say("runs");
                return seen;
            }
            Console::Revert | Console::TimedOut | Console::Close => {}
        }
        say("ok");
        match console {
            Console::Revert => {
                say("error reverted");
                seen.heard.extend(request(&conn));
            }
            Console::TimedOut => {
                say("error timed-out");
                seen.heard.extend(request(&conn));
            }
            Console::Close
            | Console::Older
            | Console::Runs
            | Console::PreviewKeep
            | Console::PreviewRevert => {
                drop(conn);
            }
        }
        seen
    })
}

/// The trial against a fake console: the draft's new frit is in place
/// and its vtium.conf staged when `trial` comes. With `kept`, apply
/// writes vtium.conf and sends `installed`. With `error reverted`, and
/// with the connection closed, vtium.conf stays byte for byte as it was,
/// the frit the draft added is gone, nothing staged is left, and apply
/// says the trial ended without k; so too with `error timed-out`, which
/// apply tells apart. A vtium that does not know the trial gets the
/// install without one, and so does a vtium that answers `runs`, since it
/// runs every change already. apply counts nothing of its own: it sends
/// nothing after `trial` until vtium answers how the trial ended.
///
/// References:
/// - ADR-1401 D12, its note of 2026-12-03: `kept` and `installed`, and a trial that ends without `k`.
/// - The UI spec's rules on every screen, rule 5: vtium reports kept, reverted or timed out, and Save installs with no trial when the session already runs every change.
#[test]
fn an_install_is_tried_first_and_written_only_once_kept() {
    use crate::draft::FileEdit;
    let base = trusted_base("trial");
    let etc = base.join("etc");
    let fonts = etc.join("fonts");
    std::fs::create_dir_all(&fonts).unwrap();
    let before = "font-size=12\n";
    std::fs::write(etc.join("vtium.conf"), before).unwrap();
    let drafts = base.join("drafts");
    std::fs::create_dir(&drafts).unwrap();
    let runtime_dir = base.join("runtime");
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&runtime_dir)
        .unwrap();
    let runtime = Ok(runtime_dir);
    // the control socket's path must fit a Unix socket's, which a run
    // directory beside the test's binary may not
    let short = short_run();
    let run = short.to_path_buf();
    let install_under = |scratch: Scratch,
                         plan: &Plan,
                         targets: &Targets,
                         helper: &Helper,
                         runtime: &Result<PathBuf, String>,
                         out: &mut dyn std::io::Write| {
        crate::places::with_run_dir(&run, || {
            install_under(scratch, plan, targets, helper, runtime, out)
        })
    };
    let targets = Targets {
        configdir: etc.clone(),
        frits: Ok(fonts.clone()),
        vtium: "/bin/true".into(),
    };
    let frit = fonts.join("mine.vtfrit");
    let plan = Plan {
        after: Default::default(),
        files: vec![
            FileEdit {
                path: frit.clone(),
                old: None,
                new: "source=builtin:unifont\n".to_owned(),
            },
            FileEdit {
                path: etc.join("vtium.conf"),
                old: Some(before.to_owned()),
                new: "font-size=13\n".to_owned(),
            },
        ],
        removals: Vec::new(),
        system_fonts: Vec::new(),
        accepts: Accepts::Nothing,
        reviewed: None,
        away: false,
    };
    let vt = 63;
    let folder = run.join(format!("tty{vt}")).join(super::trial::FOLDER);
    for (console, ended) in [
        (
            Console::Revert,
            crate::words::trial_said(vt, &vtium_settings::control::Answer::Reverted),
        ),
        (
            Console::TimedOut,
            crate::words::trial_said(vt, &vtium_settings::control::Answer::TimedOut),
        ),
        (Console::Close, words::trial_closed(vt)),
    ] {
        let fake = fake_console(&run, vt, frit.clone(), console);
        let mut out = Vec::new();
        let scratch = Scratch::new(&drafts, &mut scratch_name, euid()).unwrap();
        let tried = install_under(scratch, &plan, &targets, &no_helper(), &runtime, &mut out);
        let seen = fake.join().unwrap();
        let said = String::from_utf8_lossy(&out);
        assert_eq!(tried, Err(ended), "{said}");
        assert_eq!(seen.staged.as_deref(), Some("font-size=13\n"), "{said}");
        assert!(seen.added_in_place, "{said}");
        assert_eq!(seen.heard.first().map(String::as_str), Some("trial"));
        assert_eq!(seen.heard, ["trial"], "apply sends nothing more: {said}");
        assert_eq!(
            std::fs::read(etc.join("vtium.conf")).unwrap(),
            before.as_bytes()
        );
        assert!(!frit.exists(), "{said}");
        assert!(!folder.exists(), "{said}");
        let reverted = match console {
            Console::Revert => "trial reverted 63",
            Console::TimedOut => "trial timed-out 63",
            _ => "trial closed 63",
        };
        assert!(said.lines().any(|l| l == reverted), "{said}");
        std::fs::remove_file(vtium_settings::control::socket_path(&run, vt)).unwrap();
    }
    // a vtium older than the trial, or one that runs every change
    // already: the install goes on without a trial
    for (console, line) in [
        (Console::Older, "trial older 63"),
        (Console::Runs, "trial runs 63"),
    ] {
        let fake = fake_console(&run, vt, frit.clone(), console);
        let mut out = Vec::new();
        let scratch = Scratch::new(&drafts, &mut scratch_name, euid()).unwrap();
        let untried = install_under(scratch, &plan, &targets, &no_helper(), &runtime, &mut out);
        let seen = fake.join().unwrap();
        let said = String::from_utf8_lossy(&out);
        assert_eq!(untried, Ok(true), "{said}");
        assert_eq!(seen.heard, ["trial"], "{said}");
        assert_eq!(
            std::fs::read_to_string(etc.join("vtium.conf")).unwrap(),
            "font-size=13\n"
        );
        assert!(!folder.exists(), "{said}");
        assert!(said.lines().any(|l| l == line), "{said}");
        std::fs::remove_file(vtium_settings::control::socket_path(&run, vt)).unwrap();
        std::fs::write(etc.join("vtium.conf"), before).unwrap();
        std::fs::remove_file(&frit).unwrap();
    }
    // k keeps the trial: the files are written, then `installed` ends it
    let fake = keeping_console(&run, vt, None, |_| ());
    let mut out = Vec::new();
    let scratch = Scratch::new(&drafts, &mut scratch_name, euid()).unwrap();
    let kept = install_under(scratch, &plan, &targets, &no_helper(), &runtime, &mut out);
    console_done(&run, vt);
    let (heard, ()) = fake.join().unwrap();
    let said = String::from_utf8_lossy(&out);
    assert_eq!(kept, Ok(true), "{said}");
    assert_eq!(heard.trial, ["trial", "installed"], "{said}");
    assert_eq!(
        std::fs::read_to_string(etc.join("vtium.conf")).unwrap(),
        "font-size=13\n"
    );
    assert!(frit.exists(), "{said}");
    assert!(!folder.exists(), "{said}");
    assert!(said.lines().any(|l| l == "trial kept 63"), "{said}");
    // away from the console no key of the person's reaches the banner:
    // apply tries nothing on the vtium that runs, installs, and tells it
    // that the new files wait for its next session
    let _ = std::fs::remove_file(vtium_settings::control::socket_path(&run, vt));
    std::fs::write(etc.join("vtium.conf"), before).unwrap();
    std::fs::remove_file(&frit).unwrap();
    let socket = console_socket(&run, vt);
    let first = std::thread::spawn(move || {
        let conn = connection(&socket);
        let asked = request(&conn);
        answer(&conn, "ok");
        asked
    });
    let away = Plan {
        away: true,
        ..plan.clone()
    };
    let mut out = Vec::new();
    let scratch = Scratch::new(&drafts, &mut scratch_name, euid()).unwrap();
    let untried = install_under(scratch, &away, &targets, &no_helper(), &runtime, &mut out);
    let heard = first.join().unwrap();
    let said = String::from_utf8_lossy(&out);
    assert_eq!(untried, Ok(true), "{said}");
    assert_eq!(
        heard.as_deref(),
        Some("next-session"),
        "apply tries nothing and reloads nothing: {said}"
    );
    assert_eq!(
        std::fs::read_to_string(etc.join("vtium.conf")).unwrap(),
        "font-size=13\n"
    );
    assert!(said.lines().any(|l| l == "trial away"), "{said}");
    assert!(!said.contains("trial runs"), "{said}");
}

/// Save away from the console, as over ssh: vtium gave the session no
/// console, or the tmux that runs it was attached over ssh. tmux or screen
/// on the console itself is at the console, since vtium reads `k` from its
/// own keyboards. The draft's manifest then says `away`, and apply reads it
/// back; on the console it says nothing.
///
/// References:
/// - The UI spec's Fonts and looks, decision 2: away from the console,
///   Save installs with no trial.
#[test]
fn a_save_away_from_the_console_says_so_in_the_manifest() {
    let env = |vars: &'static [(&'static str, &'static str)]| {
        move |k: &str| {
            vars.iter()
                .find(|(name, _)| *name == k)
                .map(|(_, v)| (*v).to_owned())
        }
    };
    let over_ssh =
        |name: &str| (name == "SSH_CONNECTION").then(|| "10.0.0.2 5 10.0.0.1 22".to_owned());
    let here = |_: &str| None;
    let asked = std::cell::Cell::new(false);
    let unasked = |_: &str| {
        asked.set(true);
        None
    };
    assert!(at_console(env(&[("VTIUM_CONSOLE", "1")]), unasked));
    assert!(!asked.get(), "tmux is asked only inside tmux");
    assert!(!at_console(env(&[]), here), "over ssh");
    assert!(!at_console(env(&[("VTIUM_CONSOLE", "")]), here));
    const TMUX: &[(&str, &str)] = &[
        ("VTIUM_CONSOLE", "1"),
        ("TMUX", "/tmp/tmux-1000/default,1,0"),
    ];
    assert!(at_console(env(TMUX), here), "in tmux on the console");
    assert!(
        !at_console(env(TMUX), over_ssh),
        "in tmux attached over ssh"
    );
    assert!(
        at_console(
            env(&[("VTIUM_CONSOLE", "1"), ("STY", "1.pts-0.host")]),
            here
        ),
        "in screen on the console"
    );
    assert_eq!(
        tmux_said("SSH_CONNECTION", "SSH_CONNECTION=10.0.0.2 5 10.0.0.1 22\n").as_deref(),
        Some("10.0.0.2 5 10.0.0.1 22")
    );
    assert_eq!(tmux_said("SSH_CONNECTION", "-SSH_CONNECTION\n"), None);
    assert_eq!(tmux_said("SSH_CONNECTION", ""), None);
    assert_eq!(away_line(false).as_deref(), Some("away\n"));
    assert_eq!(away_line(true), None);
    assert_eq!(entries("away\n"), Ok(vec![Entry::Away]));
}

/// Away from the console, root tells each running vtium that the new file
/// waits for its next session with `next-session`, and records each
/// answer as one that waits, so no step after it restarts that vtium.
///
/// References:
/// - The UI spec's Fonts and looks, decision 2: away from the console, the next login on a VT takes the change.
#[test]
fn away_each_running_vtium_hears_that_the_new_file_waits() {
    let b = base("wait-all");
    let run = b.join("run");
    let socket = console_socket(&run, 65);
    let heard = std::thread::spawn(move || {
        let conn = connection(&socket);
        let asked = request(&conn);
        answer(&conn, "ok");
        asked
    });
    let waited = crate::vts::wait_all(&run);
    assert_eq!(heard.join().unwrap().as_deref(), Some("next-session"));
    assert_eq!(
        waited,
        BTreeMap::from([(
            65,
            crate::vts::Reload::Waits(Some(vtium_settings::control::Answer::Ok(Vec::new())))
        )])
    );
}

/// A draft of system fonts alone installs the fonts alone, made on the
/// console or away from it.
#[test]
fn a_save_of_system_fonts_alone_made_away_installs_the_fonts_alone() {
    let font = Entry::Write {
        name: format!("{SYSTEM_FONT}/Mono.ttf"),
        was: None,
    };
    assert!(fonts_only(&[font.clone(), Entry::TrialVt(3)]));
    assert!(fonts_only(&[font.clone(), Entry::Away]));
    let conf = Entry::Write {
        name: "vtium.conf".to_owned(),
        was: None,
    };
    assert!(!fonts_only(&[font, conf, Entry::Away]));
}

/// The draft names the VT of the console the person saved from, from the
/// `XDG_VTNR` the session has, and apply reads it back; a line that names
/// no VT refuses the manifest.
///
/// References:
/// - ADR-1401 D12, "The trial runs on one VT": the console's own VT first.
#[test]
fn the_manifest_names_the_vt_of_the_console_saved_from() {
    assert_eq!(trial_vt_line(Some("3")).as_deref(), Some("trial\ttty3\n"));
    assert_eq!(trial_vt_line(Some("0")), None);
    assert_eq!(trial_vt_line(Some("64")), None);
    assert_eq!(trial_vt_line(None), None);
    assert_eq!(entries("trial\ttty3\n"), Ok(vec![Entry::TrialVt(3)]));
    assert!(entries("trial\ttty0\n").is_err());
}

/// A preview's draft names the session vtium-config runs in, from the
/// `VTIUM_HEAD` and `VTIUM_CONSOLE` vtium gives it, and apply reads it
/// back; with no session, or a name no session could have, the line names
/// none, and a line that names a session badly refuses the manifest.
///
/// References:
/// - The UI spec's rules on every screen, rule 4: a confirmed route lasts as long as a confirmed look, for the session that confirmed it.
#[test]
fn a_preview_s_draft_names_the_session_it_runs_in() {
    use vtium_settings::control::Session;
    let line = preview_line(Some("desk"), Some("3"));
    assert_eq!(line, "preview\tdesk\t3\n");
    let session = Session {
        head: "desk".to_owned(),
        console: 3,
    };
    assert_eq!(entries(&line), Ok(vec![Entry::Preview(Some(session))]));
    for (head, console) in [
        (None, Some("3")),
        (Some("desk"), None),
        (Some("two words"), Some("3")),
        (Some("desk"), Some("x")),
    ] {
        assert_eq!(
            preview_line(head, console),
            "preview\n",
            "{head:?} {console:?}"
        );
    }
    assert_eq!(entries("preview\n"), Ok(vec![Entry::Preview(None)]));
    assert!(entries("preview\tdesk\tx\n").is_err());
}

/// A preview against a fake console: the draft with the path applied is
/// staged as the candidate when `preview` comes, and after it vtium.conf
/// is as it was and nothing staged is left, whatever key was pressed. `ok`
/// keeps the path; `error reverted` does not, and apply says why.
///
/// References:
/// - The UI spec's rules on every screen, rule 4: a confirmed route lasts as long as a confirmed look, in the session, and not installed.
#[test]
fn a_preview_installs_nothing_and_keeps_the_path_only_on_k() {
    use super::preview::Previewed;
    let (base, plan, targets) = preview_plan("preview", false);
    let etc = targets.configdir.clone();
    let before = std::fs::read(etc.join("vtium.conf")).unwrap();
    let (drafts, runtime) = preview_dirs(&base);
    let short = short_run();
    let run = short.to_path_buf();
    let vt = 62;
    let folder = run.join(format!("tty{vt}")).join(super::trial::FOLDER);
    let preview = |out: &mut Vec<u8>| {
        let draft = write_preview_draft(&drafts, &plan, &targets).unwrap();
        crate::places::with_run_dir(&run, || {
            super::install::apply(&draft, &targets, &no_helper(), &runtime, out)
        })
    };
    // no vtium runs: nothing shows the preview
    let mut out = Vec::new();
    assert_eq!(preview(&mut out), Err(words::PREVIEW_NO_CONSOLE.to_owned()));
    assert_eq!(
        Previewed::read(&String::from_utf8_lossy(&out)),
        Some(Previewed::Nothing)
    );
    for (console, ended) in [
        (Console::PreviewRevert, Previewed::Reverted(vt)),
        (Console::PreviewKeep, Previewed::Kept(vt)),
    ] {
        let fake = fake_console(&run, vt, etc.join("none"), console);
        let mut out = Vec::new();
        let previewed = preview(&mut out);
        let seen = fake.join().unwrap();
        let said = String::from_utf8_lossy(&out);
        assert_eq!(seen.heard, ["preview"], "{said}");
        assert_eq!(seen.staged.as_deref(), Some("font-size=13\n"), "{said}");
        assert_eq!(Previewed::read(&said), Some(ended.clone()), "{said}");
        match ended {
            Previewed::Kept(_) => assert_eq!(previewed, Ok(true), "{said}"),
            _ => assert_eq!(previewed, Err(ended.sentence()), "{said}"),
        }
        assert_eq!(
            std::fs::read(etc.join("vtium.conf")).unwrap(),
            before,
            "{said}"
        );
        assert!(!folder.exists(), "{said}");
        std::fs::remove_file(vtium_settings::control::socket_path(&run, vt)).unwrap();
    }
}

/// A live trial installs nothing under /etc, so apply refuses a preview
/// whose draft installs a font set, before it writes or stages anything
/// and before it asks a vtium.
///
/// References:
/// - The UI spec's rules on every screen, rule 4: the live trial of a route is a Use, and Use offers Save first for what only the changes not saved hold.
#[test]
fn a_preview_whose_draft_installs_a_font_set_is_refused_before_anything() {
    let (base, plan, targets) = preview_plan("preview-font-set", true);
    let etc = targets.configdir.clone();
    let before = std::fs::read(etc.join("vtium.conf")).unwrap();
    let (drafts, runtime) = preview_dirs(&base);
    let short = short_run();
    let run = short.to_path_buf();
    let vt = 63;
    let frit = etc.join("fonts").join("mine.vtfrit");
    let fake = fake_console(&run, vt, frit.clone(), Console::PreviewRevert);
    let draft = write_preview_draft(&drafts, &plan, &targets).unwrap();
    let mut out = Vec::new();
    let previewed = crate::places::with_run_dir(&run, || {
        super::install::apply(&draft, &targets, &no_helper(), &runtime, &mut out)
    });
    // the fake console hears this test's own line where apply asked it
    // nothing; where apply asked it, it has closed its socket
    let poke = rustix::net::socket(
        rustix::net::AddressFamily::UNIX,
        rustix::net::SocketType::SEQPACKET,
        None,
    )
    .unwrap();
    let at =
        rustix::net::SocketAddrUnix::new(vtium_settings::control::socket_path(&run, vt)).unwrap();
    if rustix::net::connect(&poke, &at).is_ok() {
        rustix::net::send(&poke, b"nothing", rustix::net::SendFlags::empty()).unwrap();
    }
    let seen = fake.join().unwrap();
    let said = String::from_utf8_lossy(&out);
    assert_eq!(
        previewed,
        Err(words::PREVIEW_NEEDS_SAVE.to_owned()),
        "{said}"
    );
    assert_eq!(seen.heard, ["nothing"], "apply asked no vtium: {said}");
    assert!(!seen.added_in_place, "{said}");
    assert!(seen.staged.is_none(), "{said}");
    assert!(!frit.exists(), "{said}");
    assert_eq!(
        std::fs::read(etc.join("vtium.conf")).unwrap(),
        before,
        "{said}"
    );
}

/// The trusted base `name` with an installed vtium.conf, `font-size=12`,
/// and the plan of a preview that changes it to `font-size=13`, and that
/// adds the font set `mine` where `font_set`, with the targets under it.
fn preview_plan(name: &str, font_set: bool) -> (Base, Plan, Targets) {
    use crate::draft::FileEdit;
    let base = trusted_base(name);
    let etc = base.join("etc");
    let fonts = etc.join("fonts");
    std::fs::create_dir_all(&fonts).unwrap();
    let before = "font-size=12\n";
    std::fs::write(etc.join("vtium.conf"), before).unwrap();
    let mut files = vec![FileEdit {
        path: etc.join("vtium.conf"),
        old: Some(before.to_owned()),
        new: "font-size=13\n".to_owned(),
    }];
    if font_set {
        files.insert(
            0,
            FileEdit {
                path: fonts.join("mine.vtfrit"),
                old: None,
                new: "source=builtin:unifont\n".to_owned(),
            },
        );
    }
    let plan = Plan {
        after: Default::default(),
        files,
        removals: Vec::new(),
        system_fonts: Vec::new(),
        accepts: Accepts::Nothing,
        reviewed: None,
        away: false,
    };
    let targets = Targets {
        configdir: etc,
        frits: Ok(fonts),
        vtium: "/bin/true".into(),
    };
    (base, plan, targets)
}

/// The drafts' folder and the runtime folder, under `base`, of a
/// preview's tests.
fn preview_dirs(base: &Path) -> (PathBuf, Result<PathBuf, String>) {
    let drafts = base.join("drafts");
    std::fs::create_dir(&drafts).unwrap();
    let runtime_dir = base.join("runtime");
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&runtime_dir)
        .unwrap();
    (drafts, Ok(runtime_dir))
}

/// The trial stages, beside the file the draft writes, the installed one
/// it does not write only where vtium itself reads that file: an installed
/// vtium.conf that others can write, which vtium refuses, is left out of
/// the candidate, and apply says so, while one of the user's own, mode
/// 0644, is staged as installed.
///
/// References:
/// - ADR-1401 D12, its note of 2026-12-03: each file the draft does not write is staged as installed.
/// - ADR-1403 D3: vtium never reads a vtium.conf that someone other than root could have written.
#[test]
fn an_installed_file_vtium_refuses_is_not_staged_for_the_trial() {
    use crate::draft::FileEdit;
    use std::os::unix::fs::PermissionsExt;
    let base = trusted_base("untrusted-conf");
    let etc = base.join("etc");
    let fonts = etc.join("fonts");
    std::fs::create_dir_all(&fonts).unwrap();
    let conf = etc.join("vtium.conf");
    let evil = "login=/tmp/evil-login\n";
    std::fs::write(&conf, evil).unwrap();
    let drafts = base.join("drafts");
    std::fs::create_dir(&drafts).unwrap();
    let runtime_dir = base.join("runtime");
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&runtime_dir)
        .unwrap();
    let runtime = Ok(runtime_dir);
    let short = short_run();
    let run = short.to_path_buf();
    let targets = Targets {
        configdir: etc.clone(),
        frits: Ok(fonts.clone()),
        vtium: "/bin/true".into(),
    };
    // a draft that writes the batch file alone
    let plan = Plan {
        after: Default::default(),
        files: vec![FileEdit {
            path: etc.join("batch.conf"),
            old: None,
            new: String::new(),
        }],
        removals: Vec::new(),
        system_fonts: Vec::new(),
        accepts: Accepts::Nothing,
        reviewed: None,
        away: false,
    };
    let vt = 61;
    for (mode, staged) in [(0o666, None), (0o644, Some(evil))] {
        std::fs::set_permissions(&conf, std::fs::Permissions::from_mode(mode)).unwrap();
        let fake = fake_console(&run, vt, fonts.join("none.vtfrit"), Console::Revert);
        let mut out = Vec::new();
        let scratch = Scratch::new(&drafts, &mut scratch_name, euid()).unwrap();
        let tried = crate::places::with_run_dir(&run, || {
            install_under(scratch, &plan, &targets, &no_helper(), &runtime, &mut out)
        });
        let seen = fake.join().unwrap();
        let said = String::from_utf8_lossy(&out);
        assert!(tried.is_err(), "{said}");
        assert_eq!(seen.staged.as_deref(), staged, "mode {mode:o}: {said}");
        let left_out = said
            .lines()
            .any(|l| l.starts_with(&words::trial_without(conf.display(), "")));
        assert_eq!(left_out, staged.is_none(), "mode {mode:o}: {said}");
        std::fs::remove_file(vtium_settings::control::socket_path(&run, vt)).unwrap();
    }
}

/// What a fake console that keeps the trial heard: each request on the
/// trial's connection, and each on the connections after it.
#[derive(Debug, Default)]
struct Heard {
    trial: Vec<String>,
    later: Vec<String>,
}

/// The listening socket of a fake console on VT `vt` under `run`.
fn console_socket(run: &Path, vt: u16) -> OwnedFd {
    use rustix::net::{
        AddressFamily, SocketAddrUnix, SocketFlags, SocketType, bind, listen, socket_with,
    };
    let dir = run.join(format!("tty{vt}"));
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o755)
        .create(&dir)
        .unwrap();
    let path = vtium_settings::control::socket_path(run, vt);
    let socket = socket_with(
        AddressFamily::UNIX,
        SocketType::SEQPACKET,
        SocketFlags::CLOEXEC,
        None,
    )
    .unwrap();
    bind(&socket, &SocketAddrUnix::new(&path).unwrap()).unwrap();
    listen(&socket, 4).unwrap();
    socket
}

/// The next connection to a fake console's listening `socket`.
///
/// A wait on a socket that has a time limit, as the fake's listening
/// socket and its connections have, ends with EINTR when any signal comes,
/// even one that nothing handles: a SIGCHLD that the kernel queues for the
/// test's process, as it does when the check's child exits while the
/// thread that started it holds every signal, comes to a thread that holds
/// none, such as the fake's. The wait then starts again.
fn connection(socket: &OwnedFd) -> OwnedFd {
    loop {
        match rustix::net::accept(socket) {
            Err(rustix::io::Errno::INTR) => {}
            accepted => return accepted.unwrap(),
        }
    }
}

/// The next request on `conn`, `None` once it closes or 30 s pass. A
/// signal starts the wait again ([`connection`]).
fn request(conn: &OwnedFd) -> Option<String> {
    use rustix::net::{RecvFlags, recv, sockopt};
    let wait = Some(std::time::Duration::from_secs(30));
    sockopt::set_socket_timeout(conn, sockopt::Timeout::Recv, wait).unwrap();
    let mut bytes = [0_u8; 256];
    loop {
        return match recv(conn, &mut bytes, RecvFlags::empty()) {
            Ok((n, _)) if n > 0 => {
                Some(String::from_utf8_lossy(bytes.get(..n).unwrap_or_default()).into_owned())
            }
            Err(rustix::io::Errno::INTR) => continue,
            _ => None,
        };
    }
}

fn answer(conn: &OwnedFd, line: &str) {
    let _ = rustix::net::send(conn, line.as_bytes(), rustix::net::SendFlags::NOSIGNAL);
}

/// A fake console on VT `vt` under `run` that keeps the trial: when
/// `trial` comes it calls `on_trial` with its listening socket, then
/// answers `ok` and `kept`, and hears the trial's connection until it
/// closes. It answers `installed` with `installed`'s line where one is
/// given, as a vtium that went back at its limit before `installed`
/// came, and closes the connection; apply's close of its own side ends
/// the hearing. Then it
/// answers each request on a later connection `ok`, as a vtium answers
/// `reload`, until one says `done` ([`console_done`]).
fn keeping_console<R: Send + 'static>(
    run: &Path,
    vt: u16,
    installed: Option<&'static str>,
    on_trial: impl FnOnce(&OwnedFd) -> R + Send + 'static,
) -> std::thread::JoinHandle<(Heard, R)> {
    let socket = console_socket(run, vt);
    std::thread::spawn(move || {
        let mut heard = Heard::default();
        let conn = connection(&socket);
        heard.trial.extend(request(&conn));
        let r = on_trial(&socket);
        answer(&conn, "ok");
        answer(&conn, "kept");
        while let Some(said) = request(&conn) {
            if said == "installed" {
                if let Some(line) = installed {
                    answer(&conn, line);
                }
                heard.trial.push(said);
                break;
            }
            heard.trial.push(said);
        }
        drop(conn);
        loop {
            let conn = connection(&socket);
            let Some(said) = request(&conn) else {
                continue;
            };
            if said == "done" {
                break;
            }
            answer(&conn, "ok");
            heard.later.push(said);
        }
        (heard, r)
    })
}

/// Ends a [`keeping_console`] once the apply under test has ended.
fn console_done(run: &Path, vt: u16) {
    use rustix::net::{
        AddressFamily, SocketAddrUnix, SocketFlags, SocketType, connect, socket_with,
    };
    let path = vtium_settings::control::socket_path(run, vt);
    let conn = socket_with(
        AddressFamily::UNIX,
        SocketType::SEQPACKET,
        SocketFlags::CLOEXEC,
        None,
    )
    .unwrap();
    connect(&conn, &SocketAddrUnix::new(&path).unwrap()).unwrap();
    answer(&conn, "done");
}

/// A draft's plan that changes the installed vtium.conf at `conf` from
/// `old` to `new`.
fn conf_plan(conf: &Path, old: &str, new: &str) -> Plan {
    Plan {
        after: Default::default(),
        files: vec![crate::draft::FileEdit {
            path: conf.to_path_buf(),
            old: Some(old.to_owned()),
            new: new.to_owned(),
        }],
        removals: Vec::new(),
        system_fonts: Vec::new(),
        accepts: Accepts::Nothing,
        reviewed: None,
        away: false,
    }
}

/// The folders of an apply test under `base`: the configuration
/// directory with its frits' directory, the drafts' folder and the
/// private runtime folder.
fn apply_folders(base: &Path) -> (Targets, PathBuf, Result<PathBuf, String>) {
    let etc = base.join("etc");
    let fonts = etc.join("fonts");
    std::fs::create_dir_all(&fonts).unwrap();
    let drafts = base.join("drafts");
    std::fs::create_dir(&drafts).unwrap();
    let runtime = base.join("runtime");
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&runtime)
        .unwrap();
    let targets = Targets {
        configdir: etc,
        frits: Ok(fonts),
        vtium: "/bin/true".into(),
    };
    (targets, drafts, Ok(runtime))
}

/// `apply` of `plan` with its run directory `run`, a draft under
/// `drafts`: what it returned, and what it printed.
fn apply_in(
    run: &Path,
    drafts: &Path,
    plan: &Plan,
    targets: &Targets,
    runtime: &Result<PathBuf, String>,
) -> (Result<bool, String>, String) {
    let mut out = Vec::new();
    let scratch = Scratch::new(drafts, &mut scratch_name, euid()).unwrap();
    let got = crate::places::with_run_dir(run, || {
        install_under(scratch, plan, targets, &no_helper(), runtime, &mut out)
    });
    (got, String::from_utf8_lossy(&out).into_owned())
}

/// While one `apply` runs, from before it compares the installed files
/// with the draft's to its end, a second refuses at once and changes
/// nothing: neither an install with no trial, which the first would
/// overwrite after k, nor one that tries on the same VT, which would
/// stage over the first's candidate.
///
/// References:
/// - ADR-1201 D5, step 2: a file changed since the draft was made is never lost.
/// - ADR-1401 D12: the trial's candidate in the VT's `trial/`.
#[test]
fn a_second_apply_refuses_at_once_while_one_runs() {
    let base = trusted_base("two-applies");
    let (targets, drafts, runtime) = apply_folders(&base);
    let conf = targets.configdir.join("vtium.conf");
    std::fs::write(&conf, "font-size=12\n").unwrap();
    let short = short_run();
    let run = short.to_path_buf();
    let empty = short_run();
    let vt = 57;
    let theirs = conf_plan(&conf, "font-size=12\n", "font-size=20\n");
    let (b_run, b_empty, b_drafts, b_targets, b_runtime) = (
        run.clone(),
        empty.to_path_buf(),
        drafts.clone(),
        targets.clone(),
        runtime.clone(),
    );
    let staged = run
        .join(format!("tty{vt}"))
        .join("trial")
        .join("vtium.conf");
    let fake = keeping_console(&run, vt, None, move |listener| {
        // another install where no vtium runs, then one on the same VT
        let alone = apply_in(&b_empty, &b_drafts, &theirs, &b_targets, &b_runtime);
        let tried = std::thread::spawn(move || {
            apply_in(&b_run, &b_drafts, &theirs, &b_targets, &b_runtime)
        });
        // a vtium answers a second trial on its VT `error trial-running`
        let wait = Some(std::time::Duration::from_millis(50));
        rustix::net::sockopt::set_socket_timeout(
            listener,
            rustix::net::sockopt::Timeout::Recv,
            wait,
        )
        .unwrap();
        let mut others = Vec::new();
        while !tried.is_finished() {
            if let Ok(conn) = rustix::net::accept(listener) {
                others.extend(request(&conn));
                answer(&conn, "error trial-running");
            }
        }
        rustix::net::sockopt::set_socket_timeout(
            listener,
            rustix::net::sockopt::Timeout::Recv,
            None,
        )
        .unwrap();
        (
            alone,
            tried.join().unwrap(),
            others,
            std::fs::read_to_string(&staged).ok(),
        )
    });
    let (got, said) = apply_in(
        &run,
        &drafts,
        &conf_plan(&conf, "font-size=12\n", "font-size=13\n"),
        &targets,
        &runtime,
    );
    console_done(&run, vt);
    let (heard, (alone, tried, others, staged)) = fake.join().unwrap();
    assert_eq!(got, Ok(true), "{said}");
    assert_eq!(heard.trial, ["trial", "installed"], "{said}");
    for (other, said) in [&alone, &tried] {
        assert_eq!(other, &Err(words::ANOTHER_APPLY.to_owned()), "{said}");
        assert!(
            !said
                .lines()
                .any(|l| l.starts_with("wrote") || l.starts_with("trial")),
            "{said}"
        );
    }
    assert_eq!(heard.later, ["reload"], "{said}");
    assert!(others.is_empty(), "{others:?}");
    assert_eq!(staged.as_deref(), Some("font-size=13\n"));
    assert_eq!(std::fs::read_to_string(&conf).unwrap(), "font-size=13\n");
}

/// Once `installed` ends a kept trial, the vtium that ran it reloads, so
/// it reads the font sets and color schemes written after `k`, which it
/// tried as they were before. A vtium that went back before `installed`
/// came, as its time for the trial ran out, answers `error reverted`, and
/// reloads all the same, and apply says so.
///
/// References:
/// - ADR-1401 D12, its note of 2026-12-03: the files that replace installed ones are written after `k`, and vtium never runs a configuration that `/etc/vtium` does not hold.
#[test]
fn the_vt_that_ran_a_kept_trial_reloads_once_it_is_installed() {
    use crate::draft::FileEdit;
    let base = trusted_base("kept-reloads");
    let (targets, drafts, runtime) = apply_folders(&base);
    let conf = targets.configdir.join("vtium.conf");
    let frits = targets.frits.clone().unwrap();
    let frit = frits.join("mine.vtfrit");
    let short = short_run();
    let run = short.to_path_buf();
    let vt = 56;
    for installed in [None, Some("error reverted")] {
        std::fs::write(&conf, "font-size=12\n").unwrap();
        std::fs::write(&frit, "source=builtin:unifont\n").unwrap();
        let mut plan = conf_plan(&conf, "font-size=12\n", "font-size=13\n");
        plan.files.insert(
            0,
            FileEdit {
                path: frit.clone(),
                old: Some("source=builtin:unifont\n".to_owned()),
                new: "source=builtin:unifont\nsize=20\n".to_owned(),
            },
        );
        let fake = keeping_console(&run, vt, installed, |_| ());
        let (got, said) = apply_in(&run, &drafts, &plan, &targets, &runtime);
        console_done(&run, vt);
        let (heard, ()) = fake.join().unwrap();
        assert_eq!(got, Ok(true), "{said}");
        assert_eq!(heard.trial, ["trial", "installed"], "{said}");
        assert_eq!(heard.later, ["reload"], "{said}");
        assert_eq!(
            std::fs::read_to_string(&frit).unwrap(),
            "source=builtin:unifont\nsize=20\n"
        );
        let back = words::trial_back_before_installed(vt);
        assert_eq!(
            said.lines().any(|l| l == back),
            installed.is_some(),
            "{said}"
        );
        std::fs::remove_file(vtium_settings::control::socket_path(&run, vt)).unwrap();
    }
}

/// A file changed in another editor while the trial ran is never written
/// over: once k keeps the trial, apply reads vtium.conf and the batch file
/// again, and where either is no longer what it found before the trial,
/// it closes the trial's connection in place of sending `installed`,
/// which sends vtium back, writes nothing, and says
/// that the file changed during the trial.
#[test]
fn a_file_changed_during_the_trial_is_not_written_over() {
    let base = trusted_base("changed-in-trial");
    let (targets, drafts, runtime) = apply_folders(&base);
    let conf = targets.configdir.join("vtium.conf");
    let batch = targets.configdir.join("batch.conf");
    let short = short_run();
    let run = short.to_path_buf();
    let vt = 55;
    let batch_plan = Plan {
        files: vec![crate::draft::FileEdit {
            path: batch.clone(),
            old: None,
            new: String::new(),
        }],
        ..Plan::default()
    };
    for (plan, edited) in [
        (conf_plan(&conf, "font-size=12\n", "font-size=13\n"), &conf),
        (batch_plan, &batch),
    ] {
        std::fs::write(&conf, "font-size=12\n").unwrap();
        let _ = std::fs::remove_file(&batch);
        let hand = edited.clone();
        let fake = keeping_console(&run, vt, None, move |_| {
            // the edit in another editor, during the countdown
            std::fs::write(&hand, "font-size=99\n").unwrap();
        });
        let (got, said) = apply_in(&run, &drafts, &plan, &targets, &runtime);
        console_done(&run, vt);
        let (heard, ()) = fake.join().unwrap();
        assert_eq!(
            got,
            Err(words::changed_during_trial(edited.display(), vt)),
            "{said}"
        );
        // apply closed the trial's connection, which sends vtium back
        assert_eq!(heard.trial, ["trial"], "{said}");
        assert_eq!(heard.later, Vec::<String>::new(), "{said}");
        assert_eq!(std::fs::read_to_string(edited).unwrap(), "font-size=99\n");
        assert!(said.lines().any(|l| l == "trial reverted 55"), "{said}");
        let folder = run.join(format!("tty{vt}")).join(super::trial::FOLDER);
        assert!(!folder.exists(), "{said}");
        std::fs::remove_file(vtium_settings::control::socket_path(&run, vt)).unwrap();
    }
}

/// What the step on the VTs records of the trial's VT: the trial's first
/// answer where vtium kept the candidate and its reload applied, and the
/// reload's own answer otherwise.
#[test]
fn the_trial_s_vt_is_recorded_by_its_first_answer_once_kept() {
    use super::trial::record;
    use crate::vts::Reload;
    use vtium_settings::control::{Answer, Wait};
    let first = Answer::Ok(vec![Wait::Restart("font-size".to_owned())]);
    let ok = Some(Reload::Answered(Answer::Ok(Vec::new())));
    assert_eq!(
        record(true, Some(&first), ok.clone()),
        Some(Reload::Answered(first.clone()))
    );
    assert_eq!(record(false, Some(&first), ok.clone()), ok);
    let refused = Some(Reload::Answered(Answer::NotAllowed));
    assert_eq!(record(true, Some(&first), refused.clone()), refused);
    assert_eq!(record(true, Some(&first), None), None);
    assert_eq!(record(true, None, ok.clone()), ok);
}

/// A removal that fails after k, once vtium.conf is written, ends the
/// kept trial with `installed`, not a close: /etc/vtium holds the new
/// configuration, which vtium then runs, and apply names the file that
/// was not removed. A write that fails before vtium.conf is written still
/// closes the trial's connection, which sends vtium back.
///
/// References:
/// - ADR-1401 D12, its note of 2026-12-03: vtium never runs a configuration that `/etc/vtium` does not hold.
#[test]
fn a_removal_that_fails_after_the_candidate_is_written_keeps_the_trial() {
    use std::os::unix::fs::PermissionsExt;
    let base = trusted_base("fail-after-conf");
    let (targets, drafts, runtime) = apply_folders(&base);
    let conf = targets.configdir.join("vtium.conf");
    let fonts = targets.frits.clone().unwrap();
    std::fs::write(&conf, "font-size=12\n").unwrap();
    let old = "source=builtin:unifont\n";
    let gone = fonts.join("old.vtfrit");
    std::fs::write(&gone, old).unwrap();
    let mut plan = conf_plan(&conf, "font-size=12\n", "font-size=13\n");
    plan.removals = vec![crate::draft::Removal {
        path: gone.clone(),
        old: old.as_bytes().to_vec(),
    }];
    let short = short_run();
    let run = short.to_path_buf();
    let vt = 58;
    let locked = fonts.clone();
    let fake = keeping_console(&run, vt, None, move |_| {
        // the removal after k fails: the frits' directory is read-only
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();
    });
    let (got, said) = apply_in(&run, &drafts, &plan, &targets, &runtime);
    console_done(&run, vt);
    let (heard, ()) = fake.join().unwrap();
    std::fs::set_permissions(&fonts, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(got, Ok(false), "{said}");
    assert_eq!(heard.trial, ["trial", "installed"], "{said}");
    assert_eq!(heard.later, ["reload"], "{said}");
    assert_eq!(std::fs::read_to_string(&conf).unwrap(), "font-size=13\n");
    assert!(gone.exists());
    let failed = format!("failed\t{}\t", gone.display());
    assert!(said.lines().any(|l| l.starts_with(&failed)), "{said}");
    assert!(
        said.lines()
            .any(|l| l == words::trial_kept_not_all_removed(vt)),
        "{said}"
    );
    assert!(
        !said.lines().any(|l| l == format!("trial reverted {vt}")),
        "{said}"
    );
}

/// A file the draft adds that cannot be written before the trial ends
/// the install: nothing is tried, and the files it added before that one
/// are taken back, so the next apply of the same draft finds each as the
/// draft found it.
///
/// References:
/// - ADR-1401 D12, its note of 2026-12-03: the files the draft adds put in place first and taken back on a revert.
#[test]
fn a_failed_early_write_takes_back_the_files_added_before_it() {
    use crate::draft::FileEdit;
    let base = trusted_base("early-fails");
    let (targets, drafts, runtime) = apply_folders(&base);
    let conf = targets.configdir.join("vtium.conf");
    let fonts = targets.frits.clone().unwrap();
    std::fs::write(&conf, "font-size=12\n").unwrap();
    let (first, second) = (fonts.join("a.vtfrit"), fonts.join("b.vtfrit"));
    let mut plan = conf_plan(&conf, "font-size=12\n", "font-size=13\n");
    for frit in [&second, &first] {
        plan.files.insert(
            0,
            FileEdit {
                path: frit.clone(),
                old: None,
                new: "source=builtin:unifont\n".to_owned(),
            },
        );
    }
    // the second frit's write fails: a folder holds the name it is
    // written through
    let staging = fonts.join(format!(".b.vtfrit.{}.new", std::process::id()));
    std::fs::create_dir_all(staging.join("full")).unwrap();
    let short = short_run();
    let run = short.to_path_buf();
    let vt = 55;
    let fake = keeping_console(&run, vt, None, |_| ());
    let (got, said) = apply_in(&run, &drafts, &plan, &targets, &runtime);
    console_done(&run, vt);
    let (heard, ()) = fake.join().unwrap();
    std::fs::remove_dir_all(&staging).unwrap();
    assert_eq!(got, Ok(false), "{said}");
    assert!(heard.trial.is_empty(), "{heard:?}");
    let failed = format!("failed\t{}\t", second.display());
    assert!(said.lines().any(|l| l.starts_with(&failed)), "{said}");
    assert!(!first.exists(), "{said}");
    assert!(
        said.lines()
            .any(|l| l == format!("removed\t{}", first.display())),
        "{said}"
    );
    assert_eq!(std::fs::read_to_string(&conf).unwrap(), "font-size=12\n");
}

/// A lock on the configuration directory released while apply waits for
/// it, as when a forked child drops its copy of the descriptor, lets
/// apply go on; a lock held past the wait refuses.
#[test]
fn a_lock_released_within_the_wait_lets_apply_go_on() {
    use super::install::{ALONE_WAIT, alone};
    use rustix::fs::{FlockOperation, Mode, OFlags, flock};
    let base = trusted_base("lockwait");
    std::fs::create_dir_all(base.join("etc")).unwrap();
    let targets = Targets {
        configdir: base.join("etc"),
        frits: Ok(base.join("fonts")),
        vtium: "/bin/true".into(),
    };
    let other = rustix::fs::open(
        base.join("etc"),
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .unwrap();
    flock(&other, FlockOperation::NonBlockingLockExclusive).unwrap();
    // The first pause of the wait releases the lock. It unlocks rather
    // than closes, because a child that another test forks in that moment
    // holds a copy of the descriptor until it runs its program, and a
    // close would leave the lock held by that copy.
    let mut pauses = 0;
    let got = alone(&targets, || {
        pauses += 1;
        flock(&other, FlockOperation::Unlock).unwrap();
        ALONE_WAIT / 4
    });
    assert!(
        matches!(got, Ok(Some(_))),
        "a lock released within the wait is taken"
    );
    assert_eq!(pauses, 1, "only the first try found the lock held");
    // got still holds the lock, so a second apply waits it out.
    let mut waited = std::time::Duration::ZERO;
    assert_eq!(
        alone(&targets, || {
            waited += ALONE_WAIT / 4;
            ALONE_WAIT / 4
        })
        .map(|fd| fd.is_some()),
        Err(words::ANOTHER_APPLY.to_owned()),
        "a lock held past the wait refuses"
    );
    assert!(waited >= ALONE_WAIT, "it refuses once the wait is over");
    drop(got);
}
