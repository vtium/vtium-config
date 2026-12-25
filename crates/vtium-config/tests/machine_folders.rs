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

/// The places of the batch on the fixture's machine at `root`, as the test
/// build reads the system's: its `etc` in place of `/etc/vtium`, and the
/// package's folders under `machine`.
fn machine_batch(root: &Path) -> vtium_settings::batch::Places {
    let machine = |p: &str| root.join("machine").join(p.trim_start_matches('/'));
    vtium_settings::batch::Places {
        file: root.join("etc/batch.conf"),
        vconsole_conf: machine("/etc/vconsole.conf"),
        cmdline: machine("/proc/cmdline"),
        fonts: machine(vtium_settings::batch::PACKAGE_FONTS),
        palettes: machine(vtium_settings::palette::PACKAGE_PALETTES),
        shaders: machine(vtium_settings::vtlook::PACKAGE_SHADERS),
        pointers: machine(vtium_settings::batch::PACKAGE_POINTERS),
        console_font_folders: Vec::new(),
    }
}

/// An install that writes batch.conf where none was installed starts from
/// the list of a fresh install, which holds every file the package ships,
/// so it keeps the record of them under the fixture's machine. A shader
/// the draft deactivated is then known, and the next upgrade does not add
/// it back.
///
/// References:
/// - ADR-1205 D4, "An upgrade activates what the package newly ships": an install that writes batch.conf from the list of a fresh install writes the record too.
#[test]
fn an_install_from_the_fresh_list_keeps_the_record_of_what_vtium_ships() {
    use std::os::unix::fs::PermissionsExt;
    use vtium_config::apply::{Targets, write_draft};
    use vtium_config::draft::{FileEdit, Plan};
    let root = fixture("apply-record");
    let places = machine_batch(&root);
    for shader in ["glow", "mask"] {
        std::fs::create_dir_all(&places.shaders).expect("the shader folder");
        std::fs::write(places.shaders.join(format!("{shader}.vtshader")), "x\n").expect("a shader");
    }
    let glow = places.shaders.join("glow.vtshader");
    let mask = places.shaders.join("mask.vtshader");
    // the batch file a draft that deactivates the glow writes: the list of
    // a fresh install less the glow
    let fresh = vtium_settings::batch::Batch::fresh(&places);
    let mut text = String::new();
    for vtium_settings::batch::Entry::Path(path) in fresh.entries() {
        if *path != glow {
            text.push_str(&format!("{}\n", path.display()));
        }
    }
    assert!(text.contains(&mask.display().to_string()), "{text}");
    let targets = Targets {
        configdir: root.join("etc"),
        frits: Ok(root.join("etc/fonts")),
        vtium: root.join("bin/vtium").into(),
    };
    let plan = Plan {
        files: vec![FileEdit {
            path: places.file.clone(),
            old: None,
            new: text.clone(),
        }],
        ..Plan::default()
    };
    let bundle = write_draft(&root.join("bundles"), &plan, &targets).expect("a bundle");
    let ran = run(&root, &["apply", bundle.to_str().expect("a path")]);
    assert_eq!(ran.status, Some(0), "{}", ran.said());
    let record = root.join("machine/var/lib/vtium/shipped.conf");
    let kept = std::fs::read_to_string(&record).unwrap_or_else(|e| panic!("{e}\n{}", ran.said()));
    assert!(kept.contains(&glow.display().to_string()), "{kept}");
    assert!(
        ran.out.contains(&format!("wrote\t{}", record.display())),
        "{}",
        ran.said()
    );
    // the upgrade that follows finds nothing new, and the glow stays off
    for dir in [root.as_path(), &root.join("etc"), &root.join("machine")] {
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755)).expect("a mode");
    }
    let uid = std::os::unix::fs::MetadataExt::uid(&std::fs::metadata(&root).expect("the root"));
    let trust = vtium_settings::Trust::owner(uid).below(&root);
    let done = vtium_settings::batch::activate_shipped(&places, &record, &trust, "9.9.9")
        .expect("the upgrade runs");
    assert_eq!(
        done,
        vtium_settings::batch::Upgraded::Unchanged { record: false }
    );
    assert_eq!(
        std::fs::read_to_string(&places.file).expect("batch.conf"),
        text
    );
}

