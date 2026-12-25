//! The commands that list, check and change the console's fonts and
//! settings (ADR-1201 D2), run as the binary in a temporary directory
//! standing in for `/etc/vtium` through the tool's path options, never as
//! root: each change a user makes is a draft, which `apply` installs.

#[path = "common/font_helper.rs"]
mod font_helper;

#[path = "common/home.rs"]
mod home;

use std::path::{Path, PathBuf};

#[path = "common/console.rs"]
mod console;
use console::vtium;

use vtium_config_core::apply::words as aw;
use vtium_config_core::commands::words as cmdw;
use vtium_testscript as script;

const BIN: &str = env!("CARGO_BIN_EXE_vtium-config");

/// A configuration directory, a frits directory holding `tiny` and
/// `spare`, and a state directory for drafts, all the test's own.
struct Fixture {
    root: PathBuf,
}

fn fixture(name: &str, conf: Option<&str>) -> Fixture {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("commands")
        .join(name);
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("a fresh fixture");
    }
    let fonts = root.join("etc/fonts");
    std::fs::create_dir_all(&fonts).expect("the fixture");
    std::fs::create_dir_all(root.join("state")).expect("the state");
    // the runtime folder where install, run as the user, makes the private
    // folder for its check's copies of the draft's frits
    std::fs::create_dir_all(root.join("run")).expect("the runtime folder");
    std::fs::set_permissions(
        root.join("run"),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .expect("the runtime folder's mode");
    std::fs::write(fonts.join("tiny.vtfrit"), "source=builtin:unscii-8\n").expect("a frit");
    std::fs::write(fonts.join("spare.vtfrit"), "source=builtin:unifont\n").expect("a frit");
    if let Some(conf) = conf {
        std::fs::write(root.join("etc/vtium.conf"), conf).expect("vtium.conf");
    }
    Fixture { root }
}

/// What a command printed: its status, its standard output and its
/// standard error.
struct Ran {
    status: i32,
    out: String,
    err: String,
}

impl Fixture {
    fn etc(&self) -> PathBuf {
        self.root.join("etc")
    }

    /// The tool's path options for the fixture.
    fn options(&self) -> Vec<std::ffi::OsString> {
        vec![
            "--configdir".into(),
            self.etc().into(),
            "--frits".into(),
            self.etc().join("fonts").into(),
            "--vtium".into(),
            vtium().into(),
        ]
    }

    /// `vtium-config` with the fixture's options and `args`, its drafts
    /// under the fixture's state directory.
    fn run(&self, args: &[&str]) -> Ran {
        let o = home::command(BIN)
            .args(self.options())
            .args(args)
            .env("XDG_STATE_HOME", self.root.join("state"))
            .env("XDG_CONFIG_HOME", self.root.join("config"))
            .env("XDG_RUNTIME_DIR", self.root.join("run"))
            .output()
            .expect("the binary runs");
        Ran {
            status: o.status.code().unwrap_or(-1),
            out: String::from_utf8_lossy(&o.stdout).into_owned(),
            err: String::from_utf8_lossy(&o.stderr).into_owned(),
        }
    }

    /// `vtium-config` with the fixture's configuration directory and
    /// console but no `--frits`, run in `cwd`, its drafts under the
    /// fixture's state directory.
    fn run_bare(&self, cwd: &Path, args: &[&str]) -> Ran {
        let o = home::command(BIN)
            .arg("--configdir")
            .arg(self.etc())
            .arg("--vtium")
            .arg(vtium())
            .args(args)
            .current_dir(cwd)
            .env("XDG_STATE_HOME", self.root.join("state"))
            .env("XDG_CONFIG_HOME", self.root.join("config"))
            .output()
            .expect("the binary runs");
        Ran {
            status: o.status.code().unwrap_or(-1),
            out: String::from_utf8_lossy(&o.stdout).into_owned(),
            err: String::from_utf8_lossy(&o.stderr).into_owned(),
        }
    }

    /// The draft a change printed, after checking that nothing is
    /// installed yet, then `apply` run on it as the printed command runs it.
    fn apply_printed(&self, ran: &Ran) -> Ran {
        assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
        let draft = ran
            .out
            .lines()
            .find_map(|l| l.strip_prefix("draft\t"))
            .expect("the draft's line");
        let run = ran
            .out
            .lines()
            .find_map(|l| l.strip_prefix("run\t"))
            .expect("the command's line");
        assert!(run.ends_with(&format!("apply {draft}")), "{run}");
        assert!(
            draft.starts_with(
                self.root
                    .join("state/vtium/drafts")
                    .to_str()
                    .expect("a path")
            ),
            "{draft}"
        );
        self.run(&["apply", draft])
    }

    /// The file in the current draft's font set folder that a change
    /// printed it wrote, named `file`, after checking that the change
    /// succeeded and that the folder is the draft's, beside the drafts
    /// under the fixture's own XDG config directory.
    fn kept(&self, ran: &Ran, file: &str) -> PathBuf {
        assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
        let wrote = ran
            .out
            .lines()
            .next()
            .and_then(|l| l.strip_prefix("wrote "))
            .unwrap_or_else(|| panic!("no wrote line in\n{}", ran.out));
        let path = PathBuf::from(wrote);
        let drafts = self.root.join("config/vtium/drafts");
        assert!(path.starts_with(&drafts), "{wrote}");
        assert!(
            path.parent()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with(".frits")),
            "{wrote}"
        );
        assert!(path.ends_with(file), "{wrote}");
        path
    }

    /// `install --force`, which installs the current draft and its font set
    /// folder through `apply` as the user, the fixture's directories
    /// standing in for the system's. `--force` lets a draft whose only
    /// problem is that it wires no complete route install, since the
    /// fixture has no devices of its own.
    fn install(&self) -> Ran {
        let ran = self.run(&["install", "--force"]);
        assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
        ran
    }
}

/// `remove-frit` keeps the removal of an installed frit in the current
/// draft's font set folder and installs nothing, and `install` then
/// removes the frit and keeps it as `.bak`. A removal is kept even when
/// vtium.conf's `font-name` names the frit: the check lists the line, and
/// the install refuses the draft. A built-in font, a set of the catalog, a
/// name a frit cannot have and a frit that is neither installed nor in the
/// draft are refused.
///
/// References:
/// - ADR-1403 D8, "Every font set change is kept at once": `remove-frit` writes the current draft's folder, also when a look names the frit.
#[test]
fn remove_frit_keeps_the_removal_in_the_draft_until_install() {
    let f = fixture("remove", None);
    let fonts = f.etc().join("fonts");
    // the console finds the fixture's frits where font-frits points
    std::fs::write(
        f.etc().join("vtium.conf"),
        format!(
            "font-frits={}\nversion = 1\n[look big]\nfont-name = tiny\n[display-group a]\nlook = big\n",
            fonts.display()
        ),
    )
    .expect("vtium.conf");
    std::fs::create_dir_all(fonts.join("console")).expect("a category folder");
    std::fs::write(fonts.join("console/cat.vtfrit"), "source=builtin:unifont\n").expect("a frit");
    for (name, says) in [
        ("vtium-builtin", "built-in font"),
        ("cat", "a font set of vtium's catalog"),
        ("nosuch", "no installed font set has that name"),
        ("../x", "there is no font set named"),
    ] {
        let ran = f.run(&["remove-frit", name]);
        assert_eq!(ran.status, 1, "{name}: {}", ran.out);
        assert!(ran.err.contains(says), "{name}: {}", ran.err);
    }
    // the refusal names the catalog's file, and the TUI's r refuses the
    // catalog's set in the same words
    let why =
        vtium_config::commands::removal_refusal(Some(&fonts), "cat").expect("the catalog's set");
    assert_eq!(
        why,
        cmdw::catalog_not_removed("cat", fonts.join("console/cat.vtfrit").display())
    );
    assert_eq!(
        f.run(&["remove-frit", "cat"]).err,
        format!("vtium-config: {why}\n")
    );
    let ran = f.run(&["remove-frit", "tiny"]);
    let removal = f.kept(&ran, "tiny.removed");
    assert!(removal.is_file());
    assert!(
        ran.out.contains(".conf:4: ") && ran.out.contains("tiny"),
        "the check names the look's line that uses tiny: {}",
        ran.out
    );
    let refused = f.run(&["install", "--force"]);
    assert_eq!(refused.status, 1, "{}{}", refused.out, refused.err);
    assert!(fonts.join("tiny.vtfrit").exists());
    f.run(&["revert"]);
    let ran = f.run(&["remove-frit", "spare"]);
    f.kept(&ran, "spare.removed");
    assert!(
        fonts.join("spare.vtfrit").exists(),
        "a removal waits in the draft"
    );
    f.install();
    assert!(!fonts.join("spare.vtfrit").exists());
    assert_eq!(
        std::fs::read_to_string(fonts.join("spare.vtfrit.bak")).expect("kept as .bak"),
        "source=builtin:unifont\n"
    );
    assert!(fonts.join("tiny.vtfrit").exists());
}

