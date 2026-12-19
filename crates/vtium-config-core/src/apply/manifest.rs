//! The draft's files and its manifest: which names a draft may hold, the
//! installed file each one replaces, the draft that a save writes, and the
//! manifest's lines read back, each checked.
//!
//! References:
//! - ADR-1201 D5: the draft a save becomes.
//! - ADR-1403 D8: the manifest line that accepts a vtium.conf with no complete route.

use std::io;
use std::path::{Path, PathBuf};

use vtium_settings::control::Session;

use crate::draft::{Accepts, After, Plan};
use crate::frit::valid_name;
use crate::schemes::install as schemes;

use super::system_font::{local_fonts, valid_font_name};
use super::words;
use super::{Targets, hash};

/// The draft's list of files.
pub const MANIFEST: &str = "MANIFEST";

/// The manifest line's words that accept a vtium.conf that wires no
/// complete route (ADR-1403 D8).
const ACCEPT_NO_ROUTE: &str = "accept\tno-complete-route";

/// The manifest line's words that accept every problem the check reports,
/// after a yes to the one question, or an install with `--force`
/// (ADR-1403 D8, its note of 2026-11-28; the UI spec's every screen rule
/// 19).
const ACCEPT_PROBLEMS: &str = "accept\tproblems";

/// The manifest line's words for Save's no: enable vtium on the VTs the
/// heads name, and start and restart nothing.
const AFTER_ENABLE: &str = "after\tenable";

/// The manifest line's words for Save's yes: enable vtium on the VTs the
/// heads name, then start and restart it.
const AFTER_RESTART: &str = "after\trestart";

/// The most bytes of the manifest.
pub(super) const MANIFEST_MAX: u64 = 64 * 1024;

/// One file of a draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Entry {
    /// A file to write: its name in the draft, and the hash of the
    /// installed file it replaces, `None` for a new file.
    Write { name: String, was: Option<String> },
    /// A frit or a color scheme to remove, by its name in the draft, and
    /// its hash.
    Remove { name: String, was: String },
    /// What the person accepts from the check: a vtium.conf that wires
    /// no complete route, or every problem.
    Accept(Accepts),
    /// What the person chose for the VTs once the files are written.
    After(After),
    /// The VT of the console the person saved from, where the trial of
    /// the install runs when a vtium runs there ([`super::trial`]).
    TrialVt(u16),
    /// The person saved away from the console, as in tmux or over ssh,
    /// where no key of theirs reaches vtium's banner: `apply` installs
    /// with no trial, and leaves the running sessions as they are.
    Away,
    /// The draft is a preview of a path: `apply` tries it on a running
    /// vtium for the session that asked, which `k` keeps it for, and
    /// writes nothing under `/etc` ([`super::preview`]). `None` where the
    /// line names no session.
    Preview(Option<Session>),
}

/// The manifest line's word that makes a draft a preview of a path, which
/// `apply` asks a running vtium to try for 10 s and never installs,
/// followed by the session that asked, its display group and its console.
const PREVIEW: &str = "preview";

/// The manifest line that makes a draft a preview of a path for the
/// session vtium gave `head`, `VTIUM_HEAD`, and `console`,
/// `VTIUM_CONSOLE`: `preview` alone where they name no session.
pub(super) fn preview_line(head: Option<&str>, console: Option<&str>) -> String {
    let session = head
        .zip(console)
        .and_then(|(h, c)| Session::parse(&format!("{h} {c}")));
    match session {
        Some(s) => format!("{PREVIEW}\t{}\t{}\n", s.head, s.console),
        None => format!("{PREVIEW}\n"),
    }
}

/// The manifest line's word that names the VT of the console the person
/// saved from, followed by that VT, as `tty3`.
const TRIAL_VT: &str = "trial";

/// The manifest line that names the VT of the console the person saved
/// from, `vtnr` being the value of `XDG_VTNR` that vtium, or the login,
/// gives each session; `None` where that names no VT.
pub(super) fn trial_vt_line(vtnr: Option<&str>) -> Option<String> {
    let tty = format!("tty{}", vtnr?.trim());
    super::trial::vt_of(&tty).map(|_| format!("{TRIAL_VT}\t{tty}\n"))
}

