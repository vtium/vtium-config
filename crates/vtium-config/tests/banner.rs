//! The banner through the binary, at a pty: `--help about` draws it when stdin
//! and stdout are the terminal and prints plain text to a pipe, and no
//! other command prints it. Which plan a terminal gets is tested in
//! `banner.rs`.

#[path = "common/home.rs"]
mod home;

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::OwnedFd;
use std::process::{Command, Stdio};
use std::thread::JoinHandle;

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::{Mode, OFlags};
use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{Action, LocalModes, Winsize, tcflow, tcgetattr, tcsetwinsize};
use vtium_config_core::help::words as help_words;

const BIN: &str = env!("CARGO_BIN_EXE_vtium-config");

/// The kicker, which only the banner prints.
const KICKER: &str = "v  t  i  u  m";

/// The CPU time, in clock ticks, past which [`run`] gives up on a child
/// that keeps running without ending: 20 s at Linux's 100 ticks a second,
/// thousands of times what printing a help page takes.
const CPU_BUDGET: u64 = 2000;

/// How far a process has got, from `/proc/<pid>/stat`.
struct Progress {
    /// Whether it is running, waiting for the CPU, or waiting for the disk.
    waits: bool,
    /// The CPU time it has used, in user and kernel mode, in clock ticks.
    cpu: u64,
}

/// How far the process `pid` has got, or `None` once its `/proc` entry
/// cannot be read.
fn progress(pid: u32) -> Option<Progress> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // The command name in parentheses may hold spaces, so the fields are
    // counted after its closing parenthesis: the state is the third field
    // of the line, and the user and kernel times the 14th and 15th.
    let mut fields = stat.get(stat.rfind(')')? + 1..)?.split_whitespace();
    let state = fields.next()?;
    let mut ticks = fields.skip(10).take(2).map(|f| f.parse::<u64>().ok());
    let cpu = ticks.next()?? + ticks.next()??;
    Some(Progress {
        waits: matches!(state, "R" | "D"),
        cpu,
    })
}

/// What a child that did not end was doing, for the failure's message:
/// its state and the kernel function it sleeps in, the program it runs,
/// its own children, and every process that holds the pty's slave `pts`.
fn stuck(child: &std::process::Child, pts: &str) -> String {
    let pid = child.id();
    let proc = |what: &str| std::fs::read_to_string(format!("/proc/{pid}/{what}"));
    let state = proc("stat")
        .ok()
        .and_then(|s| Some(s.get(s.rfind(')')? + 2..)?.chars().next()?.to_string()))
        .unwrap_or_else(|| "gone".into());
    let wchan = proc("wchan").unwrap_or_default();
    let exe = std::fs::read_link(format!("/proc/{pid}/exe"))
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let children = proc(&format!("task/{pid}/children")).unwrap_or_default();
    let mut holders = Vec::new();
    for entry in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
        let Ok(fds) = std::fs::read_dir(entry.path().join("fd")) else {
            continue;
        };
        let holds = fds
            .flatten()
            .any(|fd| std::fs::read_link(fd.path()).is_ok_and(|l| l.as_os_str() == pts));
        if holds {
            let comm = std::fs::read_to_string(entry.path().join("comm")).unwrap_or_default();
            holders.push(format!("{} {}", entry.file_name().display(), comm.trim()));
        }
    }
    format!(
        "pid {pid} state {state} wchan {wchan:?} exe {exe:?} children [{}]; {pts} held by {holders:?}",
        children.trim(),
    )
}

/// Reads `pipe` to its end on a thread of its own, so that a child writing
/// to it never waits for the test to read.
fn drain(mut pipe: impl Read + Send + 'static) -> JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        pipe.read_to_end(&mut bytes).expect("read the child's pipe");
        bytes
    })
}

/// What `vtium-config ARGS` wrote to an 80-column pty and to its stdout,
/// and its exit status, with stdin the pty and stdout the pty or a pipe.
fn run(args: &[&str], stdout_is_pty: bool) -> (String, String, Option<i32>) {
    run_on(args, stdout_is_pty, (80, 24), &[])
}

/// With an environment, give the child a controlling pty that answers
/// XTVERSION, DECRQM, and DA1 as vtium does. A key stops the first animated page.
fn run_on(
    args: &[&str],
    stdout_is_pty: bool,
    size: (u16, u16),
    env: &[(&str, &str)],
) -> (String, String, Option<i32>) {
    run_with_modes(args, stdout_is_pty, size, env, MAIN, Pause::None)
}

