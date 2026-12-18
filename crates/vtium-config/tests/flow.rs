//! The flow's commands (ADR-1403 D8), run as the binary against a fixture:
//! a configuration directory standing in for `/etc/vtium`, an XDG home of
//! the fixture's own for the store, a machine with no devices unless a
//! test puts a display in its sysfs, and a stand-in `vtium` whose
//! `check-config` refuses each line that holds `BAD`, so the check's
//! verdict is the fixture's to choose.

#[path = "common/checker.rs"]
mod checker;
#[path = "common/home.rs"]
mod home;
#[path = "common/pty.rs"]
mod pty;
use vtium_config_core::flowcli::words as fw;
use vtium_config_core::words as cw;
use vtium_testscript as script;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_vtium-config");

/// The start of the note on a look that no display shows, whichever look
/// it names.
fn unused_look_note() -> String {
    let note = cw::no_head_uses("\0", None);
    let (start, _) = note.split_once('\0').expect("the look's place");
    start.to_owned()
}

/// The stand-in console: [`checker::CHECKER`], which reads its
/// arguments as `vtium check-config` does and prints `FILE:N: BAD is not a
/// key vtium reads` on standard error for each line N that holds `BAD`,
/// with the line that says what the error drops beside each one, and
/// exits 1, else notes `FILE: checked` on standard output and exits 0.
fn stand_in() -> String {
    let says = "echo \"$file:$n: BAD is not a key vtium reads\" >&2\n";
    assert!(
        checker::CHECKER.contains(says),
        "the stand-in names BAD lines"
    );
    checker::CHECKER.replace(
        says,
        &format!(
            "{says}    echo \"$file:$n: {}\" >&2\n",
            vtium_settings::Drops::Line
        ),
    )
}

const INSTALLED: &str = "font-size=12\nversion = 1\n[display-group desk]\n[rules]\ndisplay * -> desk\ninput class:keyboard -> roaming\n";

struct Fixture {
    root: PathBuf,
}

struct Ran {
    status: i32,
    out: String,
    err: String,
}

fn fixture(name: &str) -> Fixture {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("flow")
        .join(name);
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("a fresh fixture");
    }
    for dir in ["etc/fonts", "home", "sys", "udev/data"] {
        std::fs::create_dir_all(root.join(dir)).expect("the fixture");
    }
    std::fs::write(root.join("etc/vtium.conf"), INSTALLED).expect("vtium.conf");
    // the font set the looks of these tests name
    std::fs::write(
        root.join("etc/fonts/monoid.vtfrit"),
        "source=builtin:unifont\n",
    )
    .expect("a font set");
    let checker = root.join("vtium");
    script::executable(&checker, &stand_in());
    Fixture { root }
}

impl Fixture {
    fn path(&self, p: &str) -> PathBuf {
        self.root.join(p)
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut c = home::command(BIN);
        c.arg("--configdir")
            .arg(self.path("etc"))
            .arg("--frits")
            .arg(self.path("etc/fonts"))
            .arg("--vtium")
            .arg(self.path("vtium"))
            .arg("--sys")
            .arg(self.path("sys"))
            .arg("--udev-data")
            .arg(self.path("udev/data"))
            .args(args)
            .env("HOME", self.path("home"))
            .env("XDG_CONFIG_HOME", self.path("home/config"))
            .env("XDG_STATE_HOME", self.path("home/state"))
            .env_remove("VISUAL")
            .env_remove("EDITOR");
        c
    }

    fn run(&self, args: &[&str]) -> Ran {
        self.run_with(self.command(args), "")
    }

    fn run_with(&self, mut c: Command, stdin: &str) -> Ran {
        use std::io::Write;
        let mut child = c
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the binary runs");
        if let Some(mut input) = child.stdin.take() {
            input.write_all(stdin.as_bytes()).expect("its input");
        }
        let o = child.wait_with_output().expect("it ends");
        Ran {
            status: o.status.code().unwrap_or(-1),
            out: String::from_utf8_lossy(&o.stdout)
                .replace(self.root.to_str().expect("a path"), "ROOT"),
            err: String::from_utf8_lossy(&o.stderr)
                .replace(self.root.to_str().expect("a path"), "ROOT"),
        }
    }

    /// The draft `desk`, made from the installed file and made current.
    fn desk(&self) {
        let made = self.run(&["draft", "new", "desk"]);
        assert_eq!(made.status, 0, "{}{}", made.out, made.err);
    }

    fn draft(&self) -> String {
        std::fs::read_to_string(self.path("home/config/vtium/drafts/desk.conf")).expect("the draft")
    }

    fn installed(&self) -> String {
        std::fs::read_to_string(self.path("etc/vtium.conf")).expect("vtium.conf")
    }
}

#[test]
fn a_rule_without_before_goes_before_the_first_wider_rule() {
    let f = fixture("placement");
    f.desk();
    let ran = f.run(&[
        "rule",
        "add",
        "input path:pci-0000:15:00.0-usb-0:3.3 -> desk",
    ]);
    assert_eq!(
        (ran.status, ran.out.as_str(), ran.err.as_str()),
        (
            0,
            "wrote ROOT/home/config/vtium/drafts/desk.conf\nROOT/home/config/vtium/drafts/desk.conf: checked\ndraft desk: 1 line added · no problems\n",
            ""
        )
    );
    assert_eq!(
        f.draft(),
        "font-size=12\nversion = 1\n[display-group desk]\n[rules]\ndisplay * -> desk\ninput path:pci-0000:15:00.0-usb-0:3.3 -> desk\ninput class:keyboard -> roaming\n"
    );
    assert_eq!(f.installed(), INSTALLED, "nothing is installed");
}

/// An EDID base block naming maker `AAA`, product 0x0001 and the serial
/// string `LARGE00001`, with its checksum.
fn edid() -> Vec<u8> {
    let mut base = vec![0u8; 128];
    base.splice(..8, [0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0]);
    // `A` is 1 in each five-bit letter of the maker id
    base.splice(8..12, [0x04, 0x21, 0x01, 0x00]);
    base.splice(54..59, [0, 0, 0, 0xff, 0]);
    base.splice(59..70, *b"LARGE00001\n");
    let sum = base.iter().fold(0u8, |sum, &b| sum.wrapping_add(b));
    base.splice(127..128, [0u8.wrapping_sub(sum)]);
    base
}

/// Puts card0 in the fixture's sysfs, with udev's path for it and a
/// connected DP-1 whose EDID is [`edid`].
fn card(f: &Fixture) {
    let card = f.path("sys/class/drm/card0");
    std::fs::create_dir_all(card.join("card0-DP-1")).expect("the card");
    std::fs::write(card.join("dev"), "226:0\n").expect("its device number");
    std::fs::write(card.join("card0-DP-1/status"), "connected\n").expect("its status");
    std::fs::write(card.join("card0-DP-1/modes"), "1920x1080\n").expect("its modes");
    std::fs::write(card.join("card0-DP-1/edid"), edid()).expect("its EDID");
    std::fs::write(f.path("udev/data/c226:0"), "E:ID_PATH=pci-0000:00:02.0\n")
        .expect("its udev entry");
}

/// ADR-1401 D12, the Detect row: `flow` prints each connected device's
/// match keys under it, the strongest first, and `rule add` takes the
/// first of them as `flow` printed it, so the new rule places the display.
#[test]
fn rule_add_takes_a_match_key_as_flow_prints_it() {
    let f = fixture("match-keys");
    card(&f);
    f.desk();
    let flow = f.run(&["flow"]);
    assert_eq!(flow.status, 0, "{}{}", flow.out, flow.err);
    let lines: Vec<&str> = flow.out.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with("  DP-1 (LARGE00001) "))
        .unwrap_or_else(|| panic!("flow lists DP-1:\n{}", flow.out));
    assert_eq!(
        lines.get(at.saturating_add(1)..at.saturating_add(4)),
        Some(
            &[
                "    edid:AAA:0x0001:LARGE00001",
                "    connector:pci-0000:00:02.0/DP-1",
                "    card:pci-0000:00:02.0",
            ][..]
        ),
        "{}",
        flow.out
    );
    let key = lines
        .get(at.saturating_add(1))
        .map(|l| l.trim())
        .unwrap_or_default();
    let added = f.run(&["rule", "add", &format!("display {key} -> desk")]);
    assert_eq!(added.status, 0, "{}{}", added.out, added.err);
    assert!(
        f.draft()
            .contains("[rules]\ndisplay edid:AAA:0x0001:LARGE00001 -> desk\ndisplay * -> desk\n"),
        "{}",
        f.draft()
    );
    // the display now goes by the new rule 1, not by `display *`
    let again = f.run(&["flow"]).out;
    let placed = format!(
        "\n  DP-1 (LARGE00001) {}\n    edid:",
        vtium_config_core::words::sent_by_rule(1)
    );
    assert!(again.contains(&placed), "{again}");
    assert!(
        again.contains("\n  1 display edid:AAA:0x0001:LARGE00001 -> desk\n"),
        "{again}"
    );
}

/// `route add` makes the display group and a rule for each part it
/// names in one change, as the Flow tab's `a` does, and says the Flow
/// tab's sentence; `route rm` takes them out again. A part no connected
/// device has, and a route the draft lacks, are refused, exit 2, and the
/// draft stays as it was.
///
/// References:
/// - The UI spec's rules on every screen, rule 9
///   (docs/design-notes/vtium-config/ui-spec/every-screen.md): the command
///   runs the TUI's code and says the same words.
#[test]
fn route_add_makes_a_display_group_and_its_rules_and_route_rm_takes_them_out() {
    use vtium_config_core::route::words;
    let f = fixture("route-add");
    card(&f);
    f.desk();
    let added = f.run(&["route", "add", "--display", "DP-1", "--name", "side"]);
    assert_eq!(added.status, 0, "{}{}", added.out, added.err);
    assert!(
        added
            .out
            .starts_with(&format!("{}\n", words::path_added("side"))),
        "{}",
        added.out
    );
    let draft = f.draft();
    assert!(draft.contains("[display-group side]\n"), "{draft}");
    assert!(
        draft.contains("display edid:AAA:0x0001:LARGE00001 -> side\n"),
        "{draft}"
    );
    let unknown = f.run(&["route", "add", "--display", "VGA-9"]);
    assert_eq!(
        (unknown.status, unknown.err.lines().next()),
        (
            2,
            Some(format!("vtium-config: {}", words::no_display("VGA-9")).as_str())
        )
    );
    let missing = f.run(&["route", "rm", "nowhere"]);
    assert_eq!(missing.status, 2, "{}", missing.err);
    assert_eq!(f.draft(), draft, "a refusal writes nothing");
    let removed = f.run(&["route", "rm", "side"]);
    assert_eq!(removed.status, 0, "{}{}", removed.out, removed.err);
    assert!(
        removed.out.starts_with(&format!(
            "{}\n",
            words::path_removed("side", &words::lose_terminal(&["DP-1".to_owned()]))
        )),
        "{}",
        removed.out
    );
    assert!(!f.draft().contains("side"), "{}", f.draft());
}