/// The manifest line that says the person saved away from the console.
const AWAY: &str = "away";

/// Whether vtium-config runs on a console of the running vtium, where a
/// key of the person's reaches vtium's banner: vtium gave the session its
/// console, `VTIUM_CONSOLE`, and, inside tmux, `TMUX`, the tmux client was
/// not attached over ssh, which tmux's `SSH_CONNECTION` names. `var` reads
/// the environment and `tmux` the environment tmux keeps for its session
/// (`tmux show-environment`). tmux or screen on the console is at the
/// console, since vtium reads `k` from its own keyboards whatever runs in
/// the session. Over ssh, or in tmux attached over ssh, it runs away from
/// the console.
///
/// References:
/// - The UI spec's Fonts and looks, decision 2 (docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md): away from the console, Save installs with no trial and leaves the running sessions.
pub fn at_console(
    var: impl Fn(&str) -> Option<String>,
    tmux: impl FnOnce(&str) -> Option<String>,
) -> bool {
    let set = |name: &str| var(name).is_some_and(|v| !v.is_empty());
    set("VTIUM_CONSOLE") && !(set("TMUX") && tmux(SSH_CONNECTION).is_some())
}

/// Whether this vtium-config runs on a console of the running vtium:
/// [`at_console`] with its own environment and tmux's.
pub fn runs_at_console() -> bool {
    at_console(|k| std::env::var(k).ok(), tmux_environment)
}

/// The variable that names an ssh connection, which tmux updates from
/// each client that attaches.
const SSH_CONNECTION: &str = "SSH_CONNECTION";

/// The value tmux keeps for the variable `name` in the environment of the
/// session this program runs in, as `tmux show-environment NAME` prints
/// it; `None` where tmux keeps none, marks it removed, or cannot be run.
fn tmux_environment(name: &str) -> Option<String> {
    let ran = std::process::Command::new("tmux")
        .args(["show-environment", name])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    if !ran.status.success() {
        return None;
    }
    tmux_said(name, &String::from_utf8_lossy(&ran.stdout))
}

/// The value of `name` in `printed`, what `tmux show-environment NAME`
/// printed: `NAME=VALUE` for a variable tmux keeps, `-NAME` for one the
/// last client to attach did not have, which gives `None`, as does an
/// empty value.
pub(super) fn tmux_said(name: &str, printed: &str) -> Option<String> {
    let value = printed
        .lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix('='))?;
    (!value.is_empty()).then(|| value.to_owned())
}

/// The manifest line that says the person saved away from the console,
/// where `at_console` does not hold; `None` on the console.
pub(super) fn away_line(at_console: bool) -> Option<String> {
    (!at_console).then(|| format!("{AWAY}\n"))
}

/// The draft's name for the batch file.
pub(super) const BATCH: &str = "batch.conf";

/// The folder in a draft that holds a font to install as a system font.
pub(super) const SYSTEM_FONT: &str = "system-font";

/// Whether `name` is a name a draft may hold: `vtium.conf`, `batch.conf`,
/// `fonts/NAME.vtfrit` for a frit's name, `palettes/NAME.palette` for a
/// color scheme's name, or `system-font/NAME` for a font file's name.
pub(super) fn known(name: &str) -> bool {
    name == "vtium.conf"
        || name == BATCH
        || name
            .strip_prefix("fonts/")
            .and_then(|n| n.strip_suffix(".vtfrit"))
            .is_some_and(valid_name)
        || schemes::draft_name(name).is_some()
        || system_font_name(name).is_some()
}

/// Whether the draft's file `name` is a file the draft may remove: a frit
/// or a color scheme.
fn removable(name: &str) -> bool {
    name.starts_with("fonts/") || schemes::draft_name(name).is_some()
}

/// The font file's name in the draft's name `system-font/NAME`, when NAME
/// is one a system font may have ([`font_name_refusal`]).
pub(super) fn system_font_name(name: &str) -> Option<&str> {
    name.strip_prefix(SYSTEM_FONT)
        .and_then(|n| n.strip_prefix('/'))
        .filter(|n| valid_font_name(n))
}