const MAIN: &[u8] = b"\x1b[?1049;2$y\x1b[?25;1$y";

#[derive(PartialEq)]
enum Pause {
    None,
    TerminateDuringProbe,
    TerminateDuringFrame,
    ResumeAfterFrame,
}

#[expect(
    clippy::disallowed_methods,
    reason = "Bound the wait for a change to the pty mode."
)]
fn wait_for_input_mode(
    master: &impl std::os::fd::AsFd,
    child: &mut std::process::Child,
    canonical: bool,
) {
    let start = std::time::Instant::now();
    while tcgetattr(master)
        .unwrap()
        .local_modes
        .contains(LocalModes::ICANON)
        != canonical
    {
        if start.elapsed().as_secs() >= 5 {
            let _ = child.kill();
            let _ = child.wait();
            panic!("the terminal did not reach the requested input mode");
        }
        std::thread::yield_now();
    }
}

fn terminate_while_paused(child: &mut std::process::Child) {
    use rustix::process::{Pid, PidfdFlags, Signal, kill_process, pidfd_open};
    let pid = Pid::from_raw(child.id() as i32).unwrap();
    let fd = pidfd_open(pid, PidfdFlags::empty()).unwrap();
    kill_process(pid, Signal::TERM).unwrap();
    let mut exits = [PollFd::new(&fd, PollFlags::IN)];
    let limit = Timespec {
        tv_sec: 5,
        tv_nsec: 0,
    };
    if poll(&mut exits, Some(&limit)).unwrap() == 0 {
        let _ = child.kill();
        let _ = child.wait();
        panic!("a paused output queue blocks SIGTERM");
    }
    use std::os::unix::process::ExitStatusExt;
    assert_eq!(child.wait().unwrap().signal(), Some(Signal::TERM.as_raw()));
}