/// `activate-shipped` changes root's files, so a user's run is refused
/// with the command to run instead, and changes nothing; an argument is a
/// usage error.
#[test]
fn activate_shipped_runs_as_root_alone() {
    let root = fixture("shipped-user");
    let ran = run(&root, &["activate-shipped"]);
    assert_eq!(ran.status, Some(1), "{}", ran.said());
    assert!(
        ran.err
            .contains(&vtium_settings::batch::words::shipped_as_root(
                "vtium-config"
            )),
        "{}",
        ran.said()
    );
    assert!(!root.join("etc/batch.conf").exists());
    assert!(!root.join("machine/var/lib/vtium").exists());
    let ran = run(&root, &["activate-shipped", "now"]);
    assert_eq!(ran.status, Some(2), "{}", ran.said());
}

#[path = "common/scan.rs"]
mod scan;

#[test]
fn fonts_files_prints_only_the_settled_attempt_in_order() {
    for (name, last) in [("replace", 2), ("replace-twice", 3)] {
        let root = fixture(name);
        let folder = root.join("machine/usr/share/fonts");
        for i in 0..256 {
            std::fs::write(folder.join(format!("{i:03}.ttf")), []).unwrap();
        }
        let program = root.join("bin/helper");
        scan::helper(&program, &[1, 2, 2, last]);
        let ran = run(
            &root,
            &["--helper", program.to_str().unwrap(), "fonts", "--files"],
        );
        assert_eq!(ran.status, Some(0), "{}", ran.err);
        let rows: Vec<_> = ran.out.lines().collect();
        assert_eq!(rows.len(), 257);
        for (i, row) in rows[..256].iter().enumerate() {
            assert!(
                row.starts_with(&format!("{}/{i:03}.ttf\t", folder.display())),
                "{row}"
            );
            assert!(row.contains("NEW"), "{row}");
        }
        assert!(rows[256].contains(MACHINE_FONT));
        let expected = if last == 2 {
            "NEW"
        } else {
            vtium_config_core::words::HELPER_CHANGED
        };
        assert!(rows[256].contains(expected), "{}", rows[256]);
        assert_eq!(
            std::fs::read_to_string(program.with_extension("count")).unwrap(),
            "4\n"
        );
    }
}

#[test]
fn fonts_files_checks_the_helper_even_when_every_font_is_cached() {
    let root = fixture("files-cache");
    let program = root.join("bin/helper");
    scan::helper(&program, &[1, 1, 2, 2, 2]);
    // The second start gives the same pair with a different release.
    // It ends after the greeting, so only the cache can supply the row.
    for n in [2, 4] {
        let file = program.with_extension(n.to_string());
        std::fs::OpenOptions::new()
            .write(true)
            .open(file)
            .unwrap()
            .set_len(17)
            .unwrap();
    }
    let args = ["--helper", program.to_str().unwrap(), "fonts", "--files"];
    for (i, word) in ["OLD", "OLD", "NEW", "NEW"].into_iter().enumerate() {
        let ran = run(&root, &args);
        assert_eq!(ran.status, Some(0), "{}", ran.err);
        assert_eq!(ran.out.lines().count(), 1);
        assert!(ran.out.contains(word), "{}", ran.out);
        assert_eq!(
            std::fs::read_to_string(program.with_extension("count")).unwrap(),
            format!("{}\n", i + 1)
        );
    }
    // A new path sorts ahead of the hit, which the worker sees first.
    std::fs::write(root.join("machine/usr/share/fonts/000.ttf"), []).unwrap();
    let ran = run(&root, &args);
    let rows: Vec<_> = ran.out.lines().collect();
    assert_eq!(rows.len(), 2, "{}", ran.said());
    assert!(
        rows[0].contains("000.ttf") && rows[1].contains(MACHINE_FONT),
        "{}",
        ran.out
    );
    assert!(rows.iter().all(|r| r.contains("NEW")));
    assert_eq!(
        std::fs::read_to_string(program.with_extension("count")).unwrap(),
        "5\n"
    );
}
