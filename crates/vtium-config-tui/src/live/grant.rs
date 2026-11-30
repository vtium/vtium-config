//! The step that asks root to let the console try a font that only the
//! draft activates: Use's grant, through the step Save uses.
//!
//! vtium-config writes a draft that asks for the grant
//! ([`vtium_config_core::apply::write_grant_draft`]) among the install
//! bundles, and runs `sudo vtium-config apply DIR` on it, as Save runs it.
//! Root writes the grant into the run directory of the console's VT, which
//! vtium-config names by `XDG_VTNR`, the VT number vtium gives each session
//! it starts. The loop runs the step with the TUI on screen, sudo with
//! `-n`, and where sudo needs the password it steps aside and runs the step
//! again, so sudo asks on the terminal, as Save does. Run as root,
//! vtium-config writes the grant itself.
//!
//! References:
//! - ADR-1205 D4, its note of 2026-11-30: Use asks root for the grant through `sudo vtium-config apply`, naming the console's VT and the one font.
//! - ADR-1403 D8, "Save: the review, then sudo once": the TUI steps aside only for the password.

use std::ffi::OsString;
use std::path::PathBuf;

use vtium_config_core::apply::{Runner, TrialGrant};
use vtium_config_core::drafts::Session;

use super::words;
use crate::save::privileged::{Before, Sudo, wants_password};

/// What root's step did with a grant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Granted {
    /// Root wrote the grant.
    Done,
    /// sudo needs the password, which it may not ask for with the TUI on
    /// screen: nothing was written, and the step runs again on the
    /// terminal handed back.
    Password,
}

/// The console's VT, as the run directory names it, `tty3`, from the
/// value of `XDG_VTNR` that vtium gives the session; `None` where that
/// names no VT.
pub fn tty_of(vtnr: Option<&str>) -> Option<String> {
    let tty = format!("tty{}", vtnr?.trim());
    vtium_settings::grant::valid_tty(&tty).then_some(tty)
}

/// Asks root, through `session`'s route, to let the console of the VT
/// `tty` try `font` with the font files `paths`. Each command goes to
/// `before` first, exactly as it runs, and runs only once `before` lets
/// it. With [`Sudo::Quiet`], sudo runs with `-n`, and where it says it
/// needs the password the step hands back [`Granted::Password`]. `Err`
/// says why root wrote no grant.
pub fn ask_root(
    session: &Session<'_>,
    grant: &TrialGrant,
    sudo: Sudo,
    run: Runner<'_>,
    before: Before<'_>,
) -> Result<Granted, String> {
    let targets = session.paths.targets();
    if rustix::process::geteuid().is_root() {
        let mut out = Vec::new();
        before(&words::granting_as_root(&grant.font))?;
        return vtium_config_core::apply::grant_now(grant, &targets, &mut out)
            .map(|()| Granted::Done);
    }
    let bundles = session.store.bundles();
    let draft = vtium_config_core::apply::write_grant_draft(&bundles, grant)
        .map_err(|e| format!("{}: {e}", bundles.display()))?;
    let program =
        vtium_config_core::places::this_program().unwrap_or_else(|| PathBuf::from("vtium-config"));
    let route = vtium_config_core::apply::route(&targets, &session.paths.sudo);
    let mut argv = vtium_config_core::apply::save_argv(&route, &program, &targets, &draft);
    let quiet = sudo == Sudo::Quiet && argv.first() == Some(&session.paths.sudo);
    if quiet {
        argv.insert(1, OsString::from("-n"));
    }
    before(&vtium_config_core::vts::shown(&argv))?;
    match run(&argv) {
        Ok((true, _)) => Ok(Granted::Done),
        Ok((false, said)) if quiet && wants_password(&said) => Ok(Granted::Password),
        Ok((false, said)) if said.trim().is_empty() => Err(words::ROOT_SAID_NOTHING.to_owned()),
        Ok((false, said)) => Err(said.trim_end().to_owned()),
        Err(e) => Err(e.to_string()),
    }
}