fn run_with_modes(
    args: &[&str],
    stdout_is_pty: bool,
    (cols, rows): (u16, u16),
    env: &[(&str, &str)],
    modes: &[u8],
    pause: Pause,
) -> (String, String, Option<i32>) {
    let master =
        openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC).expect("openpt");
    grantpt(&master).expect("grantpt");
    unlockpt(&master).expect("unlockpt");
    let name = ptsname(&master, Vec::new()).expect("ptsname");
    let pts = name.to_string_lossy().into_owned();
    let slave: OwnedFd = rustix::fs::open(
        name.as_c_str(),
        OFlags::RDWR | OFlags::NOCTTY | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .expect("open the pty's slave");
    let size = Winsize {
        ws_row: rows,
        ws_col: cols,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    tcsetwinsize(&slave, size).expect("set the pty's size");
    let before = tcgetattr(&master).unwrap();
    if pause == Pause::TerminateDuringProbe {
        tcflow(&slave, Action::OOff).unwrap();
    }
    let stdout = if stdout_is_pty {
        Stdio::from(slave.try_clone().expect("dup"))
    } else {
        Stdio::piped()
    };
    // Give the child the test home and only the variables chosen here.
    let mut command = if env.is_empty() {
        Command::new(BIN)
    } else {
        let mut c = Command::new("setsid");
        c.args(["--ctty", BIN]);
        c
    };
    let mut child = command
        .args(args)
        .env_clear()
        .envs(home::vars())
        .envs(env.iter().copied())
        .env("TERM", "xterm-256color")
        .env("COLORTERM", "truecolor")
        .env("LC_ALL", "C.UTF-8")
        .stdin(Stdio::from(slave.try_clone().expect("dup")))
        .stdout(stdout)
        .stderr(Stdio::piped())
        .spawn()
        .expect("run vtium-config");
    // With every slave closed but the child's, reading the master ends
    // when the child exits.
    drop(command);
    if pause == Pause::TerminateDuringProbe {
        wait_for_input_mode(&master, &mut child, false);
        terminate_while_paused(&mut child);
    }
    let mut resume = (pause == Pause::ResumeAfterFrame).then_some(slave);
    // The child's stdout and stderr pipes are read while the loop below
    // reads the master. A pipe holds only 8 KiB once this user's pipes
    // pass /proc/sys/fs/pipe-user-pages-soft, which a loaded machine
    // reaches, and the usage is longer than that: left unread, the pipe
    // fills, the child sleeps in its write and never exits.
    let stdout_pipe = child.stdout.take().map(drain);
    let stderr_pipe = child.stderr.take().map(drain);
    let mut screen = Vec::new();
    let mut master = File::from(master);

    let mut answered = env.is_empty();
    let mut stopped = false;
    let mut chunk = [0; 4096];
    // The wait is bounded only so that a command that never ends fails the
    // test instead of hanging it. It counts one-second turns without
    // output, but a busy machine can keep the child off the CPU or the
    // disk for longer than the bound, so a turn counts only when the child
    // also slept through it: it used no CPU time and was not waiting for
    // the CPU or the disk. A child that runs on without ending fails once
    // it has used CPU_BUDGET.
    let mut quiet_turns = 0;
    let mut ran = progress(child.id()).map_or(0, |p| p.cpu);
    loop {
        let mut fds = [PollFd::new(&master, PollFlags::IN)];
        let turn = Timespec {
            tv_sec: 1,
            tv_nsec: 0,
        };
        if poll(&mut fds, Some(&turn)).expect("poll the pty") == 0 {
            let slept = match progress(child.id()) {
                Some(now) => {
                    let slept = !now.waits && now.cpu == ran;
                    ran = now.cpu;
                    slept
                }
                None => true,
            };
            quiet_turns = if slept { quiet_turns + 1 } else { 0 };
            if quiet_turns == 20 || ran > CPU_BUDGET {
                let why = stuck(&child, &pts);
                let _ = child.kill();
                let _ = child.wait();
                panic!(
                    "vtium-config {args:?} did not end: it slept through {quiet_turns} turns in a row and used {ran} ticks of CPU time; it wrote {:?}; {why}",
                    String::from_utf8_lossy(&screen)
                );
            }
            continue;
        }
        quiet_turns = 0;
        match master.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                screen.extend_from_slice(&chunk[..n]);
                if !answered && screen.ends_with(b"\x1b[>q\x1b[c") {
                    master
                        .write_all(b"\x1bP>|vtium(0.1.0)\x1b\\\x1b[?62;22c")
                        .unwrap();
                    answered = true;
                }
                if screen.ends_with(b"\x1b[?1049$p\x1b[?25$p\x1b[c") {
                    master.write_all(modes).unwrap();
                    master.write_all(b"\x1b[?62;22c").unwrap();
                }
                if !env.is_empty() && !stopped && screen.windows(6).any(|w| w == b"\x1b[1;1H") {
                    if pause == Pause::TerminateDuringFrame {
                        terminate_while_paused(&mut child);
                        break;
                    }
                    if let Some(slave) = resume.take() {
                        // Suspend output until the guards restore input.
                        // The next bytes must restore the screen before
                        // the banner can start.
                        tcflow(&slave, Action::OOff).unwrap();
                        wait_for_input_mode(&master, &mut child, true);
                        tcflow(&slave, Action::OOn).unwrap();
                    } else {
                        master.write_all(b"q").unwrap();
                    }
                    stopped = true;
                }
            }
            Err(e) if e.raw_os_error() == Some(rustix::io::Errno::IO.raw_os_error()) => break,
            Err(e) => panic!("read the pty: {e}"),
        }
    }
    let status = child.wait().expect("wait");
    if !env.is_empty() {
        let after = tcgetattr(&master).unwrap();
        assert_eq!(before.local_modes, after.local_modes);
        assert_eq!(before.input_modes, after.input_modes);
        assert_eq!(before.output_modes, after.output_modes);
    }
    let stdout = stdout_pipe.map_or_else(Vec::new, |r| r.join().expect("read stdout"));
    if let Some(r) = stderr_pipe {
        r.join().expect("read stderr");
    }
    (
        String::from_utf8_lossy(&screen).into_owned(),
        String::from_utf8_lossy(&stdout).into_owned(),
        status.code(),
    )
}

#[test]
fn about_draws_the_banner_at_a_terminal() {
    let (screen, _, status) = run(&["--help", "about"], true);
    assert_eq!(status, Some(0), "{screen:?}");
    assert!(screen.contains(KICKER), "{screen:?}");
    assert!(screen.contains("\x1b[38;2;"), "{screen:?}");
    assert!(screen.contains("sets up the vtium console"), "{screen:?}");
    assert!(!screen.contains("Usage:"), "{screen:?}");
}

#[test]
fn about_prints_plain_text_to_a_pipe() {
    let (screen, stdout, status) = run(&["--help", "about"], false);
    assert_eq!(status, Some(0));
    assert_eq!(screen, "");
    assert!(stdout.starts_with("vtium-config "), "{stdout:?}");
    assert!(stdout.contains("sets up the vtium console"), "{stdout:?}");
    assert!(
        !stdout.contains('\x1b') && !stdout.contains(KICKER),
        "{stdout:?}"
    );
}