/// The installed path the draft's file `name` replaces, or why a frit
/// has none: there is no frits' directory.
pub(super) fn target(targets: &Targets, name: &str) -> Result<PathBuf, String> {
    if name == BATCH {
        return Ok(crate::batch::batch_file(targets));
    }
    if let Some(font) = system_font_name(name) {
        return Ok(local_fonts(targets).join(font));
    }
    if let Some(scheme) = schemes::draft_name(name) {
        return Ok(crate::schemes::file(
            &crate::schemes::folder(targets)?,
            scheme,
        ));
    }
    match name.strip_prefix("fonts/") {
        Some(frit) => targets
            .frits
            .as_ref()
            .map(|dir| dir.join(frit))
            .map_err(Clone::clone),
        None => Ok(targets.configdir.join(name)),
    }
}

/// The draft's name for the installed file `path`, when it is one a draft
/// holds.
fn name_for(targets: &Targets, path: &Path) -> Option<String> {
    if path == crate::batch::batch_file(targets) {
        return Some(BATCH.to_owned());
    }
    if crate::schemes::folder(targets).is_ok_and(|folder| path.parent() == Some(&folder)) {
        return schemes::name_for(path.file_name()?.to_str()?);
    }
    if path.parent() == Some(targets.configdir.as_path()) {
        let name = path.file_name()?.to_str()?;
        return (name == "vtium.conf").then(|| name.to_owned());
    }
    if targets
        .frits
        .as_ref()
        .is_ok_and(|dir| path.parent() == Some(dir.as_path()))
    {
        let name = format!("fonts/{}", path.file_name()?.to_str()?);
        return known(&name).then_some(name);
    }
    None
}

/// Writes `plan` as a new draft under `root`, and returns the draft's
/// directory.
pub fn write_draft(root: &Path, plan: &Plan, targets: &Targets) -> io::Result<PathBuf> {
    write_draft_as(root, plan, targets, false)
}

/// Writes `plan` as a new draft under `root` that asks for a preview of
/// the configuration it holds, and returns the draft's directory: the
/// draft [`write_draft`] writes, with the manifest line `preview` last,
/// which names the session vtium-config runs in.
///
/// References:
/// - ADR-1401 D12, "A preview is a trial that always goes back": the draft with the path applied, staged as a trial's candidate.
pub fn write_preview_draft(root: &Path, plan: &Plan, targets: &Targets) -> io::Result<PathBuf> {
    write_draft_as(root, plan, targets, true)
}

/// [`write_draft`], with the manifest line `preview` last where `preview`
/// holds.
fn write_draft_as(
    root: &Path,
    plan: &Plan,
    targets: &Targets,
    preview: bool,
) -> io::Result<PathBuf> {
    std::fs::create_dir_all(root)?;
    let dir = new_dir(root)?;
    std::fs::create_dir(dir.join("fonts"))?;
    std::fs::create_dir(dir.join(schemes::DRAFT_FOLDER))?;
    let mut manifest = String::new();
    if !plan.system_fonts.is_empty() {
        std::fs::create_dir(dir.join(SYSTEM_FONT))?;
    }
    for font in &plan.system_fonts {
        manifest.push_str(&font.write_into(&dir)?);
    }
    for file in &plan.files {
        let name = name_for(targets, &file.path).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                words::not_in_a_draft(file.path.display()),
            )
        })?;
        std::fs::write(dir.join(&name), &file.new)?;
        let was = file
            .old
            .as_deref()
            .map_or_else(|| "new".to_owned(), |old| hash(old.as_bytes()));
        manifest.push_str(&format!("write\t{name}\t{was}\n"));
    }
    for removal in &plan.removals {
        let name = name_for(targets, &removal.path)
            .filter(|n| removable(n))
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    words::not_removable(removal.path.display()),
                )
            })?;
        let was = hash(&removal.old);
        manifest.push_str(&format!("remove\t{name}\t{was}\n"));
    }
    match plan.accepts {
        Accepts::Nothing => {}
        Accepts::NoRoute => {
            manifest.push_str(ACCEPT_NO_ROUTE);
            manifest.push('\n');
        }
        Accepts::Problems => {
            manifest.push_str(ACCEPT_PROBLEMS);
            manifest.push('\n');
        }
    }
    if let Some(line) = trial_vt_line(std::env::var("XDG_VTNR").ok().as_deref()) {
        manifest.push_str(&line);
    }
    // a preview is a trial the person asked for, so it never runs away
    if !preview && let Some(line) = away_line(!plan.away) {
        manifest.push_str(&line);
    }
    match plan.after {
        After::Caller => {}
        After::Enable => {
            manifest.push_str(AFTER_ENABLE);
            manifest.push('\n');
        }
        After::Restart => {
            manifest.push_str(AFTER_RESTART);
            manifest.push('\n');
        }
    }
    if preview {
        let head = std::env::var("VTIUM_HEAD").ok();
        let console = std::env::var("VTIUM_CONSOLE").ok();
        manifest.push_str(&preview_line(head.as_deref(), console.as_deref()));
    }
    std::fs::write(dir.join(MANIFEST), manifest)?;
    Ok(dir)
}

