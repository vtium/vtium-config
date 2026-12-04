//! The step that asks root to preview NEW PATH on the console: `p` in the
//! Flow tab, through the step Save uses.
//!
//! vtium-config writes the draft of the open configuration with the path
//! applied, which asks for a preview
//! ([`vtium_config_core::apply::preview::write`]), among the install
//! bundles, and runs `sudo vtium-config apply DIR` on it, as Save runs it.
//! Root stages the candidate for a running vtium and sends `preview`;
//! vtium always goes back, and `apply` prints how the preview ended,
//! which this step reads back. The loop runs the step with the TUI on
//! screen, sudo with `-n`, and where sudo needs the password it steps
//! aside and runs the step again, so sudo asks on the terminal, as Save
//! does. Run as root, vtium-config runs `vtium-config apply DIR` itself,
//! with no sudo, on a draft in a folder of root's own.
//!
//! References:
//! - ADR-1403 D7, "A complete path can be previewed first": the preview goes through the privileged step, so sudo may ask for a password.
//! - ADR-1401 D12, "A preview is a trial that always goes back".

use std::ffi::OsString;

use vtium_config_core::apply::Runner;
use vtium_config_core::apply::preview::{self, Previewed};
use vtium_config_core::drafts::Session;

use super::words;
use crate::save::privileged::{Before, Sudo, wants_password};

/// What the root step did with a preview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Previewing {
    /// The preview ran and ended as `apply` said.
    Ended(Previewed),
    /// sudo needs the password, which it may not ask for with the TUI on
    /// screen: nothing was previewed, and the step runs again on the
    /// terminal handed back.
    Password,
}

/// Asks root, through `session`'s route, to preview `text`, the
/// configuration `name` with NEW PATH applied. Each command goes to
/// `before` first, exactly as it runs, and runs only once `before` lets
/// it. With [`Sudo::Quiet`], sudo runs with `-n`, and where it says it
/// needs the password the step hands back [`Previewing::Password`]. `Err`
/// says why nothing was previewed.
pub fn ask_root(
    session: &Session<'_>,
    name: &str,
    text: &str,
    sudo: Sudo,
    run: Runner<'_>,
    before: Before<'_>,
) -> Result<Previewing, String> {
    let program = vtium_config_core::places::this_program()
        .unwrap_or_else(|| std::path::PathBuf::from("vtium-config"));
    // as root, `apply DIR` runs as a child all the same, with no sudo, so
    // the TUI goes on drawing while it waits, and keeps its signals
    if rustix::process::geteuid().is_root() {
        let draft = preview::write_root(session, name, text)?;
        let argv = draft.argv(&program);
        before(&vtium_config_core::vts::shown(&argv))?;
        return match run(&argv) {
            Ok((_, said)) => ended(&said),
            Err(e) => Err(e.to_string()),
        };
    }
    let targets = session.paths.targets();
    let draft = preview::write(session, name, text)?;
    let route = vtium_config_core::apply::route(&targets, &session.paths.sudo);
    let mut argv = vtium_config_core::apply::save_argv(&route, &program, &targets, &draft);
    let quiet = sudo == Sudo::Quiet && argv.first() == Some(&session.paths.sudo);
    if quiet {
        argv.insert(1, OsString::from("-n"));
    }
    before(&vtium_config_core::vts::shown(&argv))?;
    match run(&argv) {
        Ok((false, said)) if quiet && wants_password(&said) => Ok(Previewing::Password),
        Ok((_, said)) => ended(&said),
        Err(e) => Err(e.to_string()),
    }
}

/// How the preview that `said`, what the root step printed, ended, or why
/// none ran: the step's own words, or that it said nothing.
fn ended(said: &str) -> Result<Previewing, String> {
    if let Some(end) = Previewed::read(said) {
        return Ok(Previewing::Ended(end));
    }
    match said.trim_end() {
        "" => Err(words::PREVIEW_SAID_NOTHING.to_owned()),
        said => Err(said.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The root step's last preview line is how the preview ended; a step
    // that names none hands back what it said, or that it said nothing.
    #[test]
    fn the_root_step_s_lines_say_how_the_preview_ended() {
        assert_eq!(
            ended("preview wait 3\npreview kept 3\n"),
            Ok(Previewing::Ended(Previewed::Kept(3)))
        );
        assert_eq!(
            ended("vtium-config: refused\nNothing was installed.\n"),
            Err("vtium-config: refused\nNothing was installed.".to_owned())
        );
        assert_eq!(ended(" \n"), Err(words::PREVIEW_SAID_NOTHING.to_owned()));
    }
}