#[test]
fn help_at_a_terminal_prints_the_root_card_and_no_banner() {
    let (screen, _, status) = run(&["--help"], true);
    assert_eq!(status, Some(0));
    assert!(screen.contains("Usage: vtium-config"), "{screen:?}");
    assert!(!screen.contains(KICKER), "{screen:?}");
    assert!(!screen.contains('\x1b'), "{screen:?}");
    // the root card names about among the topics, and --no-banner is gone.
    assert!(
        screen.contains(vtium_config_core::help::words::THE_REST),
        "{screen:?}"
    );
    assert!(!screen.contains("--no-banner"), "{screen:?}");
}

#[test]
fn bare_command_prints_the_root_card_and_no_banner() {
    for stdout_is_pty in [true, false] {
        let (screen, stdout, status) = run(&[], stdout_is_pty);
        assert_eq!(status, Some(0), "{stdout_is_pty}");
        let shown = if stdout_is_pty { screen } else { stdout };
        assert!(shown.contains("Usage: vtium-config"), "{shown:?}");
        assert!(shown.contains("\n  tui "), "{shown:?}");
        assert!(
            !shown.contains(KICKER) && !shown.contains('\x1b'),
            "{shown:?}"
        );
    }
}

#[test]
fn tui_is_refused_away_from_a_terminal() {
    let (_, stdout, status) = run(&["tui"], false);
    assert_eq!(status, Some(2));
    assert_eq!(stdout, "");
}

#[test]
fn no_banner_is_still_accepted_and_silent() {
    let (screen, _, status) = run(&["--no-banner", "--help"], true);
    assert_eq!(status, Some(0));
    assert!(screen.contains("Usage: vtium-config"), "{screen:?}");
    assert!(!screen.contains(KICKER), "{screen:?}");
}

#[test]
fn help_and_bare_print_the_same_root_card() {
    let (_, bare, _) = run(&[], false);
    let (_, help, _) = run(&["--help"], false);
    assert_eq!(bare, help);
    assert!(help.starts_with("vtium-config\n"), "{help:?}");
}

#[test]
fn help_for_each_command_prints_its_own_text() {
    for command in [
        "flow",
        "install",
        "get",
        "set",
        "new",
        "rule",
        "edit",
        "fonts",
        "check",
        "new-frit",
        "tui",
        "remove-frit",
        "preview",
        "apply",
    ] {
        let (_, stdout, status) = run(&["--help", command], false);
        assert_eq!(status, Some(0), "{command}");
        assert!(
            stdout.starts_with(&format!("vtium-config {command}\n")),
            "{command}: {stdout:?}"
        );
        assert!(
            stdout.contains(&format!("\nUsage: vtium-config {command}")),
            "{command}: {stdout:?}"
        );
        assert!(stdout.contains("\nExample: "), "{command}: {stdout:?}");
        let (_, card, _) = run(&[command, "help"], false);
        assert_eq!(card, stdout, "{command}");
    }
}

#[test]
fn help_on_an_unknown_topic_exits_2_and_lists_the_commands() {
    let master = home::command(BIN)
        .args(["--help", "frobnicate"])
        .output()
        .expect("run vtium-config");
    assert_eq!(master.status.code(), Some(2));
    let err = String::from_utf8_lossy(&master.stderr);
    assert!(
        err.contains(&help_words::not_a_command("frobnicate", "vtium-config")),
        "{err}"
    );
    assert!(err.contains("fonts") && err.contains("library"), "{err}");
    assert!(err.ends_with("Try vtium-config help.\n"), "{err}");
    assert!(master.stdout.is_empty());
}

#[test]
fn no_banner_does_not_stop_help_about() {
    let (screen, _, status) = run(&["--no-banner", "--help", "about"], true);
    assert_eq!(status, Some(0));
    assert!(screen.contains(KICKER), "{screen:?}");
}

