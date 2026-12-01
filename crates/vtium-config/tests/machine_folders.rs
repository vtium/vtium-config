//! The commands that read or write the machine's own folders read and
//! write the fixture's machine in a test build, never this machine's. Each
//! test lays out a machine of its own: its system configuration directory
//! `etc` in place of `/etc/vtium` (`VTIUM_CONFIG_SYSTEM_CONFIGDIR`), and
//! its other folders under `machine` (`VTIUM_CONFIG_SYSTEM_ROOT`), such as
//! `machine/usr/share/fonts` for `/usr/share/fonts`. Each then runs one
//! command for the system's directories and checks that every path it
//! names or writes is the fixture's. On a machine with fonts, a batch or
//! vtium's own package installed, a command that read the machine's own
//! folders would name them; on a clean machine, such as CI's runner, it
//! would miss the fixture's.

#[path = "common/home.rs"]
mod home;
use vtium_testscript as script;

use std::path::{Path, PathBuf};
use std::process::Stdio;

const BIN: &str = env!("CARGO_BIN_EXE_vtium-config");

/// The font the fixture's machine holds in its `/usr/share/fonts`.
const MACHINE_FONT: &str = "DejaVuSansMono-ascii.ttf";

/// The stand-in console: `check-config` passes every file.
const CHECKER: &str = "#!/bin/sh\n[ \"$1\" = check-config ] || exit 9\nexit 0\n";

/// A fixture of the test `name`: its system configuration directory
/// `etc`, with a vtium.conf and an empty font set directory, its machine
/// under `machine`, whose `usr/share/fonts` holds [`MACHINE_FONT`], its
/// person's home under `home`, and the stand-in `vtium` in `bin`.
fn fixture(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("machine-folders")
        .join(name);
    let _ = std::fs::remove_dir_all(&root);
    for dir in [
        "etc/fonts",
        "machine/usr/share/fonts",
        "home",
        "bin",
        "bundles",
        "sys",
        "udev/data",
    ] {
        std::fs::create_dir_all(root.join(dir)).expect("the fixture");
    }
    std::fs::write(root.join("etc/vtium.conf"), "font-name=unifont\n").expect("vtium.conf");
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    std::fs::copy(
        fixtures.join(MACHINE_FONT),
        root.join("machine/usr/share/fonts").join(MACHINE_FONT),
    )
    .expect("the font of the fixture's machine");
    script::executable(&root.join("bin/vtium"), CHECKER);
    root
}

/// What the binary printed and its exit status.
struct Ran {
    status: Option<i32>,
    out: String,
    err: String,
}

impl Ran {
    fn said(&self) -> String {
        format!(
            "status {:?}\nstdout:\n{}\nstderr:\n{}",
            self.status, self.out, self.err
        )
    }
}

