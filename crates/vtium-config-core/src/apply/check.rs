//! The checks `apply` makes before it writes anything: the console's own
//! `vtium check-config` on copies root made of the draft's files, what that
//! check said as root may say it, the command a person runs for the same
//! verdict, and the check of the batch file against the trust rule.
//!
//! References:
//! - ADR-1403 D3: the console's own check judges vtium.conf before `apply` writes it.
//! - ADR-1403 D8, "What `install` does": the options that make the check's verdict the draft's.
//! - ADR-1205 D4: the trust rule that each resource the batch file activates passes.

use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use crate::draft::Accepts;
use crate::drafts::Verdict;
use crate::places::CONF_MAX;
use crate::schemes::install as schemes;

use super::held::{Scratch, scratch_name};
use super::words;
use super::{CONF_MODE, Staged, Targets};

/// A key's name in a message of the console's check, when it reads as
/// one: lowercase letters, digits and `-`, as vtium.conf's keys are.
fn key_in(message: &str) -> Option<&str> {
    let is_key = |k: &str| {
        (1..=64).contains(&k.len())
            && k.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    let before_eq = message
        .split('=')
        .next()
        .filter(|k| is_key(k) && message.contains('='));
    let quoted = message
        .strip_prefix("unknown key \"") // not on screen: the start of vtium check-config's message, which apply reads
        .and_then(|r| r.split('"').next())
        .filter(|k| is_key(k));
    before_eq.or(quoted)
}

/// What the console's check said of the files `copies` (each the copy's
/// path and the name to give it), as root may say it: each refused line
/// by its file, its line and its key, and no text the file holds, since
/// root read the file for the user.
fn summarize(stderr: &str, copies: &[(PathBuf, &str)]) -> String {
    let mut out = Vec::new();
    for line in stderr.lines() {
        let Some((name, rest)) = copies
            .iter()
            .find_map(|(path, name)| line.strip_prefix(path.to_str()?).map(|rest| (*name, rest)))
        else {
            continue;
        };
        let said = match rest.strip_prefix(':').map(|r| r.split_once(':')) {
            Some(Some((n, message))) if n.bytes().all(|b| b.is_ascii_digit()) && !n.is_empty() => {
                match key_in(message.trim_start()) {
                    Some(key) => words::refused_key(name, n, key),
                    None => words::refused_line(name, n),
                }
            }
            _ => words::refused_file(name),
        };
        if !out.contains(&said) {
            out.push(said);
        }
    }
    if out.is_empty() {
        out.push(words::REFUSED_DRAFT.to_owned());
    }
    out.join("\n")
}

/// The font sets, or the color schemes, a bundle adds, replaces and
/// removes, as `apply` hands them to the console's check: each copy root
/// wrote of a file the bundle writes, and the name of each one the bundle
/// removes.
#[derive(Default)]
struct CheckFiles {
    with: Vec<PathBuf>,
    without: Vec<String>,
}

/// The color schemes a bundle writes and removes in the palette folder:
/// each scheme's file there with the bytes `apply` read and checked, and
/// each file it removes.
#[derive(Clone, Copy)]
pub(super) struct BundleSchemes<'a> {
    pub(super) writes: &'a [(PathBuf, Vec<u8>)],
    pub(super) removals: &'a [PathBuf],
}

impl BundleSchemes<'_> {
    pub(super) fn is_empty(&self) -> bool {
        self.writes.is_empty() && self.removals.is_empty()
    }
}

/// The name of the scheme whose file in the palette folder is `path`.
pub(super) fn scheme_stem(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_owned()
}