/// A live trial installs nothing, and the console draws only installed
/// font sets. So `route use` on a draft that adds a font set the system
/// lacks says, in the Flow tab's words, that Save installs it first, runs
/// nothing as root, writes nothing, and exits 1.
///
/// References:
/// - The UI spec's rules on every screen, rule 4: the live trial of a route is a Use, and Use offers Save first for what only the changes not saved hold.
/// - The UI spec's rules on every screen, rule 9: the command says the TUI's words.
#[test]
fn route_use_on_a_draft_that_adds_a_font_set_says_save_installs_it_first() {
    use vtium_config_core::route::words;
    let f = fixture("route-use-font-set");
    card(&f);
    f.desk();
    let held = f.path("home/config/vtium/drafts/desk.frits");
    std::fs::create_dir_all(&held).expect("the draft's font sets");
    std::fs::write(held.join("draftset.vtfrit"), "source=builtin:unifont\n").expect("a font set");
    let draft = f.draft();
    let sudo = f.path("sudo");
    script::executable(&sudo, "#!/bin/sh\ntouch \"$0.ran\"\nexit 1\n");
    let sudo_arg = sudo.to_str().expect("a path");
    let ran = f.run(&["--sudo", sudo_arg, "route", "use", "--display", "DP-1"]);
    let offer = words::trial_after_save_font_set("draftset");
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    let said = format!("{}{}", ran.out, ran.err);
    assert!(said.contains(&offer.line), "{said}");
    assert!(!f.path("sudo.ran").exists(), "nothing ran as root");
    assert!(!f.path("etc/fonts/draftset.vtfrit").exists(), "{said}");
    assert_eq!(f.draft(), draft, "the draft is as it was");
}

/// `label` gives a part a label through the code the Flow tab's label
/// runs, and refuses a label that holds a control character, so a new
/// line in the label never writes a section of its own into the draft.
#[test]
fn label_refuses_a_label_that_holds_a_new_line() {
    use vtium_config_core::route::words;
    let f = fixture("label-control");
    card(&f);
    f.desk();
    let before = f.draft();
    for typed in [
        "Left\n[display-group x]\nvt = 2",
        "Left\rRight",
        "Left\u{7f}",
    ] {
        let refused = f.run(&["label", "--display", "DP-1", typed]);
        assert_eq!(
            (refused.status, refused.err.lines().next()),
            (
                2,
                Some(format!("vtium-config: {}", words::LABEL_CONTROL).as_str())
            ),
            "{typed:?}: {}",
            refused.out
        );
        assert_eq!(f.draft(), before, "{typed:?}: a refusal writes nothing");
    }
    let given = f.run(&["label", "--display", "DP-1", "Left screen"]);
    assert_eq!(given.status, 0, "{}{}", given.out, given.err);
    assert!(
        f.draft()
            .contains("display edid:AAA:0x0001:LARGE00001 = Left screen\n"),
        "{}",
        f.draft()
    );
}

