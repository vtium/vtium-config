//! vtium-config's command line, run as the invoking user: its usage
//! errors, the store's commands gone, and the parser's child. The source
//! forms and decoders are judged through the helper's engine
//! (vtium-font-helper's `tests/engine.rs`).

#[path = "common/home.rs"]
mod home;

use std::fs;
use std::io::{Read, Write};
use std::process::{Command, Output, Stdio};

use vtium_config::words;
use vtium_config_core::help::words as help_words;

const BIN: &str = env!("CARGO_BIN_EXE_vtium-config");

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn status(o: &Output) -> i32 {
    o.status.code().expect("exited")
}

/// A usage error exits 2 and ends with the line that names the card of
/// the deepest command its words reached; words that reach no command,
/// or options vtium-config cannot read, name the root card.
///
/// References:
/// - ADR-1407 D2, "A usage error names the card".
#[test]
fn usage_errors_exit_2_and_name_the_card_to_read() {
    for (args, path) in [
        (&["frobnicate"][..], "vtium-config"),
        (&["tui", "x"], "vtium-config tui"),
        (&["--bogus", "set", "x"], "vtium-config"),
        (&["--frits"], "vtium-config"),
        (&["serve"], "vtium-config"),
        (&["library", "take"], "vtium-config library take"),
        (
            &["library", "take", "look"],
            "vtium-config library take look",
        ),
        (&["rule", "frob", "1"], "vtium-config rule"),
        (&["report", "--lines"], "vtium-config report"),
    ] {
        let o = home::command(BIN).args(args).output().unwrap();
        assert_eq!(status(&o), 2, "{args:?}: {}", stderr(&o));
        let want = format!("\n{}\n", help_words::try_card(path));
        assert!(
            format!("\n{}", stderr(&o)).ends_with(&want),
            "{args:?}: {}",
            stderr(&o)
        );
        assert!(!stderr(&o).contains("--help"), "{args:?}: {}", stderr(&o));
    }
}

/// Every way of asking for a node's card prints the same card on standard
/// output and exits 0: `help` after the node's path or before it, and
/// `--help` or `-h` among its words, at each depth. Into a pipe the card
/// holds no escape byte and no line wider than 78 columns.
///
/// References:
/// - ADR-1407 D2: the ways to ask.
/// - ADR-1407 D3, "Width": 78 columns when standard output is no terminal.
#[test]
fn every_way_to_ask_prints_the_node_s_card() {
    let printed = |args: &[&str]| {
        let o = home::command(BIN).args(args).output().unwrap();
        assert_eq!(status(&o), 0, "{args:?}: {}", stderr(&o));
        assert_eq!(stderr(&o), "", "{args:?}");
        stdout(&o)
    };
    for (path, title) in [
        (&[][..], "vtium-config"),
        (&["library"], "vtium-config library"),
        (&["library", "list"], "vtium-config library list"),
        (
            &["library", "take", "look"],
            "vtium-config library take look",
        ),
        (&["look", "add"], "vtium-config look add"),
    ] {
        let after: Vec<&str> = path.iter().copied().chain(["help"]).collect();
        let card = printed(&after);
        assert!(card.starts_with(&format!("{title}\n")), "{path:?}: {card}");
        assert!(!card.contains('\x1b'), "{path:?}");
        assert!(card.lines().all(|l| l.chars().count() <= 78), "{path:?}");
        let before: Vec<&str> = ["help"].into_iter().chain(path.iter().copied()).collect();
        assert_eq!(printed(&before), card, "help {path:?}");
        for option in ["--help", "-h"] {
            let at_end: Vec<&str> = path.iter().copied().chain([option]).collect();
            assert_eq!(printed(&at_end), card, "{path:?} {option}");
            let first: Vec<&str> = [option].into_iter().chain(path.iter().copied()).collect();
            assert_eq!(printed(&first), card, "{option} {path:?}");
        }
    }
    assert_eq!(printed(&[]), printed(&["help"]));
}

/// `--help TOPIC` still prints the card of each top command TOPIC, the
/// same card `TOPIC help` prints, and the topics options and exit-status.
///
/// References:
/// - ADR-1407 D2, "What stays" and "Topics that are not commands".
#[test]
fn help_topic_still_prints_each_topic() {
    let printed = |args: &[&str]| {
        let o = home::command(BIN).args(args).output().unwrap();
        assert_eq!(status(&o), 0, "{args:?}: {}", stderr(&o));
        stdout(&o)
    };
    for c in vtium_config_core::help::Command::ALL {
        let topic = printed(&["--help", c.name()]);
        assert!(
            topic.starts_with(&format!("vtium-config {}\n", c.name())),
            "{topic}"
        );
        assert_eq!(topic, printed(&[c.name(), "help"]), "{}", c.name());
    }
    let options = printed(&["--help", "options"]);
    assert!(options.contains("--configdir DIR"), "{options}");
    assert_eq!(options, printed(&["help", "options"]));
    let statuses = printed(&["--help", "exit-status"]);
    assert!(statuses.contains("\n  2      "), "{statuses}");
    assert_eq!(statuses, printed(&["help", "exit-status"]));
}