/// Runs the console's `vtium check-config` on the vtium.conf `file`, both
/// its parts in one run, against the installed configuration directory
/// `configdir`, or on the built-in configuration when there is no `file`:
/// what its exit status says of the draft, and what it wrote to standard
/// error. The check counts the bundle's font sets `frits` as installed or
/// removed, with one `--with-frit` or `--without-frit` each, and its color
/// schemes `schemes` the same way, with one `--with-palette` for each copy
/// root wrote of a scheme and one `--without-palette` for each removal,
/// and each resource `active` that the bundle's batch file activates with
/// one `--with-active`. So a look that names a font set or a scheme the
/// bundle adds, or a shader it activates, passes. When the check fails,
/// [`summarize`] says that as root may say it.
///
/// References:
/// - ADR-1403 D8, "What `install` does": the check of `apply DIR` passes `--with-frit` and `--without-frit` for the bundle's font sets, and `--with-palette` and `--without-palette` for its color schemes, so its verdict is the draft's.
/// - ADR-1205 D4, "An upgrade activates what the package newly ships": `--with-active` for each resource the bundle activates.
fn check_config(
    vtium: &OsString,
    configdir: &Path,
    frits: &CheckFiles,
    schemes: &CheckFiles,
    active: &[PathBuf],
    file: Option<&Path>,
) -> Result<(Verdict, String), String> {
    let cannot = |e: std::io::Error| format!("{}: {e}", vtium.to_string_lossy());
    let mut command = std::process::Command::new(crate::host::program(vtium).map_err(cannot)?);
    command
        .arg("check-config")
        .arg("--configdir")
        .arg(configdir);
    for copy in &frits.with {
        command.arg("--with-frit").arg(copy);
    }
    for name in &frits.without {
        command.arg("--without-frit").arg(name);
    }
    for copy in &schemes.with {
        command.arg("--with-palette").arg(copy);
    }
    for name in &schemes.without {
        command.arg("--without-palette").arg(name);
    }
    for path in active {
        command.arg("--with-active").arg(path);
    }
    if let Some(file) = file {
        command.arg(file);
    }
    let out = command
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(cannot)?;
    Ok((
        Verdict::of(out.status),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

/// Step 3's run of the console's own `vtium check-config`, as root.
/// The check reads the bundle's vtium.conf, `conf`, from a copy root
/// made. When the bundle holds none, because the draft's vtium.conf is the
/// installed one, the check reads a copy root makes of the installed
/// vtium.conf, as the check of the draft read a copy of that same text. So
/// the verdict is the draft's. It counts
/// the bundle's font sets `frits` as installed and `removals` as removed,
/// each frit read from a copy in a private folder ([`frit_copies`]), and
/// the bundle's color schemes `schemes` the same way, each scheme read from
/// a copy beside the copy of vtium.conf. So the verdict before writing is
/// the verdict at the next start. `Ok` lets
/// the install go on: the check passed, or found only missing fonts, whose
/// warnings go to `out`, or found only the missing complete route that the
/// person accepted, or found problems the person chose to save anyway
/// (`accepts`). `Err` is the refusal, which ends
/// with the command that gives the same verdict when the person runs it
/// on the bundle in `dir`.
///
/// Where a person runs `apply` at a terminal, with its standard input and
/// output both a terminal, a check that finds problems the bundle does not
/// accept asks the one question first, `Install anyway, with 2 problems?
/// [y/N/p/e]`: `p` prints the problems as root may say them, and `e` runs
/// the editor on the check's copy of vtium.conf and checks it again. A yes
/// installs with the problems, and an edit that leaves none installs. `Ok`
/// then holds the vtium.conf the editor left, which the install writes in
/// place of the bundle's. Save and `install` run `apply` with its output
/// read back, so they never meet the question here: they asked it before.
///
/// References:
/// - ADR-1403 D3: the console's own check judges vtium.conf before `apply` writes it.
/// - ADR-1403 D8, "What `install` does": the check of `apply DIR` passes `--with-frit` and `--without-frit` for the bundle's font sets, and `--with-palette` and `--without-palette` for its color schemes, so its verdict is the draft's; the one problem the person may accept.
/// - ADR-1403 D8, its note of 2026-11-28: after Save anyway, every problem the check reports.
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 19: `apply` at a terminal asks the one question.
#[allow(clippy::too_many_arguments)]
pub(super) fn console_check(
    dir: &Path,
    targets: &Targets,
    runtime: &Result<PathBuf, String>,
    (frits, removals): (&[Staged], &[PathBuf]),
    schemes: BundleSchemes<'_>,
    active: &[PathBuf],
    conf: Option<&Staged>,
    accepts: Accepts,
    out: &mut dyn Write,
) -> Result<Option<Vec<u8>>, String> {
    let installed = targets.configdir.join("vtium.conf");
    // the text the check reads as vtium.conf, the mode its copy carries,
    // and the file the person names to get the same verdict. The copy has
    // the mode the file has once the install is done: 0644 for the
    // bundle's vtium.conf, which the install writes with that mode, and the
    // installed file's own mode where the install leaves that file as it
    // is, so a vtium.conf installed by hand with mode 0600 is still warned
    // of. With no vtium.conf installed, the check reads the built-in
    // configuration, as the console does at its next start
    let (text, mode, theirs) = match conf {
        Some(c) => (
            Some(c.bytes.clone().unwrap_or_default()),
            CONF_MODE,
            Some(dir.join("vtium.conf")),
        ),
        None => match installed_conf(&installed)? {
            Some((text, mode)) => (Some(text), mode, Some(installed.clone())),
            None => (None, CONF_MODE, None),
        },
    };
    // the copies of vtium.conf and of the schemes the bundle writes, which
    // the check reads as the files the install writes
    let scratch = (text.is_some() || !schemes.writes.is_empty())
        .then(Scratch::system)
        .transpose()?;
    let file = match (&scratch, &text) {
        (Some(scratch), Some(text)) => Some(
            scratch
                .copy_with("vtium.conf", text, mode)
                .map_err(|e| format!("vtium.conf: {e}"))?, // not on screen: a file's name and the error, which no words surround
        ),
        _ => None,
    };
    let mut check_schemes = CheckFiles {
        with: Vec::new(),
        without: schemes.removals.iter().map(|p| scheme_stem(p)).collect(),
    };
    if let Some(scratch) = &scratch {
        for (target, bytes) in schemes.writes {
            let name = target
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            check_schemes.with.push(scratch.write(name, bytes)?);
        }
    }
    let shown = if conf.is_some() {
        "vtium.conf"
    } else {
        words::INSTALLED_CONF
    };
    let mut copies = vec![(installed.clone(), words::INSTALLED_CONF)];
    if let Some(copy) = &file {
        copies.insert(0, (copy.clone(), shown));
    }
    let (held, check_frits) = frit_copies(runtime, frits, removals)?;
    let check = || {
        check_config(
            &targets.vtium,
            &targets.configdir,
            &check_frits,
            &check_schemes,
            active,
            file.as_deref(),
        )
    };
    let mut checked = check();
    let mut edited = None;
    let checked_path = file.as_ref().unwrap_or(&installed);
    // the problems the bundle accepts already: every one after Save
    // anyway, or the missing complete route alone
    let accepted = |said: &str| {
        accepts == Accepts::Problems
            || accepts == Accepts::NoRoute
                && crate::drafts::only_no_route(
                    &said.lines().collect::<Vec<_>>(),
                    &checked_path.to_string_lossy(),
                )
    };
    if let Ok((Verdict::Failed, said)) = &checked
        && !accepted(said)
        && at_terminal()
    {
        let found = |said: &str| crate::anyway::Found {
            problems: summarize(said, &copies)
                .lines()
                .map(str::to_owned)
                .collect(),
            count: crate::drafts::Checked {
                verdict: Verdict::Failed,
                problems: said.lines().map(str::to_owned).collect(),
                notes: Vec::new(),
            }
            .count()
            .max(1),
        };
        let stdin = io::stdin();
        let asked = crate::anyway::ask(
            crate::anyway::Verb::Install,
            found(said),
            &mut stdin.lock(),
            out,
            &mut |_| {
                // only the bundle's own vtium.conf can be edited here
                if let (Some(copy), Some(_)) = (&file, conf) {
                    let text = crate::flowcli::run_editor(copy)?;
                    edited = Some(text.into_bytes());
                    checked = check();
                }
                Ok(match &checked {
                    Ok((Verdict::Failed, said)) => found(said),
                    _ => crate::anyway::Found::default(),
                })
            },
        )
        .map_err(|f| f.text().to_owned())?;
        match asked {
            crate::anyway::Asked::Yes => {
                if let Ok((Verdict::Failed, said)) = &checked {
                    let _ = writeln!(out, "{}", summarize(said, &copies));
                    let _ = writeln!(out, "{}", words::ACCEPTED_PROBLEMS);
                }
                drop(held);
                drop(scratch);
                return Ok(edited);
            }
            crate::anyway::Asked::Clear | crate::anyway::Asked::No => {}
        }
    }
    drop(held);
    drop(scratch);
    let verdict = match checked {
        Ok((Verdict::Passed, _)) => Ok(()),
        // check-config's own status for a draft whose only problems are
        // missing fonts: the warnings are shown, and the draft installs
        Ok((Verdict::MissingFonts, said)) => {
            for line in said.lines() {
                let _ = writeln!(out, "{line}");
            }
            Ok(())
        }
        // Save anyway: the person saw the problems and chose to save, so
        // the file installs. Only the places of the problems are shown,
        // as for a refusal, since root read the files
        Ok((Verdict::Failed, said)) if accepts == Accepts::Problems => {
            let _ = writeln!(out, "{}", summarize(&said, &copies));
            let _ = writeln!(out, "{}", words::ACCEPTED_PROBLEMS);
            Ok(())
        }
        // the one problem `vtium config install` lets the person accept,
        // and only that one
        Ok((Verdict::Failed, said)) if accepted(&said) => {
            let _ = writeln!(out, "{}", words::ACCEPTED_NO_ROUTE);
            Ok(())
        }
        Ok((Verdict::Failed, said)) | Err(said) => Err(format!(
            "{}\n{}\n{}",
            words::REFUSED_DRAFT_LIST,
            summarize(&said, &copies),
            words::full_report(&same_check(
                dir,
                targets,
                (frits, removals),
                schemes,
                active,
                theirs.as_deref()
            ))
        )),
    };
    verdict.map(|()| edited)
}

/// Whether `apply` runs at a terminal, its standard input and output both
/// a terminal, where a person ran it by hand. Save and `install` read its
/// output back, so it is never a terminal for them.
fn at_terminal() -> bool {
    use std::io::IsTerminal;
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

/// The installed vtium.conf at `path`, read for step 3's check of a bundle
/// that holds no vtium.conf of its own; `None` when there is none. A file
/// larger than vtium-config reads is refused, since no draft could have
/// been made from it.
fn installed_conf(path: &Path) -> Result<Option<(Vec<u8>, u32)>, String> {
    use std::os::unix::fs::PermissionsExt;
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mode = file
        .metadata()
        .map_err(|e| format!("{}: {e}", path.display()))?
        .permissions()
        .mode()
        & 0o777;
    let mut text = Vec::new();
    file.take(CONF_MAX.saturating_add(1))
        .read_to_end(&mut text)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if u64::try_from(text.len()).unwrap_or(u64::MAX) > CONF_MAX {
        return Err(words::conf_too_large(path.display(), CONF_MAX));
    }
    Ok(Some((text, mode)))
}

/// The `vtium check-config` command that a person runs as themselves to
/// get the verdict of [`console_check`] on the bundle in `dir`. The command
/// passes the same options, with the bundle's own files in place of the
/// copies root made of them: `--with-frit DIR/fonts/NAME.vtfrit` for each
/// frit the bundle writes, `--without-frit NAME` for each frit it removes,
/// `--with-palette DIR/palettes/NAME.palette` for each color scheme it
/// writes, `--without-palette NAME` for each scheme it removes,
/// `--with-active PATH` for each resource it activates, and
/// `file`, the vtium.conf to check: `DIR/vtium.conf` when the bundle
/// holds one, else the installed one. Each word is quoted for a shell
/// where it needs it.
fn same_check(
    dir: &Path,
    targets: &Targets,
    (frits, removals): (&[Staged], &[PathBuf]),
    schemes: BundleSchemes<'_>,
    active: &[PathBuf],
    file: Option<&Path>,
) -> String {
    let path = |p: &Path| crate::shell::shell(&p.to_string_lossy());
    let name = |p: &Path, of: fn(&Path) -> Option<&std::ffi::OsStr>| {
        of(p)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let mut words = vec![
        "vtium".to_owned(),
        "check-config".to_owned(),
        "--configdir".to_owned(),
        path(&targets.configdir),
    ];
    for frit in frits {
        words.push("--with-frit".to_owned());
        words.push(path(
            &dir.join("fonts").join(name(&frit.target, Path::file_name)),
        ));
    }
    for removal in removals {
        words.push("--without-frit".to_owned());
        words.push(crate::shell::shell(&name(removal, Path::file_stem)));
    }
    for (target, _) in schemes.writes {
        words.push("--with-palette".to_owned());
        words.push(path(
            &dir.join(schemes::DRAFT_FOLDER)
                .join(name(target, Path::file_name)),
        ));
    }
    for removal in schemes.removals {
        words.push("--without-palette".to_owned());
        words.push(crate::shell::shell(&scheme_stem(removal)));
    }
    for resource in active {
        words.push("--with-active".to_owned());
        words.push(path(resource));
    }
    if let Some(file) = file {
        words.push(path(file));
    }
    words.join(" ")
}

/// Where apply makes the private folder for the check's copies of the
/// draft's frits: `/run` when apply runs as root, and the user's own
/// runtime folder, `$XDG_RUNTIME_DIR`, when apply runs as an ordinary
/// user. Root owns `/run` and nobody else can write it, so root's copies
/// there pass the ownership check that the console makes of every font
/// set, and the system empties `/run` at boot. Root never takes the folder
/// from the environment, which the user who ran sudo may have chosen.
/// `Err` says why apply has no such folder, for the install to refuse with
/// when the draft holds a frit.
pub(super) fn runtime_dir() -> Result<PathBuf, String> {
    if rustix::process::geteuid().is_root() {
        return Ok(PathBuf::from("/run"));
    }
    match std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from) {
        Some(dir) if dir.is_absolute() => Ok(dir),
        _ => Err(words::no_runtime_dir()),
    }
}

/// The copies of the bundle's frits `frits` that the console's check reads,
/// and the names of the frits `removals` removes. Apply writes each copy
/// from the bytes it already read and checked, the bytes step 4 writes,
/// into a new private folder under `runtime` ([`runtime_dir`]): mode 0700,
/// made in one step under a random name that nobody holds yet, held open,
/// each copy made with O_CREAT, O_EXCL and O_NOFOLLOW, mode 0600. So the
/// check judges the file the install writes, and the user who made the
/// draft cannot change the copy after the check reads it. A copy under
/// `/tmp` would fail the console's ownership check, because others can
/// write `/tmp`.
///
/// The console looks a frit up only by its name, in the frits' directory
/// and its category folders, so it never reads a copy except through
/// `--with-frit`. The folder goes when the returned [`Scratch`] is
/// dropped, whatever the check said; `None` when the bundle writes no
/// frit.
///
/// References:
/// - ADR-1403 D8, "What `install` does": the check of `apply DIR` passes `--with-frit` and `--without-frit` for the bundle's font sets, and reads root's copies from a private folder under /run.
/// - ADR-1401 D10: the ownership check that every installed frit passes.
fn frit_copies(
    runtime: &Result<PathBuf, String>,
    frits: &[Staged],
    removals: &[PathBuf],
) -> Result<(Option<Scratch>, CheckFiles), String> {
    let stem = |path: &Path| {
        path.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_owned()
    };
    let mut check = CheckFiles {
        with: Vec::new(),
        without: removals.iter().map(|p| stem(p)).collect(),
    };
    if frits.is_empty() {
        return Ok((None, check));
    }
    let base = runtime.as_ref().map_err(Clone::clone)?;
    let euid = rustix::process::geteuid().as_raw();
    // the console refuses a copy in a folder that it would refuse a font
    // set in, so apply checks the folder the same way first, and says so
    // in its own words instead of leaving the console to refuse the line
    // of vtium.conf that names the set
    match vtium_settings::folder(base, &vtium_settings::Trust::running_as(euid)) {
        Ok(Some(walked)) => walked
            .trusted
            .map_err(|why| words::untrusted_base(base.display(), why.reason()))?,
        Ok(None) => {
            return Err(words::no_base(base.display()));
        }
        Err(rejected) => {
            return Err(words::unusable_base(
                base.display(),
                &walk_problem(&rejected),
            ));
        }
    }
    let scratch = Scratch::new(base, &mut scratch_name, euid).map_err(words::no_private_folder)?;
    for frit in frits {
        let name = frit
            .target
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        let copy = scratch
            .copy(name, frit.bytes.as_deref().unwrap_or_default())
            .map_err(|e| words::copy_not_written(name, scratch.path.display(), e))?;
        check.with.push(copy);
    }
    Ok((Some(scratch), check))
}

/// Why [`vtium_settings::folder`] could not walk to a folder, as the end
/// of a refusal: the folder is not a folder, or reading it failed.
pub(crate) fn walk_problem(rejected: &vtium_settings::Rejected) -> String {
    match rejected.errors.first().map(|e| &e.problem) {
        Some(vtium_settings::Problem::NotAFile) => words::NOT_A_FOLDER.to_owned(),
        Some(vtium_settings::Problem::Unreadable(kind)) => {
            words::reading_failed(io::Error::from(*kind))
        }
        _ => words::CANNOT_BE_READ.to_owned(),
    }
}

/// The resources that the batch file `bytes`, which a draft installs at
/// `path`, activates and the system does not hold now: what the check of
/// the bundle counts as active with `--with-active`, so a look that uses
/// one passes. The system holds what [`check_batch`] says it holds.
pub(super) fn activated(bytes: &[u8], path: &Path) -> Vec<PathBuf> {
    let euid = rustix::process::geteuid().as_raw();
    let base = crate::batch::Installed::read(path, euid).base(&crate::batch::fresh());
    let read = vtium_settings::batch::Batch::parse(bytes, path);
    read.batch
        .entries()
        .iter()
        .map(|vtium_settings::batch::Entry::Path(p)| p)
        .filter(|p| !base.holds(p))
        .cloned()
        .collect()
}

/// Checks the batch file `bytes` that a draft installs at `path` before
/// it is written: vtium's reader takes every line that the installed
/// file does not already hold, and each resource the new file lists that
/// the system does not hold now passes the trust rule as the user `apply`
/// runs as, root through sudo. The system holds what the installed batch
/// file lists, as vtium reads it, or the list of a fresh install when
/// vtium reads no batch file. A line that vtium ignores and that root
/// already wrote in the installed file stays, since vtium-config only
/// keeps it. A resource that stays active is not judged again here, since
/// vtium judges every file when it opens it. A color scheme of
/// `new_schemes`, which the same install writes before the batch file,
/// does not exist yet, and the install writes it under the same rule into
/// a folder the console's walk approved, so it is not judged here either.
///
/// References:
/// - ADR-1205 D4: the trust rule, and vtium-config writing the batch file through its install.
pub(super) fn check_batch(
    bytes: &[u8],
    path: &Path,
    new_schemes: &[PathBuf],
) -> Result<(), String> {
    use crate::batch::Installed;
    use vtium_settings::batch::Finding;
    let euid = rustix::process::geteuid().as_raw();
    let installed = Installed::read(path, euid);
    let held: Vec<&[u8]> = match &installed {
        Installed::Read(old) => old.split(|&b| b == b'\n').collect(),
        Installed::Missing | Installed::Refused(_) => Vec::new(),
    };
    let read = vtium_settings::batch::Batch::parse(bytes, path);
    for finding in &read.findings {
        let kept = match finding {
            Finding::Line { line, .. } => bytes
                .split(|&b| b == b'\n')
                .nth(line.saturating_sub(1))
                .is_some_and(|raw| held.contains(&raw)),
            Finding::Missing { .. } | Finding::Refused { .. } => false,
        };
        if !kept {
            return Err(finding.to_string());
        }
    }
    // The reader names only the first lines it ignores and counts the
    // rest, so when it counted more, each line the installed file does
    // not hold is read on its own to find a new line vtium would ignore.
    if read.more > 0 {
        for (at, raw) in bytes.split(|&b| b == b'\n').enumerate() {
            if held.contains(&raw) {
                continue;
            }
            let alone = vtium_settings::batch::Batch::parse(raw, path);
            if let Some(Finding::Line { fault, .. }) = alone.findings.into_iter().next() {
                let line = at.saturating_add(1);
                return Err(Finding::Line {
                    path: path.to_path_buf(),
                    line,
                    fault,
                }
                .to_string());
            }
        }
    }
    let base = installed.base(&crate::batch::fresh());
    for vtium_settings::batch::Entry::Path(resource) in read.batch.entries() {
        if !base.holds(resource) && !new_schemes.iter().any(|s| s == resource) {
            crate::batch::trusted(resource, euid)?;
        }
    }
    Ok(())
}