#[test]
fn an_unfinished_draft_is_written_and_the_command_exits_0() {
    let f = fixture("unfinished");
    f.desk();
    let ran = f.run(&["set", "font-name", "BAD"]);
    assert_eq!(
        (ran.status, ran.out),
        (
            0,
            format!(
                "wrote ROOT/home/config/vtium/drafts/desk.conf\nROOT/home/config/vtium/drafts/desk.conf:3: BAD is not a key vtium reads\nROOT/home/config/vtium/drafts/desk.conf:3: {}\ndraft desk: 1 line added · 1 problem\n",
                vtium_settings::Drops::Line
            )
        )
    );
    // the line editor adds a new key after the last top-level line
    assert_eq!(
        f.draft(),
        "font-size=12\nversion = 1\nfont-name=BAD\n[display-group desk]\n[rules]\ndisplay * -> desk\ninput class:keyboard -> roaming\n"
    );
    // flow --json counts the problem as the state line does
    let json = f.run(&["flow", "--json"]);
    assert!(
        json.out.starts_with(r#"{"version":2,"draft":{"name":"desk","state":"changed","added":1,"removed":0,"problems":1},"#),
        "{}",
        json.out
    );
    // installing it with no terminal fails the check, exit 1, names
    // --force, and the draft keeps the change
    let install = f.run(&["install"]);
    assert_eq!(install.status, 1, "{}{}", install.out, install.err);
    assert_eq!(
        install.err,
        format!("vtium-config: {}\n", cw::problems_force("desk"))
    );
    assert_eq!(f.installed(), INSTALLED);
    assert!(f.draft().contains("font-name=BAD"));
}

/// ADR-1005 D10: `set` writes a key vtium takes for itself as the line a
/// person writes by hand, `key=value`, and an empty value as `key=`, which
/// empties the key; `get` reads both back. The vtium crate's test
/// `vtium_config_set_and_a_hand_edit_give_the_same_keys` reads this text and
/// a hand-edited one and finds the same keys.
#[test]
fn set_writes_vtiums_own_keys_as_a_person_writes_them() {
    let f = fixture("key-bindings");
    f.desk();
    assert_eq!(f.run(&["set", "key-scroll-up", "<Alt>k"]).status, 0);
    assert_eq!(f.run(&["set", "key-reset", ""]).status, 0);
    assert_eq!(
        f.draft(),
        "font-size=12\nversion = 1\nkey-scroll-up=<Alt>k\nkey-reset=\n[display-group desk]\n[rules]\ndisplay * -> desk\ninput class:keyboard -> roaming\n"
    );
    assert_eq!(
        f.run(&["get", "key-scroll-up"]).out,
        "key-scroll-up\t<Alt>k\tdraft\n"
    );
    assert_eq!(f.run(&["get", "key-reset"]).out, "key-reset\t\tdraft\n");
    assert_eq!(
        f.run(&["get", "key-zoom-in"]).out,
        "key-zoom-in\t<Ctrl>plus,<Ctrl>equal\tdefault\n"
    );
}

/// ADR-1005 D10: on a vtium.conf from an earlier release, which binds the
/// paste by its old name, `set key-paste` writes the new name and comments
/// out the old one, and `get` reads the old name's value until then.
#[test]
fn set_moves_a_key_binding_from_its_old_name() {
    let f = fixture("old-name");
    let alpha6 =
        "grab-paste=<Alt>p\nversion = 1\n[display-group desk]\n[rules]\ndisplay * -> desk\n";
    std::fs::write(f.path("etc/vtium.conf"), alpha6).expect("vtium.conf");
    f.desk();
    assert_eq!(
        f.run(&["get", "key-paste"]).out,
        "key-paste\t<Alt>p\tdraft\n"
    );
    assert_eq!(f.run(&["set", "key-paste", "<Alt>n"]).status, 0);
    assert_eq!(
        f.draft(),
        "#grab-paste=<Alt>p\nversion = 1\nkey-paste=<Alt>n\n[display-group desk]\n[rules]\ndisplay * -> desk\n"
    );
}

/// ADR-1401 D3, "Policy": `set policy` writes vtium.conf's top-level
/// `policy` line, open or closed, as the reader reads it, `get policy`
/// gives the policy the draft runs under, and `set --unset policy` leaves
/// it at open. Any other value is refused with the two it takes (#518).
#[test]
fn set_policy_writes_the_policy_and_get_reads_it() {
    let f = fixture("policy");
    f.desk();
    assert_eq!(f.run(&["get", "policy"]).out, "policy\topen\tdefault\n");
    assert_eq!(f.run(&["set", "policy", "closed"]).status, 0);
    assert_eq!(
        f.draft(),
        "font-size=12\nversion = 1\npolicy=closed\n[display-group desk]\n[rules]\ndisplay * -> desk\ninput class:keyboard -> roaming\n"
    );
    assert_eq!(f.run(&["get", "policy"]).out, "policy\tclosed\tdraft\n");
    assert_eq!(f.run(&["set", "policy", "open"]).status, 0);
    assert_eq!(f.run(&["get", "policy"]).out, "policy\topen\tdraft\n");
    assert_eq!(f.run(&["set", "--unset", "policy"]).status, 0);
    assert_eq!(f.run(&["get", "policy"]).out, "policy\topen\tdefault\n");
    let before = f.draft();
    let refused = f.run(&["set", "policy", "shut"]);
    assert_eq!(refused.status, 2, "{}", refused.err);
    assert!(refused.err.contains("open, closed"), "{}", refused.err);
    assert_eq!(f.draft(), before);
}

/// A readable `policy = closed` wins over every other policy line, so on a
/// vtium.conf with two, `set policy open` leaves no line that closes it.
#[test]
fn set_policy_open_leaves_no_line_that_closes_the_file() {
    let f = fixture("policy-twice");
    let twice = "policy = closed\nversion = 1\npolicy = closed\n[display-group desk]\n[rules]\ndisplay * -> desk\n";
    std::fs::write(f.path("etc/vtium.conf"), twice).expect("vtium.conf");
    f.desk();
    assert_eq!(f.run(&["get", "policy"]).out, "policy\tclosed\tdraft\n");
    assert_eq!(f.run(&["set", "policy", "open"]).status, 0);
    assert_eq!(f.run(&["get", "policy"]).out, "policy\topen\tdraft\n");
    assert!(
        !f.draft()
            .lines()
            .any(|l| l.trim_start().starts_with("policy") && l.contains("closed")),
        "{}",
        f.draft()
    );
}

#[test]
fn install_refuses_a_draft_made_before_the_installed_file_changed() {
    let f = fixture("changed-since");
    f.desk();
    assert_eq!(f.run(&["set", "font-size", "14"]).status, 0);
    let by_hand = format!("{INSTALLED}# root edited this by hand\n");
    std::fs::write(f.path("etc/vtium.conf"), &by_hand).expect("an edit by hand");
    let flow = f.run(&["flow"]);
    assert_eq!(
        flow.out.lines().next(),
        Some("draft desk: made before the installed file changed · no problems")
    );
    let ran = f.run(&["install"]);
    assert_eq!(
        (ran.status, ran.err.as_str()),
        (
            3,
            format!(
                "vtium-config: {}\n",
                cw::changed_since_draft("ROOT/etc/vtium.conf", "desk")
            )
            .as_str()
        )
    );
    assert_eq!(f.installed(), by_hand);
    // the help's exit status 3 names the same three ways out
    let (_, status_3) = vtium_config_core::help::EXIT_STATUS
        .iter()
        .find(|(n, _)| *n == 3)
        .expect("exit status 3");
    for way in ["update", "install --overwrite", "revert"] {
        assert!(ran.err.contains(&format!("vtium config {way}")), "{way}");
        assert!(status_3.contains(&format!("{way} ")), "{way}: {status_3}");
    }
}

#[test]
fn install_installs_the_draft_and_keeps_the_file_it_replaced() {
    let f = fixture("install");
    f.desk();
    assert_eq!(f.run(&["set", "font-size", "14"]).status, 0);
    let ran = f.run(&["install"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert!(
        ran.out
            .ends_with("kept ROOT/home/config/vtium/installed/desk-1.conf\ninstalled draft desk\n"),
        "{}",
        ran.out
    );
    assert_eq!(f.installed(), f.draft());
    assert!(f.installed().starts_with("font-size=14\n"));
    assert_eq!(
        std::fs::read_to_string(f.path("home/config/vtium/installed/desk-1.conf"))
            .expect("the history"),
        INSTALLED
    );
    let flow = f.run(&["flow"]);
    assert_eq!(
        flow.out.lines().next(),
        Some("draft desk: same as installed · no problems")
    );
    let history = f.run(&["history"]);
    assert!(
        history.out.starts_with("1\tdesk-1.conf\t"),
        "{}",
        history.out
    );
    // restore brings the replaced file back into the draft
    let restore = f.run(&["restore"]);
    assert_eq!(restore.status, 0, "{}", restore.err);
    assert_eq!(f.draft(), INSTALLED);
}

/// The draft `desk` with font-size 14 installed over [`INSTALLED`], which
/// the history then keeps as file 1.
fn installed_14(f: &Fixture) {
    f.desk();
    assert_eq!(f.run(&["set", "font-size", "14"]).status, 0);
    let ran = f.run(&["install"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert!(f.installed().starts_with("font-size=14\n"));
}

/// `restore 1 --apply` copies the file the last install replaced into the
/// draft and installs it as `install` does, saying first when each part
/// takes effect; the history then keeps the file it replaced.
///
/// References:
/// - ADR-1403 D8: `restore N --apply`.
#[test]
fn restore_apply_installs_the_earlier_file_as_install_does() {
    let f = fixture("restore-apply");
    installed_14(&f);
    let ran = f.run(&["restore", "1", "--apply"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert_eq!(f.draft(), INSTALLED);
    assert_eq!(f.installed(), INSTALLED);
    // the folder --configdir names is not the system's, so nothing
    // restarts, and the install runs as the user
    let effect = format!("{}\n", vtium_config_core::effect::words::elsewhere());
    let at = ran
        .out
        .find(&effect)
        .unwrap_or_else(|| panic!("{}", ran.out));
    let kept = ran
        .out
        .find("kept ROOT/home/config/vtium/installed/desk-2.conf")
        .unwrap_or_else(|| panic!("{}", ran.out));
    assert!(at < kept, "said before the install: {}", ran.out);
    assert!(ran.out.ends_with("installed draft desk\n"), "{}", ran.out);
    let history = f.run(&["history"]);
    assert!(
        history.out.starts_with("1\tdesk-2.conf\t"),
        "{}",
        history.out
    );
    assert!(
        std::fs::read_to_string(f.path("home/config/vtium/installed/desk-2.conf"))
            .expect("the file the restore replaced")
            .starts_with("font-size=14\n")
    );
}

/// Each configuration directory has its own installed history: an install
/// under another `--configdir` keeps the file it replaced apart from the
/// system's, so `history` and `restore 1 --apply` for a directory list and
/// put back only the files its own installs replaced.
///
/// References:
/// - ADR-1403 D8: `history` and `restore N --apply`.
#[test]
fn each_configuration_directory_has_its_own_installed_history() {
    let f = fixture("history-per-dir");
    installed_14(&f);
    // a trial directory with a vtium.conf of its own, installed into
    // later, through the same store
    std::fs::create_dir_all(f.path("try")).expect("the trial directory");
    let trial = "font-size=20\nversion = 1\n[display-group desk]\n[rules]\ndisplay * -> desk\ninput class:keyboard -> roaming\n";
    std::fs::write(f.path("try/vtium.conf"), trial).expect("the trial's vtium.conf");
    let try_dir = f.path("try");
    let at_try = |words: &[&str]| {
        let mut args = vec!["--configdir", try_dir.to_str().expect("a path")];
        args.extend(words);
        f.run(&args)
    };
    let made = at_try(&["draft", "new", "trial"]);
    assert_eq!(made.status, 0, "{}{}", made.out, made.err);
    assert_eq!(at_try(&["set", "font-size", "22"]).status, 0);
    let ran = at_try(&["install"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    // the trial's history holds only the file its install replaced
    let history = at_try(&["history"]);
    let listed: Vec<&str> = history
        .out
        .lines()
        .map(|l| l.split('\t').nth(1).unwrap_or(l))
        .collect();
    assert_eq!(listed, ["trial-1.conf"], "{}", history.out);
    // the system's, under the fixture's own --configdir, only the file
    // desk's install replaced, which restore 1 --apply puts back
    let history = f.run(&["history"]);
    let listed: Vec<&str> = history
        .out
        .lines()
        .map(|l| l.split('\t').nth(1).unwrap_or(l))
        .collect();
    assert_eq!(listed, ["desk-1.conf"], "{}", history.out);
    assert_eq!(f.run(&["draft", "switch", "desk"]).status, 0);
    let back = f.run(&["restore", "1", "--apply"]);
    assert_eq!(back.status, 0, "{}{}", back.out, back.err);
    assert_eq!(f.installed(), INSTALLED);
    assert_eq!(
        std::fs::read_to_string(f.path("try/vtium.conf")).expect("the trial's vtium.conf"),
        format!("font-size=22{}", &trial["font-size=20".len()..])
    );
}

/// `restore N --apply` is the way back after a hand edit of the installed
/// vtium.conf, so it installs over that change, as `install --overwrite`
/// does, where `install` would refuse with exit 3; the history keeps the
/// hand-edited file it replaced, so nothing is lost.
///
/// References:
/// - ADR-1403 D8: `restore N --apply`, and the installed history.
#[test]
fn restore_apply_installs_over_a_hand_edit_and_keeps_it_in_the_history() {
    let f = fixture("restore-apply-by-hand");
    installed_14(&f);
    let by_hand = format!("{}# by hand\n", f.installed());
    std::fs::write(f.path("etc/vtium.conf"), &by_hand).expect("the hand edit");
    let ran = f.run(&["restore", "1", "--apply"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert_eq!(f.installed(), INSTALLED);
    assert_eq!(
        std::fs::read_to_string(f.path("home/config/vtium/installed/desk-2.conf"))
            .expect("the hand-edited file the restore replaced"),
        by_hand
    );
}

/// `restore 1 --apply --dry-run` shows what the install would change in
/// the installed vtium.conf, the check's verdict and when each part
/// would take effect, and writes and installs nothing.
#[test]
fn restore_apply_dry_run_installs_nothing() {
    let f = fixture("restore-apply-dry");
    installed_14(&f);
    let draft = f.draft();
    let ran = f.run(&["restore", "1", "--apply", "--dry-run"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert!(
        ran.out
            .starts_with("--- ROOT/etc/vtium.conf\n+++ ROOT/etc/vtium.conf (after)\n"),
        "{}",
        ran.out
    );
    assert!(
        ran.out.contains("-font-size=14\n+font-size=12\n"),
        "{}",
        ran.out
    );
    assert!(
        ran.out.ends_with(&format!(
            "{}\n{}\n",
            vtium_config_core::effect::words::elsewhere(),
            fw::APPLY_DRY_RUN_PASSES
        )),
        "{}",
        ran.out
    );
    assert_eq!(f.draft(), draft);
    assert!(f.installed().starts_with("font-size=14\n"));
    assert!(!f.path("home/config/vtium/installed/desk-2.conf").exists());
}

/// `restore N --apply` refuses a file that fails the check, as `install`
/// refuses a draft that fails it: the draft holds the file, as every
/// change is written whatever the check says, and the installed file
/// stays as it was.
#[test]
fn restore_apply_refuses_a_file_that_fails_the_check() {
    let f = fixture("restore-apply-bad");
    installed_14(&f);
    let earlier = f.path("home/config/vtium/installed/desk-1.conf");
    std::fs::write(&earlier, format!("{INSTALLED}BAD line\n")).expect("a bad earlier file");
    let ran = f.run(&["restore", "1", "--apply"]);
    assert_eq!(ran.status, 1, "{}{}", ran.out, ran.err);
    assert!(f.draft().ends_with("BAD line\n"));
    assert!(f.installed().starts_with("font-size=14\n"));
    assert!(!f.path("home/config/vtium/installed/desk-2.conf").exists());
}

/// `restore --default` asks before it installs, and with no terminal to
/// ask at and no `--yes` it refuses before anything else: exit 1, with
/// the installed vtium.conf, the drafts and the history as they were.
///
/// References:
/// - ADR-1403 D8: `restore --default` and its gate.
#[test]
fn restore_default_refuses_without_a_terminal_and_without_yes() {
    use vtium_config_core::flowcli::words;
    let f = fixture("restore-default-gate");
    installed_14(&f);
    let installed = f.installed();
    let ran = f.run(&["restore", "--default"]);
    assert_eq!(
        (ran.status, ran.out.as_str(), ran.err.as_str()),
        (
            1,
            "",
            format!("vtium-config: {}\n", words::DEFAULT_NEEDS_YES).as_str()
        )
    );
    assert_eq!(f.installed(), installed);
    assert!(!f.path("home/config/vtium/drafts/default.conf").exists());
    assert!(
        !f.path("home/config/vtium/installed/default-1.conf")
            .exists()
    );
}

/// `restore --default --yes` installs vtium's default configuration, the
/// text `new` starts from, from a new draft `default`, through install's
/// own step; the draft that was current keeps its changes. The install
/// is one more file in the history, so `restore 1 --apply` brings back
/// the vtium.conf it replaced.
///
/// References:
/// - ADR-1403 D8: `restore --default`, and `restore N --apply`.
#[test]
fn restore_default_yes_installs_the_default_and_restore_brings_the_replaced_file_back() {
    use vtium_config_core::flowcli::words;
    let f = fixture("restore-default");
    installed_14(&f);
    let replaced = f.installed();
    assert_eq!(f.run(&["set", "font-size", "16"]).status, 0);
    let ran = f.run(&["restore", "--default", "--yes"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    let default = vtium_config_core::drafts::default_text();
    assert_eq!(f.installed(), default);
    assert!(
        ran.out.contains(&format!(
            "{}\n{}\n",
            words::default_replaces("ROOT/etc/vtium.conf"),
            vtium_config_core::effect::words::elsewhere()
        )),
        "{}",
        ran.out
    );
    assert!(
        ran.out.contains("-font-size=14\n"),
        "shows the change: {}",
        ran.out
    );
    assert!(
        ran.out.ends_with(
            "kept ROOT/home/config/vtium/installed/default-1.conf\ninstalled draft default\n"
        ),
        "{}",
        ran.out
    );
    assert!(
        f.draft().starts_with("font-size=16\n"),
        "the draft that was current keeps its change"
    );
    let history = f.run(&["history"]);
    assert!(
        history.out.starts_with("1\tdefault-1.conf\t"),
        "{}",
        history.out
    );
    let back = f.run(&["restore", "1", "--apply"]);
    assert_eq!(back.status, 0, "{}{}", back.out, back.err);
    assert_eq!(f.installed(), replaced);
}

/// `restore --default --dry-run` shows what the install would change in
/// the installed vtium.conf, and makes no draft and installs nothing.
#[test]
fn restore_default_dry_run_installs_nothing() {
    use vtium_config_core::flowcli::words;
    let f = fixture("restore-default-dry");
    installed_14(&f);
    let installed = f.installed();
    let ran = f.run(&["restore", "--default", "--dry-run"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert!(
        ran.out
            .starts_with("--- ROOT/etc/vtium.conf\n+++ ROOT/etc/vtium.conf (after)\n"),
        "{}",
        ran.out
    );
    assert!(ran.out.contains("-font-size=14\n"), "{}", ran.out);
    assert!(
        ran.out
            .ends_with(&format!("{}\n", words::DEFAULT_DRY_RUN_PASSES)),
        "{}",
        ran.out
    );
    assert_eq!(f.installed(), installed);
    assert!(!f.path("home/config/vtium/drafts/default.conf").exists());
    assert!(
        !f.path("home/config/vtium/installed/default-1.conf")
            .exists()
    );
}

/// An install over no vtium.conf replaces no file, so `history` lists
/// nothing, and says so in the words the TUI's Restore uses.
#[test]
fn history_says_so_when_no_install_has_replaced_a_vtium_conf() {
    let f = fixture("history-first");
    std::fs::remove_file(f.path("etc/vtium.conf")).expect("no vtium.conf");
    f.desk();
    assert_eq!(f.run(&["set", "font-size", "14"]).status, 0);
    let ran = f.run(&["install"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    let history = f.run(&["history"]);
    assert_eq!(
        (history.status, history.out.as_str()),
        (0, format!("{}\n", cw::NO_HISTORY).as_str())
    );
}

// The UI spec's every screen rule 19: with no terminal, `edit` asks
// nothing, whatever its standard input holds. The draft keeps what the
// editor left, and with `--install` the install refuses it and names
// `--force`.
#[test]
fn edit_with_no_terminal_asks_nothing_and_installs_nothing() {
    let f = fixture("edit");
    f.desk();
    let editor = f.path("editor");
    script::executable(&editor, "#!/bin/sh\necho 'BAD line' >> \"$1\"\n");
    let said = format!(
        "wrote ROOT/home/config/vtium/drafts/desk.conf\nROOT/home/config/vtium/drafts/desk.conf:7: BAD is not a key vtium reads\nROOT/home/config/vtium/drafts/desk.conf:7: {}\n",
        vtium_settings::Drops::Line
    );
    let mut c = f.command(&["edit", "--install"]);
    c.env("EDITOR", &editor);
    let ran = f.run_with(c, "y\n");
    assert_eq!(
        (ran.status, ran.out.as_str(), ran.err.as_str()),
        (
            1,
            said.as_str(),
            format!("vtium-config: {}\n", cw::problems_force("desk")).as_str()
        )
    );
    assert_eq!(f.installed(), INSTALLED);
    assert_eq!(f.draft(), format!("{INSTALLED}BAD line\n"));
    // without --install, the draft keeps the second line too, and the
    // command ends there
    let mut c = f.command(&["edit"]);
    c.env("EDITOR", &editor);
    let ran = f.run_with(c, "y\n");
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert!(!ran.out.contains("[y/N/p/e]"), "{}", ran.out);
    assert_eq!(f.installed(), INSTALLED);
    assert_eq!(f.draft(), format!("{INSTALLED}BAD line\nBAD line\n"));
}

#[test]
fn flow_json_carries_its_version_and_the_draft_s_state() {
    // no udev daemon runs in the fixture, so the serial rule needs udev,
    // and the device it names stands in its column, not found
    let f = fixture("json");
    f.desk();
    assert_eq!(
        f.run(&["rule", "add", "input serial:046d:c31c:X -> desk"])
            .status,
        0
    );
    let ran = f.run(&["flow", "--json"]);
    assert_eq!(ran.status, 0, "{}", ran.err);
    assert_eq!(
        ran.out,
        concat!(
            r#"{"version":2,"draft":{"name":"desk","state":"changed","added":1,"removed":0,"problems":0},"policy":"open","#,
            r#""base":{"set":[{"key":"font-size","value":"12"}],"defaults":"#,
            "@DEFAULTS@",
            r#"},"displays":[],"#,
            r#""rules":[{"number":1,"line":5,"kind":"display","selector":"*","target":"desk","state":"matches-nothing","words":"matches no connected display"},"#,
            r#"{"number":2,"line":6,"kind":"input","selector":"serial:046d:c31c:X","target":"desk","state":"needs-udev","words":"needs udev"},"#,
            r#"{"number":3,"line":7,"kind":"input","selector":"class:keyboard","target":"roaming","state":"matches-nothing","words":"matches no connected device"}],"#,
            r#""display-groups":[{"name":"desk","consoles":1,"look":"default","keys":[]}],"looks":[],"frits":[],"schemes":[],"#,
            r#""inputs":[{"name":"046d:c31c:X","detail":"","keys":["serial:046d:c31c:X"],"found":false,"rule":2}],"problems":[],"missing":[]}"#,
            "\n"
        )
        .replace("@DEFAULTS@", &defaults().to_string())
    );
    assert!(!ran.out.contains(r#""heads""#), "{}", ran.out);
}

/// How many keys a file's top level may set less the one the fixture
/// sets.
fn defaults() -> usize {
    vtium_settings::keys::KEYS
        .iter()
        .filter(|k| k.scope == vtium_settings::keys::Scope::Anywhere)
        .count()
        - 1
}

#[test]
fn a_new_draft_never_overwrites_one_and_the_list_marks_the_current() {
    let f = fixture("drafts");
    f.desk();
    let again = f.run(&["draft", "new", "desk"]);
    assert_eq!(again.status, 2);
    assert!(again.err.contains("already exists"), "{}", again.err);
    assert_eq!(
        f.run(&["draft", "new", "spare", "--from", "empty"]).status,
        0
    );
    assert_eq!(f.run(&["set", "font-size", "9"]).status, 0);
    let list = f.run(&["draft", "list"]);
    assert_eq!(
        list.out,
        format!("  desk\tsame as installed\n* spare\t{}\n", {
            let spare = std::fs::read_to_string(f.path("home/config/vtium/drafts/spare.conf"))
                .expect("spare");
            let (a, r) = vtium_config::drafts::counts(INSTALLED, &spare);
            vtium_config::drafts::lines(a, r)
        })
    );
    assert_eq!(f.run(&["draft", "switch", "desk"]).status, 0);
    assert_eq!(
        f.run(&["draft", "rm", "spare"]).out,
        "removed draft spare\n"
    );
    // with every draft gone, the next command makes one named for the host
    assert_eq!(f.run(&["draft", "rm"]).status, 0);
    let host = vtium_config::store::hostname();
    let get = f.run(&["get", "font-size"]);
    assert_eq!(get.out, "font-size\t12\tdraft\n");
    assert!(
        f.path(&format!("home/config/vtium/drafts/{host}.conf"))
            .is_file()
    );
}

#[test]
fn a_command_that_cannot_be_used_exits_2_and_changes_nothing() {
    let f = fixture("usage");
    f.desk();
    for (args, says) in [
        (&["rule", "rm", "9"][..], "Rule 9 does not exist"),
        (&["rule", "add", "input * ->"], "not a valid rule"),
        (
            &["display-group", "set", "nobody", "--consoles", "2"],
            "no section named",
        ),
        (&["set", "colour", "red"], "there is no setting named"),
        (&["get", "colour"], "there is no setting named"),
        (
            &["set", "configdir", "/x"],
            &vtium_config_core::commands::words::command_line_only("configdir"),
        ),
        (&["set", "allow-font-ops", "maybe"], "on or off"),
        (&["set", "font-hinting", "heavy"], "light, full"),
        (
            &["set", "font-name", "a\nb"],
            &cw::conf_edit(&vtium_settings::ConfEdit::BadValue {
                key: "font-name".into(),
                value: "a\nb".into(),
            }),
        ),
        (&["set", "font-frits", "fonts"], "the path must be absolute"),
        (&["set", "font-frits", ""], "the path must be absolute"),
        (&["set"], "set takes KEY VALUE"),
        (&["rule", "frob"], "rule takes add"),
        (
            &["display-group", "active", "desk"],
            "has no way to receive the request",
        ),
    ] {
        let ran = f.run(args);
        assert_eq!(ran.status, 2, "{args:?}: {}", ran.err);
        assert!(ran.err.contains(says), "{args:?}: {}", ran.err);
    }
    assert_eq!(f.draft(), INSTALLED);
}

#[test]
fn dry_run_prints_the_change_and_writes_nothing() {
    let f = fixture("dry-run");
    f.desk();
    let ran = f.run(&["rule", "move", "2", "--before", "1", "--dry-run"]);
    assert_eq!(
        ran.out,
        format!(
            "--- ROOT/home/config/vtium/drafts/desk.conf\n+++ ROOT/home/config/vtium/drafts/desk.conf (after)\n@@ line 5\n-display * -> desk\n@@ line 6\n+display * -> desk\nROOT/home/config/vtium/drafts/desk.conf: checked\n{}\n",
            fw::DRY_RUN_PASSES
        )
    );
    assert_eq!(f.draft(), INSTALLED);
    let revert = f.run(&["revert", "--dry-run"]);
    assert_eq!(
        revert.out,
        "revert would lose no lines changed of draft desk\n"
    );
}

// ADR-1401, "Enter on a head's own keyboard": `head set` turns a head's
// switch-on-enter on with yes and takes its line out with no, so a
// vtium.conf vtium-config writes holds only what is set
#[test]
fn head_set_turns_switch_on_enter_on_and_off() {
    let f = fixture("head-switch");
    f.desk();
    let before = f.draft();
    let on = f.run(&["display-group", "set", "desk", "--switch-on-enter", "yes"]);
    assert_eq!(on.status, 0, "{}", on.err);
    assert_eq!(
        f.draft(),
        before.replace(
            "[display-group desk]\n",
            "[display-group desk]\nswitch-on-enter = yes\n"
        )
    );
    let off = f.run(&["display-group", "set", "desk", "--switch-on-enter", "no"]);
    assert_eq!(off.status, 0, "{}", off.err);
    assert_eq!(f.draft(), before);
    let refused = f.run(&["display-group", "set", "desk", "--switch-on-enter", "maybe"]);
    assert_eq!(refused.status, 2);
    assert!(
        refused
            .err
            .contains("--switch-on-enter takes yes or no, not maybe."),
        "{}",
        refused.err
    );
    assert_eq!(f.draft(), before);
}

#[test]
fn display_group_dpi_overrides_only_that_group_until_it_inherits_again() {
    let f = fixture("group-dpi");
    f.desk();
    let before = f.draft();
    let set = |dpi| f.run(&["display-group", "set", "desk", "--display-dpi", dpi]);
    let on = set("142");
    assert_eq!(on.status, 0, "{}", on.err);
    let changed = before.replace(
        "[display-group desk]\n",
        "[display-group desk]\ndisplay-dpi = 142\n",
    );
    assert_eq!(f.draft(), changed);
    for invalid in ["19", "1001", "unknown"] {
        let refused = set(invalid);
        assert_eq!(refused.status, 2, "{}", refused.err);
        assert_eq!(f.draft(), changed);
    }
    let off = set("inherit");
    assert_eq!(off.status, 0, "{}", off.err);
    assert_eq!(f.draft(), before);
}

#[test]
fn a_removed_head_keeps_its_rules_and_a_rename_takes_them_along() {
    let f = fixture("head-rm");
    f.desk();
    assert_eq!(f.run(&["display-group", "add", "panel"]).status, 0);
    let rename = f.run(&["display-group", "set", "desk", "--name", "office"]);
    assert_eq!(rename.status, 0, "{}", rename.err);
    assert_eq!(
        f.draft(),
        "font-size=12\nversion = 1\n[display-group office]\n[display-group panel]\n\n[rules]\ndisplay * -> office\ninput class:keyboard -> roaming\n"
    );
    let ran = f.run(&["display-group", "rm", "office"]);
    assert_eq!(
        (ran.status, ran.out.as_str()),
        (
            0,
            format!(
                "{}\nwrote ROOT/home/config/vtium/drafts/desk.conf\nROOT/home/config/vtium/drafts/desk.conf: checked\ndraft desk: 3 lines added, 2 removed · no problems\n",
                fw::rules_still_send("1", "office")
            )
            .as_str()
        )
    );
    assert_eq!(
        f.draft(),
        "font-size=12\nversion = 1\n[display-group panel]\n\n[rules]\ndisplay * -> office\ninput class:keyboard -> roaming\n"
    );
    // the broken rule is still the commands' to fix
    assert_eq!(f.run(&["rule", "set", "1", "--target", "panel"]).status, 0);
    assert!(f.draft().contains("display * -> panel\n"));
}

/// `look add` and `look set` refuse a `--frit` that names no font on this
/// machine, as `vtium check-config` warns of a look that names one: exit
/// 2, as for a value its key cannot take, with the places looked in, and
/// the draft as it was. A font set in the font sets' directory or a
/// category folder inside it, a built-in font, a kbd console font and a
/// font file's path are taken.
#[test]
fn the_look_commands_refuse_a_font_that_this_machine_does_not_have() {
    let f = fixture("look-no-font");
    let sysroot = f.path("sysroot");
    let kbd = sysroot.join("usr/share/kbd/consolefonts");
    std::fs::create_dir_all(&kbd).expect("kbd's folder");
    std::fs::write(kbd.join("ter-v16n.psf.gz"), "x").expect("a kbd font");
    std::fs::create_dir_all(f.path("etc/fonts/console")).expect("a category folder");
    std::fs::write(
        f.path("etc/fonts/console/shipped.vtfrit"),
        "source=builtin:unifont\n",
    )
    .expect("a font set");
    let run = |args: &[&str]| {
        let mut c = f.command(args);
        c.env("VTIUM_CONFIG_SYSTEM_ROOT", &sysroot);
        f.run_with(c, "")
    };
    f.desk();
    let added = run(&["look", "add", "big", "--frit", "monoid"]);
    assert_eq!(added.status, 0, "{}", added.err);
    let before = f.draft();
    let folders: Vec<String> = vtium_settings::batch::CONSOLE_FONT_FOLDERS
        .iter()
        .map(|d| format!("ROOT/sysroot{d}"))
        .collect();
    for args in [
        &["look", "set", "big", "--frit", "nosuchset"][..],
        &["look", "add", "small", "--frit", "nosuchset"],
    ] {
        let refused = run(args);
        assert_eq!(refused.status, 2, "{args:?}: {}", refused.err);
        let look = args[2];
        let said = vtium_config_core::flowcli::words::no_such_font(
            look,
            "nosuchset",
            Some("ROOT/etc/fonts"),
            &folders.join(", "),
        );
        assert!(refused.err.contains(&said), "{args:?}: {}", refused.err);
        assert_eq!(f.draft(), before, "{args:?}");
    }
    for font in [
        "shipped",
        "vtium-builtin",
        "ter-v16n",
        "/usr/share/fonts/X/Y.ttf",
    ] {
        let set = run(&["look", "set", "big", "--frit", font]);
        assert_eq!(set.status, 0, "{font}: {}", set.err);
        assert!(
            f.draft().contains(&format!("font-name = {font}\n")),
            "{font}: {}",
            f.draft()
        );
    }
}

// A change to a built-in look goes into a copy of the person's own, once
// in a draft: a second `look set default` edits the same copy, as the
// look's card in the TUI does.
#[test]
fn look_set_on_a_built_in_look_edits_one_copy_per_draft() {
    let f = fixture("look-set-built-in");
    f.desk();
    // the one display group, desk, drew default, so the first change gives
    // it the copy, and the second finds it drawing the copy already
    for (args, console) in [
        (
            &["look", "set", "default", "--size", "14"][..],
            Some("desk"),
        ),
        (&["look", "set", "default", "--palette", "nord"], None),
    ] {
        let set = f.run(args);
        assert_eq!(set.status, 0, "{args:?}: {}", set.err);
        assert!(
            set.out
                .contains(&vtium_config_core::fontpick::words::built_in_copied(
                    "default",
                    "default-2",
                    console
                )),
            "{args:?}: {}",
            set.out
        );
    }
    let draft = f.draft();
    assert!(draft.contains("[look default-2]"), "{draft}");
    let desk = vtium_config_core::ops::heads_run(&draft)
        .into_iter()
        .find(|h| h.name == "desk")
        .map(|h| h.look);
    assert_eq!(desk.as_deref(), Some("default-2"), "{draft}");
    assert!(!draft.contains("[look default-3]"), "{draft}");
    assert!(!draft.contains("[look default]"), "{draft}");
    let renamed = f.run(&["look", "set", "default", "--name", "Mine"]);
    assert_eq!(renamed.status, 0, "{}", renamed.err);
    assert!(renamed.out.contains("Mine"), "{}", renamed.out);
    assert!(!renamed.out.contains("default-2"), "{}", renamed.out);
    assert!(f.draft().contains("look = Mine"));
}

#[test]
fn a_look_in_use_is_kept_unless_forced_to_the_default() {
    let f = fixture("look-rm");
    f.desk();
    assert_eq!(
        f.run(&["look", "add", "big", "--frit", "monoid", "--size", "14"])
            .status,
        0
    );
    assert_eq!(
        f.run(&["display-group", "set", "desk", "--look", "big"])
            .status,
        0
    );
    let kept = f.run(&["look", "rm", "big"]);
    assert_eq!(kept.status, 2);
    assert!(
        kept.err.contains(&cw::head_uses_look("desk", "big")),
        "{}",
        kept.err
    );
    assert_eq!(f.run(&["look", "rm", "big", "--force"]).status, 0);
    assert_eq!(
        f.draft(),
        "font-size=12\nversion = 1\n[display-group desk]\n[rules]\ndisplay * -> desk\ninput class:keyboard -> roaming\n"
    );
}

/// `look set` that both gives a key a value and unsets it is refused as a
/// usage error, and writes nothing: neither the value nor the unset wins
/// in silence.
#[test]
fn look_set_refuses_a_key_both_given_and_unset() {
    let f = fixture("look-set-unset");
    f.desk();
    let added = f.run(&["look", "add", "big", "--frit", "monoid"]);
    assert_eq!(added.status, 0, "{}", added.err);
    let before = f.draft();
    for args in [
        &[
            "look", "set", "big", "--vtlook", "amber", "--unset", "vtlook",
        ][..],
        &["look", "set", "big", "--unset", "font-size", "--size", "14"],
    ] {
        let refused = f.run(args);
        assert_eq!(
            refused.status, 2,
            "{args:?}: {}{}",
            refused.out, refused.err
        );
        let (key, option) = if args.contains(&"vtlook") {
            ("vtlook", "--vtlook")
        } else {
            ("font-size", "--size")
        };
        assert!(
            refused.err.contains(&fw::given_and_unset(key, option)),
            "{args:?}: {}",
            refused.err
        );
        assert_eq!(f.draft(), before, "{args:?}");
    }
}

// ADR-1403 D5, D8: `look add` and `look set` take a look's cell, and
// `set`, which writes the top level, refuses it and names `look set`
/// A look that no head uses changes nothing on screen, so `look add`,
/// `look set` and `install` say so for each such look, with the command
/// that gives it to a head. Once a head uses the look, they say nothing.
#[test]
fn the_look_commands_and_install_name_a_look_that_no_head_uses() {
    let note = cw::no_head_uses("big", Some("desk"));
    let f = fixture("look-unused");
    f.desk();
    let added = f.run(&["look", "add", "big", "--frit", "monoid"]);
    assert_eq!(added.status, 0, "{}", added.err);
    assert!(added.out.ends_with(&format!("{note}\n")), "{}", added.out);
    let set = f.run(&["look", "set", "big", "--size", "20"]);
    assert_eq!(set.status, 0, "{}", set.err);
    assert!(set.out.ends_with(&format!("{note}\n")), "{}", set.out);
    let install = f.run(&["install"]);
    assert_eq!(install.status, 0, "{}{}", install.out, install.err);
    assert!(
        install.out.starts_with(&format!("{note}\n")),
        "{}",
        install.out
    );
    assert_eq!(
        f.run(&["display-group", "set", "desk", "--look", "big"])
            .status,
        0
    );
    let set = f.run(&["look", "set", "big", "--size", "22"]);
    assert_eq!(set.status, 0, "{}", set.err);
    assert!(!set.out.contains(&unused_look_note()), "{}", set.out);
}

/// A draft that defines no head and no rule runs vtium's built-in
/// terminal, whose head `console` draws the look `default`. So `look add
/// default` says nothing, and the note on another look names `console`.
/// The command the note gives works: it writes out the built-in terminal's
/// head and rules, so the draft goes on running the same terminal, with
/// the look. No note then names `default`, which no head uses: it is a
/// built-in look, which a section only adjusts.
///
/// References:
/// - ADR-1401 D3: vtium runs the built-in default terminal when the file
///   defines no head and no rule.
/// - ADR-1204 D16: the built-in looks, and a section with one of their
///   names.
#[test]
fn on_the_built_in_terminal_the_unused_look_note_names_its_head_console() {
    let f = fixture("look-unused-builtin");
    std::fs::write(
        f.path("etc/vtium.conf"),
        "version = 1\nfont-name = monoid\n",
    )
    .expect("vtium.conf");
    f.desk();
    let default = f.run(&["look", "add", "default", "--size", "20"]);
    assert_eq!(default.status, 0, "{}", default.err);
    assert!(
        !default.out.contains(&unused_look_note()),
        "{}",
        default.out
    );
    let added = f.run(&["look", "add", "big", "--frit", "monoid"]);
    assert_eq!(added.status, 0, "{}", added.err);
    assert!(
        added
            .out
            .ends_with(&format!("{}\n", cw::no_head_uses("big", Some("console")))),
        "{}",
        added.out
    );
    // once console draws big, no head uses the look default, which is
    // built in and so draws no note
    let given = f.run(&["display-group", "set", "console", "--look", "big"]);
    assert_eq!(given.status, 0, "{}{}", given.out, given.err);
    assert!(!given.out.contains(&unused_look_note()), "{}", given.out);
    let draft = f.draft();
    let read = vtium_settings::sections(draft.as_bytes()).expect("sections");
    let config = read.parsed.config;
    let builtin = vtium_settings::Config::builtin();
    assert_eq!(
        config
            .heads
            .iter()
            .map(|h| (&h.name[..], &h.look[..]))
            .collect::<Vec<_>>(),
        [("console", "big")],
        "{draft}"
    );
    assert_eq!(config.rules.len(), builtin.rules.len(), "{draft}");
    assert!(
        vtium_settings::complete_route(&config, None).complete(),
        "{draft}"
    );
    assert_eq!(draft.matches("version = 1").count(), 1, "{draft}");
}

/// A draft with rules and no head runs no terminal, so the note on a look
/// no head uses gives the commands that make a head with the look and send
/// the displays to it, and both commands work.
#[test]
fn with_no_head_the_unused_look_note_gives_commands_that_make_one() {
    let f = fixture("look-unused-headless");
    std::fs::write(
        f.path("etc/vtium.conf"),
        "version = 1\n[rules]\ninput class:keyboard -> roaming\n",
    )
    .expect("vtium.conf");
    f.desk();
    let added = f.run(&["look", "add", "big", "--frit", "monoid"]);
    assert_eq!(added.status, 0, "{}", added.err);
    assert!(
        added
            .out
            .ends_with(&format!("{}\n", cw::no_head_uses("big", None))),
        "{}",
        added.out
    );
    let head = f.run(&["display-group", "add", "console", "--look", "big"]);
    assert_eq!(head.status, 0, "{}{}", head.out, head.err);
    let rule = f.run(&["rule", "add", "display * -> console"]);
    assert_eq!(rule.status, 0, "{}{}", rule.out, rule.err);
    assert!(!rule.out.contains(&unused_look_note()), "{}", rule.out);
}

#[test]
fn look_add_and_look_set_take_a_look_s_cell() {
    let f = fixture("look-cell");
    f.desk();
    let added = f.run(&["look", "add", "big", "--frit", "monoid", "--cell", "12x24"]);
    assert_eq!(added.status, 0, "{}", added.err);
    assert!(
        f.draft()
            .contains("[look big]\nfont-name = monoid\ncell = 12x24\n"),
        "{}",
        f.draft()
    );
    let set = f.run(&["look", "set", "big", "--cell", "10x20"]);
    assert_eq!(set.status, 0, "{}", set.err);
    assert!(
        f.draft()
            .contains("[look big]\nfont-name = monoid\ncell = 10x20\n"),
        "{}",
        f.draft()
    );
    let before = f.draft();
    let top = f.run(&["set", "cell", "8x16"]);
    assert_eq!(top.status, 2);
    assert!(
        top.err.contains("only in a [look NAME] section")
            && top.err.contains("look set NAME --cell VALUE"),
        "{}",
        top.err
    );
    assert_eq!(f.draft(), before);
}

// ADR-1403 D8: every change the view makes is also a command, and the
// look card sets a look's vtlook, so `look add` and `look set` take
// --vtlook; the help's usage lines name --ligatures and --vtlook
#[test]
fn look_add_and_look_set_take_a_look_s_vtlook() {
    let f = fixture("look-vtlook");
    f.desk();
    let added = f.run(&[
        "look", "add", "big", "--frit", "monoid", "--vtlook", "amber",
    ]);
    assert_eq!(added.status, 0, "{}", added.err);
    assert!(
        f.draft()
            .contains("[look big]\nfont-name = monoid\nvtlook = amber\n"),
        "{}",
        f.draft()
    );
    let set = f.run(&["look", "set", "big", "--vtlook", "sepia"]);
    assert_eq!(set.status, 0, "{}", set.err);
    assert!(
        f.draft()
            .contains("[look big]\nfont-name = monoid\nvtlook = sepia\n"),
        "{}",
        f.draft()
    );
    let help = f.run(&["look", "set", "help"]);
    assert_eq!(help.status, 0, "{}", help.err);
    let usage = help
        .out
        .split("\n\n")
        .find(|p| p.starts_with("Usage: vtium-config look set NAME"))
        .unwrap_or_else(|| panic!("look set's usage in {}", help.out));
    assert!(usage.contains("[--ligatures L]"), "{usage}");
    assert!(usage.contains("[--vtlook NAME]"), "{usage}");
}

#[test]
fn the_library_keeps_looks_and_rules_and_lets_them_go() {
    let f = fixture("library");
    f.desk();
    assert_eq!(f.run(&["look", "add", "big", "--frit", "monoid"]).status, 0);
    assert_eq!(f.run(&["library", "add", "look", "big"]).status, 0);
    assert_eq!(f.run(&["library", "add", "rule", "2"]).status, 0);
    assert_eq!(
        f.run(&["library", "list"]).out,
        "look big\nrule 1\tinput class:keyboard -> roaming\n"
    );
    assert_eq!(f.run(&["library", "rm", "look", "big"]).status, 0);
    assert_eq!(f.run(&["library", "rm", "rule", "1"]).status, 0);
    assert_eq!(
        std::fs::read_to_string(f.path("home/config/vtium/library.conf")).expect("the library"),
        "version = 1\n\n[rules]\n"
    );
}

#[test]
fn a_draft_name_that_leaves_the_store_is_refused_and_touches_nothing() {
    let f = fixture("traversal");
    f.desk();
    std::fs::write(f.path("home/config/vtium/library.conf"), "version = 1\n").expect("a library");
    for args in [
        &["draft", "rm", "../library"][..],
        &["draft", "switch", "../library"],
        &["draft", "new", "../escape"],
        &["draft", "new", "spare", "--from", "../library"],
        &["draft", "rm", "a/b"],
        &["draft", "switch", ".."],
    ] {
        let ran = f.run(args);
        assert_eq!(ran.status, 2, "{args:?}: {}{}", ran.out, ran.err);
        assert!(
            ran.err.contains("cannot be a draft's name"),
            "{args:?}: {}",
            ran.err
        );
    }
    assert_eq!(
        std::fs::read_to_string(f.path("home/config/vtium/library.conf")).expect("the library"),
        "version = 1\n"
    );
    assert!(!f.path("home/config/escape.conf").exists());
    assert_eq!(f.run(&["draft", "list"]).out, "* desk\tsame as installed\n");
}

#[test]
fn a_draft_copied_in_takes_its_base_when_first_seen() {
    let f = fixture("first-sight");
    f.desk();
    // a draft carried in from another machine has no base
    std::fs::write(
        f.path("home/config/vtium/drafts/carried.conf"),
        format!("{INSTALLED}# carried\n"),
    )
    .expect("a carried draft");
    assert_eq!(f.run(&["draft", "switch", "carried"]).status, 0);
    std::fs::write(f.path("etc/vtium.conf"), format!("{INSTALLED}# by hand\n"))
        .expect("an edit by hand");
    let ran = f.run(&["install"]);
    assert_eq!(ran.status, 3, "{}{}", ran.out, ran.err);
    assert_eq!(f.installed(), format!("{INSTALLED}# by hand\n"));
}

#[test]
fn the_history_keeps_the_newest_files_its_setting_allows() {
    let f = fixture("history");
    f.desk();
    std::fs::write(
        f.path("home/config/vtium/vtium-config.conf"),
        "draft = desk\nhistory = 2\n",
    )
    .expect("the settings");
    for size in ["13", "14", "15"] {
        assert_eq!(f.run(&["set", "font-size", size]).status, 0);
        let ran = f.run(&["install"]);
        assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    }
    let mut kept: Vec<String> = std::fs::read_dir(f.path("home/config/vtium/installed"))
        .expect("the history")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    kept.sort();
    // each file beside the one that names the vtium.conf it replaced
    assert_eq!(
        kept,
        [
            "desk-2.conf",
            "desk-2.target",
            "desk-3.conf",
            "desk-3.target"
        ]
    );
    assert!(
        std::fs::read_to_string(f.path("home/config/vtium/installed/desk-3.conf"))
            .expect("the newest")
            .starts_with("font-size=14\n")
    );
}

/// The stand-in console of [`stand_in`], which also refuses a file that
/// holds `NOROUTE` with vtium's own message for a file whose rules wire no
/// complete route (ADR-1403 D3), on the file and no line of it.
fn no_route_checker(f: &Fixture) {
    let message = vtium_settings::Missing::NoDisplayRule
        .to_string()
        .replace('\'', r"'\''");
    let script = stand_in().replace(
        "if [ -n \"$bad\" ]; then",
        &format!(
            "if grep -q NOROUTE \"$file\"; then\n  printf '%s\\n' \"$file: \"'{message}' >&2\n  [ -n \"$bad\" ] || exit 1\nfi\nif [ -n \"$bad\" ]; then"
        ),
    );
    script::executable(&f.path("vtium"), &script);
}

// ADR-1403 D8: a draft whose only problem is a missing complete route is
// refused without a terminal, names --force, and installs with --force.
// The UI spec's every screen rule 19: --force answers the one question,
// so apply accepts every problem the check reports
#[test]
fn install_force_installs_a_draft_with_no_complete_path_and_nothing_else() {
    let f = fixture("no-route");
    no_route_checker(&f);
    f.desk();
    assert_eq!(f.run(&["set", "font-name", "NOROUTE"]).status, 0);
    // no terminal and no --force: exit 1, and the way on
    let refused = f.run(&["install"]);
    assert_eq!(
        (refused.status, refused.err.as_str()),
        (
            1,
            format!("vtium-config: {}\n", cw::no_route_force()).as_str()
        ),
        "{}",
        refused.out
    );
    assert_eq!(f.installed(), INSTALLED);
    // a command's --install installs only a draft the check passes
    let set = f.run(&["set", "font-size", "13", "--install"]);
    assert_eq!(set.status, 1, "{}{}", set.out, set.err);
    assert_eq!(f.installed(), INSTALLED);
    // --force installs it, and apply accepts its problems because the
    // bundle records the --force
    let forced = f.run(&["install", "--force"]);
    assert_eq!(forced.status, 0, "{}{}", forced.out, forced.err);
    assert!(
        forced
            .out
            .contains(vtium_config::apply::words::ACCEPTED_PROBLEMS),
        "{}",
        forced.out
    );
    assert_eq!(f.installed(), f.draft());
    assert!(f.installed().contains("font-name=NOROUTE"));
}

/// The UI spec's every screen rule 19: `--force` installs a draft with
/// any problem the check finds, as a yes to the one question does, and with
/// no terminal and no `--force` the install refuses it and names `--force`.
#[test]
fn install_force_installs_a_draft_with_any_problem() {
    let f = fixture("no-route-and-bad");
    no_route_checker(&f);
    f.desk();
    assert_eq!(f.run(&["set", "font-name", "NOROUTE"]).status, 0);
    assert_eq!(f.run(&["set", "login", "BAD"]).status, 0);
    let refused = f.run(&["install"]);
    assert_eq!(
        (refused.status, refused.err.as_str()),
        (
            1,
            format!("vtium-config: {}\n", cw::problems_force("desk")).as_str()
        ),
        "{}",
        refused.out
    );
    assert_eq!(f.installed(), INSTALLED);
    let ran = f.run(&["install", "--force"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    assert!(
        ran.out
            .contains(vtium_config::apply::words::ACCEPTED_PROBLEMS),
        "{}",
        ran.out
    );
    assert_eq!(f.installed(), f.draft());
}

/// Runs `c` at a terminal of its own, after typing `typed` there, and
/// gives its exit status and every byte it wrote there.
fn at_terminal(c: Command, typed: &str) -> (i32, String) {
    let ran = pty::run(c, typed, pty::Stdout::Terminal);
    (ran.status, ran.terminal)
}

/// The UI spec's every screen rule 19: `install` at a terminal asks the
/// one question, `Install anyway, with 1 problem? [y/N/p/e]`. `p` prints
/// the problems and asks again, no installs nothing, and a yes installs
/// the draft with its problems.
#[test]
fn install_at_a_terminal_asks_the_one_question() {
    use vtium_config_core::anyway::{Verb, words::prompt};
    let f = fixture("ask-at-a-terminal");
    f.desk();
    assert_eq!(f.run(&["set", "login", "BAD"]).status, 0);
    let asked = prompt(Verb::Install, 1);
    let (status, said) = at_terminal(f.command(&["install"]), "p\nn\n");
    assert_eq!(status, 1, "{said}");
    assert_eq!(said.matches(&asked).count(), 2, "{said}");
    assert!(said.contains("BAD is not a key vtium reads"), "{said}");
    assert!(said.contains(cw::INSTALL_CANCELED), "{said}");
    assert_eq!(f.installed(), INSTALLED);
    let (status, said) = at_terminal(f.command(&["install"]), "y\n");
    assert_eq!(status, 0, "{said}");
    assert_eq!(said.matches(&asked).count(), 1, "{said}");
    assert!(
        said.contains(vtium_config::apply::words::ACCEPTED_PROBLEMS),
        "{said}"
    );
    assert_eq!(f.installed(), f.draft());
}

/// The UI spec's every screen rule 19: a command asks only where its
/// standard input and its standard output are both a terminal. With its
/// output sent to a file, `set K V --install` asks nothing, writes no
/// question to the file, and refuses the draft, naming `--force`.
#[test]
fn an_install_with_its_output_in_a_file_asks_nothing() {
    let f = fixture("output-in-a-file");
    f.desk();
    let ran = pty::run(
        f.command(&["set", "login", "BAD", "--install"]),
        "y\n",
        pty::Stdout::Pipe,
    );
    let said = format!("{}{}", ran.stdout, ran.terminal);
    assert_eq!(ran.status, 1, "{said}");
    assert!(!said.contains("[y/N/p/e]"), "{said}");
    assert!(said.contains(&cw::problems_force("desk")), "{said}");
    assert_eq!(f.installed(), INSTALLED);
}

/// The edit copies under the fixture's state folder, which `e` writes
/// for the editor and removes once the editor exits.
fn edit_copies(f: &Fixture) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut dirs = vec![f.path("home/state")];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
            } else if path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("edit-"))
            {
                found.push(path);
            }
        }
    }
    found
}

/// The UI spec's every screen rule 19: `e` runs the person's editor, and
/// a Ctrl+C or Ctrl+\\ typed while the editor runs reaches the editor, not
/// vtium-config, as a shell holds them while a program it ran has the
/// terminal. Once the editor exits, vtium-config checks the file again
/// and goes on, and the copy it gave the editor is gone.
#[test]
fn a_ctrl_c_in_the_editor_does_not_end_vtium_config() {
    use std::os::unix::process::CommandExt;
    let f = fixture("ctrl-c-in-the-editor");
    f.desk();
    assert_eq!(f.run(&["set", "login", "BAD"]).status, 0);
    // the editor holds both signals itself, sends them to everything in
    // its process group, vtium-config among them, and takes the bad line
    // out
    let editor = f.path("editor");
    script::executable(
        &editor,
        "#!/bin/sh\ntrap '' INT QUIT\nkill -INT 0\nkill -QUIT 0\nsed -i '/BAD/d' \"$1\"\n",
    );
    let mut c = f.command(&["install"]);
    c.env("EDITOR", &editor).process_group(0);
    let (status, said) = at_terminal(c, "e\n");
    assert_eq!(status, 0, "{said}");
    assert_eq!(f.installed(), f.draft(), "{said}");
    assert!(!f.draft().contains("BAD"), "{said}");
    assert_eq!(edit_copies(&f), Vec::<PathBuf>::new(), "{said}");
}

// ADR-1403 D8: --force never skips the refusal of a draft made before the
// installed file changed
#[test]
fn install_force_still_refuses_a_draft_made_before_the_installed_file_changed() {
    let f = fixture("no-route-stale");
    no_route_checker(&f);
    f.desk();
    assert_eq!(f.run(&["set", "font-name", "NOROUTE"]).status, 0);
    let by_hand = format!("{INSTALLED}# root edited this by hand\n");
    std::fs::write(f.path("etc/vtium.conf"), &by_hand).expect("an edit by hand");
    let ran = f.run(&["install", "--force"]);
    assert_eq!(ran.status, 3, "{}{}", ran.out, ran.err);
    assert_eq!(f.installed(), by_hand);
}

/// The maintainer, 2026-11-11: with no vtium.conf installed, a new draft
/// is vtium-config's short header and nothing else, and each change adds
/// only the lines it sets.
#[test]
fn a_draft_made_with_nothing_installed_is_the_header_alone() {
    let f = fixture("lean");
    std::fs::remove_file(f.path("etc/vtium.conf")).expect("no vtium.conf");
    f.desk();
    let header = vtium_config::drafts::HEADER;
    assert_eq!(f.draft(), header);
    assert!(
        header.starts_with("# This is vtium's configuration file, /etc/vtium/vtium.conf."),
        "{header}"
    );
    assert!(
        header
            .lines()
            .all(|l| l.is_empty() || (l.starts_with('#') && l.chars().count() <= 78)),
        "the header is comments wrapped at 78 columns"
    );
    assert_eq!(header.lines().count(), 6);
    // a key the file does not have adds its own line and nothing else
    assert_eq!(f.run(&["set", "font-size", "14"]).status, 0);
    assert_eq!(f.draft(), format!("{header}font-size=14\n"));
    assert_eq!(f.run(&["set", "--unset", "font-size"]).status, 0);
    assert_eq!(f.draft(), format!("{header}#font-size=14\n"));
    // new and revert start from the header too
    assert_eq!(f.run(&["new"]).status, 0);
    assert_eq!(
        f.draft(),
        format!("{}\n\nversion = 1\n\n[look default]\n", header.trim_end())
    );
    assert_eq!(f.run(&["revert"]).status, 0);
    assert_eq!(f.draft(), header);
    // a draft from empty is new's text
    assert_eq!(
        f.run(&["draft", "new", "spare", "--from", "empty"]).status,
        0
    );
    let spare =
        std::fs::read_to_string(f.path("home/config/vtium/drafts/spare.conf")).expect("spare");
    assert_eq!(
        spare,
        format!("{}\n\nversion = 1\n\n[look default]\n", header.trim_end())
    );
}

/// The maintainer, 2026-11-11, "Leave it": an installed vtium.conf that
/// holds the whole shipped example keeps every line it had, comments
/// included, when a change sets a key.
#[test]
fn a_full_installed_file_keeps_every_line_but_the_one_a_change_sets() {
    let f = fixture("full");
    let example = vtium_config::drafts::EXAMPLE;
    std::fs::write(f.path("etc/vtium.conf"), example).expect("vtium.conf");
    f.desk();
    assert_eq!(f.draft(), example);
    assert_eq!(f.run(&["set", "font-size", "14"]).status, 0);
    let draft = f.draft();
    let mut kept: Vec<&str> = draft.lines().collect();
    let at = kept
        .iter()
        .position(|l| *l == "font-size=14")
        .expect("the new line");
    assert_eq!(kept.get(at - 1), Some(&"#font-size=0"), "below its comment");
    kept.remove(at);
    assert_eq!(kept, example.lines().collect::<Vec<_>>());
}

/// The stand-in console of [`stand_in`], which also warns, for each line of
/// the file that holds `GONE`, that the font set desk needs a font this
/// machine lacks, in vtium-settings' own words. It then exits as the real
/// check does: with [`vtium_settings::CHECK_MISSING_FONTS`] when those are
/// its only warnings, and 1 when a `BAD` line is there as well. A file that
/// holds `WORDS` makes it exit 1 on the font warnings alone, the status of
/// any other problem.
fn missing_font_checker(f: &Fixture) {
    use vtium_settings::fonts_report::{self, Named};
    let message = format!(
        "{} {}",
        fonts_report::missing("desk", "Gone Mono", Named::ByName),
        fonts_report::how_to_install()
    )
    .replace('\'', r"'\''");
    let only = vtium_settings::CHECK_MISSING_FONTS;
    let script = stand_in().replace(
        "if [ -n \"$bad\" ]; then",
        &format!(
            "for n in $(grep -n GONE \"$file\" | cut -d: -f1); do\n  printf '%s\\n' \"$file:$n: \"'{message}' >&2\n  gone=1\ndone\nif [ -n \"$gone\" ] && [ -z \"$bad\" ]; then\n  grep -q WORDS \"$file\" && exit 1\n  exit {only}\nfi\nif [ -n \"$bad\" ]; then"
        ),
    );
    script::executable(&f.path("vtium"), &script);
}

/// A missing font is a warning that check-config gives a status of its
/// own, for scripts and CI, and it does not stop an install: a draft
/// whose check ends with that status installs and shows each warning.
/// vtium-config goes by the status alone, so the same warnings with
/// status 1 refuse the draft, as does any other problem beside them.
///
/// References:
/// - ADR-1204 D7: check-config names each missing font.
#[test]
fn install_shows_a_missing_font_and_installs_anyway_but_no_other_problem() {
    let f = fixture("missing-font");
    missing_font_checker(&f);
    f.desk();
    assert_eq!(f.run(&["set", "font-name", "GONEFONT"]).status, 0);
    let ran = f.run(&["install"]);
    assert_eq!(ran.status, 0, "{}{}", ran.out, ran.err);
    let shown = format!("{}{}", ran.out, ran.err);
    assert!(
        shown.contains(
            "Font set desk needs the font Gone Mono, and no font of that name is installed."
        ),
        "{shown}"
    );
    assert!(
        f.installed().contains("font-name=GONEFONT"),
        "{}",
        f.installed()
    );
    // the same warnings with status 1 refuse the draft: vtium-config
    // reads the status, never the warnings' words
    assert_eq!(f.run(&["set", "font-name", "GONEWORDS"]).status, 0);
    let words = f.run(&["install"]);
    assert_eq!(words.status, 1, "{}{}", words.out, words.err);
    assert!(
        f.installed().contains("font-name=GONEFONT"),
        "{}",
        f.installed()
    );
    // another problem beside the missing font still refuses the draft
    assert_eq!(f.run(&["set", "font-name", "GONEFONT"]).status, 0);
    assert_eq!(f.run(&["set", "login", "BAD"]).status, 0);
    let refused = f.run(&["install"]);
    assert_eq!(refused.status, 1, "{}{}", refused.out, refused.err);
    assert!(!f.installed().contains("BAD"), "{}", f.installed());
}

// ADR-1520 D8: for one release the old words of the renamed commands still
// run, and each run prints one note that names the new command.

/// `vtium-config head add NAME`, the old words of `display-group add`,
/// adds the display group and names the new command on standard error.
#[test]
fn the_old_command_head_still_adds_a_display_group_and_names_the_new_command() {
    let f = fixture("old-head");
    f.desk();
    let ran = f.run(&["head", "add", "panel"]);
    assert_eq!(ran.status, 0, "{}", ran.err);
    assert!(
        f.draft().contains("[display-group panel]\n"),
        "{}",
        f.draft()
    );
    assert_eq!(
        ran.err,
        format!("{}\n", fw::old_command("head", "display-group"))
    );
    let new = f.run(&["display-group", "rm", "panel"]);
    assert_eq!((new.status, new.err.as_str()), (0, ""));
}

/// `library add head NAME`, the old words of `library add display-group`,
/// saves the display group and names the new command on standard error.
#[test]
fn library_add_head_still_saves_a_display_group_and_names_the_new_command() {
    let f = fixture("old-library-head");
    f.desk();
    let ran = f.run(&["library", "add", "head", "desk"]);
    assert_eq!(ran.status, 0, "{}", ran.err);
    assert_eq!(
        ran.err,
        format!(
            "{}\n",
            fw::old_command("library add head", "library add display-group")
        )
    );
    assert_eq!(f.run(&["library", "list"]).out, "display-group desk\n");
    assert!(
        std::fs::read_to_string(f.path("home/config/vtium/library.conf"))
            .expect("the library")
            .contains("[display-group desk]\n")
    );
}

/// Runs `args` and checks that it exits 0.
fn ok(f: &Fixture, args: &[&str]) -> Ran {
    let ran = f.run(args);
    assert_eq!(ran.status, 0, "{args:?}: {}{}", ran.out, ran.err);
    ran
}

/// `undo` and `redo` take back and make again each change to the draft
/// that a command made, one step for each command, named for what
/// changed in the words of Save's review, as the question before quitting
/// names it. They say what they
/// did in the words of the TUI's message line, and exit 1 with nothing to
/// take back or make again. An install ends the steps.
///
/// References:
/// - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): `vtium-config undo` and `redo` read the undo steps the draft keeps beside it.
#[test]
fn undo_and_redo_take_back_and_make_again_each_change_to_the_draft() {
    use vtium_config_core::document::words as dw;
    let f = fixture("undo");
    f.desk();
    ok(&f, &["set", "font-size", "14"]);
    let set = f.draft();
    ok(&f, &["look", "add", "big"]);
    ok(&f, &["look", "set", "big", "--size", "24"]);
    let looks = f.draft();
    let undo = ok(&f, &["undo"]);
    assert_eq!(
        undo.out,
        format!("{}\n", dw::undid_command(&dw::look_at("big", "24")))
    );
    let undo = ok(&f, &["undo"]);
    assert_eq!(
        undo.out,
        format!("{}\n", dw::undid_command(&dw::look_new("big")))
    );
    assert_eq!(f.draft(), set);
    let undo = ok(&f, &["undo"]);
    assert_eq!(
        undo.out,
        format!(
            "{}\n",
            dw::undid_command(&dw::setting_is("font-size", "14"))
        )
    );
    assert_eq!(f.draft(), INSTALLED);
    let none = f.run(&["undo"]);
    assert_eq!(none.status, 1, "{}{}", none.out, none.err);
    assert!(none.err.contains(dw::NOTHING_TO_UNDO), "{}", none.err);
    for _ in 0..3 {
        let redo = ok(&f, &["redo"]);
        assert!(redo.out.starts_with("Redone: "), "{}", redo.out);
    }
    assert_eq!(f.draft(), looks);
    let none = f.run(&["redo"]);
    assert_eq!(none.status, 1, "{}{}", none.out, none.err);
    assert!(none.err.contains(dw::NOTHING_TO_REDO), "{}", none.err);
    // an install ends the steps, since the draft is then the installed file
    ok(&f, &["install"]);
    let none = f.run(&["undo"]);
    assert_eq!(none.status, 1, "{}{}", none.out, none.err);
    assert!(none.err.contains(dw::NOTHING_TO_UNDO), "{}", none.err);
    assert_eq!(f.draft(), looks);
}

/// The step of a command that rewrites the whole draft has the name the
/// TUI gives that change, `revert` the name of Revert to saved. A command
/// that changes keys of looks, display groups or the settings at the top
/// is named in the words of Save's review, a new look as new, and no step
/// is named for a blank line or a comment.
///
/// References:
/// - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): `vtium-config undo` says what it took back in the TUI's words.
#[test]
fn undo_names_the_step_of_a_command_that_rewrites_the_draft() {
    use vtium_config_core::document::words as dw;
    let f = fixture("undo-names");
    f.desk();
    let said = |args: &[&str]| {
        ok(&f, args);
        ok(&f, &["undo"]).out
    };
    ok(&f, &["set", "font-size", "14"]);
    assert_eq!(
        said(&["revert"]),
        format!(
            "{}\n",
            dw::undid_command(vtium_config_core::versions::words::REVERT)
        )
    );
    assert_eq!(
        said(&["new"]),
        format!("{}\n", dw::undid_command(fw::NEW_FROM_DEFAULTS))
    );
    assert_eq!(
        said(&["look", "add", "a"]),
        format!("{}\n", dw::undid_command(&dw::look_new("a")))
    );
    assert!(f.draft().starts_with("font-size=14\n"), "{}", f.draft());
}

/// A dry run installs nothing, so it keeps the undo steps: `--dry-run
/// --install` and `restore N --apply --dry-run` leave the step before them
/// for `undo` to take back.
///
/// References:
/// - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): every change to the draft is a step that `vtium-config undo` takes back.
#[test]
fn a_dry_run_of_an_install_keeps_the_undo_steps() {
    let f = fixture("undo-dry-run");
    installed_14(&f);
    let steps = f.path("home/config/vtium/drafts/desk.undo");
    for dry_run in [
        &["set", "font-size", "16", "--dry-run", "--install"][..],
        &["restore", "1", "--apply", "--dry-run"],
    ] {
        ok(&f, &["set", "font-size", "15"]);
        let set = f.draft();
        ok(&f, dry_run);
        assert!(steps.exists(), "{dry_run:?} keeps the steps");
        assert_eq!(f.draft(), set, "{dry_run:?} writes nothing");
        ok(&f, &["undo"]);
        assert!(f.draft().starts_with("font-size=14\n"), "{dry_run:?}");
    }
}

/// A draft changed outside vtium-config, as in an editor, no longer holds
/// what its last undo step left, so `undo` takes nothing back, says why,
/// keeps the draft as it is and exits 1. The next change starts new
/// steps.
#[test]
fn undo_keeps_a_draft_changed_outside_vtium_config() {
    use vtium_config_core::document::words as dw;
    let f = fixture("undo-outside");
    f.desk();
    ok(&f, &["set", "font-size", "14"]);
    let by_hand = format!("{}# an edit by hand\n", f.draft());
    std::fs::write(f.path("home/config/vtium/drafts/desk.conf"), &by_hand).expect("an edit");
    let undo = f.run(&["undo"]);
    assert_eq!(undo.status, 1, "{}{}", undo.out, undo.err);
    assert!(undo.err.contains(dw::STEPS_UNMATCHED), "{}", undo.err);
    assert_eq!(f.draft(), by_hand);
    ok(&f, &["set", "font-size", "16"]);
    ok(&f, &["undo"]);
    assert_eq!(f.draft(), by_hand);
    let none = f.run(&["undo"]);
    assert_eq!(none.status, 1, "{}{}", none.out, none.err);
    assert!(none.err.contains(dw::NOTHING_TO_UNDO), "{}", none.err);
}