/// `new-frit` keeps the frit it makes, from fonts or from a file, in the
/// current draft's font set folder and installs nothing, and `install`
/// then writes it into the frits' directory. `remove-frit` on a frit that
/// only the draft adds takes it back out of the draft. Neither command
/// takes `--install`.
///
/// References:
/// - ADR-1403 D8, "Every font set change is kept at once": `new-frit` writes the current draft's folder and installs nothing.
/// - ADR-1201 D2: a command that writes installs nothing, and `install` installs.
#[test]
fn new_frit_keeps_the_frit_in_the_draft_until_install() {
    let f = fixture("new", None);
    let fonts = f.etc().join("fonts");
    let ran = f.run(&[
        "new-frit",
        "builtin:unscii-8",
        "Some Family",
        "--name",
        "mine",
        "--cell",
        "8x16",
    ]);
    let kept = f.kept(&ran, "mine.vtfrit");
    assert!(
        !fonts.join("mine.vtfrit").exists(),
        "the frit waits in the draft"
    );
    f.install();
    let made = std::fs::read_to_string(fonts.join("mine.vtfrit")).expect("the new frit");
    assert_eq!(
        std::fs::read_to_string(&kept).ok(),
        None,
        "the install settles the folder"
    );
    assert!(made.contains("\nname=mine\n"), "{made}");
    assert!(
        made.contains("\nsource=builtin:unscii-8\nsource=font:Some Family\ncell=8x16\n"),
        "{made}"
    );
    // remove-frit takes back a frit that only the draft adds
    let ran = f.run(&["new-frit", "builtin:unifont", "--name", "later"]);
    let later = f.kept(&ran, "later.vtfrit");
    let ran = f.run(&["remove-frit", "later"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert!(
        ran.out
            .starts_with(&format!("removed {}\n", later.display())),
        "{}",
        ran.out
    );
    assert!(!later.exists());
    // the template prints a frit that --from takes, named by its file, and
    // install installs it
    let template = f.run(&["new-frit", "--template"]);
    assert_eq!(template.status, 0, "{}", template.err);
    let file = f.root.join("edited.vtfrit");
    std::fs::write(&file, &template.out).expect("the template");
    let from = f.run(&["new-frit", "--from", file.to_str().expect("a path")]);
    f.kept(&from, "edited.vtfrit");
    assert!(
        !fonts.join("edited.vtfrit").exists(),
        "the frit waits in the draft"
    );
    f.install();
    assert_eq!(
        std::fs::read_to_string(fonts.join("edited.vtfrit")).expect("installed"),
        template.out
    );
    assert!(!fonts.join("later.vtfrit").exists());
    // a name the console keeps for a built-in font, a frit the reader
    // refuses and words new does not take are refused, and draft nothing
    for (args, status, says) in [
        (
            &["new-frit", "x", "--name", "vtium-builtin"][..],
            1,
            "cannot be a font set's name",
        ),
        (&["new-frit", "x", "--cell", "200x200"], 1, "cell="),
        (
            &["new-frit", "--from", "/nonexistent.vtfrit"],
            1,
            "nonexistent",
        ),
        (&["new-frit", "--frobnicate"], 2, "--frobnicate"),
        (&["new-frit", "x", "--from", "y"], 2, "takes"),
        (&["new-frit", "--template", "--name", "x"], 2, "--template"),
        (
            &["new-frit", "x", "--install"],
            2,
            "new-frit has no option --install",
        ),
        (
            &["new-frit", "--from", "y.vtfrit", "--install"],
            2,
            "new-frit has no option --install",
        ),
        (
            &["remove-frit", "x", "--install"],
            2,
            vtium_config_core::commands::words::REMOVE_FRIT_TAKES,
        ),
        (
            &["remove-frit", "--install"],
            2,
            "remove-frit has no option --install",
        ),
    ] {
        let ran = f.run(args);
        assert_eq!(ran.status, status, "{args:?}: {}", ran.out);
        assert!(ran.err.contains(says), "{args:?}: {}", ran.err);
        assert!(ran.out.is_empty(), "{args:?}: {}", ran.out);
    }
}

// new-frit --layer, once for each layer, writes the layers after the
// fonts in the order of their roles, script, symbols, emoji and fallback,
// whatever order the flags come in. An unknown layer, a layer named twice,
// a second layer of a role a set holds once, and layers that would take
// the set past its 16 sources are refused, and draft nothing.
//
// References:
// - ADR-1204 D5: new-frit --layer.
// - ADR-1204 D6: the roles' order, and one symbols, emoji and fallback
//   layer at most.
#[test]
fn new_frit_writes_its_layers_in_the_order_of_their_roles() {
    let f = fixture("new-layers", None);
    let fonts = f.etc().join("fonts");
    let layers = fonts.join("layers");
    std::fs::create_dir_all(&layers).expect("the layers' folder");
    for (name, role) in [
        ("unifont", "fallback"),
        ("noto-emoji", "emoji"),
        ("other-emoji", "emoji"),
        ("nerd-symbols", "symbols"),
        ("arabic", "script"),
        ("hebrew", "script"),
    ] {
        std::fs::write(
            layers.join(format!("{name}.vtlayer")),
            format!("role={role}\nsource=font:{name}\n"),
        )
        .expect("a layer");
    }
    let ran = f.run(&[
        "new-frit",
        "Iosevka Term",
        "--layer",
        "unifont",
        "--layer",
        "noto-emoji",
        "--layer",
        "hebrew",
        "--layer",
        "nerd-symbols",
        "--layer",
        "arabic",
        "--name",
        "mine",
    ]);
    f.kept(&ran, "mine.vtfrit");
    f.install();
    let made = std::fs::read_to_string(fonts.join("mine.vtfrit")).expect("the new frit");
    assert!(
        made.ends_with(
            "\nsource=font:Iosevka Term\nlayer=hebrew\nlayer=arabic\nlayer=nerd-symbols\nlayer=noto-emoji\nlayer=unifont\n"
        ),
        "{made}"
    );
    for (args, says) in [
        (
            &["new-frit", "x", "--layer", "gone"][..],
            "there is no layer gone",
        ),
        (
            &["new-frit", "x", "--layer", "arabic", "--layer", "arabic"],
            &cmdw::layer_twice("arabic"),
        ),
        (
            &[
                "new-frit",
                "x",
                "--layer",
                "noto-emoji",
                "--layer",
                "other-emoji",
            ],
            "noto-emoji and other-emoji are both emoji layers",
        ),
    ] {
        let ran = f.run(args);
        assert_eq!(ran.status, 1, "{args:?}: {}", ran.out);
        assert!(ran.err.contains(says), "{args:?}: {}", ran.err);
        assert!(ran.out.is_empty(), "{args:?}: {}", ran.out);
    }
    let ran = f.run(&["new-frit", "--template", "--layer", "arabic"]);
    assert_eq!(ran.status, 2, "{}", ran.err);
    // three script layers of six sources each give the set 19 sources
    let six: String = (0..6).map(|i| format!("source=font:S{i}\n")).collect();
    for name in ["s1", "s2", "s3"] {
        std::fs::write(
            layers.join(format!("{name}.vtlayer")),
            format!("role=script\n{six}"),
        )
        .expect("a layer");
    }
    let args = [
        "new-frit", "x", "--layer", "s1", "--layer", "s2", "--layer", "s3",
    ];
    let ran = f.run(&args);
    assert_eq!(ran.status, 1, "{}", ran.out);
    assert!(
        ran.err.contains(
            "the layer s3 would give the font set 19 sources, and a font set holds 16 at most"
        ),
        "{}",
        ran.err
    );
    assert!(ran.out.is_empty(), "{}", ran.out);
}

// new-frit keeps a font set or a layer that holds a line vtium ignores,
// such as a key vtium does not know, and prints a warning for each such
// line on standard error, in the words `vtium-config check` uses: the
// file and line, why, and that vtium reads the rest of the font set.
//
// References:
// - ADR-1510 D2: an unknown or misplaced key is reported with its file
//   and line, and ignored alone.
#[test]
fn new_frit_warns_of_each_line_vtium_ignores() {
    let f = fixture("new-ignored", None);
    let fonts = f.etc().join("fonts");
    let layers = fonts.join("layers");
    std::fs::create_dir_all(&layers).expect("the layers' folder");
    std::fs::write(
        layers.join("sym.vtlayer"),
        "role=symbols\nsource=font:S\nfrob=1\ncell=8x16\n",
    )
    .expect("a layer");
    let ignored = vtium_font_helper::words::VTIUM_IGNORES_LINE;
    let ran = f.run(&["new-frit", "T", "--layer", "sym", "--name", "mine"]);
    f.kept(&ran, "mine.vtfrit");
    let sym = layers.join("sym.vtlayer");
    assert_eq!(
        ran.err,
        format!(
            "warning\t{0}:3: frob= is not a key vtium knows. {ignored}\nwarning\t{0}:4: cell= is a font set's key, which applies to every source, so a layer cannot set it. {ignored}\n",
            sym.display()
        )
    );
    // a frit's own lines, from --from, warn the same way
    let file = f.root.join("own.vtfrit");
    std::fs::write(&file, "source=font:T\nfrob=1\n").expect("the frit");
    let ran = f.run(&["new-frit", "--from", file.to_str().expect("a path")]);
    f.kept(&ran, "own.vtfrit");
    assert_eq!(
        ran.err,
        format!(
            "warning\t{}:2: frob= is not a key vtium knows. {ignored}\n",
            fonts.join("own.vtfrit").display()
        )
    );
    // a layer= line that names a layer this machine lacks, or a layer it
    // cannot read, keeps the frit and warns, as `vtium-config check` does
    std::fs::write(layers.join("bad.vtlayer"), b"role=symbols\n\xff\n").expect("a layer");
    std::fs::write(&file, "source=font:T\nlayer=gone\nlayer=bad\n").expect("the frit");
    let ran = f.run(&[
        "new-frit",
        "--from",
        file.to_str().expect("a path"),
        "--name",
        "holes",
    ]);
    f.kept(&ran, "holes.vtfrit");
    let holes = fonts.join("holes.vtfrit");
    assert_eq!(
        ran.err,
        format!(
            "warning\t{0}:2: the layer gone is missing, because there is no file {1:?}. vtium draws the font set without that layer.\nwarning\t{0}:3: vtium-config cannot read the layer bad from {2:?}: the file is not UTF-8 text. vtium draws the font set without that layer.\n",
            holes.display(),
            layers.join("gone.vtlayer").display().to_string(),
            layers.join("bad.vtlayer").display().to_string(),
        )
    );
}

// check FILE reads a frit's layers from the layers' folder of the frits'
// directory, wherever the frit being checked is.
//
// References:
// - ADR-1204 D5 and D9: the layers live in the frits' directory.
#[test]
fn check_reads_a_drafts_layers_from_the_frits_directory() {
    let f = fixture("check-layers", None);
    let layers = f.etc().join("fonts").join("layers");
    std::fs::create_dir_all(&layers).expect("the layers' folder");
    std::fs::write(
        layers.join("noto-emoji.vtlayer"),
        "role=emoji\nsource=font:Noto Color Emoji\n",
    )
    .expect("a layer");
    let draft = f.etc().join("draft.vtfrit");
    std::fs::write(&draft, "source=font:Text\nlayer=noto-emoji\n").expect("the draft");
    let ran = f.run(&["check", &draft.to_string_lossy()]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert!(!ran.out.contains("warning"), "{}", ran.out);
}

/// vtium.conf's `font-frits` names the frits' directory the console
/// reads, so with no `--frits` every command lists, writes and removes
/// frits there, and never in the build's default directory.
#[test]
fn font_frits_names_the_directory_every_command_acts_in() {
    let f = fixture("font-frits", None);
    let elsewhere = f.root.join("elsewhere");
    std::fs::write(
        f.etc().join("vtium.conf"),
        format!("font-frits={}\n", elsewhere.display()),
    )
    .expect("vtium.conf");
    every_command_acts_in(&f, &elsewhere);
}

// ADR-1403 D2: vtium-config reads vtium.conf alone, as the console does,
// so a seat file beside it is never read, whatever it sets
#[test]
fn a_seat_file_beside_vtium_conf_is_never_read() {
    let f = fixture("font-frits-seat", None);
    let elsewhere = f.root.join("elsewhere");
    let decoy = f.root.join("decoy");
    std::fs::create_dir_all(&decoy).expect("the seat file's directory");
    std::fs::write(decoy.join("decoy.vtfrit"), "source=builtin:unifont\n").expect("a frit");
    std::fs::write(
        f.etc().join("vtium.conf"),
        format!("font-frits={}\n", elsewhere.display()),
    )
    .expect("vtium.conf");
    std::fs::write(
        f.etc().join("seat0.seat.conf"),
        format!("font-frits={}\n", decoy.display()),
    )
    .expect("the seat's file");
    every_command_acts_in(&f, &elsewhere);
    assert!(decoy.join("decoy.vtfrit").is_file());
    assert!(!decoy.join("made.vtfrit").exists());
    // a relative font-frits in the seat file fails nothing
    std::fs::write(f.etc().join("seat0.seat.conf"), "font-frits=fonts\n").expect("the seat's file");
    let listed = home::command(BIN)
        .arg("--configdir")
        .arg(f.etc())
        .arg("fonts")
        .output()
        .expect("the binary runs");
    assert_eq!(
        listed.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&listed.stderr)
    );
}

/// `fonts`, `new`, `remove-frit` and `apply`, run with no `--frits`, list,
/// write and remove frits in `elsewhere`, the directory the configuration
/// files in `f` name, and leave the fixture's own frits alone.
fn every_command_acts_in(f: &Fixture, elsewhere: &Path) {
    std::fs::create_dir_all(elsewhere).expect("the frits' directory");
    std::fs::write(elsewhere.join("gone.vtfrit"), "source=builtin:unifont\n").expect("a frit");
    // the fixture's options less --frits
    let run = |args: &[&str]| {
        let o = home::command(BIN)
            .arg("--configdir")
            .arg(f.etc())
            .arg("--vtium")
            .arg(vtium())
            .args(args)
            .env("XDG_STATE_HOME", f.root.join("state"))
            .env("XDG_CONFIG_HOME", f.root.join("config"))
            .output()
            .expect("the binary runs");
        Ran {
            status: o.status.code().unwrap_or(-1),
            out: String::from_utf8_lossy(&o.stdout).into_owned(),
            err: String::from_utf8_lossy(&o.stderr).into_owned(),
        }
    };
    // the draft installed with no --frits either
    let install = || {
        let ran = run(&["install", "--force"]);
        assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    };
    let listed = run(&["fonts"]);
    assert_eq!(listed.status, 0, "{}", listed.err);
    let names: Vec<&str> = listed
        .out
        .lines()
        .filter_map(|l| l.split('\t').next())
        .collect();
    assert_eq!(names, ["gone", "vtium-builtin"], "{}", listed.out);
    f.kept(
        &run(&["new-frit", "builtin:unscii-8", "--name", "made"]),
        "made.vtfrit",
    );
    install();
    assert!(elsewhere.join("made.vtfrit").is_file());
    f.kept(&run(&["remove-frit", "gone"]), "gone.removed");
    install();
    assert!(!elsewhere.join("gone.vtfrit").exists());
    // the fixture's own frits, in the directory --frits would name, are
    // untouched
    assert!(f.etc().join("fonts/tiny.vtfrit").is_file());
    assert!(!f.etc().join("fonts/made.vtfrit").exists());
}

/// A PSF2 font of 128 glyphs 8 wide and `height` high, each glyph mapping
/// the codepoint of its number.
fn psf2(height: u32) -> Vec<u8> {
    let mut f = Vec::new();
    for v in [0x864a_b572u32, 0, 32, 1, 128, height, height, 8] {
        f.extend_from_slice(&v.to_le_bytes());
    }
    for g in 0..128 * height {
        f.push((g % 251) as u8);
    }
    for g in 0..128u8 {
        f.extend_from_slice(&[g, 0xff]);
    }
    f
}

// ADR-1202 D12: check notes a script-source= font whose height gives no
// superscript or subscript in the frit's own cell, naming its line, and
// says nothing of one that does
// covers: sgr.script
#[test]
fn check_notes_a_script_source_outside_the_range() {
    let f = fixture("check-script-source", None);
    let small = f.root.join("small.psf");
    let tiny = f.root.join("tiny.psf");
    std::fs::write(&small, psf2(8)).expect("a font");
    std::fs::write(&tiny, psf2(7)).expect("a font");
    let frit = f.root.join("t.vtfrit");
    std::fs::write(
        &frit,
        format!(
            "source=builtin:unifont\nscript-source=file:{}\nscript-source=file:{}\n",
            small.display(),
            tiny.display()
        ),
    )
    .expect("a frit");
    // the notes need no action, so they print with --verbose
    let ran = f.run(&["check", "--verbose", frit.to_str().expect("a path")]);
    assert_eq!(ran.status, 0, "{}", ran.err);
    let notes: Vec<&str> = ran
        .out
        .lines()
        .filter(|l| l.starts_with("note\t"))
        .collect();
    assert_eq!(notes.len(), 1, "{}", ran.out);
    assert!(
        notes[0].starts_with(&format!("note\t{}:3: script-source=file:", frit.display())),
        "{}",
        ran.out
    );
    assert!(
        notes[0].contains("8x16 character cell") && notes[0].contains("from 8 to 12 pixels"),
        "{}",
        ran.out
    );
    assert!(
        ran.out.ends_with(&format!("ok\t{}\n", frit.display())),
        "{}",
        ran.out
    );
}

/// `check FILE` exits 6, as `vtium check-config` does, when the only
/// warnings are about fonts that a font set needs and this machine lacks,
/// so a script reads the same status from both tools.
#[test]
fn check_passes_the_missing_fonts_status_through() {
    let f = fixture("check-missing-font", None);
    std::fs::write(
        f.etc().join("fonts").join("lacking.vtfrit"),
        "source=font:Vtium Test Font That No Machine Has\nsource=builtin:unifont\n",
    )
    .expect("a frit");
    // vtium check-config asks the font helper, the program beside this
    // binary, which fonts a look's font set lacks
    let conf = f.root.join("mine.conf");
    let text = format!(
        "font-helper={}\nfont-frits={}\nversion = 1\n[look big]\nfont-name = lacking\n[display-group a]\nlook = big\n[rules]\ndisplay * -> a\ninput * -> a\n",
        font_helper::program().display(),
        f.etc().join("fonts").display()
    );
    std::fs::write(&conf, text).expect("a conf");
    let ran = f.run(&["check", conf.to_str().expect("a path")]);
    assert_eq!(ran.status, 6, "{}{}", ran.out, ran.err);
    assert!(
        ran.out.contains("Vtium Test Font That No Machine Has"),
        "{}",
        ran.out
    );
    assert!(!ran.out.contains("ok\t"), "{}", ran.out);
}

#[test]
fn check_judges_a_frit_and_a_vtium_conf_and_writes_nothing() {
    let f = fixture("check", None);
    let good = f.root.join("good.vtfrit");
    std::fs::write(&good, "source=builtin:unifont\ncompress=yes\n").expect("a frit");
    let ran = f.run(&["check", "--verbose", good.to_str().expect("a path")]);
    assert_eq!(ran.status, 0, "{}", ran.err);
    assert!(
        ran.out.contains("warning\t"),
        "compress= warns: {}",
        ran.out
    );
    assert!(
        ran.out.ends_with(&format!("ok\t{}\n", good.display())),
        "{}",
        ran.out
    );
    // a key vtium does not know is a problem the person sees without
    // --verbose, since a misspelt key does nothing: one line names the
    // key, and the font set still reads, so the status stays 0
    let newer = f.root.join("newer.vtfrit");
    std::fs::write(&newer, "source=builtin:unifont\ncolour=red\n").expect("a frit");
    let unknown = format!(
        "{}:2: colour is not a key vtium reads. Correct the spelling, or remove the line.\n{}: 1 problem.\n",
        newer.display(),
        newer.display()
    );
    for verbose in [false, true] {
        let mut args = vec!["check", newer.to_str().expect("a path")];
        if verbose {
            args.insert(1, "--verbose");
        }
        let ran = f.run(&args);
        assert_eq!(ran.status, 0, "{}", ran.err);
        assert_eq!(ran.out, unknown, "--verbose {verbose}");
    }
    // where one key is close in spelling, the line names it
    let typo = f.root.join("typo.vtfrit");
    std::fs::write(&typo, "source=builtin:unifont\nantialas=yes\n").expect("a frit");
    let ran = f.run(&["check", typo.to_str().expect("a path")]);
    assert_eq!(ran.status, 0, "{}", ran.err);
    assert_eq!(
        ran.out,
        format!(
            "{}:2: antialas is not a key vtium reads; did you mean antialias?\n{}: 1 problem.\n",
            typo.display(),
            typo.display()
        )
    );
    // a value the key cannot take refuses the font set: the problem with
    // its line, then the summary line
    let bad = f.root.join("bad.vtfrit");
    std::fs::write(&bad, "source=builtin:unifont\nantialias=red\n").expect("a frit");
    let ran = f.run(&["check", bad.to_str().expect("a path")]);
    assert_eq!(ran.status, 1, "{}", ran.out);
    let lines: Vec<&str> = ran.out.lines().collect();
    assert_eq!(lines.len(), 2, "{}", ran.out);
    assert!(lines[0].contains("bad.vtfrit:2"), "{}", ran.out);
    assert_eq!(lines[1], format!("{}: 1 problem.", bad.display()));
    // vtium.conf is judged by the console's own check, under its own name
    let conf = f.root.join("mine.conf");
    std::fs::write(&conf, "font-size=12\nfont-size=abc\n").expect("a conf");
    let ran = f.run(&["check", conf.to_str().expect("a path")]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    assert!(
        ran.out
            .contains(&format!("{}:2: font-size", conf.display())),
        "{}",
        ran.out
    );
    assert!(
        ran.out
            .ends_with(&format!("{}: 1 problem.\n", conf.display())),
        "one summary line ends the problems: {}",
        ran.out
    );
    std::fs::write(&conf, "font-size=12\n").expect("a conf");
    let ran = f.run(&["check", conf.to_str().expect("a path")]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert_eq!(ran.out, format!("ok\t{}\n", conf.display()));
    assert!(!f.root.join("state/vtium").exists(), "check writes nothing");
}

/// The console's check writes notes outside its status, which need no
/// action: `check` leaves them out and `check --verbose` prints them, and
/// the summary line stays last in both.
#[test]
fn check_prints_the_notes_only_with_verbose() {
    let f = fixture("check-verbose", None);
    let conf = f.root.join("mine.conf");
    std::fs::write(&conf, "version = 1\nfont-size=12\nfont-size=abc\n").expect("a conf");
    let quiet = f.run(&["check", conf.to_str().expect("a path")]);
    let verbose = f.run(&["check", "--verbose", conf.to_str().expect("a path")]);
    assert_eq!(quiet.status, 1, "{}{}", quiet.out, quiet.err);
    assert_eq!(verbose.status, 1, "{}{}", verbose.out, verbose.err);
    // the real check notes the policy a file runs under on every file
    let note = "The policy is open";
    assert!(!quiet.out.contains(note), "{}", quiet.out);
    assert!(verbose.out.contains(note), "{}", verbose.out);
    for ran in [&quiet, &verbose] {
        assert_eq!(
            ran.out.lines().last(),
            Some(format!("{}: 1 problem.", conf.display()).as_str()),
            "{}",
            ran.out
        );
    }
}

/// A check that ends with no word on why, as one killed by a signal,
/// still names a problem: what happened to the check, beside the file,
/// and then the summary line.
#[test]
fn check_says_what_happened_when_the_console_s_check_names_no_problem() {
    let f = fixture("check-killed", None);
    let conf = f.root.join("mine.conf");
    std::fs::write(&conf, "version = 1\n").expect("a conf");
    let killed = f.root.join("killed-vtium");
    script::executable(&killed, "#!/bin/sh\nkill -9 $$\n");
    let o = home::command(BIN)
        .arg("--configdir")
        .arg(f.etc())
        .arg("--frits")
        .arg(f.etc().join("fonts"))
        .arg("--vtium")
        .arg(&killed)
        .args(["check", conf.to_str().expect("a path")])
        .env("XDG_STATE_HOME", f.root.join("state"))
        .env("XDG_CONFIG_HOME", f.root.join("config"))
        .env("XDG_RUNTIME_DIR", f.root.join("run"))
        .output()
        .expect("the binary runs");
    let out = String::from_utf8_lossy(&o.stdout);
    assert_eq!(o.status.code(), Some(1), "{out}");
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2, "{out}");
    assert_eq!(
        lines[0],
        format!(
            "{}: vtium check-config stopped before it named a problem (signal: 9 (SIGKILL)).",
            conf.display()
        )
    );
    assert_eq!(lines[1], format!("{}: 1 problem.", conf.display()));
}

/// `check --all` reads every font set in the font sets' directory as
/// `check NAME.vtfrit` does: each problem with its file and line, the
/// warnings only with `--verbose`, and one summary line that names the
/// directory.
#[test]
fn check_all_judges_every_font_set_with_one_summary_line() {
    let f = fixture("check-all", None);
    let fonts = f.etc().join("fonts");
    std::fs::write(
        fonts.join("wordy.vtfrit"),
        "source=builtin:unifont\ncolour=red\n",
    )
    .expect("a frit");
    // a key vtium does not know is a problem the person sees, and the
    // font set still reads, so the status stays 0
    let ran = f.run(&["check", "--all"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert_eq!(
        ran.out,
        format!(
            "{}:2: colour is not a key vtium reads. Correct the spelling, or remove the line.\n{}: 1 problem.\n",
            fonts.join("wordy.vtfrit").display(),
            fonts.display()
        )
    );
    std::fs::write(
        fonts.join("wordy.vtfrit"),
        "source=builtin:unifont\ncompress=yes\n",
    )
    .expect("a frit");
    let ran = f.run(&["check", "--all"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert_eq!(ran.out, format!("ok\t{}\n", fonts.display()));
    let ran = f.run(&["check", "--all", "--verbose"]);
    assert!(ran.out.contains("wordy.vtfrit:2: compress="), "{}", ran.out);
    std::fs::write(
        fonts.join("broken.vtfrit"),
        "source=builtin:unifont\nantialias=red\n",
    )
    .expect("a frit");
    let ran = f.run(&["check", "--all"]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    assert!(ran.out.contains("broken.vtfrit:2"), "{}", ran.out);
    assert!(!ran.out.contains("compress="), "{}", ran.out);
    assert!(
        ran.out
            .ends_with(&format!("{}: 1 problem.\n", fonts.display())),
        "{}",
        ran.out
    );
    // --all checks the machine's font sets, not a file beside them
    let ran = f.run(&["check", "--all", "x.conf"]);
    assert_eq!(ran.status, 2, "{}{}", ran.out, ran.err);
}

/// A file holding only sections, as `heads.conf` did, is a vtium.conf like
/// any other, checked by the console's own `vtium check-config` as a
/// candidate, both its parts in one run (ADR-1403 D3): each error names
/// the file and its line, and a file that reads is ok.
#[test]
fn check_judges_a_file_of_sections_as_the_console_reads_it() {
    let f = fixture("check-heads", None);
    let dir = f.root.join("candidate");
    std::fs::create_dir_all(&dir).expect("the directory");
    let heads = dir.join("heads.conf");
    std::fs::write(
        &heads,
        "version = 1\n[display-group desk]\n[rules]\ndisplay * -> desk\ninput * -> desk\n",
    )
    .expect("a head file");
    let ran = f.run(&["check", heads.to_str().expect("a path")]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert_eq!(ran.out, format!("ok\t{}\n", heads.display()));
    std::fs::write(
        &heads,
        "version = 1\n[display-group desk]\nfrobnicate = 2\n[rules]\ndisplay * -> desk\n",
    )
    .expect("a head file");
    let ran = f.run(&["check", heads.to_str().expect("a path")]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    assert!(
        ran.out.contains(&format!("{}:3:", heads.display())),
        "{}{}",
        ran.out,
        ran.err
    );
    assert!(!ran.out.contains("ok\t"), "{}", ran.out);
    assert!(!f.root.join("state/vtium").exists(), "check writes nothing");
}

#[test]
fn fonts_lists_each_font_its_state_and_the_sources_this_machine_lacks() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    let f = fixture("fonts", None);
    let fonts = f.etc().join("fonts");
    std::fs::write(
        fonts.join("half.vtfrit"),
        "source=font:No Such Family Anywhere\nsource=builtin:unifont\n",
    )
    .expect("a frit");
    std::fs::write(
        fonts.join("none.vtfrit"),
        "source=font:No Such Family Anywhere\nversion=2.304\nurl=https://example.org/nsfa\n",
    )
    .expect("a frit");
    std::fs::write(fonts.join("broken.vtfrit"), "antialias=red\n").expect("a frit");
    let ran = f.run(&["--font-dir", "/nonexistent", "fonts"]);
    assert_eq!(ran.status, 0, "{}", ran.err);
    let lines: Vec<&str> = ran.out.lines().collect();
    assert_eq!(lines.len(), 10, "{}", ran.out);
    assert!(
        lines[0].starts_with("broken\tcannot be read: "),
        "{}",
        lines[0]
    );
    assert_eq!(lines[1], "half\treads\tfont:No Such Family Anywhere");
    assert!(
        lines[2].starts_with("none\tno font file found: "),
        "{}",
        lines[2]
    );
    assert_eq!(lines[3], "spare\treads\t");
    assert_eq!(lines[4], "tiny\treads\t");
    assert_eq!(lines[5], "vtium-builtin\tbuilt in\t");
    // the report after the list names the font half needs
    assert_eq!(
        lines[6],
        "Font set half needs the font No Such Family Anywhere, and no font of that name is installed."
    );
    // a set with no font left names its fonts as a set with some left
    // does, with the version it asks for and the font's page
    assert_eq!(
        lines[7],
        "Font set none needs the font No Such Family Anywhere, version 2.304 or later, and no font of that name is installed."
    );
    assert_eq!(
        lines[8],
        "You can get the font from https://example.org/nsfa."
    );
    assert_eq!(
        lines[9],
        "To install a font that a font set needs, see https://vtium.github.io/vtium/fonts/#install-a-missing-font."
    );
}

/// A BDF font of one character, `A`, whose `FONT_VERSION` is 3.000.
const BDF_3_000: &str = "STARTFONT 2.1\n\
    FONT -test-\n\
    SIZE 6 75 75\n\
    FONTBOUNDINGBOX 8 6 0 -1\n\
    STARTPROPERTIES 4\n\
    FONT_VERSION \"3.000\"\n\
    FONT_ASCENT 5\n\
    FONT_DESCENT 1\n\
    CHARSET_REGISTRY \"ISO10646\"\n\
    ENDPROPERTIES\n\
    CHARS 1\n\
    STARTCHAR A\n\
    ENCODING 65\n\
    DWIDTH 8 0\n\
    BBX 3 5 1 0\n\
    BITMAP\n\
    40\nA0\nE0\nA0\nA0\n\
    ENDCHAR\n\
    ENDFONT\n";

/// After its list, `fonts` names each font a set needs that is not
/// installed, with the version the set asks for and the font's page; an
/// installed font of that name that lacks a character `check=` names; an
/// older version; and a font file with a different SHA-256. A last line
/// points to the help page on installing fonts, and no line of the report
/// holds a tab, so none reads as a font's line.
///
/// References:
/// - ADR-1204 D7: vtium-config's report of missing fonts and of fonts that
///   differ.
#[test]
fn fonts_names_each_missing_or_different_font_and_its_page() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    let f = fixture("fonts-needs", None);
    let fonts = f.etc().join("fonts");
    let (older, plain) = (f.root.join("older.bdf"), f.root.join("plain.bdf"));
    std::fs::write(&older, BDF_3_000).expect("a font");
    std::fs::write(&plain, BDF_3_000).expect("a font");
    std::fs::write(
        fonts.join("want.vtfrit"),
        format!(
            "source=font:No Such Family Anywhere\n\
             version=2.304\n\
             url=https://example.org/nsfa\n\
             source=bdf:{}\n\
             version=3.1\n\
             sha256={}\n\
             url=https://example.org/older\n\
             source=bdf:{}\n\
             check=U+0041\n\
             check=U+E0B0\n\
             source=builtin:unifont\n\
             source=bdf:/nonexistent/vtium-gone.bdf\n\
             version=1.0\n\
             layer=gone\n",
            older.display(),
            "0".repeat(64),
            plain.display()
        ),
    )
    .expect("a frit");
    // a layer's font is named with the version and page its layer gives
    std::fs::create_dir_all(fonts.join("layers")).expect("the layers' folder");
    std::fs::write(
        fonts.join("layers/gone.vtlayer"),
        "role=symbols\n\
         source=font:Gone Layer Nowhere\n\
         version=1.5\n\
         url=https://example.org/layer\n",
    )
    .expect("a layer");
    let ran = f.run(&["--font-dir", "/nonexistent", "fonts"]);
    assert_eq!(ran.status, 0, "{}", ran.err);
    let report: Vec<&str> = ran.out.lines().filter(|l| !l.contains('\t')).collect();
    assert_eq!(
        report,
        [
            "Font set want needs the font No Such Family Anywhere, version 2.304 or later, and no font of that name is installed.".to_owned(),
            "You can get the font from https://example.org/nsfa.".to_owned(),
            format!(
                "Font set want needs the font {}. The font file at that path is a different font, because that font lacks the character U+E0B0. vtium does not use that font.",
                plain.display()
            ),
            // a font named by its path is a file, not an installed font
            "Font set want needs the font /nonexistent/vtium-gone.bdf, version 1.0 or later, and there is no file at that path.".to_owned(),
            "Font set want needs the font Gone Layer Nowhere, version 1.5 or later, and no font of that name is installed.".to_owned(),
            "You can get the font from https://example.org/layer.".to_owned(),
            format!(
                "Font set want asks for the font {}, version 3.1 or later. The installed font is version 3.000. vtium still uses the installed font.",
                older.display()
            ),
            "You can get the font from https://example.org/older.".to_owned(),
            vtium_settings::messages::words::font_other_file(older.display(), "want"),
            "You can get the font from https://example.org/older.".to_owned(),
            "To install a font that a font set needs, see https://vtium.github.io/vtium/fonts/#install-a-missing-font.".to_owned(),
        ]
    );
    // the font's own line still lists the sources left out
    assert!(
        ran.out.lines().any(|l| l
            == format!(
                "want\treads\tfont:No Such Family Anywhere, bdf:{}, bdf:/nonexistent/vtium-gone.bdf, font:Gone Layer Nowhere",
                plain.display()
            )),
        "{}",
        ran.out
    );
}

/// A font-frits that is no absolute path names no directory vtium-config
/// can act in: relative, it would be read against the directory the tool
/// runs in, and empty it names that directory itself. Every command that
/// lists, writes or removes frits fails, naming vtium.conf and the key,
/// and drafts nothing, while `config` still reads and sets the key so the
/// user can mend it. A vtium.conf that cannot be read fails them the same
/// way, and never falls back to the build's directory.
#[test]
fn a_font_frits_that_is_no_absolute_path_fails_every_frits_command() {
    for (name, conf) in [
        ("relative", &b"font-frits=fonts\n"[..]),
        ("empty", b"font-frits=\n"),
        ("unreadable", b"font-frits=/srv/\xff\n"),
    ] {
        let f = fixture(&format!("frits-{name}"), None);
        std::fs::write(f.etc().join("vtium.conf"), conf).expect("vtium.conf");
        let cwd = f.root.join("cwd");
        std::fs::create_dir_all(cwd.join("fonts")).expect("the directory");
        std::fs::write(cwd.join("fonts/tiny.vtfrit"), "source=builtin:unscii-8\n").expect("a frit");
        for args in [
            &["new-frit", "builtin:unscii-8", "--name", "made"][..],
            &["remove-frit", "tiny"],
            &["fonts"],
            &["preview", "tiny"],
        ] {
            let ran = f.run_bare(&cwd, args);
            assert_eq!(ran.status, 1, "{name} {args:?}: {}{}", ran.out, ran.err);
            // preview says each font's failure on its own line of output
            let said = format!("{}{}", ran.out, ran.err);
            let names = if name == "unreadable" {
                "UTF-8"
            } else {
                "font-frits"
            };
            assert!(
                said.contains("vtium.conf") && said.contains(names),
                "{name} {args:?}: {said}"
            );
            assert!(
                args[0] == "preview" || ran.out.is_empty(),
                "{name} {args:?}: {}",
                ran.out
            );
        }
        assert!(!cwd.join("fonts/made.vtfrit").exists(), "{name}");
        assert!(!cwd.join("made.vtfrit").exists(), "{name}");
        assert!(
            !f.root.join("state/vtium").exists(),
            "{name}: nothing drafted"
        );
        if name != "unreadable" {
            // the draft takes the key without the frits' directory
            let set = f.run_bare(&cwd, &["set", "font-frits", "/srv/frits"]);
            assert_eq!(set.status, 0, "{name}: {}{}", set.out, set.err);
            assert!(set.out.starts_with("wrote "), "{name}: {}", set.out);
        }
    }
}

/// A locally refused request sends nothing. The helper can still
/// check the next font set.
#[test]
fn a_refused_sources_request_leaves_the_next_set_to_check() {
    use vtium_config::serve::FritText;
    use vtium_config::specimen::{Helper, Sources, found_of};
    let frit = |name: &str| FritText {
        name: name.into(),
        text: "source=builtin:unifont\n".into(),
    };
    let found = found_of(
        &Helper::at(font_helper::program()),
        vec![frit(&"x".repeat(65)), frit("tiny")],
    );
    assert_eq!(found.len(), 2);
    assert_eq!(
        found[0].sources,
        Sources::Unknown(vtium_config_core::words::INVALID_REQUEST.into())
    );
    assert_eq!(found[1].sources, Sources::LeftOut(Vec::new()));
}

/// The list can say what is unknown. A check that asks about a script
/// source must not pass without that answer.
#[test]
fn a_missing_sources_answer_is_unknown_in_the_list_and_stops_the_check() {
    use vtium_config_core::words;
    let f = fixture("sources-no-answer", None);
    let frit = f.root.join("check.vtfrit");
    std::fs::write(
        &frit,
        "source=builtin:unifont\nscript-source=file:/absent.psf\n",
    )
    .unwrap();
    for (name, script, why) in [
        (
            "newer",
            r"printf '\027\000\000\000\011\000\000\000\377\377\377\377\001\000\000\000v'",
            words::NEWER_VTIUM.to_owned(),
        ),
        (
            "refused",
            r"printf '\003\000\000\000\003\000\000\000old'",
            words::older_helper("old"),
        ),
        ("closed", "exit 1", words::HELPER_STOPPED.to_owned()),
        ("silent", "exec sleep 30", words::HELPER_TOO_SLOW.to_owned()),
    ] {
        let helper = f.root.join(name);
        script::executable(
            &helper,
            &format!("#!/bin/sh\necho \"$1\" >> \"$0.starts\"\n{script}\n"),
        );
        let path = helper.to_str().unwrap();
        let checked = f.run(&[
            "--helper",
            path,
            "check",
            "--verbose",
            frit.to_str().unwrap(),
        ]);
        assert_eq!(checked.status, 1, "{name}: {}{}", checked.out, checked.err);
        assert!(!checked.out.contains("ok\t"), "{name}: {}", checked.out);
        assert!(checked.err.contains(&why), "{name}: {}", checked.err);
        let list = f.run(&["--helper", path, "fonts"]);
        assert_eq!(list.status, 0, "{name}: {}", list.err);
        for set in ["spare", "tiny"] {
            assert!(
                list.out.contains(&format!("{set}\treads\tunknown: {why}")),
                "{name}: {}",
                list.out
            );
        }
        assert_eq!(
            std::fs::read_to_string(helper.with_extension("starts")).unwrap(),
            "--protocol\n--protocol\n"
        );
    }
}

/// A frame of a kind that answers no sources query, as from a helper of
/// another version, is the helper's failure: it never shifts the next
/// frit's answer onto the frit before it.
#[test]
fn a_frame_of_an_unknown_kind_marks_every_frit_unknown() {
    let f = fixture("fonts-unknown-kind", None);
    let helper = f.root.join("other");
    // kind 99 with no payload, then a sources answer, kind 11, with none
    script::executable(
        &helper,
        "#!/bin/sh\nprintf '\\027\\000\\000\\000\\011\\000\\000\\000\\001\\000\\000\\000\\001\\000\\000\\000v'\nprintf '\\143\\000\\000\\000\\000\\000\\000\\000\\013\\000\\000\\000\\000\\000\\000\\000'\nexec sleep 30\n",
    );
    let ran = f.run(&["--helper", helper.to_str().expect("a path"), "fonts"]);
    assert_eq!(ran.status, 0, "{}", ran.err);
    let lines: Vec<&str> = ran.out.lines().collect();
    assert!(
        lines[0].starts_with("spare\treads\tunknown: ")
            && lines[0].contains(vtium_config_core::words::HELPER_UNEXPECTED),
        "{}",
        ran.out
    );
    assert!(
        lines[1].starts_with("tiny\treads\tunknown: "),
        "{}",
        ran.out
    );
}

/// A helper that fails as it starts, as when it cannot set
/// no-new-privileges, sends one failed frame and exits before it reads a
/// request. That failure is the helper's, never the first frit's: every
/// frit is unknown, with the helper's reason, and none draws nothing.
#[test]
fn a_helper_that_fails_at_start_marks_every_frit_unknown() {
    let f = fixture("fonts-start-fails", None);
    let helper = f.root.join("fails");
    // kind 3, a failure, of 4 bytes, then the end
    script::executable(
        &helper,
        "#!/bin/sh\nprintf '\\003\\000\\000\\000\\004\\000\\000\\000boom'\n",
    );
    let ran = f.run(&["--helper", helper.to_str().expect("a path"), "fonts"]);
    assert_eq!(ran.status, 0, "{}", ran.err);
    assert!(!ran.out.contains("no font file found"), "{}", ran.out);
    let lines: Vec<&str> = ran.out.lines().collect();
    for (at, name) in [(0, "spare"), (1, "tiny")] {
        assert!(
            lines[at].starts_with(&format!("{name}\treads\tunknown: "))
                && lines[at].contains("boom"),
            "{}",
            ran.out
        );
    }
}

/// A helper that fails as it starts may close its end before this process
/// has written its requests, so a request finds the pipe closed. The
/// helper's failed frame is still the reason. Here the helper closes its
/// input before it writes, and three frits that together outgrow a pipe make
/// the requests outlast it, so the write fails every time.
#[test]
fn a_helper_that_fails_before_the_requests_are_written_gives_its_own_reason() {
    let f = fixture("fonts-start-fails-closed", None);
    let big = format!("source=builtin:unifont\n{}", "# padding\n".repeat(5_000));
    for name in ["big1", "big2", "big3"] {
        std::fs::write(f.etc().join(format!("fonts/{name}.vtfrit")), &big).expect("a large frit");
    }
    let helper = f.root.join("fails");
    script::executable(
        &helper,
        "#!/bin/sh\nexec 0<&-\nprintf '\\003\\000\\000\\000\\004\\000\\000\\000boom'\n",
    );
    let ran = f.run(&["--helper", helper.to_str().expect("a path"), "fonts"]);
    assert_eq!(ran.status, 0, "{}", ran.err);
    let lines: Vec<&str> = ran.out.lines().collect();
    for (at, name) in [
        (0, "big1"),
        (1, "big2"),
        (2, "big3"),
        (3, "spare"),
        (4, "tiny"),
    ] {
        assert!(
            lines[at].starts_with(&format!("{name}\treads\tunknown: "))
                && lines[at].contains("boom"),
            "{}",
            ran.out
        );
    }
}

/// A helper that never answers, or answers the first frit and then stalls,
/// marks no frit as drawing nothing: the answers that came are kept, and
/// each frit still unanswered after the helper's wait is unknown. Each
/// frit is asked of a helper of its own, so the stalling helper answers
/// its first start and stalls from its second.
#[test]
fn fonts_keeps_the_answers_that_came_and_marks_the_rest_unknown() {
    let f = fixture("fonts-stalled", None);
    for (name, script, first) in [
        ("silent", "exec sleep 30", "spare\treads\tunknown: "),
        (
            // one sources answer, kind 11 with no payload, at its first
            // start, then nothing at the next
            "one-then-stalls",
            "[ -e \"$0.ran\" ] && exec sleep 30\n: > \"$0.ran\"\nprintf '\\027\\000\\000\\000\\011\\000\\000\\000\\001\\000\\000\\000\\001\\000\\000\\000v'\nprintf '\\013\\000\\000\\000\\000\\000\\000\\000'\nexec sleep 30",
            "spare\treads\t\n",
        ),
    ] {
        let helper = f.root.join(name);
        script::executable(&helper, &format!("#!/bin/sh\n{script}\n"));
        let ran = f.run(&["--helper", helper.to_str().expect("a path"), "fonts"]);
        assert_eq!(ran.status, 0, "{name}: {}", ran.err);
        assert!(
            !ran.out.contains("no font file found"),
            "{name}: {}",
            ran.out
        );
        let lines: Vec<&str> = ran.out.lines().collect();
        assert!(
            format!("{}\n", lines[0]).starts_with(first),
            "{name}: {}",
            ran.out
        );
        assert!(
            lines[1].starts_with(&format!(
                "tiny\treads\tunknown: {}",
                vtium_config_core::words::HELPER_TOO_SLOW
            )),
            "{name}: {}",
            ran.out
        );
    }
}

/// The install needs an answer about the copy it will write. A failed
/// greeting says nothing about the file.
#[test]
fn an_unknown_description_stops_install_without_refusing_the_font() {
    let f = fixture("install-unknown", None);
    let mine = f.root.join("home/.fonts/MyMono.ttf");
    test_font(&mine, "Version 1.0");
    let helper = f.root.join("other");
    script::executable(
        &helper,
        "#!/bin/sh\nprintf '\\003\\000\\000\\000\\003\\000\\000\\000old'\n",
    );
    let ran = f.run(&[
        "--helper",
        helper.to_str().unwrap(),
        "fonts",
        "--install-system",
        mine.to_str().unwrap(),
    ]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    assert!(
        ran.err.contains(&aw::not_described_why(
            mine.to_str().unwrap(),
            &vtium_config_core::words::older_helper("old")
        )),
        "{}",
        ran.err
    );
    assert!(drafts_left(&f).is_empty());
    assert!(!f.etc().join("local-fonts").exists());
}

/// The drafts left in the fixture's state directory.
fn drafts_left(f: &Fixture) -> Vec<PathBuf> {
    std::fs::read_dir(f.root.join("state/vtium/drafts"))
        .map(|dir| dir.map(|e| e.expect("an entry").path()).collect())
        .unwrap_or_default()
}

/// A font file of the test's own: `Test Mono` at `version`.
fn test_font(path: &Path, version: &str) {
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("the font's folder");
    std::fs::write(
        path,
        vtium_testfont::ttf::test_mono().build_with_version(version),
    )
    .expect("the font");
}

/// "Install as a system font" copies a font of the user's into the system
/// fonts folder, `local-fonts` beside the fixture's vtium.conf in place
/// of `/usr/local/share/fonts`, through a draft that `apply` installs:
/// mode 0644, checked against the trust rule afterwards. The same file
/// again changes nothing, and nothing outside that folder is written.
#[test]
fn a_font_of_yours_installs_as_a_system_font_once() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    use std::os::unix::fs::PermissionsExt;
    let f = fixture("system-font", None);
    let mine = f.root.join("home/.local/share/fonts/MyMono.ttf");
    test_font(&mine, "Version 1.0");
    let ran = f.run(&["fonts", "--install-system", mine.to_str().expect("a path")]);
    let target = f.etc().join("local-fonts/MyMono.ttf");
    assert!(
        ran.out.contains(&format!("write\t{}", target.display())),
        "{}{}",
        ran.out,
        ran.err
    );
    let applied = f.apply_printed(&ran);
    assert_eq!(applied.status, 0, "{}{}", applied.out, applied.err);
    assert_eq!(applied.out, format!("wrote\t{}\n", target.display()));
    assert_eq!(
        std::fs::read(&target).expect("the copy"),
        std::fs::read(&mine).expect("the font")
    );
    let mode = std::fs::metadata(&target)
        .expect("the copy")
        .permissions()
        .mode()
        & 0o7777;
    assert_eq!(mode, 0o644);
    // the same file a second time is already installed
    let again = f.run(&["fonts", "--install-system", mine.to_str().expect("a path")]);
    assert_eq!(again.status, 0, "{}{}", again.out, again.err);
    assert!(again.out.contains("already installed"), "{}", again.out);
    assert!(!again.out.contains("draft\t"), "{}", again.out);
    // the helper read a draft's copy, and the draft is gone again
    assert_eq!(drafts_left(&f).len(), 1, "{:?}", drafts_left(&f));
}

/// A draft that installs a font of the user's as a system font and
/// activates the installed copy installs both with one `install`: `apply`
/// writes the font before the batch file, so the batch file can activate
/// it, and the draft keeps neither change afterwards. This is what Save
/// does after the install's yes in the TUI.
///
/// References:
/// - ADR-1205 D5, its note of 2026-11-28: the install of a font of the person's own travels with the draft that activates it.
#[test]
fn a_font_of_yours_installs_and_activates_with_the_draft() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    let f = fixture("system-font-draft", Some("font-size=12\n"));
    let mine = f.root.join("home/.local/share/fonts/MyMono.ttf");
    test_font(&mine, "Version 1.0");
    let target = f.etc().join("local-fonts/MyMono.ttf");
    // a change makes the current draft, and its changes to the active
    // resources then install the font and activate the copy
    let set = f.run(&["set", "font-size", "13"]);
    assert_eq!(set.status, 0, "{}{}", set.out, set.err);
    let ran = f.run(&["draft", "list"]);
    let name = ran
        .out
        .lines()
        .find_map(|l| l.strip_prefix("* "))
        .and_then(|l| l.split('\t').next())
        .expect("a current draft")
        .to_owned();
    let changes = f.root.join(format!("config/vtium/drafts/{name}.batch"));
    std::fs::write(
        &changes,
        format!(
            "install {}\t{}\nactivate {}\n",
            mine.display(),
            target.display(),
            target.display()
        ),
    )
    .expect("the draft's changes");
    let installed = f.install();
    assert!(
        installed
            .out
            .contains(&format!("wrote\t{}", target.display())),
        "{}{}",
        installed.out,
        installed.err
    );
    assert_eq!(
        std::fs::read(&target).expect("the copy"),
        std::fs::read(&mine).expect("the font")
    );
    let batch = std::fs::read_to_string(f.etc().join("batch.conf")).expect("the batch file");
    assert!(
        batch.lines().any(|l| l == target.to_str().expect("a path")),
        "{batch}"
    );
    assert!(!changes.exists(), "the draft keeps no change it installed");
}

/// One Save in the TUI carries a font of the person's own and the answer
/// to the restart question in the same install bundle: the privileged
/// step runs once, installs the font with the font helper before the
/// batch file that activates it, and finds the answer in the bundle's
/// manifest, where root's `apply` acts on it for the system's files. The
/// fixture's directories are not the system's, so this `apply` writes the
/// files and takes no step on the VTs.
///
/// References:
/// - ADR-1205 D5, its note of 2026-11-28: the install of a font of the person's own travels with the draft that activates it.
/// - ADR-1403 D8, its note of 2026-11-28 on Save's last screen: the bundle records the answer, so sudo asks once.
#[test]
fn one_save_installs_a_font_of_yours_and_carries_the_restart_answer() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    use std::ffi::OsString;
    use vtium_config::draft::{After, Plan};
    let f = fixture("system-font-restart", Some("font-size=12\n"));
    // an installed batch file, so the save, which this test runs in its
    // own process on this machine, and the apply, which the binary runs on
    // the tests' machine, start from the same batch, where each would
    // otherwise start from the list of a fresh install of its own machine
    std::fs::write(f.etc().join("batch.conf"), "# the fixture's batch\n").expect("a batch file");
    let mine = f.root.join("home/.local/share/fonts/MyMono.ttf");
    test_font(&mine, "Version 1.0");
    let target = f.etc().join("local-fonts/MyMono.ttf");
    let set = f.run(&["set", "font-size", "13"]);
    assert_eq!(set.status, 0, "{}{}", set.out, set.err);
    let ran = f.run(&["draft", "list"]);
    let name = ran
        .out
        .lines()
        .find_map(|l| l.strip_prefix("* "))
        .and_then(|l| l.split('\t').next())
        .expect("a current draft")
        .to_owned();
    let changes = f.root.join(format!("config/vtium/drafts/{name}.batch"));
    std::fs::write(
        &changes,
        format!(
            "install {}\t{}\nactivate {}\n",
            mine.display(),
            target.display(),
            target.display()
        ),
    )
    .expect("the draft's changes");
    // the TUI's save step, with the fixture's directories and the real
    // font helper
    let root = f.root.clone();
    let store = vtium_config::store::Store::locate(
        rustix::process::geteuid().as_raw(),
        move |var: &str| match var {
            "HOME" => Some(root.join("home").into()),
            "XDG_CONFIG_HOME" => Some(root.join("config").into()),
            "XDG_STATE_HOME" => Some(root.join("state").into()),
            _ => None,
        },
        |_| None,
    )
    .expect("the store");
    let paths = vtium_config::places::Paths {
        configdir: f.etc(),
        frits: Ok(f.etc().join("fonts")),
        drafts: f.root.join("state/vtium/drafts"),
        sudo: "sudo".into(),
        vtium: vtium().into(),
        helper: vtium_config::specimen::Helper::at(BIN),
        sys: f.root.join("sys"),
    };
    let session = vtium_config::drafts::Session {
        store,
        paths: &paths,
    };
    // each run of the privileged step, which the test runs as the binary
    // with the fixture's runtime folder, and the bundle it was given
    let mut applies: Vec<PathBuf> = Vec::new();
    let mut run = |argv: &[OsString]| -> std::io::Result<(bool, String)> {
        let (program, args) = argv.split_first().expect("a command");
        assert!(
            args.iter().any(|a| a == "apply"),
            "{program:?} {args:?} is no apply"
        );
        applies.push(PathBuf::from(args.last().expect("the bundle")));
        let o = home::command(BIN)
            .args(args)
            .env("XDG_RUNTIME_DIR", f.root.join("run"))
            .output()?;
        Ok((
            o.status.success(),
            format!(
                "{}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            ),
        ))
    };
    let yes = Plan {
        after: After::Restart,
        ..Plan::default()
    };
    let saved = vtium_config_tui::save::privileged::step(&session, &name, &yes, &mut run)
        .expect("the save");
    drop(run);
    assert_eq!(applies.len(), 1, "{}", saved.said);
    assert!(
        saved.said.contains(&format!("wrote\t{}", target.display())),
        "{}",
        saved.said
    );
    assert_eq!(
        std::fs::read(&target).expect("the copy"),
        std::fs::read(&mine).expect("the font")
    );
    let batch = std::fs::read_to_string(f.etc().join("batch.conf")).expect("the batch file");
    assert!(
        batch.lines().any(|l| l == target.to_str().expect("a path")),
        "{batch}"
    );
    // the one bundle holds the font and the answer
    let bundle = &applies[0];
    assert!(
        bundle.join("system-font/MyMono.ttf").is_file(),
        "{bundle:?}"
    );
    let manifest = std::fs::read_to_string(bundle.join("MANIFEST")).expect("the manifest");
    assert!(
        manifest.lines().any(|l| l == "after\trestart"),
        "{manifest}"
    );
    assert!(!changes.exists(), "the draft keeps no change it installed");
}

/// The system fonts folder that `apply` makes, and every folder above it
/// that it makes, can be read by every user, whatever umask `apply` runs
/// under: `sudo` keeps the person's umask, and with 077 neither the font
/// helper nor another user's fontconfig could reach the font.
#[test]
fn the_fonts_folder_apply_makes_is_readable_under_any_umask() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    use std::os::unix::fs::PermissionsExt;
    let f = fixture("system-font-umask", None);
    let mine = f.root.join("home/.fonts/MyMono.ttf");
    test_font(&mine, "Version 1.0");
    let ran = f.run(&["fonts", "--install-system", mine.to_str().expect("a path")]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    let draft = ran
        .out
        .lines()
        .find_map(|l| l.strip_prefix("draft\t"))
        .expect("the draft's line");
    let o = home::command("/bin/sh")
        .arg("-c")
        .arg("umask 077 && exec \"$0\" \"$@\"")
        .arg(BIN)
        .args(f.options())
        .args(["apply", draft])
        .env("XDG_STATE_HOME", f.root.join("state"))
        .env("XDG_CONFIG_HOME", f.root.join("config"))
        .output()
        .expect("the binary runs");
    let said = String::from_utf8_lossy(&o.stdout);
    assert!(
        said.starts_with("wrote\t"),
        "{said}{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let mode = |p: &Path| std::fs::metadata(p).expect("the path").permissions().mode() & 0o7777;
    let folder = f.etc().join("local-fonts");
    assert_eq!(mode(&folder), 0o755);
    assert_eq!(mode(&folder.join("MyMono.ttf")), 0o644);
}

/// `apply` describes the draft's font through the font helper before it
/// installs it, so a file swapped into the draft after the user's own
/// check never reaches the system fonts folder, even when it starts like
/// a font. A user who may run only `sudo vtium-config apply DIR` could
/// otherwise place any bytes there as root's.
#[test]
fn apply_installs_only_a_font_the_font_helper_describes() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    let f = fixture("system-font-swapped", None);
    let mine = f.root.join("home/.fonts/MyMono.ttf");
    test_font(&mine, "Version 1.0");
    let ran = f.run(&["fonts", "--install-system", mine.to_str().expect("a path")]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    let draft = ran
        .out
        .lines()
        .find_map(|l| l.strip_prefix("draft\t"))
        .expect("the draft's line");
    // the copy the helper read is replaced with bytes that start like an
    // OpenType font and are none
    let copy = Path::new(draft).join("system-font/MyMono.ttf");
    std::fs::write(&copy, b"OTTO and then anything at all").expect("the swap");
    let applied = f.apply_printed(&ran);
    assert_eq!(applied.status, 1, "{}{}", applied.out, applied.err);
    assert!(
        applied.err.starts_with(&format!(
            "vtium-config: {}",
            aw::not_a_font("system-font/MyMono.ttf", "")
        )),
        "{}",
        applied.err
    );
    assert!(
        applied
            .err
            .ends_with(&format!("\n{}\n", aw::NOTHING_INSTALLED)),
        "{}",
        applied.err
    );
    assert!(!f.etc().join("local-fonts/MyMono.ttf").exists());
}

/// A font written into a folder that fails the trust rule, as a folder
/// any user can write does, is written and then reported as one that
/// vtium cannot activate, and the apply fails.
#[test]
fn a_system_font_that_fails_the_trust_rule_is_reported() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    use std::os::unix::fs::PermissionsExt;
    let f = fixture("system-font-untrusted", None);
    let draft = f.root.join("draft");
    std::fs::create_dir_all(draft.join("system-font")).expect("the draft");
    test_font(&draft.join("system-font/A.ttf"), "Version 1.0");
    std::fs::write(draft.join("MANIFEST"), "write\tsystem-font/A.ttf\tnew\n")
        .expect("the manifest");
    std::fs::set_permissions(f.etc(), std::fs::Permissions::from_mode(0o777)).expect("its mode");
    let ran = f.run(&["apply", draft.to_str().expect("a path")]);
    std::fs::set_permissions(f.etc(), std::fs::Permissions::from_mode(0o755)).expect("its mode");
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    let path = f.etc().join("local-fonts/A.ttf");
    assert!(
        ran.out.starts_with(&format!(
            "wrote\t{}\nuntrusted\t{}\t",
            path.display(),
            path.display()
        )),
        "{}{}",
        ran.out,
        ran.err
    );
}

/// A file whose name holds an escape sequence is refused, and the refusal
/// prints the sequence as text, so the terminal never acts on it.
#[test]
fn a_name_with_an_escape_sequence_is_refused_as_text() {
    let f = fixture("system-font-escape", None);
    let mine = f.root.join("home/.fonts/\u{1b}[31mred\u{1b}[0m.ttf");
    test_font(&mine, "Version 1.0");
    let ran = f.run(&["fonts", "--install-system", mine.to_str().expect("a path")]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    assert!(!ran.err.contains('\u{1b}'), "{:?}", ran.err);
    assert!(
        ran.err.contains(&format!(
            "\u{fffd}[31mred\u{fffd}[0m.ttf: {}",
            aw::NAME_CONTROL
        )),
        "{:?}",
        ran.err
    );
    assert!(drafts_left(&f).is_empty());
}

/// A font that a package installed is a system font already, and is not
/// installed a second time.
#[test]
fn a_packages_font_is_not_installed_again() {
    let f = fixture("system-font-packaged", None);
    let theirs = f.etc().join("package-fonts/TTF/Theirs.ttf");
    test_font(&theirs, "Version 1.0");
    let ran = f.run(&[
        "fonts",
        "--install-system",
        theirs.to_str().expect("a path"),
    ]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    assert!(ran.err.contains("a system font already"), "{}", ran.err);
    assert!(!f.etc().join("local-fonts").exists());
}

/// A different file of the same name in the system fonts folder is shown
/// beside the person's, each with its size, date, family and version, and
/// replaced only when the person says so. The replaced file is not kept
/// in the fonts folder, where fontconfig would read it as one more font.
#[test]
fn a_clash_shows_both_files_and_replaces_only_when_asked() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    let f = fixture("system-font-clash", None);
    let installed = f.etc().join("local-fonts/MyMono.ttf");
    test_font(&installed, "Version 1.0");
    let mine = f.root.join("home/.fonts/MyMono.ttf");
    test_font(&mine, "Version 2.0");
    let path = mine.to_str().expect("a path");
    let ran = f.run(&["fonts", "--install-system", path]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    for said in [
        vtium_config_core::commands::words::DIFFERENT_FILE,
        "Installed: ",
        "Test Mono, version 1.0",
        "Yours: ",
        "Test Mono, version 2.0",
        "Nothing changed.",
    ] {
        assert!(ran.out.contains(said), "{said}: {}", ran.out);
    }
    assert!(!ran.out.contains("draft\t"), "{}", ran.out);
    assert!(drafts_left(&f).is_empty(), "{:?}", drafts_left(&f));
    let replaced = f.run(&["fonts", "--install-system", path, "--replace"]);
    let applied = f.apply_printed(&replaced);
    assert_eq!(applied.status, 0, "{}{}", applied.out, applied.err);
    assert_eq!(
        std::fs::read(&installed).expect("the copy"),
        std::fs::read(&mine).expect("the font")
    );
    let left: Vec<String> = std::fs::read_dir(installed.parent().expect("the folder"))
        .expect("the folder")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(left, ["MyMono.ttf"]);
}

/// A file the font helper cannot read as a font is never installed, and
/// a draft whose target changed after it was made is refused.
#[test]
fn a_file_that_is_no_font_or_a_target_changed_since_installs_nothing() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    let f = fixture("system-font-refused", None);
    let notes = f.root.join("home/.fonts/Notes.ttf");
    std::fs::create_dir_all(notes.parent().expect("a folder")).expect("the folder");
    std::fs::write(&notes, "just text").expect("the file");
    let ran = f.run(&["fonts", "--install-system", notes.to_str().expect("a path")]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    assert!(
        ran.err
            .contains(&cmdw::not_a_font(notes.to_str().expect("a path"), "")),
        "{}",
        ran.err
    );
    assert!(!f.etc().join("local-fonts").exists());
    // the draft the helper read the copy from is removed
    assert!(drafts_left(&f).is_empty(), "{:?}", drafts_left(&f));
    let mine = f.root.join("home/.fonts/MyMono.ttf");
    test_font(&mine, "Version 1.0");
    let ran = f.run(&["fonts", "--install-system", mine.to_str().expect("a path")]);
    // someone installs a file of that name before the draft is applied
    test_font(&f.etc().join("local-fonts/MyMono.ttf"), "Version 0.9");
    let applied = f.apply_printed(&ran);
    assert_eq!(applied.status, 1, "{}{}", applied.out, applied.err);
    assert!(
        applied
            .err
            .contains(vtium_config_core::apply::words::CHANGED),
        "{}",
        applied.err
    );
}

/// The fixture's vtium.conf, which names the fixture's frits' directory so
/// the console finds the frits there, with a size at the top level.
fn sized(f: &Fixture, size: u32) -> String {
    format!(
        "font-frits={}\nversion = 1\nfont-size={size}\n",
        f.etc().join("fonts").display()
    )
}

/// The current draft's text, as the store keeps it.
fn current_draft(f: &Fixture) -> String {
    let ran = f.run(&["draft", "list"]);
    let name = ran
        .out
        .lines()
        .find_map(|l| l.strip_prefix("* "))
        .and_then(|l| l.split('\t').next())
        .unwrap_or_else(|| panic!("a current draft in\n{}", ran.out))
        .to_owned();
    std::fs::read_to_string(f.root.join(format!("config/vtium/drafts/{name}.conf")))
        .expect("the draft")
}

/// `update` merges a change made to the installed file into the draft, so
/// `install` then installs both; where both changed the same line it
/// changes nothing, lists the line and exits 1; and with no installed
/// file, or none changed, it has nothing to do.
///
/// References:
/// - ADR-1403 D8, "When the installed file changed on disk": `vtium config update`.
#[test]
fn update_merges_a_change_made_on_disk_into_the_draft() {
    let f = fixture("update", None);
    let installed = sized(&f, 10);
    std::fs::write(f.etc().join("vtium.conf"), &installed).expect("vtium.conf");
    assert_eq!(f.run(&["set", "palette", "nord"]).status, 0);
    let ran = f.run(&["update"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert!(ran.out.contains("has not changed since"), "{}", ran.out);
    // root edits the installed file by hand, on a line the draft keeps
    let by_hand = format!("# root edited this by hand\n{installed}");
    std::fs::write(f.etc().join("vtium.conf"), &by_hand).expect("an edit by hand");
    assert_eq!(
        f.run(&["install", "--force"]).status,
        3,
        "the draft is stale"
    );
    let dry = f.run(&["update", "--dry-run"]);
    assert_eq!(dry.status, 0, "{}{}", dry.out, dry.err);
    assert!(
        dry.out.contains("+# root edited this by hand"),
        "{}",
        dry.out
    );
    assert!(
        !current_draft(&f).contains("by hand"),
        "--dry-run writes nothing"
    );
    let ran = f.run(&["update"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert!(ran.out.contains("1 line added"), "{}", ran.out);
    let draft = current_draft(&f);
    assert!(draft.starts_with("# root edited this by hand\n"), "{draft}");
    assert!(draft.contains("palette=nord"), "{draft}");
    let ran = f.install();
    assert!(ran.out.contains("installed draft"), "{}", ran.out);
    assert_eq!(
        std::fs::read_to_string(f.etc().join("vtium.conf")).expect("installed"),
        draft
    );
    // both sides change the size: nothing changes, the line is listed
    assert_eq!(f.run(&["set", "font-size", "11"]).status, 0);
    let before = current_draft(&f);
    std::fs::write(
        f.etc().join("vtium.conf"),
        draft.replace("font-size=10", "font-size=12"),
    )
    .expect("an edit by hand");
    let ran = f.run(&["update"]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    assert!(
        ran.out
            .contains("  draft      font-size=11\n  installed  font-size=12\n"),
        "{}",
        ran.out
    );
    assert!(
        ran.err.contains("changed the same lines in 1 place"),
        "{}",
        ran.err
    );
    assert_eq!(current_draft(&f), before, "update changed nothing");
    // with no installed file nothing changed on disk
    std::fs::remove_file(f.etc().join("vtium.conf")).expect("removed");
    let ran = f.run(&["update"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert!(ran.out.starts_with("Nothing to update"), "{}", ran.out);
    assert_eq!(f.run(&["update", "--now"]).status, 2);
}

/// A missing installed file is no change on disk: `install` installs a
/// draft whose base was a file that is gone, since it overwrites nothing.
///
/// References:
/// - ADR-1403 D8, "When the installed file changed on disk": a missing installed file is no conflict.
#[test]
fn install_takes_a_draft_whose_installed_file_is_gone() {
    let f = fixture("install-gone", None);
    std::fs::write(f.etc().join("vtium.conf"), sized(&f, 10)).expect("vtium.conf");
    assert_eq!(f.run(&["set", "font-size", "11"]).status, 0);
    std::fs::remove_file(f.etc().join("vtium.conf")).expect("removed");
    f.install();
    assert!(
        std::fs::read_to_string(f.etc().join("vtium.conf"))
            .expect("installed")
            .contains("font-size=11")
    );
}

/// `install --overwrite` installs a draft over a file changed on disk,
/// which `install` refuses, and the installed history keeps the file it
/// replaced, so `restore` can bring it back.
///
/// References:
/// - ADR-1403 D8, "When the installed file changed on disk": `vtium config install --overwrite`.
#[test]
fn install_overwrite_keeps_the_file_it_replaces_in_the_history() {
    let f = fixture("overwrite", None);
    std::fs::write(f.etc().join("vtium.conf"), sized(&f, 10)).expect("vtium.conf");
    assert_eq!(f.run(&["set", "font-size", "11"]).status, 0);
    let by_hand = sized(&f, 12);
    std::fs::write(f.etc().join("vtium.conf"), &by_hand).expect("an edit by hand");
    assert_eq!(f.run(&["install", "--force"]).status, 3);
    let ran = f.run(&["install", "--overwrite", "--force"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert_eq!(
        std::fs::read_to_string(f.etc().join("vtium.conf")).expect("installed"),
        current_draft(&f)
    );
    let history = f.run(&["history"]);
    assert_eq!(history.out.lines().count(), 1, "{}", history.out);
    let kept = f.kept_history();
    assert_eq!(std::fs::read_to_string(kept).expect("kept"), by_hand);
    assert_eq!(f.run(&["install", "--overwrite", "--now"]).status, 2);
}

impl Fixture {
    /// The one file of the installed history, beside the file that names
    /// the vtium.conf it replaced.
    fn kept_history(&self) -> PathBuf {
        let dir = self.root.join("config/vtium/installed");
        let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
            .expect("the installed history")
            .map(|e| e.expect("an entry").path())
            .filter(|p| p.extension().is_some_and(|e| e == "conf"))
            .collect();
        assert_eq!(files.len(), 1, "{files:?}");
        files.pop().expect("one file")
    }
}

/// `draft rename` renames a draft with its font set folder and its base,
/// keeps it current, and refuses a name another draft has.
///
/// References:
/// - ADR-1403 D8, "vtium-config's store: drafts and the library": `vtium config draft rename NAME NEW`.
#[test]
fn draft_rename_renames_a_draft_and_refuses_a_name_in_use() {
    let f = fixture("rename", None);
    std::fs::write(f.etc().join("vtium.conf"), sized(&f, 10)).expect("vtium.conf");
    assert_eq!(f.run(&["draft", "new", "travel"]).status, 0);
    f.kept(&f.run(&["remove-frit", "spare"]), "spare.removed");
    assert_eq!(f.run(&["draft", "new", "kiosk"]).status, 0);
    assert_eq!(f.run(&["draft", "switch", "travel"]).status, 0);
    let taken = f.run(&["draft", "rename", "travel", "kiosk"]);
    assert_eq!(taken.status, 2, "{}{}", taken.out, taken.err);
    assert!(
        taken.err.contains("a draft named kiosk already exists"),
        "{}",
        taken.err
    );
    for bad in [
        &["draft", "rename", "travel", "../x"][..],
        &["draft", "rename", "travel"],
    ] {
        assert_eq!(f.run(bad).status, 2, "{bad:?}");
    }
    let ran = f.run(&["draft", "rename", "travel", "laptop"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert_eq!(ran.out, "renamed draft travel to laptop\n");
    let list = f.run(&["draft", "list"]);
    assert_eq!(
        list.out
            .lines()
            .map(|l| l.split('\t').next().unwrap_or_default())
            .collect::<Vec<_>>(),
        ["  kiosk", "* laptop"]
    );
    let drafts = f.root.join("config/vtium/drafts");
    assert!(drafts.join("laptop.frits/spare.removed").is_file());
    assert!(!drafts.join("travel.frits").exists());
    // the base came along, so the renamed draft is not stale
    assert_eq!(
        f.run(&["flow"])
            .out
            .lines()
            .next()
            .map(|l| l.contains("made before")),
        Some(false)
    );
}

/// vtium-config counts the problems of a draft from `vtium check-config`'s
/// standard error, where each error is followed by the line that says what
/// it drops. Run on the console's own report, it counts each error once
/// and none of those lines, whatever words the drops lines use.
#[test]
fn each_error_of_the_consoles_check_config_is_counted_once() {
    use vtium_config_core::drafts::{Checked, Verdict};
    let f = fixture("counted", None);
    let candidate = f.root.join("vtium.conf");
    std::fs::write(
        &candidate,
        "version = 1\n\
         [display-group desk]\n\
         frob = 1\n\
         [rules]\n\
         display * -> desk\n\
         input path:pci-0000:15:00.0-usb-0:3.3 -> desc\n",
    )
    .expect("a vtium.conf");
    let out = std::process::Command::new(vtium())
        .arg("check-config")
        .arg("-c")
        .arg(f.etc())
        .arg(&candidate)
        .arg("--no-devices")
        .output()
        .expect("vtium runs");
    assert_eq!(out.status.code(), Some(1));
    let problems: Vec<String> = String::from_utf8_lossy(&out.stderr)
        .lines()
        .map(str::to_owned)
        .collect();
    let drops = problems
        .iter()
        .filter(|l| {
            vtium_settings::Drops::ALL
                .iter()
                .any(|d| l.ends_with(&d.to_string()))
        })
        .count();
    // the two errors, each followed by what it drops
    assert_eq!(drops, 2, "{problems:#?}");
    assert_eq!(problems.len(), 4, "{problems:#?}");
    let checked = Checked {
        verdict: Verdict::Failed,
        problems: problems.clone(),
        notes: Vec::new(),
    };
    // the two errors, `frob` and the rule to `desc`, and none of what they
    // drop
    assert_eq!(checked.count(), 2, "{problems:#?}");
}

/// `install` refuses to remove a font set the top level's `font-name`
/// names in its own words, which name the font set and the setting, before
/// the console's check, which names only the line.
#[test]
fn install_names_the_setting_that_uses_a_font_set_it_would_remove() {
    let f = fixture("install-named", None);
    std::fs::write(
        f.etc().join("vtium.conf"),
        format!("{}font-name=tiny\n", sized(&f, 10)),
    )
    .expect("vtium.conf");
    f.kept(&f.run(&["remove-frit", "tiny"]), "tiny.removed");
    let ran = f.run(&["install", "--force"]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    assert!(
        ran.err
            .contains(&vtium_config_core::words::not_removed_in_use(
                f.etc().join("fonts/tiny.vtfrit").display(),
                &aw::named_at_top("font-name")
            )),
        "{}",
        ran.err
    );
    assert!(!ran.err.contains("the check found problems"), "{}", ran.err);
    assert!(f.etc().join("fonts/tiny.vtfrit").exists());
}