/// The parser, started as the tool starts it, sets no-new-privileges and
/// its limits before it reads anything.
#[test]
fn the_parser_runs_without_new_privileges_and_within_its_limits() {
    let mut child = home::command(BIN)
        .arg("--parse")
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // The parser reads its request only once every limit is set, so the
    // limits are read when a byte of it has left the pipe, unless the
    // parser ended first.
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(&[0]).unwrap();
    let read = loop {
        if rustix::io::ioctl_fionread(&stdin).unwrap() == 0 {
            break true;
        }
        if child.try_wait().unwrap().is_some() {
            break false;
        }
        std::thread::yield_now();
    };
    let proc_status =
        fs::read_to_string(format!("/proc/{}/status", child.id())).unwrap_or_default();
    let limits = fs::read_to_string(format!("/proc/{}/limits", child.id())).unwrap_or_default();
    drop(stdin);
    let mut err = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut err)
        .unwrap();
    let _ = child.stdout.take().unwrap().read_to_end(&mut Vec::new());
    assert!(!child.wait().unwrap().success());
    assert!(read, "the parser never read its request");
    assert!(
        proc_status
            .lines()
            .any(|l| l.split_whitespace().eq(["NoNewPrivs:", "1"])),
        "NoNewPrivs not set"
    );
    let limit = |name: &str| {
        limits
            .lines()
            .find(|l| l.starts_with(name))
            .map(|l| {
                l[name.len()..]
                    .split_whitespace()
                    .take(2)
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default()
    };
    // qemu-user does not pass RLIMIT_AS on to the kernel, since it would
    // limit qemu itself, so under make arm-test the parser shows no limit
    // there (tools/arm/README.md), and this one check skips and says so.
    match std::env::var_os("VTIUM_QEMU_USER") {
        Some(qemu) if limit("Max address space") == "unlimited unlimited" => eprintln!(
            "skipped: {} does not pass RLIMIT_AS on to the kernel",
            qemu.to_string_lossy()
        ),
        _ => assert_eq!(limit("Max address space"), "536870912 536870912"),
    }
    assert_eq!(limit("Max cpu time"), "30 30");
    assert_eq!(limit("Max processes"), "0 0");
    assert_eq!(limit("Max file size"), "0 0");
    // an empty request is refused, not parsed
    assert!(err.contains("malformed parse request"), "{err}");
    let _ = std::io::stdout().flush();
}

// ADR-1200 (#145): the prerendered store is gone, and with it the commands
// that built, listed, verified and removed its sets. Each is now an unknown
// command, a usage error. `install` is the flow's own since ADR-1403 D8.
#[test]
fn the_store_commands_are_gone() {
    for command in ["create", "list", "verify", "remove"] {
        let o = home::command(BIN).arg(command).output().unwrap();
        assert_eq!(status(&o), 2, "{command}: {}", stderr(&o));
        assert!(
            stderr(&o).contains(&help_words::not_a_command(command, "vtium-config")),
            "{command}: {}",
            stderr(&o)
        );
    }
}

/// A word that names no command reads the same whether it comes first or
/// after `help`: one sentence that names the word, the commands of
/// vtium-config in the root card's order, and the line that names the
/// root card. Under `library`, the sentence names `vtium-config library`.
#[test]
fn a_word_that_names_no_command_reads_the_same_with_and_without_help() {
    let root: Vec<&str> = vtium_config_core::help::card::groups()
        .into_iter()
        .flat_map(|(_, nodes)| nodes.into_iter().map(|n| n.word))
        .collect();
    let want = format!(
        "{}\n{}\nTry vtium-config help.\n",
        words::says(&help_words::not_a_command("bogus", "vtium-config")),
        help_words::commands_of("vtium-config", &root.join(", "))
    );
    for args in [&["bogus"][..], &["help", "bogus"], &["--help", "bogus"]] {
        let o = home::command(BIN).args(args).output().unwrap();
        assert_eq!(status(&o), 2, "{args:?}");
        assert_eq!(stderr(&o), want, "{args:?}");
        assert!(o.stdout.is_empty(), "{args:?}");
    }
    let o = home::command(BIN)
        .args(["help", "library", "bogus"])
        .output()
        .unwrap();
    assert_eq!(status(&o), 2);
    assert!(
        stderr(&o).starts_with(&words::says(&help_words::not_a_command(
            "bogus",
            "vtium-config library"
        ))),
        "{}",
        stderr(&o)
    );
}

/// What `vtium-config` run as root refuses: every option that names a path
/// or a program, and the step that releases signals and runs another
/// program, so `sudo vtium-config` reaches only the system's files.
#[test]
fn as_root_every_path_and_program_option_is_refused() {
    use std::ffi::OsString;
    use vtium_config::cli::root_refusal;
    let args = |w: &[&str]| w.iter().map(OsString::from).collect::<Vec<_>>();
    let flagged: Vec<&str> = vtium_config::cli::VALUE_OPTIONS
        .iter()
        .filter(|o| o.path)
        .map(|o| o.name)
        .collect();
    assert!(flagged.len() >= 8, "{flagged:?}");
    for option in flagged {
        let why = root_refusal(0, &args(&[option, "/tmp/x", "apply", "/tmp/d"]))
            .unwrap_or_else(|| panic!("{option} is refused as root"));
        assert_eq!(why, words::option_as_root(option));
        let glued = format!("{option}=/tmp/x");
        assert!(
            root_refusal(0, &args(&[&glued, "apply", "/tmp/d"])).is_some(),
            "{glued}"
        );
        assert_eq!(
            root_refusal(1000, &args(&[option, "/tmp/x", "apply", "/tmp/d"])),
            None
        );
    }
    let unblock = vtium_config_tui::port::signals::UNBLOCK_ARG;
    assert_eq!(
        root_refusal(0, &args(&[unblock, "/bin/sh"])),
        Some(words::internal_step_as_root(unblock))
    );
    assert_eq!(root_refusal(1000, &args(&[unblock, "/bin/sh"])), None);
    // the one command sudo runs, and the other commands, pass
    assert_eq!(root_refusal(0, &args(&["apply", "/home/me/d"])), None);
    assert_eq!(
        root_refusal(0, &args(&["--no-banner", "look", "use", "big"])),
        None
    );
}

/// ADR-1201 D5: the TUI runs as the user from start to end and never as
/// root; as root it does not open, and says how to run it.
#[test]
fn as_root_the_tui_does_not_open() {
    use std::ffi::OsString;
    use vtium_config::cli::root_refusal;
    let args = |w: &[&str]| w.iter().map(OsString::from).collect::<Vec<_>>();
    for given in [&["tui"][..], &["--no-banner", "tui"], &["new-frit"]] {
        let why = root_refusal(0, &args(given)).expect("refused as root");
        assert_eq!(why, words::TUI_NOT_AS_ROOT);
        assert_eq!(root_refusal(1000, &args(given)), None);
    }
    assert_eq!(root_refusal(0, &args(&["--version"])), None);
    // with no command, vtium-config prints its help, which root may read
    for given in [&[][..], &[""], &["--", ""]] {
        assert_eq!(root_refusal(0, &args(given)), None, "{given:?}");
    }
}

/// As root, the commands that read a file the user names, or that start
/// the glyph helper, which refuses root, are refused: `sudo vtium-config`
/// reads and writes only the system's files, and never prints a file root
/// read for the user.
#[test]
fn as_root_the_commands_that_run_as_the_user_are_refused() {
    use std::ffi::OsString;
    use vtium_config::cli::root_refusal;
    let args = |w: &[&str]| w.iter().map(OsString::from).collect::<Vec<_>>();
    for (given, says) in [
        (&["check", "/etc/shadow"][..], "check"),
        (&["fonts"], "fonts"),
        (&["preview", "unifont"], "preview"),
        (&["new-frit", "--from", "/etc/shadow"], "new-frit --from"),
        (
            &["new-frit", "--name", "x", "--from=/etc/shadow"],
            "new-frit --from",
        ),
    ] {
        let why = root_refusal(0, &args(given)).unwrap_or_else(|| panic!("{given:?}"));
        assert_eq!(why, words::command_as_root(says));
        assert_eq!(root_refusal(1000, &args(given)), None, "{given:?}");
    }
    // the commands that change the system's files from text they build
    // themselves still run as root
    for given in [
        &["set", "font-size", "12"][..],
        &["new-frit", "kbd:lat0-16", "--name", "lat"],
        &["remove-frit", "old"],
    ] {
        assert_eq!(root_refusal(0, &args(given)), None, "{given:?}");
    }
}

/// Runs the binary as root in an unprivileged user namespace, where its
/// effective uid is 0, with `args`; `None` where the machine has user
/// namespaces off.
fn as_namespace_root(args: &[&str]) -> Option<Output> {
    as_namespace_root_with(args, &[])
}

/// As [`as_namespace_root`], with the variables `envs` set besides the
/// test's own environment.
fn as_namespace_root_with(args: &[&str], envs: &[(&str, &str)]) -> Option<Output> {
    let probe = Command::new("unshare").args(["-r", "true"]).output().ok()?;
    if !probe.status.success() {
        eprintln!(
            "SKIPPED: unshare -r cannot make a user namespace here: {}",
            stderr(&probe)
        );
        return None;
    }
    Some(
        home::command("unshare")
            .arg("-r")
            .arg(BIN)
            .args(args)
            .envs(envs.iter().copied())
            .stdin(Stdio::null())
            .output()
            .expect("unshare runs"),
    )
}

#[test]
fn the_binary_run_as_root_refuses_paths_programs_and_the_tui() {
    for (args, says) in [
        (
            &["--configdir", "/tmp/x", "apply", "/tmp/d"][..],
            words::option_as_root("--configdir"),
        ),
        (
            &["--vtium", "/bin/true", "apply", "/tmp/d"],
            words::option_as_root("--vtium"),
        ),
        (
            &["--run-with-signals", "/bin/sh"],
            words::internal_step_as_root("--run-with-signals"),
        ),
        (&["tui"], words::TUI_NOT_AS_ROOT.to_owned()),
        (&["new-frit"], words::TUI_NOT_AS_ROOT.to_owned()),
        (&["check", "/etc/shadow"], words::command_as_root("check")),
        (
            &["new-frit", "--from", "/etc/shadow"],
            words::command_as_root("new-frit --from"),
        ),
    ] {
        let Some(o) = as_namespace_root(args) else {
            return;
        };
        assert_eq!(status(&o), 2, "{args:?}: {}", stderr(&o));
        assert_eq!(stderr(&o), format!("{}\n", words::says(&says)), "{args:?}");
    }
    // and takes the one command sudo runs, failing on the draft alone
    let Some(o) = as_namespace_root(&["apply", "/nonexistent-draft"]) else {
        return;
    };
    assert_eq!(status(&o), 1, "{}", stderr(&o));
    assert!(stderr(&o).contains("/nonexistent-draft"), "{}", stderr(&o));
}

/// doas with `keepenv` keeps a `SUDO_UID` the user set beside the
/// `DOAS_USER` doas sets; apply run as root refuses the draft then, since
/// either could name a user who did not run it.
#[test]
fn the_binary_run_as_root_refuses_more_than_one_tools_user() {
    let draft = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-two-users-draft");
    let _ = fs::remove_dir_all(&draft);
    fs::create_dir_all(&draft).unwrap();
    fs::write(draft.join("MANIFEST"), "").unwrap();
    let dir = draft.to_str().unwrap();
    let Some(o) = as_namespace_root_with(
        &["apply", dir],
        &[("SUDO_UID", "4242"), ("DOAS_USER", "root")],
    ) else {
        return;
    };
    assert_eq!(status(&o), 1, "{}", stderr(&o));
    assert!(
        stderr(&o).contains("SUDO_UID") && stderr(&o).contains("DOAS_USER"),
        "{}",
        stderr(&o)
    );
    assert!(
        stderr(&o).contains(vtium_config_core::apply::words::NOTHING_INSTALLED),
        "{}",
        stderr(&o)
    );
    // with one tool's variable alone, the same draft applies, writing nothing
    let Some(o) = as_namespace_root_with(&["apply", dir], &[("DOAS_USER", "root")]) else {
        return;
    };
    assert_eq!(status(&o), 0, "{}", stderr(&o));
}

/// A test that forgets to give the binary a home of its own, as this one
/// does on purpose, is refused before anything is read or written: under
/// cargo, vtium-config refuses the real user's store, so the real user's
/// drafts are never a test's.
#[test]
fn a_test_that_forgets_its_home_is_refused_loudly() {
    let euid = rustix::process::geteuid().as_raw();
    let Some(home) = vtium_config::store::home_of(euid) else {
        return;
    };
    let config = home.join(".config/vtium");
    let before = std::fs::read_dir(&config).map(|d| d.count()).ok();
    let o = Command::new(BIN)
        .arg("flow")
        .env("HOME", &home)
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("XDG_STATE_HOME")
        .output()
        .unwrap();
    assert_eq!(status(&o), 5, "{}", stderr(&o));
    assert!(
        stderr(&o).contains("refuses the real user's store"),
        "{}",
        stderr(&o)
    );
    let after = std::fs::read_dir(&config).map(|d| d.count()).ok();
    assert_eq!(before, after, "nothing was made under {}", config.display());
}