/// A new directory under `root`, named for the time it was made.
pub(super) fn new_dir(root: &Path) -> io::Result<PathBuf> {
    #[expect(
        clippy::disallowed_methods,
        reason = "a draft's directory is named for the time it was made (ADR-1401 D12)"
    )]
    let now = std::time::SystemTime::now();
    let secs = now
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let pid = std::process::id();
    for n in 0..100u32 {
        let dir = root.join(format!("{secs}-{pid}-{n}"));
        match std::fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        words::NO_FREE_DRAFT_DIRECTORY,
    ))
}

/// The manifest's entries, each line checked.
pub(super) fn entries(text: &str) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let n = n.saturating_add(1);
        let fields: Vec<&str> = line.split('\t').collect();
        let entry = match fields.as_slice() {
            ["accept", "no-complete-route"] => Entry::Accept(Accepts::NoRoute),
            ["accept", "problems"] => Entry::Accept(Accepts::Problems),
            ["after", "enable"] => Entry::After(After::Enable),
            ["after", "restart"] => Entry::After(After::Restart),
            ["write", name, was] if known(name) => Entry::Write {
                name: (*name).to_owned(),
                was: (*was != "new").then(|| (*was).to_owned()),
            },
            [AWAY] => Entry::Away,
            [PREVIEW] => Entry::Preview(None),
            [PREVIEW, head, console] => Entry::Preview(Some(
                Session::parse(&format!("{head} {console}"))
                    .ok_or_else(|| words::bad_manifest_line(MANIFEST, n))?,
            )),
            [TRIAL_VT, tty] => Entry::TrialVt(
                super::trial::vt_of(tty).ok_or_else(|| words::bad_manifest_line(MANIFEST, n))?,
            ),
            ["remove", name, was] if known(name) && removable(name) => Entry::Remove {
                name: (*name).to_owned(),
                was: (*was).to_owned(),
            },
            _ => {
                return Err(words::bad_manifest_line(MANIFEST, n));
            }
        };
        out.push(entry);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // A line of a form the manifest does not take is refused as a manifest
    // `apply` cannot read, as are the `grant` lines that an earlier
    // vtium-config wrote: Use asks vtium through the terminal, with no
    // sudo, and root writes nothing for it.
    //
    // References:
    // - The UI spec's rules on every screen, rule 4 (docs/design-notes/vtium-config/ui-spec/every-screen.md): Use needs no sudo.
    #[test]
    fn a_line_of_no_form_the_manifest_takes_is_refused() {
        for line in [
            "grant\ttrial\ttty3\tproof",
            "grant\tpath\t/usr/share/fonts/a.ttf",
        ] {
            assert_eq!(
                entries(&format!("{line}\n")),
                Err(words::bad_manifest_line(MANIFEST, 1)),
                "{line}"
            );
        }
    }
}
