//! The words of each program vtium-config and its TUI start. Every place
//! that starts a program passes its words through [`argv`] or
//! [`program`] first: the root step's `vtium console` and `systemctl`,
//! sudo and the commands it runs, `vtium check-config`, the font helper,
//! the programs a report reads, and the launcher that releases the TUI's
//! signals.
//!
//! In the shipped build both return the words as they are. In a test
//! build, which `cfg(test)` or the `test-hooks` feature marks and which
//! the integration tests' build of the binary is too, a program that acts
//! on the machine never comes from the host. Such a program is sudo,
//! pkexec, doas, su, run0, systemctl, vtium or vtium-config, named as the
//! first word of the command, as the program a route such as sudo runs,
//! or as a path anywhere in the command. When its word is a bare name,
//! which the host's PATH would find, or a path into one of the system's
//! program folders, such as `/usr/bin/systemctl`, the test build takes
//! the stand-in of that name from the folder `VTIUM_CONFIG_STAND_INS` names, and
//! fails closed with an error when there is none. A path elsewhere, such
//! as a test's own stand-in or the console this workspace builds, runs as
//! it is. So a test that forgets a stand-in gets an error, never a polkit
//! prompt on the desktop of the person who runs the tests. A person who
//! runs such a build by hand, as the vtium-config that `cargo test` leaves
//! in the target folder, gets the same error after each change, since the
//! check runs the host's vtium; the error says which build runs it.
//!
//! References:
//! - ADR-1515: code that only tests name stays out of the shipped build.

use std::ffi::{OsStr, OsString};

/// The variable that names the folder of a test's stand-ins, which a test
/// build runs in place of the host's programs that act on the machine.
#[cfg(any(test, feature = "test-hooks"))]
pub const STAND_INS: &str = "VTIUM_CONFIG_STAND_INS"; // not on screen: a variable only test builds read

/// The words to start for the command `argv`: in the shipped build
/// `argv` itself, and in a test build `argv` with each program that acts
/// on the machine taken from the tests' stand-ins, or an error where one
/// would come from the host.
pub fn argv(argv: &[OsString]) -> std::io::Result<Vec<OsString>> {
    #[cfg(any(test, feature = "test-hooks"))]
    {
        let stand_ins = std::env::var_os(STAND_INS).map(std::path::PathBuf::from);
        guard::argv(argv, stand_ins.as_deref())
    }
    #[cfg(not(any(test, feature = "test-hooks")))]
    {
        Ok(argv.to_vec())
    }
}

/// The program to start for `program`, the first word of a command whose
/// arguments name no program, as [`argv`] gives it.
pub fn program(program: &OsStr) -> std::io::Result<OsString> {
    // argv gives one word for each word it is given
    Ok(argv(&[program.to_owned()])?
        .into_iter()
        .next()
        .unwrap_or_default())
}

#[cfg(any(test, feature = "test-hooks"))]
mod guard {
    use std::ffi::{OsStr, OsString};
    use std::path::Path;

    /// The programs that act on the machine, by file name.
    const ACTS: [&str; 8] = [
        "sudo",
        "pkexec",
        "doas",
        "su",
        "run0",
        "systemctl",
        "vtium",
        "vtium-config",
    ];

    /// The routes, programs that run the command after them as root.
    const ROUTES: [&str; 5] = ["sudo", "pkexec", "doas", "su", "run0"];

    /// The system's program folders, where the host's own programs are.
    const SYSTEM: [&str; 11] = [
        "/usr/",
        "/bin/",
        "/sbin/",
        "/lib/",
        "/lib64/",
        "/opt/",
        "/etc/",
        "/snap/",
        "/nix/",
        "/run/wrappers/",
        "/run/current-system/",
    ];

    fn name(word: &OsStr) -> Option<&str> {
        Path::new(word).file_name()?.to_str()
    }

    fn is_path(word: &OsStr) -> bool {
        word.as_encoded_bytes().contains(&b'/')
    }