#[test]
fn about_restores_the_console_before_printing_the_banner() {
    use vtium_spectrum::{FRAMES, Grid};
    for (size, grid) in [((80, 25), Grid::Compact), ((160, 50), Grid::Large)] {
        let (screen, _, status) = run_on(
            &["--help", "about"],
            true,
            size,
            &[("TERM_PROGRAM", "vtium")],
        );
        assert_eq!(status, Some(0));
        let (_, preview) = screen
            .split_once("\x1b[?1049h")
            .expect("enter the alternate screen");
        let (frame, banner) = preview
            .split_once("\x1b[?1049l")
            .expect("leave the alternate screen");
        // Start at the first tick so each of the four pages gets its
        // full duration. The key should stop the first page.
        let first = String::from_utf8(grid.frame(0, false)).unwrap();
        assert!(frame.contains(&first));
        assert!(frame.matches("\x1b[1;1H").count() < FRAMES);
        assert!(frame.contains("\x1b[?25l"));
        assert!(frame.contains("\x1b[?25h"));
        assert!(!frame.contains("\x1b[?25s"));
        assert!(banner.contains(KICKER));
        assert!(banner.contains("sets up the vtium console"));
        assert!(!screen.contains("\x1b]50;"));
    }
}

#[test]
fn about_skips_motion_outside_the_console_or_when_color_is_disabled() {
    for (size, env, plain) in [
        ((80, 24), vec![("TERM_PROGRAM", "vtium")], false),
        ((79, 25), vec![("TERM_PROGRAM", "vtium")], false),
        ((80, 25), vec![("TERM_PROGRAM", "other")], false),
        (
            (80, 25),
            vec![("TERM_PROGRAM", "vtium"), ("NO_COLOR", "1")],
            true,
        ),
        (
            (80, 25),
            vec![("TERM_PROGRAM", "vtium"), ("NO_COLOR", "")],
            false,
        ),
    ] {
        let (screen, _, status) = run_on(&["help", "about"], true, size, &env);
        assert_eq!(status, Some(0));
        assert_eq!(screen.contains(KICKER), !plain);
        assert!(!screen.contains("\x1b[?1049h"));
        if plain {
            assert!(!screen.contains('\x1b'));
        }
    }
    let (screen, out, status) = run_on(
        &["help", "about"],
        false,
        (160, 50),
        &[("TERM_PROGRAM", "vtium")],
    );
    assert_eq!(status, Some(0));
    assert!(screen.is_empty());
    assert!(!out.contains('\x1b'));
    assert!(out.starts_with("vtium-config "));
}

fn about_with_modes(modes: &[u8], pause: Pause) -> (String, Option<i32>) {
    let (screen, _, status) = run_with_modes(
        &["--help", "about"],
        true,
        (160, 50),
        &[("TERM_PROGRAM", "vtium")],
        modes,
        pause,
    );
    (screen, status)
}

#[test]
fn about_leaves_an_alternate_or_unknown_screen_alone() {
    for modes in [
        b"\x1b[?1049;1$y\x1b[?25;1$y".as_slice(),
        b"\x1b[?25;1$y",
        b"\x1b[?1049;2$y",
        b"\x1b[?1049;2;1$y\x1b[?25;1$y",
        b"\x1b[?1049;0$y\x1b[?25;1$y",
        b"",
    ] {
        let (screen, status) = about_with_modes(modes, Pause::None);
        assert_eq!(status, Some(0));
        assert!(!screen.contains("\x1b[?1049h"));
        assert!(!screen.contains("\x1b[?1049l"));
        assert!(screen.contains(KICKER));
    }
}

#[test]
fn about_preserves_a_hidden_cursor_and_the_saved_mode() {
    let (screen, status) = about_with_modes(b"\x1b[?1049;2$y\x1b[?25;2$y", Pause::None);
    assert_eq!(status, Some(0));
    assert!(screen.contains("\x1b[?1049h"));
    for change in ["?25h", "?25l", "?25s", "?25r"] {
        assert!(!screen.contains(change));
    }
}

#[test]
fn about_restores_input_on_sigterm_with_a_paused_reader() {
    let (screen, status) = about_with_modes(MAIN, Pause::TerminateDuringFrame);
    assert!(screen.contains("\x1b[?1049h"));
    assert_eq!(status, None);
}

#[test]
fn about_restores_input_on_sigterm_before_the_probe_can_write() {
    let (screen, status) = about_with_modes(MAIN, Pause::TerminateDuringProbe);
    assert!(screen.is_empty());
    assert_eq!(status, None);
}

#[test]
fn about_restores_the_screen_when_output_resumes() {
    let (screen, status) = about_with_modes(MAIN, Pause::ResumeAfterFrame);
    assert_eq!(status, Some(0));
    assert_eq!(screen.matches("\x1b[?25h").count(), 1);
    assert_eq!(screen.matches("\x1b[?1049l").count(), 1);
    let (_, banner) = screen.split_once("\x1b[?25h\x1b[?1049l").unwrap();
    assert!(banner.contains(KICKER));
}