/// The binary on the fixture at `root`, for the system's directories,
/// with `args`.
fn run(root: &Path, args: &[&str]) -> Ran {
    let out = home::command(BIN)
        .arg("--sys")
        .arg(root.join("sys"))
        .arg("--udev-data")
        .arg(root.join("udev/data"))
        .args(args)
        .env("HOME", root.join("home"))
        .env("XDG_CONFIG_HOME", root.join("home/.config"))
        .env("XDG_STATE_HOME", root.join("home/.local/state"))
        .env("XDG_CACHE_HOME", root.join("home/.cache"))
        .env("XDG_DATA_HOME", root.join("home/.local/share"))
        .env(
            vtium_config_core::places::SYSTEM_CONFIGDIR,
            root.join("etc"),
        )
        .env(vtium_config_core::places::SYSTEM_ROOT, root.join("machine"))
        .env(vtium_config_core::host::STAND_INS, root.join("bin"))
        .stdin(Stdio::null())
        .output()
        .expect("the binary runs");
    Ran {
        status: out.status.code(),
        out: String::from_utf8_lossy(&out.stdout).into_owned(),
        err: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

/// `fonts --files` lists the font of the fixture's machine and no other
/// file: each line's path is under the fixture.
#[test]
fn fonts_files_lists_the_fonts_of_the_fixture_s_machine_alone() {
    let root = fixture("font-files");
    let ran = run(&root, &["fonts", "--files"]);
    assert_eq!(ran.status, Some(0), "{}", ran.said());
    let paths: Vec<&str> = ran
        .out
        .lines()
        .filter_map(|l| l.split('\t').next())
        .collect();
    let font = root.join("machine/usr/share/fonts").join(MACHINE_FONT);
    assert_eq!(paths, [font.to_str().expect("a path")], "{}", ran.said());
}

/// `active` for the system's directories, where no batch file is
/// installed, lists the list of a fresh install made from the fixture's
/// machine, and the lists in the fixture's folders of lists: the
/// package's `usr/share/vtium/batch.d` under `machine`, and root's
/// `batch.d` in `etc`. Every path it names is under the fixture.
#[test]
fn active_reads_the_fresh_batch_and_the_lists_of_the_fixture_s_machine() {
    let root = fixture("active");
    let package = root.join("machine/usr/share/vtium/batch.d");
    let admin = root.join("etc/batch.d");
    for dir in [
        &package,
        &admin,
        &root.join("machine/usr/share/vtium/fonts"),
    ] {
        std::fs::create_dir_all(dir).expect("a folder of the fixture's machine");
    }
    let listed = root.join("machine/usr/share/fonts").join(MACHINE_FONT);
    std::fs::write(
        package.join("theirs.conf"),
        format!("{}\n", listed.display()),
    )
    .expect("a package's list");
    std::fs::write(admin.join("ours.conf"), format!("{}\n", listed.display()))
        .expect("root's list");
    let ran = run(&root, &["active"]);
    assert_eq!(ran.status, Some(0), "{}", ran.said());
    // each resource's line is four columns, the path second; the line
    // that says why vtium uses a fresh install is one
    let mut paths = Vec::new();
    for line in ran.out.lines() {
        let columns: Vec<&str> = line.split('\t').collect();
        if let [_, path, _, _] = columns[..]
            && path != "built-in"
        {
            paths.push(PathBuf::from(path));
        }
    }
    for path in &paths {
        assert!(
            path.starts_with(&root),
            "{} in\n{}",
            path.display(),
            ran.said()
        );
    }
    let fresh = root.join("machine/usr/share/vtium/fonts");
    assert!(
        paths.iter().any(|p| p.starts_with(&fresh)),
        "{}",
        ran.said()
    );
    for list in [package.join("theirs.conf"), admin.join("ours.conf")] {
        assert!(
            paths.contains(&list),
            "{} in\n{}",
            list.display(),
            ran.said()
        );
    }
}

/// `apply DIR` for the system's directories writes a draft's new color
/// scheme into the palette folder of the fixture's `etc`, where the test
/// build reads the system's configuration, and nothing into this
/// machine's `/etc/vtium/palettes`.
#[test]
fn apply_for_the_system_writes_a_scheme_in_the_fixture_s_etc() {
    use vtium_config::apply::{Targets, write_draft};
    use vtium_config::draft::{FileEdit, Plan};
    let root = fixture("apply-scheme");
    let name = "vtium-machine-folders-test.palette";
    let targets = Targets {
        configdir: root.join("etc"),
        frits: Ok(root.join("etc/fonts")),
        vtium: root.join("bin/vtium").into(),
    };
    let plan = Plan {
        files: vec![FileEdit {
            path: root.join("etc/palettes").join(name),
            old: None,
            new: "background = #202020\n".to_owned(),
        }],
        ..Plan::default()
    };
    let bundle = write_draft(&root.join("bundles"), &plan, &targets).expect("a bundle");
    let ran = run(&root, &["apply", bundle.to_str().expect("a path")]);
    assert_eq!(ran.status, Some(0), "{}", ran.said());
    assert!(
        root.join("etc/palettes").join(name).is_file(),
        "{}",
        ran.said()
    );
    assert!(
        !Path::new(vtium_settings::palette::PALETTES)
            .join(name)
            .exists(),
        "{}",
        ran.said()
    );
}