    /// Whether `path` names a file in the system's program folders,
    /// through any link.
    fn in_system(path: &Path) -> bool {
        let real = std::fs::canonicalize(path)
            .unwrap_or_else(|_| std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf()));
        SYSTEM
            .iter()
            .any(|dir| real.starts_with(dir) || path.starts_with(dir))
    }

    /// `word` as a test build runs it, with the stand-ins in `stand_ins`.
    fn stand_in(word: &OsString, stand_ins: Option<&Path>) -> std::io::Result<OsString> {
        let Some(name) = name(word).filter(|n| ACTS.contains(n)) else {
            return Ok(word.clone());
        };
        if is_path(word) && !in_system(Path::new(word)) {
            return Ok(word.clone());
        }
        if let Some(dir) = stand_ins {
            let own = dir.join(name);
            if own.is_file() {
                return Ok(own.into_os_string());
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            format!(
                "a test build never runs the host's {}; give the test a stand-in, or put one named {name} in the folder {} names. cargo test builds vtium-config as a test build, and cargo build -p vtium-config builds one that runs it.",
                word.to_string_lossy(),
                super::STAND_INS
            ),
        ))
    }

    /// [`super::argv`] with the stand-ins in `stand_ins`.
    pub fn argv(argv: &[OsString], stand_ins: Option<&Path>) -> std::io::Result<Vec<OsString>> {
        let mut out = Vec::with_capacity(argv.len());
        // whether the next word is the program a command or a route runs
        let mut program = true;
        let mut after_route = false;
        for word in argv {
            if program && after_route && word.as_encoded_bytes().starts_with(b"-") {
                // an option of the route, such as sudo's -n
                out.push(word.clone());
                continue;
            }
            if program || is_path(word) {
                out.push(stand_in(word, stand_ins)?);
            } else {
                out.push(word.clone());
            }
            if program {
                after_route = name(word).is_some_and(|n| ROUTES.contains(&n));
                program = after_route;
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::*;

    fn words(w: &[&str]) -> Vec<OsString> {
        w.iter().map(OsString::from).collect()
    }

    /// A folder of the test's own with stand-ins for sudo and systemctl.
    fn stand_ins(test: &str) -> crate::scratch::Scratch {
        let dir = crate::scratch::Scratch::new(test);
        for name in ["sudo", "systemctl"] {
            std::fs::write(dir.join(name), "#!/bin/sh\nexit 0\n").unwrap();
        }
        dir
    }

    /// Without stand-ins, a command that would start one of the host's
    /// programs that act on the machine fails before it starts: by a bare
    /// name, by its path in the system's folders, as what sudo runs, and
    /// as a path among the arguments.
    #[test]
    fn a_test_build_refuses_each_host_program_that_acts_on_the_machine() {
        for argv in [
            &["systemctl", "--version"][..],
            &["/usr/bin/systemctl", "--version"],
            &["/bin/systemctl", "--version"],
            &["sudo", "-n", "true"],
            &["/usr/bin/pkexec", "true"],
            &["doas", "true"],
            &["vtium", "check-config"],
            &["/usr/bin/vtium-config", "apply", "DIR"],
            &["/tmp/own/sudo", "-n", "systemctl", "start", "vtium@tty12"],
            &[
                "/tmp/own/sudo",
                "/usr/bin/systemctl",
                "start",
                "vtium@tty12",
            ],
            &["/tmp/own/sudo", "-n", "vtium", "console", "enable"],
            &[
                "/tmp/own/launcher",
                "--run-with-signals",
                "/usr/bin/sudo",
                "-n",
            ],
        ] {
            let e = guard::argv(&words(argv), None).expect_err(&format!("{argv:?} ran"));
            assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied, "{argv:?}");
        }
    }

    /// The tests' own programs, and what acts on nothing, run as they are.
    #[test]
    fn a_test_build_runs_a_test_s_own_programs_as_they_are() {
        for argv in [
            &[
                "/tmp/own/sudo",
                "-n",
                "/tmp/own/vtium-config",
                "apply",
                "DIR",
            ][..],
            &["/tmp/own/vtium", "check-config", "--without-frit", "vtium"],
            &["sh", "-c", "vi \"$1\"", "sh", "/tmp/copy"],
            &["/tmp/own/vtium", "console", "status"],
            &[
                "/tmp/own/sudo",
                "/tmp/own/systemctl",
                "restart",
                "vtium@tty2",
            ],
        ] {
            assert_eq!(
                guard::argv(&words(argv), None).unwrap(),
                words(argv),
                "{argv:?}"
            );
        }
    }

    /// With stand-ins named, a host program that acts on the machine
    /// becomes the stand-in of its name, and one with no stand-in still
    /// fails.
    #[test]
    fn a_test_build_takes_the_stand_in_of_the_host_program_s_name() {
        let dir = stand_ins("host-stand-ins");
        let sudo = dir.join("sudo").into_os_string();
        let systemctl = dir.join("systemctl").into_os_string();
        let own = Some(&*dir as &std::path::Path);
        let mapped = guard::argv(&words(&["sudo", "/usr/bin/systemctl", "restart", "u"]), own);
        let refused = guard::argv(&words(&["sudo", "vtium", "console", "enable"]), own);
        assert_eq!(
            mapped.unwrap(),
            [sudo, systemctl, "restart".into(), "u".into()]
        );
        assert!(refused.is_err());
    }
}
